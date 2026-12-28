// Copyright 2022, The Android Open Source Project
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

//! TA functionality related to key generation/import/upgrade.

use crate::{cert, device, AttestationChainInfo};
use core::{borrow::Borrow, convert::TryFrom};
use der::{Decode, Encode, Sequence};
use kmr_common::{
    crypto::{self, aes, rsa, KeyMaterial, OpaqueOr},
    der_err, get_bool_tag_value, get_opt_tag_value, get_tag_value, keyblob, km_err, tag,
    try_to_vec, vec_try_with_capacity, Error, ErrorKind, FallibleAllocExt,
};
use kmr_wire::{
    keymint::{
        AttestationKey, Digest, EcCurve, ErrorCode, HardwareAuthenticatorType, KeyCharacteristics,
        KeyCreationResult, KeyFormat, KeyOrigin, KeyParam, KeyPurpose, SecurityLevel,
        UNDEFINED_NOT_AFTER, UNDEFINED_NOT_BEFORE,
    },
    *,
};
use std::{sync::Arc, time::Instant};

/// Logs the full KeyMint `generate_key` duration, including pre/post work that
/// is outside the remote relay phase. The Drop guard covers every return path.
struct GenerateTimer {
    started: Instant,
}

impl GenerateTimer {
    fn new() -> Self {
        Self {
            started: Instant::now(),
        }
    }
}

impl Drop for GenerateTimer {
    fn drop(&mut self) {
        log::info!(
            "event=generate_total total_us={}",
            self.started.elapsed().as_micros()
        );
    }
}
use std::{collections::btree_map::Entry, string::String, vec::Vec};
use x509_cert::ext::pkix::KeyUsages;

/// Outcome of starting a wrapped-key import.
pub(crate) enum WrappedKeyImport {
    Done(KeyCreationResult),
    Remote(Box<RemoteWrappedKeyImport>),
}

/// Result of the lock-free remote phase of `importWrappedKey`.
#[derive(Debug)]
pub enum RemoteWrappedImportResult {
    /// Primary path: B-side HAL executed `importWrappedKey` natively.
    RemoteKey(device::RemoteImportedKey),
    /// Fallback path (upstream PR #41): B-side decrypted the transport key
    /// via `/api/decrypt/`, so A finishes unwrapping and imports locally.
    FallbackTransportKey(Vec<u8>),
}

/// A validated remote wrapped-key import whose relay calls execute outside the
/// TA lock.
pub struct RemoteWrappedKeyImport {
    backend: Arc<dyn device::RemoteBackend>,
    wrapping_alias: String,
    imported_alias: String,
    wrapped_key_data: Vec<u8>,
    encrypted_transport_key: Vec<u8>,
    masking_key: Vec<u8>,
    unwrapping_params: Vec<KeyParam>,
    decrypt_algorithm: String,
    password_sid: i64,
    biometric_sid: i64,
    security_level: SecurityLevel,
}

impl RemoteWrappedKeyImport {
    /// Execute the remote wrapped-key import outside the TA lock. Falls back to
    /// `/api/decrypt/` only when the primary endpoint reports `Unsupported`;
    /// real HAL errors are returned unchanged.
    pub fn execute(&self) -> Result<RemoteWrappedImportResult, Error> {
        let req = device::RemoteImportWrappedKeyRequest {
            wrapping_alias: self.wrapping_alias.clone(),
            imported_alias: self.imported_alias.clone(),
            wrapped_key_data: self.wrapped_key_data.clone(),
            masking_key: self.masking_key.clone(),
            unwrapping_params: self.unwrapping_params.clone(),
            password_sid: self.password_sid,
            biometric_sid: self.biometric_sid,
            security_level: self.security_level,
        };
        match self.backend.import_wrapped_key(&req)? {
            device::RemoteImportWrappedOutcome::Imported(key) => {
                Ok(RemoteWrappedImportResult::RemoteKey(key))
            }
            device::RemoteImportWrappedOutcome::Unsupported(reason) => {
                log::warn!(
                    "event=remote_import_wrapped_fallback wrapping_alias={} reason={reason}",
                    self.wrapping_alias
                );
                let masked_transport_key = self
                    .backend
                    .decrypt(
                        &self.wrapping_alias,
                        &self.encrypted_transport_key,
                        &self.decrypt_algorithm,
                    )?
                    .ok_or_else(|| {
                        km_err!(
                            UnknownError,
                            "remote decrypt unavailable during wrapped-key fallback"
                        )
                    })?;
                Ok(RemoteWrappedImportResult::FallbackTransportKey(
                    masked_transport_key,
                ))
            }
        }
    }
}

/// Outcome of starting key generation.
pub(crate) enum KeyGeneration {
    Done(KeyCreationResult),
    Remote(Box<RemoteKeyGeneration>),
}

/// A validated remote-attested key generation. Only [`Self::attest`] contacts
/// the relay, so it can run without the TA lock; the TA then finishes it.
pub struct RemoteKeyGeneration {
    backend: Arc<dyn device::RemoteBackend>,
    params: Vec<KeyParam>,
    attestation_key: Option<AttestationKey>,
    issuer: Option<device::RemoteAttestationKey>,
    a_authorized_signing: bool,
    challenge: Vec<u8>,
    app_id: Vec<u8>,
    alias: String,
    serial: Option<Vec<u8>>,
    remote_params: device::RemoteAttestParams,
    chars: Vec<KeyCharacteristics>,
    phase_start: Instant,
    http_us: u128,
    _timer: GenerateTimer,
}

impl RemoteKeyGeneration {
    /// Forward the attestation request to the remote backend.
    pub fn attest(&mut self) -> Result<Option<device::RemoteAttestation>, Error> {
        let http_start = Instant::now();
        let result = self.backend.attest(
            &self.challenge,
            &self.app_id,
            &self.alias,
            self.serial.as_deref(),
            &self.remote_params,
        );
        self.http_us = http_start.elapsed().as_micros();
        result
    }
}

/// Maximum size of an attestation challenge value.
const MAX_ATTESTATION_CHALLENGE_LEN: usize = 128;

#[cfg(test)]
mod tests;

/// Make remote key characteristics use the version tags from B's certificate.
fn overlay_remote_version_tags(
    chars: &mut [KeyCharacteristics],
    rot: &crypto::RemoteRootOfTrust,
    security_level: SecurityLevel,
) {
    fn upsert(auths: &mut Vec<KeyParam>, replacement: KeyParam, insert_if_missing: bool) {
        let matches = |p: &KeyParam| {
            matches!(
                (p, &replacement),
                (KeyParam::OsVersion(_), KeyParam::OsVersion(_))
                    | (KeyParam::OsPatchlevel(_), KeyParam::OsPatchlevel(_))
                    | (KeyParam::VendorPatchlevel(_), KeyParam::VendorPatchlevel(_))
                    | (KeyParam::BootPatchlevel(_), KeyParam::BootPatchlevel(_))
            )
        };
        if let Some(slot) = auths.iter_mut().find(|p| matches(p)) {
            *slot = replacement;
        } else if insert_if_missing {
            let _ = auths.try_push(replacement);
        }
    }

    for kc in chars.iter_mut() {
        let insert = kc.security_level == security_level;
        if let Some(v) = rot.os_version {
            upsert(&mut kc.authorizations, KeyParam::OsVersion(v), insert);
        }
        if let Some(v) = rot.os_patchlevel {
            upsert(&mut kc.authorizations, KeyParam::OsPatchlevel(v), insert);
        }
        if let Some(v) = rot.vendor_patchlevel {
            upsert(
                &mut kc.authorizations,
                KeyParam::VendorPatchlevel(v),
                insert,
            );
        }
        if let Some(v) = rot.boot_patchlevel {
            upsert(&mut kc.authorizations, KeyParam::BootPatchlevel(v), insert);
        }
    }
}

/// Contents of wrapping key data
///
/// ```asn1
/// SecureKeyWrapper ::= SEQUENCE {
///     version                   INTEGER, # Value 0
///     encryptedTransportKey     OCTET_STRING,
///     initializationVector      OCTET_STRING,
///     keyDescription            KeyDescription, # See below
///     encryptedKey              OCTET_STRING,
///     tag                       OCTET_STRING,
/// }
/// ```
#[derive(Debug, Clone, Sequence)]
pub struct SecureKeyWrapper<'a> {
    /// Version of this structure.
    pub version: i32,
    /// Encrypted transport key.
    #[asn1(type = "OCTET STRING")]
    pub encrypted_transport_key: &'a [u8],
    /// IV to use for decryption.
    #[asn1(type = "OCTET STRING")]
    pub initialization_vector: &'a [u8],
    /// Key parameters and description.
    pub key_description: KeyDescription<'a>,
    /// Ciphertext of the imported key.
    #[asn1(type = "OCTET STRING")]
    pub encrypted_key: &'a [u8],
    /// Tag value.
    #[asn1(type = "OCTET STRING")]
    pub tag: &'a [u8],
}

const SECURE_KEY_WRAPPER_VERSION: i32 = 0;

/// Contents of key description.
///
/// ```asn1
/// KeyDescription ::= SEQUENCE {
///     keyFormat    INTEGER, # Values from KeyFormat enum
///     keyParams    AuthorizationList, # See cert.rs
/// }
/// ```
#[derive(Debug, Clone, Sequence)]
pub struct KeyDescription<'a> {
    /// Format of imported key.
    pub key_format: i32,
    /// Key parameters.
    pub key_params: cert::AuthorizationList<'a>,
}

/// Indication of whether key import has a secure wrapper.
#[derive(Debug, Clone, Copy)]
pub(crate) enum KeyImport {
    Wrapped,
    NonWrapped,
}

/// Combined information needed for signing a fresh public key.
#[derive(Clone)]
pub(crate) struct SigningInfo<'a> {
    pub attestation_info: Option<(&'a [u8], &'a [u8])>, // (challenge, app_id)
    pub signing_key: KeyMaterial,
    /// ASN.1 DER encoding of subject field from first cert.
    pub issuer_subject: Vec<u8>,
    /// Cert chain starting with public key for `signing_key`.
    pub chain: Vec<keymint::Certificate>,
}

/// Chain selection for locally certified authentication-bound keys.
///
/// The canonical mount point is used first: the friendly /data/adb path is a
/// symlink whose traversal is denied to the keystore user on some builds.
const AUTH_SIGNING_CHAIN_PATHS: [&str; 2] = [
    "/data/misc/keystore/ommega/data/auth-signing-keybox.conf",
    "/data/adb/ommega/ommegadata/data/auth-signing-keybox.conf",
];

fn read_configured_auth_signing_chain(paths: &[&str]) -> device::AuthSigningChain {
    let mut warned = false;
    for path in paths {
        match std::fs::read_to_string(path) {
            Ok(text) => {
                for line in text.lines() {
                    if let Some(value) = line.trim().strip_prefix("source=") {
                        return if value.trim().eq_ignore_ascii_case("strongbox") {
                            device::AuthSigningChain::Strongbox
                        } else {
                            device::AuthSigningChain::Tee
                        };
                    }
                }
                return device::AuthSigningChain::Tee;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                if !warned {
                    log::warn!("auth-signing keybox selection unreadable at {path}: {error}");
                    warned = true;
                }
            }
        }
    }
    device::AuthSigningChain::Tee
}

fn read_auth_signing_chain_from(
    paths: &[&str],
    strongbox_masked: bool,
) -> device::AuthSigningChain {
    let configured = read_configured_auth_signing_chain(paths);
    if strongbox_masked && configured == device::AuthSigningChain::Strongbox {
        log::info!("event=auth_signing chain_override=tee reason=strongbox_masked");
        return device::AuthSigningChain::Tee;
    }
    configured
}

fn read_auth_signing_chain() -> device::AuthSigningChain {
    read_auth_signing_chain_from(
        &AUTH_SIGNING_CHAIN_PATHS,
        kmr_common::capability_mask::strongbox_mask_enabled(),
    )
}

impl crate::KeyMintTa {
    pub fn clear_attestation_cache(&self) {
        self.attestation_chain_info.borrow_mut().clear();
    }

    fn build_attestation_chain_info(
        chain: &[keymint::Certificate],
        identity_digest: [u8; 32],
    ) -> Result<AttestationChainInfo, Error> {
        let issuer = cert::extract_subject(
            chain
                .first()
                .ok_or_else(|| km_err!(KeymintNotConfigured, "empty attestation chain"))?,
        )?;
        Ok(AttestationChainInfo {
            chain: chain.to_vec(),
            issuer,
            identity_digest,
        })
    }

    /// Retrieve the signing information.
    pub(crate) fn get_signing_info(
        &self,
        key_type: device::SigningKeyType,
        auth_signing_chain: Option<device::AuthSigningChain>,
    ) -> Result<SigningInfo<'_>, Error> {
        let sign_info = self.dev.sign_info.as_ref().ok_or_else(|| {
            km_err!(
                AttestationKeysNotProvisioned,
                "batch attestation keys not available"
            )
        })?;
        let snapshot = match auth_signing_chain {
            Some(chain) => sign_info.signing_info_for_local_auth(key_type, chain)?,
            None => sign_info.signing_info(key_type)?,
        };
        // The certificate chain is cached, but keybox rotation explicitly clears the cache and
        // the cache is also invalidated if the keybox identity digest changes.
        let cache = if matches!(
            auth_signing_chain,
            Some(device::AuthSigningChain::Strongbox)
        ) {
            &self.local_auth_chain_info
        } else {
            &self.attestation_chain_info
        };
        let mut attestation_chain_info = cache.borrow_mut();
        let chain_info = match attestation_chain_info.entry(key_type) {
            Entry::Occupied(mut entry) => {
                if entry.get().identity_digest != snapshot.identity_digest {
                    let refreshed = Self::build_attestation_chain_info(
                        &snapshot.cert_chain,
                        snapshot.identity_digest,
                    )?;
                    entry.insert(refreshed);
                }
                entry.into_mut()
            }
            Entry::Vacant(entry) => entry.insert(Self::build_attestation_chain_info(
                &snapshot.cert_chain,
                snapshot.identity_digest,
            )?),
        };

        log::info!(
            "using attestation key with subject {:?}",
            String::from_utf8_lossy(&chain_info.issuer)
        );

        Ok(SigningInfo {
            attestation_info: None,
            signing_key: snapshot.signing_key,
            issuer_subject: chain_info.issuer.clone(),
            chain: chain_info.chain.clone(),
        })
    }

    /// Generate an X.509 leaf certificate.
    pub(crate) fn generate_cert(
        &self,
        info: Option<SigningInfo>,
        spki_der: &[u8],
        params: &[KeyParam],
        chars: &[KeyCharacteristics],
    ) -> Result<keymint::Certificate, Error> {
        // Build and encode key usage extension value
        let key_usage_ext_bits = cert::key_usage_extension_bits(params);
        let key_usage_ext_val = cert::x509_der_encode(&key_usage_ext_bits).map_err(|e| {
            cert::x509_der_error(
                e,
                format_args!("failed to encode KeyUsage {:?}", key_usage_ext_bits),
            )
        })?;

        // Build and encode basic constraints extension value, based on the key usage extension
        // value
        let basic_constraints_ext_val = if (key_usage_ext_bits.0 & KeyUsages::KeyCertSign)
            .bits()
            .count_ones()
            != 0
        {
            let basic_constraints = cert::basic_constraints_ext_value(true);
            Some(cert::x509_der_encode(&basic_constraints).map_err(|e| {
                cert::x509_der_error(
                    e,
                    format_args!("failed to encode basic constraints {:?}", basic_constraints),
                )
            })?)
        } else {
            None
        };

        // Build and encode attestation extension if present
        let id_info = needs_attestation_ids(params)
            .then(|| self.get_attestation_ids())
            .flatten();
        let attest_ext_val = if let Some(SigningInfo {
            attestation_info: Some((challenge, app_id)),
            ..
        }) = &info
        {
            let unique_id = self.calculate_unique_id(app_id, params)?;
            let hashed_boot = self.boot_info_hashed_key()?;
            // When an attestation key signs this leaf and that attestation key
            // was minted remotely (B-side TEE), the leaf MUST carry the SAME
            // root-of-trust as the attestation key — not the A-side device's.
            // Otherwise sign_key and attest_key disagree on verified_boot_key /
            // hash within one chain and detectors flag the attestation key as
            // tampered.
            let remote_rot = match &info {
                Some(SigningInfo {
                    signing_key: KeyMaterial::Remote(remote),
                    ..
                }) => remote.root_of_trust.as_ref(),
                _ => None,
            };
            let remote_boot: Option<keymint::BootInfo>;
            let boot_info_ref: &keymint::BootInfo = if let Some(rot) = remote_rot {
                remote_boot = Some(keymint::BootInfo {
                    verified_boot_key: rot.verified_boot_key.clone(),
                    device_boot_locked: rot.device_locked,
                    verified_boot_state: keymint::VerifiedBootState::try_from(
                        rot.verified_boot_state,
                    )
                    .unwrap_or(keymint::VerifiedBootState::Unverified),
                    verified_boot_hash: rot.verified_boot_hash.clone(),
                    boot_patchlevel: rot.boot_patchlevel.unwrap_or(hashed_boot.boot_patchlevel),
                });
                remote_boot.as_ref().unwrap()
            } else {
                &hashed_boot
            };
            // The attestation version must follow the attestation key's when a
            // remote (B-side TEE) attestation key signs this leaf: relay-minted
            // attest keys report their own KeyMint version (e.g. 300), while
            // the A-side local HAL version (e.g. 400 on Android 16) differs.
            // A chain whose sign_key and attest_key disagree on
            // attestationVersion/keymasterVersion is flagged as a tampered
            // attestation key. Fall back to the local AIDL version only when
            // no remote version was captured.
            let ext_version = match &info {
                Some(SigningInfo {
                    signing_key: KeyMaterial::Remote(remote),
                    ..
                }) if remote
                    .root_of_trust
                    .as_ref()
                    .is_some_and(|r| r.attestation_version > 0) =>
                {
                    remote.root_of_trust.as_ref().unwrap().attestation_version
                }
                _ => self.aidl_version as i32,
            };
            let attest_ext = cert::attestation_extension(
                ext_version,
                challenge,
                app_id,
                self.hw_info.security_level,
                id_info.as_ref().map(|v| v.borrow()),
                params,
                chars,
                &unique_id,
                boot_info_ref,
                &self.additional_attestation_info,
            )?;
            Some(
                cert::asn1_der_encode(&attest_ext)
                    .map_err(|e| der_err!(e, "failed to encode attestation extension"))?,
            )
        } else {
            None
        };

        let tbs_cert = cert::tbs_certificate(
            &info,
            spki_der,
            &key_usage_ext_val,
            basic_constraints_ext_val.as_deref(),
            attest_ext_val.as_deref(),
            tag::characteristics_at(chars, self.hw_info.security_level)?,
            params,
        )?;
        let tbs_data = cert::x509_der_encode(&tbs_cert)
            .map_err(|e| cert::x509_der_error(e, format_args!("failed to encode tbsCert")))?;
        // If key does not have ATTEST_KEY or SIGN purpose, the certificate has empty signature
        let sig_data = match info.as_ref() {
            Some(info) => self.sign_cert_data(info.signing_key.clone(), tbs_data.as_slice())?,
            None => Vec::new(),
        };

        let cert = cert::certificate(tbs_cert, &sig_data)?;
        let cert_data = cert::x509_der_encode(&cert)
            .map_err(|e| cert::x509_der_error(e, format_args!("failed to encode certificate")))?;
        Ok(keymint::Certificate {
            encoded_certificate: cert_data,
        })
    }

    /// Perform a complete signing operation using default modes.
    fn sign_cert_data(&self, signing_key: KeyMaterial, tbs_data: &[u8]) -> Result<Vec<u8>, Error> {
        match signing_key {
            KeyMaterial::Rsa(key) => {
                let mut op = self
                    .imp
                    .rsa
                    .begin_sign(key, rsa::SignMode::Pkcs1_1_5Padding(Digest::Sha256))?;
                op.update(tbs_data)?;
                op.finish()
            }
            KeyMaterial::Ec(curve, _, key) => {
                let digest = if curve == EcCurve::Curve25519 {
                    // Ed25519 includes an internal digest and so does not use an external digest.
                    Digest::None
                } else {
                    Digest::Sha256
                };
                let mut op = self.imp.ec.begin_sign(key, digest)?;
                op.update(tbs_data)?;
                op.finish()
            }
            KeyMaterial::MlDsa(_variant, key) => {
                let mut op = self.imp.mldsa.begin_sign(key)?;
                op.update(tbs_data)?;
                op.finish()
            }
            // ATTEST_KEY is consumed by native KeyMint certificate generation,
            // not by begin(SIGN). A legacy remote blob may describe an ordinary
            // SIGN key as an attestation key, so never use that transport to
            // issue a certificate, including for keys created by older builds.
            KeyMaterial::Remote(_) => Err(km_err!(
                IncompatiblePurpose,
                "remote certificate issuance is not supported by the SIGN transport"
            )),
            _ => Err(km_err!(
                IncompatibleAlgorithm,
                "unexpected cert signing key type"
            )),
        }
    }

    /// Calculate the `UNIQUE_ID` value for the parameters, if needed.
    fn calculate_unique_id(&self, app_id: &[u8], params: &[KeyParam]) -> Result<Vec<u8>, Error> {
        if !get_bool_tag_value!(params, IncludeUniqueId)? {
            return Ok(Vec::new());
        }
        let creation_datetime =
            get_tag_value!(params, CreationDatetime, ErrorCode::InvalidArgument)?;
        let rounded_datetime = creation_datetime.ms_since_epoch / 2_592_000_000i64;
        let datetime_data = rounded_datetime.to_ne_bytes();

        let mut combined_input = vec_try_with_capacity!(datetime_data.len() + app_id.len() + 1)?;
        combined_input.extend_from_slice(&datetime_data[..]);
        combined_input.extend_from_slice(app_id);
        combined_input.push(u8::from(get_bool_tag_value!(params, ResetSinceIdRotation)?));

        let hbk = self.dev.keys.unique_id_hbk(&*self.imp.ckdf)?;

        let mut hmac_op = self.imp.hmac.begin(hbk.into(), Digest::Sha256)?;
        hmac_op.update(&combined_input)?;
        let tag = hmac_op.finish()?;
        try_to_vec(&tag[..16])
    }

    #[cfg(test)]
    fn generate_key_default(
        &mut self,
        params: &[KeyParam],
        attestation_key: Option<AttestationKey>,
    ) -> Result<KeyCreationResult, Error> {
        self.generate_key(params, attestation_key, false)
    }

    pub(crate) fn generate_key(
        &mut self,
        params: &[KeyParam],
        attestation_key: Option<AttestationKey>,
        authorize_on_a: bool,
    ) -> Result<KeyCreationResult, Error> {
        match self.start_generate_key(params, attestation_key, authorize_on_a)? {
            KeyGeneration::Done(result) => Ok(result),
            KeyGeneration::Remote(mut remote) => {
                let attestation = remote.attest();
                self.finish_remote_generate_key_result(*remote, attestation)
            }
        }
    }

    /// Start key generation. Remote attestation is returned unfinished so the
    /// relay wait can run without the TA lock.
    pub(crate) fn start_generate_key(
        &mut self,
        params: &[KeyParam],
        attestation_key: Option<AttestationKey>,
        authorize_on_a: bool,
    ) -> Result<KeyGeneration, Error> {
        let generate_timer = GenerateTimer::new();
        // Remote mode: if a remote backend is enabled and attestation is
        // requested, mint the key on the B-side real TEE instead of locally.
        // A caller-selected remote attestation key is passed to B's native
        // generateKey as AttestationKey. Local issuers keep the local path.
        // No certificate is issued through the ordinary remote SIGN transport.
        //
        // This software-TA path forwards the requested security level to the
        // relay and validates the returned hardware identity. The native B
        // relay selects the corresponding HAL; changing a certificate tag is
        // not a substitute for using that hardware. A native StrongBox/RKP
        // backend, when configured, is selected outside this software-TA path.
        // Without a challenge generation continues locally. A-side
        // authorization and storage remain local for all of these paths.
        let has_challenge = get_opt_tag_value!(params, AttestationChallenge)?.is_some();
        let remote_enabled = self.dev.remote.as_ref().is_some_and(|r| r.enabled());
        let remote_issuer = if has_challenge && remote_enabled {
            if let Some(info) = attestation_key.as_ref() {
                let (blob, _) =
                    self.keyblob_parse_decrypt(&info.key_blob, &info.attest_key_params)?;
                blob.suitable_for(KeyPurpose::AttestKey, self.hw_info.security_level)?;
                if info.issuer_subject_name.is_empty() {
                    return Err(km_err!(InvalidArgument, "empty subject name"));
                }
                match blob.key_material {
                    KeyMaterial::Remote(remote) => Some(device::RemoteAttestationKey {
                        alias: remote.alias,
                        public_key: remote.public_key,
                        issuer_subject_name: info.issuer_subject_name.clone(),
                    }),
                    _ => None,
                }
            } else {
                None
            }
        } else {
            None
        };
        // Resolve once per request, and recheck eligibility inside the TA.
        let a_authorized_signing = has_challenge
            && remote_enabled
            && attestation_key.is_none()
            && authorize_on_a
            && kmr_common::auth_signing::eligible(params);
        // Payment-compatibility requests keep A's authentication policy and are
        // certified locally: A's own keybox signs the chain and A's KeyMint
        // enforces the token the app just produced. Relaying them would make B's
        // physical key authentication-bound, and B cannot accept A's token, so
        // the signature would fail with KEY_USER_NOT_AUTHENTICATED.
        if a_authorized_signing {
            log::info!(
                "event=auth_signing authorization=A signer=A certificate_policy=local auth_type={:?} auth_timeout={:?}",
                get_opt_tag_value!(params, UserAuthType)?,
                get_opt_tag_value!(params, AuthTimeout)?,
            );
        }
        let remote_attest = has_challenge
            && remote_enabled
            && !a_authorized_signing
            && (attestation_key.is_none() || remote_issuer.is_some());
        if remote_attest {
            return self
                .prepare_remote_generate_key(
                    params,
                    attestation_key,
                    remote_issuer,
                    a_authorized_signing,
                    generate_timer,
                )
                .map(|remote| KeyGeneration::Remote(Box::new(remote)));
        }
        self.generate_local_key(params, attestation_key, a_authorized_signing)
            .map(KeyGeneration::Done)
    }

    /// Complete remote key generation with the result of
    /// [`RemoteKeyGeneration::attest`].
    pub(crate) fn finish_remote_generate_key_result(
        &mut self,
        remote: RemoteKeyGeneration,
        attestation: Result<Option<device::RemoteAttestation>, Error>,
    ) -> Result<KeyCreationResult, Error> {
        // `Ok(None)` from the remote backend means it was unavailable; fall
        // back to the local software keybox when `fallback_local` allows.
        if let Some(attestation) = attestation? {
            return self.complete_remote_generate_key(remote, attestation);
        }
        let RemoteKeyGeneration {
            params,
            attestation_key,
            issuer,
            a_authorized_signing,
            ..
        } = remote;
        let params = &params[..];
        {
            let fallback_local = self.dev.remote.as_ref().is_some_and(|r| r.fallback_local());
            if kmr_common::auth_signing::eligible(params) || issuer.is_some() {
                // An authentication-bound or caller-issued attestation requirement must
                // never be satisfied by A's own keybox; only a hardware chain counts.
                return Err(km_err!(
                    UnknownError,
                    "remote attest unavailable for a key that requires a hardware chain"
                ));
            }
            if !fallback_local {
                return Err(km_err!(
                    UnknownError,
                    "remote attest unavailable and local fallback is disabled; \
                     set [local_hw] fallback_local = true to mint plain challenged keys \
                     with A's keybox while the relay is unreachable"
                ));
            }
        }
        self.generate_local_key(params, attestation_key, a_authorized_signing)
    }

    fn generate_local_key(
        &mut self,
        params: &[KeyParam],
        attestation_key: Option<AttestationKey>,
        a_authorized_signing: bool,
    ) -> Result<KeyCreationResult, Error> {
        let (key_material, chars) = self.generate_key_material(params)?;
        self.finish_keyblob_creation(
            params,
            attestation_key,
            chars,
            key_material,
            keyblob::SlotPurpose::KeyGeneration,
            a_authorized_signing.then(read_auth_signing_chain),
        )
    }

    /// Remote-mode key generation: the B-side TEE mints the attestation chain.
    ///
    /// Validates the request and prepares the relay call without contacting
    /// the relay; a hard `Err` is returned only for failures that must not be
    /// masked by the local fallback.
    fn prepare_remote_generate_key(
        &self,
        params: &[KeyParam],
        attestation_key: Option<AttestationKey>,
        remote_issuer: Option<device::RemoteAttestationKey>,
        a_authorized_signing: bool,
        timer: GenerateTimer,
    ) -> Result<RemoteKeyGeneration, Error> {
        // The relay protocol currently carries only EC/RSA. Never let an
        // unsupported family fall through to B's legacy default EC key.
        match tag::get_algorithm(params)? {
            keymint::Algorithm::Ec | keymint::Algorithm::Rsa => {}
            algorithm => {
                return Err(km_err!(
                    UnsupportedAlgorithm,
                    "remote key algorithm {algorithm:?} is not supported"
                ))
            }
        }
        let challenge = get_opt_tag_value!(params, AttestationChallenge)?
            .ok_or_else(|| km_err!(AttestationChallengeMissing, "remote attest needs challenge"))?;
        // Enforce the same challenge-length bound as the local path so the
        // A-side software keymint rejects oversized challenges up front rather
        // than forwarding them and relying on the relay/B-side to refuse.
        if challenge.len() > MAX_ATTESTATION_CHALLENGE_LEN {
            return Err(km_err!(
                InvalidInputLength,
                "attestation challenge too large: {} bytes",
                challenge.len()
            ));
        }
        let app_id = get_opt_tag_value!(params, AttestationApplicationId)?
            .ok_or_else(|| km_err!(AttestationApplicationIdMissing, "remote attest needs appid"))?;
        let serial = get_opt_tag_value!(params, CertificateSerial)?;
        // Derive a stable alias for the remote key from the FULL challenge plus
        // the caller's certificate serial. The relay session is keyed by
        // (device_id, alias), so distinct keys must map to distinct aliases.
        // Hashing only the first 8 challenge bytes made every
        // KeyAttestation-style date-string challenge ("Thu Aug 14 ...") — which
        // share the same 8-byte prefix — collide on one alias; each subsequent
        // attestation then overwrote the server session, so a later TBS signing
        // used a different leaf key than the one the A-side holds ("签名错误").
        let mut seed_input = challenge.clone();
        if a_authorized_signing {
            // A different policy must not reuse an existing auth-bound B alias.
            seed_input.extend_from_slice(b"/auth-a-sign-b/v1");
        }
        if let Some(s) = &serial {
            seed_input.extend_from_slice(s);
        }
        // Mix in the creation datetime so repeated attestations carrying the
        // same date-string challenge (and serial=1) within a day still derive
        // distinct aliases, preventing relay session cross-talk between
        // different keys that would otherwise collide on one alias.
        if let Some(creation) = get_opt_tag_value!(params, CreationDatetime)? {
            seed_input.extend_from_slice(&creation.ms_since_epoch.to_be_bytes());
        }
        // Mix in the requesting security level so a TEE attestation and a
        // StrongBox attestation of the same challenge/serial/creation-time map
        // to distinct relay sessions. Without this the second attestation
        // overwrites the first session and the first key's later sign/decrypt
        // fails with INVALID_KEY_BLOB (the blob was minted by the other HAL).
        seed_input.extend_from_slice(&(self.hw_info.security_level as i32).to_be_bytes());
        if let Some(issuer) = remote_issuer.as_ref() {
            seed_input.extend_from_slice(b"/issuer/");
            seed_input.extend_from_slice(issuer.alias.as_bytes());
        }
        let digest = self_hash_sha256(&seed_input);
        // Use 8 digest bytes (64 bits) for the alias seed so distinct keys with
        // the same challenge+serial+creation-time still map to distinct aliases
        // with negligible collision probability. 32 bits was enough to collide
        // when a caller minted two keys within the same millisecond.
        let alias_seed = u64::from_be_bytes([
            digest[0], digest[1], digest[2], digest[3], digest[4], digest[5], digest[6], digest[7],
        ]);
        let alias = format!("ommega-remote-{:016x}", alias_seed);
        // Forward the caller's CERTIFICATE_SERIAL when present; otherwise use the
        // AOSP default of 1. A value derived from the challenge and alias would be
        // recomputable offline from public request inputs and would therefore
        // identify this implementation, while the local attestation arm already
        // mints serial 1 because keystore2 never sets the tag.
        let effective_serial = effective_remote_serial(serial.map(Vec::as_slice));
        let mut remote_params = extract_remote_attest_params(params);
        if a_authorized_signing {
            // The attestation record describes the key, not how A authorized its
            // use, so the caller's authentication parameters are forwarded
            // unchanged: an auth-bound key must show USER_AUTH_TYPE/AUTH_TIMEOUT
            // and must not claim NO_AUTH_REQUIRED. Rewriting them here produced a
            // certificate that disagreed with KeyInfo, which relying apps treat
            // as a tampered keystore (Paytm's UPI key is exactly that shape).
            log::info!(
                "event=auth_signing authorization=A signer=B certificate_policy=request auth_type={:?} auth_timeout={:?}",
                get_opt_tag_value!(params, UserAuthType)?,
                get_opt_tag_value!(params, AuthTimeout)?,
            );
        }
        remote_params.attestation_key = remote_issuer.clone();
        // Tag the relay-minted chain with the requesting security level so a
        // STRONGBOX request is not misreported as TEE by the relay's default.
        remote_params.security_level = Some(self.hw_info.security_level as i32);

        // Validate generation parameters before any relay work; invalid input
        // must not become a physical B-side algorithm experiment.
        let (chars, _) = tag::extract_key_gen_characteristics(
            self.secure_storage_available(),
            params,
            self.hw_info.security_level,
        )?;
        let backend = self
            .dev
            .remote
            .as_ref()
            .ok_or_else(|| km_err!(UnknownError, "remote backend not configured"))?;
        Ok(RemoteKeyGeneration {
            backend: Arc::clone(backend),
            params: params.to_vec(),
            attestation_key,
            issuer: remote_issuer,
            a_authorized_signing,
            challenge: challenge.clone(),
            app_id: app_id.clone(),
            alias,
            serial: effective_serial.map(<[u8]>::to_vec),
            remote_params,
            chars,
            phase_start: Instant::now(),
            http_us: 0,
            _timer: timer,
        })
    }

    /// Validate a returned remote attestation and seal the remote keyblob.
    fn complete_remote_generate_key(
        &mut self,
        remote: RemoteKeyGeneration,
        remote_attestation: device::RemoteAttestation,
    ) -> Result<KeyCreationResult, Error> {
        let RemoteKeyGeneration {
            params,
            issuer,
            challenge,
            app_id,
            alias,
            remote_params,
            mut chars,
            phase_start,
            http_us,
            ..
        } = remote;
        let (params, challenge, app_id) = (&params[..], &challenge[..], &app_id[..]);
        let attestation_key = issuer.as_ref();
        let validate_start = Instant::now();
        let relay_latency_ms = remote_attestation.relay_latency_ms;
        let remote_profile = remote_attestation.profile;
        if remote_profile.profile_version != self.aidl_version as i32 {
            return Err(km_err!(
                VerificationFailed,
                "remote/local KeyMint identity mismatch: remote={} local={}",
                remote_profile.profile_version,
                self.aidl_version as i32
            ));
        }
        if remote_profile.interface_version * 100 != remote_profile.profile_version {
            return Err(km_err!(
                VerificationFailed,
                "remote KeyMint interface/profile version mismatch"
            ));
        }
        let chain = remote_attestation.cert_chain;
        let effective_security_level = remote_attestation
            .effective_security_level
            .unwrap_or(self.hw_info.security_level);
        // A physical KeyMint never serves a StrongBox request from the TEE, so
        // the remote result must report exactly the requested level.
        if effective_security_level != self.hw_info.security_level {
            return Err(km_err!(
                VerificationFailed,
                "unsupported remote attestation security-level downgrade"
            ));
        }
        if chain.is_empty() {
            return Err(km_err!(
                VerificationFailed,
                "remote returned an empty certificate chain"
            ));
        }

        crate::cert::validate_remote_chain(&chain)?;

        // Derive the remote key's public key (SPKI) from the leaf certificate.
        let leaf_der = &chain[0];
        let leaf = x509_cert::Certificate::from_der(leaf_der)
            .map_err(|e| km_err!(UnknownError, "parse remote leaf cert: {e:?}"))?;
        crate::cert::validate_remote_attestation(
            leaf_der,
            challenge,
            app_id,
            effective_security_level,
            &remote_params,
        )?;
        if let Some(issuer) = attestation_key {
            crate::cert::validate_remote_delegation(&chain, issuer)?;
        }
        if params
            .iter()
            .any(|p| matches!(p, KeyParam::Purpose(KeyPurpose::AttestKey)))
        {
            crate::cert::validate_native_attestation_issuer(leaf_der)?;
        }
        let public_key = leaf
            .tbs_certificate()
            .subject_public_key_info()
            .to_der()
            .map_err(|e| km_err!(UnknownError, "encode remote SPKI: {e:?}"))?;

        // The prevalidated characteristics are retained; B must not silently
        // change the requested policy after returning a valid signature.
        self.add_keymint_tags(&mut chars, KeyOrigin::Generated, effective_security_level)?;
        let root_of_trust = crate::cert::parse_remote_root_of_trust(leaf_der)?;
        if let Some(rot) = root_of_trust.as_ref() {
            if rot.attestation_version != remote_profile.profile_version
                || rot.keymaster_version != remote_profile.profile_version
            {
                return Err(km_err!(
                    VerificationFailed,
                    "remote attestation record version mismatch: profile={} attest={} keymaster={}",
                    remote_profile.profile_version,
                    rot.attestation_version,
                    rot.keymaster_version
                ));
            }
            if let Some(versions) = self.remote_version_tags(effective_security_level)? {
                if rot.os_version != Some(versions.os_version)
                    || rot.os_patchlevel != Some(versions.os_patchlevel)
                    || rot.vendor_patchlevel != versions.vendor_patchlevel
                    || rot.boot_patchlevel != versions.boot_patchlevel
                {
                    return Err(km_err!(
                        VerificationFailed,
                        "remote certificate version tags differ from the current HAL profile"
                    ));
                }
            }
            overlay_remote_version_tags(&mut chars, rot, effective_security_level);
            log::info!(
                "event=remote_attest_identity interface={} hash={} profile={} hardware={} level={:?} strongbox={}",
                remote_profile.interface_version,
                remote_profile.interface_hash,
                remote_profile.profile_version,
                remote_profile.hardware_version,
                remote_profile.security_level,
                remote_profile.has_strongbox
            );
        } else {
            return Err(km_err!(
                VerificationFailed,
                "remote attestation is missing an Android attestation record"
            ));
        }
        let validate_us = validate_start.elapsed().as_micros();
        let remote_key = KeyMaterial::Remote(crypto::RemoteRef {
            alias: alias.clone(),
            public_key,
            root_of_trust,
        });

        // Preserve B's certificate bytes without synthesizing auth metadata.
        // The full chain above is needed to validate delegation. For a
        // caller-provided issuer, KeyCreationResult must return only the child:
        // the caller already has the issuer chain and appends it separately.
        let returned_chain = if attestation_key.is_some() {
            &chain[..1]
        } else {
            &chain[..]
        };
        let mut certificate_chain = Vec::new();
        for der in returned_chain {
            certificate_chain.try_push(keymint::Certificate {
                encoded_certificate: der.clone(),
            })?;
        }

        // Build the keyblob (encrypted, containing the Remote reference).
        let store_start = Instant::now();
        let keyblob = keyblob::PlaintextKeyBlob {
            characteristics: chars
                .iter()
                .filter(|c| c.security_level != SecurityLevel::Keystore)
                .cloned()
                .collect(),
            key_material: remote_key,
        };
        let kek_context = self.dev.keys.kek_context()?;
        let root_kek = self.root_kek(&kek_context)?;
        let hidden = tag::hidden(params, self.root_of_trust()?)?;
        let encrypted_keyblob = keyblob::encrypt(
            self.hw_info.security_level,
            match &mut self.dev.sdd_mgr {
                None => None,
                Some(mr) => Some(&mut **mr),
            },
            &*self.imp.aes,
            &*self.imp.hkdf,
            &mut *self.imp.rng,
            &root_kek,
            &kek_context,
            keyblob,
            hidden,
            keyblob::SlotPurpose::KeyGeneration,
        )?;
        let serialized_keyblob = encrypted_keyblob.into_vec()?;
        let store_us = store_start.elapsed().as_micros();
        log::info!(
            "event=remote_phase http_us={http_us} validate_us={validate_us} store_us={store_us} total_us={}",
            phase_start.elapsed().as_micros()
        );

        if let Some(remote) = self.dev.remote.as_ref() {
            remote.attestation_verified(app_id, relay_latency_ms);
            match self.imp.sha256.hash(&serialized_keyblob) {
                Ok(digest) => remote.register_remote_blob(&alias, &digest),
                Err(e) => {
                    log::warn!("remote blob digest for registration failed: {e:?}")
                }
            }
        }

        Ok(KeyCreationResult {
            key_blob: serialized_keyblob,
            key_characteristics: chars,
            certificate_chain,
        })
    }

    pub(crate) fn generate_key_material(
        &mut self,
        params: &[KeyParam],
    ) -> Result<(KeyMaterial, Vec<KeyCharacteristics>), Error> {
        let (mut chars, keygen_info) = tag::extract_key_gen_characteristics(
            self.secure_storage_available(),
            params,
            self.hw_info.security_level,
        )?;
        self.add_keymint_tags(
            &mut chars,
            KeyOrigin::Generated,
            self.hw_info.security_level,
        )?;
        let key_material = match keygen_info {
            crypto::KeyGenInfo::Aes(variant) => {
                self.imp
                    .aes
                    .generate_key(&mut *self.imp.rng, variant, params)?
            }
            crypto::KeyGenInfo::TripleDes => {
                self.imp.des.generate_key(&mut *self.imp.rng, params)?
            }
            crypto::KeyGenInfo::Hmac(key_size) => {
                self.imp
                    .hmac
                    .generate_key(&mut *self.imp.rng, key_size, params)?
            }
            crypto::KeyGenInfo::Rsa(key_size, pub_exponent) => {
                self.imp
                    .rsa
                    .generate_key(&mut *self.imp.rng, key_size, pub_exponent, params)?
            }
            crypto::KeyGenInfo::NistEc(curve) => {
                self.imp
                    .ec
                    .generate_nist_key(&mut *self.imp.rng, curve, params)?
            }
            crypto::KeyGenInfo::Ed25519 => self
                .imp
                .ec
                .generate_ed25519_key(&mut *self.imp.rng, params)?,
            crypto::KeyGenInfo::X25519 => self
                .imp
                .ec
                .generate_x25519_key(&mut *self.imp.rng, params)?,
            crypto::KeyGenInfo::MlDsa(variant) => {
                self.imp
                    .mldsa
                    .generate_key(&mut *self.imp.rng, variant, params)?
            }
        };
        Ok((key_material, chars))
    }

    pub(crate) fn import_key(
        &mut self,
        params: &[KeyParam],
        key_format: KeyFormat,
        key_data: &[u8],
        attestation_key: Option<AttestationKey>,
        import_type: KeyImport,
    ) -> Result<KeyCreationResult, Error> {
        if !self.in_early_boot && get_bool_tag_value!(params, EarlyBootOnly)? {
            return Err(km_err!(
                EarlyBootEnded,
                "attempt to use EARLY_BOOT key after early boot"
            ));
        }

        let (mut chars, key_material) = tag::extract_key_import_characteristics(
            &self.imp,
            self.secure_storage_available(),
            params,
            self.hw_info.security_level,
            key_format,
            key_data,
        )?;
        match import_type {
            KeyImport::NonWrapped => {
                self.add_keymint_tags(
                    &mut chars,
                    KeyOrigin::Imported,
                    self.hw_info.security_level,
                )?;
            }
            KeyImport::Wrapped => {
                self.add_keymint_tags(
                    &mut chars,
                    KeyOrigin::SecurelyImported,
                    self.hw_info.security_level,
                )?;
            }
        }

        self.finish_keyblob_creation(
            params,
            attestation_key,
            chars,
            key_material,
            keyblob::SlotPurpose::KeyImport,
            None,
        )
    }

    /// Perform common processing for keyblob creation (for both generation and import).
    pub fn finish_keyblob_creation(
        &mut self,
        params: &[KeyParam],
        attestation_key: Option<AttestationKey>,
        chars: Vec<KeyCharacteristics>,
        key_material: KeyMaterial,
        purpose: keyblob::SlotPurpose,
        auth_signing_chain: Option<device::AuthSigningChain>,
    ) -> Result<KeyCreationResult, Error> {
        let keyblob = keyblob::PlaintextKeyBlob {
            // Don't include any `SecurityLevel::Keystore` characteristics in the set that is bound
            // to the key.
            characteristics: chars
                .iter()
                .filter(|c| c.security_level != SecurityLevel::Keystore)
                .cloned()
                .collect(),
            key_material: key_material.clone(),
        };
        let attest_keyblob;
        let mut certificate_chain = Vec::new();
        if let Some(spki) = keyblob.key_material.subject_public_key_info(
            &mut Vec::<u8>::new(),
            &*self.imp.ec,
            &*self.imp.rsa,
            &*self.imp.mldsa,
        )? {
            // Asymmetric keys return the public key inside an X.509 certificate.
            // Need to determine:
            // - a key to sign the cert with (may be absent), together with any associated
            //   cert chain to append
            // - whether to include an attestation extension
            let attest_challenge = get_opt_tag_value!(params, AttestationChallenge)?;

            let signing_info = if let Some(attest_challenge) = attest_challenge {
                // Attestation requested.
                if attest_challenge.len() > MAX_ATTESTATION_CHALLENGE_LEN {
                    return Err(km_err!(
                        InvalidInputLength,
                        "attestation challenge too large: {} bytes",
                        attest_challenge.len()
                    ));
                }
                let attest_app_id = get_opt_tag_value!(params, AttestationApplicationId)?
                    .ok_or_else(|| {
                        km_err!(AttestationApplicationIdMissing, "attestation requested")
                    })?;
                let attestation_info: Option<(&[u8], &[u8])> =
                    Some((attest_challenge, attest_app_id));

                if let Some(attest_keyinfo) = attestation_key.as_ref() {
                    // User-specified attestation key provided.
                    (attest_keyblob, _) = self.keyblob_parse_decrypt(
                        &attest_keyinfo.key_blob,
                        &attest_keyinfo.attest_key_params,
                    )?;
                    attest_keyblob
                        .suitable_for(KeyPurpose::AttestKey, self.hw_info.security_level)?;
                    if attest_keyinfo.issuer_subject_name.is_empty() {
                        return Err(km_err!(InvalidArgument, "empty subject name"));
                    }
                    Some(SigningInfo {
                        attestation_info,
                        signing_key: attest_keyblob.key_material,
                        issuer_subject: attest_keyinfo.issuer_subject_name.clone(),
                        chain: Vec::new(),
                    })
                } else {
                    // Need to use a device key for attestation. Look up the relevant device key and
                    // chain.
                    let which_key = match (
                        get_bool_tag_value!(params, DeviceUniqueAttestation)?,
                        self.is_strongbox(),
                    ) {
                        (false, _) => device::SigningKey::Batch,
                        (true, true) => device::SigningKey::DeviceUnique,
                        (true, false) => {
                            return Err(km_err!(
                                InvalidArgument,
                                "device unique attestation supported only by Strongbox TA"
                            ))
                        }
                    };
                    // Depending on what's going to be signed, allow the implementation to switch
                    // between EC and RSA signing keys if it so chooses.
                    let algo_hint = match &keyblob.key_material {
                        crypto::KeyMaterial::Rsa(_) => device::SigningAlgorithm::Rsa,
                        crypto::KeyMaterial::Ec(_, _, _) => device::SigningAlgorithm::Ec,
                        crypto::KeyMaterial::MlDsa(_, _) => device::SigningAlgorithm::Ec,
                        _ => return Err(km_err!(InvalidArgument, "unexpected key type!")),
                    };

                    let mut info = self.get_signing_info(
                        device::SigningKeyType {
                            which: which_key,
                            algo_hint,
                        },
                        auth_signing_chain,
                    )?;
                    info.attestation_info = attestation_info;
                    Some(info)
                }
            } else {
                // No attestation challenge, so no attestation.
                if attestation_key.is_some() {
                    return Err(km_err!(
                        AttestationChallengeMissing,
                        "got attestation key but no challenge"
                    ));
                }

                // See if the generated key can self-sign.
                let is_signing_key = params.iter().any(|param| {
                    matches!(
                        param,
                        KeyParam::Purpose(KeyPurpose::Sign)
                            | KeyParam::Purpose(KeyPurpose::AttestKey)
                    )
                });
                if is_signing_key {
                    Some(SigningInfo {
                        attestation_info: None,
                        signing_key: key_material,
                        issuer_subject: try_to_vec(tag::get_cert_subject(params)?)?,
                        chain: Vec::new(),
                    })
                } else {
                    None
                }
            };

            // Build the X.509 leaf certificate.
            let spki_der = cert::asn1_der_encode(&spki)
                .map_err(|e| der_err!(e, "failed to encode SubjectPublicKeyInfo"))?;
            let leaf_cert = self.generate_cert(signing_info.clone(), &spki_der, params, &chars)?;
            if signing_info
                .as_ref()
                .is_some_and(|info| info.attestation_info.is_some())
            {
                if let Some(provider) = &self.dev.sign_info {
                    // Charge actual local issuance, including warm keybox caches and
                    // explicit local issuers, before the key can be stored or observed.
                    provider.local_attestation_issued();
                }
            }
            certificate_chain.try_push(leaf_cert)?;

            // Append the rest of the chain.
            if let Some(info) = signing_info {
                for cert in info.chain {
                    certificate_chain.try_push(cert)?;
                }
            }
        }

        // Now build the keyblob.
        let kek_context = self.dev.keys.kek_context()?;
        let root_kek = self.root_kek(&kek_context)?;
        let hidden = tag::hidden(params, self.root_of_trust()?)?;
        let encrypted_keyblob = keyblob::encrypt(
            self.hw_info.security_level,
            match &mut self.dev.sdd_mgr {
                None => None,
                Some(mr) => Some(&mut **mr),
            },
            &*self.imp.aes,
            &*self.imp.hkdf,
            &mut *self.imp.rng,
            &root_kek,
            &kek_context,
            keyblob,
            hidden,
            purpose,
        )?;
        let serialized_keyblob = encrypted_keyblob.into_vec()?;

        Ok(KeyCreationResult {
            key_blob: serialized_keyblob,
            key_characteristics: chars,
            certificate_chain,
        })
    }

    pub(crate) fn import_wrapped_key(
        &mut self,
        wrapped_key_data: &[u8],
        wrapping_key_blob: &[u8],
        masking_key: &[u8],
        unwrapping_params: &[KeyParam],
        password_sid: i64,
        biometric_sid: i64,
    ) -> Result<KeyCreationResult, Error> {
        match self.start_import_wrapped_key(
            wrapped_key_data,
            wrapping_key_blob,
            masking_key,
            unwrapping_params,
            password_sid,
            biometric_sid,
        )? {
            WrappedKeyImport::Done(result) => Ok(result),
            WrappedKeyImport::Remote(remote) => {
                let outcome = remote.execute();
                self.finish_remote_import_wrapped_key_result(*remote, outcome)
            }
        }
    }

    pub(crate) fn start_import_wrapped_key(
        &mut self,
        wrapped_key_data: &[u8],
        wrapping_key_blob: &[u8],
        masking_key: &[u8],
        unwrapping_params: &[KeyParam],
        password_sid: i64,
        biometric_sid: i64,
    ) -> Result<WrappedKeyImport, Error> {
        // Decrypt the wrapping key blob
        let (wrapping_key, _) = self.keyblob_parse_decrypt(wrapping_key_blob, unwrapping_params)?;
        let keyblob::PlaintextKeyBlob {
            characteristics,
            key_material,
        } = wrapping_key;

        // Decode the ASN.1 DER encoded `SecureKeyWrapper`.
        let secure_key_wrapper = SecureKeyWrapper::from_der(wrapped_key_data)
            .map_err(|e| der_err!(e, "failed to parse SecureKeyWrapper"))?;

        if secure_key_wrapper.version != SECURE_KEY_WRAPPER_VERSION {
            return Err(km_err!(
                InvalidArgument,
                "invalid version in Secure Key Wrapper."
            ));
        }

        let wrapping_key_chars =
            tag::characteristics_at(&characteristics, self.hw_info.security_level)?;

        // Decrypt the masked transport key, using an RSA key. (Only RSA wrapping keys are supported
        // by the spec, as RSA is the only algorithm supporting asymmetric decryption.)
        match key_material {
            KeyMaterial::Rsa(key) => {
                // Check the requirements on the wrapping key characteristics
                let decrypt_mode =
                    tag::check_rsa_wrapping_key_params(wrapping_key_chars, unwrapping_params)?;

                // Decrypt the masked and encrypted transport key
                let mut crypto_op = self.imp.rsa.begin_decrypt(key, decrypt_mode)?;
                crypto_op
                    .as_mut()
                    .update(secure_key_wrapper.encrypted_transport_key)?;
                let masked_transport_key = crypto_op.finish()?;
                self.finish_local_import_wrapped_key(
                    wrapped_key_data,
                    &masked_transport_key,
                    masking_key,
                    password_sid,
                    biometric_sid,
                )
                .map(WrappedKeyImport::Done)
            }
            KeyMaterial::Remote(remote_key) => {
                tag::check_rsa_wrapping_key_params(wrapping_key_chars, unwrapping_params)?;
                let decrypt_algorithm =
                    crate::operation::remote_decrypt_algorithm(unwrapping_params)?;
                let backend = self.dev.remote.as_ref().ok_or_else(|| {
                    km_err!(
                        UnknownError,
                        "remote key used but no remote backend configured"
                    )
                })?;
                if !backend.enabled() {
                    return Err(km_err!(UnknownError, "remote backend disabled"));
                }
                let mut alias_seed = [0u8; 8];
                self.imp.rng.fill_bytes(&mut alias_seed);
                let imported_alias =
                    format!("ommega-wrapped-{:016x}", u64::from_be_bytes(alias_seed));
                Ok(WrappedKeyImport::Remote(Box::new(RemoteWrappedKeyImport {
                    backend: Arc::clone(backend),
                    wrapping_alias: remote_key.alias,
                    imported_alias,
                    wrapped_key_data: wrapped_key_data.to_vec(),
                    encrypted_transport_key: secure_key_wrapper.encrypted_transport_key.to_vec(),
                    masking_key: masking_key.to_vec(),
                    unwrapping_params: unwrapping_params.to_vec(),
                    decrypt_algorithm,
                    password_sid,
                    biometric_sid,
                    security_level: self.hw_info.security_level,
                })))
            }
            _ => Err(km_err!(
                InvalidArgument,
                "invalid key algorithm for transport key"
            )),
        }
    }

    pub(crate) fn finish_remote_import_wrapped_key_result(
        &mut self,
        pending: RemoteWrappedKeyImport,
        outcome: Result<RemoteWrappedImportResult, Error>,
    ) -> Result<KeyCreationResult, Error> {
        match outcome? {
            RemoteWrappedImportResult::FallbackTransportKey(masked_transport_key) => self
                .finish_local_import_wrapped_key(
                    &pending.wrapped_key_data,
                    &masked_transport_key,
                    &pending.masking_key,
                    pending.password_sid,
                    pending.biometric_sid,
                ),
            RemoteWrappedImportResult::RemoteKey(imported) => {
                self.seal_remote_imported_wrapped_key(&pending.wrapped_key_data, imported)
            }
        }
    }

    fn seal_remote_imported_wrapped_key(
        &mut self,
        wrapped_key_data: &[u8],
        mut imported: device::RemoteImportedKey,
    ) -> Result<KeyCreationResult, Error> {
        if imported.alias.trim().is_empty() {
            return Err(km_err!(
                UnknownError,
                "remote importWrappedKey returned an empty alias"
            ));
        }
        if imported.characteristics.is_empty() {
            return Err(km_err!(
                UnknownError,
                "remote importWrappedKey returned empty characteristics"
            ));
        }
        let hw_level = self.hw_info.security_level;
        let hw_entry = imported
            .characteristics
            .iter_mut()
            .find(|c| c.security_level == hw_level)
            .ok_or_else(|| {
                km_err!(
                    VerificationFailed,
                    "remote importWrappedKey characteristics missing security level {hw_level:?}"
                )
            })?;
        if !hw_entry
            .authorizations
            .iter()
            .any(|p| matches!(p, KeyParam::Origin(_)))
        {
            hw_entry
                .authorizations
                .try_push(KeyParam::Origin(KeyOrigin::SecurelyImported))?;
        }
        if let Some(versions) = self.remote_version_tags(hw_level)? {
            let check_tag = |actual: Option<u32>, expected: Option<u32>, name: &str| {
                if let (Some(a), Some(e)) = (actual, expected) {
                    if a != e {
                        return Err(km_err!(
                            VerificationFailed,
                            "remote importWrappedKey {name} mismatch: remote={a} expected={e}"
                        ));
                    }
                }
                Ok(())
            };
            let os_ver = get_opt_tag_value!(&hw_entry.authorizations, OsVersion)?.copied();
            let os_pl = get_opt_tag_value!(&hw_entry.authorizations, OsPatchlevel)?.copied();
            let vendor_pl =
                get_opt_tag_value!(&hw_entry.authorizations, VendorPatchlevel)?.copied();
            let boot_pl = get_opt_tag_value!(&hw_entry.authorizations, BootPatchlevel)?.copied();
            check_tag(os_ver, Some(versions.os_version), "os_version")?;
            check_tag(os_pl, Some(versions.os_patchlevel), "os_patchlevel")?;
            check_tag(vendor_pl, versions.vendor_patchlevel, "vendor_patchlevel")?;
            check_tag(boot_pl, versions.boot_patchlevel, "boot_patchlevel")?;
            if os_ver.is_none() {
                hw_entry
                    .authorizations
                    .try_push(KeyParam::OsVersion(versions.os_version))?;
            }
            if os_pl.is_none() {
                hw_entry
                    .authorizations
                    .try_push(KeyParam::OsPatchlevel(versions.os_patchlevel))?;
            }
            if vendor_pl.is_none() {
                if let Some(v) = versions.vendor_patchlevel {
                    hw_entry
                        .authorizations
                        .try_push(KeyParam::VendorPatchlevel(v))?;
                }
            }
            if boot_pl.is_none() {
                if let Some(v) = versions.boot_patchlevel {
                    hw_entry
                        .authorizations
                        .try_push(KeyParam::BootPatchlevel(v))?;
                }
            }
        }
        let public_key = if let Some(leaf_der) = imported.cert_chain.first() {
            let leaf = x509_cert::Certificate::from_der(leaf_der)
                .map_err(|e| km_err!(UnknownError, "parse remote wrapped leaf cert: {e:?}"))?;
            leaf.tbs_certificate()
                .subject_public_key_info()
                .to_der()
                .map_err(|e| km_err!(UnknownError, "encode remote wrapped SPKI: {e:?}"))?
        } else {
            Vec::new()
        };
        let mut certificate_chain = Vec::new();
        for der in imported.cert_chain {
            certificate_chain.try_push(keymint::Certificate {
                encoded_certificate: der,
            })?;
        }
        let secure_key_wrapper = SecureKeyWrapper::from_der(wrapped_key_data)
            .map_err(|e| der_err!(e, "failed to parse SecureKeyWrapper"))?;
        let hidden_params: &[KeyParam] = &secure_key_wrapper.key_description.key_params.auths;
        let hidden = tag::hidden(hidden_params, self.root_of_trust()?)?;
        let keyblob = keyblob::PlaintextKeyBlob {
            characteristics: imported
                .characteristics
                .iter()
                .filter(|c| c.security_level != SecurityLevel::Keystore)
                .cloned()
                .collect(),
            key_material: KeyMaterial::Remote(crypto::RemoteRef {
                alias: imported.alias.clone(),
                public_key,
                root_of_trust: None,
            }),
        };
        let kek_context = self.dev.keys.kek_context()?;
        let root_kek = self.root_kek(&kek_context)?;
        let encrypted_keyblob = keyblob::encrypt(
            hw_level,
            match &mut self.dev.sdd_mgr {
                None => None,
                Some(mr) => Some(&mut **mr),
            },
            &*self.imp.aes,
            &*self.imp.hkdf,
            &mut *self.imp.rng,
            &root_kek,
            &kek_context,
            keyblob,
            hidden,
            keyblob::SlotPurpose::KeyImport,
        )?;
        let serialized_keyblob = encrypted_keyblob.into_vec()?;
        if let Some(remote) = self.dev.remote.as_ref() {
            match self.imp.sha256.hash(&serialized_keyblob) {
                Ok(digest) => remote.register_remote_blob(&imported.alias, &digest),
                Err(e) => {
                    log::warn!("remote blob digest for registration failed: {e:?}")
                }
            }
        }
        Ok(KeyCreationResult {
            key_blob: serialized_keyblob,
            key_characteristics: imported.characteristics,
            certificate_chain,
        })
    }

    fn finish_local_import_wrapped_key(
        &mut self,
        wrapped_key_data: &[u8],
        masked_transport_key: &[u8],
        masking_key: &[u8],
        password_sid: i64,
        biometric_sid: i64,
    ) -> Result<KeyCreationResult, Error> {
        let mut secure_key_wrapper = SecureKeyWrapper::from_der(wrapped_key_data)
            .map_err(|e| der_err!(e, "failed to parse SecureKeyWrapper"))?;
        if secure_key_wrapper.version != SECURE_KEY_WRAPPER_VERSION {
            return Err(km_err!(
                InvalidArgument,
                "invalid version in Secure Key Wrapper."
            ));
        }

        if masked_transport_key.len() != masking_key.len() {
            return Err(km_err!(
                InvalidArgument,
                "masked transport key is {} bytes, but masking key is {} bytes",
                masked_transport_key.len(),
                masking_key.len()
            ));
        }

        let unmasked_transport_key: Vec<u8> = masked_transport_key
            .iter()
            .zip(masking_key)
            .map(|(x, y)| x ^ y)
            .collect();

        let aes_transport_key =
            aes::Key::Aes256(unmasked_transport_key.try_into().map_err(|_e| {
                km_err!(
                    InvalidArgument,
                    "transport key len {} not correct for AES-256 key",
                    masked_transport_key.len()
                )
            })?);

        // Validate the size of the IV and match the `aes::GcmMode` based on the tag size.
        let iv_len = secure_key_wrapper.initialization_vector.len();
        if iv_len != aes::GCM_NONCE_SIZE {
            return Err(km_err!(
                InvalidArgument,
                "IV length is of {} bytes, which should be of {} bytes",
                iv_len,
                aes::GCM_NONCE_SIZE
            ));
        }
        let tag_len = secure_key_wrapper.tag.len();
        let gcm_mode = match tag_len {
            12 => crypto::aes::GcmMode::GcmTag12 {
                nonce: secure_key_wrapper.initialization_vector.try_into()
                .unwrap(/* safe: len checked */),
            },
            13 => crypto::aes::GcmMode::GcmTag13 {
                nonce: secure_key_wrapper.initialization_vector.try_into()
                .unwrap(/* safe: len checked */),
            },
            14 => crypto::aes::GcmMode::GcmTag14 {
                nonce: secure_key_wrapper.initialization_vector.try_into()
                .unwrap(/* safe: len checked */),
            },
            15 => crypto::aes::GcmMode::GcmTag15 {
                nonce: secure_key_wrapper.initialization_vector.try_into()
                .unwrap(/* safe: len checked */),
            },
            16 => crypto::aes::GcmMode::GcmTag16 {
                nonce: secure_key_wrapper.initialization_vector.try_into()
                .unwrap(/* safe: len checked */),
            },
            v => {
                return Err(km_err!(
                    InvalidMacLength,
                    "want 12-16 byte tag for AES-GCM not {} bytes",
                    v
                ))
            }
        };

        // Decrypt the encrypted key to be imported, using the ASN.1 DER (re-)encoding of the key
        // description as the AAD.
        let mut op = self.imp.aes.begin_aead(
            OpaqueOr::Explicit(aes_transport_key),
            gcm_mode,
            crypto::SymmetricOperation::Decrypt,
        )?;
        op.update_aad(
            &cert::asn1_der_encode(&secure_key_wrapper.key_description)
                .map_err(|e| der_err!(e, "failed to re-encode SecureKeyWrapper"))?,
        )?;

        let mut imported_key_data = op.update(secure_key_wrapper.encrypted_key)?;
        imported_key_data.try_extend_from_slice(&op.update(secure_key_wrapper.tag)?)?;
        imported_key_data.try_extend_from_slice(&op.finish()?)?;

        // The `Cow::to_mut()` call will not clone, because `from_der()` invokes
        // `AuthorizationList::decode_value()` which creates the owned variant.
        let imported_key_params: &mut Vec<KeyParam> =
            secure_key_wrapper.key_description.key_params.auths.to_mut();
        if let Some(secure_id) = get_opt_tag_value!(&*imported_key_params, UserSecureId)? {
            let secure_id = *secure_id;
            // If both the Password and Fingerprint bits are set in UserSecureId, the password SID
            // should be used, because biometric auth tokens contain both password and fingerprint
            // SIDs, but password auth tokens only contain the password SID.
            if (secure_id & (HardwareAuthenticatorType::Password as u64)
                == (HardwareAuthenticatorType::Password as u64))
                && (secure_id & (HardwareAuthenticatorType::Fingerprint as u64)
                    == (HardwareAuthenticatorType::Fingerprint as u64))
            {
                imported_key_params
                    .retain(|key_param| !matches!(key_param, KeyParam::UserSecureId(_)));
                imported_key_params.try_push(KeyParam::UserSecureId(password_sid as u64))?;
            } else if secure_id & (HardwareAuthenticatorType::Password as u64)
                == (HardwareAuthenticatorType::Password as u64)
            {
                imported_key_params
                    .retain(|key_param| !matches!(key_param, KeyParam::UserSecureId(_)));
                imported_key_params.try_push(KeyParam::UserSecureId(password_sid as u64))?;
            } else if secure_id & (HardwareAuthenticatorType::Fingerprint as u64)
                == (HardwareAuthenticatorType::Fingerprint as u64)
            {
                imported_key_params
                    .retain(|key_param| !matches!(key_param, KeyParam::UserSecureId(_)));
                imported_key_params.try_push(KeyParam::UserSecureId(biometric_sid as u64))?;
            }
        };

        // There is no way for clients to pass CERTIFICATE_NOT_BEFORE and CERTIFICATE_NOT_AFTER.
        // importWrappedKey must use validity with no well-defined expiration date.
        imported_key_params.try_push(KeyParam::CertificateNotBefore(UNDEFINED_NOT_BEFORE))?;
        imported_key_params.try_push(KeyParam::CertificateNotAfter(UNDEFINED_NOT_AFTER))?;

        self.import_key(
            imported_key_params,
            KeyFormat::try_from(secure_key_wrapper.key_description.key_format).map_err(|_e| {
                km_err!(
                    UnsupportedKeyFormat,
                    "could not convert the provided keyformat {}",
                    secure_key_wrapper.key_description.key_format
                )
            })?,
            &imported_key_data,
            None,
            KeyImport::Wrapped,
        )
    }

    pub(crate) fn upgrade_key(
        &mut self,
        keyblob_to_upgrade: &[u8],
        upgrade_params: Vec<KeyParam>,
    ) -> Result<Vec<u8>, Error> {
        let (mut keyblob, mut modified) =
            match self.keyblob_parse_decrypt_backlevel(keyblob_to_upgrade, &upgrade_params) {
                Ok(result) => (result.keyblob, result.kek_context_is_outdated),
                Err(e) => match e.kind() {
                    ErrorKind::Hal(ErrorCode::KeyRequiresUpgrade, _) => {
                        // Because `keyblob_parse_decrypt_backlevel` explicitly allows back-level
                        // versioned keys, a `KeyRequiresUpgrade` error indicates that the keyblob
                        // looks to be in legacy format.  Try to convert it.
                        let legacy_handler = self.dev.legacy_key.as_mut().ok_or_else(|| {
                            km_err!(KeymintNotConfigured, "no legacy key handler")
                        })?;
                        (
                            legacy_handler.convert_legacy_key(
                                keyblob_to_upgrade,
                                &upgrade_params,
                                self.boot_info.as_ref().ok_or_else(|| {
                                    km_err!(HardwareNotYetAvailable, "no boot info")
                                })?,
                                self.hw_info.security_level,
                            )?,
                            // Force the emission of a new keyblob even if versions are the same.
                            true,
                        )
                    }
                    _ => return Err(e),
                },
            };

        let current = self.current_version_tags(self.hw_info.security_level)?;
        for chars in &mut keyblob.characteristics {
            if chars.security_level != self.hw_info.security_level {
                continue;
            }
            for param in &mut chars.authorizations {
                let replacement = current.iter().flatten().find(|p| p.tag() == param.tag());
                let current_value = match replacement {
                    Some(
                        KeyParam::OsVersion(v)
                        | KeyParam::OsPatchlevel(v)
                        | KeyParam::VendorPatchlevel(v)
                        | KeyParam::BootPatchlevel(v),
                    ) => *v,
                    _ => continue,
                };
                let (stored, field, name) = match param {
                    KeyParam::OsVersion(v) => {
                        (v, crate::versions::VersionField::OsVersion, "OS version")
                    }
                    KeyParam::OsPatchlevel(v) => (
                        v,
                        crate::versions::VersionField::PatchLevel,
                        "OS patchlevel",
                    ),
                    KeyParam::VendorPatchlevel(v) => (
                        v,
                        crate::versions::VersionField::PatchLevel,
                        "vendor patchlevel",
                    ),
                    KeyParam::BootPatchlevel(v) => (
                        v,
                        crate::versions::VersionField::BootPatchLevel,
                        "boot patchlevel",
                    ),
                    _ => continue,
                };
                let before = *stored;
                modified |=
                    crate::versions::upgrade(stored, current_value, field).map_err(|_| {
                        km_err!(
                            InvalidArgument,
                            "refusing to downgrade keyblob {name} from {before} to {current_value}"
                        )
                    })?;
            }
            // Add published version tags on explicit upgrade; never erase a
            // bound optional value because the new profile does not publish it.
            for replacement in current.iter().flatten() {
                if !chars
                    .authorizations
                    .iter()
                    .any(|p| p.tag() == replacement.tag())
                {
                    chars.authorizations.try_push(replacement.clone())?;
                    modified = true;
                }
            }
        }

        if !modified {
            // No upgrade needed, return empty data to indicate existing keyblob can still be used.
            return Ok(Vec::new());
        }

        // Now re-build the keyblob. Use a potentially fresh key encryption key and context, and
        // potentially a new secure deletion secret slot. (The old slot will be released when
        // Keystore performs the corresponding `deleteKey` operation on the old keyblob.)
        // An upgraded remote key keeps the same remote alias; both the old and
        // the new blob digests are tracked until keystore2 deletes each blob.
        let remote_alias = match &keyblob.key_material {
            KeyMaterial::Remote(remote) => Some(remote.alias.clone()),
            _ => None,
        };
        let kek_context = self.dev.keys.kek_context()?;
        let root_kek = self.root_kek(&kek_context)?;
        let hidden = tag::hidden(&upgrade_params, self.root_of_trust()?)?;
        let encrypted_keyblob = keyblob::encrypt(
            self.hw_info.security_level,
            match &mut self.dev.sdd_mgr {
                None => None,
                Some(mr) => Some(&mut **mr),
            },
            &*self.imp.aes,
            &*self.imp.hkdf,
            &mut *self.imp.rng,
            &root_kek,
            &kek_context,
            keyblob,
            hidden,
            keyblob::SlotPurpose::KeyUpgrade,
        )?;
        let serialized_keyblob = encrypted_keyblob.into_vec()?;
        if let (Some(alias), Some(remote)) = (remote_alias, self.dev.remote.as_ref()) {
            match self.imp.sha256.hash(&serialized_keyblob) {
                Ok(digest) => remote.register_remote_blob(&alias, &digest),
                Err(e) => {
                    log::warn!("remote blob digest for registration failed: {e:?}")
                }
            }
        }
        Ok(serialized_keyblob)
    }
}

fn needs_attestation_ids(params: &[KeyParam]) -> bool {
    params.iter().any(|param| {
        matches!(
            param,
            KeyParam::AttestationIdBrand(_)
                | KeyParam::AttestationIdDevice(_)
                | KeyParam::AttestationIdProduct(_)
                | KeyParam::AttestationIdSerial(_)
                | KeyParam::AttestationIdImei(_)
                | KeyParam::AttestationIdSecondImei(_)
                | KeyParam::AttestationIdMeid(_)
                | KeyParam::AttestationIdManufacturer(_)
                | KeyParam::AttestationIdModel(_)
        )
    })
}

/// Effective leaf serial for a relay-minted attestation: the caller's value when
/// present, otherwise the AOSP default of `1` (see `KeyCreationResult.aidl`).
///
/// It must not be derived from public request inputs: such a derivation is
/// recomputable offline and turns the leaf serial into an implementation
/// fingerprint. A constant also keeps the relay-minted leaf consistent with the
/// local arm, which mints the TA default because keystore2 never sets the tag.
fn effective_remote_serial(serial: Option<&[u8]>) -> Option<&[u8]> {
    const DEFAULT_SERIAL: &[u8] = &[1];
    match serial {
        Some(value) if !value.is_empty() => Some(value),
        _ => Some(DEFAULT_SERIAL),
    }
}

/// SHA-256 digest via the `sha2` crate.
fn self_hash_sha256(data: &[u8]) -> Vec<u8> {
    use sha2::{Digest as _, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(data);
    hasher.finalize().to_vec()
}

/// Extracts the A-side key-generation parameters from `params` into a
/// [`device::RemoteAttestParams`] so the B-side TEE mints a key matching what
/// the app requested (not a fixed EC-P256 default).  Mirrors the fields
/// client-a forwards inside `device_attest_context`.
fn extract_remote_attest_params(params: &[KeyParam]) -> device::RemoteAttestParams {
    let mut out = device::RemoteAttestParams::default();
    for p in params {
        match p {
            KeyParam::Algorithm(kmr_wire::keymint::Algorithm::Rsa) => out.key_algorithm = Some(1),
            KeyParam::Algorithm(kmr_wire::keymint::Algorithm::Ec) => out.key_algorithm = Some(3),
            KeyParam::KeySize(KeySizeInBits(bits)) => out.key_size = Some(*bits as i32),
            KeyParam::EcCurve(curve) => out.ec_curve = Some(*curve as i32),
            KeyParam::Purpose(purpose) => out.purpose.push(*purpose as i32),
            KeyParam::Digest(digest) => out.digest.push(*digest as i32),
            KeyParam::RsaOaepMgfDigest(digest) => out.mgf_digest = Some(*digest as i32),
            KeyParam::Padding(padding) => out.padding.push(*padding as i32),
            KeyParam::RsaPublicExponent(exponent) => out.rsa_public_exponent = Some(exponent.0),
            KeyParam::AttestationIdBrand(value) => out.device_properties.push((710, value.clone())),
            KeyParam::AttestationIdDevice(value) => {
                out.device_properties.push((711, value.clone()))
            }
            KeyParam::AttestationIdProduct(value) => {
                out.device_properties.push((712, value.clone()))
            }
            KeyParam::AttestationIdManufacturer(value) => {
                out.device_properties.push((716, value.clone()))
            }
            KeyParam::AttestationIdModel(value) => out.device_properties.push((717, value.clone())),
            KeyParam::CertificateSubject(subject) => {
                out.certificate_subject = Some(subject.clone())
            }
            KeyParam::CertificateNotBefore(date) => {
                out.certificate_not_before_ms = Some(date.ms_since_epoch)
            }
            KeyParam::CertificateNotAfter(date) => {
                out.certificate_not_after_ms = Some(date.ms_since_epoch)
            }
            KeyParam::UsageCountLimit(limit) => out.usage_count_limit = Some(*limit),
            // Transport the original policy. A seals/enforces its authentication
            // requirements; B separates the unlock constraint from HAT-bound
            // authorizations because it cannot validate A's authenticator token.
            KeyParam::UserSecureId(sid) => out.user_auth.push((502, *sid as i64)),
            KeyParam::NoAuthRequired => out.user_auth.push((503, 1)),
            KeyParam::UserAuthType(v) => out.user_auth.push((504, i64::from(*v))),
            KeyParam::AuthTimeout(v) => out.user_auth.push((505, i64::from(*v))),
            KeyParam::AllowWhileOnBody => out.user_auth.push((506, 1)),
            KeyParam::TrustedUserPresenceRequired => out.user_auth.push((507, 1)),
            KeyParam::TrustedConfirmationRequired => out.user_auth.push((508, 1)),
            KeyParam::UnlockedDeviceRequired => out.user_auth.push((509, 1)),
            _ => {}
        }
    }
    out
}
