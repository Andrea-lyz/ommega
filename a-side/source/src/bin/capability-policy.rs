//! Fixed-path WebUI policy writer, early-boot XML/VINTF overlay preparation,
//! and post-boot StrongBox HAL lifecycle controller.

use anyhow::{anyhow, Context, Result};
use kmr_common::capability_mask::{
    hal::{
        classify_strongbox_hal, has_strongbox_registered, has_tee_registered,
        is_valid_init_service_name, parse_service_list_output, scan_init_rc_services, HalDecision,
        HalEnvironment, HalRuntimeState, LiveProcess, HAL_STATE_PATH, OVERLAY_MANIFEST_NAME,
        PREPARE_SUMMARY_PATH,
    },
    mounted_config_from_path,
    xml::{discover_overlay_candidates, scan_visible_strongbox_vintf, OverlayKind},
    Config, CONFIG_PATH, MAX_CONFIG, MOUNTED_XML_PATH, XML_PATH,
};
use kmr_common::runtime::fs::{
    atomic_compare_replace_preserving_metadata, atomic_replace_preserving_metadata,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::CString,
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

const BOOT_WAIT_TIMEOUT: Duration = Duration::from_secs(180);
const BOOT_SETTLE_DELAY: Duration = Duration::from_secs(4);
const HAL_STOP_TIMEOUT: Duration = Duration::from_secs(6);
const HAL_START_TIMEOUT: Duration = Duration::from_secs(8);
const HAL_POLL_INTERVAL: Duration = Duration::from_millis(250);
const METAMODULE_MNT_BASE: &str = "/data/adb/metamodule/mnt";
const HAL_LOCK_PATH: &str = "/data/adb/ommega/.strongbox-hal.lock";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WriteRequest {
    expected: Option<String>,
    replacement: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
struct PrepareSummary {
    boot_id: String,
    strongbox: bool,
    device_id_attestation: bool,
    vintf_overlays: Vec<String>,
    permission_overlays: Vec<String>,
    layout: String,
    metamodule_mirrored: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OverlayLayout {
    KsuTopLevel,
    MagiskUnderSystem,
}

impl OverlayLayout {
    fn as_str(self) -> &'static str {
        match self {
            Self::KsuTopLevel => "ksu_top_level",
            Self::MagiskUnderSystem => "magisk_system",
        }
    }
}

fn read_boot_id() -> String {
    fs::read_to_string("/proc/sys/kernel/random/boot_id")
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

fn read_prop(name: &str) -> Option<String> {
    rsproperties::get::<String>(name)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn read_config() -> Result<Option<String>> {
    match fs::read_to_string(CONFIG_PATH) {
        Ok(text) if text.len() <= MAX_CONFIG => Ok(Some(text)),
        Ok(_) => Err(anyhow!("System capability policy too large")),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

fn config_json(config: Config) -> Value {
    json!({"strongbox": config.strongbox, "device_id_attestation": config.device_id_attestation})
}

fn parse_config(original: Option<&str>) -> Result<Config> {
    original
        .map(Config::parse)
        .transpose()
        .map_err(|error| anyhow!(error))
        .map(Option::unwrap_or_default)
}

fn detect_overlay_layout(root: &Path) -> OverlayLayout {
    let env_ksu = std::env::var("KSU").is_ok_and(|v| v == "true" || v == "1")
        || std::env::var("APATCH").is_ok_and(|v| v == "true" || v == "1");
    let dir_ksu = root.join("data/adb/ksu").exists()
        || root.join("data/adb/ap").exists()
        || root.join("data/adb/metamodule").exists();
    if env_ksu || dir_ksu {
        OverlayLayout::KsuTopLevel
    } else {
        OverlayLayout::MagiskUnderSystem
    }
}

fn is_symlink_to_vendor_odm(root: &Path) -> bool {
    let odm = root.join("odm");
    let Ok(meta) = fs::symlink_metadata(&odm) else {
        return false;
    };
    if !meta.file_type().is_symlink() {
        return false;
    }
    fs::read_link(&odm).is_ok_and(|target| {
        let s = target.to_string_lossy();
        s == "/vendor/odm" || s == "vendor/odm"
    })
}

fn system_partition_is_symlink(root: &Path, partition: &str) -> bool {
    fs::symlink_metadata(root.join("system").join(partition))
        .is_ok_and(|meta| meta.file_type().is_symlink())
}

/// Map a live partition-relative path (`vendor/...` or `odm/...`) to its target
/// relative path inside a root module directory.
fn module_overlay_relative_path(
    root: &Path,
    device_relative: &Path,
    layout: OverlayLayout,
) -> PathBuf {
    let mut comps = device_relative.components();
    let Some(first) = comps.next() else {
        return device_relative.to_path_buf();
    };
    let rest: PathBuf = comps.collect();
    let partition = first.as_os_str().to_string_lossy();

    let canonical = if partition == "odm" && is_symlink_to_vendor_odm(root) {
        PathBuf::from("vendor").join("odm").join(&rest)
    } else {
        device_relative.to_path_buf()
    };

    match layout {
        OverlayLayout::KsuTopLevel => {
            // KernelSU / APatch mount separate partitions from top-level
            // `$MODDIR/vendor` and `$MODDIR/odm`. Only keep under `system/` if
            // `/system/<partition>` is a real directory rather than a symlink
            // AND `/<partition>` does not exist separately.
            let top = canonical
                .components()
                .next()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .unwrap_or_default();
            if (top == "vendor" || top == "odm")
                && !root.join(&top).exists()
                && !system_partition_is_symlink(root, &top)
            {
                PathBuf::from("system").join(canonical)
            } else {
                canonical
            }
        }
        OverlayLayout::MagiskUnderSystem => PathBuf::from("system").join(canonical),
    }
}

#[cfg(unix)]
fn read_selinux_xattr(path: &Path) -> Option<Vec<u8>> {
    use std::os::unix::ffi::OsStrExt;
    let c_path = CString::new(path.as_os_str().as_bytes()).ok()?;
    let attr = c"security.selinux";
    let mut buf = vec![0u8; 256];
    let len = unsafe {
        libc::lgetxattr(
            c_path.as_ptr(),
            attr.as_ptr(),
            buf.as_mut_ptr().cast(),
            buf.len(),
        )
    };
    if len <= 0 {
        return None;
    }
    buf.truncate(len as usize);
    Some(buf)
}

#[cfg(unix)]
fn write_selinux_xattr(path: &Path, context: &[u8]) {
    use std::os::unix::ffi::OsStrExt;
    let Ok(c_path) = CString::new(path.as_os_str().as_bytes()) else {
        return;
    };
    let attr = c"security.selinux";
    let _ = unsafe {
        libc::lsetxattr(
            c_path.as_ptr(),
            attr.as_ptr(),
            context.as_ptr().cast(),
            context.len(),
            0,
        )
    };
}

#[cfg(not(unix))]
fn read_selinux_xattr(_path: &Path) -> Option<Vec<u8>> {
    None
}

#[cfg(not(unix))]
fn write_selinux_xattr(_path: &Path, _context: &[u8]) {}

fn apply_selinux_context_for_file(target: &Path, original: &Path, fallback: &[u8]) {
    let context = read_selinux_xattr(original).unwrap_or_else(|| fallback.to_vec());
    write_selinux_xattr(target, &context);
}

fn ancestor_device_relative_path(module_dir_rel: &Path) -> Option<PathBuf> {
    if module_dir_rel.as_os_str().is_empty() || module_dir_rel == Path::new("system") {
        return None;
    }
    let stripped = module_dir_rel
        .strip_prefix("system")
        .unwrap_or(module_dir_rel);
    if stripped.as_os_str().is_empty() {
        return None;
    }
    Some(stripped.to_path_buf())
}

fn apply_selinux_context_for_ancestors(
    module_root: &Path,
    module_rel: &Path,
    device_root: &Path,
    fallback: &[u8],
) {
    let mut cur_mod = module_rel.parent();
    while let Some(m_rel) = cur_mod {
        let Some(d_rel) = ancestor_device_relative_path(m_rel) else {
            break;
        };
        let m_path = module_root.join(m_rel);
        let d_path = device_root.join(&d_rel);
        if m_path.is_dir() {
            apply_selinux_context_for_file(&m_path, &d_path, fallback);
        }
        cur_mod = m_rel.parent();
    }
}

fn is_safe_manifest_entry(rel: &Path) -> bool {
    if rel.is_absolute() {
        return false;
    }
    let mut comps = rel.components();
    let Some(first) = comps.next() else {
        return false;
    };
    let first_str = first.as_os_str().to_string_lossy();
    let allowed_root = matches!(first_str.as_ref(), "vendor" | "odm" | "system");
    if !allowed_root {
        return false;
    }
    if first_str == "system" {
        let Some(second) = comps.next() else {
            return false;
        };
        if !matches!(
            second.as_os_str().to_string_lossy().as_ref(),
            "vendor" | "odm"
        ) {
            return false;
        }
    }
    rel.components()
        .all(|c| matches!(c, std::path::Component::Normal(_)))
}

fn prune_empty_overlay_parents(module_root: &Path, rel: &Path) {
    let mut current = rel.parent();
    while let Some(dir_rel) = current {
        if dir_rel.as_os_str().is_empty() || dir_rel == Path::new("system") {
            break;
        }
        let abs = module_root.join(dir_rel);
        match fs::remove_dir(&abs) {
            Ok(()) => current = dir_rel.parent(),
            Err(_) => break,
        }
    }
}

fn cleanup_previous_overlays(module_root: &Path) {
    let manifest_path = module_root.join(OVERLAY_MANIFEST_NAME);
    if let Ok(text) = fs::read_to_string(&manifest_path) {
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let rel = Path::new(line);
            if !is_safe_manifest_entry(rel) {
                continue;
            }
            let target = module_root.join(rel);
            let _ = fs::remove_file(&target);
            prune_empty_overlay_parents(module_root, rel);
        }
    }
    let _ = fs::remove_file(&manifest_path);
}

fn write_module_tree(
    module_root: &Path,
    device_root: &Path,
    config: Config,
    layout: OverlayLayout,
    owner_uid: u32,
    owner_gid: u32,
) -> Result<(Vec<String>, Vec<String>)> {
    let system_xml = module_root.join(XML_PATH);
    atomic_replace_preserving_metadata(
        &system_xml,
        config.permissions_xml().as_bytes(),
        0o644,
        owner_uid,
        owner_gid,
    )
    .context("prepare system capability XML")?;
    write_selinux_xattr(&system_xml, b"u:object_r:system_file:s0\0");

    cleanup_previous_overlays(module_root);

    let candidates = discover_overlay_candidates(device_root, config);
    let mut written_rel_paths = Vec::new();
    let mut vintf_overlays = Vec::new();
    let mut permission_overlays = Vec::new();

    for candidate in candidates {
        let mod_rel = module_overlay_relative_path(device_root, &candidate.relative_path, layout);
        if !is_safe_manifest_entry(&mod_rel) {
            continue;
        }
        let target_path = module_root.join(&mod_rel);
        let original_path = device_root.join(&candidate.relative_path);
        atomic_replace_preserving_metadata(
            &target_path,
            candidate.rewritten_xml.as_bytes(),
            0o644,
            owner_uid,
            owner_gid,
        )
        .with_context(|| format!("prepare capability overlay {}", target_path.display()))?;
        let fallback_ctx = b"u:object_r:vendor_configs_file:s0\0";
        apply_selinux_context_for_file(&target_path, &original_path, fallback_ctx);
        apply_selinux_context_for_ancestors(module_root, &mod_rel, device_root, fallback_ctx);

        written_rel_paths.push(mod_rel.to_string_lossy().replace('\\', "/"));
        let device_display = format!(
            "/{}",
            candidate.relative_path.to_string_lossy().replace('\\', "/")
        );
        match candidate.kind {
            OverlayKind::VintfDeviceManifest => vintf_overlays.push(device_display),
            OverlayKind::OemPermissions => permission_overlays.push(device_display),
        }
    }

    if !written_rel_paths.is_empty() {
        let manifest_body = format!("{}\n", written_rel_paths.join("\n"));
        atomic_replace_preserving_metadata(
            &module_root.join(OVERLAY_MANIFEST_NAME),
            manifest_body.as_bytes(),
            0o600,
            owner_uid,
            owner_gid,
        )
        .context("record capability overlay manifest")?;
    }

    Ok((vintf_overlays, permission_overlays))
}

fn find_metamodule_mirror_root(module_root: &Path) -> Option<PathBuf> {
    let mod_id = module_root.file_name()?;
    let candidate = Path::new(METAMODULE_MNT_BASE).join(mod_id);
    if !candidate.is_dir() {
        return None;
    }
    let canon_mod = fs::canonicalize(module_root).ok()?;
    let canon_mirror = fs::canonicalize(&candidate).ok()?;
    (canon_mod != canon_mirror).then_some(candidate)
}

fn prepare(module: &Path) -> Result<()> {
    let desired = read_config().and_then(|text| parse_config(text.as_deref()));
    // Never leave a previous boot's mask behind when a hand-edited policy is invalid.
    let config = desired.as_ref().copied().unwrap_or_default();
    let device_root = Path::new("/");
    let layout = detect_overlay_layout(device_root);

    let (vintf_overlays, permission_overlays) =
        write_module_tree(module, device_root, config, layout, 0, 0)?;

    let mut metamodule_mirrored = false;
    if let Some(mirror_root) = find_metamodule_mirror_root(module) {
        match write_module_tree(&mirror_root, device_root, config, layout, 0, 0) {
            Ok(_) => metamodule_mirrored = true,
            Err(error) => {
                eprintln!(
                    "warning: failed to mirror capability overlays to {}: {error:#}",
                    mirror_root.display()
                );
            }
        }
    }

    let summary = PrepareSummary {
        boot_id: read_boot_id(),
        strongbox: config.strongbox,
        device_id_attestation: config.device_id_attestation,
        vintf_overlays,
        permission_overlays,
        layout: layout.as_str().to_string(),
        metamodule_mirrored,
    };
    if let Ok(json_bytes) = serde_json::to_vec_pretty(&summary) {
        let _ = atomic_replace_preserving_metadata(
            Path::new(PREPARE_SUMMARY_PATH),
            &json_bytes,
            0o644,
            0,
            0,
        );
    }

    desired?;
    Ok(())
}

fn read_prepare_summary_for_current_boot() -> Option<PrepareSummary> {
    let text = fs::read_to_string(PREPARE_SUMMARY_PATH).ok()?;
    let summary: PrepareSummary = serde_json::from_str(&text).ok()?;
    let boot_id = read_boot_id();
    if !boot_id.is_empty() && summary.boot_id != boot_id {
        return None;
    }
    Some(summary)
}

fn read_hal_state_for_current_boot() -> Option<HalRuntimeState> {
    let text = fs::read_to_string(HAL_STATE_PATH).ok()?;
    let state = HalRuntimeState::parse(&text).ok()?;
    let boot_id = read_boot_id();
    if !boot_id.is_empty() && state.boot_id != boot_id {
        return None;
    }
    Some(state)
}

fn write_hal_state(state: &HalRuntimeState) -> Result<()> {
    let encoded = state.serialize()?;
    atomic_replace_preserving_metadata(Path::new(HAL_STATE_PATH), encoded.as_bytes(), 0o644, 0, 0)
        .context("write StrongBox HAL state")
}

fn run_service_list() -> BTreeSet<String> {
    for bin in ["/system/bin/service", "service"] {
        if let Ok(output) = Command::new(bin).arg("list").output() {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                return parse_service_list_output(&stdout);
            }
        }
    }
    BTreeSet::new()
}

fn scan_live_processes() -> Vec<LiveProcess> {
    let mut procs = Vec::new();
    let Ok(entries) = fs::read_dir("/proc") else {
        return procs;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        let Ok(pid) = name_str.parse::<u32>() else {
            continue;
        };
        let Ok(raw) = fs::read(entry.path().join("cmdline")) else {
            continue;
        };
        if raw.is_empty() {
            continue;
        }
        let parts: Vec<String> = raw
            .split(|&b| b == 0)
            .filter(|part| !part.is_empty())
            .map(|part| String::from_utf8_lossy(part).into_owned())
            .collect();
        let Some(binary) = parts.first().cloned() else {
            continue;
        };
        procs.push(LiveProcess {
            pid,
            binary,
            cmdline: parts.join(" "),
        });
    }
    procs
}

fn collect_hal_environment() -> HalEnvironment {
    let services = scan_init_rc_services(Path::new("/"));
    let mut service_states = BTreeMap::new();
    for svc in &services {
        if let Some(state) = read_prop(&format!("init.svc.{}", svc.name)) {
            service_states.insert(svc.name.clone(), state);
        }
    }
    let processes = scan_live_processes();
    let registered_services = run_service_list();
    HalEnvironment {
        services,
        service_states,
        processes,
        registered_services,
    }
}

fn run_init_ctl(action: &str, service: &str) -> Result<()> {
    if !matches!(action, "start" | "stop") {
        return Err(anyhow!("unsupported init action {action}"));
    }
    if !is_valid_init_service_name(service) {
        return Err(anyhow!("invalid init service name {service:?}"));
    }
    let abs_bin = format!("/system/bin/{action}");
    let program = if Path::new(&abs_bin).exists() {
        abs_bin.as_str()
    } else {
        action
    };
    let status = Command::new(program)
        .arg(service)
        .status()
        .with_context(|| format!("failed to invoke {program} {service}"))?;
    if !status.success() {
        return Err(anyhow!("{program} {service} exited with {status}"));
    }
    Ok(())
}

fn wait_for_boot_completed() -> bool {
    let start = Instant::now();
    while start.elapsed() < BOOT_WAIT_TIMEOUT {
        if read_prop("sys.boot_completed").as_deref() == Some("1") {
            return true;
        }
        thread::sleep(Duration::from_secs(1));
    }
    read_prop("sys.boot_completed").as_deref() == Some("1")
}

#[cfg(unix)]
fn acquire_hal_lock() -> Result<fs::File> {
    use std::os::fd::AsRawFd;
    if let Some(parent) = Path::new(HAL_LOCK_PATH).parent() {
        fs::create_dir_all(parent)?;
    }
    let file = fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(HAL_LOCK_PATH)
        .context("open StrongBox HAL lock")?;
    if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) } != 0 {
        return Err(std::io::Error::last_os_error()).context("lock StrongBox HAL state");
    }
    Ok(file)
}

#[cfg(not(unix))]
fn acquire_hal_lock() -> Result<()> {
    Ok(())
}

fn hal_apply(skip_boot_wait: bool) -> Result<()> {
    let boot_id = read_boot_id();

    // Never stop StrongBox HAL unless the active boot's mounted permissions XML
    // confirms StrongBox masking is enabled. Saving a draft in WebUI only edits
    // the persisted config and never alters the mounted XML before reboot.
    let prepared_strongbox = read_prepare_summary_for_current_boot().is_some_and(|s| s.strongbox);
    let mounted_cfg = mounted_config_from_path(Path::new(MOUNTED_XML_PATH));
    match mounted_cfg {
        Some(cfg) if cfg.strongbox => {}
        None if prepared_strongbox => {
            let _lock = acquire_hal_lock()?;
            write_hal_state(&HalRuntimeState {
                boot_id,
                service: String::new(),
                stopped_by_ommega: false,
                status: "skipped_unmounted".to_string(),
                lazy: false,
                reason: "System capability mask XML is not mounted in this boot; keeping StrongBox HAL running".to_string(),
            })?;
            return Ok(());
        }
        _ => {
            let _lock = acquire_hal_lock()?;
            let _ = fs::remove_file(HAL_STATE_PATH);
            return Ok(());
        }
    }

    if !skip_boot_wait {
        if !wait_for_boot_completed() {
            let _lock = acquire_hal_lock()?;
            write_hal_state(&HalRuntimeState {
                boot_id,
                service: String::new(),
                stopped_by_ommega: false,
                status: "skipped_timeout".to_string(),
                lazy: false,
                reason: "Timed out waiting for sys.boot_completed=1; keeping StrongBox HAL running"
                    .to_string(),
            })?;
            return Ok(());
        }
        // Give keystore2's ISharedSecret negotiation and earlyBootEnded a
        // conservative settle window before stopping the StrongBox process.
        thread::sleep(BOOT_SETTLE_DELAY);
    }

    let _lock = acquire_hal_lock()?;
    let env = collect_hal_environment();
    match classify_strongbox_hal(&env) {
        HalDecision::NotPresent { reason } => {
            write_hal_state(&HalRuntimeState {
                boot_id,
                service: String::new(),
                stopped_by_ommega: false,
                status: "not_present".to_string(),
                lazy: false,
                reason,
            })?;
            Ok(())
        }
        HalDecision::SkippedUnsafe { service, reason } => {
            eprintln!("ommega: skipping StrongBox HAL stop: {reason}");
            write_hal_state(&HalRuntimeState {
                boot_id,
                service: service.unwrap_or_default(),
                stopped_by_ommega: false,
                status: "skipped_unsafe".to_string(),
                lazy: false,
                reason,
            })?;
            Ok(())
        }
        HalDecision::Eligible {
            service,
            running,
            lazy,
            ..
        } => {
            let prev_stopped = read_hal_state_for_current_boot()
                .is_some_and(|s| s.stopped_by_ommega && s.service == service);
            if !running && !has_strongbox_registered(&env.registered_services) {
                write_hal_state(&HalRuntimeState {
                    boot_id,
                    service,
                    stopped_by_ommega: prev_stopped,
                    status: "stopped".to_string(),
                    lazy,
                    reason: String::new(),
                })?;
                return Ok(());
            }

            // Persist intent BEFORE stopping so daemon-injector and uninstall.sh
            // always know which init service must be restored before any
            // keystore2 restart.
            write_hal_state(&HalRuntimeState {
                boot_id: boot_id.clone(),
                service: service.clone(),
                stopped_by_ommega: true,
                status: "stopping".to_string(),
                lazy,
                reason: String::new(),
            })?;

            if let Err(error) = run_init_ctl("stop", &service) {
                write_hal_state(&HalRuntimeState {
                    boot_id,
                    service,
                    stopped_by_ommega: false,
                    status: "error".to_string(),
                    lazy,
                    reason: format!("failed to stop service: {error:#}"),
                })?;
                return Err(error);
            }

            let start = Instant::now();
            let mut unregistered = false;
            while start.elapsed() < HAL_STOP_TIMEOUT {
                let svc_state = read_prop(&format!("init.svc.{service}"));
                let live_svcs = run_service_list();
                if svc_state.as_deref() != Some("running") && !has_strongbox_registered(&live_svcs)
                {
                    unregistered = true;
                    break;
                }
                thread::sleep(HAL_POLL_INTERVAL);
            }

            let (status, reason) = if unregistered {
                if lazy {
                    (
                        "stopped".to_string(),
                        "Lazy StrongBox HAL stopped; on-demand clients may respawn it".to_string(),
                    )
                } else {
                    ("stopped".to_string(), String::new())
                }
            } else {
                (
                    "stop_incomplete".to_string(),
                    "StrongBox service remained registered after stop timeout".to_string(),
                )
            };

            write_hal_state(&HalRuntimeState {
                boot_id,
                service,
                stopped_by_ommega: true,
                status,
                lazy,
                reason,
            })?;
            Ok(())
        }
    }
}

fn hal_restore(temporary: bool) -> Result<()> {
    let _lock = acquire_hal_lock()?;
    let Some(mut state) = read_hal_state_for_current_boot() else {
        return Ok(());
    };
    if !state.stopped_by_ommega || state.service.is_empty() {
        return Ok(());
    }
    let service = state.service.clone();
    run_init_ctl("start", &service)?;

    let start = Instant::now();
    while start.elapsed() < HAL_START_TIMEOUT {
        if read_prop(&format!("init.svc.{service}")).as_deref() == Some("running") {
            let svcs = run_service_list();
            if svcs.is_empty() || has_strongbox_registered(&svcs) {
                break;
            }
        }
        thread::sleep(HAL_POLL_INTERVAL);
    }

    if temporary {
        state.status = "restored_temporarily".to_string();
        state.reason = "Temporarily restored across keystore2 restart".to_string();
        let _ = write_hal_state(&state);
        println!("{service}");
    } else {
        state.stopped_by_ommega = false;
        state.status = "restored".to_string();
        state.reason = String::new();
        let _ = write_hal_state(&state);
        let _ = fs::remove_file(HAL_STATE_PATH);
        println!("{service}");
    }
    Ok(())
}

fn build_status_json() -> Result<Value> {
    let original = read_config()?;
    let config = parse_config(original.as_deref())?;
    let mounted = fs::read_to_string(format!("/{XML_PATH}"));
    let (mounted_config, mount_error) = match mounted {
        Ok(xml) => match Config::from_xml(&xml) {
            Ok(active) => (Some(config_json(active)), None),
            Err(error) => (None, Some(error.to_owned())),
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => (None, None),
        Err(error) => (None, Some(error.to_string())),
    };

    let prepare_summary = read_prepare_summary_for_current_boot();
    let visible_vintf = scan_visible_strongbox_vintf(Path::new("/"));
    let vintf_json = json!({
        "declared_on_disk": !visible_vintf.is_empty(),
        "visible_paths": visible_vintf,
        "overlaid_vintf": prepare_summary.as_ref().map(|s| s.vintf_overlays.clone()).unwrap_or_default(),
        "overlaid_permissions": prepare_summary.as_ref().map(|s| s.permission_overlays.clone()).unwrap_or_default(),
    });

    let env = collect_hal_environment();
    let sb_registered = has_strongbox_registered(&env.registered_services);
    let tee_registered = has_tee_registered(&env.registered_services);
    let hal_state = read_hal_state_for_current_boot();
    let hal_json = if let Some(state) = hal_state {
        let effective_state = if state.status == "stopped" && sb_registered {
            "respawned"
        } else {
            state.status.as_str()
        };
        json!({
            "state": effective_state,
            "service": if state.service.is_empty() { Value::Null } else { Value::String(state.service) },
            "stopped_by_ommega": state.stopped_by_ommega,
            "strongbox_registered": sb_registered,
            "tee_registered": tee_registered,
            "lazy": state.lazy,
            "reason": state.reason,
        })
    } else {
        match classify_strongbox_hal(&env) {
            HalDecision::Eligible {
                service,
                running,
                lazy,
                ..
            } => json!({
                "state": if running || sb_registered { "running" } else { "stopped" },
                "service": service,
                "stopped_by_ommega": false,
                "strongbox_registered": sb_registered,
                "tee_registered": tee_registered,
                "lazy": lazy,
                "reason": "",
            }),
            HalDecision::NotPresent { reason } => json!({
                "state": "not_present",
                "service": Value::Null,
                "stopped_by_ommega": false,
                "strongbox_registered": sb_registered,
                "tee_registered": tee_registered,
                "lazy": false,
                "reason": reason,
            }),
            HalDecision::SkippedUnsafe { service, reason } => json!({
                "state": "unsafe",
                "service": service,
                "stopped_by_ommega": false,
                "strongbox_registered": sb_registered,
                "tee_registered": tee_registered,
                "lazy": false,
                "reason": reason,
            }),
        }
    };

    Ok(json!({
        "original": original,
        "config": config_json(config),
        "mounted": mounted_config,
        "mount_error": mount_error,
        "vintf": vintf_json,
        "hal": hal_json,
    }))
}

fn execute() -> Result<()> {
    match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [command] if command == "status" => {
            println!("{}", build_status_json()?);
        }
        [command] if command == "write" => {
            let mut bytes = Vec::new();
            std::io::stdin()
                .take((3 * MAX_CONFIG) as u64)
                .read_to_end(&mut bytes)?;
            if bytes.len() >= 3 * MAX_CONFIG {
                return Err(anyhow!("System capability request too large"));
            }
            let request: WriteRequest = serde_json::from_slice(&bytes)?;
            if request
                .expected
                .as_ref()
                .is_some_and(|text| text.len() > MAX_CONFIG)
            {
                return Err(anyhow!("System capability policy too large"));
            }
            Config::parse(&request.replacement).map_err(|error| anyhow!(error))?;
            atomic_compare_replace_preserving_metadata(
                Path::new(CONFIG_PATH),
                request.expected.as_deref().map(str::as_bytes),
                request.replacement.as_bytes(),
                0o600,
                kmr_common::consts::KEYSTORE_UID,
                kmr_common::consts::KEYSTORE_GID,
            )
            .context("save system capability policy; reload if another editor changed it")?;
            println!("saved");
        }
        [command, module] if command == "prepare" => prepare(Path::new(module))?,
        [command] if command == "hal-apply" => hal_apply(false)?,
        [command, flag] if command == "hal-apply" && flag == "--skip-boot-wait" => hal_apply(true)?,
        [command] if command == "hal-restore" => hal_restore(false)?,
        [command, flag] if command == "hal-restore" && flag == "--temporary" => hal_restore(true)?,
        _ => {
            return Err(anyhow!(
                "usage: ommega-capability-policy status | write < request.json | prepare MODULE | hal-apply [--skip-boot-wait] | hal-restore [--temporary]"
            ))
        }
    }
    Ok(())
}

fn main() {
    if let Err(error) = execute() {
        eprintln!("{error:#}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlay_layout_maps_ksu_top_level_and_magisk_under_system() {
        let root =
            std::env::temp_dir().join(format!("ommega-cap-layout-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("odm/etc/vintf/manifest")).unwrap();
        fs::create_dir_all(root.join("vendor/etc/vintf/manifest")).unwrap();

        let odm_rel = Path::new("odm/etc/vintf/manifest/sb.xml");
        let vendor_rel = Path::new("vendor/etc/vintf/manifest/sb.xml");

        assert_eq!(
            module_overlay_relative_path(&root, odm_rel, OverlayLayout::KsuTopLevel),
            PathBuf::from("odm/etc/vintf/manifest/sb.xml")
        );
        assert_eq!(
            module_overlay_relative_path(&root, vendor_rel, OverlayLayout::KsuTopLevel),
            PathBuf::from("vendor/etc/vintf/manifest/sb.xml")
        );
        assert_eq!(
            module_overlay_relative_path(&root, odm_rel, OverlayLayout::MagiskUnderSystem),
            PathBuf::from("system/odm/etc/vintf/manifest/sb.xml")
        );
        assert_eq!(
            module_overlay_relative_path(&root, vendor_rel, OverlayLayout::MagiskUnderSystem),
            PathBuf::from("system/vendor/etc/vintf/manifest/sb.xml")
        );

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn write_module_tree_prepares_and_cleans_overlays_atomically() {
        let base =
            std::env::temp_dir().join(format!("ommega-cap-tree-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let device_root = base.join("device");
        let module_root = base.join("module");
        fs::create_dir_all(device_root.join("odm/etc/vintf/manifest")).unwrap();
        fs::create_dir_all(device_root.join("odm/etc/permissions")).unwrap();
        fs::create_dir_all(&module_root).unwrap();

        fs::write(
            device_root.join("odm/etc/vintf/manifest/keymint-sb.xml"),
            r#"<manifest version="1.0" type="device"><hal format="aidl"><name>android.hardware.security.keymint</name><version>3</version><fqname>IKeyMintDevice/strongbox</fqname></hal></manifest>"#,
        )
        .unwrap();
        fs::write(
            device_root.join("odm/etc/permissions/sb-feature.xml"),
            r#"<permissions><feature name="android.hardware.strongbox_keystore" version="300"/></permissions>"#,
        )
        .unwrap();

        let uid = unsafe { libc::getuid() };
        let gid = unsafe { libc::getgid() };
        let (vintf, perms) = write_module_tree(
            &module_root,
            &device_root,
            Config {
                strongbox: true,
                device_id_attestation: false,
            },
            OverlayLayout::KsuTopLevel,
            uid,
            gid,
        )
        .unwrap();
        assert_eq!(vintf, vec!["/odm/etc/vintf/manifest/keymint-sb.xml"]);
        assert_eq!(perms, vec!["/odm/etc/permissions/sb-feature.xml"]);
        assert!(module_root
            .join("odm/etc/vintf/manifest/keymint-sb.xml")
            .is_file());
        assert!(module_root
            .join("odm/etc/permissions/sb-feature.xml")
            .is_file());
        assert!(module_root.join(OVERLAY_MANIFEST_NAME).is_file());

        // Turning the switch off removes all generated overlays and prunes empty dirs.
        let (vintf_off, perms_off) = write_module_tree(
            &module_root,
            &device_root,
            Config::default(),
            OverlayLayout::KsuTopLevel,
            uid,
            gid,
        )
        .unwrap();
        assert!(vintf_off.is_empty());
        assert!(perms_off.is_empty());
        assert!(!module_root.join("odm").exists());
        assert!(!module_root.join(OVERLAY_MANIFEST_NAME).exists());
        assert!(module_root.join(XML_PATH).is_file());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn manifest_entry_safety_rejects_traversal_and_system_root() {
        assert!(is_safe_manifest_entry(Path::new(
            "odm/etc/vintf/manifest/a.xml"
        )));
        assert!(is_safe_manifest_entry(Path::new(
            "vendor/etc/vintf/manifest.xml"
        )));
        assert!(is_safe_manifest_entry(Path::new(
            "system/odm/etc/vintf/a.xml"
        )));
        assert!(is_safe_manifest_entry(Path::new(
            "system/vendor/etc/permissions/a.xml"
        )));
        assert!(!is_safe_manifest_entry(Path::new("/odm/etc/vintf/a.xml")));
        assert!(!is_safe_manifest_entry(Path::new(
            "system/etc/permissions/ommega-capability-mask.xml"
        )));
        assert!(!is_safe_manifest_entry(Path::new("odm/../etc/passwd")));
        assert!(!is_safe_manifest_entry(Path::new("data/adb/foo")));
    }

    #[test]
    fn ancestor_device_path_strips_magisk_system_prefix_and_never_touches_system_root() {
        assert_eq!(
            ancestor_device_relative_path(Path::new("system/odm/etc/vintf")),
            Some(PathBuf::from("odm/etc/vintf"))
        );
        assert_eq!(
            ancestor_device_relative_path(Path::new("system/vendor/odm")),
            Some(PathBuf::from("vendor/odm"))
        );
        assert_eq!(
            ancestor_device_relative_path(Path::new("odm/etc/vintf")),
            Some(PathBuf::from("odm/etc/vintf"))
        );
        assert_eq!(
            ancestor_device_relative_path(Path::new("vendor")),
            Some(PathBuf::from("vendor"))
        );
        assert_eq!(ancestor_device_relative_path(Path::new("system")), None);
        assert_eq!(ancestor_device_relative_path(Path::new("")), None);
    }
}
