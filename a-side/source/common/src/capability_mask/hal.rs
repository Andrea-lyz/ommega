//! Fail-closed StrongBox HAL discovery, safety classification, and runtime state.
//!
//! Stopping a vendor StrongBox init service removes its entries from
//! `servicemanager`'s runtime table (`ServiceManager::binderDied()`). A stop is
//! permitted only when ownership is proven from runtime evidence: every
//! registered StrongBox instance must resolve to one host PID, that PID must be
//! the matched init service's process, and no other registered service may live
//! in it. Anything that cannot be proven keeps the HAL running.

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
pub const TEE_KEYMINT_SERVICE: &str = "android.hardware.security.keymint.IKeyMintDevice/default";

/// Runtime statuses recorded in [`HAL_STATE_PATH`].
pub const STATUS_STOPPING: &str = "stopping";
pub const STATUS_STOPPED: &str = "stopped";
pub const STATUS_STOP_INCOMPLETE: &str = "stop_incomplete";
pub const STATUS_RESTORED_TEMPORARILY: &str = "restored_temporarily";
pub const STATUS_RESTORE_FAILED: &str = "restore_failed";

const MAX_HAL_STATE: usize = 4096;

/// Init `.rc` directories scanned for service definitions, in init's load order.
const INIT_RC_DIRS: &[&str] = &[
    "system/etc/init/hw",
    "system/etc/init",
    "system_ext/etc/init",
    "vendor/etc/init/hw",
    "vendor/etc/init",
    "odm/etc/init/hw",
    "odm/etc/init",
    "product/etc/init",
];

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

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct InitServiceDef {
    pub source_path: PathBuf,
    pub name: String,
    pub binary: String,
    pub args: Vec<String>,
    pub classes: Vec<String>,
    pub user: Option<String>,
    pub groups: Vec<String>,
    /// AIDL entries as `<package>.<Interface>/<instance>`, HIDL entries as
    /// `<package>@<version>::<Interface>/<instance>`.
    pub interfaces: Vec<String>,
    pub oneshot: bool,
    pub disabled: bool,
    pub critical: bool,
    pub reboot_on_failure: bool,
    pub override_def: bool,
    /// Set when several definitions share this name with different binaries.
    pub conflicting: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveProcess {
    pub pid: u32,
    pub binary: String,
    pub cmdline: String,
}

/// `servicemanager` registry: registered name -> host PID (`None` when the
/// debug PID is unknown).
pub type ServiceRegistry = BTreeMap<String, Option<u32>>;

#[derive(Clone, Debug, Default)]
pub struct HalEnvironment {
    pub services: Vec<InitServiceDef>,
    /// `init.svc.<name>` -> state (`"running"`, `"stopped"`, etc.).
    pub service_states: BTreeMap<String, String>,
    /// `init.svc_debug_pid.<name>` -> PID, when init publishes it.
    pub init_pids: BTreeMap<String, u32>,
    pub processes: Vec<LiveProcess>,
    /// `None` when `servicemanager` could not be queried.
    pub registry: Option<ServiceRegistry>,
    /// `servicemanager`'s own `isDeclared(IKeyMintDevice/strongbox)`; `None`
    /// when unknown.
    pub strongbox_declared: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HalDecision {
    Eligible {
        service: String,
        binary: String,
        running: bool,
        lazy: bool,
        /// Proven host PID of every registered StrongBox instance.
        host_pid: Option<u32>,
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

/// Join backslash-continued lines and split them into tokens, dropping
/// comments, the way Android init's tokenizer does for unquoted input.
fn init_logical_lines(content: &str) -> Vec<Vec<String>> {
    let mut lines = Vec::new();
    let mut pending = String::new();
    for raw in content.lines() {
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        if let Some(head) = raw.strip_suffix('\\') {
            pending.push_str(head);
            pending.push(' ');
            continue;
        }
        pending.push_str(raw);
        let tokens: Vec<String> = pending
            .split_whitespace()
            .take_while(|token| !token.starts_with('#'))
            .map(str::to_string)
            .collect();
        pending.clear();
        if !tokens.is_empty() {
            lines.push(tokens);
        }
    }
    if !pending.trim().is_empty() {
        let tokens: Vec<String> = pending
            .split_whitespace()
            .take_while(|token| !token.starts_with('#'))
            .map(str::to_string)
            .collect();
        if !tokens.is_empty() {
            lines.push(tokens);
        }
    }
    lines
}

/// Parse Android init `.rc` service definitions from a single file.
///
/// Sections are delimited by the section keywords `service`, `on` and
/// `import`, independent of indentation; every other line belongs to the
/// current section.
pub fn parse_init_rc(source_path: &Path, content: &str) -> Vec<InitServiceDef> {
    let mut services = Vec::new();
    let mut current: Option<InitServiceDef> = None;

    for tokens in init_logical_lines(content) {
        let keyword = tokens[0].as_str();
        if matches!(keyword, "service" | "on" | "import") {
            if let Some(svc) = current.take() {
                services.push(svc);
            }
            if keyword == "service" && tokens.len() >= 3 {
                current = Some(InitServiceDef {
                    source_path: source_path.to_path_buf(),
                    name: tokens[1].clone(),
                    binary: tokens[2].clone(),
                    args: tokens[3..].to_vec(),
                    ..Default::default()
                });
            }
            continue;
        }

        let Some(svc) = current.as_mut() else {
            continue;
        };
        let rest = &tokens[1..];
        match keyword {
            "class" => svc.classes.extend(rest.iter().cloned()),
            "user" => svc.user = rest.first().cloned(),
            "group" => svc.groups.extend(rest.iter().cloned()),
            "interface" => match rest {
                [kind, name, ..] if kind == "aidl" => svc.interfaces.push(name.clone()),
                [fqname, instance, ..] => svc.interfaces.push(format!("{fqname}/{instance}")),
                [single] => svc.interfaces.push(single.clone()),
                [] => {}
            },
            "oneshot" => svc.oneshot = true,
            "disabled" => svc.disabled = true,
            "critical" => svc.critical = true,
            "reboot_on_failure" => svc.reboot_on_failure = true,
            "override" => svc.override_def = true,
            _ => {}
        }
    }

    if let Some(svc) = current {
        services.push(svc);
    }
    services
}

/// Collapse definitions that share a service name. Protection flags are
/// OR-ed so no definition can hide `critical` / `reboot_on_failure`, and a
/// name defined with different binaries is marked conflicting.
pub fn merge_service_definitions(defs: Vec<InitServiceDef>) -> Vec<InitServiceDef> {
    let mut merged: Vec<InitServiceDef> = Vec::new();
    for def in defs {
        let Some(existing) = merged.iter_mut().find(|m| m.name == def.name) else {
            merged.push(def);
            continue;
        };
        if existing.binary != def.binary {
            existing.conflicting = true;
        }
        existing.critical |= def.critical;
        existing.reboot_on_failure |= def.reboot_on_failure;
        existing.oneshot |= def.oneshot;
        existing.disabled |= def.disabled;
        for iface in def.interfaces {
            if !existing.interfaces.contains(&iface) {
                existing.interfaces.push(iface);
            }
        }
    }
    merged
}

/// Scan init `.rc` directories under `root` for service definitions.
pub fn scan_init_rc_services(root: &Path) -> Vec<InitServiceDef> {
    let mut services = Vec::new();
    for dir_rel in INIT_RC_DIRS {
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
    merge_service_definitions(services)
}

/// A registered name belongs to a StrongBox instance (KeyMint, SharedSecret,
/// RKP, or a vendor extension published under the `strongbox` instance).
pub fn is_strongbox_instance_name(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with("/strongbox")
}

pub fn has_strongbox_registered(registry: &ServiceRegistry) -> bool {
    registry.keys().any(|name| is_strongbox_instance_name(name))
}

pub fn has_tee_registered(registry: &ServiceRegistry) -> bool {
    registry.contains_key(TEE_KEYMINT_SERVICE)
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

/// True when an init `.rc` file is dedicated solely to isolated StrongBox
/// HAL service(s) (filename mentions `strongbox`, at least one service defined,
/// and every service is a StrongBox candidate with no protected or TEE-default
/// co-hosting). Safe to hide via whiteout after `init` has already parsed `.rc`
/// files before `post-fs-data`.
pub fn is_strongbox_only_init_rc(source_path: &Path, content: &str) -> bool {
    let is_rc = source_path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("rc"));
    let mentions_strongbox = source_path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.to_ascii_lowercase().contains("strongbox"));
    if !is_rc || !mentions_strongbox {
        return false;
    }
    let defs = parse_init_rc(source_path, content);
    !defs.is_empty()
        && defs
            .iter()
            .all(|svc| is_strongbox_candidate(svc) && forbidden_reason_for_service(svc).is_none())
}

/// Discover `/vendor/etc/init/*.rc` and `/odm/etc/init/*.rc` files that define
/// only isolated StrongBox HAL service(s).
pub fn discover_strongbox_init_rc_paths(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for dir_rel in ["vendor/etc/init", "odm/etc/init"] {
        let dir = root.join(dir_rel);
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        let mut paths: Vec<PathBuf> = entries
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
            .map(|e| e.path())
            .collect();
        paths.sort();
        for path in paths {
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            if is_strongbox_only_init_rc(&path, &text) {
                if let Ok(rel) = path.strip_prefix(root) {
                    out.push(rel.to_path_buf());
                }
            }
        }
    }
    out
}

/// Inspect live `/vendor/etc/init` and `/odm/etc/init` under `root` for
/// visible StrongBox-only `.rc` files.
pub fn scan_visible_strongbox_init_rc(root: &Path) -> Vec<String> {
    discover_strongbox_init_rc_paths(root)
        .into_iter()
        .map(|rel| format!("/{}", rel.to_string_lossy().replace('\\', "/")))
        .collect()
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

fn unsafe_decision(service: Option<&str>, reason: impl Into<String>) -> HalDecision {
    HalDecision::SkippedUnsafe {
        service: service.map(str::to_string),
        reason: reason.into(),
    }
}

/// Evaluate whether the device has a StrongBox HAL init service whose
/// exclusive ownership of every registered StrongBox instance is proven.
pub fn classify_strongbox_hal(env: &HalEnvironment) -> HalDecision {
    let Some(registry) = env.registry.as_ref().filter(|r| !r.is_empty()) else {
        return unsafe_decision(
            None,
            "ServiceManager registry unavailable; refusing to stop HAL",
        );
    };

    if !has_tee_registered(registry) {
        return unsafe_decision(None, "TEE KeyMint default service is not registered");
    }

    let strongbox_entries: Vec<(&String, Option<u32>)> = registry
        .iter()
        .filter(|(name, _)| is_strongbox_instance_name(name))
        .map(|(name, pid)| (name, *pid))
        .collect();

    // Ignore permanently `disabled` non-lazy board stubs that are not running
    // (e.g. a ROM shipping both NXP and SPU .rc files).
    let active_candidates: Vec<&InitServiceDef> = env
        .services
        .iter()
        .filter(|svc| is_strongbox_candidate(svc))
        .filter(|svc| !(svc.disabled && !is_lazy_hal(svc) && !service_is_running(svc, env)))
        .collect();

    if active_candidates.is_empty() {
        return if strongbox_entries.is_empty() {
            HalDecision::NotPresent {
                reason: "No StrongBox HAL service found on this device".to_string(),
            }
        } else {
            unsafe_decision(
                None,
                "StrongBox is registered in ServiceManager, but no init service matched",
            )
        };
    }

    if active_candidates.len() > 1 {
        let names = active_candidates
            .iter()
            .map(|s| s.name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        return unsafe_decision(
            None,
            format!("Multiple StrongBox HAL services matched ({names}); refusing ambiguous stop"),
        );
    }

    let candidate = active_candidates[0];
    let name = candidate.name.as_str();
    if !is_valid_init_service_name(name) {
        return unsafe_decision(
            None,
            "Matched StrongBox service has an unsupported init name",
        );
    }
    if candidate.conflicting {
        return unsafe_decision(
            Some(name),
            "Init service is defined more than once with different binaries",
        );
    }
    if candidate.critical || candidate.reboot_on_failure {
        return unsafe_decision(
            Some(name),
            "Init service is marked critical or reboot_on_failure",
        );
    }
    if candidate.interfaces.iter().any(|iface| iface.contains('@')) {
        return unsafe_decision(Some(name), "HIDL StrongBox HAL is not supported");
    }
    if let Some(reason) = forbidden_reason_for_service(candidate) {
        return unsafe_decision(Some(name), reason);
    }
    for tee in env
        .services
        .iter()
        .filter(|svc| is_tee_keymint_service(svc))
    {
        if tee.binary == candidate.binary {
            return unsafe_decision(
                Some(name),
                format!("Shares binary with TEE KeyMint ({})", tee.name),
            );
        }
    }
    for other in &env.services {
        if other.name == candidate.name || other.binary != candidate.binary {
            continue;
        }
        if let Some(reason) = forbidden_reason_for_service(other) {
            return unsafe_decision(
                Some(name),
                format!(
                    "Binary {} is shared with service {} ({reason})",
                    candidate.binary, other.name
                ),
            );
        }
    }

    let lazy = is_lazy_hal(candidate);
    if strongbox_entries.is_empty() {
        if service_is_running(candidate, env) {
            return unsafe_decision(
                Some(name),
                "StrongBox service is running but not registered; ownership cannot be proven",
            );
        }
        return HalDecision::Eligible {
            service: candidate.name.clone(),
            binary: candidate.binary.clone(),
            running: false,
            lazy,
            host_pid: None,
        };
    }

    if !registry.contains_key(STRONGBOX_KEYMINT_SERVICE) {
        return unsafe_decision(
            Some(name),
            "StrongBox is registered without AIDL IKeyMintDevice/strongbox",
        );
    }

    let mut host_pids = BTreeSet::new();
    for (entry, pid) in &strongbox_entries {
        let Some(pid) = pid else {
            return unsafe_decision(Some(name), format!("Host PID of {entry} is unknown"));
        };
        host_pids.insert(*pid);
    }
    if host_pids.len() != 1 {
        return unsafe_decision(
            Some(name),
            "StrongBox instances are hosted by more than one process",
        );
    }
    let host_pid = *host_pids.iter().next().expect("one host PID");

    let Some(host) = env.processes.iter().find(|p| p.pid == host_pid) else {
        return unsafe_decision(
            Some(name),
            format!("StrongBox host process {host_pid} is not visible"),
        );
    };
    if host.binary != candidate.binary {
        return unsafe_decision(
            Some(name),
            format!(
                "StrongBox host process {host_pid} runs {} instead of {}",
                host.binary, candidate.binary
            ),
        );
    }
    if env
        .init_pids
        .get(&candidate.name)
        .is_some_and(|init_pid| *init_pid != host_pid)
    {
        return unsafe_decision(
            Some(name),
            format!("Init reports a different PID for {name} than the StrongBox host"),
        );
    }
    if let Some((other, _)) = registry
        .iter()
        .find(|(entry, pid)| **pid == Some(host_pid) && !is_strongbox_instance_name(entry))
    {
        return unsafe_decision(
            Some(name),
            format!("StrongBox host process {host_pid} also hosts {other}"),
        );
    }
    let cmd_lower = host.cmdline.to_ascii_lowercase();
    if let Some(token) = FORBIDDEN_COHOSTED_TOKENS
        .iter()
        .find(|token| cmd_lower.contains(**token))
    {
        return unsafe_decision(
            Some(name),
            format!("Live process cmdline matches protected subsystem ({token})"),
        );
    }
    if env.strongbox_declared != Some(true) {
        return unsafe_decision(
            Some(name),
            "ServiceManager does not confirm StrongBox is declared; a restore could not re-register it",
        );
    }

    HalDecision::Eligible {
        service: candidate.name.clone(),
        binary: candidate.binary.clone(),
        running: true,
        lazy,
        host_pid: Some(host_pid),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NXP_BIN: &str = "/odm/bin/hw/android.hardware.security.keymint-service.strongbox-nxp";
    const QTI_BIN: &str = "/vendor/bin/hw/android.hardware.security.keymint-service-qti";

    fn registry(entries: &[(&str, Option<u32>)]) -> ServiceRegistry {
        entries
            .iter()
            .map(|(name, pid)| (name.to_string(), *pid))
            .collect()
    }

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

        HalEnvironment {
            services: merge_service_definitions(services),
            service_states: BTreeMap::from([
                ("vendor.keymint-qti".to_string(), "running".to_string()),
                (
                    "vendor.keymint-strongbox".to_string(),
                    "running".to_string(),
                ),
            ]),
            init_pids: BTreeMap::from([("vendor.keymint-strongbox".to_string(), 1300)]),
            processes: vec![
                LiveProcess {
                    pid: 1273,
                    binary: QTI_BIN.to_string(),
                    cmdline: QTI_BIN.to_string(),
                },
                LiveProcess {
                    pid: 1300,
                    binary: NXP_BIN.to_string(),
                    cmdline: NXP_BIN.to_string(),
                },
            ],
            registry: Some(registry(&[
                (TEE_KEYMINT_SERVICE, Some(1273)),
                (
                    "android.hardware.security.sharedsecret.ISharedSecret/default",
                    Some(1273),
                ),
                (STRONGBOX_KEYMINT_SERVICE, Some(1300)),
                (
                    "android.hardware.security.keymint.IRemotelyProvisionedComponent/strongbox",
                    Some(1300),
                ),
                (
                    "android.hardware.security.sharedsecret.ISharedSecret/strongbox",
                    Some(1300),
                ),
                (
                    "vendor.oplus.hardware.keymint.IKeymintExt/strongbox",
                    Some(1300),
                ),
            ])),
            strongbox_declared: Some(true),
        }
    }

    fn assert_unsafe(env: &HalEnvironment, needle: &str) {
        match classify_strongbox_hal(env) {
            HalDecision::SkippedUnsafe { reason, .. } => assert!(
                reason
                    .to_ascii_lowercase()
                    .contains(&needle.to_ascii_lowercase()),
                "reason {reason:?} does not mention {needle:?}"
            ),
            other => panic!("expected SkippedUnsafe, got {other:?}"),
        }
    }

    #[test]
    fn pjz110_isolated_nxp_strongbox_is_eligible() {
        let env = pjz110_env();
        assert_eq!(
            classify_strongbox_hal(&env),
            HalDecision::Eligible {
                service: "vendor.keymint-strongbox".to_string(),
                binary: NXP_BIN.to_string(),
                running: true,
                lazy: false,
                host_pid: Some(1300),
            }
        );
    }

    /// Xiaomi 25010PN30G (Android 16): Qualcomm TEE KeyMint plus a separate
    /// Thales StrongBox HAL in /odm, no `interface` lines and no vendor extension.
    fn xiaomi_thales_env() -> HalEnvironment {
        const QTI: &str = "/vendor/bin/hw/android.hardware.security.keymint-service-qti";
        const THALES: &str =
            "/odm/bin/hw/android.hardware.security.keymint-service.strongbox-thales";
        let mut services = parse_init_rc(
            Path::new("/vendor/etc/init/android.hardware.security.keymint-service-qti.rc"),
            &format!("service vendor.keymint-qti {QTI}\n    class early_hal\n    user system\n    group system drmrpc\n"),
        );
        services.extend(parse_init_rc(
            Path::new("/odm/etc/init/android.hardware.security.keymint-service.strongbox-thales.rc"),
            &format!(
                "service vendor.keymint-strongbox {THALES}\n    class early_hal\n    user vendor_thales_strongbox\n    group vendor_thales_strongbox\n"
            ),
        ));
        HalEnvironment {
            services: merge_service_definitions(services),
            service_states: BTreeMap::from([
                ("vendor.keymint-qti".to_string(), "running".to_string()),
                (
                    "vendor.keymint-strongbox".to_string(),
                    "running".to_string(),
                ),
            ]),
            init_pids: BTreeMap::new(),
            processes: vec![
                LiveProcess {
                    pid: 1112,
                    binary: QTI.to_string(),
                    cmdline: QTI.to_string(),
                },
                LiveProcess {
                    pid: 1173,
                    binary: THALES.to_string(),
                    cmdline: THALES.to_string(),
                },
            ],
            registry: Some(registry(&[
                (TEE_KEYMINT_SERVICE, Some(1112)),
                (
                    "android.hardware.security.keymint.IRemotelyProvisionedComponent/default",
                    Some(1112),
                ),
                (
                    "android.hardware.security.sharedsecret.ISharedSecret/default",
                    Some(1112),
                ),
                (STRONGBOX_KEYMINT_SERVICE, Some(1173)),
                (
                    "android.hardware.security.keymint.IRemotelyProvisionedComponent/strongbox",
                    Some(1173),
                ),
                (
                    "android.hardware.security.sharedsecret.ISharedSecret/strongbox",
                    Some(1173),
                ),
            ])),
            strongbox_declared: Some(true),
        }
    }

    #[test]
    fn xiaomi_isolated_thales_strongbox_is_eligible() {
        assert_eq!(
            classify_strongbox_hal(&xiaomi_thales_env()),
            HalDecision::Eligible {
                service: "vendor.keymint-strongbox".to_string(),
                binary: "/odm/bin/hw/android.hardware.security.keymint-service.strongbox-thales"
                    .to_string(),
                running: true,
                lazy: false,
                host_pid: Some(1173),
            }
        );

        // Any StrongBox instance served from another process fails closed.
        let mut split = xiaomi_thales_env();
        split.registry.as_mut().unwrap().insert(
            "android.hardware.security.sharedsecret.ISharedSecret/strongbox".to_string(),
            Some(1112),
        );
        assert_unsafe(&split, "more than one process");
    }

    #[test]
    fn refuses_when_host_process_also_hosts_dynamic_registrations() {
        // No rc `interface` line mentions Weaver, but the host PID registers it.
        let mut env = pjz110_env();
        env.registry.as_mut().unwrap().insert(
            "android.hardware.weaver.IWeaver/default".to_string(),
            Some(1300),
        );
        assert_unsafe(&env, "also hosts android.hardware.weaver");

        let mut tee_same_pid = pjz110_env();
        tee_same_pid
            .registry
            .as_mut()
            .unwrap()
            .insert(TEE_KEYMINT_SERVICE.to_string(), Some(1300));
        assert_unsafe(&tee_same_pid, "also hosts");
    }

    #[test]
    fn refuses_unproven_ownership() {
        let mut unknown_pid = pjz110_env();
        unknown_pid
            .registry
            .as_mut()
            .unwrap()
            .insert(STRONGBOX_KEYMINT_SERVICE.to_string(), None);
        assert_unsafe(&unknown_pid, "unknown");

        let mut split = pjz110_env();
        split.registry.as_mut().unwrap().insert(
            "android.hardware.security.sharedsecret.ISharedSecret/strongbox".to_string(),
            Some(1400),
        );
        assert_unsafe(&split, "more than one process");

        let mut other_binary = pjz110_env();
        other_binary.processes[1].binary = "/vendor/bin/hw/other".to_string();
        assert_unsafe(&other_binary, "instead of");

        let mut init_mismatch = pjz110_env();
        init_mismatch
            .init_pids
            .insert("vendor.keymint-strongbox".to_string(), 999);
        assert_unsafe(&init_mismatch, "different pid");

        let mut no_registry = pjz110_env();
        no_registry.registry = None;
        assert_unsafe(&no_registry, "registry unavailable");

        let mut undeclared = pjz110_env();
        undeclared.strongbox_declared = Some(false);
        assert_unsafe(&undeclared, "declared");
        undeclared.strongbox_declared = None;
        assert_unsafe(&undeclared, "declared");
    }

    #[test]
    fn refuses_service_cohosting_weaver_or_tee_default() {
        let mut env = pjz110_env();
        env.services = parse_init_rc(
            Path::new("/vendor/etc/init/citadel.rc"),
            r#"
service vendor.keymint-strongbox /vendor/bin/hw/android.hardware.security.keymint-service.citadel
    class early_hal
    interface aidl android.hardware.security.keymint.IKeyMintDevice/strongbox
    interface aidl android.hardware.weaver.IWeaver/default
"#,
        );
        assert_unsafe(&env, "weaver");

        let mut combined_env = pjz110_env();
        combined_env.services = parse_init_rc(
            Path::new("/vendor/etc/init/keymint.rc"),
            r#"
service vendor.keymint-combined /vendor/bin/hw/android.hardware.security.keymint-service
    class early_hal
    interface aidl android.hardware.security.keymint.IKeyMintDevice/default
    interface aidl android.hardware.security.keymint.IKeyMintDevice/strongbox
"#,
        );
        assert!(matches!(
            classify_strongbox_hal(&combined_env),
            HalDecision::SkippedUnsafe { .. }
        ));
    }

    #[test]
    fn unindented_and_continued_options_stay_in_their_service() {
        let defs = parse_init_rc(
            Path::new("/odm/etc/init/sb.rc"),
            "service vendor.keymint-strongbox /odm/bin/hw/sb\nclass early_hal\nreboot_on_failure reboot\n\
             critical \\\n  window=5\non boot\n    start foo\nservice other /bin/other\n",
        );
        assert_eq!(defs.len(), 2);
        assert!(defs[0].reboot_on_failure);
        assert!(defs[0].critical);
        assert_eq!(defs[0].classes, vec!["early_hal".to_string()]);
        assert!(!defs[1].critical);

        let mut env = pjz110_env();
        let sb = env
            .services
            .iter_mut()
            .find(|s| s.name == "vendor.keymint-strongbox")
            .unwrap();
        sb.reboot_on_failure = defs[0].reboot_on_failure;
        assert_unsafe(&env, "reboot_on_failure");
    }

    #[test]
    fn duplicate_definitions_merge_flags_and_flag_conflicts() {
        let mut defs = parse_init_rc(
            Path::new("/vendor/etc/init/a.rc"),
            "service vendor.keymint-strongbox /odm/bin/hw/sb\n    class early_hal\n",
        );
        defs.extend(parse_init_rc(
            Path::new("/odm/etc/init/b.rc"),
            "service vendor.keymint-strongbox /odm/bin/hw/sb\n    override\n    critical\n",
        ));
        let merged = merge_service_definitions(defs.clone());
        assert_eq!(merged.len(), 1);
        assert!(merged[0].critical);
        assert!(!merged[0].conflicting);

        defs.extend(parse_init_rc(
            Path::new("/odm/etc/init/c.rc"),
            "service vendor.keymint-strongbox /odm/bin/hw/other\n",
        ));
        assert!(merge_service_definitions(defs)[0].conflicting);
    }

    #[test]
    fn interface_lines_parse_aidl_and_hidl_forms() {
        let defs = parse_init_rc(
            Path::new("/vendor/etc/init/x.rc"),
            "service a /bin/a\n    interface aidl android.hardware.security.keymint.IKeyMintDevice/strongbox\n\
             service b /bin/b\n    interface android.hardware.keymaster@4.1::IKeymasterDevice strongbox\n",
        );
        assert_eq!(
            defs[0].interfaces,
            vec![STRONGBOX_KEYMINT_SERVICE.to_string()]
        );
        assert_eq!(
            defs[1].interfaces,
            vec!["android.hardware.keymaster@4.1::IKeymasterDevice/strongbox".to_string()]
        );
    }

    #[test]
    fn hidl_or_non_aidl_strongbox_fails_closed() {
        let mut hidl = pjz110_env();
        hidl.services
            .iter_mut()
            .find(|s| s.name == "vendor.keymint-strongbox")
            .unwrap()
            .interfaces
            .push("android.hardware.keymaster@4.1::IKeymasterDevice/strongbox".to_string());
        assert_unsafe(&hidl, "hidl");

        let mut no_aidl = pjz110_env();
        no_aidl
            .registry
            .as_mut()
            .unwrap()
            .remove(STRONGBOX_KEYMINT_SERVICE);
        assert_unsafe(&no_aidl, "without aidl");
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
        assert_unsafe(&critical, "critical");

        let mut no_tee = pjz110_env();
        no_tee
            .registry
            .as_mut()
            .unwrap()
            .remove(TEE_KEYMINT_SERVICE);
        assert_unsafe(&no_tee, "tee keymint");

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

        let mut lazy_env = pjz110_env();
        let sb = lazy_env
            .services
            .iter_mut()
            .find(|s| s.name == "vendor.keymint-strongbox")
            .unwrap();
        sb.oneshot = true;
        sb.disabled = true;
        sb.interfaces.push(STRONGBOX_KEYMINT_SERVICE.to_string());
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
        env.registry
            .as_mut()
            .unwrap()
            .retain(|name, _| !is_strongbox_instance_name(name));
        assert!(matches!(
            classify_strongbox_hal(&env),
            HalDecision::NotPresent { .. }
        ));

        // If ServiceManager still lists StrongBox with no matching .rc, fail closed.
        env.registry
            .as_mut()
            .unwrap()
            .insert(STRONGBOX_KEYMINT_SERVICE.to_string(), Some(1300));
        assert!(matches!(
            classify_strongbox_hal(&env),
            HalDecision::SkippedUnsafe { .. }
        ));
    }

    #[test]
    fn running_but_unregistered_service_is_not_eligible() {
        let mut env = pjz110_env();
        env.registry
            .as_mut()
            .unwrap()
            .retain(|name, _| !is_strongbox_instance_name(name));
        assert_unsafe(&env, "not registered");

        env.service_states.insert(
            "vendor.keymint-strongbox".to_string(),
            "stopped".to_string(),
        );
        env.processes.retain(|p| p.pid != 1300);
        assert!(matches!(
            classify_strongbox_hal(&env),
            HalDecision::Eligible {
                running: false,
                host_pid: None,
                ..
            }
        ));
    }

    #[test]
    fn hal_runtime_state_round_trips_and_rejects_bad_service_names() {
        let state = HalRuntimeState {
            boot_id: "550e8400-e29b-41d4-a716-446655440000".to_string(),
            service: "vendor.keymint-strongbox".to_string(),
            stopped_by_ommega: true,
            status: STATUS_STOPPED.to_string(),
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

    #[test]
    fn strongbox_only_init_rc_classifier_accepts_isolated_and_rejects_cohosted() {
        let pjz110_rc = r#"
service vendor.keymint-strongbox /odm/bin/hw/android.hardware.security.keymint-service.strongbox-nxp
    class early_hal
    user vendor_nxp_strongbox
    group vendor_nxp_strongbox nfc drmrpc
"#;
        assert!(is_strongbox_only_init_rc(
            Path::new(
                "odm/etc/init/android.hardware.security.keymint3-service.strongbox.nxp.qcom.rc"
            ),
            pjz110_rc
        ));
        assert!(!is_strongbox_only_init_rc(
            Path::new("vendor/etc/init/android.hardware.security.keymint-service-qti.rc"),
            pjz110_rc
        ));

        let cohosted_rc = r#"
service vendor.keymint-strongbox /odm/bin/hw/android.hardware.security.keymint-service.strongbox-nxp
    class early_hal
    interface aidl android.hardware.security.keymint.IKeyMintDevice/strongbox
    interface aidl android.hardware.weaver.IWeaver/default
"#;
        assert!(!is_strongbox_only_init_rc(
            Path::new("odm/etc/init/android.hardware.security.keymint3-service.strongbox.rc"),
            cohosted_rc
        ));
    }
}
