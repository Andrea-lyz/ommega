use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

use rsbinder::{Interface, Status};

use super::*;
use crate::{
    android::hardware::security::keymint::SecurityLevel::SecurityLevel,
    android::hardware::security::keymint::Tag::Tag, android::system::keystore2::Domain::Domain,
    android::system::keystore2::IKeystoreOperation::IKeystoreOperation as AospKeystoreOperation,
    android::system::keystore2::KeyDescriptor::KeyDescriptor,
};

pub(super) fn ensure_binder_process_state() {
    let _ = rsbinder::ProcessState::init_default();
}

pub(super) fn sample_key_descriptor() -> KeyDescriptor {
    KeyDescriptor {
        domain: Domain::APP,
        nspace: 7,
        alias: Some("alias".to_string()),
        blob: None,
    }
}

pub(super) fn sample_service_requests() -> Vec<ParsedServiceRequest> {
    vec![
        ParsedServiceRequest::GetSecurityLevel {
            security_level: SecurityLevel::TRUSTED_ENVIRONMENT,
        },
        ParsedServiceRequest::GetKeyEntry {
            key: sample_key_descriptor(),
        },
        ParsedServiceRequest::UpdateSubcomponent {
            key: sample_key_descriptor(),
            public_cert: None,
            certificate_chain: None,
        },
        ParsedServiceRequest::ListEntries {
            domain: Domain::APP,
            nspace: 0,
        },
        ParsedServiceRequest::DeleteKey {
            key: sample_key_descriptor(),
        },
        ParsedServiceRequest::Grant {
            key: sample_key_descriptor(),
            grantee_uid: 12345,
            access_vector: 7,
        },
        ParsedServiceRequest::Ungrant {
            key: sample_key_descriptor(),
            grantee_uid: 12345,
        },
        ParsedServiceRequest::GetNumberOfEntries {
            domain: Domain::APP,
            nspace: 0,
        },
        ParsedServiceRequest::ListEntriesBatched {
            domain: Domain::APP,
            nspace: 0,
            starting_past_alias: Some("alias".to_string()),
        },
        ParsedServiceRequest::GetSupplementaryAttestationInfo {
            tag: Tag::MODULE_HASH,
        },
    ]
}

pub(super) fn disabled_intercept_config() -> config::InterceptConfig {
    config::InterceptConfig {
        get_security_level: false,
        get_key_entry: false,
        update_subcomponent: false,
        list_entries: false,
        delete_key: false,
        grant: false,
        ungrant: false,
        get_number_of_entries: false,
        list_entries_batched: false,
        get_supplementary_attestation_info: false,
    }
}

pub(super) struct TestOperationBackend {
    pub(super) update_output: Vec<u8>,
    pub(super) aborts: Arc<AtomicUsize>,
    pub(super) update_aad_status: Option<Status>,
}

impl Interface for TestOperationBackend {}

impl AospKeystoreOperation for TestOperationBackend {
    fn r#updateAad(&self, _aad_input: &[u8]) -> rsbinder::status::Result<()> {
        match self.update_aad_status.as_ref() {
            Some(status) => Err(status.clone()),
            None => Ok(()),
        }
    }

    fn r#update(&self, _input: &[u8]) -> rsbinder::status::Result<Option<Vec<u8>>> {
        Ok(Some(self.update_output.clone()))
    }

    fn r#finish(
        &self,
        _input: Option<&[u8]>,
        _signature: Option<&[u8]>,
    ) -> rsbinder::status::Result<Option<Vec<u8>>> {
        Ok(Some(self.update_output.clone()))
    }

    fn r#abort(&self) -> rsbinder::status::Result<()> {
        self.aborts.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

pub(super) fn raw_parts(reply: &mut parcel::OwnedReply) -> (*mut u8, usize, *mut usize, usize) {
    (
        reply.data_mut_ptr(),
        reply.data_size(),
        if reply.offsets.is_empty() {
            std::ptr::null_mut()
        } else {
            reply.offsets.as_mut_ptr()
        },
        reply.offsets_size(),
    )
}

pub(super) fn carrier_target(carrier: &parcel::ReplyBinderCarrier) -> LocalBinderTarget {
    unsafe { parse_local_binder_target_from_parcel_bytes(&carrier.bytes) }
        .expect("synthetic carrier should expose a native target")
}

pub(super) fn request_parcel(interface: &str) -> rsbinder::Parcel {
    request_parcel_with_marker(interface, rsbinder::INTERFACE_HEADER)
}

pub(super) fn request_parcel_with_marker(interface: &str, marker: u32) -> rsbinder::Parcel {
    let mut parcel = rsbinder::Parcel::new();
    parcel.write(&0i32).unwrap();
    parcel.write(&0i32).unwrap();
    parcel.write(&marker).unwrap();
    parcel.write(&interface.to_string()).unwrap();
    parcel
}

pub(super) fn transaction_for_parcel(
    target: LocalBinderTarget,
    code: rsbinder::TransactionCode,
    parcel: &rsbinder::Parcel,
) -> binder_transaction_data {
    let mut tr: binder_transaction_data = unsafe { std::mem::zeroed() };
    tr.target.ptr = target.ptr;
    tr.data.ptr.buffer = parcel.as_ptr() as libc::c_ulong;
    tr.data.ptr.offsets = 0;
    tr.cookie = target.cookie;
    tr.code = code;
    tr.sender_euid = 10002;
    tr.sender_pid = 2000;
    tr.data_size = parcel.data_size();
    tr.offsets_size = 0;
    tr
}

static ROUTE_STATE_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub(in crate::hook) fn route_state_test_guard() -> (
    std::sync::MutexGuard<'static, ()>,
    std::sync::MutexGuard<'static, ()>,
) {
    let tracker_guard = tracker::state_test_guard();
    let route_guard = ROUTE_STATE_TEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    super::mirror::reset_mirror_state_for_tests();
    reset_route_state_for_tests();
    (tracker_guard, route_guard)
}

pub(super) fn reset_route_state_for_tests() {
    tracker::clear_state_for_tests();
    clear_operation_state_for_tests();
    super::pending::reset_pending_state_for_tests();
}

pub(super) fn clear_operation_state_for_tests() {
    super::synthetic::reset_state_for_tests();
}

#[test]
fn application_global_scope_skips_package_and_process_lookup_for_regular_uids() {
    let mut config = config::InjectorConfig::default();
    config.filter.enabled = false;
    config.scoop.clear();
    for uid in [10_000, 19_999, 110_000, 119_999] {
        let caller = CallerInfo {
            uid,
            pid: -1,
            sid: String::new(),
        };
        let decision = evaluate_caller(&caller, &config);
        assert!(decision.allowed);
        assert_eq!(decision.reason, FilterReason::Disabled);
        assert!(decision.packages.is_empty());
    }
}

#[test]
fn application_global_scope_keeps_core_services_and_sandboxes_on_system() {
    let mut config = config::InjectorConfig::default();
    config.filter.enabled = false;
    config.filter.block_android_package = false;
    config.filter.allow_unknown_package = true;
    for user_offset in [0, 100_000] {
        for (app_id, sid) in [
            (0, "u:r:init:s0"),
            (1000, "u:r:system_server:s0"),
            (1017, "u:r:keystore:s0"),
            (1000, "u:r:gatekeeperd:s0"),
            (0, "u:r:vold:s0"),
            (1090, "u:r:sdk_sandbox:s0"),
            (20_000, "u:r:sdk_sandbox:s0"),
            (90_000, "u:r:isolated_app:s0"),
            (99_999, "u:r:isolated_app:s0"),
        ] {
            let caller = CallerInfo {
                uid: user_offset + app_id,
                pid: -1,
                sid: sid.into(),
            };
            let decision = evaluate_caller(&caller, &config);
            assert!(!decision.allowed);
            assert_eq!(decision.reason, FilterReason::RejectedNonApplicationUid);
        }
    }
}

#[test]
fn application_global_scope_uid_1000_exception_needs_a_valid_process_identity() {
    let mut config = config::InjectorConfig::default();
    config.filter.enabled = false;
    config.scoop.clear();
    for pid in [-1, 0] {
        let caller = CallerInfo {
            uid: 1000,
            pid,
            sid: "u:r:engineermode_app:s0".into(),
        };
        let decision = evaluate_caller(&caller, &config);
        assert!(!decision.allowed);
        assert_eq!(decision.reason, FilterReason::RejectedNonApplicationUid);
    }
}

#[test]
fn application_global_scope_excluded_uids_never_probe_grant_descriptors() {
    let mut config = config::InjectorConfig::default();
    config.filter.enabled = false;
    let probes = AtomicUsize::new(0);
    for (uid, sid) in [
        (0, "u:r:init:s0"),
        (1000, "u:r:system_server:s0"),
        (1017, "u:r:keystore:s0"),
        (20_000, "u:r:sdk_sandbox:s0"),
        (90_000, "u:r:isolated_app:s0"),
    ] {
        let caller = CallerInfo {
            uid,
            pid: -1,
            sid: sid.into(),
        };
        let decision = evaluate_caller(&caller, &config);
        assert_eq!(decision.reason, FilterReason::RejectedNonApplicationUid);
        for domain in [Domain::GRANT, Domain::KEY_ID] {
            let descriptor = KeyDescriptor {
                domain,
                nspace: 7,
                alias: None,
                blob: None,
            };
            assert!(!should_allow_ommega_grant_descriptor_with_probe(
                &descriptor,
                &decision,
                &caller,
                |_, _| {
                    probes.fetch_add(1, Ordering::SeqCst);
                    Ok(true)
                },
            )
            .unwrap());
        }
    }
    assert_eq!(probes.load(Ordering::SeqCst), 0);
}

#[test]
fn isolated_grantee_enters_one_caller_scope_in_global_and_list_modes() {
    let caller = CallerInfo {
        uid: 99_014,
        pid: 4242,
        sid: "u:r:isolated_app:s0".into(),
    };
    for list_mode in [false, true] {
        let mut cfg = config::InjectorConfig::default();
        cfg.filter.enabled = list_mode;
        let mut decision = if list_mode {
            filter::evaluate(
                &cfg.scoop,
                &cfg.filter,
                caller.uid as u32,
                PackageResolution::Unknown,
            )
        } else {
            evaluate_caller(&caller, &cfg)
        };
        assert!(!decision.allowed);
        apply_delegated_caller_scope_with_probe(&mut decision, &caller, &cfg, |actual| {
            assert_eq!(
                (actual.uid, actual.pid, actual.sid.as_str()),
                (99_014, 4242, "u:r:isolated_app:s0")
            );
            Ok(true)
        })
        .unwrap();
        assert!(decision.allowed);
        assert_eq!(decision.reason, FilterReason::AllowedDelegatedGrant);
        assert!(decision.packages.is_empty());
        for request in sample_service_requests() {
            assert_eq!(
                route_for_service_request(&request, &cfg.intercept),
                RouteTarget::Ommega
            );
        }
        assert!(security_level_scoop_enabled(&cfg.intercept));
        assert!(!should_allow_ommega_grant_descriptor_with_probe(
            &sample_key_descriptor(),
            &decision,
            &caller,
            |_, _| panic!("delegated caller scope must not inspect the request descriptor")
        )
        .unwrap());
    }
}

#[test]
fn isolated_scope_requires_an_active_delegation_and_propagates_lookup_errors() {
    let caller = CallerInfo {
        uid: 99_014,
        pid: 4242,
        sid: "u:r:isolated_app:s0".into(),
    };
    let mut cfg = config::InjectorConfig::default();
    cfg.filter.enabled = false;
    let mut decision = evaluate_caller(&caller, &cfg);
    apply_delegated_caller_scope_with_probe(&mut decision, &caller, &cfg, |_| Ok(false)).unwrap();
    assert!(!decision.allowed);
    assert_eq!(decision.reason, FilterReason::RejectedNonApplicationUid);
    assert!(apply_delegated_caller_scope_with_probe(
        &mut decision,
        &caller,
        &cfg,
        |_| anyhow::bail!("database lookup failed")
    )
    .is_err());
    assert!(
        !decision.allowed,
        "a failed lookup must not publish delegated scope"
    );
    let grant = KeyDescriptor {
        domain: Domain::GRANT,
        nspace: 7,
        ..Default::default()
    };
    let unknown = filter::FilterDecision {
        allowed: false,
        reason: FilterReason::RejectedUnknownPackage,
        packages: Vec::new(),
    };
    assert!(!should_allow_ommega_grant_descriptor_with_probe(
        &grant,
        &unknown,
        &caller,
        |_, _| panic!("an isolated caller cannot gain scope from a descriptor")
    )
    .unwrap());
}

#[test]
fn delegated_scope_does_not_include_core_sandbox_or_forged_process_contexts() {
    let cfg = config::InjectorConfig::default();
    for (uid, sid) in [
        (0, "u:r:init:s0"),
        (1000, "u:r:system_server:s0"),
        (1017, "u:r:keystore:s0"),
        (20_000, "u:r:sdk_sandbox:s0"),
        (99_014, "u:r:untrusted_app:s0"),
        (90_014, "u:r:untrusted_app_32:s0"),
    ] {
        let caller = CallerInfo {
            uid,
            pid: 4242,
            sid: sid.into(),
        };
        let mut decision = filter::FilterDecision {
            allowed: false,
            reason: FilterReason::RejectedNonApplicationUid,
            packages: Vec::new(),
        };
        apply_delegated_caller_scope_with_probe(&mut decision, &caller, &cfg, |_| {
            panic!("non-isolated identities must not probe delegation")
        })
        .unwrap();
        assert!(!decision.allowed);
    }

    // Derived isolated domains and app_zygote with an isolated UID are allowed to probe delegation.
    for (uid, sid) in [
        (90_000, "u:r:app_zygote:s0"),
        (90_001, "u:r:isolated_app_29:s0"),
        (99_014, "u:r:isolated_compute_app:s0"),
        (99_015, "u:r:isolated_oem_app:s0"),
    ] {
        let caller = CallerInfo {
            uid,
            pid: 4242,
            sid: sid.into(),
        };
        let mut decision = filter::FilterDecision {
            allowed: false,
            reason: FilterReason::RejectedNonApplicationUid,
            packages: Vec::new(),
        };
        let mut probed = false;
        apply_delegated_caller_scope_with_probe(&mut decision, &caller, &cfg, |_| {
            probed = true;
            Ok(true)
        })
        .unwrap();
        assert!(probed, "expected delegation probe for {sid}");
        assert!(decision.allowed);
        assert_eq!(decision.reason, FilterReason::AllowedDelegatedGrant);
    }
}

#[test]
fn delegated_scope_respects_a_disabled_keystore_surface() {
    let caller = CallerInfo {
        uid: 99_014,
        pid: 4242,
        sid: "u:r:isolated_app:s0".into(),
    };
    let mut cfg = config::InjectorConfig::default();
    cfg.filter.enabled = false;
    cfg.intercept = config::InterceptConfig {
        get_security_level: false,
        get_key_entry: false,
        update_subcomponent: false,
        list_entries: false,
        delete_key: false,
        grant: false,
        ungrant: false,
        get_number_of_entries: false,
        list_entries_batched: false,
        get_supplementary_attestation_info: false,
    };
    let mut decision = evaluate_caller(&caller, &cfg);
    apply_delegated_caller_scope_with_probe(&mut decision, &caller, &cfg, |_| {
        panic!("disabled interception must not query delegation")
    })
    .unwrap();
    assert!(!decision.allowed);
    for request in sample_service_requests() {
        assert_eq!(
            route_for_service_request(&request, &cfg.intercept),
            RouteTarget::System
        );
    }
}

#[test]
fn ommega_grant_descriptor_rule_covers_grant_and_key_id() {
    let _guard = route_state_test_guard();
    let caller = CallerInfo {
        uid: 11_014,
        sid: "u:r:untrusted_app:s0".to_string(),
        pid: 4242,
    };
    let unknown_package = filter::FilterDecision {
        allowed: false,
        reason: FilterReason::RejectedUnknownPackage,
        packages: Vec::new(),
    };
    let probes = AtomicUsize::new(0);

    // Both descriptor shapes a grant hands out must be probed through ommega.
    for domain in [Domain::GRANT, Domain::KEY_ID] {
        let descriptor = KeyDescriptor {
            domain,
            nspace: 7,
            alias: None,
            blob: None,
        };
        let mut probe = |_: &CallerInfo, _: &KeyDescriptor| {
            probes.fetch_add(1, Ordering::SeqCst);
            Ok(true)
        };
        assert!(
            should_allow_ommega_grant_descriptor_with_probe(
                &descriptor,
                &unknown_package,
                &caller,
                &mut probe
            )
            .unwrap(),
            "{domain:?} descriptor must be routed through the ommega grant probe"
        );
    }
    assert_eq!(
        probes.load(Ordering::SeqCst),
        2,
        "each accepted descriptor shape must be probed"
    );

    // A key id ommega does not grant stays with the system.
    let unknown_key_id = KeyDescriptor {
        domain: Domain::KEY_ID,
        nspace: 9,
        alias: None,
        blob: None,
    };
    let mut deny = |_: &CallerInfo, _: &KeyDescriptor| Ok(false);
    assert!(!should_allow_ommega_grant_descriptor_with_probe(
        &unknown_key_id,
        &unknown_package,
        &caller,
        &mut deny
    )
    .unwrap());

    // Other descriptor shapes and already-allowed callers keep the previous behavior.
    let app_descriptor = KeyDescriptor {
        domain: Domain::APP,
        nspace: 7,
        alias: Some("alias".to_string()),
        blob: None,
    };
    let not_probed = AtomicUsize::new(0);
    let mut probe = |_: &CallerInfo, _: &KeyDescriptor| {
        not_probed.fetch_add(1, Ordering::SeqCst);
        Ok(true)
    };
    assert!(!should_allow_ommega_grant_descriptor_with_probe(
        &app_descriptor,
        &unknown_package,
        &caller,
        &mut probe
    )
    .unwrap());
    let allowed = filter::FilterDecision {
        allowed: true,
        reason: FilterReason::Allowed,
        packages: vec!["com.wu.kk".to_string()],
    };
    assert!(!should_allow_ommega_grant_descriptor_with_probe(
        &unknown_key_id,
        &allowed,
        &caller,
        &mut probe
    )
    .unwrap());
    assert_eq!(
        not_probed.load(Ordering::SeqCst),
        0,
        "descriptors the rule does not accept must not reach the probe"
    );
}
