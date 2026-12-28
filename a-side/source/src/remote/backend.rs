// Copyright 2026, The Android Open Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Adapts relay responses to KeyMint operations.

use base64::Engine as _;
use serde_json::Value;
use std::time::Duration;
use x509_cert::der::Decode as _;

use super::{
    parse_identity_profile, reject_strongbox_demotion, remote_enabled, remote_operation_error,
    RemoteRelay,
};
use crate::config;

/// Adapts [`RemoteRelay`] to the TA's [`kmr_ta::device::RemoteBackend`] trait.
pub struct RemoteRelayBackend;

fn b_task_latency_ms(result: &Value, response: &Value, elapsed: Duration) -> Option<u64> {
    let source = result
        .get("source")
        .or_else(|| response.get("source"))
        .and_then(Value::as_str);
    if source == Some("server_keybox") {
        return None;
    }
    result
        .get("task_id")
        .or_else(|| response.get("task_id"))
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
        .map(|_| elapsed.as_millis().min(u128::from(u64::MAX)) as u64)
}

impl kmr_ta::device::RemoteBackend for RemoteRelayBackend {
    fn version_tags(
        &self,
        security_level: kmr_wire::keymint::SecurityLevel,
    ) -> Result<Option<kmr_ta::device::KeyMintVersionTags>, kmr_common::Error> {
        // The default profile describes TEE, never StrongBox.
        if security_level != kmr_wire::keymint::SecurityLevel::TrustedEnvironment {
            return Ok(None);
        }
        // Runs under the TA lock while parsing keyblobs: read the cache only.
        // The wrapper prefetches the profile before taking that lock.
        let profile = super::cached_remote_identity_profile().and_then(|profile| {
            profile.ok_or_else(|| anyhow::anyhow!("remote identity profile is not cached"))
        });
        match profile {
            Ok(profile) => {
                // A matching snapshot is authoritative for every software-envelope
                // version operation. When the peer cannot prove the A-native contract
                // (older B, or a differing SPL) the local native snapshot still rules
                // local keys: returning `None` keeps the keystore usable instead of
                // failing every operation. Remote chains stay refused in `attest`.
                match super::spl::admitted_target(&profile) {
                    Ok(target) => {
                        super::publish_spl_status();
                        Ok(Some(target))
                    }
                    Err(error) => {
                        log::warn!(
                            "remote version admission unavailable; local keys keep the native A snapshot: {error:#}"
                        );
                        super::publish_spl_status();
                        Ok(None)
                    }
                }
            }
            Err(_) if self.fallback_local() => Ok(None),
            Err(error) => Err(kmr_common::km_err!(
                HardwareNotYetAvailable,
                "remote HAL version tags unavailable: {error:#}"
            )),
        }
    }

    fn attestation_verified(&self, app_id_der: &[u8], relay_latency_ms: Option<u64>) {
        super::attestation_metrics::mark_verified(app_id_der, relay_latency_ms);
    }

    fn attest(
        &self,
        challenge: &[u8],
        app_id_der: &[u8],
        alias: &str,
        cert_serial: Option<&[u8]>,
        params: &kmr_ta::device::RemoteAttestParams,
    ) -> Result<Option<kmr_ta::device::RemoteAttestation>, kmr_common::Error> {
        super::prefetch_remote_identity_profile();
        let profile = match super::cached_remote_identity_profile().and_then(|profile| {
            profile.ok_or_else(|| anyhow::anyhow!("remote identity profile is not cached"))
        }) {
            Ok(profile) => profile,
            Err(error)
                if config::config()
                    .read()
                    .is_ok_and(|config| config.remote.fallback_local) =>
            {
                log::warn!(
                    "remote identity profile unavailable with local fallback enabled: {error:#}"
                );
                return Ok(None);
            }
            Err(error) => {
                // A transient relay outage is an availability condition, not a
                // protocol verdict: report it as "unavailable" so the TA applies
                // one policy instead of a second, divergent error path.
                log::warn!("remote identity profile unavailable: {error:#}");
                return Ok(None);
            }
        };
        // The current native admission protocol has a default-TEE snapshot only.
        // Never substitute that snapshot as proof of a StrongBox implementation.
        if params.security_level == Some(kmr_wire::keymint::SecurityLevel::Strongbox as i32) {
            return Err(kmr_common::km_err!(
                HardwareTypeUnavailable,
                "native SPL admission requires a security-level-specific StrongBox snapshot"
            ));
        }
        super::spl::admitted_target(&profile)
            .map_err(|error| remote_operation_error(error, "attest admission"))?;
        super::publish_spl_status();
        let route = super::RemoteRoute::current()
            .map_err(|error| remote_operation_error(error, "attest route"))?;
        let resp = RemoteRelay::attest(challenge, alias, app_id_der, params, cert_serial).map_err(
            |error| {
                if error
                    .downcast_ref::<super::RelayKeyMintError>()
                    .is_some_and(|failure| matches!(failure.code as i32, -64 | -101))
                {
                    // B refused an absent/stale generation. Do not retry HAL work
                    // or keep presenting the old profile as an admitted snapshot.
                    super::invalidate_identity_profile();
                    super::publish_spl_status();
                }
                remote_operation_error(error, "attest")
            },
        )?;
        if super::RemoteRoute::current()
            .map_err(|error| remote_operation_error(error, "returned attest route"))?
            != route
        {
            return Err(kmr_common::km_err!(
                VerificationFailed,
                "relay route changed while minting; discard the response"
            ));
        }
        let Some((resp, elapsed)) = resp else {
            log::warn!("remote relay unavailable after transport retry");
            return Ok(None);
        };
        // HTTP success alone does not prove the returned chain or saved key is valid.
        super::attestation_metrics::mark_response_received();
        // The relay wraps the result as `{ result: { cert_chain: [...] } }`.
        let result = resp.get("result").unwrap_or(&resp);
        // A physical B response carries the Server task ID. Server-keybox
        // results lack it, and must never be labelled as B-device latency.
        let relay_latency_ms = b_task_latency_ms(result, &resp, elapsed);
        reject_strongbox_demotion(result, params.security_level)?;
        if result.get("source").and_then(Value::as_str) == Some("server_keybox") {
            return Err(kmr_common::km_err!(
                VerificationFailed,
                "server-keybox cannot establish physical B native SPL admission"
            ));
        }
        if result.get("remote_profile").is_none() {
            return Err(kmr_common::km_err!(
                VerificationFailed,
                "native SPL result is missing its guarded B snapshot revision"
            ));
        }
        if let Some(result_profile) = result.get("remote_profile") {
            let observed = parse_identity_profile(result_profile).map_err(|error| {
                kmr_common::km_err!(
                    VerificationFailed,
                    "remote attest response has an invalid identity profile: {error:#}"
                )
            })?;
            super::spl::admitted_target(&observed)
                .map_err(|error| remote_operation_error(error, "returned version admission"))?;
            if observed != profile {
                return Err(kmr_common::km_err!(
                    VerificationFailed,
                    "remote identity profile changed while minting"
                ));
            }
        }
        super::publish_spl_status();
        let certs = result
            .get("cert_chain")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                kmr_common::km_err!(UnknownError, "remote attest response missing cert_chain")
            })?;
        if certs.is_empty() {
            return Err(kmr_common::km_err!(
                UnknownError,
                "remote attest returned empty cert chain"
            ));
        }
        let debug_logging = config::config()
            .read()
            .is_ok_and(|config| config.remote.debug_logging);
        let mut layout = Vec::new();
        let mut chain = Vec::with_capacity(certs.len());
        for (index, cert) in certs.iter().enumerate() {
            let encoded = cert.as_str().ok_or_else(|| {
                kmr_common::km_err!(UnknownError, "remote cert_chain[{index}] is not a string")
            })?;
            let der = base64::engine::general_purpose::STANDARD
                .decode(encoded)
                .map_err(|e| {
                    kmr_common::km_err!(
                        UnknownError,
                        "remote cert_chain[{index}] has invalid base64: {e}"
                    )
                })?;
            let certificate = x509_cert::Certificate::from_der(&der).map_err(|e| {
                kmr_common::km_err!(
                    UnknownError,
                    "remote cert_chain[{index}] is not a DER certificate: {e:?}"
                )
            })?;
            if debug_logging {
                layout.push(format!(
                    "[{index}] len={} sig={} spki={}",
                    der.len(),
                    certificate.signature_algorithm().oid,
                    certificate
                        .tbs_certificate()
                        .subject_public_key_info()
                        .algorithm
                        .oid
                ));
            }
            chain.push(der);
        }
        if debug_logging {
            let tail_bytes: usize = chain.iter().skip(1).map(|cert| cert.len()).sum();
            let layout = layout.join(" ");
            log::info!(
                "event=remote_attest_chain alias={alias} key_algorithm={:?} certs={} tail_bytes={} {layout}",
                params.key_algorithm,
                chain.len(),
                tail_bytes
            );
        }
        Ok(Some(kmr_ta::device::RemoteAttestation {
            cert_chain: chain,
            relay_latency_ms,
            // The relay may only confirm the level that was requested; its
            // downgrade marker is rejected above.
            effective_security_level: None,
            profile: kmr_ta::device::RemoteKeyMintProfile {
                interface_version: profile.interface_version,
                interface_hash: profile.interface_hash,
                profile_version: profile.profile_version,
                hardware_version: profile.hardware_version,
                security_level: kmr_wire::keymint::SecurityLevel::TrustedEnvironment,
                has_strongbox: profile.has_strongbox,
                max_operations: profile.max_operations,
            },
        }))
    }

    fn sign(
        &self,
        alias: &str,
        data: &[u8],
        algorithm: &str,
    ) -> Result<Option<Vec<u8>>, kmr_common::Error> {
        let Some(resp) = RemoteRelay::sign(alias, data, algorithm)
            .map_err(|e| remote_operation_error(e, "sign"))?
        else {
            return Ok(None);
        };
        let result = resp.get("result").unwrap_or(&resp);
        let sig_b64 = result
            .get("signature")
            .or_else(|| result.get("data"))
            .and_then(Value::as_str)
            .ok_or_else(|| {
                kmr_common::km_err!(UnknownError, "remote sign response missing signature")
            })?;
        let sig = base64::engine::general_purpose::STANDARD
            .decode(sig_b64)
            .map_err(|e| kmr_common::km_err!(UnknownError, "bad remote signature base64: {e}"))?;
        Ok(Some(sig))
    }

    fn decrypt(
        &self,
        alias: &str,
        data: &[u8],
        algorithm: &str,
    ) -> Result<Option<Vec<u8>>, kmr_common::Error> {
        let Some(resp) = RemoteRelay::decrypt(alias, data, algorithm)
            .map_err(|e| remote_operation_error(e, "decrypt"))?
        else {
            return Ok(None);
        };
        let result = resp.get("result").unwrap_or(&resp);
        let plain_b64 = result.get("data").and_then(Value::as_str).ok_or_else(|| {
            kmr_common::km_err!(UnknownError, "remote decrypt response missing data")
        })?;
        let plain = base64::engine::general_purpose::STANDARD
            .decode(plain_b64)
            .map_err(|e| kmr_common::km_err!(UnknownError, "bad remote decrypt base64: {e}"))?;
        Ok(Some(plain))
    }

    fn agree_key(
        &self,
        alias: &str,
        peer_public_key: &[u8],
    ) -> Result<Option<Vec<u8>>, kmr_common::Error> {
        let Some(resp) = RemoteRelay::agree_key(alias, peer_public_key)
            .map_err(|e| remote_operation_error(e, "agree"))?
        else {
            return Ok(None);
        };
        let result = resp.get("result").unwrap_or(&resp);
        let secret_b64 = result.get("data").and_then(Value::as_str).ok_or_else(|| {
            kmr_common::km_err!(UnknownError, "remote key-agreement response missing data")
        })?;
        let secret = base64::engine::general_purpose::STANDARD
            .decode(secret_b64)
            .map_err(|e| {
                kmr_common::km_err!(UnknownError, "bad remote key-agreement base64: {e}")
            })?;
        Ok(Some(secret))
    }

    fn import_wrapped_key(
        &self,
        req: &kmr_ta::device::RemoteImportWrappedKeyRequest,
    ) -> Result<kmr_ta::device::RemoteImportWrappedOutcome, kmr_common::Error> {
        let reply = RemoteRelay::import_wrapped_key(req)
            .map_err(|e| remote_operation_error(e, "import_wrapped_key"))?;
        let resp = match reply {
            super::RemoteImportWrappedHttpReply::Ok(resp) => resp,
            super::RemoteImportWrappedHttpReply::Unsupported(reason) => {
                return Ok(kmr_ta::device::RemoteImportWrappedOutcome::Unsupported(
                    reason,
                ));
            }
            super::RemoteImportWrappedHttpReply::Unavailable => {
                return Err(kmr_common::km_err!(
                    UnknownError,
                    "remote import_wrapped_key unavailable"
                ));
            }
        };
        let result = resp.get("result").unwrap_or(&resp);
        let alias = result
            .get("alias")
            .and_then(Value::as_str)
            .filter(|a| !a.trim().is_empty())
            .ok_or_else(|| {
                kmr_common::km_err!(
                    UnknownError,
                    "remote import_wrapped_key response missing alias"
                )
            })?
            .to_string();
        let chars_b64 = result
            .get("key_characteristics_cbor")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                kmr_common::km_err!(
                    UnknownError,
                    "remote import_wrapped_key response missing key_characteristics_cbor"
                )
            })?;
        let chars_bytes = base64::engine::general_purpose::STANDARD
            .decode(chars_b64)
            .map_err(|e| {
                kmr_common::km_err!(
                    UnknownError,
                    "bad remote import_wrapped_key characteristics base64: {e}"
                )
            })?;
        let characteristics =
            <Vec<kmr_wire::keymint::KeyCharacteristics> as kmr_wire::AsCborValue>::from_slice(
                &chars_bytes,
            )
            .map_err(|e| {
                kmr_common::km_err!(
                    UnknownError,
                    "bad remote import_wrapped_key characteristics CBOR: {e:?}"
                )
            })?;
        let mut cert_chain = Vec::new();
        if let Some(certs) = result.get("cert_chain").and_then(Value::as_array) {
            for (index, cert) in certs.iter().enumerate() {
                let encoded = cert.as_str().ok_or_else(|| {
                    kmr_common::km_err!(
                        UnknownError,
                        "remote import_wrapped_key cert_chain[{index}] is not a string"
                    )
                })?;
                let der = base64::engine::general_purpose::STANDARD
                    .decode(encoded)
                    .map_err(|e| {
                        kmr_common::km_err!(
                            UnknownError,
                            "remote import_wrapped_key cert_chain[{index}] bad base64: {e}"
                        )
                    })?;
                cert_chain.push(der);
            }
        }
        Ok(kmr_ta::device::RemoteImportWrappedOutcome::Imported(
            kmr_ta::device::RemoteImportedKey {
                alias,
                characteristics,
                cert_chain,
            },
        ))
    }

    fn symmetric_op(
        &self,
        alias: &str,
        purpose: kmr_wire::keymint::KeyPurpose,
        params: &[kmr_wire::keymint::KeyParam],
        aad: Option<&[u8]>,
        data: &[u8],
        signature: Option<&[u8]>,
    ) -> Result<Option<Vec<u8>>, kmr_common::Error> {
        let Some(resp) = RemoteRelay::symmetric_op(alias, purpose, params, aad, data, signature)
            .map_err(|e| remote_operation_error(e, "symmetric"))?
        else {
            return Ok(None);
        };
        let result = resp.get("result").unwrap_or(&resp);
        let out_b64 = result.get("data").and_then(Value::as_str).ok_or_else(|| {
            kmr_common::km_err!(UnknownError, "remote symmetric response missing data")
        })?;
        let out = base64::engine::general_purpose::STANDARD
            .decode(out_b64)
            .map_err(|e| kmr_common::km_err!(UnknownError, "bad remote symmetric base64: {e}"))?;
        Ok(Some(out))
    }

    fn enabled(&self) -> bool {
        remote_enabled()
    }

    fn fallback_local(&self) -> bool {
        match config::config().read() {
            Ok(g) => g.remote.fallback_local,
            Err(_) => true,
        }
    }

    fn register_remote_blob(&self, alias: &str, blob_digest: &[u8; 32]) {
        super::deletion::register_remote_blob(alias, blob_digest);
    }

    fn release_remote_blob(&self, blob_digest: &[u8; 32]) {
        super::deletion::release_remote_blob(blob_digest);
    }
}

#[cfg(test)]
mod latency_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_a_confirmed_b_task_produces_a_device_latency() {
        let elapsed = Duration::from_millis(123);
        let b = json!({"task_id":"task-1", "cert_chain":["x"]});
        assert_eq!(b_task_latency_ms(&b, &b, elapsed), Some(123));
        let keybox = json!({"source":"server_keybox", "task_id":"ignored"});
        assert_eq!(b_task_latency_ms(&keybox, &keybox, elapsed), None);
        let unknown = json!({"cert_chain":["x"]});
        assert_eq!(b_task_latency_ms(&unknown, &unknown, elapsed), None);
    }
}
