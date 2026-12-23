//! Fixed-path WebUI policy writer, early-boot XML/VINTF overlay preparation,
//! and post-boot StrongBox HAL lifecycle controller.

use anyhow::{anyhow, Context, Result};
use kmr_common::capability_mask::{
    hal::{
        classify_strongbox_hal, has_strongbox_registered, has_tee_registered,
        is_strongbox_instance_name, is_valid_init_service_name, merge_service_definitions,
        scan_init_rc_services, scan_visible_strongbox_init_rc, HalDecision, HalEnvironment,
        HalRuntimeState, InitServiceDef, LiveProcess, ServiceRegistry, HAL_STATE_PATH,
        OVERLAY_MANIFEST_NAME, PREPARE_SUMMARY_PATH, STATUS_RESTORED_TEMPORARILY,
        STATUS_RESTORE_FAILED, STATUS_STOPPED, STATUS_STOPPING, STATUS_STOP_INCOMPLETE,
        STRONGBOX_KEYMINT_SERVICE,
    },
    xml::{
        discover_overlay_candidates, has_unmasked_strongbox_feature_outside_overlays,
        scan_visible_strongbox_permissions, scan_visible_strongbox_vintf, OverlayContent,
        OverlayKind,
    },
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
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

const BOOT_WAIT_TIMEOUT: Duration = Duration::from_secs(180);
const BOOT_SETTLE_DELAY: Duration = Duration::from_secs(4);
const HAL_STOP_TIMEOUT: Duration = Duration::from_secs(6);
const HAL_START_TIMEOUT: Duration = Duration::from_secs(8);
const HAL_POLL_INTERVAL: Duration = Duration::from_millis(250);
/// keystore2 runs as a system UID, so liblog routes its own messages to the
/// `system` buffer; injected components may log to `main`. Both are read.
const LOGCAT_TIMEOUT: Duration = Duration::from_secs(5);
/// How long `hal-watch` follows keystore2's log for negotiation evidence.
const WATCH_TIMEOUT: Duration = Duration::from_secs(120);
const NEGOTIATION_PROOF_PATH: &str = "/data/adb/ommega/keystore-negotiation.proof";
const UNLOCK_POLL_INTERVAL: Duration = Duration::from_secs(5);
const USER0_CE_AVAILABLE_PROP: &str = "sys.user.0.ce_available";
const STATUS_WAITING_UNLOCK: &str = "waiting_unlock";
const STATUS_HAL_STOP_DISABLED: &str = "hal_stop_disabled";
const METAMODULE_MNT_BASE: &str = "/data/adb/metamodule/mnt";
const HAL_LOCK_PATH: &str = "/data/adb/ommega/.strongbox-hal.lock";
const KEYSTORE2_BINARY: &str = "/system/bin/keystore2";
const KEYSTORE_SERVICE: &str = "android.system.keystore2.IKeystoreService/default";
/// AOSP keystore2 `perform_shared_secret_negotiation()` completion markers.
const NEGOTIATION_DONE_MARKER: &str = "Shared secret negotiation concluded successfully.";
/// Terminal messages of keystore2 `transfer_root_of_trust()` (Android 16+),
/// which runs after negotiation and may call StrongBox.
const ROT_TRANSFER_DONE_MARKERS: &[&str] = &[
    "RootOfTrust transfer process complete",
    "so no RoT transfer",
    "No TEE KeyMint implementation found",
    "TEE KeyMint failed to return RootOfTrust info",
    "Failed to send RootOfTrust to StrongBox",
];
const ROT_TRANSFER_MIN_SDK: u32 = 36;

/// Process exit codes shared with the module shell scripts.
const EXIT_OK: i32 = 0;
const EXIT_FAILED: i32 = 1;
/// `hal-restore`: no Ommega-stopped HAL is recorded for this boot.
const EXIT_NOT_NEEDED: i32 = 2;
/// `hal-apply --resume`: preconditions not met yet; keep the HAL running and retry later.
const EXIT_DEFERRED: i32 = 3;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WriteRequest {
    expected: Option<String>,
    replacement: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
struct PrepareSummary {
    boot_id: String,
    strongbox: bool,
    device_id_attestation: bool,
    /// Boot-time snapshot of the opt-in StrongBox HAL stop.
    strongbox_hal_stop: bool,
    /// True when partition overlays eliminated every on-disk StrongBox
    /// feature declaration, allowing `<unavailable-feature>` to be omitted
    /// from `/system/etc/permissions/ommega-capability-mask.xml`.
    strongbox_via_partition_overlay: bool,
    vintf_overlays: Vec<String>,
    permission_overlays: Vec<String>,
    init_rc_overlays: Vec<String>,
    /// Pre-mount snapshot of init `.rc` service definitions captured at
    /// `post-fs-data` before StrongBox `.rc` whiteouts are mounted, so
    /// post-boot `hal-apply` and `status` still see the StrongBox init service.
    init_services: Vec<InitServiceDef>,
    layout: String,
    /// `not_used`, `mirrored`, `missing` (meta-overlayfs mount tree absent
    /// during post-fs-data) or `failed`.
    metamodule_mirror: String,
    /// Device files that need an overlay this root manager cannot mount.
    unsupported_overlays: Vec<String>,
    /// Device files whose overlay could not be written or labelled.
    overlay_errors: Vec<String>,
}

#[derive(Debug, Default)]
struct TreeOutcome {
    vintf_overlays: Vec<String>,
    permission_overlays: Vec<String>,
    init_rc_overlays: Vec<String>,
    unsupported_overlays: Vec<String>,
    overlay_errors: Vec<String>,
    strongbox_via_partition_overlay: bool,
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
/// relative path inside a root module directory. Returns `None` when the root
/// manager layout cannot mount that partition (Magisk only extracts `vendor`,
/// `product` and `system_ext`, so a standalone `/odm` is not reachable).
fn module_overlay_relative_path(
    root: &Path,
    device_relative: &Path,
    layout: OverlayLayout,
) -> Option<PathBuf> {
    let mut comps = device_relative.components();
    let first = comps.next()?;
    let rest: PathBuf = comps.collect();
    let partition = first.as_os_str().to_string_lossy();

    let odm_under_vendor = partition == "odm" && is_symlink_to_vendor_odm(root);
    let canonical = if odm_under_vendor {
        PathBuf::from("vendor").join("odm").join(&rest)
    } else {
        device_relative.to_path_buf()
    };
    if layout == OverlayLayout::MagiskUnderSystem && partition == "odm" && !odm_under_vendor {
        return None;
    }

    Some(match layout {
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
    })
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
fn write_selinux_xattr(path: &Path, context: &[u8]) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let Ok(c_path) = CString::new(path.as_os_str().as_bytes()) else {
        return false;
    };
    let attr = c"security.selinux";
    let rc = unsafe {
        libc::lsetxattr(
            c_path.as_ptr(),
            attr.as_ptr(),
            context.as_ptr().cast(),
            context.len(),
            0,
        )
    };
    rc == 0
}

#[cfg(not(unix))]
fn read_selinux_xattr(_path: &Path) -> Option<Vec<u8>> {
    None
}

#[cfg(not(unix))]
fn write_selinux_xattr(_path: &Path, _context: &[u8]) -> bool {
    false
}

fn apply_selinux_context_for_file(target: &Path, original: &Path, fallback: &[u8]) -> bool {
    let context = read_selinux_xattr(original).unwrap_or_else(|| fallback.to_vec());
    write_selinux_xattr(target, &context)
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
) -> bool {
    let mut labelled = true;
    let mut cur_mod = module_rel.parent();
    while let Some(m_rel) = cur_mod {
        let Some(d_rel) = ancestor_device_relative_path(m_rel) else {
            break;
        };
        let m_path = module_root.join(m_rel);
        let d_path = device_root.join(&d_rel);
        if m_path.is_dir() {
            labelled &= apply_selinux_context_for_file(&m_path, &d_path, fallback);
        }
        cur_mod = m_rel.parent();
    }
    labelled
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

fn read_overlay_manifest(module_root: &Path) -> BTreeSet<String> {
    fs::read_to_string(module_root.join(OVERLAY_MANIFEST_NAME))
        .map(|text| {
            text.lines()
                .map(str::trim)
                .filter(|line| !line.is_empty() && is_safe_manifest_entry(Path::new(line)))
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

fn write_overlay_manifest(
    module_root: &Path,
    entries: &BTreeSet<String>,
    owner_uid: u32,
    owner_gid: u32,
) -> Result<()> {
    let manifest_path = module_root.join(OVERLAY_MANIFEST_NAME);
    if entries.is_empty() {
        return match fs::remove_file(&manifest_path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error).context("remove capability overlay manifest"),
        };
    }
    let body = entries
        .iter()
        .map(|entry| format!("{entry}\n"))
        .collect::<String>();
    atomic_replace_preserving_metadata(&manifest_path, body.as_bytes(), 0o600, owner_uid, owner_gid)
        .context("record capability overlay manifest")
}

/// Remove recorded overlay files; returns the entries that are still present.
fn remove_overlay_entries<'a>(
    module_root: &Path,
    entries: impl IntoIterator<Item = &'a String>,
) -> BTreeSet<String> {
    let mut remaining = BTreeSet::new();
    for entry in entries {
        let rel = Path::new(entry);
        match fs::remove_file(module_root.join(rel)) {
            Ok(()) => prune_empty_overlay_parents(module_root, rel),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                prune_empty_overlay_parents(module_root, rel)
            }
            Err(error) => {
                eprintln!("warning: failed to remove capability overlay {entry}: {error}");
                remaining.insert(entry.clone());
            }
        }
    }
    remaining
}

fn write_system_xml(
    module_root: &Path,
    config: Config,
    owner_uid: u32,
    owner_gid: u32,
) -> Result<()> {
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
    Ok(())
}

fn remove_system_xml(module_root: &Path) {
    let rel = Path::new(XML_PATH);
    let path = module_root.join(rel);
    match fs::remove_file(&path) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            eprintln!("warning: failed to remove {}: {error}", path.display());
            return;
        }
    }
    let mut cur = rel.parent();
    while let Some(dir_rel) = cur {
        if dir_rel.as_os_str().is_empty() {
            break;
        }
        if fs::remove_dir(module_root.join(dir_rel)).is_err() {
            break;
        }
        cur = dir_rel.parent();
    }
}

#[cfg(unix)]
fn write_whiteout_node(path: &Path, owner_uid: u32, owner_gid: u32) -> std::io::Result<()> {
    use std::os::unix::ffi::OsStrExt;
    let parent = path.parent().ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "path has no parent")
    })?;
    fs::create_dir_all(parent)?;
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("whiteout");
    let temp_path = parent.join(format!(".{file_name}.wo-{}", std::process::id()));
    let _ = fs::remove_file(&temp_path);
    let c_temp = CString::new(temp_path.as_os_str().as_bytes())
        .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidInput, "invalid path"))?;
    let rc = unsafe { libc::mknod(c_temp.as_ptr(), libc::S_IFCHR, 0 as libc::dev_t) };
    if rc != 0 {
        return Err(std::io::Error::last_os_error());
    }
    let result = (|| {
        if unsafe { libc::lchown(c_temp.as_ptr(), owner_uid, owner_gid) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        fs::rename(&temp_path, path)?;
        fs::File::open(parent)?.sync_all()
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp_path);
    }
    result
}

#[cfg(not(unix))]
fn write_whiteout_node(_path: &Path, _owner_uid: u32, _owner_gid: u32) -> std::io::Result<()> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "whiteout nodes require unix",
    ))
}

#[cfg(unix)]
fn copy_timestamps_from_original(target: &Path, original: &Path) {
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::MetadataExt;
    let Ok(meta) = fs::symlink_metadata(original) else {
        return;
    };
    let Ok(c_target) = CString::new(target.as_os_str().as_bytes()) else {
        return;
    };
    let times = [
        libc::timespec {
            tv_sec: meta.atime() as libc::time_t,
            tv_nsec: meta.atime_nsec() as libc::c_long,
        },
        libc::timespec {
            tv_sec: meta.mtime() as libc::time_t,
            tv_nsec: meta.mtime_nsec() as libc::c_long,
        },
    ];
    unsafe {
        libc::utimensat(
            libc::AT_FDCWD,
            c_target.as_ptr(),
            times.as_ptr(),
            libc::AT_SYMLINK_NOFOLLOW,
        );
    }
}

#[cfg(not(unix))]
fn copy_timestamps_from_original(_target: &Path, _original: &Path) {}

struct OverlayWriteContext<'a> {
    module_root: &'a Path,
    device_root: &'a Path,
    owner: (u32, u32),
    require_labels: bool,
    fallback_ctx: &'a [u8],
}

fn write_and_label_xml(
    ctx: &OverlayWriteContext<'_>,
    mod_rel: &Path,
    original_path: &Path,
    xml: &str,
) -> bool {
    let target_path = ctx.module_root.join(mod_rel);
    if let Err(error) = atomic_replace_preserving_metadata(
        &target_path,
        xml.as_bytes(),
        0o644,
        ctx.owner.0,
        ctx.owner.1,
    ) {
        eprintln!(
            "warning: failed to write capability overlay {}: {error:#}",
            target_path.display()
        );
        return false;
    }
    let file_labelled =
        apply_selinux_context_for_file(&target_path, original_path, ctx.fallback_ctx);
    let dirs_labelled = apply_selinux_context_for_ancestors(
        ctx.module_root,
        mod_rel,
        ctx.device_root,
        ctx.fallback_ctx,
    );
    if ctx.require_labels && !(file_labelled && dirs_labelled) {
        eprintln!(
            "warning: failed to label capability overlay {}",
            target_path.display()
        );
        return false;
    }
    copy_timestamps_from_original(&target_path, original_path);
    true
}

/// Write the module's partition overlays as a recoverable batch: the overlay
/// manifest lists every file that may exist before that file is touched, so an
/// interrupted run is fully cleaned up by the next one.
fn write_module_tree(
    module_root: &Path,
    device_root: &Path,
    config: Config,
    layout: OverlayLayout,
    owner: (u32, u32),
    require_labels: bool,
) -> Result<TreeOutcome> {
    let (owner_uid, owner_gid) = owner;
    let previous = read_overlay_manifest(module_root);
    let mut outcome = TreeOutcome::default();
    let mut permission_overlay_issues = false;
    let mut planned = Vec::new();
    for candidate in discover_overlay_candidates(device_root, config) {
        let device_display = format!(
            "/{}",
            candidate.relative_path.to_string_lossy().replace('\\', "/")
        );
        let Some(mod_rel) =
            module_overlay_relative_path(device_root, &candidate.relative_path, layout)
                .filter(|rel| is_safe_manifest_entry(rel))
        else {
            if candidate.kind == OverlayKind::OemPermissions {
                permission_overlay_issues = true;
            }
            outcome.unsupported_overlays.push(device_display);
            continue;
        };
        let entry = mod_rel.to_string_lossy().replace('\\', "/");
        let companion_plan = match &candidate.content {
            OverlayContent::Whiteout {
                companion: Some(comp),
                ..
            } => module_overlay_relative_path(device_root, &comp.relative_path, layout)
                .filter(|rel| is_safe_manifest_entry(rel))
                .map(|rel| {
                    let comp_entry = rel.to_string_lossy().replace('\\', "/");
                    (comp_entry, rel)
                }),
            _ => None,
        };
        planned.push((entry, mod_rel, device_display, companion_plan, candidate));
    }

    let mut journal = previous;
    for (entry, _, _, companion_plan, _) in &planned {
        journal.insert(entry.clone());
        if let Some((comp_entry, _)) = companion_plan {
            journal.insert(comp_entry.clone());
        }
    }
    write_overlay_manifest(module_root, &journal, owner_uid, owner_gid)?;

    let fallback_ctx = b"u:object_r:vendor_configs_file:s0\0";
    let write_ctx = OverlayWriteContext {
        module_root,
        device_root,
        owner,
        require_labels,
        fallback_ctx,
    };
    let mut written = BTreeSet::new();
    for (entry, mod_rel, device_display, companion_plan, candidate) in planned {
        let target_path = module_root.join(&mod_rel);
        let original_path = device_root.join(&candidate.relative_path);
        let ok = match candidate.content {
            OverlayContent::Xml(xml) => {
                if write_and_label_xml(&write_ctx, &mod_rel, &original_path, &xml) {
                    written.insert(entry);
                    true
                } else {
                    false
                }
            }
            OverlayContent::Whiteout {
                fallback_xml,
                companion,
            } => {
                let whiteout_allowed = companion.is_none() || companion_plan.is_some();
                let whiteout_ok = if whiteout_allowed {
                    match write_whiteout_node(&target_path, owner_uid, owner_gid) {
                        Ok(()) => {
                            let file_labelled = apply_selinux_context_for_file(
                                &target_path,
                                &original_path,
                                fallback_ctx,
                            );
                            let dirs_labelled = apply_selinux_context_for_ancestors(
                                module_root,
                                &mod_rel,
                                device_root,
                                fallback_ctx,
                            );
                            if require_labels && !(file_labelled && dirs_labelled) {
                                eprintln!(
                                    "warning: failed to label capability whiteout {}",
                                    target_path.display()
                                );
                                false
                            } else if let (Some(comp), Some((comp_entry, comp_mod_rel))) =
                                (companion, companion_plan)
                            {
                                if write_and_label_xml(
                                    &write_ctx,
                                    &comp_mod_rel,
                                    &original_path,
                                    &comp.xml,
                                ) {
                                    written.insert(comp_entry);
                                    true
                                } else {
                                    false
                                }
                            } else {
                                true
                            }
                        }
                        Err(error) => {
                            eprintln!(
                                "warning: failed to create capability whiteout {} ({error:#}); falling back to XML rewrite",
                                target_path.display()
                            );
                            false
                        }
                    }
                } else {
                    false
                };

                if whiteout_ok
                    || fallback_xml.as_deref().is_some_and(|xml| {
                        write_and_label_xml(&write_ctx, &mod_rel, &original_path, xml)
                    })
                {
                    written.insert(entry);
                    true
                } else {
                    false
                }
            }
        };

        if !ok {
            if candidate.kind == OverlayKind::OemPermissions {
                permission_overlay_issues = true;
            }
            outcome.overlay_errors.push(device_display);
            continue;
        }
        match candidate.kind {
            OverlayKind::VintfDeviceManifest => outcome.vintf_overlays.push(device_display),
            OverlayKind::OemPermissions => outcome.permission_overlays.push(device_display),
            OverlayKind::InitRc => outcome.init_rc_overlays.push(device_display),
        }
    }

    let stale: Vec<&String> = journal.iter().filter(|e| !written.contains(*e)).collect();
    let mut recorded = remove_overlay_entries(module_root, stale);
    recorded.extend(written);
    write_overlay_manifest(module_root, &recorded, owner_uid, owner_gid)?;

    // When partition overlays already eliminated every on-disk
    // `android.hardware.strongbox_keystore` feature declaration (with zero
    // unsupported/failed permissions overlays), omit `<unavailable-feature>`
    // for StrongBox so `/system/etc/permissions/ommega-capability-mask.xml`
    // does not expose an explicit feature-mask marker to untrusted apps.
    let strongbox_covered = config.strongbox
        && !permission_overlay_issues
        && !has_unmasked_strongbox_feature_outside_overlays(
            device_root,
            &outcome.permission_overlays,
        );
    outcome.strongbox_via_partition_overlay = strongbox_covered;

    let system_xml_config = Config {
        strongbox: config.strongbox && !strongbox_covered,
        device_id_attestation: config.device_id_attestation,
        strongbox_hal_stop: false,
    };
    if system_xml_config.strongbox || system_xml_config.device_id_attestation {
        write_system_xml(module_root, system_xml_config, owner_uid, owner_gid)?;
    } else {
        remove_system_xml(module_root);
    }

    Ok(outcome)
}

enum MirrorTarget {
    NotUsed,
    Missing,
    Present(PathBuf),
}

fn find_metamodule_mirror_root(module_root: &Path) -> MirrorTarget {
    let base = Path::new(METAMODULE_MNT_BASE);
    let Some(mod_id) = module_root.file_name() else {
        return MirrorTarget::NotUsed;
    };
    if !base.is_dir() {
        return MirrorTarget::NotUsed;
    }
    let candidate = base.join(mod_id);
    if !candidate.is_dir() {
        return MirrorTarget::Missing;
    }
    match (fs::canonicalize(module_root), fs::canonicalize(&candidate)) {
        (Ok(canon_mod), Ok(canon_mirror)) if canon_mod != canon_mirror => {
            MirrorTarget::Present(candidate)
        }
        (Ok(_), Ok(_)) => MirrorTarget::NotUsed,
        _ => MirrorTarget::Missing,
    }
}

/// Drop runtime records that do not provably belong to the current kernel
/// boot. Records from this boot survive a lifecycle replay (for example a
/// KernelSU soft-reboot), so an Ommega-stopped HAL stays restorable.
fn clear_stale_runtime_state(boot_id: &str) {
    let hal_current = !boot_id.is_empty()
        && fs::read_to_string(HAL_STATE_PATH)
            .ok()
            .and_then(|text| HalRuntimeState::parse(&text).ok())
            .is_some_and(|state| state.boot_id == boot_id);
    if !hal_current {
        let _ = fs::remove_file(HAL_STATE_PATH);
    }
    let summary_current = !boot_id.is_empty()
        && fs::read_to_string(PREPARE_SUMMARY_PATH)
            .ok()
            .and_then(|text| serde_json::from_str::<PrepareSummary>(&text).ok())
            .is_some_and(|summary| summary.boot_id == boot_id);
    if !summary_current {
        let _ = fs::remove_file(PREPARE_SUMMARY_PATH);
    }
    let proof_current = fs::read_to_string(NEGOTIATION_PROOF_PATH)
        .ok()
        .and_then(|text| parse_negotiation_proof(&text, boot_id))
        .is_some();
    if !proof_current {
        let _ = fs::remove_file(NEGOTIATION_PROOF_PATH);
    }
}

fn prepare(module: &Path) -> Result<()> {
    let boot_id = read_boot_id();
    clear_stale_runtime_state(&boot_id);
    let desired = read_config().and_then(|text| parse_config(text.as_deref()));
    // Never leave a previous boot's mask behind when a hand-edited policy is invalid.
    let config = desired.as_ref().copied().unwrap_or_default();

    if let Some(summary) = read_prepare_summary_for_current_boot() {
        // Lifecycle replay inside the same kernel boot: the module tree is
        // already mounted, so /vendor and /odm show the overlays themselves.
        // Rewriting or cleaning them now would read the overlay view and
        // modify mounted lower files. Partition overlays change on the next
        // cold boot only.
        let system_xml_config = Config {
            strongbox: config.strongbox && !summary.strongbox_via_partition_overlay,
            device_id_attestation: config.device_id_attestation,
            strongbox_hal_stop: false,
        };
        if system_xml_config.strongbox || system_xml_config.device_id_attestation {
            write_system_xml(module, system_xml_config, 0, 0)?;
        } else {
            remove_system_xml(module);
        }
        desired?;
        return Ok(());
    }

    let device_root = Path::new("/");
    let init_services = if config.strongbox {
        scan_init_rc_services(device_root)
    } else {
        Vec::new()
    };
    let layout = detect_overlay_layout(device_root);
    let mut outcome = write_module_tree(module, device_root, config, layout, (0, 0), true)?;

    let metamodule_mirror = match find_metamodule_mirror_root(module) {
        MirrorTarget::NotUsed => "not_used",
        MirrorTarget::Missing => "missing",
        MirrorTarget::Present(mirror_root) => {
            match write_module_tree(&mirror_root, device_root, config, layout, (0, 0), true) {
                Ok(mirror) => {
                    outcome.overlay_errors.extend(mirror.overlay_errors);
                    "mirrored"
                }
                Err(error) => {
                    eprintln!(
                        "warning: failed to mirror capability overlays to {}: {error:#}",
                        mirror_root.display()
                    );
                    "failed"
                }
            }
        }
    };

    let summary = PrepareSummary {
        boot_id,
        strongbox: config.strongbox,
        device_id_attestation: config.device_id_attestation,
        strongbox_hal_stop: config.hal_stop_enabled(),
        strongbox_via_partition_overlay: outcome.strongbox_via_partition_overlay,
        vintf_overlays: outcome.vintf_overlays,
        permission_overlays: outcome.permission_overlays,
        init_rc_overlays: outcome.init_rc_overlays,
        init_services,
        layout: layout.as_str().to_string(),
        metamodule_mirror: metamodule_mirror.to_string(),
        unsupported_overlays: outcome.unsupported_overlays,
        overlay_errors: outcome.overlay_errors,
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
    if boot_id.is_empty() || summary.boot_id != boot_id {
        return None;
    }
    Some(summary)
}

fn read_hal_state_for_current_boot() -> Option<HalRuntimeState> {
    let text = fs::read_to_string(HAL_STATE_PATH).ok()?;
    let state = HalRuntimeState::parse(&text).ok()?;
    let boot_id = read_boot_id();
    if boot_id.is_empty() || state.boot_id != boot_id {
        return None;
    }
    Some(state)
}

fn write_hal_state(state: &HalRuntimeState) -> Result<()> {
    let encoded = state.serialize()?;
    atomic_replace_preserving_metadata(Path::new(HAL_STATE_PATH), encoded.as_bytes(), 0o644, 0, 0)
        .context("write StrongBox HAL state")
}

fn hal_state(
    boot_id: &str,
    service: &str,
    stopped_by_ommega: bool,
    status: &str,
    lazy: bool,
    reason: impl Into<String>,
) -> HalRuntimeState {
    HalRuntimeState {
        boot_id: boot_id.to_string(),
        service: service.to_string(),
        stopped_by_ommega,
        status: status.to_string(),
        lazy,
        reason: reason.into(),
    }
}

/// Run a short-lived read-only helper with a hard deadline. Only used for
/// client tools such as `logcat`, never for a process inside a HAL call.
fn run_bounded(program: &str, args: &[&str], timeout: Duration) -> Option<String> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut stdout = child.stdout.take()?;
    let reader = thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stdout.read_to_end(&mut buf);
        buf
    });
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let buf = reader.join().ok()?;
                return status
                    .success()
                    .then(|| String::from_utf8_lossy(&buf).into_owned());
            }
            Ok(None) if start.elapsed() < timeout => thread::sleep(Duration::from_millis(50)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

fn binder_ready() -> bool {
    static READY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *READY.get_or_init(|| rsbinder::ProcessState::init_default().is_ok())
}

/// Registered names and host PIDs straight from `servicemanager`
/// (`getServiceDebugInfo`), without contacting any registered service.
fn query_registry() -> Option<ServiceRegistry> {
    if !binder_ready() {
        return None;
    }
    let infos = rsbinder::hub::default()
        .ok()?
        .get_service_debug_info()
        .ok()?;
    let registry: ServiceRegistry = infos
        .into_iter()
        .map(|info| {
            let pid = u32::try_from(info.debugPid).ok().filter(|pid| *pid > 0);
            (info.name, pid)
        })
        .collect();
    (!registry.is_empty()).then_some(registry)
}

fn query_strongbox_declared() -> Option<bool> {
    if !binder_ready() {
        return None;
    }
    let sm = rsbinder::hub::default().ok()?;
    Some(sm.is_declared(STRONGBOX_KEYMINT_SERVICE))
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
        let Some(process) = read_live_process(pid) else {
            continue;
        };
        procs.push(process);
    }
    procs
}

fn read_live_process(pid: u32) -> Option<LiveProcess> {
    let raw = fs::read(format!("/proc/{pid}/cmdline")).ok()?;
    let parts: Vec<String> = raw
        .split(|&b| b == 0)
        .filter(|part| !part.is_empty())
        .map(|part| String::from_utf8_lossy(part).into_owned())
        .collect();
    let binary = parts.first()?.clone();
    Some(LiveProcess {
        pid,
        binary,
        cmdline: parts.join(" "),
    })
}

fn collect_hal_environment() -> HalEnvironment {
    let mut services = scan_init_rc_services(Path::new("/"));
    if let Some(summary) = read_prepare_summary_for_current_boot() {
        if !summary.init_services.is_empty() {
            services.extend(summary.init_services);
            services = merge_service_definitions(services);
        }
    }
    let mut service_states = BTreeMap::new();
    let mut init_pids = BTreeMap::new();
    for svc in &services {
        if let Some(state) = read_prop(&format!("init.svc.{}", svc.name)) {
            service_states.insert(svc.name.clone(), state);
        }
        if let Some(pid) = read_prop(&format!("init.svc_debug_pid.{}", svc.name))
            .and_then(|value| value.parse::<u32>().ok())
            .filter(|pid| *pid > 0)
        {
            init_pids.insert(svc.name.clone(), pid);
        }
    }
    HalEnvironment {
        services,
        service_states,
        init_pids,
        processes: scan_live_processes(),
        registry: query_registry(),
        strongbox_declared: query_strongbox_declared(),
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

fn current_keystore_pid() -> Option<u32> {
    let mut pids = scan_live_processes()
        .into_iter()
        .filter(|p| p.binary == KEYSTORE2_BINARY)
        .map(|p| p.pid);
    let pid = pids.next()?;
    pids.next().is_none().then_some(pid)
}

/// Incremental scan of one keystore2 process's log. Negotiation is
/// complete only after `perform_shared_secret_negotiation()` logged success
/// and, on Android 16+, `transfer_root_of_trust()` reached a terminal message,
/// because that step may still call StrongBox.
#[derive(Default)]
struct NegotiationScanner {
    negotiated: bool,
    rot_done: bool,
}

impl NegotiationScanner {
    fn feed(&mut self, line: &str) {
        if !self.negotiated {
            self.negotiated = line.contains(NEGOTIATION_DONE_MARKER);
            return;
        }
        if ROT_TRANSFER_DONE_MARKERS
            .iter()
            .any(|marker| line.contains(marker))
        {
            self.rot_done = true;
        }
    }

    fn complete(&self, sdk: u32) -> bool {
        self.negotiated && (sdk < ROT_TRANSFER_MIN_SDK || self.rot_done)
    }
}

fn negotiation_completed_in_log(log: &str, sdk: u32) -> bool {
    let mut scanner = NegotiationScanner::default();
    for line in log.lines() {
        scanner.feed(line);
    }
    scanner.complete(sdk)
}

fn read_sdk() -> u32 {
    read_prop("ro.build.version.sdk")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(u32::MAX)
}

fn keystore_negotiation_done(pid: u32) -> bool {
    let pid_arg = format!("--pid={pid}");
    run_bounded(
        "/system/bin/logcat",
        &["-d", "-b", "main", "-b", "system", "-v", "brief", &pid_arg],
        LOGCAT_TIMEOUT,
    )
    .is_some_and(|log| negotiation_completed_in_log(&log, read_sdk()))
}

fn format_negotiation_proof(boot_id: &str, pid: u32) -> String {
    format!("version=1\nboot_id={boot_id}\nkeystore_pid={pid}\n")
}

/// The keystore2 PID recorded by `hal-watch` for `boot_id`, if any.
fn parse_negotiation_proof(text: &str, boot_id: &str) -> Option<u32> {
    if boot_id.is_empty() || text.len() > 256 {
        return None;
    }
    let mut version = false;
    let mut proof_boot = None;
    let mut pid = None;
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        match line.split_once('=')? {
            ("version", "1") => version = true,
            ("boot_id", value) => proof_boot = Some(value),
            ("keystore_pid", value) => pid = value.parse::<u32>().ok().filter(|p| *p > 0),
            _ => return None,
        }
    }
    (version && proof_boot == Some(boot_id))
        .then_some(pid)
        .flatten()
}

fn read_negotiation_proof() -> Option<u32> {
    let text = fs::read_to_string(NEGOTIATION_PROOF_PATH).ok()?;
    parse_negotiation_proof(&text, &read_boot_id())
}

/// Negotiation evidence for some keystore2 process: the cached PID, the
/// `hal-watch` record, or a fresh scan of the running keystore2's log.
fn negotiation_proof_now(cached: Option<u32>) -> Option<u32> {
    cached
        .or_else(read_negotiation_proof)
        .or_else(|| current_keystore_pid().filter(|pid| keystore_negotiation_done(*pid)))
}

/// Follow one keystore2 process's log as it is written, bounded by `timeout`.
/// Only the `logcat` client is ever terminated.
fn watch_negotiation(pid: u32, sdk: u32, timeout: Duration) -> bool {
    use std::io::BufRead;
    use std::sync::mpsc::{channel, RecvTimeoutError};

    let pid_arg = format!("--pid={pid}");
    let Ok(mut child) = Command::new("/system/bin/logcat")
        .args(["-b", "main", "-b", "system", "-v", "brief", &pid_arg])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    let Some(stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return false;
    };
    let (tx, rx) = channel::<String>();
    let reader = thread::spawn(move || {
        let mut input = std::io::BufReader::new(stdout);
        let mut buf = Vec::new();
        loop {
            buf.clear();
            match input.read_until(b'\n', &mut buf) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    if tx.send(String::from_utf8_lossy(&buf).into_owned()).is_err() {
                        break;
                    }
                }
            }
        }
    });

    let deadline = Instant::now() + timeout;
    let mut scanner = NegotiationScanner::default();
    let mut done = false;
    while !done {
        let Some(left) = deadline.checked_duration_since(Instant::now()) else {
            break;
        };
        match rx.recv_timeout(left) {
            Ok(line) => {
                scanner.feed(&line);
                done = scanner.complete(sdk);
            }
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => break,
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    let _ = reader.join();
    done
}

/// Launched in the background from `post-fs-data.sh`, seconds after keystore2
/// started, so negotiation evidence is read before boot-time log volume can
/// rotate it out of the log buffers.
fn hal_watch() -> Result<i32> {
    let boot_id = read_boot_id();
    if boot_id.is_empty()
        || !read_prepare_summary_for_current_boot()
            .is_some_and(|s| s.strongbox && s.strongbox_hal_stop)
    {
        return Ok(EXIT_OK);
    }
    let start = Instant::now();
    let pid = loop {
        if let Some(pid) = current_keystore_pid() {
            break pid;
        }
        if start.elapsed() >= WATCH_TIMEOUT {
            return Ok(EXIT_DEFERRED);
        }
        thread::sleep(Duration::from_millis(500));
    };
    if read_negotiation_proof() == Some(pid) {
        return Ok(EXIT_OK);
    }
    let left = WATCH_TIMEOUT.saturating_sub(start.elapsed());
    if !watch_negotiation(pid, read_sdk(), left) {
        return Ok(EXIT_DEFERRED);
    }
    atomic_replace_preserving_metadata(
        Path::new(NEGOTIATION_PROOF_PATH),
        format_negotiation_proof(&boot_id, pid).as_bytes(),
        0o644,
        0,
        0,
    )
    .context("record keystore2 negotiation evidence")?;
    Ok(EXIT_OK)
}

/// Wait for `sys.boot_completed=1` while capturing negotiation evidence for
/// the running keystore2 early, before its startup logs can rotate out.
fn wait_for_boot_completed_with_proof(mut proven: Option<u32>) -> (bool, Option<u32>) {
    let start = Instant::now();
    loop {
        proven = negotiation_proof_now(proven);
        let booted = read_prop("sys.boot_completed").as_deref() == Some("1");
        if booted || start.elapsed() >= BOOT_WAIT_TIMEOUT {
            return (booted, proven);
        }
        thread::sleep(Duration::from_secs(2));
    }
}

/// User 0's credential-encrypted storage has been unlocked in this boot.
/// Only gates the StrongBox HAL stop; it is never used for key storage.
fn user0_unlocked_once() -> bool {
    read_prop(USER0_CE_AVAILABLE_PROP).as_deref() == Some("true")
}

/// Wait without a deadline for the first unlock of user 0 in this boot, so a
/// StrongBox stop can never stand between the user and the first credential
/// unlock. Keeps collecting negotiation evidence while waiting.
fn wait_for_first_unlock(mut proven: Option<u32>) -> Option<u32> {
    loop {
        proven = negotiation_proof_now(proven);
        if user0_unlocked_once() {
            return proven;
        }
        thread::sleep(UNLOCK_POLL_INTERVAL);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ApplyMode {
    /// Post-boot apply launched by `service.sh`.
    Boot,
    /// Re-stop after daemon-injector restarted keystore2.
    Resume,
}

/// Resolve the capability mask that is provably active in this boot.
///
/// When `prepare` omitted `<unavailable-feature name="android.hardware.strongbox_keystore" />`
/// because partition overlays removed every OEM StrongBox declaration, StrongBox
/// masking is counted as mounted only after verifying live on disk that no
/// StrongBox permissions file/declaration remains visible.
fn resolve_mounted_config(
    prepare_summary: Option<&PrepareSummary>,
    visible_permissions: &[String],
) -> (Option<Config>, Option<String>) {
    let (mut mounted, mount_error) = match fs::read_to_string(MOUNTED_XML_PATH) {
        Ok(xml) => match Config::from_xml(&xml) {
            Ok(active) => (Some(active), None),
            Err(error) => (None, Some(error.to_owned())),
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => (None, None),
        Err(error) => (None, Some(error.to_string())),
    };

    if let Some(summary) = prepare_summary {
        if summary.strongbox && summary.strongbox_via_partition_overlay {
            if visible_permissions.is_empty() && mount_error.is_none() {
                let mut active = mounted.unwrap_or_default();
                active.strongbox = true;
                mounted = Some(active);
            }
        } else if !summary.strongbox
            && !summary.device_id_attestation
            && mounted.is_none()
            && mount_error.is_none()
        {
            mounted = Some(Config::default());
        }
    }

    (mounted, mount_error)
}

fn hal_apply(mode: ApplyMode) -> Result<i32> {
    let boot_id = read_boot_id();

    // Never stop StrongBox HAL unless the active boot confirms StrongBox
    // masking is mounted (via system XML or verified partition overlays).
    // Saving a draft in WebUI only edits the persisted config and never alters
    // the active boot before reboot.
    let prepare_summary = read_prepare_summary_for_current_boot();
    let prepared_strongbox = prepare_summary.as_ref().is_some_and(|s| s.strongbox);
    let visible_permissions = scan_visible_strongbox_permissions(Path::new("/"));
    let (mounted_cfg, _) = resolve_mounted_config(prepare_summary.as_ref(), &visible_permissions);
    match mounted_cfg {
        Some(cfg) if cfg.strongbox => {}
        None if prepared_strongbox && mode == ApplyMode::Boot => {
            let _lock = acquire_hal_lock()?;
            write_hal_state(&hal_state(
                &boot_id,
                "",
                false,
                "skipped_unmounted",
                false,
                "System capability mask overlay is not mounted in this boot; keeping StrongBox HAL running",
            ))?;
            return Ok(EXIT_OK);
        }
        _ if mode == ApplyMode::Resume => return Ok(EXIT_OK),
        _ => {
            let _lock = acquire_hal_lock()?;
            if !read_hal_state_for_current_boot().is_some_and(|s| s.stopped_by_ommega) {
                let _ = fs::remove_file(HAL_STATE_PATH);
            }
            return Ok(EXIT_OK);
        }
    }

    // The HAL stop is opt-in and fixed for the boot by `prepare`.
    if !read_prepare_summary_for_current_boot().is_some_and(|s| s.strongbox_hal_stop) {
        if mode == ApplyMode::Resume {
            return Ok(EXIT_OK);
        }
        let _lock = acquire_hal_lock()?;
        if !read_hal_state_for_current_boot().is_some_and(|s| s.stopped_by_ommega) {
            write_hal_state(&hal_state(
                &boot_id,
                "",
                false,
                STATUS_HAL_STOP_DISABLED,
                false,
                "StrongBox HAL stop is not enabled in System capability mask; keeping StrongBox HAL running",
            ))?;
        }
        return Ok(EXIT_OK);
    }

    let mut proven_keystore = read_negotiation_proof();
    if mode == ApplyMode::Boot {
        let (booted, proof) = wait_for_boot_completed_with_proof(proven_keystore);
        if !booted {
            let _lock = acquire_hal_lock()?;
            write_hal_state(&hal_state(
                &boot_id,
                "",
                false,
                "skipped_timeout",
                false,
                "Timed out waiting for sys.boot_completed=1; keeping StrongBox HAL running",
            ))?;
            return Ok(EXIT_OK);
        }
        proven_keystore = proof;
        if !user0_unlocked_once() {
            {
                let _lock = acquire_hal_lock()?;
                if !read_hal_state_for_current_boot().is_some_and(|s| s.stopped_by_ommega) {
                    write_hal_state(&hal_state(
                        &boot_id,
                        "",
                        false,
                        STATUS_WAITING_UNLOCK,
                        false,
                        "Waiting for the first unlock of this boot before stopping StrongBox HAL",
                    ))?;
                }
            }
            proven_keystore = wait_for_first_unlock(proven_keystore);
        }
        thread::sleep(BOOT_SETTLE_DELAY);
    } else if !user0_unlocked_once() {
        return Ok(EXIT_DEFERRED);
    }

    let _lock = acquire_hal_lock()?;
    let previous = read_hal_state_for_current_boot();
    let temporarily_restored = previous
        .as_ref()
        .is_some_and(|s| s.stopped_by_ommega && s.status == STATUS_RESTORED_TEMPORARILY);
    match mode {
        // A lifecycle replay of this boot: the HAL is already under an Ommega
        // record (stopped, or restored for a keystore2 restart that
        // daemon-injector resumes). Never overwrite that ownership here.
        ApplyMode::Boot if previous.as_ref().is_some_and(|s| s.stopped_by_ommega) => {
            return Ok(EXIT_OK)
        }
        ApplyMode::Resume if !temporarily_restored => return Ok(EXIT_OK),
        _ => {}
    }
    let prev_service = previous
        .as_ref()
        .map(|s| s.service.clone())
        .unwrap_or_default();

    let keystore_negotiated = current_keystore_pid().is_some_and(|pid| {
        proven_keystore == Some(pid)
            || read_negotiation_proof() == Some(pid)
            || keystore_negotiation_done(pid)
    });
    let env = collect_hal_environment();
    let keystore_published = env
        .registry
        .as_ref()
        .is_some_and(|r| r.contains_key(KEYSTORE_SERVICE));
    if !keystore_negotiated || !keystore_published {
        if mode == ApplyMode::Resume {
            return Ok(EXIT_DEFERRED);
        }
        write_hal_state(&hal_state(
            &boot_id,
            &prev_service,
            false,
            "skipped_unsafe",
            false,
            "keystore2 shared-secret negotiation is not confirmed for the running keystore2; keeping StrongBox HAL running",
        ))?;
        return Ok(EXIT_OK);
    }

    match classify_strongbox_hal(&env) {
        HalDecision::NotPresent { reason } => {
            write_hal_state(&hal_state(
                &boot_id,
                "",
                false,
                "not_present",
                false,
                reason,
            ))?;
            Ok(EXIT_OK)
        }
        HalDecision::SkippedUnsafe { service, reason } => {
            eprintln!("ommega: skipping StrongBox HAL stop: {reason}");
            write_hal_state(&hal_state(
                &boot_id,
                &service.unwrap_or(prev_service),
                false,
                "skipped_unsafe",
                false,
                reason,
            ))?;
            Ok(EXIT_OK)
        }
        HalDecision::Eligible {
            service,
            running: false,
            lazy,
            ..
        } => {
            let prev_stopped = previous
                .as_ref()
                .is_some_and(|s| s.stopped_by_ommega && s.service == service);
            let (status, reason) = if prev_stopped {
                (STATUS_STOPPED, String::new())
            } else {
                (
                    "not_running",
                    "StrongBox HAL is not running and was not stopped by Ommega in this boot"
                        .to_string(),
                )
            };
            write_hal_state(&hal_state(
                &boot_id,
                &service,
                prev_stopped,
                status,
                lazy,
                reason,
            ))?;
            Ok(EXIT_OK)
        }
        HalDecision::Eligible {
            service,
            binary,
            lazy,
            host_pid,
            ..
        } => stop_and_verify(&boot_id, &service, &binary, lazy, host_pid),
    }
}

fn stop_and_verify(
    boot_id: &str,
    service: &str,
    binary: &str,
    lazy: bool,
    host_pid: Option<u32>,
) -> Result<i32> {
    // Persist intent BEFORE stopping so every keystore2 restart path knows
    // which init service must be restored first.
    write_hal_state(&hal_state(
        boot_id,
        service,
        true,
        STATUS_STOPPING,
        lazy,
        "",
    ))?;

    if let Err(error) = run_init_ctl("stop", service) {
        write_hal_state(&hal_state(
            boot_id,
            service,
            true,
            "error",
            lazy,
            format!("failed to stop service: {error:#}"),
        ))?;
        return Err(error);
    }

    let start = Instant::now();
    let mut verified = false;
    while start.elapsed() < HAL_STOP_TIMEOUT {
        let init_stopped = read_prop(&format!("init.svc.{service}")).as_deref() == Some("stopped");
        let unregistered = query_registry().is_some_and(|r| !has_strongbox_registered(&r));
        let host_gone = host_pid
            .and_then(read_live_process)
            .is_none_or(|p| p.binary != binary);
        if init_stopped && unregistered && host_gone {
            verified = true;
            break;
        }
        thread::sleep(HAL_POLL_INTERVAL);
    }

    if !verified {
        write_hal_state(&hal_state(
            boot_id,
            service,
            true,
            STATUS_STOP_INCOMPLETE,
            lazy,
            "Stop was not confirmed: init state, ServiceManager registry, or host process did not settle",
        ))?;
        eprintln!("ommega: StrongBox HAL stop of {service} was not confirmed");
        return Ok(EXIT_FAILED);
    }

    let reason = if lazy {
        "Lazy StrongBox HAL stopped; on-demand clients may respawn it"
    } else {
        ""
    };
    write_hal_state(&hal_state(
        boot_id,
        service,
        true,
        STATUS_STOPPED,
        lazy,
        reason,
    ))?;
    Ok(EXIT_OK)
}

/// Exit codes: `EXIT_OK` restored and re-registration verified,
/// `EXIT_NOT_NEEDED` nothing recorded for this boot, `EXIT_FAILED` the HAL did
/// not come back (the record is kept so no caller proceeds as if it had).
fn hal_restore(temporary: bool) -> Result<i32> {
    let _lock = acquire_hal_lock()?;
    let Some(mut state) = read_hal_state_for_current_boot() else {
        return Ok(EXIT_NOT_NEEDED);
    };
    if !state.stopped_by_ommega || state.service.is_empty() {
        return Ok(EXIT_NOT_NEEDED);
    }
    let service = state.service.clone();

    let restored = match run_init_ctl("start", &service) {
        Ok(()) => {
            let start = Instant::now();
            let mut restored = false;
            while start.elapsed() < HAL_START_TIMEOUT {
                let running =
                    read_prop(&format!("init.svc.{service}")).as_deref() == Some("running");
                if running
                    && query_registry().is_some_and(|r| r.contains_key(STRONGBOX_KEYMINT_SERVICE))
                {
                    restored = true;
                    break;
                }
                thread::sleep(HAL_POLL_INTERVAL);
            }
            if restored {
                Ok(())
            } else {
                Err(format!(
                    "{service} did not re-register {STRONGBOX_KEYMINT_SERVICE} within {}s",
                    HAL_START_TIMEOUT.as_secs()
                ))
            }
        }
        Err(error) => Err(format!("failed to start {service}: {error:#}")),
    };

    if let Err(reason) = restored {
        state.status = STATUS_RESTORE_FAILED.to_string();
        state.reason = reason.clone();
        let _ = write_hal_state(&state);
        eprintln!("ommega: StrongBox HAL restore failed: {reason}");
        return Ok(EXIT_FAILED);
    }

    if temporary {
        state.status = STATUS_RESTORED_TEMPORARILY.to_string();
        state.reason = "Temporarily restored across keystore2 restart".to_string();
        write_hal_state(&state)?;
    } else {
        fs::remove_file(HAL_STATE_PATH).context("remove StrongBox HAL state")?;
    }
    println!("{service}");
    Ok(EXIT_OK)
}

fn build_status_json() -> Result<Value> {
    let original = read_config()?;
    let config = parse_config(original.as_deref())?;
    let current_prepare = read_prepare_summary_for_current_boot();
    let visible_vintf = scan_visible_strongbox_vintf(Path::new("/"));
    let visible_permissions = scan_visible_strongbox_permissions(Path::new("/"));
    let visible_init_rc = scan_visible_strongbox_init_rc(Path::new("/"));
    let (resolved_mounted, mount_error) =
        resolve_mounted_config(current_prepare.as_ref(), &visible_permissions);
    let mounted_config = resolved_mounted.map(config_json);

    let prepare_summary = current_prepare.unwrap_or_default();
    let hal_stop_active = prepare_summary.strongbox && prepare_summary.strongbox_hal_stop;
    let vintf_json = json!({
        "declared_on_disk": !visible_vintf.is_empty(),
        "visible_paths": visible_vintf,
        "visible_permissions": visible_permissions,
        "visible_init_rc": visible_init_rc,
        "overlaid_vintf": prepare_summary.vintf_overlays,
        "overlaid_permissions": prepare_summary.permission_overlays,
        "overlaid_init_rc": prepare_summary.init_rc_overlays,
        "unsupported_overlays": prepare_summary.unsupported_overlays,
        "overlay_errors": prepare_summary.overlay_errors,
        "metamodule_mirror": prepare_summary.metamodule_mirror,
    });

    let env = collect_hal_environment();
    let sb_registered = env.registry.as_ref().map(has_strongbox_registered);
    let tee_registered = env.registry.as_ref().map(has_tee_registered);
    let strongbox_entries: Vec<String> = env
        .registry
        .as_ref()
        .map(|r| {
            r.keys()
                .filter(|name| is_strongbox_instance_name(name))
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    let hal_json = if let Some(state) = read_hal_state_for_current_boot() {
        let effective_state = match (state.status.as_str(), sb_registered) {
            (STATUS_STOPPED, Some(true)) => "respawned",
            (STATUS_STOPPED, None) => "unknown",
            (status, _) => status,
        };
        json!({
            "state": effective_state,
            "service": if state.service.is_empty() { Value::Null } else { Value::String(state.service) },
            "stopped_by_ommega": state.stopped_by_ommega,
            "strongbox_registered": sb_registered,
            "strongbox_entries": strongbox_entries,
            "tee_registered": tee_registered,
            "lazy": state.lazy,
            "reason": state.reason,
        })
    } else {
        let (state, service, lazy, reason) = match classify_strongbox_hal(&env) {
            HalDecision::Eligible {
                service,
                running,
                lazy,
                ..
            } => (
                if running { "running" } else { "not_running" },
                Value::String(service),
                lazy,
                String::new(),
            ),
            HalDecision::NotPresent { reason } => ("not_present", Value::Null, false, reason),
            HalDecision::SkippedUnsafe { service, reason } => (
                "unsafe",
                service.map(Value::String).unwrap_or(Value::Null),
                false,
                reason,
            ),
        };
        json!({
            "state": state,
            "service": service,
            "stopped_by_ommega": false,
            "strongbox_registered": sb_registered,
            "strongbox_entries": strongbox_entries,
            "tee_registered": tee_registered,
            "lazy": lazy,
            "reason": reason,
        })
    };

    Ok(json!({
        "original": original,
        "config": {
            "strongbox": config.strongbox,
            "device_id_attestation": config.device_id_attestation,
            "strongbox_hal_stop": config.strongbox_hal_stop,
        },
        "hal_stop_active": hal_stop_active,
        "mounted": mounted_config,
        "mount_error": mount_error,
        "vintf": vintf_json,
        "hal": hal_json,
    }))
}

fn execute() -> Result<i32> {
    match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [command] if command == "status" => {
            println!("{}", build_status_json()?);
            Ok(EXIT_OK)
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
            Ok(EXIT_OK)
        }
        [command, module] if command == "prepare" => {
            prepare(Path::new(module))?;
            Ok(EXIT_OK)
        }
        [command] if command == "hal-watch" => hal_watch(),
        [command] if command == "hal-apply" => hal_apply(ApplyMode::Boot),
        [command, flag] if command == "hal-apply" && flag == "--resume" => {
            hal_apply(ApplyMode::Resume)
        }
        [command] if command == "hal-restore" => hal_restore(false),
        [command, flag] if command == "hal-restore" && flag == "--temporary" => hal_restore(true),
        _ => Err(anyhow!(
            "usage: ommega-capability-policy status | write < request.json | prepare MODULE | hal-watch | hal-apply [--resume] | hal-restore [--temporary]"
        )),
    }
}

fn main() {
    match execute() {
        Ok(code) => std::process::exit(code),
        Err(error) => {
            eprintln!("{error:#}");
            std::process::exit(EXIT_FAILED);
        }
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
            Some(PathBuf::from("odm/etc/vintf/manifest/sb.xml"))
        );
        assert_eq!(
            module_overlay_relative_path(&root, vendor_rel, OverlayLayout::KsuTopLevel),
            Some(PathBuf::from("vendor/etc/vintf/manifest/sb.xml"))
        );
        // Magisk cannot mount a standalone /odm partition.
        assert_eq!(
            module_overlay_relative_path(&root, odm_rel, OverlayLayout::MagiskUnderSystem),
            None
        );
        assert_eq!(
            module_overlay_relative_path(&root, vendor_rel, OverlayLayout::MagiskUnderSystem),
            Some(PathBuf::from("system/vendor/etc/vintf/manifest/sb.xml"))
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
        let enabled = Config {
            strongbox: true,
            device_id_attestation: false,
            ..Config::default()
        };
        let outcome = write_module_tree(
            &module_root,
            &device_root,
            enabled,
            OverlayLayout::KsuTopLevel,
            (uid, gid),
            false,
        )
        .unwrap();
        assert_eq!(
            outcome.vintf_overlays,
            vec!["/odm/etc/vintf/manifest/keymint-sb.xml"]
        );
        assert_eq!(
            outcome.permission_overlays,
            vec!["/odm/etc/permissions/sb-feature.xml"]
        );
        assert!(outcome.strongbox_via_partition_overlay);
        assert!(
            !module_root.join(XML_PATH).exists(),
            "system capability mask XML must be omitted when partition overlays cover StrongBox"
        );
        assert!(
            fs::symlink_metadata(module_root.join("odm/etc/vintf/manifest/keymint-sb.xml")).is_ok()
        );
        assert!(module_root
            .join("odm/etc/permissions/sb-feature.xml")
            .is_file());
        assert!(module_root.join(OVERLAY_MANIFEST_NAME).is_file());

        // Under Magisk, standalone /odm cannot be mounted, so system XML fallback is written.
        let magisk_outcome = write_module_tree(
            &module_root,
            &device_root,
            enabled,
            OverlayLayout::MagiskUnderSystem,
            (uid, gid),
            false,
        )
        .unwrap();
        assert!(!magisk_outcome.strongbox_via_partition_overlay);
        assert!(!magisk_outcome.unsupported_overlays.is_empty());
        assert!(module_root.join(XML_PATH).is_file());
        let magisk_xml = fs::read_to_string(module_root.join(XML_PATH)).unwrap();
        assert!(magisk_xml.contains("android.hardware.strongbox_keystore"));

        // A file left behind by an interrupted run is still recorded, so the
        // next run removes it even when the switch is now off.
        let orphan = "odm/etc/vintf/manifest/orphan.xml";
        let mut journal = read_overlay_manifest(&module_root);
        journal.insert(orphan.to_string());
        write_overlay_manifest(&module_root, &journal, uid, gid).unwrap();
        fs::create_dir_all(module_root.join("odm/etc/vintf/manifest")).unwrap();
        fs::write(module_root.join(orphan), "<manifest/>").unwrap();

        // Turning the switch off removes all generated overlays and prunes empty dirs.
        let off = write_module_tree(
            &module_root,
            &device_root,
            Config::default(),
            OverlayLayout::KsuTopLevel,
            (uid, gid),
            false,
        )
        .unwrap();
        assert!(off.vintf_overlays.is_empty());
        assert!(off.permission_overlays.is_empty());
        assert!(!module_root.join(orphan).exists());
        assert!(!module_root.join("odm").exists());
        assert!(!module_root.join(OVERLAY_MANIFEST_NAME).exists());
        assert!(!module_root.join(XML_PATH).exists());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn write_module_tree_whiteouts_strongbox_files_and_cleans_up_on_disable() {
        #[cfg(unix)]
        use std::os::unix::fs::{FileTypeExt, MetadataExt};

        let base = std::env::temp_dir().join(format!(
            "ommega-cap-whiteout-tree-test-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&base);
        let device_root = base.join("device");
        let module_root = base.join("module");
        fs::create_dir_all(device_root.join("odm/etc/vintf/manifest")).unwrap();
        fs::create_dir_all(device_root.join("odm/etc/permissions")).unwrap();
        fs::create_dir_all(device_root.join("odm/etc/init")).unwrap();
        fs::create_dir_all(&module_root).unwrap();

        let vintf_rel =
            "odm/etc/vintf/manifest/android.hardware.security.keymint3-service.strongbox.nxp.xml";
        let perm_rel =
            "odm/etc/permissions/android.hardware.hardware_keystore.jc-strongbox-keymint3.nxp.xml";
        let init_rc_rel =
            "odm/etc/init/android.hardware.security.keymint3-service.strongbox.nxp.qcom.rc";
        let companion_rel = "odm/etc/permissions/android.hardware.hardware_keystore.features.xml";

        fs::write(
            device_root.join(vintf_rel),
            r#"<manifest version="1.0" type="device"><hal format="aidl"><name>android.hardware.security.keymint</name><version>3</version><fqname>IKeyMintDevice/strongbox</fqname></hal></manifest>"#,
        )
        .unwrap();
        fs::write(
            device_root.join(perm_rel),
            r#"<?xml version="1.0" encoding="utf-8"?>
<!-- Feature for devices with Keymaster in StrongBox. -->
<permissions>
  <feature name="android.hardware.strongbox_keystore" version="300"/>
  <feature name="android.hardware.keystore.app_attest_key"/>
</permissions>
"#,
        )
        .unwrap();
        fs::write(
            device_root.join(init_rc_rel),
            r#"service vendor.keymint-strongbox /odm/bin/hw/android.hardware.security.keymint-service.strongbox-nxp
    class early_hal
"#,
        )
        .unwrap();

        let uid = unsafe { libc::getuid() };
        let gid = unsafe { libc::getgid() };
        let enabled = Config {
            strongbox: true,
            device_id_attestation: false,
            ..Config::default()
        };
        let outcome = write_module_tree(
            &module_root,
            &device_root,
            enabled,
            OverlayLayout::KsuTopLevel,
            (uid, gid),
            false,
        )
        .unwrap();
        assert_eq!(outcome.vintf_overlays, vec![format!("/{vintf_rel}")]);
        assert_eq!(outcome.permission_overlays, vec![format!("/{perm_rel}")]);
        assert!(outcome.strongbox_via_partition_overlay);
        assert!(!module_root.join(XML_PATH).exists());

        let vintf_meta = fs::symlink_metadata(module_root.join(vintf_rel)).unwrap();
        let perm_meta = fs::symlink_metadata(module_root.join(perm_rel)).unwrap();
        #[cfg(unix)]
        if uid == 0 {
            assert_eq!(outcome.init_rc_overlays, vec![format!("/{init_rc_rel}")]);
            let rc_meta = fs::symlink_metadata(module_root.join(init_rc_rel)).unwrap();
            assert!(rc_meta.file_type().is_char_device());
            assert_eq!(rc_meta.rdev(), 0);
            assert!(vintf_meta.file_type().is_char_device());
            assert_eq!(vintf_meta.rdev(), 0);
            assert!(perm_meta.file_type().is_char_device());
            assert_eq!(perm_meta.rdev(), 0);
            let comp_text = fs::read_to_string(module_root.join(companion_rel)).unwrap();
            assert!(comp_text.contains("android.hardware.keystore.app_attest_key"));
            assert!(!comp_text.to_ascii_lowercase().contains("strongbox"));

            // Replacing a 0,0 whiteout with a regular file must restore mode 0644, not 0000.
            atomic_replace_preserving_metadata(
                &module_root.join(vintf_rel),
                b"<manifest version=\"1.0\" type=\"device\"/>\n",
                0o644,
                uid,
                gid,
            )
            .unwrap();
            let replaced = fs::symlink_metadata(module_root.join(vintf_rel)).unwrap();
            assert!(replaced.is_file());
            assert_eq!(replaced.mode() & 0o777, 0o644);
        } else {
            assert!(outcome.init_rc_overlays.is_empty());
            assert!(!module_root.join(init_rc_rel).exists());
            assert!(vintf_meta.is_file());
            assert!(perm_meta.is_file());
            let perm_text = fs::read_to_string(module_root.join(perm_rel)).unwrap();
            assert!(!perm_text.to_ascii_lowercase().contains("strongbox"));
        }

        // Disabling removes whiteouts, companions, and empty directories.
        let off = write_module_tree(
            &module_root,
            &device_root,
            Config::default(),
            OverlayLayout::KsuTopLevel,
            (uid, gid),
            false,
        )
        .unwrap();
        assert!(off.vintf_overlays.is_empty());
        assert!(off.permission_overlays.is_empty());
        assert!(off.init_rc_overlays.is_empty());
        assert!(!module_root.join(vintf_rel).exists());
        assert!(!module_root.join(perm_rel).exists());
        assert!(!module_root.join(init_rc_rel).exists());
        assert!(!module_root.join(companion_rel).exists());
        assert!(!module_root.join("odm").exists());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn negotiation_requires_success_marker_and_rot_terminal_on_android_16() {
        let negotiated = format!("I/keystore2( 900): {NEGOTIATION_DONE_MARKER}\n");
        assert!(negotiation_completed_in_log(&negotiated, 35));
        assert!(!negotiation_completed_in_log(&negotiated, 36));
        assert!(!negotiation_completed_in_log(
            "I/keystore2( 900): connecting\n",
            35
        ));

        let rot_done =
            format!("{negotiated}I/keystore2( 900): RootOfTrust transfer process complete\n");
        assert!(negotiation_completed_in_log(&rot_done, 36));
        let rot_before =
            format!("I/keystore2( 900): RootOfTrust transfer process complete\n{negotiated}");
        assert!(!negotiation_completed_in_log(&rot_before, 37));
        assert!(!negotiation_completed_in_log(&negotiated, u32::MAX));
    }

    #[test]
    fn negotiation_scanner_follows_streamed_lines() {
        let mut scanner = NegotiationScanner::default();
        scanner.feed("I/keystore2( 900): RootOfTrust transfer process complete");
        scanner.feed(&format!("I/keystore2( 900): {NEGOTIATION_DONE_MARKER}"));
        assert!(scanner.complete(35));
        assert!(!scanner.complete(37));
        scanner.feed("I/keystore2( 900): No StrongBox Keymint available, so no RoT transfer");
        assert!(scanner.complete(37));
    }

    #[test]
    fn negotiation_proof_is_bound_to_the_boot() {
        let boot = "550e8400-e29b-41d4-a716-446655440000";
        let text = format_negotiation_proof(boot, 1236);
        assert_eq!(parse_negotiation_proof(&text, boot), Some(1236));
        assert_eq!(parse_negotiation_proof(&text, "other-boot"), None);
        assert_eq!(parse_negotiation_proof(&text, ""), None);
        assert_eq!(
            parse_negotiation_proof("version=1\nboot_id=x\nkeystore_pid=0\n", "x"),
            None
        );
        assert_eq!(
            parse_negotiation_proof("version=1\nboot_id=x\nkeystore_pid=7\nextra=1\n", "x"),
            None
        );
        assert_eq!(
            parse_negotiation_proof("boot_id=x\nkeystore_pid=7\n", "x"),
            None
        );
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
