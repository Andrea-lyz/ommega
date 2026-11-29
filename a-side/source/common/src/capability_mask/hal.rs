//! Fail-closed StrongBox HAL discovery, safety classification, and runtime state.
//!
//! Stopping a vendor StrongBox init service removes its entries from
//! `servicemanager`'s runtime table (`ServiceManager::binderDied()`). To ensure
//! this can never disrupt TEE KeyMint, lockscreen credentials (Weaver /
//! Gatekeeper / AuthSecret), or eSE/NFC services, every candidate must pass a
//! strict isolation check before any stop action is permitted.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

use anyhow::{bail, Result};

pub const HAL_STATE_PATH: &str = "/data/adb/ommega/strongbox-hal.state";
pub const PREPARE_SUMMARY_PATH: &str = "/data/adb/ommega/capability-prepare.json";
pub const OVERLAY_MANIFEST_NAME: &str = ".capability-overlay-files";

pub const STRONGBOX_KEYMINT_SERVICE: &str =
    "android.hardware.security.keymint.IKeyMintDevice/strongbox";
pub const STRONGBOX_KEYMASTER_SERVICE: &str =
    "android.hardware.keymaster.IKeymasterDevice/strongbox";
pub const STRONGBOX_RKP_SERVICE: &str =
    "android.hardware.security.keymint.IRemotelyProvisionedComponent/strongbox";
pub const STRONGBOX_SHAREDSECRET_SERVICE: &str =
    "android.hardware.security.sharedsecret.ISharedSecret/strongbox";
pub const TEE_KEYMINT_SERVICE: &str = "android.hardware.security.keymint.IKeyMintDevice/default";
pub const TEE_KEYMASTER_SERVICE: &str = "android.hardware.keymaster.IKeymasterDevice/default";

const MAX_HAL_STATE: usize = 4096;

/// Interface / daemon tokens that must NEVER be co-hosted in a StrongBox
/// service we stop.
const FORBIDDEN_COHOSTED_TOKENS: &[&str] = &[
    "weaver",
    "authsecret",
    "gatekeeper",
    "secure_element",
    "secureelement",
    "confirmationui",
];

const FORBIDDEN_DEFAULT_INTERFACES: &[&str] = &[
    "ikeymintdevice/default",
    "ikeymasterdevice/default",
    "isharedsecret/default",
    "iremotelyprovisionedcomponent/default",
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InitServiceDef {
    pub source_path: PathBuf,
    pub name: String,
    pub binary: String,
    pub args: Vec<String>,
    pub classes: Vec<String>,
    pub user: Option<String>,
    pub groups: Vec<String>,
    pub interfaces: Vec<String>,
    pub oneshot: bool,
    pub disabled: bool,
    pub critical: bool,
    pub reboot_on_failure: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveProcess {
    pub pid: u32,
    pub binary: String,
    pub cmdline: String,
}

#[derive(Clone, Debug, Default)]
pub struct HalEnvironment {
    pub services: Vec<InitServiceDef>,
    /// `init.svc.<name>` -> state (`"running"`, `"stopped"`, etc.).
    pub service_states: BTreeMap<String, String>,
    pub processes: Vec<LiveProcess>,
    /// Exact service names reported by `servicemanager` (`service list`).
    pub registered_services: BTreeSet<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HalDecision {
    Eligible {
        service: String,
        binary: String,
        running: bool,
        lazy: bool,
    },
    NotPresent {
        reason: String,
    },
    SkippedUnsafe {
        service: Option<String>,
        reason: String,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HalRuntimeState {
    pub boot_id: String,
    pub service: String,
    pub stopped_by_ommega: bool,
    pub status: String,
    pub lazy: bool,
    pub reason: String,
}

pub fn is_valid_init_service_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

fn sanitize_single_line(value: &str) -> String {
    value
        .chars()
        .map(|c| if c == '\n' || c == '\r' { ' ' } else { c })
        .collect::<String>()
        .trim()
        .to_string()
}

impl HalRuntimeState {
    pub fn serialize(&self) -> Result<String> {
        if !self.service.is_empty() && !is_valid_init_service_name(&self.service) {
            bail!("invalid init service name {:?}", self.service);
        }
        Ok(format!(
            "version=1\nboot_id={}\nservice={}\nstopped_by_ommega={}\nstatus={}\nlazy={}\nreason={}\n",
            sanitize_single_line(&self.boot_id),
            self.service,
            self.stopped_by_ommega,
            sanitize_single_line(&self.status),
            self.lazy,
            sanitize_single_line(&self.reason),
        ))
    }

    pub fn parse(text: &str) -> Result<Self> {
        if text.len() > MAX_HAL_STATE {
            bail!("StrongBox HAL state too large");
        }
        let mut version = false;
        let mut state = Self::default();
        for line in text.lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (key, value) = line
                .split_once('=')
                .ok_or_else(|| anyhow::anyhow!("invalid StrongBox HAL state line"))?;
            let value = value.trim();
            match key.trim() {
                "version" if value == "1" => version = true,
                "boot_id" => state.boot_id = value.to_string(),
                "service" => {
                    if !value.is_empty() && !is_valid_init_service_name(value) {
                        bail!("invalid init service name in StrongBox HAL state");
                    }
                    state.service = value.to_string();
                }
                "stopped_by_ommega" => match value {
                    "true" => state.stopped_by_ommega = true,
                    "false" => state.stopped_by_ommega = false,
                    _ => bail!("invalid stopped_by_ommega value"),
                },
                "status" => state.status = value.to_string(),
                "lazy" => match value {
                    "true" => state.lazy = true,
                    "false" => state.lazy = false,
                    _ => bail!("invalid lazy value"),
                },
                "reason" => state.reason = value.to_string(),
                _ => bail!("unsupported key in StrongBox HAL state"),
            }
        }
        if !version {
            bail!("missing version in StrongBox HAL state");
        }
        Ok(state)
    }
}

/// Parse Android init `.rc` service definitions from a single file.
pub fn parse_init_rc(source_path: &Path, content: &str) -> Vec<InitServiceDef> {
    let mut services = Vec::new();
    let mut current: Option<InitServiceDef> = None;

    for raw_line in content.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let is_indented = raw_line.starts_with(' ') || raw_line.starts_with('\t');
        if !is_indented {
            if let Some(svc) = current.take() {
                services.push(svc);
            }
            let mut tokens = trimmed.split_whitespace();
            if tokens.next() == Some("service") {
                if let (Some(name), Some(binary)) = (tokens.next(), tokens.next()) {
                    current = Some(InitServiceDef {
                        source_path: source_path.to_path_buf(),
                        name: name.to_string(),
                        binary: binary.to_string(),
                        args: tokens.map(str::to_string).collect(),
                        ..Default::default()
                    });
                }
            }
            continue;
        }

        let Some(svc) = current.as_mut() else {
            continue;
        };
        let mut tokens = trimmed.split_whitespace();
        let Some(keyword) = tokens.next() else {
            continue;
        };
        match keyword {
            "class" => svc.classes.extend(tokens.map(str::to_string)),
            "user" => {
                if let Some(u) = tokens.next() {
                    svc.user = Some(u.to_string());
                }
            }
            "group" => svc.groups.extend(tokens.map(str::to_string)),
            "interface" => {
                let rest: Vec<&str> = tokens.collect();
                if rest.len() >= 2 {
                    // Format: `interface <fqname> <instance>` (HIDL or AIDL)
                    svc.interfaces.push(format!("{}/{}", rest[0], rest[1]));
                } else if rest.len() == 1 {
                    svc.interfaces.push(rest[0].to_string());
                }
            }
            "oneshot" => svc.oneshot = true,
            "disabled" => svc.disabled = true,
            "critical" => svc.critical = true,
            "reboot_on_failure" => svc.reboot_on_failure = true,
            _ => {}
        }
    }

    if let Some(svc) = current {
        services.push(svc);
    }
    services
}

/// Scan `/vendor/etc/init`, `/odm/etc/init`, and `/system/etc/init` under
/// `root` for all `.rc` service definitions.
pub fn scan_init_rc_services(root: &Path) -> Vec<InitServiceDef> {
    let mut services = Vec::new();
    for dir_rel in ["vendor/etc/init", "odm/etc/init", "system/etc/init"] {
        let dir = root.join(dir_rel);
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        let mut paths: Vec<PathBuf> = entries
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
            .map(|e| e.path())
            .filter(|p| {
                p.extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("rc"))
            })
            .collect();
        paths.sort();
        for path in paths {
            if let Ok(text) = fs::read_to_string(&path) {
                services.extend(parse_init_rc(&path, &text));
            }
        }
    }
    services
}

/// Parse `service list` stdout into exact registered service names.
///
/// Handles lines like:
/// `83\tandroid.hardware.security.keymint.IKeyMintDevice/strongbox: []`
pub fn parse_service_list_output(output: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("Found ") {
            continue;
        }
        // Strip leading `<index>\t` or `<index> ` if present.
        let rest = if let Some((_, after_tab)) = trimmed.split_once('\t') {
            after_tab.trim()
        } else if let Some((first, after_space)) = trimmed.split_once(' ') {
            if first.bytes().all(|b| b.is_ascii_digit()) {
                after_space.trim()
            } else {
                trimmed
            }
        } else {
            trimmed
        };
        let name = rest.split_once(':').map(|(n, _)| n).unwrap_or(rest).trim();
        if !name.is_empty() {
            names.insert(name.to_string());
        }
    }
    names
}

pub fn has_strongbox_registered(registered: &BTreeSet<String>) -> bool {
    registered.contains(STRONGBOX_KEYMINT_SERVICE)
        || registered.contains(STRONGBOX_KEYMASTER_SERVICE)
}

pub fn has_tee_registered(registered: &BTreeSet<String>) -> bool {
    registered.contains(TEE_KEYMINT_SERVICE) || registered.contains(TEE_KEYMASTER_SERVICE)
}

fn service_declares_strongbox_interface(svc: &InitServiceDef) -> bool {
    svc.interfaces.iter().any(|iface| {
        let lower = iface.to_ascii_lowercase();
        lower.ends_with("/strongbox")
            && (lower.contains("keymint")
                || lower.contains("keymaster")
                || lower.contains("sharedsecret"))
    })
}

fn service_declares_default_tee_interface(svc: &InitServiceDef) -> bool {
    svc.interfaces.iter().any(|iface| {
        let lower = iface.to_ascii_lowercase();
        FORBIDDEN_DEFAULT_INTERFACES
            .iter()
            .any(|needle| lower.contains(needle))
    })
}

fn is_strongbox_candidate(svc: &InitServiceDef) -> bool {
    if service_declares_strongbox_interface(svc) {
        return true;
    }
    let name = svc.name.to_ascii_lowercase();
    let binary = svc.binary.to_ascii_lowercase();
    let combined = format!("{name} {binary}");
    if combined.contains("strongbox")
        || combined.contains("keymint-sb")
        || combined.contains("keymaster-sb")
        || combined.contains("keymint_sb")
        || combined.contains("keymaster_sb")
    {
        return true;
    }
    let is_km = combined.contains("keymint") || combined.contains("keymaster");
    let is_se_variant = combined.contains("-spu")
        || combined.contains("_spu")
        || combined.contains(".spu")
        || combined.contains("citadel")
        || combined.contains("dauntless");
    is_km && is_se_variant
}

fn is_tee_keymint_service(svc: &InitServiceDef) -> bool {
    if service_declares_default_tee_interface(svc) {
        return true;
    }
    if is_strongbox_candidate(svc) {
        return false;
    }
    let combined = format!(
        "{} {}",
        svc.name.to_ascii_lowercase(),
        svc.binary.to_ascii_lowercase()
    );
    (combined.contains("keymint") || combined.contains("keymaster"))
        && !combined.contains("gatekeeper")
}

fn forbidden_reason_for_service(svc: &InitServiceDef) -> Option<String> {
    if service_declares_default_tee_interface(svc) {
        return Some("co-hosts default TEE KeyMint/SharedSecret interface".to_string());
    }
    for iface in &svc.interfaces {
        let lower = iface.to_ascii_lowercase();
        for token in FORBIDDEN_COHOSTED_TOKENS {
            if lower.contains(token) {
                return Some(format!("co-hosts protected interface ({iface})"));
            }
        }
    }
    let identity = format!(
        "{} {} {}",
        svc.name.to_ascii_lowercase(),
        svc.binary.to_ascii_lowercase(),
        svc.args.join(" ").to_ascii_lowercase()
    );
    for token in FORBIDDEN_COHOSTED_TOKENS {
        if identity.contains(token) {
            return Some(format!("service matches protected subsystem ({token})"));
        }
    }
    None
}

fn is_lazy_hal(svc: &InitServiceDef) -> bool {
    svc.oneshot && !svc.interfaces.is_empty()
}

fn service_is_running(svc: &InitServiceDef, env: &HalEnvironment) -> bool {
    if env
        .service_states
        .get(&svc.name)
        .is_some_and(|st| st == "running")
    {
        return true;
    }
    env.processes.iter().any(|p| p.binary == svc.binary)
}

fn pids_for_binary(binary: &str, env: &HalEnvironment) -> BTreeSet<u32> {
    env.processes
        .iter()
        .filter(|p| p.binary == binary)
        .map(|p| p.pid)
        .collect()
}

/// Evaluate whether the device has an unambiguously isolated StrongBox HAL
/// init service that is safe to stop after `sys.boot_completed=1`.
pub fn classify_strongbox_hal(env: &HalEnvironment) -> HalDecision {
    if env.registered_services.is_empty() {
        return HalDecision::SkippedUnsafe {
            service: None,
            reason: "ServiceManager service list unavailable; refusing to stop HAL".to_string(),
        };
    }

    if !has_tee_registered(&env.registered_services) {
        return HalDecision::SkippedUnsafe {
            service: None,
            reason: "TEE KeyMint/Keymaster default service is not registered".to_string(),
        };
    }

    let sb_registered = has_strongbox_registered(&env.registered_services);
    let tee_services: Vec<&InitServiceDef> = env
        .services
        .iter()
        .filter(|svc| is_tee_keymint_service(svc))
        .collect();
    let all_candidates: Vec<&InitServiceDef> = env
        .services
        .iter()
        .filter(|svc| is_strongbox_candidate(svc))
        .collect();

    // Filter out inactive `disabled` non-lazy board stubs when selecting active
    // candidates (e.g. a ROM shipping both NXP and SPU .rc files where one is
    // permanently disabled).
    let active_candidates: Vec<&InitServiceDef> = all_candidates
        .iter()
        .copied()
        .filter(|svc| !(svc.disabled && !is_lazy_hal(svc) && !service_is_running(svc, env)))
        .collect();

    if active_candidates.is_empty() {
        return if sb_registered {
            HalDecision::SkippedUnsafe {
                service: None,
                reason: "StrongBox is registered in ServiceManager, but no isolated init service matched".to_string(),
            }
        } else {
            HalDecision::NotPresent {
                reason: "No StrongBox HAL service found on this device".to_string(),
            }
        };
    }

    if active_candidates.len() > 1 {
        let names = active_candidates
            .iter()
            .map(|s| s.name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        return HalDecision::SkippedUnsafe {
            service: None,
            reason: format!(
                "Multiple StrongBox HAL services matched ({names}); refusing ambiguous stop"
            ),
        };
    }

    let candidate = active_candidates[0];
    if !is_valid_init_service_name(&candidate.name) {
        return HalDecision::SkippedUnsafe {
            service: None,
            reason: "Matched StrongBox service has an unsupported init name".to_string(),
        };
    }

    if candidate.critical || candidate.reboot_on_failure {
        return HalDecision::SkippedUnsafe {
            service: Some(candidate.name.clone()),
            reason: "Init service is marked critical or reboot_on_failure".to_string(),
        };
    }

    if let Some(reason) = forbidden_reason_for_service(candidate) {
        return HalDecision::SkippedUnsafe {
            service: Some(candidate.name.clone()),
            reason,
        };
    }

    // Refuse if any TEE KeyMint service shares the same binary or live PID.
    let candidate_pids = pids_for_binary(&candidate.binary, env);
    for tee in &tee_services {
        if tee.binary == candidate.binary || tee.name == candidate.name {
            return HalDecision::SkippedUnsafe {
                service: Some(candidate.name.clone()),
                reason: format!("Shares binary or service with TEE KeyMint ({})", tee.name),
            };
        }
        let tee_pids = pids_for_binary(&tee.binary, env);
        if !candidate_pids.is_disjoint(&tee_pids) {
            return HalDecision::SkippedUnsafe {
                service: Some(candidate.name.clone()),
                reason: format!("Shares live process with TEE KeyMint ({})", tee.name),
            };
        }
    }

    // Refuse if ANY other init service uses the exact same binary and declares
    // a forbidden interface (e.g. shared Citadel/SE daemon binary).
    for other in &env.services {
        if other.name == candidate.name || other.binary != candidate.binary {
            continue;
        }
        if let Some(reason) = forbidden_reason_for_service(other) {
            return HalDecision::SkippedUnsafe {
                service: Some(candidate.name.clone()),
                reason: format!(
                    "Binary {} is shared with service {} ({reason})",
                    candidate.binary, other.name
                ),
            };
        }
    }

    // Also inspect live processes with matching PID for forbidden cmdline markers.
    for proc_info in &env.processes {
        if !candidate_pids.contains(&proc_info.pid) {
            continue;
        }
        let cmd_lower = proc_info.cmdline.to_ascii_lowercase();
        for token in FORBIDDEN_COHOSTED_TOKENS {
            if cmd_lower.contains(token) {
                return HalDecision::SkippedUnsafe {
                    service: Some(candidate.name.clone()),
                    reason: format!("Live process cmdline matches protected subsystem ({token})"),
                };
            }
        }
    }

    HalDecision::Eligible {
        service: candidate.name.clone(),
        binary: candidate.binary.clone(),
        running: service_is_running(candidate, env),
        lazy: is_lazy_hal(candidate),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pjz110_env() -> HalEnvironment {
        let mut services = Vec::new();
        services.extend(parse_init_rc(
            Path::new("/vendor/etc/init/android.hardware.gatekeeper-service-spu-qti.rc"),
            r#"
service vendor.gatekeeper_spu /vendor/bin/hw/android.hardware.gatekeeper-service-spu-qti
    class early_hal
    user system
    group system
    disabled
"#,
        ));
        services.extend(parse_init_rc(
            Path::new("/vendor/etc/init/android.hardware.security.keymint-service-qti.rc"),
            r#"
service vendor.keymint-qti /vendor/bin/hw/android.hardware.security.keymint-service-qti
    class early_hal
    user system
    group system drmrpc
"#,
        ));
        services.extend(parse_init_rc(
            Path::new(
                "/odm/etc/init/android.hardware.security.keymint3-service.strongbox.nxp.qcom.rc",
            ),
            r#"
service vendor.keymint-strongbox /odm/bin/hw/android.hardware.security.keymint-service.strongbox-nxp
    class early_hal
    user vendor_nxp_strongbox
    group vendor_nxp_strongbox nfc drmrpc
    capabilities WAKE_ALARM
"#,
        ));

        let svclist = r#"
Found 450 services:
82	android.hardware.security.keymint.IKeyMintDevice/default: []
83	android.hardware.security.keymint.IKeyMintDevice/strongbox: []
86	android.hardware.security.keymint.IRemotelyProvisionedComponent/strongbox: []
88	android.hardware.security.sharedsecret.ISharedSecret/default: []
89	android.hardware.security.sharedsecret.ISharedSecret/strongbox: []
456	vendor.oplus.hardware.keymint.IKeymintExt/strongbox: [vendor.oplus.hardware.keymint.IKeymintExt]
"#;
        HalEnvironment {
            services,
            service_states: BTreeMap::from([
                ("vendor.keymint-qti".to_string(), "running".to_string()),
                (
                    "vendor.keymint-strongbox".to_string(),
                    "running".to_string(),
                ),
            ]),
            processes: vec![
                LiveProcess {
                    pid: 1273,
                    binary: "/vendor/bin/hw/android.hardware.security.keymint-service-qti"
                        .to_string(),
                    cmdline: "/vendor/bin/hw/android.hardware.security.keymint-service-qti"
                        .to_string(),
                },
                LiveProcess {
                    pid: 1300,
                    binary: "/odm/bin/hw/android.hardware.security.keymint-service.strongbox-nxp"
                        .to_string(),
                    cmdline: "/odm/bin/hw/android.hardware.security.keymint-service.strongbox-nxp"
                        .to_string(),
                },
            ],
            registered_services: parse_service_list_output(svclist),
        }
    }

    #[test]
    fn pjz110_isolated_nxp_strongbox_is_eligible() {
        let env = pjz110_env();
        assert!(has_strongbox_registered(&env.registered_services));
        assert!(has_tee_registered(&env.registered_services));
        assert_eq!(
            classify_strongbox_hal(&env),
            HalDecision::Eligible {
                service: "vendor.keymint-strongbox".to_string(),
                binary: "/odm/bin/hw/android.hardware.security.keymint-service.strongbox-nxp"
                    .to_string(),
                running: true,
                lazy: false,
            }
        );
    }

    #[test]
    fn refuses_service_cohosting_weaver_or_tee_default() {
        let mut env = pjz110_env();
        env.services = parse_init_rc(
            Path::new("/vendor/etc/init/citadel.rc"),
            r#"
service vendor.keymint-strongbox /vendor/bin/hw/android.hardware.security.keymint-service.citadel
    class early_hal
    interface android.hardware.security.keymint.IKeyMintDevice strongbox
    interface android.hardware.weaver.IWeaver default
"#,
        );
        match classify_strongbox_hal(&env) {
            HalDecision::SkippedUnsafe { service, reason } => {
                assert_eq!(service.as_deref(), Some("vendor.keymint-strongbox"));
                assert!(reason.to_ascii_lowercase().contains("weaver"));
            }
            other => panic!("expected SkippedUnsafe, got {other:?}"),
        }

        let mut combined_env = pjz110_env();
        combined_env.services = parse_init_rc(
            Path::new("/vendor/etc/init/keymint.rc"),
            r#"
service vendor.keymint-combined /vendor/bin/hw/android.hardware.security.keymint-service
    class early_hal
    interface android.hardware.security.keymint.IKeyMintDevice default
    interface android.hardware.security.keymint.IKeyMintDevice strongbox
"#,
        );
        assert!(matches!(
            classify_strongbox_hal(&combined_env),
            HalDecision::SkippedUnsafe { .. }
        ));
    }

    #[test]
    fn refuses_critical_or_ambiguous_or_missing_tee_services() {
        let mut critical = pjz110_env();
        critical
            .services
            .iter_mut()
            .find(|s| s.name == "vendor.keymint-strongbox")
            .unwrap()
            .critical = true;
        assert!(matches!(
            classify_strongbox_hal(&critical),
            HalDecision::SkippedUnsafe { .. }
        ));

        let mut no_tee = pjz110_env();
        no_tee.registered_services.remove(TEE_KEYMINT_SERVICE);
        assert!(matches!(
            classify_strongbox_hal(&no_tee),
            HalDecision::SkippedUnsafe { .. }
        ));

        let mut ambiguous = pjz110_env();
        ambiguous.services.extend(parse_init_rc(
            Path::new("/vendor/etc/init/spu.rc"),
            r#"
service vendor.keymint-spu /vendor/bin/hw/android.hardware.security.keymint-service-spu-qti
    class early_hal
"#,
        ));
        assert!(matches!(
            classify_strongbox_hal(&ambiguous),
            HalDecision::SkippedUnsafe { service: None, .. }
        ));
    }

    #[test]
    fn ignores_disabled_stub_variant_and_flags_lazy_hal() {
        let mut env = pjz110_env();
        // Add an inactive disabled SPU stub alongside the active NXP service.
        env.services.extend(parse_init_rc(
            Path::new("/vendor/etc/init/spu.rc"),
            r#"
service vendor.keymint-spu /vendor/bin/hw/android.hardware.security.keymint-service-spu-qti
    class early_hal
    disabled
"#,
        ));
        assert!(matches!(
            classify_strongbox_hal(&env),
            HalDecision::Eligible {
                ref service,
                lazy: false,
                ..
            } if service == "vendor.keymint-strongbox"
        ));

        // Lazy HAL pattern (oneshot + disabled + interface) is detected and flagged.
        let mut lazy_env = pjz110_env();
        let sb = lazy_env
            .services
            .iter_mut()
            .find(|s| s.name == "vendor.keymint-strongbox")
            .unwrap();
        sb.oneshot = true;
        sb.disabled = true;
        sb.interfaces
            .push("android.hardware.security.keymint.IKeyMintDevice/strongbox".to_string());
        assert!(matches!(
            classify_strongbox_hal(&lazy_env),
            HalDecision::Eligible { lazy: true, .. }
        ));
    }

    #[test]
    fn device_without_strongbox_reports_not_present() {
        let mut env = pjz110_env();
        env.services
            .retain(|s| s.name != "vendor.keymint-strongbox");
        env.registered_services.remove(STRONGBOX_KEYMINT_SERVICE);
        assert!(matches!(
            classify_strongbox_hal(&env),
            HalDecision::NotPresent { .. }
        ));

        // If ServiceManager still lists StrongBox with no matching .rc, fail closed.
        env.registered_services
            .insert(STRONGBOX_KEYMINT_SERVICE.to_string());
        assert!(matches!(
            classify_strongbox_hal(&env),
            HalDecision::SkippedUnsafe { .. }
        ));
    }

    #[test]
    fn hal_runtime_state_round_trips_and_rejects_bad_service_names() {
        let state = HalRuntimeState {
            boot_id: "550e8400-e29b-41d4-a716-446655440000".to_string(),
            service: "vendor.keymint-strongbox".to_string(),
            stopped_by_ommega: true,
            status: "stopped".to_string(),
            lazy: false,
            reason: "".to_string(),
        };
        let encoded = state.serialize().unwrap();
        assert_eq!(HalRuntimeState::parse(&encoded).unwrap(), state);

        let bad = HalRuntimeState {
            service: "vendor.keymint;reboot".to_string(),
            ..state
        };
        assert!(bad.serialize().is_err());
        assert!(HalRuntimeState::parse("version=1\nservice=bad/name\n").is_err());
    }
}
