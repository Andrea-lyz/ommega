use kmr_common::consts::{KEYSTORE_GID, KEYSTORE_UID};
use kmr_common::runtime::{
    file_watch::{self, WatchTrigger},
    fs::atomic_replace_preserving_metadata,
    retry::{retry_read_race, ReadRaceErrorKind, RetryOutcome},
};
use log::LevelFilter;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, RwLock};
use std::time::Duration;

pub const DEFAULT_CONFIG_PATH: &str = "/data/misc/keystore/ommega/injector.toml";
/// Legacy A-side (client-a) per-app interception list. Each non-comment line is
/// a package name. These packages are merged into the effective scoop so apps selected
/// in the webroot UI are intercepted exactly as under the old A-side module.
///
/// This is the single data location: the webroot UI writes it through the
/// `/data/adb/ommega/ommegadata` symlink (which points here), and the injected
/// payload (keystore2, uid 1017) reads the same file.  There is no copy.
const CLIENTA_TARGET_PATH: &str = "/data/misc/keystore/ommega/target.txt";
const CLIENTA_TARGET_SECURITY_PATH: &str = "/data/misc/keystore/ommega/target-security.toml";
const CLIENTA_CONFIG_PATH: &str = "/data/misc/keystore/ommega/config";
const CURRENT_CONFIG_VERSION: u32 = 1;
const REPLACE_SAVE_RETRY_INTERVAL: Duration = Duration::from_millis(100);
const REPLACE_SAVE_RETRY_LIMIT: usize = 10;

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct InjectorConfig {
    pub version: u32,
    pub scoop: Vec<String>,
    pub scoop_details: BTreeMap<String, toml::Table>,
    pub main: MainConfig,
    pub filter: FilterConfig,
    pub compat: CompatConfig,
    pub intercept: InterceptConfig,
    #[serde(skip)]
    pub target_packages: Vec<String>,
    #[serde(skip)]
    pub target_security_modes: BTreeMap<String, TargetSecurityMode>,
    #[serde(skip)]
    pub disable_native_strongbox: bool,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TargetSecurityMode {
    #[default]
    GlobalDefault,
    Strongbox,
    Tee,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct TargetSecurityFile {
    version: u32,
    packages: BTreeMap<String, TargetSecurityMode>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
#[serde(deny_unknown_fields)]
pub struct MainConfig {
    pub enabled: bool,
    pub log_level: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
#[serde(deny_unknown_fields)]
pub struct FilterConfig {
    pub enabled: bool,
    pub deny_packages: Vec<String>,
    pub block_android_package: bool,
    pub allow_unknown_package: bool,
    /// UID-1000 app process -> Binder SELinux context bindings.
    /// Defaults to the verified EngineerMode package/domain only. A matching process
    /// must also be in scoop; an explicitly empty map keeps system UIDs blocked.
    pub system_app_contexts: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
#[serde(default)]
#[serde(deny_unknown_fields)]
pub struct CompatConfig {
    /// Migration-only compatibility for pre-1.4.0 injector.toml files. It is
    /// used as a TEE policy only while target-security.toml does not yet exist,
    /// and is omitted whenever injector.toml is rewritten.
    #[serde(default, rename = "strongbox_unavailable_packages", skip_serializing)]
    legacy_strongbox_unavailable_packages: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
#[serde(deny_unknown_fields)]
pub struct InterceptConfig {
    pub get_security_level: bool,
    pub get_key_entry: bool,
    pub update_subcomponent: bool,
    pub list_entries: bool,
    pub delete_key: bool,
    pub grant: bool,
    pub ungrant: bool,
    pub get_number_of_entries: bool,
    pub list_entries_batched: bool,
    pub get_supplementary_attestation_info: bool,
}

impl Default for InjectorConfig {
    fn default() -> Self {
        Self {
            version: CURRENT_CONFIG_VERSION,
            scoop: default_scoop(),
            scoop_details: BTreeMap::new(),
            main: MainConfig::default(),
            filter: FilterConfig::default(),
            compat: CompatConfig::default(),
            intercept: InterceptConfig::default(),
            target_packages: Vec::new(),
            target_security_modes: BTreeMap::new(),
            disable_native_strongbox: false,
        }
    }
}

fn default_scoop() -> Vec<String> {
    [
        "io.github.vvb2060.keyattestation",
        "com.google.android.gsf",
        "com.google.android.gms",
        "com.android.vending",
        "com.eltavine.duckdetector",
        "com.oplus.engineermode",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

impl Default for MainConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            log_level: "debug".to_string(),
        }
    }
}

impl Default for FilterConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            deny_packages: Vec::new(),
            block_android_package: true,
            allow_unknown_package: false,
            system_app_contexts: BTreeMap::from([(
                "com.oplus.engineermode".to_owned(),
                "u:r:engineermode_app:s0".to_owned(),
            )]),
        }
    }
}

impl Default for InterceptConfig {
    fn default() -> Self {
        Self {
            get_security_level: true,
            get_key_entry: true,
            update_subcomponent: true,
            list_entries: true,
            delete_key: true,
            grant: true,
            ungrant: true,
            get_number_of_entries: true,
            list_entries_batched: true,
            get_supplementary_attestation_info: true,
        }
    }
}

impl InterceptConfig {
    /// Every keystore2 surface switch, in field order.
    fn switches(&self) -> [bool; 10] {
        [
            self.get_security_level,
            self.get_key_entry,
            self.update_subcomponent,
            self.list_entries,
            self.delete_key,
            self.grant,
            self.ungrant,
            self.get_number_of_entries,
            self.list_entries_batched,
            self.get_supplementary_attestation_info,
        ]
    }

    /// Whether the keystore2 surface of an allowed caller routes to ommega.
    ///
    /// The switches stay configurable for compatibility, but routing is
    /// all-or-nothing per caller: a per-method split would leave one caller's
    /// keys visible in one backend and missing in the other, a state a stock
    /// device never produces.
    pub fn keystore_surface_enabled(&self) -> bool {
        self.switches().iter().any(|enabled| *enabled)
    }

    /// Whether the configured switches agree with each other.
    pub fn is_coherent(&self) -> bool {
        let switches = self.switches();
        switches.iter().all(|enabled| *enabled == switches[0])
    }
}

#[derive(Debug)]
enum LoadError {
    Missing(io::Error),
    Io(io::Error),
    Parse(String),
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing(error) | Self::Io(error) => write!(f, "{error}"),
            Self::Parse(error) => write!(f, "{error}"),
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum LoadContext {
    Startup,
    Reload(WatchTrigger),
}

#[derive(Deserialize)]
struct ScoopHeaderValue {
    package: String,
}

#[derive(Deserialize)]
struct ConfigVersion {
    version: Option<toml::Spanned<i64>>,
}

#[derive(Serialize)]
struct WritableConfig<'a> {
    version: u32,
    scoop: &'a [String],
    main: &'a MainConfig,
    filter: &'a FilterConfig,
    compat: &'a CompatConfig,
    intercept: &'a InterceptConfig,
}

static CONFIG: OnceLock<RwLock<Arc<InjectorConfig>>> = OnceLock::new();
static WATCHER_STARTED: OnceLock<()> = OnceLock::new();
static CONFIG_FILE_WRITE_LOCK: Mutex<()> = Mutex::new(());

impl LoadContext {
    fn label(self) -> &'static str {
        match self {
            Self::Startup => "startup",
            Self::Reload(trigger) => trigger.label(),
        }
    }
}

pub fn get() -> Arc<InjectorConfig> {
    if CONFIG.get().is_none() || WATCHER_STARTED.get().is_none() {
        ensure_initialized();
    }
    let base = Arc::clone(
        &CONFIG
            .get()
            .expect("injector config should be initialized")
            .read()
            .expect("injector config lock poisoned"),
    );
    merge_clienta_target_state(base)
}

/// Merges the legacy A-side `/data/adb/ommega/target.txt` package list into the
/// effective scoop, so apps toggled in the webroot UI are intercepted exactly as
/// under the old client-a module. Only package names are added; deny/scope
/// details still come from `injector.toml`. Global scope can use explicit app
/// modes even when the separate target list has not been created.
fn merge_clienta_target_state(base: Arc<InjectorConfig>) -> Arc<InjectorConfig> {
    let contents = match fs::read_to_string(CLIENTA_TARGET_PATH) {
        Ok(contents) => contents,
        Err(_) if !base.filter.enabled => String::new(),
        Err(_) => return base,
    };
    let mut targets: Vec<String> = Vec::new();
    for line in contents.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
            continue;
        }
        // Pre-1.4.0 WebUI files used `!` and `?` for modes that Ommega never
        // consumed. Treat those entries as global-default during migration.
        let pkg = line.trim_end_matches(['!', '?']).trim();
        if pkg.is_empty() {
            continue;
        }
        if !targets.iter().any(|target| target == pkg) {
            targets.push(pkg.to_string());
        }
    }

    let target_security_modes = load_target_security_modes(
        &targets,
        &base.compat.legacy_strongbox_unavailable_packages,
        !base.filter.enabled,
    );
    let disable_native_strongbox = load_disable_native_strongbox();
    let mut merged = (*base).clone();
    for package in &targets {
        if !merged.scoop.iter().any(|s| s == package) {
            merged.scoop.push(package.clone());
        }
    }
    merged.target_packages = targets;
    merged.target_security_modes = target_security_modes;
    merged.disable_native_strongbox = disable_native_strongbox;
    Arc::new(merged)
}

fn load_target_security_modes(
    targets: &[String],
    legacy_tee_packages: &[String],
    global_scope: bool,
) -> BTreeMap<String, TargetSecurityMode> {
    let Ok(contents) = fs::read_to_string(CLIENTA_TARGET_SECURITY_PATH) else {
        return legacy_tee_packages
            .iter()
            .filter(|package| targets.contains(package))
            .map(|package| (package.clone(), TargetSecurityMode::Tee))
            .collect();
    };
    parse_target_security_modes(&contents, targets, global_scope)
}

fn parse_target_security_modes(
    contents: &str,
    targets: &[String],
    global_scope: bool,
) -> BTreeMap<String, TargetSecurityMode> {
    let parsed: TargetSecurityFile = match toml::from_str(contents) {
        Ok(parsed) => parsed,
        Err(error) => {
            log::warn!("failed to parse target security policy: {error}");
            return BTreeMap::new();
        }
    };
    if parsed.version != 1 {
        log::warn!(
            "unsupported target security policy version {}; using global defaults",
            parsed.version
        );
        return BTreeMap::new();
    }
    parsed
        .packages
        .into_iter()
        .filter_map(|(package, mode)| {
            let package = package.trim().to_string();
            // Only globally scoped, ordinary allowed app callers can use a
            // saved override outside the selected target list. List mode keeps
            // the existing target-package restriction.
            (targets.contains(&package)
                || (global_scope && kmr_common::cpu_mask::valid_package(&package)))
            .then_some((package, mode))
        })
        .collect()
}

fn load_disable_native_strongbox() -> bool {
    let Ok(contents) = fs::read_to_string(CLIENTA_CONFIG_PATH) else {
        return false;
    };
    contents
        .lines()
        .find_map(|line| {
            let (key, value) = line.split_once(':')?;
            if key.trim().eq_ignore_ascii_case("disable_native_strongbox") {
                Some(matches!(
                    value.trim().to_ascii_lowercase().as_str(),
                    "1" | "true" | "yes" | "on"
                ))
            } else {
                None
            }
        })
        .unwrap_or(false)
}

impl InjectorConfig {
    pub fn target_security_mode_for(&self, packages: &[String]) -> Option<TargetSecurityMode> {
        let mut targeted = !self.filter.enabled;
        let mut strongbox = false;
        for package in packages {
            if self.filter.enabled && !self.target_packages.contains(package) {
                continue;
            }
            targeted = true;
            match self
                .target_security_modes
                .get(package)
                .copied()
                .unwrap_or_default()
            {
                TargetSecurityMode::Tee => return Some(TargetSecurityMode::Tee),
                TargetSecurityMode::Strongbox => strongbox = true,
                TargetSecurityMode::GlobalDefault => {}
            }
        }
        if strongbox {
            Some(TargetSecurityMode::Strongbox)
        } else if targeted {
            Some(TargetSecurityMode::GlobalDefault)
        } else {
            None
        }
    }
}

fn ensure_initialized() {
    let path = config_path();
    CONFIG.get_or_init(|| {
        RwLock::new(Arc::new(
            load_or_seed(&path, LoadContext::Startup)
                .expect("startup config loading always returns a fallback"),
        ))
    });
    WATCHER_STARTED.get_or_init(|| start_watcher(path));
}

fn config_path() -> PathBuf {
    std::env::var_os("OMMEGA_INJECTOR_CONFIG_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(default_config_path)
}

#[cfg(not(test))]
fn default_config_path() -> PathBuf {
    PathBuf::from(DEFAULT_CONFIG_PATH)
}

/// The test process cannot open the module's own config: it lives under
/// /data/misc/keystore/ommega, which the test domain is not allowed to read, and
/// a failed startup load disables the injector. Seed the built-in defaults into a
/// writable file instead, so unit tests exercise the configured injector.
#[cfg(test)]
fn default_config_path() -> PathBuf {
    static FIXTURE: OnceLock<PathBuf> = OnceLock::new();
    FIXTURE
        .get_or_init(|| {
            let path = std::env::temp_dir().join("ommega-injector-test-config.toml");
            if let Err(error) = write_config(&path, &InjectorConfig::default()) {
                log::error!(
                    "failed to seed the test config at {}: {:#}; unit tests will see a disabled injector",
                    path.display(),
                    error
                );
            }
            path
        })
        .clone()
}

fn load_from_path(path: &Path, allow_migration: bool) -> Result<InjectorConfig, LoadError> {
    let _write_guard = CONFIG_FILE_WRITE_LOCK
        .lock()
        .map_err(|_| LoadError::Io(io::Error::other("config file write lock poisoned")))?;
    let contents = fs::read_to_string(path).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            LoadError::Missing(error)
        } else {
            LoadError::Io(error)
        }
    })?;
    let (config, migrated_contents) =
        parse_versioned_config(&contents, allow_migration).map_err(LoadError::Parse)?;
    if let Some(migrated_contents) = migrated_contents {
        let (default_uid, default_gid) = default_owner(path);
        atomic_replace_preserving_metadata(
            path,
            migrated_contents.as_bytes(),
            0o600,
            default_uid,
            default_gid,
        )
        .map_err(LoadError::Io)?;
        log::info!("migrated injector.toml to version {CURRENT_CONFIG_VERSION}");
    }
    if !config.intercept.is_coherent() {
        log::warn!(
            "injector.toml [intercept] mixes enabled and disabled methods; the keystore2 surface routes as a whole, so every method follows the enabled ones"
        );
    }
    Ok(config)
}

fn load_with_context(
    path: &Path,
    context: LoadContext,
) -> Result<RetryOutcome<InjectorConfig>, LoadError> {
    match context {
        LoadContext::Reload(trigger) if trigger.should_retry_reads() => load_with_read_race_retry(
            path,
            context,
            |path| load_from_path(path, false),
            std::thread::sleep,
        ),
        LoadContext::Startup => {
            load_from_path(path, true).map(|value| RetryOutcome { value, retries: 0 })
        }
        LoadContext::Reload(_) => {
            load_from_path(path, false).map(|value| RetryOutcome { value, retries: 0 })
        }
    }
}

fn load_or_seed(path: &Path, context: LoadContext) -> Option<InjectorConfig> {
    match load_with_context(path, context) {
        Ok(loaded) => {
            if loaded.retries > 0 {
                log::info!(
                    "{} config load from {} succeeded after {} retr{}",
                    context.label(),
                    path.display(),
                    loaded.retries,
                    if loaded.retries == 1 { "y" } else { "ies" }
                );
            }
            if matches!(context, LoadContext::Startup) {
                log::info!(
                    "loaded config from {} via {}",
                    path.display(),
                    context.label()
                );
            }
            Some(loaded.value)
        }
        Err(LoadError::Missing(error)) if matches!(context, LoadContext::Startup) => {
            log::warn!(
                "config missing at {} during startup: {}; seeding defaults",
                path.display(),
                error
            );
            let mut config = InjectorConfig::default();
            if let Err(write_error) = write_config(path, &config) {
                log::error!(
                    "failed to seed config at {}: {}; disabling injector",
                    path.display(),
                    write_error
                );
                config.main.enabled = false;
            }
            Some(config)
        }
        Err(error) => {
            log::warn!(
                "load from {} via {} failed: {}; keeping current config",
                path.display(),
                context.label(),
                error
            );
            if matches!(context, LoadContext::Startup) {
                let mut config = current_config_snapshot();
                config.main.enabled = false;
                Some(config)
            } else {
                None
            }
        }
    }
}

fn current_config_snapshot() -> InjectorConfig {
    match CONFIG.get() {
        Some(lock) => match lock.read() {
            Ok(config) => config.as_ref().clone(),
            Err(error) => {
                log::error!("current config lock poisoned while snapshotting: {}", error);
                InjectorConfig::default()
            }
        },
        None => InjectorConfig::default(),
    }
}

fn write_config(path: &Path, config: &InjectorConfig) -> io::Result<()> {
    let _write_guard = CONFIG_FILE_WRITE_LOCK
        .lock()
        .map_err(|_| io::Error::other("config file write lock poisoned"))?;
    let contents = render_config(config)?;
    let (default_uid, default_gid) = default_owner(path);
    atomic_replace_preserving_metadata(path, contents.as_bytes(), 0o600, default_uid, default_gid)?;
    log::info!("wrote config to {}", path.display());
    Ok(())
}

fn default_owner(path: &Path) -> (u32, u32) {
    if path == Path::new(DEFAULT_CONFIG_PATH) {
        (KEYSTORE_UID, KEYSTORE_GID)
    } else {
        (unsafe { libc::geteuid() }, unsafe { libc::getegid() })
    }
}

fn render_config(config: &InjectorConfig) -> io::Result<String> {
    let mut contents = String::from(
        "# With `[filter].enabled = true`, an application UID is intercepted when any package\n\
         # sharing that UID is listed in `scoop`.\n\
         # Filter deny settings still apply to every package resolved for the UID.\n\
         # The keystore2 surface routes as a whole: with any `[intercept]` switch\n\
         # enabled every method of an allowed caller uses ommega, with none enabled\n\
         # all of them pass to System.\n\n",
    );
    let base = toml::to_string_pretty(&WritableConfig {
        version: config.version,
        scoop: &config.scoop,
        main: &config.main,
        filter: &config.filter,
        compat: &config.compat,
        intercept: &config.intercept,
    })
    .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    contents.push_str(&base);

    for (package, table) in &config.scoop_details {
        contents.push('\n');
        contents.push_str("[scoop.");
        contents.push_str(package);
        contents.push_str("]\n");
        if !table.is_empty() {
            let table_body = toml::to_string_pretty(table)
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
            contents.push_str(&table_body);
        }
    }

    Ok(contents)
}

#[cfg(test)]
fn parse_config(contents: &str) -> Result<InjectorConfig, String> {
    parse_versioned_config(contents, true).map(|(config, _)| config)
}

fn parse_versioned_config(
    contents: &str,
    allow_migration: bool,
) -> Result<(InjectorConfig, Option<String>), String> {
    let without_bom = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    let bom_len = contents.len() - without_bom.len();
    let preprocessed = preprocess_config(without_bom)?;
    let version: ConfigVersion =
        toml::from_str(&preprocessed).map_err(|error| error.to_string())?;
    let migrated = match version.version {
        None => {
            if !allow_migration {
                return Err(
                    "injector config version 0 requires an injector restart to migrate".into(),
                );
            }
            Some(insert_config_version(contents, bom_len))
        }
        Some(version) => match *version.get_ref() {
            0 if allow_migration => {
                let span = version.span();
                let mut migrated = contents.to_string();
                migrated.replace_range(span.start + bom_len..span.end + bom_len, "1");
                Some(migrated)
            }
            0 => {
                return Err(
                    "injector config version 0 requires an injector restart to migrate".into(),
                )
            }
            version if version == i64::from(CURRENT_CONFIG_VERSION) => None,
            version if version < 0 => {
                return Err(format!("config version must not be negative: {version}"))
            }
            version => {
                return Err(format!(
                "config version {version} is newer than supported version {CURRENT_CONFIG_VERSION}"
            ))
            }
        },
    };
    let candidate = migrated.as_deref().unwrap_or(contents);
    let candidate = candidate.strip_prefix('\u{feff}').unwrap_or(candidate);
    let preprocessed = preprocess_config(candidate)?;
    let parsed: InjectorConfig =
        toml::from_str(&preprocessed).map_err(|error| error.to_string())?;
    Ok((parsed.normalized(), migrated))
}

fn insert_config_version(contents: &str, bom_len: usize) -> String {
    let newline = if contents.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let mut migrated = String::with_capacity(contents.len() + 12);
    migrated.push_str(&contents[..bom_len]);
    migrated.push_str("version = 1");
    migrated.push_str(newline);
    migrated.push_str(&contents[bom_len..]);
    migrated
}

fn preprocess_config(contents: &str) -> Result<String, String> {
    let mut rewritten = String::with_capacity(contents.len());
    for (line_no, line) in contents.split_inclusive('\n').enumerate() {
        let (body, ending) = match line.strip_suffix('\n') {
            Some(body) => (body, "\n"),
            None => (line, ""),
        };
        rewritten.push_str(&rewrite_scoop_header(body, line_no + 1)?);
        rewritten.push_str(ending);
    }
    Ok(rewritten)
}

fn rewrite_scoop_header(line: &str, line_no: usize) -> Result<String, String> {
    let trimmed = line.trim_start();
    if trimmed.starts_with("[[") || !trimmed.starts_with("[scoop.") {
        return Ok(line.to_string());
    }

    let leading = &line[..line.len() - trimmed.len()];
    let Some(close_idx) = trimmed.find(']') else {
        return Err(format!(
            "line {line_no}: unterminated [scoop.<package>] header"
        ));
    };
    let header = &trimmed[..=close_idx];
    let trailer = &trimmed[close_idx + 1..];
    let header_body = &header[1..header.len() - 1];
    let package_fragment = header_body
        .strip_prefix("scoop.")
        .ok_or_else(|| format!("line {line_no}: invalid scoop header"))?;
    let package = decode_scoop_package_header(package_fragment.trim(), line_no)?;

    Ok(format!("{leading}[scoop_details.{package:?}]{trailer}"))
}

fn decode_scoop_package_header(fragment: &str, line_no: usize) -> Result<String, String> {
    if fragment.is_empty() {
        return Err(format!("line {line_no}: empty scoop package name"));
    }

    if (fragment.starts_with('"') && fragment.ends_with('"'))
        || (fragment.starts_with('\'') && fragment.ends_with('\''))
    {
        let wrapped = format!("package = {fragment}");
        let decoded: ScoopHeaderValue =
            toml::from_str(&wrapped).map_err(|error| format!("line {line_no}: {error}"))?;
        let package = decoded.package.trim();
        if package.is_empty() {
            return Err(format!("line {line_no}: empty scoop package name"));
        }
        return Ok(package.to_string());
    }

    Ok(fragment.to_string())
}

fn normalize_packages(packages: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut normalized = Vec::new();
    for package in packages {
        let package = package.trim();
        if !package.is_empty() && seen.insert(package.to_string()) {
            normalized.push(package.to_string());
        }
    }
    normalized
}

fn normalize_scoop_details(
    details: BTreeMap<String, toml::Table>,
) -> BTreeMap<String, toml::Table> {
    let mut normalized = BTreeMap::new();
    for (package, table) in details {
        let package = package.trim();
        if !package.is_empty() {
            normalized.insert(package.to_string(), table);
        }
    }
    normalized
}

fn start_watcher(path: PathBuf) {
    let reload_path = path.clone();
    if let Err(error) =
        file_watch::spawn_path_watcher("injector-config-watch", path, move |trigger| {
            reload_runtime_config(&reload_path, trigger);
        })
    {
        log::error!("failed to start config watcher thread: {}", error);
    }
}

fn reload_runtime_config(path: &Path, trigger: WatchTrigger) {
    let Some(config) = load_or_seed(path, LoadContext::Reload(trigger)) else {
        return;
    };
    if let Some(lock) = CONFIG.get() {
        match lock.write() {
            Ok(mut guard) => {
                let level = config.main.log_level_filter();
                *guard = Arc::new(config);
                log::set_max_level(level);
                log::info!(
                    "reloaded config from {} via {}",
                    path.display(),
                    trigger.label()
                );
            }
            Err(error) => {
                log::error!(
                    "failed to apply config reload from {}: {}",
                    path.display(),
                    error
                );
            }
        }
    }
}

fn load_with_read_race_retry<F, S>(
    path: &Path,
    context: LoadContext,
    mut loader: F,
    sleeper: S,
) -> Result<RetryOutcome<InjectorConfig>, LoadError>
where
    F: FnMut(&Path) -> Result<InjectorConfig, LoadError>,
    S: FnMut(Duration),
{
    retry_read_race(
        || loader(path),
        |error| match error {
            LoadError::Missing(_) | LoadError::Io(_) => ReadRaceErrorKind::Retryable,
            LoadError::Parse(_) => ReadRaceErrorKind::Fatal,
        },
        REPLACE_SAVE_RETRY_LIMIT,
        REPLACE_SAVE_RETRY_INTERVAL,
        sleeper,
        |retries, error, interval| {
            log::warn!(
                "{} config load from {} hit read-side race on retry {}/{}: {}; waiting {} ms",
                context.label(),
                path.display(),
                retries,
                REPLACE_SAVE_RETRY_LIMIT,
                error,
                interval.as_millis()
            );
        },
    )
}

pub fn parse_level_filter(value: &str) -> Option<LevelFilter> {
    match value.trim().to_ascii_lowercase().as_str() {
        "off" => Some(LevelFilter::Off),
        "error" => Some(LevelFilter::Error),
        "warn" | "warning" => Some(LevelFilter::Warn),
        "info" => Some(LevelFilter::Info),
        "debug" => Some(LevelFilter::Debug),
        "trace" => Some(LevelFilter::Trace),
        _ => None,
    }
}

impl MainConfig {
    pub fn log_level_filter(&self) -> LevelFilter {
        parse_level_filter(&self.log_level).unwrap_or(LevelFilter::Debug)
    }
}

impl InjectorConfig {
    fn normalized(mut self) -> Self {
        self.scoop = normalize_packages(self.scoop);
        self.scoop_details = normalize_scoop_details(self.scoop_details);
        self.compat.legacy_strongbox_unavailable_packages =
            normalize_packages(self.compat.legacy_strongbox_unavailable_packages);
        self
    }
}

#[cfg(test)]
pub struct TestConfigGuard {
    previous: Arc<InjectorConfig>,
}

#[cfg(test)]
impl Drop for TestConfigGuard {
    fn drop(&mut self) {
        if let Some(lock) = CONFIG.get() {
            if let Ok(mut guard) = lock.write() {
                *guard = Arc::clone(&self.previous);
            }
        }
    }
}

#[cfg(test)]
pub fn set_for_test(config: InjectorConfig) -> TestConfigGuard {
    let lock = CONFIG.get_or_init(|| RwLock::new(Arc::new(InjectorConfig::default())));
    let _ = WATCHER_STARTED.set(());
    let mut guard = lock.write().expect("injector config lock poisoned");
    let previous = Arc::clone(&guard);
    *guard = Arc::new(config);
    TestConfigGuard { previous }
}

#[cfg(test)]
mod tests;
