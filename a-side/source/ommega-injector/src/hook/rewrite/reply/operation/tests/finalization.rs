use super::*;

#[test]
fn ommega_route_finish_rejects_late_cleanup_abort() {
    let _guard = route_state_test_guard();
    let aborts = Arc::new(AtomicUsize::new(0));
    let target = LocalBinderTarget {
        ptr: 0x1234,
        cookie: 0x5678,
    };
    let backend = BnKeystoreOperation::new_binder(TestOperationBackend {
        update_output: vec![5, 6, 7],
        aborts: aborts.clone(),
        update_aad_status: None,
    });
    remember_operation_target(
        target,
        OperationTargetInfo {
            in_flight: Default::default(),
            route: RouteTarget::Ommega,
            aad_allowed: true,
            backend: Some(backend),
            finalized: false,
        },
    );

    let reply = build_operation_reply_rewrite(&PendingOperationCall {
        request: ParsedOperationRequest::Finish {
            input: Some(vec![1, 2, 3]),
            signature: None,
        },
        caller: CallerInfo {
            uid: 1000,
            sid: String::new(),
            pid: 2000,
        },
        target,
    })
    .expect("finish rewrite should succeed")
    .expect("ommega finish should return an ommega-owned reply");
    let mut reply = reply;
    let (data, data_size, offsets, offsets_size) = raw_parts(&mut reply);
    let output: Option<Vec<u8>> =
        unsafe { parcel::parse_success_reply(data, data_size, offsets, offsets_size) }
            .expect("finish reply should deserialize");

    assert_eq!(output.as_deref(), Some(&[5, 6, 7][..]));
    let target_info =
        lookup_operation_target(target).expect("finish should keep a finalized cleanup tombstone");
    assert_eq!(target_info.route, RouteTarget::Ommega);
    assert!(target_info.finalized);
    assert!(target_info.backend.is_none());

    let cleanup_reply = build_operation_reply_rewrite(&PendingOperationCall {
        request: ParsedOperationRequest::Abort,
        caller: CallerInfo {
            uid: 1000,
            sid: String::new(),
            pid: 2000,
        },
        target,
    })
    .expect("cleanup abort rewrite should succeed")
    .expect("cleanup abort should return an ommega-owned reply");
    let mut cleanup_reply = cleanup_reply;
    let (cleanup_data, cleanup_data_size, cleanup_offsets, cleanup_offsets_size) =
        raw_parts(&mut cleanup_reply);
    let cleanup_status = unsafe {
        parcel::parse_reply_status(
            cleanup_data,
            cleanup_data_size,
            cleanup_offsets,
            cleanup_offsets_size,
        )
    }
    .expect("cleanup abort reply should deserialize");

    assert_eq!(
        cleanup_status.exception_code(),
        rsbinder::ExceptionCode::ServiceSpecific
    );
    assert_eq!(
        cleanup_status.service_specific_error(),
        crate::android::hardware::security::keymint::ErrorCode::ErrorCode::INVALID_OPERATION_HANDLE
            .0
    );
    assert!(
        cleanup_data_size > 24,
        "finalized operation error parcel should carry a non-empty AOSP exception message"
    );
    let cleanup_text = cleanup_status.to_string();
    assert!(
        cleanup_text.contains("system/security/keystore2/src/operation.rs")
            && cleanup_text.contains("KeystoreOperation::with_locked_operation"),
        "unexpected finalized operation error message: {cleanup_text}"
    );
    assert_eq!(
        aborts.load(Ordering::SeqCst),
        0,
        "finalized cleanup should not abort the already-finished backend again"
    );
    assert!(
        lookup_operation_target(target).is_none(),
        "cleanup abort should clear the finalized tombstone"
    );
}

#[test]
fn ommega_route_abort_clears_operation_mapping() {
    ensure_binder_process_state();
    let _guard = route_state_test_guard();
    let aborts = Arc::new(AtomicUsize::new(0));
    let target = LocalBinderTarget {
        ptr: 0x1234,
        cookie: 0x5678,
    };
    let backend = BnKeystoreOperation::new_binder(TestOperationBackend {
        update_output: vec![5, 6, 7],
        aborts: aborts.clone(),
        update_aad_status: None,
    });
    remember_operation_target(
        target,
        OperationTargetInfo {
            in_flight: Default::default(),
            route: RouteTarget::Ommega,
            aad_allowed: true,
            backend: Some(backend),
            finalized: false,
        },
    );

    let reply = build_operation_reply_rewrite(&PendingOperationCall {
        request: ParsedOperationRequest::Abort,
        caller: CallerInfo {
            uid: 1000,
            sid: String::new(),
            pid: 2000,
        },
        target,
    })
    .expect("abort rewrite should succeed")
    .expect("ommega abort should return an ommega-owned reply");
    let mut reply = reply;
    let (data, data_size, offsets, offsets_size) = raw_parts(&mut reply);
    let status = unsafe { parcel::parse_reply_status(data, data_size, offsets, offsets_size) }
        .expect("abort reply should deserialize");

    assert!(status.is_ok());
    assert_eq!(aborts.load(Ordering::SeqCst), 1);
    assert!(
        lookup_operation_target(target).is_none(),
        "abort should clear the operation mapping"
    );
}

#[test]
fn ommega_route_synthetic_abort_then_finish_returns_non_empty_aosp_error() {
    ensure_binder_process_state();
    let _guard = route_state_test_guard();
    let aborts = Arc::new(AtomicUsize::new(0));
    let backend = BnKeystoreOperation::new_binder(TestOperationBackend {
        update_output: vec![5, 6, 7],
        aborts: aborts.clone(),
        update_aad_status: None,
    });
    let caller = CallerInfo {
        uid: 10002,
        sid: String::new(),
        pid: 2000,
    };
    let (_, retirement) = register_synthetic_operation_carrier(backend, false, &caller)
        .expect("synthetic operation carrier should register");
    let target = retirement.target;

    let mut abort_reply = build_operation_reply_rewrite(&PendingOperationCall {
        request: ParsedOperationRequest::Abort,
        caller: caller.clone(),
        target,
    })
    .expect("abort rewrite should succeed")
    .expect("ommega abort should return an ommega-owned reply");
    let (abort_data, abort_size, abort_offsets, abort_offsets_size) = raw_parts(&mut abort_reply);
    let abort_status = unsafe {
        parcel::parse_reply_status(abort_data, abort_size, abort_offsets, abort_offsets_size)
    }
    .expect("abort reply should deserialize");
    assert!(abort_status.is_ok());
    assert_eq!(aborts.load(Ordering::SeqCst), 1);

    let mut finish_reply = build_operation_reply_rewrite(&PendingOperationCall {
        request: ParsedOperationRequest::Finish {
            input: None,
            signature: None,
        },
        caller,
        target,
    })
    .expect("post-abort finish rewrite should succeed")
    .expect("post-abort finish should return a service-specific error reply");
    let (finish_data, finish_size, finish_offsets, finish_offsets_size) =
        raw_parts(&mut finish_reply);
    let finish_status = unsafe {
        parcel::parse_reply_status(
            finish_data,
            finish_size,
            finish_offsets,
            finish_offsets_size,
        )
    }
    .expect("post-abort finish reply should deserialize");

    assert_eq!(
        finish_status.exception_code(),
        rsbinder::ExceptionCode::ServiceSpecific
    );
    assert_eq!(
        finish_status.service_specific_error(),
        crate::android::hardware::security::keymint::ErrorCode::ErrorCode::INVALID_OPERATION_HANDLE
            .0
    );
    assert!(
        finish_size > 24,
        "post-abort finish parcel size {finish_size} must carry a non-empty AOSP stack"
    );
    let finish_text = finish_status.to_string();
    assert!(
        finish_text.contains("system/security/keystore2/src/operation.rs")
            && finish_text.contains("KeystoreOperation::with_locked_operation")
            && finish_text.contains("Error::Km(ErrorCode(-28))"),
        "unexpected post-abort finish status: {finish_text}"
    );
}
