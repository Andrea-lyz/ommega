use super::*;
use crate::{HardwareInfo, KeyMintHalVersion, KeyMintTa, RpcInfo, RpcInfoV3};
use kmr_wire::keymint::{Algorithm, DateTime, PaddingMode};

// In-process software fixture only: no Binder, HTTP, device files or real TEE.
struct TestKeys;
impl device::RetrieveKeyMaterial for TestKeys {
    fn root_kek(&self, _: &[u8]) -> Result<OpaqueOr<crypto::hmac::Key>, Error> {
        Ok(crypto::hmac::Key::new(vec![0x11; 32]).into())
    }
    fn kak(&self) -> Result<OpaqueOr<aes::Key>, Error> {
        Ok(aes::Key::Aes256([0x22; 32]).into())
    }
}

struct TestAttestIds;
impl device::RetrieveAttestationIds for TestAttestIds {
    fn get(&self) -> Result<crate::AttestationIdInfo, Error> {
        Ok(crate::AttestationIdInfo {
            manufacturer: b"OnePlus".to_vec(),
            ..Default::default()
        })
    }
    fn destroy_all(&mut self) -> Result<(), Error> {
        Ok(())
    }
}

struct TestClock(std::sync::Arc<std::sync::atomic::AtomicI64>);
impl crypto::MonotonicClock for TestClock {
    fn now(&self) -> crypto::MillisecondsSinceEpoch {
        crypto::MillisecondsSinceEpoch(self.0.load(std::sync::atomic::Ordering::SeqCst))
    }
}

type RegisterLog = std::sync::Arc<std::sync::Mutex<Vec<(String, [u8; 32])>>>;
type ReleaseLog = std::sync::Arc<std::sync::Mutex<Vec<[u8; 32]>>>;

#[derive(Default)]
struct TestRemote {
    version_tags: Option<device::KeyMintVersionTags>,
    cert_chain: Option<Vec<Vec<u8>>>,
    expected_purpose: Option<KeyPurpose>,
    expected_purposes: Option<Vec<i32>>,
    expected_issuer: Option<String>,
    unavailable: bool,
    expected_user_auth: Option<Vec<(u32, i64)>>,
    sign_calls: Option<std::sync::Arc<std::sync::atomic::AtomicUsize>>,
    verified_calls: Option<std::sync::Arc<std::sync::atomic::AtomicUsize>>,
    register_log: Option<RegisterLog>,
    release_log: Option<ReleaseLog>,
}
impl device::RemoteBackend for TestRemote {
    fn version_tags(
        &self,
        level: SecurityLevel,
    ) -> Result<Option<device::KeyMintVersionTags>, Error> {
        assert_eq!(level, SecurityLevel::TrustedEnvironment);
        Ok(self.version_tags)
    }

    fn attestation_verified(&self, _: &[u8], _: Option<u64>) {
        if let Some(calls) = &self.verified_calls {
            calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
    }
    fn attest(
        &self,
        _: &[u8],
        _: &[u8],
        _: &str,
        _: Option<&[u8]>,
        params: &device::RemoteAttestParams,
    ) -> Result<Option<device::RemoteAttestation>, Error> {
        if let Some(expected) = &self.expected_user_auth {
            assert_eq!(&params.user_auth, expected);
        }
        let expected_purposes = self
            .expected_purposes
            .clone()
            .unwrap_or_else(|| vec![self.expected_purpose.unwrap_or(KeyPurpose::Sign) as i32]);
        assert_eq!(params.purpose, expected_purposes);
        assert_eq!(
            params
                .attestation_key
                .as_ref()
                .map(|key| key.alias.as_str()),
            self.expected_issuer.as_deref()
        );
        if self.unavailable {
            return Ok(None);
        }
        let cert_chain = self
            .cert_chain
            .as_ref()
            .expect("unexpected remote generation");
        Ok(Some(device::RemoteAttestation {
            cert_chain: cert_chain.clone(),
            relay_latency_ms: None,
            effective_security_level: Some(SecurityLevel::TrustedEnvironment),
            profile: device::RemoteKeyMintProfile {
                interface_version: 5,
                interface_hash: "test".into(),
                profile_version: 500,
                hardware_version: 500,
                security_level: SecurityLevel::TrustedEnvironment,
                has_strongbox: false,
                max_operations: None,
            },
        }))
    }
    fn sign(&self, alias: &str, data: &[u8], algorithm: &str) -> Result<Option<Vec<u8>>, Error> {
        if let Some(calls) = &self.sign_calls {
            assert!(alias.starts_with("ommega-remote-"));
            calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        } else {
            assert_eq!(alias, "test-only", "unexpected remote certificate signing");
        }
        assert_eq!(algorithm, "SHA256withECDSA");
        assert_eq!(data, [1, 2, 3]);
        Ok(Some(vec![1; 64]))
    }
    fn decrypt(&self, _: &str, _: &[u8], _: &str) -> Result<Option<Vec<u8>>, Error> {
        panic!("unexpected decrypt")
    }
    fn agree_key(&self, _: &str, _: &[u8]) -> Result<Option<Vec<u8>>, Error> {
        panic!("unexpected agreement")
    }
    fn enabled(&self) -> bool {
        true
    }
    fn register_remote_blob(&self, alias: &str, blob_digest: &[u8; 32]) {
        if let Some(log) = &self.register_log {
            log.lock().unwrap().push((alias.to_string(), *blob_digest));
        }
    }
    fn release_remote_blob(&self, blob_digest: &[u8; 32]) {
        if let Some(log) = &self.release_log {
            log.lock().unwrap().push(*blob_digest);
        }
    }
}

mod remote_auth;

fn install_remote_sign(ta: &mut KeyMintTa) -> kmr_wire::FinishRequest {
    ta.operations[0] = Some(crate::operation::Operation {
        handle: crate::operation::OpHandle(17),
        aad_allowed: false,
        slot_to_delete: None,
        trusted_conf_data: None,
        auth_info: None,
        crypto_op: crate::operation::CryptoOperation::RemoteSign {
            alias: "test-only".into(),
            algorithm: "SHA256withECDSA".into(),
            data: vec![1, 2],
        },
        input_size: 2,
    });
    kmr_wire::FinishRequest {
        op_handle: 17,
        input: Some(vec![3]),
        signature: None,
        auth_token: None,
        timestamp_token: None,
        confirmation_token: None,
    }
}

#[test]
fn detached_sign_consumes_the_handle_and_does_not_hold_the_ta() {
    let ta = std::sync::Arc::new(std::sync::Mutex::new(test_ta()));
    let task = {
        let mut guard = ta.lock().unwrap();
        let req = install_remote_sign(&mut guard);
        let task = guard.take_unrestricted_remote_sign(&req).unwrap().unwrap();
        assert!(guard.operations[0].is_none());
        assert!(guard.take_unrestricted_remote_sign(&req).is_err());
        task
    };
    let guard = ta
        .try_lock()
        .expect("detached work must not retain TA state");
    // The remote backend is an in-process stub. Completing while the TA is
    // locked proves it does not reacquire that lock to send its request.
    let reply = task.execute();
    assert_eq!(reply.error_code, 0);
    assert!(guard.operations[0].is_none());
}

#[test]
fn trusted_confirmation_sign_retains_the_existing_finish_path() {
    let mut ta = test_ta();
    let req = install_remote_sign(&mut ta);
    ta.operations[0].as_mut().unwrap().trusted_conf_data = Some(vec![]);
    assert!(ta.take_unrestricted_remote_sign(&req).unwrap().is_none());
    assert!(
        ta.operations[0].is_some(),
        "serialized finish still owns its handle"
    );
}

#[test]
fn single_use_remote_sign_retains_deletion_ordering() {
    let mut ta = test_ta();
    let req = install_remote_sign(&mut ta);
    ta.operations[0].as_mut().unwrap().slot_to_delete = Some(keyblob::SecureDeletionSlot(0));
    assert!(ta.take_unrestricted_remote_sign(&req).unwrap().is_none());
    assert!(ta.operations[0].is_some());
}

#[test]
fn oversized_detached_sign_consumes_the_handle_and_rejects_before_io() {
    let mut ta = test_ta();
    let mut req = install_remote_sign(&mut ta);
    req.input = Some(vec![0; 1 << 20]);
    assert!(ta.take_unrestricted_remote_sign(&req).is_err());
    assert!(ta.operations[0].is_none());
}

fn test_ta_with_clock() -> (KeyMintTa, std::sync::Arc<std::sync::atomic::AtomicI64>) {
    test_ta_at_level(SecurityLevel::TrustedEnvironment)
}

fn test_ta_at_level(
    security_level: SecurityLevel,
) -> (KeyMintTa, std::sync::Arc<std::sync::atomic::AtomicI64>) {
    let clock = std::sync::Arc::new(std::sync::atomic::AtomicI64::new(1000));
    let mut ta = KeyMintTa::new_allowing_versions(
        HardwareInfo {
            security_level,
            version_number: 500,
            impl_name: "test",
            author_name: "test",
            unique_id: "test",
        },
        RpcInfo::V3(RpcInfoV3 {
            author_name: "test",
            unique_id: "test",
            fused: false,
            supported_num_of_keys_in_csr: 20,
        }),
        kmr_crypto_ommega::implementation(
            Box::new(kmr_crypto_ommega::rng::OmmegaRng),
            Box::new(TestClock(clock.clone())),
        ),
        device::Implementation {
            keys: Box::new(TestKeys),
            sign_info: None,
            remote: Some(std::sync::Arc::new(TestRemote::default())),
            attest_ids: None,
            sdd_mgr: None,
            bootloader: Box::new(device::BootloaderDone),
            sk_wrapper: None,
            tup: Box::new(device::TrustedPresenceUnsupported),
            legacy_key: None,
            rpc: Box::new(device::NoOpRetrieveRpcArtifacts),
        },
        vec![KeyMintHalVersion::V5],
    );
    assert_eq!(
        ta.process_req(PerformOpReq::SetBootInfo(SetBootInfoRequest {
            verified_boot_state: 0,
            verified_boot_hash: vec![3; 32],
            verified_boot_key: vec![4; 32],
            device_boot_locked: true,
            boot_patchlevel: 20260801,
        }))
        .error_code,
        0
    );
    assert_eq!(
        ta.process_req(PerformOpReq::SetHalInfo(SetHalInfoRequest {
            os_version: 160000,
            os_patchlevel: 202608,
            vendor_patchlevel: 20260801,
        }))
        .error_code,
        0
    );
    (ta, clock)
}

fn test_ta() -> KeyMintTa {
    test_ta_with_clock().0
}

fn key_params(purpose: KeyPurpose) -> Vec<KeyParam> {
    vec![
        KeyParam::Algorithm(Algorithm::Ec),
        KeyParam::EcCurve(EcCurve::P256),
        KeyParam::Purpose(purpose),
        KeyParam::Digest(Digest::Sha256),
        KeyParam::NoAuthRequired,
        KeyParam::CertificateNotBefore(DateTime { ms_since_epoch: 0 }),
        KeyParam::CertificateNotAfter(DateTime {
            ms_since_epoch: 2_000_000_000_000,
        }),
    ]
}

#[test]
fn local_attestation_checks_provisioned_manufacturer_only() {
    let mut ta = test_ta();
    ta.dev.attest_ids = Some(Box::new(TestAttestIds));
    let root = ta
        .generate_key_default(&key_params(KeyPurpose::AttestKey), None)
        .unwrap();
    let issuer = AttestationKey {
        key_blob: root.key_blob.clone(),
        attest_key_params: vec![],
        issuer_subject_name: cert::extract_subject(&root.certificate_chain[0]).unwrap(),
    };
    let mut params = key_params(KeyPurpose::Sign);
    params.extend([
        KeyParam::AttestationChallenge(b"challenge".to_vec()),
        KeyParam::AttestationApplicationId(b"test-app".to_vec()),
        KeyParam::AttestationIdManufacturer(b"Google".to_vec()),
    ]);
    assert!(matches!(
        ta.generate_key_default(&params, Some(issuer.clone()))
            .unwrap_err()
            .kind(),
        ErrorKind::Hal(ErrorCode::CannotAttestIds, _)
    ));
    params.pop();
    let omitted = ta
        .generate_key_default(&params, Some(issuer.clone()))
        .unwrap();
    assert_eq!(
        cert::attestation_manufacturer_for_test(&omitted.certificate_chain[0].encoded_certificate),
        None
    );
    params.push(KeyParam::AttestationIdManufacturer(b"OnePlus".to_vec()));
    let matched = ta.generate_key_default(&params, Some(issuer)).unwrap();
    assert_eq!(
        cert::attestation_manufacturer_for_test(&matched.certificate_chain[0].encoded_certificate),
        Some(b"OnePlus".to_vec())
    );
}

#[test]
fn remote_properties_preserve_requested_values_and_other_key_params() {
    let mut params = key_params(KeyPurpose::Sign);
    params.extend([
        KeyParam::AttestationIdBrand(b"OnePlus".to_vec()),
        KeyParam::AttestationIdDevice(b"OP591BL1".to_vec()),
        KeyParam::AttestationIdProduct(b"PHB110".to_vec()),
        KeyParam::AttestationIdManufacturer(b"OnePlus".to_vec()),
        KeyParam::AttestationIdModel(b"PHB110".to_vec()),
    ]);
    let forwarded = extract_remote_attest_params(&params);
    assert_eq!(
        forwarded.device_properties,
        vec![
            (710, b"OnePlus".to_vec()),
            (711, b"OP591BL1".to_vec()),
            (712, b"PHB110".to_vec()),
            (716, b"OnePlus".to_vec()),
            (717, b"PHB110".to_vec()),
        ]
    );
    assert_eq!(forwarded.purpose, vec![KeyPurpose::Sign as i32]);
    assert_eq!(forwarded.user_auth, vec![(503, 1)]);
}

#[test]
fn remote_properties_keep_absence_subset_and_empty_values() {
    assert!(extract_remote_attest_params(&key_params(KeyPurpose::Sign))
        .device_properties
        .is_empty());
    let forwarded = extract_remote_attest_params(&[
        KeyParam::AttestationIdModel(vec![0, 255, 65]),
        KeyParam::AttestationIdBrand(Vec::new()),
    ]);
    assert_eq!(
        forwarded.device_properties,
        vec![(717, vec![0, 255, 65]), (710, Vec::new())]
    );
}

fn remote_rot() -> crypto::RemoteRootOfTrust {
    crypto::RemoteRootOfTrust {
        verified_boot_key: vec![5; 32],
        device_locked: true,
        verified_boot_state: 0,
        verified_boot_hash: vec![6; 32],
        attestation_version: 500,
        keymaster_version: 500,
        os_version: Some(150000),
        os_patchlevel: Some(202512),
        vendor_patchlevel: Some(20251205),
        boot_patchlevel: Some(20251201),
    }
}

#[test]
fn unchallenged_ec_and_rsa_use_profile_before_first_remote_generation() {
    let versions = device::KeyMintVersionTags {
        os_version: 170000,
        os_patchlevel: 202609,
        vendor_patchlevel: Some(20260901),
        boot_patchlevel: Some(20251201),
    };
    let mut ta = test_ta();
    ta.dev.remote = Some(std::sync::Arc::new(TestRemote {
        version_tags: Some(versions),
        // Any attempt to acquire remote key material in this test panics.
        ..TestRemote::default()
    }));
    for rsa in [false, true] {
        let mut params = key_params(KeyPurpose::Sign);
        if rsa {
            params.retain(|p| !matches!(p, KeyParam::Algorithm(_) | KeyParam::EcCurve(_)));
            params.extend([
                KeyParam::Algorithm(Algorithm::Rsa),
                KeyParam::KeySize(kmr_wire::KeySizeInBits(2048)),
                KeyParam::RsaPublicExponent(kmr_wire::RsaExponent(65537)),
                KeyParam::Padding(PaddingMode::RsaPss),
            ]);
        }
        let key = ta.generate_key_default(&params, None).unwrap();
        let (stored, _) = ta.keyblob_parse_decrypt(&key.key_blob, &[]).unwrap();
        assert!(!matches!(stored.key_material, KeyMaterial::Remote(_)));
        let auths = stored
            .characteristics_at(SecurityLevel::TrustedEnvironment)
            .unwrap();
        for tag in [
            KeyParam::OsVersion(170000),
            KeyParam::OsPatchlevel(202609),
            KeyParam::VendorPatchlevel(20260901),
            KeyParam::BootPatchlevel(20251201),
        ] {
            assert!(auths.contains(&tag), "missing {tag:?}, rsa={rsa}");
        }
        assert_eq!(
            ta.get_key_characteristics(&key.key_blob, vec![], vec![])
                .unwrap(),
            stored.characteristics
        );
        // An explicit upgrade must not switch the metadata back to A's dates.
        assert!(ta.upgrade_key(&key.key_blob, vec![]).unwrap().is_empty());
    }
    // The profile changes only new key authorizations, never boot/RoT state.
    assert_eq!(ta.boot_info.as_ref().unwrap().boot_patchlevel, 20260801);
    assert_eq!(ta.hal_info.as_ref().unwrap().os_version, 160000);
}

#[test]
fn absent_remote_partition_tags_are_not_filled_from_local_boot_info() {
    let mut ta = test_ta();
    ta.dev.remote = Some(std::sync::Arc::new(TestRemote {
        version_tags: Some(device::KeyMintVersionTags {
            os_version: 170000,
            os_patchlevel: 202609,
            vendor_patchlevel: None,
            boot_patchlevel: None,
        }),
        ..TestRemote::default()
    }));
    let key = ta
        .generate_key_default(&key_params(KeyPurpose::Sign), None)
        .unwrap();
    let (stored, _) = ta.keyblob_parse_decrypt(&key.key_blob, &[]).unwrap();
    let auths = stored
        .characteristics_at(SecurityLevel::TrustedEnvironment)
        .unwrap();
    assert!(!auths.iter().any(|tag| matches!(
        tag,
        KeyParam::BootPatchlevel(_) | KeyParam::VendorPatchlevel(_)
    )));
}

#[test]
fn legacy_remote_and_disabled_remote_keep_configured_version_tags() {
    for disabled in [false, true] {
        let mut ta = test_ta();
        if disabled {
            ta.dev.remote = None;
        }
        let key = ta
            .generate_key_default(&key_params(KeyPurpose::Sign), None)
            .unwrap();
        let (stored, _) = ta.keyblob_parse_decrypt(&key.key_blob, &[]).unwrap();
        assert!(stored
            .characteristics_at(SecurityLevel::TrustedEnvironment)
            .unwrap()
            .contains(&KeyParam::BootPatchlevel(20260801)));
    }
}

#[test]
fn import_and_existing_blob_upgrade_share_profile_without_changing_key_material() {
    let mut ta = test_ta();
    let params = vec![
        KeyParam::Algorithm(Algorithm::Aes),
        KeyParam::KeySize(kmr_wire::KeySizeInBits(256)),
        KeyParam::Purpose(KeyPurpose::Encrypt),
        KeyParam::NoAuthRequired,
    ];
    let old = ta
        .import_key(
            &params,
            KeyFormat::Raw,
            &[7; 32],
            None,
            KeyImport::NonWrapped,
        )
        .unwrap();
    let (before, _) = ta.keyblob_parse_decrypt(&old.key_blob, &[]).unwrap();
    ta.dev.remote = Some(std::sync::Arc::new(TestRemote {
        version_tags: Some(device::KeyMintVersionTags {
            os_version: 170000,
            os_patchlevel: 202609,
            vendor_patchlevel: None,
            boot_patchlevel: None,
        }),
        ..TestRemote::default()
    }));
    let imported = ta
        .import_key(
            &params,
            KeyFormat::Raw,
            &[7; 32],
            None,
            KeyImport::NonWrapped,
        )
        .unwrap();
    let upgraded = ta.upgrade_key(&old.key_blob, vec![]).unwrap();
    assert!(!upgraded.is_empty());
    let (after, _) = ta.keyblob_parse_decrypt(&upgraded, &[]).unwrap();
    let (new, _) = ta.keyblob_parse_decrypt(&imported.key_blob, &[]).unwrap();
    assert_eq!(before.key_material, after.key_material);
    let upgraded_auths = after
        .characteristics_at(SecurityLevel::TrustedEnvironment)
        .unwrap();
    let new_auths = new
        .characteristics_at(SecurityLevel::TrustedEnvironment)
        .unwrap();
    assert!(upgraded_auths.contains(&KeyParam::OsVersion(170000)));
    assert!(upgraded_auths.contains(&KeyParam::OsPatchlevel(202609)));
    // Unknown current partition values must not erase a previously bound SPL.
    for bound in [
        KeyParam::VendorPatchlevel(20260801),
        KeyParam::BootPatchlevel(20260801),
    ] {
        assert!(upgraded_auths.contains(&bound));
        assert!(!new_auths.contains(&bound));
    }
    let without_partitions = |auths: &[KeyParam]| {
        auths
            .iter()
            .filter(|p| {
                !matches!(
                    p,
                    KeyParam::VendorPatchlevel(_) | KeyParam::BootPatchlevel(_)
                )
            })
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(
        without_partitions(upgraded_auths),
        without_partitions(new_auths)
    );
    assert!(ta.upgrade_key(&upgraded, vec![]).unwrap().is_empty());
    assert_eq!(ta.boot_info.as_ref().unwrap().boot_patchlevel, 20260801);
}

#[test]
fn unchallenged_auth_bound_generation_stays_local() {
    let mut ta = test_ta();
    let mut params = key_params(KeyPurpose::Sign);
    params.retain(|p| !matches!(p, KeyParam::NoAuthRequired));
    params.extend([
        KeyParam::UserSecureId(42),
        KeyParam::UserAuthType(HardwareAuthenticatorType::Password as u32),
        KeyParam::AuthTimeout(5),
        KeyParam::UnlockedDeviceRequired,
    ]);
    params.push(KeyParam::AttestationApplicationId(b"test-app".to_vec()));

    // A request without a challenge must not acquire a remote key.
    let key = ta.generate_key_default(&params, None).unwrap();
    let (stored, _) = ta.keyblob_parse_decrypt(&key.key_blob, &[]).unwrap();
    assert!(!matches!(stored.key_material, KeyMaterial::Remote(_)));
}

#[test]
fn remote_key_cannot_issue_certificates_via_the_sign_transport() {
    let ta = test_ta();
    let error = ta
        .sign_cert_data(
            KeyMaterial::Remote(crypto::RemoteRef {
                alias: "legacy-attest-key".into(),
                public_key: vec![],
                root_of_trust: Some(remote_rot()),
            }),
            b"child TBS",
        )
        .unwrap_err();
    assert!(matches!(
        error.kind(),
        ErrorKind::Hal(ErrorCode::IncompatiblePurpose, _)
    ));
}

struct DelegationFixture {
    ta: KeyMintTa,
    issuer: AttestationKey,
    issuer_alias: String,
    params: Vec<KeyParam>,
    chain: Vec<Vec<u8>>,
    batch_chain: Vec<Vec<u8>>,
}

impl DelegationFixture {
    fn new() -> Self {
        Self::with_rsa_issuer(false)
    }

    fn with_rsa_issuer(rsa: bool) -> Self {
        Self::with_child_policy(rsa, |_| {})
    }

    fn with_child_policy(rsa: bool, adjust: impl FnOnce(&mut Vec<KeyParam>)) -> Self {
        let mut ta = test_ta();
        let root_params = key_params(KeyPurpose::AttestKey);
        let root = ta.generate_key_default(&root_params, None).unwrap();
        let root_info = AttestationKey {
            key_blob: root.key_blob.clone(),
            attest_key_params: vec![],
            issuer_subject_name: cert::extract_subject(&root.certificate_chain[0]).unwrap(),
        };
        let mut parent_params = key_params(KeyPurpose::AttestKey);
        if rsa {
            parent_params.retain(|p| !matches!(p, KeyParam::Algorithm(_) | KeyParam::EcCurve(_)));
            parent_params.extend([
                KeyParam::Algorithm(Algorithm::Rsa),
                KeyParam::KeySize(kmr_wire::KeySizeInBits(2048)),
                KeyParam::RsaPublicExponent(kmr_wire::RsaExponent(65537)),
            ]);
        }
        parent_params.extend([
            KeyParam::AttestationChallenge(b"parent-challenge".to_vec()),
            KeyParam::AttestationApplicationId(b"test-app".to_vec()),
        ]);
        let parent = ta
            .generate_key_default(&parent_params, Some(root_info.clone()))
            .unwrap();
        let subject = cert::extract_subject(&parent.certificate_chain[0]).unwrap();
        let parent_chain: Vec<_> = parent
            .certificate_chain
            .iter()
            .chain(&root.certificate_chain)
            .map(|cert| cert.encoded_certificate.clone())
            .collect();
        ta.dev.remote = Some(std::sync::Arc::new(TestRemote {
            cert_chain: Some(parent_chain.clone()),
            expected_purpose: Some(KeyPurpose::AttestKey),
            ..TestRemote::default()
        }));
        let remote_parent = ta.generate_key_default(&parent_params, None).unwrap();
        let (stored, _) = ta
            .keyblob_parse_decrypt(&remote_parent.key_blob, &[])
            .unwrap();
        let KeyMaterial::Remote(reference) = stored.key_material else {
            panic!("remote parent")
        };
        let issuer_alias = reference.alias;
        let mut params = key_params(KeyPurpose::Sign);
        params.extend([
            KeyParam::AttestationChallenge(b"child-challenge".to_vec()),
            KeyParam::AttestationApplicationId(b"test-app".to_vec()),
        ]);
        adjust(&mut params);
        let physical_child = ta
            .generate_key_default(
                &params,
                Some(AttestationKey {
                    key_blob: parent.key_blob,
                    attest_key_params: vec![],
                    issuer_subject_name: subject.clone(),
                }),
            )
            .unwrap();
        let mut chain: Vec<_> = physical_child
            .certificate_chain
            .into_iter()
            .map(|cert| cert.encoded_certificate)
            .collect();
        chain.extend(parent_chain);
        let batch_child = ta.generate_key_default(&params, Some(root_info)).unwrap();
        let batch_chain: Vec<_> = batch_child
            .certificate_chain
            .into_iter()
            .chain(root.certificate_chain)
            .map(|cert| cert.encoded_certificate)
            .collect();
        let mut fixture = Self {
            ta,
            issuer: AttestationKey {
                key_blob: remote_parent.key_blob,
                attest_key_params: vec![],
                issuer_subject_name: subject,
            },
            issuer_alias,
            params,
            chain,
            batch_chain,
        };
        fixture.response(fixture.chain.clone(), false);
        fixture
    }

    fn response(&mut self, chain: Vec<Vec<u8>>, unavailable: bool) {
        self.ta.dev.remote = Some(std::sync::Arc::new(TestRemote {
            cert_chain: Some(chain),
            expected_issuer: Some(self.issuer_alias.clone()),
            unavailable,
            ..TestRemote::default()
        }));
    }

    fn generate(&mut self) -> Result<KeyCreationResult, Error> {
        self.ta
            .generate_key_default(&self.params, Some(self.issuer.clone()))
    }
}

#[test]
fn native_remote_delegation_returns_only_the_child_certificate() {
    let mut fixture = DelegationFixture::new();
    let result = fixture.generate().unwrap();
    let returned: Vec<_> = result
        .certificate_chain
        .into_iter()
        .map(|cert| cert.encoded_certificate)
        .collect();
    assert_eq!(returned, fixture.chain[..1]);
    // setAttestKeyAlias callers append their existing issuer chain themselves.
    let mut caller_chain = returned;
    caller_chain.extend_from_slice(&fixture.chain[1..]);
    assert_eq!(caller_chain, fixture.chain);
    let (stored, _) = fixture
        .ta
        .keyblob_parse_decrypt(&result.key_blob, &[])
        .unwrap();
    let KeyMaterial::Remote(reference) = stored.key_material else {
        panic!("remote child")
    };
    assert_ne!(reference.alias, fixture.issuer_alias);
}

#[test]
fn remote_generate_registers_the_final_blob_digest() {
    let registered: RegisterLog = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut fixture = DelegationFixture::new();
    fixture.ta.dev.remote = Some(std::sync::Arc::new(TestRemote {
        cert_chain: Some(fixture.chain.clone()),
        expected_issuer: Some(fixture.issuer_alias.clone()),
        register_log: Some(registered.clone()),
        ..TestRemote::default()
    }));
    let result = fixture.generate().unwrap();
    let (stored, _) = fixture
        .ta
        .keyblob_parse_decrypt(&result.key_blob, &[])
        .unwrap();
    let KeyMaterial::Remote(reference) = stored.key_material else {
        panic!("remote child")
    };
    let expected: [u8; 32] = self_hash_sha256(&result.key_blob).try_into().unwrap();
    assert_eq!(
        registered.lock().unwrap().as_slice(),
        &[(reference.alias, expected)]
    );
}

#[test]
fn begin_on_a_remote_key_registers_the_blob_digest() {
    let registered: RegisterLog = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut fixture = DelegationFixture::new();
    // Generate with the plain backend so the registration log starts empty.
    let result = fixture.generate().unwrap();
    fixture.ta.dev.remote = Some(std::sync::Arc::new(TestRemote {
        register_log: Some(registered.clone()),
        ..TestRemote::default()
    }));
    let (stored, _) = fixture
        .ta
        .keyblob_parse_decrypt(&result.key_blob, &[])
        .unwrap();
    let KeyMaterial::Remote(reference) = stored.key_material else {
        panic!("remote child")
    };
    fixture
        .ta
        .begin_operation(
            KeyPurpose::Sign,
            &result.key_blob,
            vec![KeyParam::Digest(Digest::Sha256)],
            None,
        )
        .unwrap();
    let expected: [u8; 32] = self_hash_sha256(&result.key_blob).try_into().unwrap();
    assert_eq!(
        registered.lock().unwrap().as_slice(),
        &[(reference.alias, expected)]
    );
}

#[test]
fn remote_key_upgrade_registers_the_new_blob_digest() {
    let registered: RegisterLog = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut fixture = DelegationFixture::new();
    let result = fixture.generate().unwrap();
    // Newer remote version tags make the stored blob stale so `upgrade_key`
    // emits a fresh blob for the same remote alias.
    fixture.ta.dev.remote = Some(std::sync::Arc::new(TestRemote {
        version_tags: Some(device::KeyMintVersionTags {
            os_version: 160000,
            os_patchlevel: 202608,
            vendor_patchlevel: Some(20260801),
            boot_patchlevel: Some(20260901),
        }),
        register_log: Some(registered.clone()),
        ..TestRemote::default()
    }));
    let upgraded = fixture.ta.upgrade_key(&result.key_blob, vec![]).unwrap();
    assert!(!upgraded.is_empty());
    let (stored, _) = fixture.ta.keyblob_parse_decrypt(&upgraded, &[]).unwrap();
    let KeyMaterial::Remote(reference) = stored.key_material else {
        panic!("remote child")
    };
    let expected: [u8; 32] = self_hash_sha256(&upgraded).try_into().unwrap();
    assert_eq!(
        registered.lock().unwrap().as_slice(),
        &[(reference.alias, expected)]
    );
}

#[test]
fn delete_key_releases_the_blob_digest_even_when_unparseable() {
    let released: ReleaseLog = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut ta = test_ta();
    ta.dev.remote = Some(std::sync::Arc::new(TestRemote {
        release_log: Some(released.clone()),
        ..TestRemote::default()
    }));
    let blob = vec![0xde, 0xad, 0xbe, 0xef];
    ta.delete_key(&blob).unwrap();
    let expected: [u8; 32] = self_hash_sha256(&blob).try_into().unwrap();
    assert_eq!(released.lock().unwrap().as_slice(), &[expected]);
}

#[test]
fn remote_attestation_observer_runs_only_after_chain_validation() {
    let mut fixture = DelegationFixture::new();
    let calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    fixture.ta.dev.remote = Some(std::sync::Arc::new(TestRemote {
        cert_chain: Some(fixture.chain.clone()),
        expected_issuer: Some(fixture.issuer_alias.clone()),
        verified_calls: Some(calls.clone()),
        ..TestRemote::default()
    }));
    fixture.generate().unwrap();
    assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 1);

    fixture.ta.dev.remote = Some(std::sync::Arc::new(TestRemote {
        cert_chain: Some(fixture.batch_chain.clone()),
        expected_issuer: Some(fixture.issuer_alias.clone()),
        verified_calls: Some(calls.clone()),
        ..TestRemote::default()
    }));
    assert!(fixture.generate().is_err());
    assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 1);
}

#[test]
fn remote_certificate_must_match_profile_and_is_returned_byte_exact() {
    let mut fixture = DelegationFixture::new();
    fixture.ta.dev.remote = Some(std::sync::Arc::new(TestRemote {
        version_tags: Some(device::KeyMintVersionTags {
            os_version: 160000,
            os_patchlevel: 202608,
            vendor_patchlevel: Some(20260801),
            boot_patchlevel: Some(20260801),
        }),
        cert_chain: Some(fixture.chain.clone()),
        expected_issuer: Some(fixture.issuer_alias.clone()),
        ..TestRemote::default()
    }));
    fixture
        .ta
        .update_patchlevels(202609, 20260901, 20260901)
        .unwrap();
    let result = fixture.generate().unwrap();
    assert_eq!(
        result.certificate_chain[0].encoded_certificate,
        fixture.chain[0]
    );
    fixture.ta.dev.remote = Some(std::sync::Arc::new(TestRemote {
        version_tags: Some(device::KeyMintVersionTags {
            os_version: 160000,
            os_patchlevel: 202608,
            vendor_patchlevel: Some(20260801),
            boot_patchlevel: Some(20260901),
        }),
        cert_chain: Some(fixture.chain.clone()),
        expected_issuer: Some(fixture.issuer_alias.clone()),
        ..TestRemote::default()
    }));
    assert!(matches!(
        fixture.generate().unwrap_err().kind(),
        ErrorKind::Hal(ErrorCode::KeyRequiresUpgrade, _)
    ));
    let upgraded = fixture
        .ta
        .upgrade_key(&fixture.issuer.key_blob, vec![])
        .unwrap();
    assert!(!upgraded.is_empty());
    fixture.issuer.key_blob = upgraded;
    assert!(matches!(
        fixture.generate().unwrap_err().kind(),
        ErrorKind::Hal(ErrorCode::VerificationFailed, _)
    ));
}

#[test]
fn native_remote_delegation_rejects_an_ignored_issuer() {
    let mut fixture = DelegationFixture::new();
    fixture.response(fixture.batch_chain.clone(), false);
    assert!(matches!(
        fixture.generate().unwrap_err().kind(),
        ErrorKind::Hal(ErrorCode::VerificationFailed, _)
    ));
}

#[test]
fn native_remote_delegation_accepts_a_valid_rsa_issuer_signature() {
    let mut fixture = DelegationFixture::with_rsa_issuer(true);
    let result = fixture.generate().unwrap();
    assert_eq!(result.certificate_chain.len(), 1);
    assert_eq!(
        result.certificate_chain[0].encoded_certificate,
        fixture.chain[0]
    );
}

#[test]
fn native_remote_delegation_requires_the_issuer_chain_for_validation() {
    let mut fixture = DelegationFixture::new();
    fixture.response(fixture.chain[..1].to_vec(), false);
    assert!(matches!(
        fixture.generate().unwrap_err().kind(),
        ErrorKind::Hal(ErrorCode::VerificationFailed, _)
    ));
}

#[test]
fn native_remote_delegation_verifies_the_child_signature() {
    let mut fixture = DelegationFixture::new();
    let mut chain = fixture.chain.clone();
    *chain[0].last_mut().unwrap() ^= 1;
    fixture.response(chain, false);
    assert!(matches!(
        fixture.generate().unwrap_err().kind(),
        ErrorKind::Hal(ErrorCode::VerificationFailed, _)
    ));
}

#[test]
fn unavailable_remote_issuer_never_falls_back_to_local_signing() {
    let mut fixture = DelegationFixture::new();
    fixture.response(vec![], true);
    assert!(matches!(
        fixture.generate().unwrap_err().kind(),
        ErrorKind::Hal(ErrorCode::UnknownError, _)
    ));
}

#[test]
fn local_attestation_child_keeps_local_patchlevels() {
    check_child_versions(false);
}

#[test]
fn local_attestation_child_preserves_user_authentication() {
    check_child_versions(true);
}

fn check_child_versions(auth_bound: bool) {
    let mut ta = test_ta();
    let ordinary_params = key_params(KeyPurpose::Sign);
    let old_key = ta.generate_key_default(&ordinary_params, None).unwrap();
    let (old_blob, _) = ta.keyblob_parse_decrypt(&old_key.key_blob, &[]).unwrap();

    let parent_params = key_params(KeyPurpose::AttestKey);
    let (material, chars) = ta.generate_key_material(&parent_params).unwrap();
    let parent = ta
        .finish_keyblob_creation(
            &parent_params,
            None,
            chars,
            material,
            keyblob::SlotPurpose::KeyGeneration,
            None,
        )
        .unwrap();
    let mut child_params = ordinary_params;
    if auth_bound {
        child_params.retain(|p| !matches!(p, KeyParam::NoAuthRequired));
        child_params.extend([
            KeyParam::UserSecureId(42),
            KeyParam::UserAuthType(HardwareAuthenticatorType::Password as u32),
            KeyParam::AuthTimeout(30),
        ]);
    }
    child_params.push(KeyParam::AttestationChallenge(b"test-challenge".to_vec()));
    child_params.push(KeyParam::AttestationApplicationId(b"test-app".to_vec()));
    let child = ta
        .generate_key_default(
            &child_params,
            Some(AttestationKey {
                key_blob: parent.key_blob,
                attest_key_params: Vec::new(),
                issuer_subject_name: tag::get_cert_subject(&parent_params).unwrap().to_vec(),
            }),
        )
        .unwrap();
    let (stored, _) = ta.keyblob_parse_decrypt(&child.key_blob, &[]).unwrap();
    let reported: Vec<_> = child
        .key_characteristics
        .iter()
        .filter(|c| c.security_level != SecurityLevel::Keystore)
        .cloned()
        .collect();
    assert_eq!(stored.characteristics, reported);
    let cert_rot =
        cert::parse_remote_root_of_trust(&child.certificate_chain[0].encoded_certificate)
            .unwrap()
            .unwrap();
    let auths = tag::characteristics_at(&reported, SecurityLevel::TrustedEnvironment).unwrap();
    for (param, expected) in [
        (KeyParam::OsVersion(cert_rot.os_version.unwrap()), 160000),
        (
            KeyParam::OsPatchlevel(cert_rot.os_patchlevel.unwrap()),
            202608,
        ),
        (
            KeyParam::VendorPatchlevel(cert_rot.vendor_patchlevel.unwrap()),
            20260801,
        ),
        (
            KeyParam::BootPatchlevel(cert_rot.boot_patchlevel.unwrap()),
            20260801,
        ),
    ] {
        assert!(
            auths.contains(&param),
            "certificate tag missing from metadata: {param:?}"
        );
        let value = match param {
            KeyParam::OsVersion(v)
            | KeyParam::OsPatchlevel(v)
            | KeyParam::VendorPatchlevel(v)
            | KeyParam::BootPatchlevel(v) => v,
            _ => unreachable!(),
        };
        assert_eq!(value, expected);
    }
    assert!(auths.contains(&KeyParam::Purpose(KeyPurpose::Sign)));
    assert_eq!(auths.contains(&KeyParam::NoAuthRequired), !auth_bound);
    if auth_bound {
        assert!(auths.contains(&KeyParam::UserSecureId(42)));
        assert!(auths.contains(&KeyParam::UserAuthType(
            HardwareAuthenticatorType::Password as u32
        )));
        assert!(auths.contains(&KeyParam::AuthTimeout(30)));
    }
    let (unchanged, _) = ta.keyblob_parse_decrypt(&old_key.key_blob, &[]).unwrap();
    assert_eq!(unchanged.characteristics, old_blob.characteristics);
    assert_eq!(unchanged.key_material, old_blob.key_material);
}

#[test]
fn operation_limit_mirrors_the_mirrored_implementation() {
    let mut ta = test_ta();
    assert_eq!(ta.operations.len(), 16);
    assert!(ta.set_max_operations(0).is_err());
    assert!(ta.set_max_operations(usize::MAX).is_err());
    ta.set_max_operations(32).unwrap();
    assert_eq!(ta.operations.len(), 32);
}

#[test]
fn relay_leaf_serial_is_the_aosp_default_unless_the_caller_set_it() {
    assert_eq!(effective_remote_serial(None), Some(&[1u8][..]));
    assert_eq!(effective_remote_serial(Some(&[])), Some(&[1u8][..]));
    assert_eq!(
        effective_remote_serial(Some(&[0x2a, 0x01])),
        Some(&[0x2a, 0x01][..])
    );
}

#[test]
fn remote_batch_chain_integrity_is_checked_before_storage() {
    let fixture = DelegationFixture::new();
    cert::validate_remote_chain(&fixture.batch_chain).unwrap();
    for index in 0..fixture.batch_chain.len() {
        let mut broken = fixture.batch_chain.clone();
        *broken[index].last_mut().unwrap() ^= 1;
        assert!(cert::validate_remote_chain(&broken).is_err());
    }
    assert!(cert::validate_remote_chain(&fixture.batch_chain[..1]).is_err());
    let mut reordered = fixture.chain.clone();
    reordered.swap(0, 1);
    assert!(cert::validate_remote_chain(&reordered).is_err());
    let mut ta = test_ta();
    let mut broken = fixture.batch_chain.clone();
    *broken[0].last_mut().unwrap() ^= 1;
    ta.dev.remote = Some(std::sync::Arc::new(TestRemote {
        cert_chain: Some(broken),
        ..TestRemote::default()
    }));
    let err = ta.generate_key_default(&fixture.params, None).unwrap_err();
    assert!(matches!(
        err.kind(),
        ErrorKind::Hal(ErrorCode::VerificationFailed, _)
    ));
}
#[test]
fn unsupported_remote_algorithm_never_defaults_to_ec_or_calls_backend() {
    for variant in [
        kmr_wire::keymint::MlDsaVariant::MlDsa65,
        kmr_wire::keymint::MlDsaVariant::MlDsa87,
    ] {
        let mut ta = test_ta();
        let params = [
            KeyParam::Algorithm(Algorithm::MlDsa),
            KeyParam::MlDsaVariant(variant),
            KeyParam::Purpose(KeyPurpose::Sign),
            KeyParam::NoAuthRequired,
            KeyParam::AttestationChallenge(b"challenge".to_vec()),
            KeyParam::AttestationApplicationId(b"app-id".to_vec()),
        ];
        let error = ta.generate_key_default(&params, None).unwrap_err();
        assert!(matches!(
            error.kind(),
            ErrorKind::Hal(ErrorCode::UnsupportedAlgorithm, _)
        ));
    }
}

fn imported_aes_params() -> Vec<KeyParam> {
    vec![
        KeyParam::Algorithm(Algorithm::Aes),
        KeyParam::KeySize(kmr_wire::KeySizeInBits(256)),
        KeyParam::Purpose(KeyPurpose::Encrypt),
        KeyParam::NoAuthRequired,
    ]
}
fn set_test_remote_versions(ta: &mut KeyMintTa, versions: device::KeyMintVersionTags) {
    ta.dev.remote = Some(std::sync::Arc::new(TestRemote {
        version_tags: Some(versions),
        ..TestRemote::default()
    }));
}
fn fixed_test_versions() -> device::KeyMintVersionTags {
    device::KeyMintVersionTags {
        os_version: 160000,
        os_patchlevel: 202608,
        vendor_patchlevel: Some(20260801),
        boot_patchlevel: Some(20260801),
    }
}
#[test]
fn software_keyblob_older_profile_requires_upgrade_and_preserves_key_material() {
    let mut ta = test_ta();
    let params = imported_aes_params();
    let old = ta
        .import_key(
            &params,
            KeyFormat::Raw,
            &[7; 32],
            None,
            KeyImport::NonWrapped,
        )
        .unwrap();
    let before = ta.keyblob_parse_decrypt(&old.key_blob, &[]).unwrap().0;
    let original_bytes = old.key_blob.clone();
    set_test_remote_versions(
        &mut ta,
        device::KeyMintVersionTags {
            os_version: 170000,
            os_patchlevel: 202609,
            vendor_patchlevel: Some(20260901),
            boot_patchlevel: Some(20260901),
        },
    );
    assert!(matches!(
        ta.keyblob_parse_decrypt(&old.key_blob, &[])
            .unwrap_err()
            .kind(),
        ErrorKind::Hal(ErrorCode::KeyRequiresUpgrade, _)
    ));
    let upgraded = ta.upgrade_key(&old.key_blob, vec![]).unwrap();
    assert!(!upgraded.is_empty());
    let after = ta.keyblob_parse_decrypt(&upgraded, &[]).unwrap().0;
    assert_eq!(before.key_material, after.key_material);
    assert_eq!(original_bytes, old.key_blob);
    assert!(ta.upgrade_key(&upgraded, vec![]).unwrap().is_empty());
}

#[test]
fn software_future_blob_and_explicit_downgrade_fail_without_modifying_input() {
    for which in 0..3 {
        let mut ta = test_ta();
        let params = imported_aes_params();
        let old = ta
            .import_key(
                &params,
                KeyFormat::Raw,
                &[7; 32],
                None,
                KeyImport::NonWrapped,
            )
            .unwrap();
        let original = old.key_blob.clone();
        let mut current = fixed_test_versions();
        match which {
            0 => current.os_version -= 10000,
            1 => current.os_patchlevel -= 1,
            2 => current.vendor_patchlevel = Some(20260701),
            _ => unreachable!(),
        }
        set_test_remote_versions(&mut ta, current);
        assert!(
            matches!(
                ta.keyblob_parse_decrypt(&old.key_blob, &[])
                    .unwrap_err()
                    .kind(),
                ErrorKind::Hal(ErrorCode::InvalidKeyBlob, _)
            ),
            "field={which}"
        );
        assert!(
            matches!(
                ta.upgrade_key(&old.key_blob, vec![]).unwrap_err().kind(),
                ErrorKind::Hal(ErrorCode::InvalidArgument, _)
            ),
            "field={which}"
        );
        assert_eq!(old.key_blob, original);
        set_test_remote_versions(&mut ta, fixed_test_versions());
        assert!(ta.keyblob_parse_decrypt(&original, &[]).is_ok());
    }
}

#[test]
fn software_future_boot_blob_loads_and_upgrade_is_noop() {
    let mut ta = test_ta();
    let old = ta
        .import_key(
            &imported_aes_params(),
            KeyFormat::Raw,
            &[7; 32],
            None,
            KeyImport::NonWrapped,
        )
        .unwrap();
    let original = old.key_blob.clone();
    let mut current = fixed_test_versions();
    current.boot_patchlevel = Some(20260701);
    set_test_remote_versions(&mut ta, current);
    assert!(ta.keyblob_parse_decrypt(&old.key_blob, &[]).is_ok());
    assert!(ta.upgrade_key(&old.key_blob, vec![]).unwrap().is_empty());
    assert_eq!(old.key_blob, original);
}

#[test]
fn software_future_boot_is_retained_while_lower_vendor_patchlevel_upgrades() {
    let mut ta = test_ta();
    let old = ta
        .import_key(
            &imported_aes_params(),
            KeyFormat::Raw,
            &[7; 32],
            None,
            KeyImport::NonWrapped,
        )
        .unwrap();
    let mut current = fixed_test_versions();
    current.vendor_patchlevel = Some(20260901);
    current.boot_patchlevel = Some(20260701);
    set_test_remote_versions(&mut ta, current);
    assert!(matches!(
        ta.keyblob_parse_decrypt(&old.key_blob, &[])
            .unwrap_err()
            .kind(),
        ErrorKind::Hal(ErrorCode::KeyRequiresUpgrade, _)
    ));
    let upgraded = ta.upgrade_key(&old.key_blob, vec![]).unwrap();
    assert!(!upgraded.is_empty());
    let stored = ta.keyblob_parse_decrypt(&upgraded, &[]).unwrap().0;
    let auths = stored
        .characteristics_at(SecurityLevel::TrustedEnvironment)
        .unwrap();
    assert!(auths.contains(&KeyParam::VendorPatchlevel(20260901)));
    assert!(auths.contains(&KeyParam::BootPatchlevel(20260801)));
}

#[test]
fn software_lower_boot_requires_upgrade_and_upgrade_raises_it() {
    let mut ta = test_ta();
    let old = ta
        .import_key(
            &imported_aes_params(),
            KeyFormat::Raw,
            &[7; 32],
            None,
            KeyImport::NonWrapped,
        )
        .unwrap();
    let mut current = fixed_test_versions();
    current.boot_patchlevel = Some(20260901);
    set_test_remote_versions(&mut ta, current);
    assert!(matches!(
        ta.keyblob_parse_decrypt(&old.key_blob, &[])
            .unwrap_err()
            .kind(),
        ErrorKind::Hal(ErrorCode::KeyRequiresUpgrade, _)
    ));
    let upgraded = ta.upgrade_key(&old.key_blob, vec![]).unwrap();
    assert!(!upgraded.is_empty());
    assert!(ta
        .keyblob_parse_decrypt(&upgraded, &[])
        .unwrap()
        .0
        .characteristics_at(SecurityLevel::TrustedEnvironment)
        .unwrap()
        .contains(&KeyParam::BootPatchlevel(20260901)));
}

#[test]
fn software_profile_removal_cannot_delete_bound_partition_authorizations() {
    let mut ta = test_ta();
    let old = ta
        .import_key(
            &imported_aes_params(),
            KeyFormat::Raw,
            &[7; 32],
            None,
            KeyImport::NonWrapped,
        )
        .unwrap();
    set_test_remote_versions(
        &mut ta,
        device::KeyMintVersionTags {
            os_version: 160000,
            os_patchlevel: 202608,
            vendor_patchlevel: None,
            boot_patchlevel: None,
        },
    );
    assert!(ta.upgrade_key(&old.key_blob, vec![]).unwrap().is_empty());
    let stored = ta.keyblob_parse_decrypt(&old.key_blob, &[]).unwrap().0;
    let auths = stored
        .characteristics_at(SecurityLevel::TrustedEnvironment)
        .unwrap();
    assert!(auths.contains(&KeyParam::VendorPatchlevel(20260801)));
    assert!(auths.contains(&KeyParam::BootPatchlevel(20260801)));
}

#[test]
fn software_os_zero_exception_does_not_disable_spl_checks() {
    let mut ta = test_ta();
    let old = ta
        .import_key(
            &imported_aes_params(),
            KeyFormat::Raw,
            &[7; 32],
            None,
            KeyImport::NonWrapped,
        )
        .unwrap();
    let mut versions = fixed_test_versions();
    versions.os_version = 0;
    set_test_remote_versions(&mut ta, versions);
    assert!(matches!(
        ta.keyblob_parse_decrypt(&old.key_blob, &[])
            .unwrap_err()
            .kind(),
        ErrorKind::Hal(ErrorCode::KeyRequiresUpgrade, _)
    ));
    let zero = ta.upgrade_key(&old.key_blob, vec![]).unwrap();
    let stored = ta.keyblob_parse_decrypt(&zero, &[]).unwrap().0;
    assert!(stored
        .characteristics_at(SecurityLevel::TrustedEnvironment)
        .unwrap()
        .contains(&KeyParam::OsVersion(0)));
    versions.os_patchlevel -= 1;
    set_test_remote_versions(&mut ta, versions);
    assert!(matches!(
        ta.upgrade_key(&zero, vec![]).unwrap_err().kind(),
        ErrorKind::Hal(ErrorCode::InvalidArgument, _)
    ));
}

#[test]
fn software_late_upgrade_failure_never_rewrites_the_original_blob() {
    let mut ta = test_ta();
    let old = ta
        .import_key(
            &imported_aes_params(),
            KeyFormat::Raw,
            &[7; 32],
            None,
            KeyImport::NonWrapped,
        )
        .unwrap();
    let original = old.key_blob.clone();
    let before = ta.keyblob_parse_decrypt(&original, &[]).unwrap().0;
    let mut current = fixed_test_versions();
    current.os_version = 170000; // Earlier in the loop this is a legal upgrade.
    current.vendor_patchlevel = Some(20260701); // Later this must reject the batch.
    set_test_remote_versions(&mut ta, current);
    assert!(matches!(
        ta.upgrade_key(&old.key_blob, vec![]).unwrap_err().kind(),
        ErrorKind::Hal(ErrorCode::InvalidArgument, _)
    ));
    assert_eq!(old.key_blob, original);
    set_test_remote_versions(&mut ta, fixed_test_versions());
    let after = ta.keyblob_parse_decrypt(&original, &[]).unwrap().0;
    assert_eq!(before.key_material, after.key_material);
    assert_eq!(before.characteristics, after.characteristics);
}

#[test]
fn software_local_metadata_enforces_the_same_future_version_rule() {
    let mut ta = test_ta();
    ta.dev.remote = None;
    let old = ta
        .import_key(
            &imported_aes_params(),
            KeyFormat::Raw,
            &[7; 32],
            None,
            KeyImport::NonWrapped,
        )
        .unwrap();
    let original = old.key_blob.clone();
    ta.hal_info.as_mut().unwrap().vendor_patchlevel -= 1;
    assert!(matches!(
        ta.keyblob_parse_decrypt(&old.key_blob, &[])
            .unwrap_err()
            .kind(),
        ErrorKind::Hal(ErrorCode::InvalidKeyBlob, _)
    ));
    assert!(matches!(
        ta.upgrade_key(&old.key_blob, vec![]).unwrap_err().kind(),
        ErrorKind::Hal(ErrorCode::InvalidArgument, _)
    ));
    assert_eq!(old.key_blob, original);
}

#[test]
fn signed_wrong_key_family_is_rejected_before_the_success_observer() {
    let mut fixture = DelegationFixture::new();
    let observed = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    fixture
        .params
        .retain(|p| !matches!(p, KeyParam::Algorithm(_) | KeyParam::EcCurve(_)));
    fixture.params.extend([
        KeyParam::Algorithm(Algorithm::Rsa),
        KeyParam::KeySize(kmr_wire::KeySizeInBits(2048)),
        KeyParam::RsaPublicExponent(kmr_wire::RsaExponent(65537)),
        KeyParam::Padding(kmr_wire::keymint::PaddingMode::RsaPkcs115Sign),
    ]);
    fixture.ta.dev.remote = Some(std::sync::Arc::new(TestRemote {
        cert_chain: Some(fixture.batch_chain.clone()),
        verified_calls: Some(observed.clone()),
        ..TestRemote::default()
    }));
    let error = fixture
        .ta
        .generate_key_default(&fixture.params, None)
        .unwrap_err();
    assert!(matches!(
        error.kind(),
        ErrorKind::Hal(ErrorCode::VerificationFailed, _)
    ));
    assert_eq!(observed.load(std::sync::atomic::Ordering::SeqCst), 0);
}

#[test]
fn signed_wrong_curve_cannot_satisfy_a_different_request() {
    let mut fixture = DelegationFixture::new();
    fixture
        .params
        .retain(|p| !matches!(p, KeyParam::EcCurve(_)));
    fixture.params.push(KeyParam::EcCurve(EcCurve::P384));
    fixture.ta.dev.remote = Some(std::sync::Arc::new(TestRemote {
        cert_chain: Some(fixture.batch_chain.clone()),
        ..TestRemote::default()
    }));
    let error = fixture
        .ta
        .generate_key_default(&fixture.params, None)
        .unwrap_err();
    assert!(matches!(
        error.kind(),
        ErrorKind::Hal(ErrorCode::VerificationFailed, _)
    ));
}

#[test]
fn signed_missing_requested_device_property_is_not_synthesized() {
    let mut fixture = DelegationFixture::new();
    fixture
        .params
        .push(KeyParam::AttestationIdModel(b"B-model".to_vec()));
    fixture.ta.dev.remote = Some(std::sync::Arc::new(TestRemote {
        cert_chain: Some(fixture.batch_chain.clone()),
        ..TestRemote::default()
    }));
    let error = fixture
        .ta
        .generate_key_default(&fixture.params, None)
        .unwrap_err();
    assert!(matches!(
        error.kind(),
        ErrorKind::Hal(ErrorCode::VerificationFailed, _)
    ));
}

#[test]
fn invalid_rsa_size_is_rejected_before_any_remote_request() {
    let mut ta = test_ta();
    let params = vec![
        KeyParam::Algorithm(Algorithm::Rsa),
        KeyParam::KeySize(kmr_wire::KeySizeInBits(128)),
        KeyParam::RsaPublicExponent(kmr_wire::RsaExponent(65537)),
        KeyParam::Purpose(KeyPurpose::Sign),
        KeyParam::Digest(Digest::Sha256),
        KeyParam::NoAuthRequired,
        KeyParam::AttestationChallenge(b"request".to_vec()),
        KeyParam::AttestationApplicationId(b"app".to_vec()),
    ];
    // The default mock panics if any request reaches it, so a fabricated remote
    // error cannot stand in for the local validation boundary.
    let error = ta.generate_key_default(&params, None).unwrap_err();
    assert!(matches!(
        error.kind(),
        ErrorKind::Hal(ErrorCode::UnsupportedKeySize, _)
    ));
}

#[test]
fn empty_remote_chain_is_a_protocol_error_not_an_unavailability_fallback() {
    let mut ta = test_ta();
    ta.dev.remote = Some(std::sync::Arc::new(TestRemote {
        cert_chain: Some(vec![]),
        ..TestRemote::default()
    }));
    let mut params = key_params(KeyPurpose::Sign);
    params.extend([
        KeyParam::AttestationChallenge(b"request".to_vec()),
        KeyParam::AttestationApplicationId(b"app".to_vec()),
    ]);
    let error = ta.generate_key_default(&params, None).unwrap_err();
    assert!(matches!(
        error.kind(),
        ErrorKind::Hal(ErrorCode::VerificationFailed, _)
    ));
}

// ---------------------------------------------------------------------
// MIN_SECONDS_BETWEEN_OPS per-key rate limiting.

fn rate_limited_params() -> Vec<KeyParam> {
    let mut params = key_params(KeyPurpose::Sign);
    params.push(KeyParam::MinSecondsBetweenOps(10));
    params
}

fn begin_ec_sign(ta: &mut KeyMintTa, key_blob: &[u8]) -> Result<(), Error> {
    ta.begin_operation(
        KeyPurpose::Sign,
        key_blob,
        vec![KeyParam::Digest(Digest::Sha256)],
        None,
    )
    .map(|_| ())
}

fn expect_hal_error(result: Result<(), Error>, expected: ErrorCode) {
    match result {
        Err(error) => assert!(
            matches!(error.kind(), ErrorKind::Hal(code, _) if *code == expected),
            "expected {expected:?}, got {error:?}"
        ),
        Ok(()) => panic!("expected {expected:?}, got Ok"),
    }
}

#[test]
fn min_seconds_between_ops_rate_limits_second_begin() {
    let (mut ta, clock) = test_ta_with_clock();
    let key = ta
        .generate_key_default(&rate_limited_params(), None)
        .unwrap();

    begin_ec_sign(&mut ta, &key.key_blob).unwrap();
    expect_hal_error(
        begin_ec_sign(&mut ta, &key.key_blob),
        ErrorCode::KeyRateLimitExceeded,
    );

    // Once the 10-second window has elapsed the key can be used again.
    clock.store(1000 + 10_000, std::sync::atomic::Ordering::SeqCst);
    begin_ec_sign(&mut ta, &key.key_blob).unwrap();
}

#[test]
fn min_seconds_between_ops_is_per_key() {
    let (mut ta, _clock) = test_ta_with_clock();
    let key1 = ta
        .generate_key_default(&rate_limited_params(), None)
        .unwrap();
    let key2 = ta
        .generate_key_default(&rate_limited_params(), None)
        .unwrap();

    begin_ec_sign(&mut ta, &key1.key_blob).unwrap();
    // A different key is not affected by the first key's access.
    begin_ec_sign(&mut ta, &key2.key_blob).unwrap();
    expect_hal_error(
        begin_ec_sign(&mut ta, &key1.key_blob),
        ErrorCode::KeyRateLimitExceeded,
    );
    expect_hal_error(
        begin_ec_sign(&mut ta, &key2.key_blob),
        ErrorCode::KeyRateLimitExceeded,
    );
}

fn auth_bound_rate_limited_params() -> Vec<KeyParam> {
    let mut params = rate_limited_params();
    params.retain(|p| !matches!(p, KeyParam::NoAuthRequired));
    params.extend([
        KeyParam::UserSecureId(42),
        KeyParam::UserAuthType(HardwareAuthenticatorType::Fingerprint as u32),
        KeyParam::AuthTimeout(30),
    ]);
    params
}

fn test_auth_token(ta: &KeyMintTa) -> kmr_wire::keymint::HardwareAuthToken {
    let mut token = kmr_wire::keymint::HardwareAuthToken {
        challenge: 0,
        user_id: 42,
        authenticator_id: 42,
        authenticator_type: HardwareAuthenticatorType::Fingerprint,
        timestamp: kmr_wire::secureclock::Timestamp { milliseconds: 1000 },
        mac: vec![],
    };
    token.mac = ta
        .device_hmac(&crate::hardware_auth_token_mac_input(&token).unwrap())
        .unwrap();
    token
}

fn begin_ec_sign_authed(ta: &mut KeyMintTa, key_blob: &[u8]) -> Result<(), Error> {
    ta.begin_operation(
        KeyPurpose::Sign,
        key_blob,
        vec![KeyParam::Digest(Digest::Sha256)],
        Some(test_auth_token(ta)),
    )
    .map(|_| ())
}

#[test]
fn failed_begin_does_not_consume_rate_limit_window() {
    let (mut ta, _clock) = test_ta_with_clock();
    ta.set_device_hmac(Box::new(remote_auth::TestHmac));
    let key = ta
        .generate_key_default(&auth_bound_rate_limited_params(), None)
        .unwrap();

    // A begin missing the required auth token passes the rate-limit check but
    // is rejected by the later authentication check.
    let error = ta
        .begin_operation(
            KeyPurpose::Sign,
            &key.key_blob,
            vec![KeyParam::Digest(Digest::Sha256)],
            None,
        )
        .unwrap_err();
    assert!(matches!(
        error.kind(),
        ErrorKind::Hal(ErrorCode::KeyUserNotAuthenticated, _)
    ));

    // The failed begin recorded no access, so an immediate authenticated
    // begin succeeds...
    begin_ec_sign_authed(&mut ta, &key.key_blob).unwrap();
    // ...and only then does the window apply.
    expect_hal_error(
        begin_ec_sign_authed(&mut ta, &key.key_blob),
        ErrorCode::KeyRateLimitExceeded,
    );
}

#[test]
fn min_seconds_between_ops_table_full_and_expiry() {
    let (mut ta, clock) = test_ta_with_clock();
    let now = clock.load(std::sync::atomic::Ordering::SeqCst);
    for (i, slot) in ta.access_time.iter_mut().enumerate() {
        let mut id = [0u8; 32];
        id[31] = i as u8;
        *slot = Some(crate::AccessTime {
            key_id: crate::KeyId(id),
            last_access_ms: now,
            timeout_secs: 100,
        });
    }
    let key = ta
        .generate_key_default(&rate_limited_params(), None)
        .unwrap();

    // Every slot holds a non-expired entry for a different key.
    expect_hal_error(
        begin_ec_sign(&mut ta, &key.key_blob),
        ErrorCode::TooManyOperations,
    );

    // Once the entries expire their slots are reused.
    clock.store(now + 100_000 + 1, std::sync::atomic::Ordering::SeqCst);
    begin_ec_sign(&mut ta, &key.key_blob).unwrap();
}

#[test]
fn min_seconds_between_ops_rejected_in_strongbox() {
    let (mut ta, _clock) = test_ta_at_level(SecurityLevel::Strongbox);
    let error = ta
        .generate_key_default(&rate_limited_params(), None)
        .unwrap_err();
    assert!(matches!(
        error.kind(),
        ErrorKind::Hal(ErrorCode::InvalidTag, _)
    ));
}

#[test]
fn rate_limited_begin_does_not_consume_max_uses_per_boot() {
    let (mut ta, clock) = test_ta_with_clock();
    let mut params = rate_limited_params();
    params.push(KeyParam::MaxUsesPerBoot(2));
    let key = ta.generate_key_default(&params, None).unwrap();

    // First begin succeeds and records both the use and the access time.
    begin_ec_sign(&mut ta, &key.key_blob).unwrap();
    // A begin inside the rate-limit window is rejected without consuming a use.
    expect_hal_error(
        begin_ec_sign(&mut ta, &key.key_blob),
        ErrorCode::KeyRateLimitExceeded,
    );

    // After the window the key can begin again: this would fail with
    // KeyMaxOpsExceeded if the rejected attempt had consumed a use.
    clock.store(1000 + 10_000, std::sync::atomic::Ordering::SeqCst);
    begin_ec_sign(&mut ta, &key.key_blob).unwrap();

    // Both permitted uses are now consumed; once the window elapses again the
    // next begin exceeds MAX_USES_PER_BOOT.
    clock.store(1000 + 20_000, std::sync::atomic::Ordering::SeqCst);
    expect_hal_error(
        begin_ec_sign(&mut ta, &key.key_blob),
        ErrorCode::KeyMaxOpsExceeded,
    );
}

#[test]
fn early_boot_only_key_rejects_begin_with_early_boot_ended_after_boot() {
    let (mut ta, _clock) = test_ta_with_clock();
    let mut params = key_params(KeyPurpose::Sign);
    params.push(KeyParam::EarlyBootOnly);

    // Before earlyBootEnded, an EARLY_BOOT_ONLY key can be generated and used.
    let early_key = ta.generate_key_default(&params, None).unwrap();
    begin_ec_sign(&mut ta, &early_key.key_blob).unwrap();

    // End early boot.
    let rsp = ta.process_req(kmr_wire::PerformOpReq::DeviceEarlyBootEnded(
        kmr_wire::EarlyBootEndedRequest {},
    ));
    assert_eq!(rsp.error_code, 0);

    // Per AOSP KeyMint VTS, generating an EARLY_BOOT_ONLY key after early boot
    // still succeeds, while begin() on both existing and newly generated keys
    // must fail with EARLY_BOOT_ENDED (-73).
    let post_boot_key = ta.generate_key_default(&params, None).unwrap();
    expect_hal_error(
        begin_ec_sign(&mut ta, &early_key.key_blob),
        ErrorCode::EarlyBootEnded,
    );
    expect_hal_error(
        begin_ec_sign(&mut ta, &post_boot_key.key_blob),
        ErrorCode::EarlyBootEnded,
    );
    // Even with omitted operation parameters, the lifecycle error (-73) takes
    // precedence over missing-digest errors.
    expect_hal_error(
        ta.begin_operation(KeyPurpose::Sign, &post_boot_key.key_blob, vec![], None)
            .map(|_| ()),
        ErrorCode::EarlyBootEnded,
    );
}

#[test]
fn qti_32_slot_profile_survives_17_and_exhausts_before_35() {
    let (mut ta, _clock) = test_ta_with_clock();
    ta.set_max_operations(32).unwrap();
    let key = ta
        .generate_key_default(&key_params(KeyPurpose::Sign), None)
        .unwrap();

    for i in 0..32 {
        begin_ec_sign(&mut ta, &key.key_blob)
            .unwrap_or_else(|e| panic!("operation #{i} should fit in 32-slot QTI table: {e:?}"));
    }
    // Opening a 33rd concurrent operation (< 35) must trigger TOO_MANY_OPERATIONS
    // so keystore2 prunes the oldest handle between 17 and 35.
    expect_hal_error(
        begin_ec_sign(&mut ta, &key.key_blob),
        ErrorCode::TooManyOperations,
    );
}

struct WrappedTestRemote {
    import_calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    decrypt_calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    symmetric_calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    register_log: RegisterLog,
    mode: WrappedMockMode,
    expected_aad: Option<Vec<u8>>,
    expected_data: Option<Vec<u8>>,
}

#[derive(Clone)]
enum WrappedMockMode {
    Primary(Vec<KeyCharacteristics>),
    UnsupportedWithTransportKey(Vec<u8>),
    HalError(ErrorCode),
    PanicOnCall,
}

impl device::RemoteBackend for WrappedTestRemote {
    fn attest(
        &self,
        _: &[u8],
        _: &[u8],
        _: &str,
        _: Option<&[u8]>,
        _: &device::RemoteAttestParams,
    ) -> Result<Option<device::RemoteAttestation>, Error> {
        panic!("unexpected attest")
    }
    fn sign(&self, _: &str, _: &[u8], _: &str) -> Result<Option<Vec<u8>>, Error> {
        panic!("unexpected sign")
    }
    fn decrypt(&self, alias: &str, _: &[u8], algorithm: &str) -> Result<Option<Vec<u8>>, Error> {
        self.decrypt_calls
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        assert_eq!(alias, "remote-wrap-alias");
        assert_eq!(algorithm, "RSA/OAEP/SHA-256/MGF1-SHA1");
        match &self.mode {
            WrappedMockMode::UnsupportedWithTransportKey(k) => Ok(Some(k.clone())),
            _ => panic!("unexpected decrypt call"),
        }
    }
    fn agree_key(&self, _: &str, _: &[u8]) -> Result<Option<Vec<u8>>, Error> {
        panic!("unexpected agree_key")
    }
    fn import_wrapped_key(
        &self,
        req: &device::RemoteImportWrappedKeyRequest,
    ) -> Result<device::RemoteImportWrappedOutcome, Error> {
        self.import_calls
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        assert_eq!(req.wrapping_alias, "remote-wrap-alias");
        assert!(req.imported_alias.starts_with("ommega-wrapped-"));
        match &self.mode {
            WrappedMockMode::Primary(chars) => Ok(device::RemoteImportWrappedOutcome::Imported(
                device::RemoteImportedKey {
                    alias: req.imported_alias.clone(),
                    characteristics: chars.clone(),
                    cert_chain: Vec::new(),
                },
            )),
            WrappedMockMode::UnsupportedWithTransportKey(_) => Ok(
                device::RemoteImportWrappedOutcome::Unsupported("HTTP 404".to_string()),
            ),
            WrappedMockMode::HalError(code) => {
                Err(kmr_common::km_verr!(*code, "mock HAL rejection"))
            }
            WrappedMockMode::PanicOnCall => panic!("remote backend must not be called"),
        }
    }
    fn symmetric_op(
        &self,
        alias: &str,
        purpose: KeyPurpose,
        _: &[KeyParam],
        aad: Option<&[u8]>,
        data: &[u8],
        _: Option<&[u8]>,
    ) -> Result<Option<Vec<u8>>, Error> {
        self.symmetric_calls
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        assert!(alias.starts_with("ommega-wrapped-"));
        if let Some(expected) = &self.expected_aad {
            assert_eq!(aad, Some(expected.as_slice()));
        }
        if let Some(expected) = &self.expected_data {
            assert_eq!(data, expected.as_slice());
        }
        assert!(matches!(purpose, KeyPurpose::Encrypt | KeyPurpose::Sign));
        Ok(Some(vec![0xaa; 16]))
    }
    fn enabled(&self) -> bool {
        true
    }
    fn register_remote_blob(&self, alias: &str, blob_digest: &[u8; 32]) {
        self.register_log
            .lock()
            .unwrap()
            .push((alias.to_string(), *blob_digest));
    }
}

fn seal_remote_wrapping_keyblob(ta: &mut KeyMintTa, alias: &str) -> Vec<u8> {
    let chars = vec![KeyCharacteristics {
        security_level: SecurityLevel::TrustedEnvironment,
        authorizations: vec![
            KeyParam::Algorithm(Algorithm::Rsa),
            KeyParam::KeySize(KeySizeInBits(2048)),
            KeyParam::Purpose(KeyPurpose::WrapKey),
            KeyParam::Padding(PaddingMode::RsaOaep),
            KeyParam::Digest(Digest::Sha256),
            KeyParam::RsaOaepMgfDigest(Digest::Sha1),
            KeyParam::NoAuthRequired,
        ],
    }];
    let keyblob = keyblob::PlaintextKeyBlob {
        characteristics: chars,
        key_material: KeyMaterial::Remote(crypto::RemoteRef {
            alias: alias.to_string(),
            public_key: Vec::new(),
            root_of_trust: None,
        }),
    };
    let kek_context = ta.dev.keys.kek_context().unwrap();
    let root_kek = ta.root_kek(&kek_context).unwrap();
    let hidden = tag::hidden(&[], ta.root_of_trust().unwrap()).unwrap();
    keyblob::encrypt(
        SecurityLevel::TrustedEnvironment,
        None,
        &*ta.imp.aes,
        &*ta.imp.hkdf,
        &mut *ta.imp.rng,
        &root_kek,
        &kek_context,
        keyblob,
        hidden,
        keyblob::SlotPurpose::KeyGeneration,
    )
    .unwrap()
    .into_vec()
    .unwrap()
}

fn build_wrapped_aes256_der(
    ta: &KeyMintTa,
    transport_key: [u8; 32],
    raw_aes_key: [u8; 32],
) -> Vec<u8> {
    let key_desc_der = hex::decode(
        "302e0201033029a1083106020100020101a203020120a30402020100a4053103020101a6053103020140bf8377020500",
    )
    .unwrap();
    let iv = [0x42u8; 12];
    let mut op = ta
        .imp
        .aes
        .begin_aead(
            OpaqueOr::Explicit(aes::Key::Aes256(transport_key)),
            crypto::aes::GcmMode::GcmTag16 { nonce: iv },
            crypto::SymmetricOperation::Encrypt,
        )
        .unwrap();
    op.update_aad(&key_desc_der).unwrap();
    let mut ct_and_tag = op.update(&raw_aes_key).unwrap();
    ct_and_tag.extend_from_slice(&op.finish().unwrap());
    let (enc_key, tag) = ct_and_tag.split_at(32);
    let wrapper = SecureKeyWrapper {
        version: 0,
        encrypted_transport_key: &[0x11; 256],
        initialization_vector: &iv,
        key_description: KeyDescription::from_der(&key_desc_der).unwrap(),
        encrypted_key: enc_key,
        tag,
    };
    wrapper.to_der().unwrap()
}

fn rsa_oaep_unwrapping_params() -> Vec<KeyParam> {
    vec![
        KeyParam::Padding(PaddingMode::RsaOaep),
        KeyParam::Digest(Digest::Sha256),
        KeyParam::RsaOaepMgfDigest(Digest::Sha1),
    ]
}

#[test]
fn extract_remote_attest_params_forwards_usage_count_limit() {
    let params = vec![KeyParam::UsageCountLimit(1)];
    assert_eq!(
        extract_remote_attest_params(&params).usage_count_limit,
        Some(1)
    );
    let params2 = vec![KeyParam::UsageCountLimit(5)];
    assert_eq!(
        extract_remote_attest_params(&params2).usage_count_limit,
        Some(5)
    );
    assert_eq!(extract_remote_attest_params(&[]).usage_count_limit, None);
}

#[test]
fn remote_import_wrapped_key_primary_seals_remote_and_runs_symmetric_op() {
    let mut ta = test_ta();
    let wrapping_blob = seal_remote_wrapping_keyblob(&mut ta, "remote-wrap-alias");
    let wrapped_der = build_wrapped_aes256_der(&ta, [0x55; 32], [0x77; 32]);
    let hw_chars = vec![KeyCharacteristics {
        security_level: SecurityLevel::TrustedEnvironment,
        authorizations: vec![
            KeyParam::Algorithm(Algorithm::Aes),
            KeyParam::KeySize(KeySizeInBits(256)),
            KeyParam::Purpose(KeyPurpose::Encrypt),
            KeyParam::Purpose(KeyPurpose::Decrypt),
            KeyParam::BlockMode(kmr_wire::keymint::BlockMode::Gcm),
            KeyParam::Padding(PaddingMode::None),
            KeyParam::CallerNonce,
            KeyParam::NoAuthRequired,
            KeyParam::Origin(KeyOrigin::SecurelyImported),
        ],
    }];
    let import_calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let decrypt_calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let symmetric_calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let register_log: RegisterLog = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    ta.dev.remote = Some(std::sync::Arc::new(WrappedTestRemote {
        import_calls: import_calls.clone(),
        decrypt_calls: decrypt_calls.clone(),
        symmetric_calls: symmetric_calls.clone(),
        register_log: register_log.clone(),
        mode: WrappedMockMode::Primary(hw_chars),
        expected_aad: Some(b"aad-130".to_vec()),
        expected_data: Some(b"hello-sym".to_vec()),
    }));

    let created = ta
        .import_wrapped_key(
            &wrapped_der,
            &wrapping_blob,
            &[0u8; 32],
            &rsa_oaep_unwrapping_params(),
            -1,
            -1,
        )
        .unwrap();
    assert_eq!(import_calls.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert_eq!(decrypt_calls.load(std::sync::atomic::Ordering::SeqCst), 0);
    assert!(created.certificate_chain.is_empty());
    let (stored, _) = ta.keyblob_parse_decrypt(&created.key_blob, &[]).unwrap();
    assert!(matches!(stored.key_material, KeyMaterial::Remote(_)));
    let expected_digest: [u8; 32] = self_hash_sha256(&created.key_blob).try_into().unwrap();
    assert_eq!(register_log.lock().unwrap()[0].1, expected_digest);

    // Execute remote AES-GCM Encrypt (with AAD + generated caller nonce)
    let begin = ta
        .begin_operation(
            KeyPurpose::Encrypt,
            &created.key_blob,
            vec![
                KeyParam::BlockMode(kmr_wire::keymint::BlockMode::Gcm),
                KeyParam::Padding(PaddingMode::None),
                KeyParam::MacLength(128),
            ],
            None,
        )
        .unwrap();
    assert!(begin
        .params
        .iter()
        .any(|p| matches!(p, KeyParam::Nonce(n) if n.len() == 12)));
    ta.op_update_aad(
        crate::operation::OpHandle(begin.op_handle),
        b"aad-130",
        None,
        None,
    )
    .unwrap();
    ta.op_update(
        crate::operation::OpHandle(begin.op_handle),
        b"hello-",
        None,
        None,
    )
    .unwrap();
    let out = ta
        .op_finish(
            crate::operation::OpHandle(begin.op_handle),
            Some(b"sym"),
            None,
            None,
            None,
            None,
        )
        .unwrap();
    assert_eq!(out, vec![0xaa; 16]);
    assert_eq!(symmetric_calls.load(std::sync::atomic::Ordering::SeqCst), 1);
}

#[test]
fn remote_import_wrapped_key_falls_back_to_decrypt_on_unsupported() {
    let mut ta = test_ta();
    let wrapping_blob = seal_remote_wrapping_keyblob(&mut ta, "remote-wrap-alias");
    let transport_key = [0x55; 32];
    let masking_key = [0x0f; 32];
    let masked: Vec<u8> = transport_key
        .iter()
        .zip(masking_key.iter())
        .map(|(a, b)| a ^ b)
        .collect();
    let wrapped_der = build_wrapped_aes256_der(&ta, transport_key, [0x77; 32]);
    let import_calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let decrypt_calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let symmetric_calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    ta.dev.remote = Some(std::sync::Arc::new(WrappedTestRemote {
        import_calls: import_calls.clone(),
        decrypt_calls: decrypt_calls.clone(),
        symmetric_calls,
        register_log: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
        mode: WrappedMockMode::UnsupportedWithTransportKey(masked),
        expected_aad: None,
        expected_data: None,
    }));

    let created = ta
        .import_wrapped_key(
            &wrapped_der,
            &wrapping_blob,
            &masking_key,
            &rsa_oaep_unwrapping_params(),
            -1,
            -1,
        )
        .unwrap();
    assert_eq!(import_calls.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert_eq!(decrypt_calls.load(std::sync::atomic::Ordering::SeqCst), 1);
    let (stored, _) = ta.keyblob_parse_decrypt(&created.key_blob, &[]).unwrap();
    assert!(matches!(stored.key_material, KeyMaterial::Aes(_)));
    let hw = created
        .key_characteristics
        .iter()
        .find(|c| c.security_level == SecurityLevel::TrustedEnvironment)
        .unwrap();
    assert!(hw
        .authorizations
        .contains(&KeyParam::Origin(KeyOrigin::SecurelyImported)));
}

#[test]
fn remote_import_wrapped_key_does_not_fallback_on_hal_error() {
    let mut ta = test_ta();
    let wrapping_blob = seal_remote_wrapping_keyblob(&mut ta, "remote-wrap-alias");
    let wrapped_der = build_wrapped_aes256_der(&ta, [0x55; 32], [0x77; 32]);
    let import_calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let decrypt_calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    ta.dev.remote = Some(std::sync::Arc::new(WrappedTestRemote {
        import_calls: import_calls.clone(),
        decrypt_calls: decrypt_calls.clone(),
        symmetric_calls: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        register_log: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
        mode: WrappedMockMode::HalError(ErrorCode::InvalidArgument),
        expected_aad: None,
        expected_data: None,
    }));

    expect_hal_error(
        ta.import_wrapped_key(
            &wrapped_der,
            &wrapping_blob,
            &[0u8; 32],
            &rsa_oaep_unwrapping_params(),
            -1,
            -1,
        )
        .map(|_| ()),
        ErrorCode::InvalidArgument,
    );
    assert_eq!(import_calls.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert_eq!(decrypt_calls.load(std::sync::atomic::Ordering::SeqCst), 0);
}

#[test]
fn local_rsa_wrapping_key_import_never_touches_remote_backend() {
    let mut ta = test_ta();
    let import_calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let decrypt_calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    ta.dev.remote = Some(std::sync::Arc::new(WrappedTestRemote {
        import_calls: import_calls.clone(),
        decrypt_calls: decrypt_calls.clone(),
        symmetric_calls: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        register_log: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
        mode: WrappedMockMode::PanicOnCall,
        expected_aad: None,
        expected_data: None,
    }));
    let wrap_params = vec![
        KeyParam::Algorithm(Algorithm::Rsa),
        KeyParam::KeySize(KeySizeInBits(2048)),
        KeyParam::RsaPublicExponent(RsaExponent(65537)),
        KeyParam::Purpose(KeyPurpose::WrapKey),
        KeyParam::Padding(PaddingMode::RsaOaep),
        KeyParam::Digest(Digest::Sha256),
        KeyParam::RsaOaepMgfDigest(Digest::Sha1),
        KeyParam::NoAuthRequired,
    ];
    let wrap_key = ta.generate_key_default(&wrap_params, None).unwrap();
    let (plain, _) = ta.keyblob_parse_decrypt(&wrap_key.key_blob, &[]).unwrap();
    assert!(matches!(plain.key_material, KeyMaterial::Rsa(_)));
    let bad_wrapper = build_wrapped_aes256_der(&ta, [0x55; 32], [0x77; 32]);
    let _ = ta.import_wrapped_key(
        &bad_wrapper,
        &wrap_key.key_blob,
        &[0u8; 32],
        &rsa_oaep_unwrapping_params(),
        -1,
        -1,
    );
    assert_eq!(import_calls.load(std::sync::atomic::Ordering::SeqCst), 0);
    assert_eq!(decrypt_calls.load(std::sync::atomic::Ordering::SeqCst), 0);
}
