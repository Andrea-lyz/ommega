use super::*;

pub(super) fn target_from_transaction(tr: &binder_transaction_data) -> Option<LocalBinderTarget> {
    let ptr = unsafe { tr.target.ptr };
    if ptr == 0 || tr.cookie == 0 {
        return None;
    }
    Some(LocalBinderTarget {
        ptr,
        cookie: tr.cookie,
    })
}

pub(super) fn route_for_service_request(
    _request: &ParsedServiceRequest,
    intercept: &config::InterceptConfig,
) -> RouteTarget {
    if identify::is_ommega_service_route_enabled(intercept) {
        RouteTarget::Ommega
    } else {
        RouteTarget::System
    }
}

/// Resolve app identities only for a global-scope security-level policy. This
/// does not change the caller's already-computed scope decision.
fn resolve_global_policy_packages(
    decision: &mut filter::FilterDecision,
    config: &config::InjectorConfig,
    request: &ParsedServiceRequest,
    resolve: impl FnOnce() -> PackageResolution,
) {
    if decision.allowed
        && decision.reason == FilterReason::Disabled
        && decision.packages.is_empty()
        && !config.target_security_modes.is_empty()
        && config.intercept.get_security_level
        && matches!(request, ParsedServiceRequest::GetSecurityLevel { .. })
    {
        if let PackageResolution::Known(packages) = resolve() {
            decision.packages = packages;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StrongboxRejectAction {
    GloballyHidden,
    GlobalDefaultDisabled,
}

impl StrongboxRejectAction {
    fn as_str(self) -> &'static str {
        match self {
            Self::GloballyHidden => "strongbox_globally_hidden",
            Self::GlobalDefaultDisabled => "strongbox_unavailable",
        }
    }
}

fn strongbox_unavailable_reply() -> PrecomputedServiceReply {
    let code =
        crate::android::hardware::security::keymint::ErrorCode::ErrorCode::HARDWARE_TYPE_UNAVAILABLE;
    let message = format!(
        "system/security/keystore2/src/service.rs:235 KeystoreService::get_security_level\n\nCaused by:\n    0: system/security/keystore2/src/service.rs:248: No such security level.\n    1: Error::Km({code:?})"
    );
    PrecomputedServiceReply::Error(Status::new_service_specific_error(code.0, Some(message)))
}

#[cfg(test)]
fn apply_target_security_policy(
    request: &mut ParsedServiceRequest,
    decision: &filter::FilterDecision,
    config: &config::InjectorConfig,
) -> Option<PrecomputedServiceReply> {
    apply_strongbox_and_target_security_policy(request, decision, config, || false)
        .map(|(reply, _)| reply)
}

fn apply_strongbox_and_target_security_policy(
    request: &mut ParsedServiceRequest,
    decision: &filter::FilterDecision,
    config: &config::InjectorConfig,
    strongbox_globally_hidden: impl FnOnce() -> bool,
) -> Option<(PrecomputedServiceReply, StrongboxRejectAction)> {
    let ParsedServiceRequest::GetSecurityLevel { security_level } = request else {
        return None;
    };
    use crate::android::hardware::security::keymint::SecurityLevel::SecurityLevel;
    // When android.hardware.strongbox_keystore is globally hidden in the active
    // boot, reject every explicit StrongBox request with HARDWARE_TYPE_UNAVAILABLE
    // regardless of caller scope, disable_native_strongbox, or per-app overrides
    // so keystore2 matches PackageManager across all apps.
    if *security_level == SecurityLevel::STRONGBOX {
        if strongbox_globally_hidden() {
            return Some((
                strongbox_unavailable_reply(),
                StrongboxRejectAction::GloballyHidden,
            ));
        }
        if !decision.allowed || !config.intercept.get_security_level {
            return None;
        }
        let mode = config.target_security_mode_for(&decision.packages)?;
        return match mode {
            config::TargetSecurityMode::Strongbox => None,
            config::TargetSecurityMode::Tee => {
                *security_level = SecurityLevel::TRUSTED_ENVIRONMENT;
                None
            }
            config::TargetSecurityMode::GlobalDefault if config.disable_native_strongbox => Some((
                strongbox_unavailable_reply(),
                StrongboxRejectAction::GlobalDefaultDisabled,
            )),
            config::TargetSecurityMode::GlobalDefault => None,
        };
    }

    if !decision.allowed || !config.intercept.get_security_level {
        return None;
    }
    let mode = config.target_security_mode_for(&decision.packages)?;
    match mode {
        config::TargetSecurityMode::Strongbox => {
            if strongbox_globally_hidden() {
                debug!(
                    "event=security_level_policy packages={:?} mode=Strongbox suppressed=strongbox_globally_hidden keeping={:?}",
                    decision.packages, security_level
                );
                return None;
            }
            *security_level = SecurityLevel::STRONGBOX;
            None
        }
        config::TargetSecurityMode::Tee => {
            *security_level = SecurityLevel::TRUSTED_ENVIRONMENT;
            None
        }
        config::TargetSecurityMode::GlobalDefault => None,
    }
}

pub(super) fn security_level_scoop_enabled(intercept: &config::InterceptConfig) -> bool {
    intercept.keystore_surface_enabled()
}

fn is_known_keystore_interface(interface: &str) -> bool {
    identify::KNOWN_KEYSTORE_INTERFACES.contains(&interface)
}

pub(in crate::hook) unsafe fn handle_br_transaction(
    connection: BinderStateKey,
    tr: &mut binder_transaction_data,
    caller_sid: Option<String>,
    command_name: &str,
) -> bool {
    let expects_reply = (tr.flags & super::super::binder::TF_ONE_WAY) == 0;
    if expects_reply {
        push_pending_frame(connection);
    }

    if forward::is_bypassed() {
        debug!(
            "skipped {} because bypass is active: code=0x{:x} uid={} pid={}",
            command_name, tr.code, tr.sender_euid, tr.sender_pid
        );
        return false;
    }

    let cfg = config::get();
    if !cfg.main.enabled {
        debug!("event=decision injector disabled by config");
        return false;
    }

    let Some(parcel_bytes) = super::super::binder::transaction_data_bytes(tr) else {
        warn!(
            "event=decision null parcel buffer for {} code=0x{:x} uid={} pid={}",
            command_name, tr.code, tr.sender_euid, tr.sender_pid
        );
        return false;
    };

    let (data, data_size, offsets, offsets_size) = transaction_parts(tr);
    let request_interface =
        match parcel::peek_request_interface(data, data_size, offsets, offsets_size) {
            Ok(interface) => interface,
            Err(error) => {
                if parcel::contains_known_keystore_interface(parcel_bytes) {
                    debug!(
                        "event=decision failed to read keystore interface code=0x{:x}: {:#}",
                        tr.code, error
                    );
                }
                return false;
            }
        };
    if !is_known_keystore_interface(&request_interface) {
        return false;
    }
    // keystore2 publishes the service, authorization, and maintenance interfaces
    // as separate binder nodes, and every AIDL stub rejects a foreign interface
    // token before dispatch. Only handle a request as the interface its node
    // serves; anything else is left to the real stub.
    let target = target_from_transaction(tr);
    let interface = KeystoreInterface::from_token(&request_interface)
        .expect("known keystore interface token is classified");
    if let BindingDecision::ForeignToken { bound } =
        observe_request(target, interface, i64::from(tr.sender_euid.max(0)))
    {
        let (ptr, cookie) = target
            .map(|target| (target.ptr, target.cookie))
            .unwrap_or_default();
        info!(
            "event=decision interface_token_mismatch command={} token={} bound={:?} target ptr=0x{:x} cookie=0x{:x} code=0x{:x} uid={} pid={}; leaving the transaction to the system stub",
            command_name,
            request_interface,
            bound,
            ptr,
            cookie,
            tr.code,
            tr.sender_euid,
            tr.sender_pid,
        );
        return false;
    }
    let caller = CallerInfo {
        uid: i64::from(tr.sender_euid.max(0)),
        sid: caller_sid.unwrap_or_default(),
        pid: i64::from(tr.sender_pid),
    };
    let caller_uid = caller.uid;
    // Authorization events are emitted by system auth components, not by the
    // app that later uses an auth-bound key. Mirror this global keystore state
    // after the system service accepts it; scoop still gates app key traffic.
    if request_interface == identify::KEYSTORE_AUTHORIZATION_INTERFACE {
        let request = match parcel::parse_authorization_request(
            data,
            data_size,
            offsets,
            offsets_size,
            tr.code,
        ) {
            Ok(request) => request,
            Err(error) => {
                debug!(
                    "event=decision failed to parse IKeystoreAuthorization request code=0x{:x}: {:#}",
                    tr.code, error
                );
                return false;
            }
        };

        let method = request.method();
        info!(
            "event=decision command={} authorization_method={:?} code=0x{:x} uid={} pid={} sid='{}'; mirroring auth state to ommega after system success",
            command_name,
            method,
            tr.code,
            caller.uid,
            caller.pid,
            caller.sid,
        );

        let requires_mirror = authorization_requires_mirror(&request);
        let failure_policy = authorization_mirror_failure_policy(&request);
        let mut pending = PendingAuthorizationCall {
            request,
            method,
            caller,
            mirror_update: None,
        };
        if requires_mirror && !expects_reply {
            if failure_policy == MirrorFailurePolicy::BestEffort {
                warn!(
                    "event=mirror cannot confirm one-way best-effort authorization {:?} for uid={} pid={}; preserving System mutation without an ommega mirror",
                    method, caller_uid, pending.caller.pid
                );
                return false;
            }
            poison_mirror_lane(MirrorStateKind::Authorization);
            warn!(
                "event=mirror cannot confirm one-way authorization {:?} for uid={} pid={}; preserving System mutation while ommega routes fail closed until keystore2 restarts",
                method, caller_uid, pending.caller.pid
            );
            return false;
        }
        if requires_mirror {
            match reserve_mirror_update(MirrorStateKind::Authorization, failure_policy) {
                Ok(reservation) => pending.mirror_update = Some(reservation),
                Err(error) if failure_policy == MirrorFailurePolicy::BestEffort => {
                    warn!(
                        "event=mirror failed to reserve in-memory best-effort authorization {:?} update for uid={} pid={}: {:#}; preserving System mutation without an ommega mirror",
                        method, caller_uid, pending.caller.pid, error
                    );
                }
                Err(error) => {
                    poison_mirror_lane(MirrorStateKind::Authorization);
                    warn!(
                        "event=mirror failed to reserve in-memory authorization {:?} update for uid={} pid={}: {:#}; preserving System mutation while ommega routes fail closed until keystore2 restarts",
                        method, caller_uid, pending.caller.pid, error
                    );
                }
            }
        }
        if expects_reply {
            replace_top_pending(connection, PendingCall::Authorization(pending));
        }
        return false;
    }

    // Maintenance calls mostly carry global keystore state, so mirror them after
    // system success. migrateKeyNamespace moves app keys, so scoop-routed callers
    // use ommega as the authoritative business path.
    if request_interface == identify::KEYSTORE_MAINTENANCE_INTERFACE {
        let request = match parcel::parse_maintenance_request(
            data,
            data_size,
            offsets,
            offsets_size,
            tr.code,
        ) {
            Ok(request) => request,
            Err(error) => {
                debug!(
                    "event=decision failed to parse IKeystoreMaintenance request code=0x{:x}: {:#}",
                    tr.code, error
                );
                return false;
            }
        };

        let method = request.method();
        let (route, packages, reason) = match &request {
            ParsedMaintenanceRequest::MigrateKeyNamespace { .. } => {
                let decision = evaluate_caller(&caller, &cfg);
                (
                    if decision.allowed {
                        RouteTarget::Ommega
                    } else {
                        RouteTarget::System
                    },
                    decision.packages,
                    Some(decision.reason),
                )
            }
            _ => (RouteTarget::System, Vec::new(), None),
        };
        let mut pending = PendingMaintenanceCall {
            request,
            caller,
            route,
            mirror_update: None,
        };
        let precomputed = if pending.route == RouteTarget::Ommega
            && matches!(
                &pending.request,
                ParsedMaintenanceRequest::MigrateKeyNamespace { .. }
            ) {
            match precompute_ommega_migrate_reply(&pending) {
                OmmegaMigratePrecompute::Reply(reply) => {
                    block_system_request(tr);
                    Some(reply)
                }
            }
        } else {
            None
        };
        let request_rewritten = precomputed.is_some();
        let route_note = if matches!(
            &pending.request,
            ParsedMaintenanceRequest::MigrateKeyNamespace { .. }
        ) {
            "using caller scoop decision as authoritative business path"
        } else {
            "mirroring maintenance state to ommega after system success"
        };
        info!(
            "event=decision command={} maintenance_method={:?} code=0x{:x} uid={} pid={} sid='{}' packages={:?} route={:?} reason={:?}; {}",
            command_name,
            method,
            tr.code,
            caller_uid,
            pending.caller.pid,
            pending.caller.sid,
            packages,
            pending.route,
            reason,
            route_note,
        );

        let requires_mirror =
            pending.route == RouteTarget::System && maintenance_requires_mirror(&pending.request);
        if requires_mirror && !expects_reply {
            poison_mirror_lane(MirrorStateKind::Maintenance);
            warn!(
                "event=mirror cannot confirm one-way maintenance {:?} for uid={} pid={}; preserving System mutation while ommega routes fail closed until keystore2 restarts",
                method, caller_uid, pending.caller.pid
            );
            return request_rewritten;
        }
        if requires_mirror {
            match reserve_mirror_update(
                MirrorStateKind::Maintenance,
                MirrorFailurePolicy::FailClosed,
            ) {
                Ok(reservation) => pending.mirror_update = Some(reservation),
                Err(error) => {
                    poison_mirror_lane(MirrorStateKind::Maintenance);
                    warn!(
                        "event=mirror failed to reserve in-memory maintenance {:?} update for uid={} pid={}: {:#}; preserving System mutation while ommega routes fail closed until keystore2 restarts",
                        method, caller_uid, pending.caller.pid, error
                    );
                }
            }
        }
        if !expects_reply {
            return request_rewritten;
        }
        if let Some(reply) = precomputed {
            replace_top_pending(
                connection,
                PendingCall::PrecomputedMaintenance(pending, reply),
            );
        } else {
            replace_top_pending(connection, PendingCall::Maintenance(pending));
        }
        return request_rewritten;
    }

    if request_interface == identify::KEYSTORE_SERVICE_INTERFACE {
        let mut decision = evaluate_caller(&caller, &cfg);
        let delegation_result = apply_delegated_caller_scope_with_probe(
            &mut decision,
            &caller,
            &cfg,
            probe_ommega_delegated_scope,
        );
        let mut request = match parcel::parse_service_request(
            data,
            data_size,
            offsets,
            offsets_size,
            tr.code,
        ) {
            Ok(request) => request,
            Err(error) => {
                if decision.allowed
                    && identify::is_ommega_service_route_enabled(&cfg.intercept)
                    && identify::service_method_from_code(tr.code).is_some()
                {
                    let original_code = tr.code;
                    let status = parse_error_status_code(&error);
                    warn!(
                            "event=decision failed to parse scoped IKeystoreService request code=0x{:x} uid={} pid={}: {:#}; blocking system fallback and returning {}",
                            original_code, caller.uid, caller.pid, error, status
                        );
                    block_system_request(tr);
                    if expects_reply {
                        replace_top_pending(
                            connection,
                            PendingCall::PrecomputedParseError(PendingParseErrorCall {
                                interface: "service",
                                code: original_code,
                                caller,
                                reply: Some(PrecomputedRawReply::from_parse_error(&error)),
                            }),
                        );
                    }
                    return true;
                }
                debug!(
                    "event=decision failed to parse IKeystoreService request code=0x{:x}: {:#}",
                    tr.code, error
                );
                return false;
            }
        };

        let method = request.method();
        let original_code = tr.code;
        let requested_security_level = match &request {
            ParsedServiceRequest::GetSecurityLevel { security_level } => Some(*security_level),
            _ => None,
        };
        debug!(
            "event=service_request_enter method={:?} code=0x{:x} uid={} pid={} requested={:?}",
            method, original_code, caller.uid, caller.pid, requested_security_level
        );
        resolve_global_policy_packages(&mut decision, &cfg, &request, || {
            let _guard = BypassGuard::enter();
            ipc::resolve_packages_for_uid(caller.uid as u32)
        });
        if let Some((reply, action)) = apply_strongbox_and_target_security_policy(
            &mut request,
            &decision,
            &cfg,
            ipc::strongbox_feature_globally_hidden,
        ) {
            info!(
                "event=compat command={} service_method={:?} code=0x{:x} uid={} pid={} sid='{}' packages={:?} allowed={} action={} error_code={}",
                command_name,
                method,
                original_code,
                caller.uid,
                caller.pid,
                caller.sid,
                decision.packages,
                decision.allowed,
                action.as_str(),
                crate::android::hardware::security::keymint::ErrorCode::ErrorCode::HARDWARE_TYPE_UNAVAILABLE.0,
            );
            block_system_request(tr);
            if expects_reply {
                let pending = PendingServiceCall {
                    request,
                    caller,
                    packages: decision.packages,
                    route: if decision.allowed {
                        RouteTarget::Ommega
                    } else {
                        RouteTarget::System
                    },
                };
                replace_top_pending(connection, PendingCall::PrecomputedService(pending, reply));
            }
            return true;
        }
        if let (
            Some(requested),
            ParsedServiceRequest::GetSecurityLevel {
                security_level: effective,
            },
        ) = (requested_security_level, &request)
        {
            let mode = cfg.target_security_mode_for(&decision.packages);
            if requested != *effective
                || matches!(
                    mode,
                    Some(config::TargetSecurityMode::Strongbox | config::TargetSecurityMode::Tee)
                )
            {
                info!(
                    "event=security_level_policy uid={} pid={} packages={:?} requested={:?} effective={:?} mode={:?} global_disable={}",
                    caller.uid,
                    caller.pid,
                    decision.packages,
                    requested,
                    effective,
                    mode,
                    cfg.disable_native_strongbox,
                );
            }
        }
        let allow_ommega_grant = match delegation_result.and_then(|()| {
            should_allow_ommega_grant_service_request_with_probe(
                &request,
                &decision,
                &caller,
                probe_ommega_grant,
            )
        }) {
            Ok(allow) => allow,
            Err(error) => {
                warn!(
                    "event=decision ommega grant ownership probe failed for uid={} pid={}: {:#}; returning SYSTEM_ERROR without executing System",
                    caller.uid, caller.pid, error
                );
                block_system_request(tr);
                if expects_reply {
                    let pending = PendingServiceCall {
                        request,
                        caller,
                        packages: decision.packages,
                        route: RouteTarget::Ommega,
                    };
                    replace_top_pending(
                        connection,
                        PendingCall::PrecomputedService(
                            pending,
                            PrecomputedServiceReply::Error(Status::new_service_specific_error(
                                ResponseCode::SYSTEM_ERROR.0,
                                None,
                            )),
                        ),
                    );
                }
                return true;
            }
        };
        let mut route = if allow_ommega_grant {
            RouteTarget::Ommega
        } else {
            route_for_service_request(&request, &cfg.intercept)
        };
        if !decision.allowed && !allow_ommega_grant {
            info!(
                "event=decision command={} service_method={:?} code=0x{:x} uid={} pid={} sid='{}' packages={:?} allowed=false reason={:?}; routing request to System",
                command_name,
                method,
                original_code,
                caller.uid,
                caller.pid,
                caller.sid,
                decision.packages,
                decision.reason,
            );
            route = RouteTarget::System;
        }
        if allow_ommega_grant {
            info!(
                "event=decision command={} service_method={:?} code=0x{:x} uid={} pid={} sid='{}' packages={:?} allowed=true reason={:?} ommega_grant=true",
                command_name,
                method,
                original_code,
                caller.uid,
                caller.pid,
                caller.sid,
                decision.packages,
                decision.reason,
            );
        }

        let precomputed_service_reply = if route == RouteTarget::Ommega
            && matches!(
                method,
                ServiceMethod::UpdateSubcomponent
                    | ServiceMethod::Grant
                    | ServiceMethod::Ungrant
                    | ServiceMethod::DeleteKey
            ) {
            match precompute_ommega_service_mutator_reply(&request, &caller) {
                OmmegaServicePrecompute::Reply(reply) => {
                    block_system_request(tr);
                    Some(reply)
                }
            }
        } else {
            None
        };
        let request_rewritten = precomputed_service_reply.is_some();

        info!(
            "event=decision command={} service_method={:?} code=0x{:x} uid={} pid={} sid='{}' packages={:?} allowed={} reason={:?}",
            command_name,
            method,
            original_code,
            caller.uid,
            caller.pid,
            caller.sid,
            decision.packages,
            decision.allowed,
            decision.reason,
        );
        info!(
            "event=route method={:?} uid={} pid={} route={:?}",
            method, caller.uid, caller.pid, route
        );

        let pending = PendingServiceCall {
            request,
            caller,
            packages: decision.packages,
            route,
        };
        if !expects_reply {
            if let Some(reply) = precomputed_service_reply.as_ref() {
                if let Err(error) = build_precomputed_service_reply(reply) {
                    warn!(
                        "event=route failed to build one-way ommega service {:?} reply for uid={} pid={}: {:#}",
                        method, caller_uid, pending.caller.pid, error
                    );
                }
                return request_rewritten;
            }
        }
        if expects_reply {
            if let Some(reply) = precomputed_service_reply {
                replace_top_pending(connection, PendingCall::PrecomputedService(pending, reply));
            } else {
                replace_top_pending(connection, PendingCall::Service(pending));
            }
        }
        return request_rewritten;
    }

    let Some(target) = target_from_transaction(tr) else {
        debug!(
            "event=decision skipping keystore request without local target code=0x{:x} target={}",
            tr.code,
            format_target(tr)
        );
        return false;
    };

    if request_interface == identify::KEYSTORE_SECURITY_LEVEL_INTERFACE {
        let mut decision = evaluate_caller(&caller, &cfg);
        let Some(target_info) = tracker::lookup_security_level_target(target) else {
            debug!(
                "event=decision skipping IKeystoreSecurityLevel request for unmapped target ptr=0x{:x} cookie=0x{:x}",
                target.ptr, target.cookie
            );
            return false;
        };

        let delegation_result = apply_delegated_caller_scope_with_probe(
            &mut decision,
            &caller,
            &cfg,
            probe_ommega_delegated_scope,
        );
        let request = match parcel::parse_security_level_request(
            data,
            data_size,
            offsets,
            offsets_size,
            tr.code,
        ) {
            Ok(request) => request,
            Err(error) => {
                if decision.allowed
                    && security_level_scoop_enabled(&cfg.intercept)
                    && identify::security_level_method_from_code(tr.code).is_some()
                {
                    let original_code = tr.code;
                    let status = parse_error_status_code(&error);
                    warn!(
                        "event=decision failed to parse scoped IKeystoreSecurityLevel request code=0x{:x} uid={} pid={}: {:#}; blocking system fallback and returning {}",
                        original_code, caller.uid, caller.pid, error, status
                    );
                    block_system_request(tr);
                    if expects_reply {
                        replace_top_pending(
                            connection,
                            PendingCall::PrecomputedParseError(PendingParseErrorCall {
                                interface: "security-level",
                                code: original_code,
                                caller,
                                reply: Some(PrecomputedRawReply::from_parse_error(&error)),
                            }),
                        );
                    }
                    return true;
                }
                debug!(
                    "event=decision failed to parse IKeystoreSecurityLevel request code=0x{:x}: {:#}",
                    tr.code, error
                );
                return false;
            }
        };

        let method = request.method();
        let allow_unknown_ommega_route = match delegation_result.and_then(|()| {
            should_allow_ommega_grant_security_level_request_with_probe(
                &request,
                &decision,
                &caller,
                probe_ommega_grant,
            )
        }) {
            Ok(allow) => allow,
            Err(error) => {
                warn!(
                    "event=decision ommega grant ownership probe failed for uid={} pid={}: {:#}; returning SYSTEM_ERROR without executing System",
                    caller.uid, caller.pid, error
                );
                block_system_request(tr);
                if expects_reply {
                    let pending = PendingSecurityLevelCall {
                        request,
                        caller,
                        packages: decision.packages,
                        route: RouteTarget::Ommega,
                        security_level: target_info.security_level,
                    };
                    replace_top_pending(
                        connection,
                        PendingCall::PrecomputedSecurityLevel(
                            pending,
                            Box::new(Some(synthetic_fallback_reply())),
                        ),
                    );
                }
                return true;
            }
        };
        // Keystore2 shares each security-level Binder between getSecurityLevel and getKeyEntry.
        let scoop_enabled = security_level_scoop_enabled(&cfg.intercept);
        let route = if allow_unknown_ommega_route || decision.allowed && scoop_enabled {
            RouteTarget::Ommega
        } else {
            RouteTarget::System
        };
        if !decision.allowed && !allow_unknown_ommega_route {
            info!(
                "event=decision command={} security_level_method={:?} code=0x{:x} uid={} pid={} sid='{}' packages={:?} allowed=false reason={:?} target=ptr:0x{:x}/cookie:0x{:x} security_level={:?}; routing request to System",
                command_name,
                method,
                tr.code,
                caller.uid,
                caller.pid,
                caller.sid,
                decision.packages,
                decision.reason,
                target.ptr,
                target.cookie,
                target_info.security_level,
            );
        }

        info!(
            "event=decision command={} security_level_method={:?} code=0x{:x} uid={} pid={} sid='{}' packages={:?} allowed={} reason={:?} target=ptr:0x{:x}/cookie:0x{:x} security_level={:?} scoop_enabled={} ommega_derived_route={}",
            command_name,
            method,
            tr.code,
            caller.uid,
            caller.pid,
            caller.sid,
            decision.packages,
            decision.allowed,
            decision.reason,
            target.ptr,
            target.cookie,
            target_info.security_level,
            scoop_enabled,
            allow_unknown_ommega_route,
        );
        info!(
            "event=route security_level_method={:?} uid={} pid={} route={:?} security_level={:?}",
            method, caller.uid, caller.pid, route, target_info.security_level
        );

        let pending = PendingSecurityLevelCall {
            request,
            caller,
            packages: decision.packages,
            route,
            security_level: target_info.security_level,
        };
        if expects_reply && pending.route == RouteTarget::Ommega {
            let reply = match build_ommega_security_level_reply(&pending, true) {
                Ok(Some(reply)) => reply,
                Ok(None) => {
                    warn!(
                        "event=route security-level {:?} ommega unavailable for uid={} pid={}; returning SYSTEM_ERROR without executing System",
                        method, caller_uid, pending.caller.pid
                    );
                    synthetic_fallback_reply()
                }
                Err(error) => {
                    warn!(
                        "event=route failed to precompute authoritative ommega security-level {:?} reply for uid={} pid={}: {:#}; returning SYSTEM_ERROR without executing System",
                        method, caller_uid, pending.caller.pid, error
                    );
                    synthetic_fallback_reply()
                }
            };
            block_system_request(tr);
            replace_top_pending(
                connection,
                PendingCall::PrecomputedSecurityLevel(pending, Box::new(Some(reply))),
            );
            return true;
        }
        if !expects_reply
            && route == RouteTarget::Ommega
            && can_execute_one_way(SyntheticTargetKind::SecurityLevel, tr.code)
        {
            return handle_ommega_one_way_security_level_request(tr, &pending);
        }
        if expects_reply {
            replace_top_pending(connection, PendingCall::SecurityLevel(pending));
        }
        return false;
    }

    if request_interface == identify::KEYSTORE_OPERATION_INTERFACE {
        let Some(operation_target) = lookup_operation_target(target) else {
            debug!(
                "event=decision skipping IKeystoreOperation request for unmapped target ptr=0x{:x} cookie=0x{:x}",
                target.ptr, target.cookie
            );
            return false;
        };

        let request = match parcel::parse_operation_request(
            data,
            data_size,
            offsets,
            offsets_size,
            tr.code,
        ) {
            Ok(request) => request,
            Err(error) => {
                if operation_target.route == RouteTarget::Ommega
                    && identify::operation_method_from_code(tr.code).is_some()
                {
                    let original_code = tr.code;
                    let status = parse_error_status_code(&error);
                    warn!(
                        "event=decision failed to parse ommega IKeystoreOperation request code=0x{:x} uid={} pid={}: {:#}; blocking system fallback and returning {}",
                        original_code, caller.uid, caller.pid, error, status
                    );
                    block_system_request(tr);
                    if expects_reply {
                        replace_top_pending(
                            connection,
                            PendingCall::PrecomputedParseError(PendingParseErrorCall {
                                interface: "operation",
                                code: original_code,
                                caller,
                                reply: Some(PrecomputedRawReply::from_parse_error(&error)),
                            }),
                        );
                    }
                    return true;
                }
                debug!(
                    "event=decision failed to parse IKeystoreOperation request code=0x{:x}: {:#}",
                    tr.code, error
                );
                return false;
            }
        };

        let method = request.method();

        info!(
            "event=decision command={} operation_method={:?} code=0x{:x} uid={} pid={} sid='{}' target=ptr:0x{:x}/cookie:0x{:x}",
            command_name,
            method,
            tr.code,
            caller.uid,
            caller.pid,
            caller.sid,
            target.ptr,
            target.cookie,
        );
        info!(
            "event=route operation_method={:?} uid={} pid={} route={:?}",
            method, caller.uid, caller.pid, operation_target.route
        );

        let pending = PendingOperationCall {
            request,
            caller,
            target,
        };
        if !expects_reply
            && operation_target.route == RouteTarget::Ommega
            && can_execute_one_way(SyntheticTargetKind::Operation, tr.code)
        {
            return handle_ommega_one_way_operation_request(tr, &pending);
        }
        if expects_reply {
            replace_top_pending(connection, PendingCall::Operation(pending));
        }
        return false;
    }

    debug!(
        "event=decision skipping unsupported keystore interface request code=0x{:x}",
        tr.code
    );

    false
}

unsafe fn handle_ommega_one_way_security_level_request(
    tr: &mut binder_transaction_data,
    pending: &PendingSecurityLevelCall,
) -> bool {
    match build_security_level_reply_rewrite(tr, pending) {
        Ok(Some(_)) => {
            block_system_request(tr);
            true
        }
        Ok(None) => {
            block_system_request(tr);
            true
        }
        Err(error) => {
            warn!(
                "event=route failed to execute one-way ommega security-level {:?} for uid={} pid={}: {:#}; consuming original system request",
                pending.request.method(), pending.caller.uid, pending.caller.pid, error
            );
            block_system_request(tr);
            true
        }
    }
}

unsafe fn handle_ommega_one_way_operation_request(
    tr: &mut binder_transaction_data,
    pending: &PendingOperationCall,
) -> bool {
    if let Err(error) = build_operation_reply_rewrite(pending) {
        warn!(
            "event=route failed to execute one-way ommega operation {:?} for uid={} pid={}: {:#}; consuming original system request",
            pending.request.method(), pending.caller.uid, pending.caller.pid, error
        );
    }
    block_system_request(tr);
    true
}

fn block_system_request(tr: &mut binder_transaction_data) {
    // Keep the parcel intact; the interceptor owns any receive-buffer shadow.
    tr.code = u32::MAX;
}

#[cfg(test)]
mod tests;
