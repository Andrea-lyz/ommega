use super::*;
use crate::hook::rewrite::tests::*;
use crate::{
    android::hardware::security::keymint::ErrorCode::ErrorCode,
    android::hardware::security::keymint::SecurityLevel::SecurityLevel,
    android::system::keystore2::Domain::Domain,
    android::system::keystore2::IKeystoreService::transactions as service_tx,
    android::system::keystore2::KeyDescriptor::KeyDescriptor,
};
use rsbinder::{Status, StatusCode};
use std::mem::size_of;

fn strongbox_request() -> ParsedServiceRequest {
    ParsedServiceRequest::GetSecurityLevel {
        security_level: SecurityLevel::STRONGBOX,
    }
}

fn allowed_decision(packages: &[&str]) -> filter::FilterDecision {
    filter::FilterDecision {
        allowed: true,
        reason: filter::FilterReason::Allowed,
        packages: packages
            .iter()
            .map(|package| (*package).to_string())
            .collect(),
    }
}

fn policy_config(package: &str, mode: config::TargetSecurityMode) -> config::InjectorConfig {
    let mut config = config::InjectorConfig {
        target_packages: vec![package.to_string()],
        ..Default::default()
    };
    if mode != config::TargetSecurityMode::GlobalDefault {
        config
            .target_security_modes
            .insert(package.to_string(), mode);
    }
    config
}

#[test]
fn global_default_can_hide_native_strongbox() {
    let mut config = policy_config("net.one97.paytm", config::TargetSecurityMode::GlobalDefault);
    config.disable_native_strongbox = true;
    let decision = allowed_decision(&["net.one97.paytm"]);
    let mut request = strongbox_request();

    let Some(precomputed) = apply_target_security_policy(&mut request, &decision, &config) else {
        panic!("configured package should receive a precomputed error");
    };
    let PrecomputedServiceReply::Error(status) = &precomputed else {
        panic!("configured package should receive an error status");
    };
    assert_eq!(
        status.exception_code(),
        rsbinder::ExceptionCode::ServiceSpecific
    );
    assert_eq!(
        status.service_specific_error(),
        ErrorCode::HARDWARE_TYPE_UNAVAILABLE.0
    );

    let mut reply = build_precomputed_service_reply(&precomputed)
        .expect("strongbox compatibility status should serialize");
    let (data, data_size, offsets, offsets_size) = raw_parts(&mut reply);
    let parsed = unsafe { parcel::parse_reply_status(data, data_size, offsets, offsets_size) }
        .expect("strongbox compatibility reply should parse");
    assert_eq!(
        parsed.exception_code(),
        rsbinder::ExceptionCode::ServiceSpecific
    );
    assert_eq!(
        parsed.service_specific_error(),
        ErrorCode::HARDWARE_TYPE_UNAVAILABLE.0
    );
}

#[test]
fn target_security_policy_supports_explicit_modes_and_stays_narrow() {
    let mut config = policy_config("net.one97.paytm", config::TargetSecurityMode::GlobalDefault);
    let paytm = allowed_decision(&["net.one97.paytm"]);

    let mut tee_request = ParsedServiceRequest::GetSecurityLevel {
        security_level: SecurityLevel::TRUSTED_ENVIRONMENT,
    };
    assert!(apply_target_security_policy(&mut tee_request, &paytm, &config).is_none());
    assert!(matches!(
        &tee_request,
        ParsedServiceRequest::GetSecurityLevel {
            security_level: SecurityLevel::TRUSTED_ENVIRONMENT
        }
    ));

    config.target_security_modes.insert(
        "net.one97.paytm".to_string(),
        config::TargetSecurityMode::Strongbox,
    );
    assert!(apply_target_security_policy(&mut tee_request, &paytm, &config).is_none());
    assert!(matches!(
        &tee_request,
        ParsedServiceRequest::GetSecurityLevel {
            security_level: SecurityLevel::STRONGBOX
        }
    ));

    config.target_security_modes.insert(
        "net.one97.paytm".to_string(),
        config::TargetSecurityMode::Tee,
    );
    let mut request = strongbox_request();
    assert!(apply_target_security_policy(&mut request, &paytm, &config).is_none());
    assert!(matches!(
        &request,
        ParsedServiceRequest::GetSecurityLevel {
            security_level: SecurityLevel::TRUSTED_ENVIRONMENT
        }
    ));

    let mut request = strongbox_request();
    assert!(apply_target_security_policy(
        &mut request,
        &allowed_decision(&["com.example.other"]),
        &config,
    )
    .is_none());

    let rejected = filter::FilterDecision {
        allowed: false,
        reason: filter::FilterReason::RejectedNotInScope,
        packages: vec!["net.one97.paytm".to_string()],
    };
    let mut request = strongbox_request();
    assert!(apply_target_security_policy(&mut request, &rejected, &config).is_none());

    config.intercept.get_security_level = false;
    assert!(apply_target_security_policy(&mut request, &paytm, &config).is_none());
}

#[test]
fn globally_hidden_strongbox_blocks_all_callers_regardless_of_scope_or_mode() {
    let callers = [
        filter::FilterDecision {
            allowed: false,
            reason: filter::FilterReason::RejectedNotInScope,
            packages: vec!["com.unscoped.detector".to_string()],
        },
        filter::FilterDecision {
            allowed: false,
            reason: filter::FilterReason::RejectedByDenylist,
            packages: vec!["com.denied.app".to_string()],
        },
        filter::FilterDecision {
            allowed: false,
            reason: filter::FilterReason::RejectedNonApplicationUid,
            packages: Vec::new(),
        },
        allowed_decision(&["net.one97.paytm"]),
    ];

    for mut config in [
        policy_config("net.one97.paytm", config::TargetSecurityMode::GlobalDefault),
        policy_config("net.one97.paytm", config::TargetSecurityMode::Strongbox),
        policy_config("net.one97.paytm", config::TargetSecurityMode::Tee),
    ] {
        config.disable_native_strongbox = false;
        for decision in &callers {
            let mut request = strongbox_request();
            let Some((PrecomputedServiceReply::Error(status), action)) =
                apply_strongbox_and_target_security_policy(&mut request, decision, &config, || {
                    true
                })
            else {
                panic!(
                    "globally hidden StrongBox must reject {:?}",
                    decision.reason
                );
            };
            assert_eq!(action, StrongboxRejectAction::GloballyHidden);
            assert_eq!(
                status.exception_code(),
                rsbinder::ExceptionCode::ServiceSpecific
            );
            assert_eq!(
                status.service_specific_error(),
                ErrorCode::HARDWARE_TYPE_UNAVAILABLE.0
            );
        }

        // Also blocks even when get_security_level interception is disabled.
        config.intercept.get_security_level = false;
        let mut request = strongbox_request();
        let Some((PrecomputedServiceReply::Error(status), action)) =
            apply_strongbox_and_target_security_policy(&mut request, &callers[0], &config, || true)
        else {
            panic!("globally hidden StrongBox must reject even with intercept.get_security_level=false");
        };
        assert_eq!(action, StrongboxRejectAction::GloballyHidden);
        assert_eq!(
            status.service_specific_error(),
            ErrorCode::HARDWARE_TYPE_UNAVAILABLE.0
        );
    }
}

#[test]
fn globally_hidden_strongbox_suppresses_strongbox_promotion_and_skips_plain_tee_probe() {
    let config = policy_config("com.example.sb", config::TargetSecurityMode::Strongbox);
    let decision = allowed_decision(&["com.example.sb"]);
    let mut tee_request = ParsedServiceRequest::GetSecurityLevel {
        security_level: SecurityLevel::TRUSTED_ENVIRONMENT,
    };
    assert!(apply_strongbox_and_target_security_policy(
        &mut tee_request,
        &decision,
        &config,
        || true
    )
    .is_none());
    assert!(matches!(
        tee_request,
        ParsedServiceRequest::GetSecurityLevel {
            security_level: SecurityLevel::TRUSTED_ENVIRONMENT
        }
    ));

    // Normal TEE requests without a StrongBox override must not probe PackageManager.
    let default_config =
        policy_config("com.example.app", config::TargetSecurityMode::GlobalDefault);
    let default_decision = allowed_decision(&["com.example.app"]);
    let mut plain_tee = ParsedServiceRequest::GetSecurityLevel {
        security_level: SecurityLevel::TRUSTED_ENVIRONMENT,
    };
    assert!(apply_strongbox_and_target_security_policy(
        &mut plain_tee,
        &default_decision,
        &default_config,
        || panic!("plain TEE request must not probe StrongBox capability mask"),
    )
    .is_none());

    let unscoped = filter::FilterDecision {
        allowed: false,
        reason: filter::FilterReason::RejectedNotInScope,
        packages: vec!["com.unscoped.app".to_string()],
    };
    assert!(apply_strongbox_and_target_security_policy(
        &mut plain_tee,
        &unscoped,
        &default_config,
        || panic!("unscoped TEE request must not probe StrongBox capability mask"),
    )
    .is_none());
}

#[test]
fn tee_wins_for_conflicting_shared_uid_modes() {
    let mut config = policy_config("com.example.strong", config::TargetSecurityMode::Strongbox);
    config.target_packages.push("com.example.tee".to_string());
    config.target_security_modes.insert(
        "com.example.tee".to_string(),
        config::TargetSecurityMode::Tee,
    );
    assert_eq!(
        config.target_security_mode_for(&[
            "com.example.strong".to_string(),
            "com.example.tee".to_string(),
        ]),
        Some(config::TargetSecurityMode::Tee)
    );
}

#[test]
fn global_mode_lookup_keeps_scope_decision_and_uses_explicit_app_mode() {
    let mut config = policy_config("com.example.app", config::TargetSecurityMode::Tee);
    config.filter.enabled = false;
    config.target_packages.clear();
    let mut decision = filter::FilterDecision {
        allowed: true,
        reason: filter::FilterReason::Disabled,
        packages: Vec::new(),
    };
    let mut request = strongbox_request();
    resolve_global_policy_packages(&mut decision, &config, &request, || {
        PackageResolution::Known(vec!["com.example.app".to_string()])
    });
    assert!(decision.allowed);
    assert_eq!(decision.reason, filter::FilterReason::Disabled);
    assert!(apply_target_security_policy(&mut request, &decision, &config).is_none());
    assert!(matches!(
        request,
        ParsedServiceRequest::GetSecurityLevel {
            security_level: SecurityLevel::TRUSTED_ENVIRONMENT
        }
    ));

    decision.packages.clear();
    resolve_global_policy_packages(&mut decision, &config, &strongbox_request(), || {
        PackageResolution::Unknown
    });
    assert!(decision.allowed);
    assert!(decision.packages.is_empty());
    assert_eq!(
        config.target_security_mode_for(&decision.packages),
        Some(config::TargetSecurityMode::GlobalDefault)
    );
}

#[test]
fn global_mode_lookup_does_not_expand_the_scope_or_probe_unrelated_calls() {
    let mut config = policy_config("com.example.app", config::TargetSecurityMode::Tee);
    config.filter.enabled = false;
    let mut rejected = filter::FilterDecision {
        allowed: false,
        reason: filter::FilterReason::RejectedNonApplicationUid,
        packages: Vec::new(),
    };
    resolve_global_policy_packages(&mut rejected, &config, &strongbox_request(), || {
        panic!("rejected caller must not be resolved")
    });
    assert!(!rejected.allowed);

    let mut allowed = filter::FilterDecision {
        allowed: true,
        reason: filter::FilterReason::Disabled,
        packages: Vec::new(),
    };
    let request = ParsedServiceRequest::GetKeyEntry {
        key: sample_key_descriptor(),
    };
    resolve_global_policy_packages(&mut allowed, &config, &request, || {
        panic!("unrelated method must not be resolved")
    });
    assert!(allowed.packages.is_empty());
}

#[test]
fn ommega_grant_blocker_preserves_inbound_binder_buffer() {
    let mut tr: binder_transaction_data = unsafe { std::mem::zeroed() };
    tr.code = service_tx::r#grant;
    tr.data_size = 64;
    tr.offsets_size = size_of::<usize>();
    tr.data.ptr.buffer = 0x1000;
    tr.data.ptr.offsets = 0x2000;

    block_system_request(&mut tr);

    assert_eq!(tr.code, u32::MAX);
    assert_eq!(tr.data_size, 64);
    assert_eq!(tr.offsets_size, size_of::<usize>());
    assert_eq!(unsafe { tr.data.ptr.buffer }, 0x1000);
    assert_eq!(unsafe { tr.data.ptr.offsets }, 0x2000);
}

#[test]
fn grant_and_ungrant_return_system_error_when_ommega_unavailable() {
    let _guard = route_state_test_guard();
    let request = ParsedServiceRequest::Grant {
        key: sample_key_descriptor(),
        grantee_uid: 12345,
        access_vector: 7,
    };
    let caller = CallerInfo {
        uid: 1000,
        sid: String::new(),
        pid: 2000,
    };

    let result = precompute_ommega_grant_service_reply_with(
        &request,
        &caller,
        |_, _, _, _| Err(anyhow::Error::new(Status::from(StatusCode::RpcError))),
        |_, _, _| panic!("grant requests must not call ungrant"),
    );

    assert!(matches!(
        result,
        OmmegaServicePrecompute::Reply(PrecomputedServiceReply::Error(_))
    ));

    let request = ParsedServiceRequest::Ungrant {
        key: sample_key_descriptor(),
        grantee_uid: 12345,
    };
    let caller = CallerInfo {
        uid: 1000,
        sid: String::new(),
        pid: 2000,
    };

    let result = precompute_ommega_grant_service_reply_with(
        &request,
        &caller,
        |_, _, _, _| panic!("ungrant requests must not call grant"),
        |_, _, _| Err(anyhow::Error::new(Status::from(StatusCode::NotEnoughData))),
    );

    assert!(matches!(
        result,
        OmmegaServicePrecompute::Reply(PrecomputedServiceReply::Error(_))
    ));
}

#[test]
fn grant_precompute_returns_reachable_ommega_business_error() {
    let request = ParsedServiceRequest::Grant {
        key: sample_key_descriptor(),
        grantee_uid: 12345,
        access_vector: 7,
    };
    let caller = CallerInfo {
        uid: 1000,
        sid: String::new(),
        pid: 2000,
    };

    let result = precompute_ommega_grant_service_reply_with(
        &request,
        &caller,
        |_, _, _, _| {
            Err(anyhow::Error::new(Status::new_service_specific_error(
                7, None,
            )))
        },
        |_, _, _| panic!("grant requests must not call ungrant"),
    );

    let OmmegaServicePrecompute::Reply(PrecomputedServiceReply::Error(status)) = result else {
        panic!("reachable ommega business error should be precomputed as an authoritative status");
    };
    assert_eq!(
        status.exception_code(),
        rsbinder::ExceptionCode::ServiceSpecific
    );
    assert_eq!(status.service_specific_error(), 7);
}

#[test]
fn service_route_is_all_or_nothing_per_caller() {
    let _guard = route_state_test_guard();
    let intercept = config::InterceptConfig::default();

    for request in sample_service_requests() {
        assert_eq!(
            route_for_service_request(&request, &intercept),
            RouteTarget::Ommega,
            "{:?} should use the ommega backend when the surface is enabled",
            request.method()
        );
    }
    assert!(security_level_scoop_enabled(&intercept));

    let intercept = disabled_intercept_config();

    for request in sample_service_requests() {
        assert_eq!(
            route_for_service_request(&request, &intercept),
            RouteTarget::System,
            "{:?} should use the system backend when the surface is disabled",
            request.method()
        );
    }
    assert!(!security_level_scoop_enabled(&intercept));

    // One enabled switch routes the whole surface: a per-method split would
    // make one caller's keys visible in one backend and missing in the other.
    let mut intercept = disabled_intercept_config();
    intercept.list_entries = true;
    for request in sample_service_requests() {
        assert_eq!(
            route_for_service_request(&request, &intercept),
            RouteTarget::Ommega,
            "{:?} must follow the surface decision, not the single switch",
            request.method()
        );
    }
    assert!(security_level_scoop_enabled(&intercept));

    intercept.list_entries = false;
    assert!(!security_level_scoop_enabled(&intercept));
}

#[test]
fn service_route_uses_ommega_for_key_id() {
    let key = KeyDescriptor {
        domain: Domain::KEY_ID,
        nspace: 123,
        alias: None,
        blob: None,
    };

    assert_eq!(
        route_for_service_request(
            &ParsedServiceRequest::GetKeyEntry { key },
            &config::InterceptConfig::default(),
        ),
        RouteTarget::Ommega
    );
}

#[test]
fn unconfirmed_grant_readback_stays_rejected() {
    let _guard = route_state_test_guard();
    let decision = crate::filter::FilterDecision {
        allowed: false,
        reason: crate::filter::FilterReason::RejectedNotInScope,
        packages: vec!["com.grantee".to_string()],
    };
    let caller = CallerInfo {
        uid: 10002,
        sid: String::new(),
        pid: 2000,
    };
    let grant = KeyDescriptor {
        domain: Domain::GRANT,
        nspace: 123,
        alias: None,
        blob: None,
    };

    assert!(!should_allow_ommega_grant_service_request_with_probe(
        &ParsedServiceRequest::GetKeyEntry { key: grant },
        &decision,
        &caller,
        |_, _| Ok(false),
    )
    .expect("unconfirmed grant lookup should succeed"));
    assert!(!should_allow_ommega_grant_service_request_with_probe(
        &ParsedServiceRequest::GetKeyEntry {
            key: sample_key_descriptor(),
        },
        &decision,
        &caller,
        |_, _| -> anyhow::Result<bool> { panic!("non-GRANT descriptors must not be probed") },
    )
    .expect("non-GRANT lookup should succeed"));
}

#[test]
fn soft_rejected_grant_probe_error_is_fail_closed() {
    let _guard = route_state_test_guard();
    let grant = KeyDescriptor {
        domain: Domain::GRANT,
        nspace: 123,
        alias: None,
        blob: None,
    };
    let decision = crate::filter::FilterDecision {
        allowed: false,
        reason: crate::filter::FilterReason::RejectedUnknownPackage,
        packages: vec![],
    };
    let caller = CallerInfo {
        uid: 10002,
        sid: String::new(),
        pid: 2000,
    };

    let error = should_allow_ommega_grant_service_request_with_probe(
        &ParsedServiceRequest::GetKeyEntry { key: grant },
        &decision,
        &caller,
        |_, _| Err(anyhow::anyhow!("reachable probe failure")),
    )
    .expect_err("non-unavailable probe errors must block System fallback");

    assert!(error.to_string().contains("reachable probe failure"));
}

#[test]
fn soft_rejected_grant_positive_probe_works_for_service_and_security_level() {
    let _guard = route_state_test_guard();
    let grant = KeyDescriptor {
        domain: Domain::GRANT,
        nspace: 123,
        alias: None,
        blob: None,
    };
    let decision = crate::filter::FilterDecision {
        allowed: false,
        reason: crate::filter::FilterReason::RejectedUnknownPackage,
        packages: vec![],
    };
    let caller = CallerInfo {
        uid: 10002,
        sid: String::new(),
        pid: 2000,
    };

    assert!(should_allow_ommega_grant_service_request_with_probe(
        &ParsedServiceRequest::GetKeyEntry { key: grant.clone() },
        &decision,
        &caller,
        |probe_caller, probe_grant| {
            assert_eq!(probe_caller.uid, caller.uid);
            assert_eq!(probe_grant, &grant);
            Ok(true)
        },
    )
    .expect("positive grant probe should succeed"));

    let grant = KeyDescriptor {
        domain: Domain::GRANT,
        nspace: 321,
        alias: None,
        blob: None,
    };
    let decision = crate::filter::FilterDecision {
        allowed: false,
        reason: crate::filter::FilterReason::RejectedNotInScope,
        packages: vec!["com.grantee".to_string()],
    };

    assert!(should_allow_ommega_grant_security_level_request_with_probe(
        &ParsedSecurityLevelRequest::CreateOperation {
            key: grant.clone(),
            operation_parameters: vec![],
            forced: false,
        },
        &decision,
        &caller,
        |probe_caller, probe_grant| {
            assert_eq!(probe_caller.uid, caller.uid);
            assert_eq!(probe_grant, &grant);
            Ok(true)
        },
    )
    .expect("positive grant probe should succeed"));
}

#[test]
fn android_package_grant_positive_probe_routes_to_ommega() {
    let _guard = route_state_test_guard();
    let grant = KeyDescriptor {
        domain: Domain::GRANT,
        nspace: 123,
        alias: None,
        blob: None,
    };
    let decision = crate::filter::FilterDecision {
        allowed: false,
        reason: crate::filter::FilterReason::RejectedAndroidPackage,
        packages: vec![],
    };
    let caller = CallerInfo {
        uid: 1000,
        sid: String::new(),
        pid: 2000,
    };

    assert!(should_allow_ommega_grant_service_request_with_probe(
        &ParsedServiceRequest::GetKeyEntry { key: grant.clone() },
        &decision,
        &caller,
        |probe_caller, probe_grant| {
            assert_eq!(probe_caller.uid, caller.uid);
            assert_eq!(probe_grant, &grant);
            Ok(true)
        },
    )
    .expect("system_server grant probe should succeed"));
}

#[test]
fn denylisted_grant_readback_does_not_probe_ommega() {
    let _guard = route_state_test_guard();
    let grant = KeyDescriptor {
        domain: Domain::GRANT,
        nspace: 123,
        alias: None,
        blob: None,
    };
    let decision = crate::filter::FilterDecision {
        allowed: false,
        reason: crate::filter::FilterReason::RejectedByDenylist,
        packages: vec!["com.blocked".to_string()],
    };
    let caller = CallerInfo {
        uid: 10002,
        sid: String::new(),
        pid: 2000,
    };

    assert!(!should_allow_ommega_grant_service_request_with_probe(
        &ParsedServiceRequest::GetKeyEntry { key: grant },
        &decision,
        &caller,
        |_, _| -> anyhow::Result<bool> {
            panic!("denylisted callers must not probe ommega grants")
        },
    )
    .expect("denylisted grant lookup should succeed"));
}

#[test]
fn poisoned_authorization_mirror_preserves_system_lock_request() {
    let _guard = route_state_test_guard();
    poison_mirror_lane(MirrorStateKind::Authorization);

    let mut request = request_parcel(identify::KEYSTORE_AUTHORIZATION_INTERFACE);
    let legacy_layout = matches!(
        kmr_common::android_version::android_major_version(),
        Some(version) if version <= 14
    );
    let code = if legacy_layout {
        request.write(&1i32).unwrap();
        request.write(&0i32).unwrap();
        request.write(&None::<Vec<u8>>).unwrap();
        request.write(&Some(Vec::<i64>::new())).unwrap();
        rsbinder::FIRST_CALL_TRANSACTION + 1
    } else {
        request.write(&0i32).unwrap();
        request.write(&Vec::<i64>::new()).unwrap();
        request.write(&false).unwrap();
        rsbinder::FIRST_CALL_TRANSACTION + 2
    };
    let target = LocalBinderTarget {
        ptr: 0x3120,
        cookie: 0x4210,
    };
    let mut tr = transaction_for_parcel(target, code, &request);
    let original_code = tr.code;
    let fd = 53;

    let rewritten = unsafe { handle_br_transaction(fd, &mut tr, None, "BR_TRANSACTION") };

    assert!(!rewritten);
    assert_eq!(tr.code, original_code);
    let Some(Some(PendingCall::Authorization(pending))) = take_top_pending(fd) else {
        panic!("authorization request should keep a normal pending reply");
    };
    assert!(pending.mirror_update.is_none());
}

#[test]
fn scoped_service_parse_error_blocks_system_fallback_with_aosp_status() {
    let _guard = route_state_test_guard();
    let mut cfg = config::InjectorConfig::default();
    cfg.filter.enabled = false;
    let _cfg_guard = config::set_for_test(cfg);

    let target = LocalBinderTarget {
        ptr: 0x3210,
        cookie: 0x4321,
    };

    // 1. Required null KeyDescriptor -> EX_NULL_POINTER parcel reply (no TF_STATUS_CODE).
    let mut null_req = request_parcel(identify::KEYSTORE_SERVICE_INTERFACE);
    null_req.write(&rsbinder::NULL_PARCELABLE_FLAG).unwrap();
    let mut tr = transaction_for_parcel(target, service_tx::r#getKeyEntry, &null_req);
    tr.sender_euid = 10_123;
    let fd = 61;
    assert!(unsafe { handle_br_transaction(fd, &mut tr, None, "BR_TRANSACTION") });
    assert_eq!(tr.code, u32::MAX);

    let mut reply_tr: binder_transaction_data = unsafe { std::mem::zeroed() };
    let frame_id = unsafe { handle_bc_reply(fd, &mut reply_tr) };
    assert!(frame_id.is_some());
    assert_eq!(reply_tr.flags & crate::hook::binder::TF_STATUS_CODE, 0);
    let parsed = unsafe {
        parcel::parse_reply_status(
            reply_tr.data.ptr.buffer as *mut u8,
            reply_tr.data_size,
            reply_tr.data.ptr.offsets as *mut usize,
            reply_tr.offsets_size,
        )
    }
    .expect("null-parcelable reply should decode as Binder Status");
    assert_eq!(
        parsed.exception_code(),
        rsbinder::ExceptionCode::NullPointer
    );
    commit_bc_reply(fd, frame_id, unsafe { reply_tr.data.ptr.buffer as usize });

    // 2. Truncated getKeyEntry parcel -> raw transport TF_STATUS_CODE (NOT_ENOUGH_DATA).
    let truncated_req = request_parcel(identify::KEYSTORE_SERVICE_INTERFACE);
    let mut tr = transaction_for_parcel(target, service_tx::r#getKeyEntry, &truncated_req);
    tr.sender_euid = 10_123;
    let fd = 62;
    assert!(unsafe { handle_br_transaction(fd, &mut tr, None, "BR_TRANSACTION") });
    assert_eq!(tr.code, u32::MAX);

    let mut reply_tr: binder_transaction_data = unsafe { std::mem::zeroed() };
    let frame_id = unsafe { handle_bc_reply(fd, &mut reply_tr) };
    assert!(frame_id.is_some());
    assert_ne!(reply_tr.flags & crate::hook::binder::TF_STATUS_CODE, 0);
    assert_eq!(reply_tr.data_size, size_of::<i32>());
    let status_val = unsafe { std::ptr::read_unaligned(reply_tr.data.ptr.buffer as *const i32) };
    assert_eq!(status_val, i32::from(StatusCode::NotEnoughData));
    commit_bc_reply(fd, frame_id, unsafe { reply_tr.data.ptr.buffer as usize });

    // 3. Unknown / AIDL metadata transaction code still passes through to system keystore2.
    let meta_req = request_parcel(identify::KEYSTORE_SERVICE_INTERFACE);
    let mut tr = transaction_for_parcel(
        target,
        kmr_common::consts::AIDL_GET_INTERFACE_VERSION_TRANSACTION,
        &meta_req,
    );
    tr.sender_euid = 10_123;
    let fd = 63;
    assert!(!unsafe { handle_br_transaction(fd, &mut tr, None, "BR_TRANSACTION") });
    assert_eq!(
        tr.code,
        kmr_common::consts::AIDL_GET_INTERFACE_VERSION_TRANSACTION
    );
    let _ = take_top_pending(fd);

    // 4. Unscoped (non-app UID) caller still passes through to system keystore2.
    let mut tr = transaction_for_parcel(target, service_tx::r#getKeyEntry, &truncated_req);
    tr.sender_euid = 1000;
    let fd = 64;
    assert!(!unsafe { handle_br_transaction(fd, &mut tr, None, "BR_TRANSACTION") });
    assert_eq!(tr.code, service_tx::r#getKeyEntry);
    let _ = take_top_pending(fd);
}

#[test]
fn strongbox_unavailable_reply_includes_aosp_error_message() {
    let PrecomputedServiceReply::Error(status) = strongbox_unavailable_reply() else {
        panic!("expected service-specific error status");
    };
    assert_eq!(
        status.exception_code(),
        rsbinder::ExceptionCode::ServiceSpecific
    );
    assert_eq!(
        status.service_specific_error(),
        crate::android::hardware::security::keymint::ErrorCode::ErrorCode::HARDWARE_TYPE_UNAVAILABLE
            .0
    );
    let msg = status.to_string();
    assert!(
        msg.contains("system/security/keystore2/src/service.rs"),
        "expected AOSP service.rs provenance in status description, got: {msg}"
    );
    let reply = parcel::build_status_reply(&status).unwrap();
    assert!(
        reply.data_size() > 24,
        "GetSecurityLevel(STRONGBOX) error parcel must carry non-empty message body, got {} bytes",
        reply.data_size()
    );
}
