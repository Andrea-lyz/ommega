//! relay daemon for ommegaclient-b.
//!
//! This binary is the "new B-side" agent that talks to the existing
//! relay_server (ommega-old) using its B-side protocol:
//!
//!   * `GET  /api/b/poll/?device_id=..&machine_id=..&timeout=N` (X-Relay-Token)
//!     -> 200: {task_id, task_type, payload, target_device_id, start_within_ms?}
//!     -> 204: no task (long poll timed out)
//!     `start_within_ms` is the remaining budget before the server's
//!     start-execution deadline; a task already past it is reported expired
//!     and never enters the TEE.
//!     Optional heartbeat query: battery_percent=0..100, battery_charging=true|false.
//!     Unsupported readings are omitted; server status adds receipt-time freshness.
//!   * `POST /api/b/result/` body {task_id, result, device_id}
//!     -> {status: ok}
//!
//! When an `attest` task arrives, the A-side supplies (inside `payload`):
//!   * `challenge`                    : base64, the real-time attestation nonce
//!   * `attestation_application_id`  : base64, DER-encoded `AttestationApplicationId`
//!     (this is the "appid / tag 709" the A-side wants)
//!
//! The relay daemon mints a certificate chain via the *real* on-device
//! hardware TEE (see `ommegaclient_b::keymaster::attest_proxy`) with that appid
//! embedded, then uploads `{cert_chain: [base64, ...]}` back to the server,
//! which forwards it to the A-side.
//!
//! Configuration is read from the config file `/data/adb/ommega/relay.conf`
//! (KEY=VALUE lines), falling back to environment variables:
//!   OMMEGA_RELAY_SERVER      base URL, e.g. https://example.com:8443
//!   OMMEGA_RELAY_DEVICE_ID   device id (required)
//!   OMMEGA_RELAY_MACHINE_ID  machine id (optional)
//!   OMMEGA_RELAY_TOKEN       relay B-side token (X-Relay-Token)
//!   OMMEGA_RELAY_LOG_ENABLED   file log on/off (default true)
//!   OMMEGA_RELAY_LOG_LEVEL     file log level: off|error|warn|info|debug|trace (default debug)
//!   OMMEGA_RELAY_LOGCAT_ENABLED logcat on/off (default true)
//!   OMMEGA_RELAY_LOGCAT_LEVEL   logcat level: off|error|warn|info|debug|trace (default info)
//!
//! Logging is read *before* the rest of the config is validated, so a broken
//! `relay.conf` still honours its log settings while reporting the error.
//!
//! The config is hot-reloaded at runtime: a background thread watches
//! `relay.conf` for modification and the `restart.all` marker, and updates the
//! live config in place (no process restart needed). The service
//! (`template/service.sh`) starts the relay directly (killing stale instances
//! first); there is no daemon wrapper.
//!
//! Both `http://` and `https://` are supported. The relay_server runs over
//! HTTPS with a self-signed certificate, so any server certificate is accepted.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::os::fd::AsRawFd;
use std::os::unix::fs::PermissionsExt;
use std::sync::{mpsc, Arc, Mutex, RwLock};
use std::thread;
use std::time::{Duration, Instant, UNIX_EPOCH};
use x509_cert::der::Decode as _;

use anyhow::{anyhow, Context, Result};
use base64::Engine as _;
use kmr_wire::keymint::{
    DateTime, Digest as KmDigest, EcCurve as KmEcCurve, ErrorCode as KmErrorCode,
    KeyPurpose as KmKeyPurpose, PaddingMode as KmPadding,
};
use reqwest::blocking::Client;
use serde_json::{json, Value};

use ommegaclient_b::battery::BatteryTelemetry;
use ommegaclient_b::keymaster::attest_proxy::{check_app_id_der, SYSTEM_KEYMINT_STRONGBOX};
use ommegaclient_b::keymaster::relay_tee::keymint_error;
use ommegaclient_b::keymaster::tee_ops::{
    self, AttestationKeyRef, KeyAlgorithm, KeySpec, VersionSnapshot, NATIVE_VERSION_POLICY,
    VERSION_TAG_FIELDS,
};
use ommegaclient_b::tls::TlsPolicy;
use ommegaclient_b::wakelock;

/// Hold an idle poll open so task arrival wakes B immediately. Stay below the
/// server's 30s active-machine lease and common proxy idle timeouts.
const POLL_TIMEOUT_SEC: u32 = 20;
const TEE_WORKERS: usize = 1;
const CONNECT_TIMEOUT_MS: u64 = 3000;
const READ_TIMEOUT_MS: u64 = 30_000;
/// Leave transport headroom after the server's hold, without an unbounded
/// read. A request deadline never interrupts an in-flight TEE call.
const POLL_WALL_LIMIT: Duration = Duration::from_secs(POLL_TIMEOUT_SEC as u64 + 5);
const CONF_PATH: &str = "/data/adb/ommega/relay.conf";
const STATE_DIR: &str = "/data/adb/ommega";
const INSTANCE_LOCK_PATH: &str = "/data/adb/ommega/relay.lock";
const RESTART_MARKER: &str = "/data/adb/ommega/restart.all";
const RELOAD_POLL_MS: u64 = 1000;
const WAKELOCK_CHECK_INTERVAL: Duration = Duration::from_secs(30);
/// Backoff floor and ceiling after a failed poll.
///
/// The old loop retried every poll failure after a flat 1s. Against an HTTP 401
/// that burns the server's per-address failed-auth budget (40/hour) in under a
/// minute, after which the server answers "too many invalid requests" and the
/// device is locked out for the rest of the window — turning a brief server-side
/// outage into an hour of downtime. Rejections now back off.
const POLL_BACKOFF_MIN_MS: u64 = 1000;
const POLL_BACKOFF_MAX_MS: u64 = 5_000;
/// A rejected credential is not going to be accepted a second later. The
/// ceiling is chosen so that steady-state retries stay well under the server's
/// 40-per-hour invalid-request budget: at 5 minutes apart that is 12 an hour,
/// so a wrong or expired token can never lock the address out by itself.
/// Editing the config resets this, so a corrected token is picked up at once.
const AUTH_BACKOFF_MIN_MS: u64 = 5_000;
const AUTH_BACKOFF_MAX_MS: u64 = 300_000;
/// Fallback when a throttling response carries no `Retry-After`.
const THROTTLE_BACKOFF_MS: u64 = 30_000;
/// Never re-poll faster than this after an immediate 204: a server or proxy
/// that returns without holding the long poll must not turn the loop into a
/// tight loop against the server.
/// This is a compatibility floor only; a held poll needs no extra sleep.
const MIN_POLL_INTERVAL: Duration = Duration::from_millis(80);
const MODULE_PROP: &str = "/data/adb/modules/ommegaclient_b/module.prop";

#[cfg(test)]
#[path = "relay/latency_tests.rs"]
mod latency_tests;

fn acquire_instance_lock() -> Result<File> {
    std::fs::create_dir_all(STATE_DIR).context("create relay state directory")?;
    std::fs::set_permissions(STATE_DIR, std::fs::Permissions::from_mode(0o700))
        .context("chmod relay state directory")?;
    let mut file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(INSTANCE_LOCK_PATH)
        .context("open relay instance lock")?;
    std::fs::set_permissions(INSTANCE_LOCK_PATH, std::fs::Permissions::from_mode(0o600))
        .context("chmod relay instance lock")?;
    let rc = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
    if rc != 0 {
        return Err(std::io::Error::last_os_error()).context("another relay instance is running");
    }
    file.set_len(0).context("truncate relay instance lock")?;
    writeln!(file, "{}", std::process::id()).context("write relay instance pid")?;
    Ok(file)
}

/// Keep the KernelSU/Magisk module status (module.prop description) in sync
/// with the relay's real state. Best effort: failures are silently ignored
/// (e.g. module dir absent when running from a manual copy).
fn update_module_status(status: &str) {
    let Ok(contents) = std::fs::read_to_string(MODULE_PROP) else {
        return;
    };
    let mut out = String::new();
    let mut changed = false;
    for line in contents.lines() {
        if line.starts_with("description=") {
            out.push_str("description=");
            out.push_str(status);
            out.push('\n');
            changed = true;
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    if changed {
        let _ = std::fs::write(MODULE_PROP, out);
    }
}

#[derive(Clone, Debug)]
struct RelayConfig {
    server: String,
    device_id: String,
    machine_id: String,
    token: String,
    soter_enabled: bool,
    soter_allow_mutation: bool,
    soter_probe: Option<ommegaclient_b::caps::SignProbeTarget>,
    wakelock: bool,
    /// Outgoing interface policy: auto | none | always | <ifname>.
    bind_iface: String,
    /// Server certificate policy from `OMMEGA_RELAY_TLS_PIN_SHA256` /
    /// `OMMEGA_RELAY_TLS_INSECURE`.
    tls: TlsPolicy,
    /// Opt-in PR #41 compatibility: append `DECRYPT` to RSA-OAEP `WRAP_KEY` generation.
    wrap_key_decrypt_fallback: bool,
}

impl RelayConfig {
    fn validate(&self) -> Result<()> {
        if self.server.is_empty() {
            return Err(anyhow!("OMMEGA_RELAY_SERVER is empty"));
        }
        if self.device_id.is_empty() {
            return Err(anyhow!("OMMEGA_RELAY_DEVICE_ID is empty"));
        }
        if self.token.is_empty() {
            return Err(anyhow!("OMMEGA_RELAY_TOKEN is empty"));
        }
        Ok(())
    }
}

/// The server rejects polls without a `machine_id`; when none is configured,
/// identify this machine by its kernel boot id (read-only, unique per boot).
fn default_machine_id() -> String {
    std::fs::read_to_string("/proc/sys/kernel/random/boot_id")
        .map(|id| id.trim().to_string())
        .ok()
        .filter(|id| !id.is_empty())
        .map(|id| format!("boot-{id}"))
        .unwrap_or_else(|| format!("pid-{}", std::process::id()))
}

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|s| !s.trim().is_empty())
}

/// File mtime (seconds) if present, else None.
fn file_mtime(path: &str) -> Option<u64> {
    let md = std::fs::metadata(path).ok()?;
    md.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
}

fn parse_bool(v: &str) -> bool {
    matches!(
        v.trim().to_ascii_lowercase().as_str(),
        "1" | "true" | "yes" | "on"
    )
}

fn parse_soter_probe(
    uid: Option<&str>,
    alias: Option<&str>,
) -> Option<ommegaclient_b::caps::SignProbeTarget> {
    let (uid, alias) = (uid?, alias?.trim());
    if alias.is_empty() {
        return None;
    }
    match uid.trim().parse::<i32>() {
        Ok(uid) if uid >= 0 => Some(ommegaclient_b::caps::SignProbeTarget {
            uid,
            alias: alias.to_string(),
        }),
        _ => {
            log::warn!("invalid SOTER probe UID; ignoring probe target");
            None
        }
    }
}

/// Load config from `/data/adb/ommega/relay.conf` (KEY=VALUE lines).
fn load_config_from_file() -> Result<RelayConfig> {
    let raw = std::fs::read_to_string(CONF_PATH).with_context(|| format!("read {CONF_PATH}"))?;
    let mut m: std::collections::HashMap<&str, String> = std::collections::HashMap::new();
    for line in raw.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let k = k.trim();
            let v = v.trim().to_string();
            if !k.is_empty() {
                m.insert(k, v);
            }
        }
    }
    let server = m
        .get("OMMEGA_RELAY_SERVER")
        .cloned()
        .context("OMMEGA_RELAY_SERVER missing in relay.conf")?;
    let device_id = m
        .get("OMMEGA_RELAY_DEVICE_ID")
        .cloned()
        .context("OMMEGA_RELAY_DEVICE_ID missing in relay.conf")?;
    let token = m
        .get("OMMEGA_RELAY_TOKEN")
        .cloned()
        .context("OMMEGA_RELAY_TOKEN missing in relay.conf")?;
    let machine_id = m
        .get("OMMEGA_RELAY_MACHINE_ID")
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(default_machine_id);
    let soter_enabled = m
        .get("OMMEGA_RELAY_SOTER_ENABLED")
        .is_some_and(|v| parse_bool(v));
    let soter_allow_mutation = m
        .get("OMMEGA_RELAY_SOTER_MUTATION")
        .is_some_and(|v| parse_bool(v));
    let soter_probe = parse_soter_probe(
        m.get("OMMEGA_RELAY_SOTER_PROBE_UID").map(String::as_str),
        m.get("OMMEGA_RELAY_SOTER_PROBE_ALIAS").map(String::as_str),
    );
    let server = server.trim_end_matches('/').to_string();
    Ok(RelayConfig {
        server,
        device_id,
        machine_id,
        token,
        soter_enabled,
        soter_allow_mutation,
        soter_probe,
        wakelock: m
            .get("OMMEGA_RELAY_WAKELOCK")
            .map(|v| parse_bool(v))
            .unwrap_or(true),
        bind_iface: m
            .get("OMMEGA_RELAY_BIND_IFACE")
            .cloned()
            .unwrap_or_else(|| "auto".to_string()),
        tls: tls_policy(
            m.get("OMMEGA_RELAY_TLS_PIN_SHA256").map(String::as_str),
            m.get("OMMEGA_RELAY_TLS_INSECURE").map(String::as_str),
        )?,
        wrap_key_decrypt_fallback: m
            .get("OMMEGA_RELAY_WRAP_KEY_DECRYPT_FALLBACK")
            .is_some_and(|v| parse_bool(v)),
    })
}

fn tls_policy(pins: Option<&str>, insecure: Option<&str>) -> Result<TlsPolicy> {
    TlsPolicy::from_settings(pins.unwrap_or_default(), insecure.is_some_and(parse_bool))
        .context(InvalidTlsConfig)
}

/// Marks a relay.conf whose TLS settings are present but invalid, so loading
/// fails instead of falling back to the startup environment's TLS policy.
#[derive(Debug)]
struct InvalidTlsConfig;

impl std::fmt::Display for InvalidTlsConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("invalid OMMEGA_RELAY_TLS_PIN_SHA256")
    }
}

fn parse_log_level(v: &str) -> Option<log::LevelFilter> {
    Some(match v.trim().to_ascii_lowercase().as_str() {
        "off" => log::LevelFilter::Off,
        "error" => log::LevelFilter::Error,
        "warn" | "warning" => log::LevelFilter::Warn,
        "info" => log::LevelFilter::Info,
        "debug" => log::LevelFilter::Debug,
        "trace" => log::LevelFilter::Trace,
        _ => return None,
    })
}

/// Extract the `OMMEGA_RELAY_LOG_*` and `OMMEGA_RELAY_LOGCAT_*` keys from raw
/// relay.conf content. Absent keys fall back to the defaults (file log on
/// debug, logcat on info) so an existing relay.conf without them keeps its
/// previous behaviour.
fn parse_log_config(raw: &str) -> (bool, log::LevelFilter, bool, log::LevelFilter) {
    let mut file_enabled = true;
    let mut file_level = log::LevelFilter::Debug;
    let mut logcat_enabled = true;
    let mut logcat_level = log::LevelFilter::Info;
    for line in raw.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let k = k.trim();
            let v = v.trim();
            if k == "OMMEGA_RELAY_LOG_ENABLED" {
                file_enabled = v.eq_ignore_ascii_case("true") || v == "1";
            } else if k == "OMMEGA_RELAY_LOG_LEVEL" {
                if let Some(lv) = parse_log_level(v) {
                    file_level = lv;
                }
            } else if k == "OMMEGA_RELAY_LOGCAT_ENABLED" {
                logcat_enabled = v.eq_ignore_ascii_case("true") || v == "1";
            } else if k == "OMMEGA_RELAY_LOGCAT_LEVEL" {
                if let Some(lv) = parse_log_level(v) {
                    logcat_level = lv;
                }
            }
        }
    }
    (file_enabled, file_level, logcat_enabled, logcat_level)
}

/// Read the logging switches *before* the full RelayConfig is loaded/validated,
/// so a broken relay.conf still honours its log settings while reporting the
/// error. Order: relay.conf -> environment -> defaults (file log on debug,
/// logcat on info).
fn preload_log_config() -> (bool, log::LevelFilter, bool, log::LevelFilter) {
    if let Ok(raw) = std::fs::read_to_string(CONF_PATH) {
        return parse_log_config(&raw);
    }
    let file_enabled = env("OMMEGA_RELAY_LOG_ENABLED")
        .map(|v| v.eq_ignore_ascii_case("true") || v == "1")
        .unwrap_or(true);
    let file_level = env("OMMEGA_RELAY_LOG_LEVEL")
        .and_then(|v| parse_log_level(&v))
        .unwrap_or(log::LevelFilter::Debug);
    let logcat_enabled = env("OMMEGA_RELAY_LOGCAT_ENABLED")
        .map(|v| v.eq_ignore_ascii_case("true") || v == "1")
        .unwrap_or(true);
    let logcat_level = env("OMMEGA_RELAY_LOGCAT_LEVEL")
        .and_then(|v| parse_log_level(&v))
        .unwrap_or(log::LevelFilter::Info);
    (file_enabled, file_level, logcat_enabled, logcat_level)
}

/// Prefer the config file; fall back to environment variables (the wrapper may
/// supply them directly). Returns the chosen source for logging.
fn load_config() -> Result<(RelayConfig, &'static str)> {
    match load_config_from_file() {
        Ok(cfg) => {
            cfg.validate()?;
            return Ok((cfg, "file"));
        }
        Err(e) if e.downcast_ref::<InvalidTlsConfig>().is_some() => return Err(e),
        Err(_) => {}
    }
    let server = env("OMMEGA_RELAY_SERVER")
        .context("OMMEGA_RELAY_SERVER not set and relay.conf unreadable")?;
    let device_id = env("OMMEGA_RELAY_DEVICE_ID")
        .context("OMMEGA_RELAY_DEVICE_ID not set and relay.conf unreadable")?;
    let token = env("OMMEGA_RELAY_TOKEN")
        .context("OMMEGA_RELAY_TOKEN not set and relay.conf unreadable")?;
    let machine_id = env("OMMEGA_RELAY_MACHINE_ID")
        .map(|v| v.trim().to_string())
        .unwrap_or_else(default_machine_id);
    let soter_enabled = env("OMMEGA_RELAY_SOTER_ENABLED").is_some_and(|v| parse_bool(&v));
    let soter_allow_mutation = env("OMMEGA_RELAY_SOTER_MUTATION").is_some_and(|v| parse_bool(&v));
    let probe_uid = env("OMMEGA_RELAY_SOTER_PROBE_UID");
    let probe_alias = env("OMMEGA_RELAY_SOTER_PROBE_ALIAS");
    let soter_probe = parse_soter_probe(probe_uid.as_deref(), probe_alias.as_deref());
    let server = server.trim_end_matches('/').to_string();
    let cfg = RelayConfig {
        server,
        device_id,
        machine_id,
        token,
        soter_enabled,
        soter_allow_mutation,
        soter_probe,
        wakelock: env("OMMEGA_RELAY_WAKELOCK")
            .map(|v| parse_bool(&v))
            .unwrap_or(true),
        bind_iface: env("OMMEGA_RELAY_BIND_IFACE").unwrap_or_else(|| "auto".to_string()),
        tls: tls_policy(
            env("OMMEGA_RELAY_TLS_PIN_SHA256").as_deref(),
            env("OMMEGA_RELAY_TLS_INSECURE").as_deref(),
        )?,
        wrap_key_decrypt_fallback: env("OMMEGA_RELAY_WRAP_KEY_DECRYPT_FALLBACK")
            .is_some_and(|v| parse_bool(&v)),
    };
    cfg.validate()?;
    Ok((cfg, "env"))
}

// ---------------------------------------------------------------------------
// HTTP client (reqwest-based with rustls).
//
// Uses reqwest's blocking client with rustls TLS backend. The server
// certificate is verified against the Web PKI roots, or against the
// `OMMEGA_RELAY_TLS_PIN_SHA256` SPKI pins for a self-signed relay; only an
// explicit `OMMEGA_RELAY_TLS_INSECURE=true` disables verification.
// reqwest provides built-in connection pooling, keep-alive, and chunked
// transfer encoding support.
//
// The client is rebuilt on config hot-reload so that a server URL or TLS
// policy change does not leave stale pooled connections behind.
// ---------------------------------------------------------------------------

/// Shared reqwest blocking client, keyed by the bound interface and TLS
/// policy it was built for. Wrapped in `RwLock<Option<...>>` so the config
/// watcher can drop it (forcing a rebuild) without blocking in-flight
/// requests (the old `Arc` stays alive until its last user drops it).
type SharedClient = (Option<String>, TlsPolicy, Arc<Client>);
static HTTP_CLIENT: RwLock<Option<SharedClient>> = RwLock::new(None);
/// Transport settings for the shared client. Set on startup and on reload.
#[derive(Clone)]
struct UplinkConfig {
    bind_iface: String,
    server: String,
    tls: TlsPolicy,
}
static UPLINK_CONFIG: RwLock<Option<UplinkConfig>> = RwLock::new(None);

fn set_uplink_config(cfg: &RelayConfig) {
    if let Ok(mut guard) = UPLINK_CONFIG.write() {
        *guard = Some(UplinkConfig {
            bind_iface: cfg.bind_iface.clone(),
            server: cfg.server.clone(),
            tls: cfg.tls.clone(),
        });
    }
}

/// The current transport settings. Fails instead of falling back to a
/// default TLS policy when the config is missing or its lock is poisoned.
fn uplink_config() -> Result<UplinkConfig> {
    UPLINK_CONFIG
        .read()
        .map_err(|_| anyhow!("uplink config lock poisoned"))?
        .clone()
        .context("uplink config not loaded")
}

fn build_http_client(iface: Option<&str>, tls: &TlsPolicy) -> Result<Client> {
    let mut builder = Client::builder()
        .connect_timeout(Duration::from_millis(CONNECT_TIMEOUT_MS))
        .timeout(Duration::from_millis(READ_TIMEOUT_MS));
    if let Some(name) = iface {
        builder = builder.interface(name);
    }
    tls.apply(builder)?.build().context("build reqwest client")
}

/// Returns the shared HTTP client, building it on first use.
fn get_http_client() -> Result<Arc<Client>> {
    let UplinkConfig {
        bind_iface,
        server,
        tls,
    } = uplink_config()?;
    let mut iface = ommegaclient_b::uplink::desired_iface(&bind_iface, &server);
    if let Some(name) = iface.as_deref() {
        if !std::path::Path::new(&format!("/sys/class/net/{name}")).exists() {
            log::warn!("selected uplink {name} disappeared; not binding this client");
            ommegaclient_b::uplink::invalidate_pick();
            iface = None;
        }
    }
    let matches =
        |cached: &SharedClient| cached.0.as_deref() == iface.as_deref() && cached.1 == tls;
    // Fast path: read lock, return if present.
    if let Ok(guard) = HTTP_CLIENT.read() {
        if let Some(cached) = guard.as_ref().filter(|c| matches(c)) {
            return Ok(cached.2.clone());
        }
    }
    // Slow path: write lock, build if still absent.
    let mut guard = HTTP_CLIENT
        .write()
        .map_err(|_| anyhow!("HTTP client lock poisoned"))?;
    if let Some(cached) = guard.as_ref().filter(|c| matches(c)) {
        return Ok(cached.2.clone());
    }
    if tls == TlsPolicy::Insecure {
        log::warn!("relay TLS verification disabled by OMMEGA_RELAY_TLS_INSECURE");
    }
    let client = Arc::new(build_http_client(iface.as_deref(), &tls)?);
    *guard = Some((iface, tls, client.clone()));
    Ok(client)
}

/// Drops the shared HTTP client so the next request rebuilds it.
/// Called from the config watcher when the server URL changes.
fn reset_http_client() {
    if let Ok(mut guard) = HTTP_CLIENT.write() {
        *guard = None;
        log::info!("HTTP client reset (connection pool cleared)");
    }
}

/// A completed HTTP exchange.
///
/// `retry_after` carries the server's own backoff hint, which the relay honours
/// instead of guessing; a throttled client that keeps retrying at a fixed
/// interval only deepens the throttle.
struct HttpResponse {
    status: u16,
    body: Vec<u8>,
    retry_after: Option<Duration>,
}

/// Parse a `Retry-After` header. Only the delta-seconds form is accepted; the
/// HTTP-date form is rare here and a bad parse must not become a zero wait.
fn parse_retry_after(headers: &reqwest::header::HeaderMap) -> Option<Duration> {
    let raw = headers.get(reqwest::header::RETRY_AFTER)?.to_str().ok()?;
    let secs: u64 = raw.trim().parse().ok()?;
    // Clamp: a hostile or broken value must not park the relay for hours.
    Some(Duration::from_secs(secs.clamp(1, 300)))
}

fn http_request_with_timeout(
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: Option<&[u8]>,
    timeout: Option<Duration>,
) -> Result<HttpResponse> {
    let client = get_http_client()?;
    let mut req = match method {
        "GET" => client.get(url),
        "POST" => client.post(url),
        "PUT" => client.put(url),
        "DELETE" => client.delete(url),
        other => client.request(
            reqwest::Method::from_bytes(other.as_bytes())
                .map_err(|_| anyhow!("invalid HTTP method: {other}"))?,
            url,
        ),
    };
    for (k, v) in headers {
        req = req.header(k, v);
    }
    if let Some(b) = body {
        req = req.body(b.to_vec());
    }
    if let Some(limit) = timeout {
        req = req.timeout(limit);
    }
    let t0 = std::time::Instant::now();
    let resp = match req.send() {
        Ok(resp) => resp,
        Err(error) => {
            // A failed connect may be a stale uplink choice. Drop the cached
            // pick and the pooled client so the next poll resolves again.
            ommegaclient_b::uplink::invalidate_pick();
            reset_http_client();
            return Err(error).with_context(|| format!("http {method} {url} failed"));
        }
    };
    let status = resp.status().as_u16();
    let retry_after = parse_retry_after(resp.headers());
    let bytes = resp
        .bytes()
        .with_context(|| format!("http {method} {url} read body failed"))?;
    let read_ms = t0.elapsed().as_millis();
    log::debug!(
        "http {} {} -> status={} {} bytes in {}ms, body_head: {:?}",
        method,
        url,
        status,
        bytes.len(),
        read_ms,
        String::from_utf8_lossy(&bytes[..bytes.len().min(120)])
    );
    Ok(HttpResponse {
        status,
        body: bytes.to_vec(),
        retry_after,
    })
}

fn http_request(
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: Option<&[u8]>,
) -> Result<HttpResponse> {
    http_request_with_timeout(method, url, headers, body, None)
}

// ---------------------------------------------------------------------------
// Relay protocol helpers.
// ---------------------------------------------------------------------------

/// How the poll loop should wait after a failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PollFailure {
    /// Network error, timeout, or a server-side 5xx: likely transient.
    Transient,
    /// The server rejected our credential (401/403). Retrying at speed only
    /// spends the failed-auth budget that then blocks the whole address.
    Rejected,
    /// The server asked us to slow down (429/503), with its own hint when given.
    Throttled(Option<Duration>),
}

struct PollError {
    error: anyhow::Error,
    failure: PollFailure,
}

impl PollError {
    fn transient(error: anyhow::Error) -> Self {
        Self {
            error,
            failure: PollFailure::Transient,
        }
    }
}

fn reported_caps(cfg: &RelayConfig) -> String {
    if cfg.soter_enabled {
        ommegaclient_b::caps::report(cfg.soter_probe.as_ref())
    } else {
        String::new()
    }
}

/// A task handed to B by the poll response. `start_within` is the remaining
/// budget before the server's start-execution deadline; old servers omit it.
struct PolledTask {
    task_id: String,
    task_type: String,
    payload: Value,
    start_within: Option<Duration>,
}

/// Parse a 200 poll body. A missing, null, or non-u64 `start_within_ms`
/// degrades to "no start deadline" instead of rejecting valid work.
fn parse_polled_task(body: &[u8]) -> Result<PolledTask> {
    let v: Value = serde_json::from_slice(body).with_context(|| "b/poll bad json")?;
    let task_id = v
        .get("task_id")
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow!("b/poll missing task_id"))?
        .to_string();
    let task_type = v
        .get("task_type")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let payload = v.get("payload").cloned().unwrap_or(Value::Null);
    let start_within = v
        .get("start_within_ms")
        .and_then(Value::as_u64)
        .map(Duration::from_millis);
    Ok(PolledTask {
        task_id,
        task_type,
        payload,
        start_within,
    })
}

fn poll_tasks(
    cfg: &RelayConfig,
    battery: &mut BatteryTelemetry,
) -> std::result::Result<Option<PolledTask>, PollError> {
    let caps = reported_caps(cfg);
    let mut url = format!(
        "{}/api/b/poll/?device_id={}&machine_id={}&timeout={}&caps={}&ver={}",
        cfg.server,
        cfg.device_id,
        cfg.machine_id,
        POLL_TIMEOUT_SEC,
        caps,
        env!("CARGO_PKG_VERSION")
    );
    battery.append_query(&mut url);
    let headers = vec![("X-Relay-Token".to_string(), cfg.token.clone())];
    let response = http_request_with_timeout("GET", &url, &headers, None, Some(POLL_WALL_LIMIT))
        .with_context(|| "b/poll failed")
        .map_err(PollError::transient)?;
    let HttpResponse {
        status,
        body,
        retry_after,
    } = response;
    log::debug!("b/poll status={status} body_len={}", body.len());
    match status {
        204 => Ok(None),
        200 => parse_polled_task(&body)
            .map(Some)
            .map_err(PollError::transient),
        other => Err(PollError {
            error: anyhow!("b/poll unexpected status {other}"),
            failure: poll_failure_for(other, retry_after),
        }),
    }
}

/// Classify a poll response status into a wait strategy.
fn poll_failure_for(status: u16, retry_after: Option<Duration>) -> PollFailure {
    match status {
        401 | 403 => PollFailure::Rejected,
        408 | 429 | 503 => PollFailure::Throttled(retry_after),
        _ => PollFailure::Transient,
    }
}

/// Next wait after a failed poll, given the failure kind and the current
/// transient/rejected backoff levels. Returns the wait and the updated levels.
fn next_poll_backoff(
    failure: PollFailure,
    transient_ms: u64,
    rejected_ms: u64,
) -> (Duration, u64, u64) {
    match failure {
        PollFailure::Transient => {
            let wait = transient_ms.clamp(POLL_BACKOFF_MIN_MS, POLL_BACKOFF_MAX_MS);
            (
                Duration::from_millis(wait),
                (wait * 2).min(POLL_BACKOFF_MAX_MS),
                rejected_ms,
            )
        }
        PollFailure::Rejected => {
            let wait = rejected_ms.clamp(AUTH_BACKOFF_MIN_MS, AUTH_BACKOFF_MAX_MS);
            (
                Duration::from_millis(wait),
                transient_ms,
                (wait * 2).min(AUTH_BACKOFF_MAX_MS),
            )
        }
        PollFailure::Throttled(hint) => {
            let wait = hint.unwrap_or(Duration::from_millis(THROTTLE_BACKOFF_MS));
            (wait, transient_ms, rejected_ms)
        }
    }
}

/// True when a result-upload status will not improve on retry.
///
/// 429 (rate limited) and 408 (request timeout) are excluded, and 5xx never
/// reaches here: the work is already done and the server is only asking us to
/// wait. Treating those as permanent threw away a finished TEE result, which
/// the A side then reported as an attestation failure even though nothing on
/// either device was actually wrong.
fn result_status_is_permanent(status: u16) -> bool {
    (400..500).contains(&status) && status != 429 && status != 408
}

/// What a finished result upload ended as. `Unknown` means a retry may have
/// been recorded before the server answered 404; the upload is done either
/// way, so it is not a failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UploadStatus {
    Delivered,
    Unknown,
}

/// Decide what a permanent rejection means for a retried upload. A 404 after
/// an earlier network error is `Unknown`: the first POST may have been
/// recorded and its task pruned before this attempt arrived. Any other
/// permanent status, including a 409 on a server that acknowledges identical
/// resends, means the result was genuinely rejected (`None`).
fn rejected_upload_status(status: u16, maybe_delivered: bool) -> Option<UploadStatus> {
    if status == 404 && maybe_delivered {
        Some(UploadStatus::Unknown)
    } else {
        None
    }
}

/// POST the task result to the server, retrying transient failures
/// (network errors, 5xx, and throttling) with exponential backoff so a task is
/// not lost to a single glitch. Permanent 4xx rejections (bad token, unknown
/// task) are not retried; a 404 after an earlier network error is reported
/// as `UploadStatus::Unknown` rather than a failure.
fn post_result(cfg: &RelayConfig, task_id: &str, result: &Value) -> Result<UploadStatus> {
    const MAX_ATTEMPTS: u32 = 6;
    let url = format!("{}/api/b/result/", cfg.server);
    let body = json!({
        "task_id": task_id,
        "result": result,
        "device_id": cfg.device_id,
    });
    let headers = vec![
        ("Content-Type".to_string(), "application/json".to_string()),
        ("X-Relay-Token".to_string(), cfg.token.clone()),
    ];
    let body = serde_json::to_vec(&body)?;
    let started = Instant::now();
    let mut last_err: Option<anyhow::Error> = None;
    // True once any attempt failed at the transport layer: that request may
    // have reached the server even though its reply never came back.
    let mut maybe_delivered = false;
    for attempt in 1..=MAX_ATTEMPTS {
        // The server's own `Retry-After`, when it sent one, wins over our
        // exponential guess.
        let retry_hint = match http_request("POST", &url, &headers, Some(&body)) {
            Ok(HttpResponse {
                status: 200, body, ..
            }) => {
                let duplicate = serde_json::from_slice::<Value>(&body)
                    .ok()
                    .and_then(|body| body.get("duplicate").and_then(Value::as_bool))
                    .unwrap_or(false);
                log::info!(
                    "event=relay_upload task={task_id} attempts={attempt} elapsed_us={} status=200{}",
                    started.elapsed().as_micros(),
                    if duplicate { " duplicate=true" } else { "" }
                );
                return Ok(UploadStatus::Delivered);
            }
            Ok(HttpResponse {
                status,
                retry_after,
                ..
            }) => {
                if result_status_is_permanent(status) {
                    if let Some(outcome) = rejected_upload_status(status, maybe_delivered) {
                        log::warn!(
                            "b/result task={task_id} HTTP {status} after a network error: \
                             an earlier attempt may have been delivered and pruned; \
                             outcome unknown"
                        );
                        log::info!(
                            "event=relay_upload task={task_id} attempts={attempt} \
                             elapsed_us={} status={status} outcome=unknown",
                            started.elapsed().as_micros()
                        );
                        return Ok(outcome);
                    }
                    log::warn!("b/result task={task_id} rejected: HTTP {status}");
                    return Err(anyhow!("b/result rejected with HTTP {status}"));
                }
                log::warn!(
                    "b/result task={task_id} HTTP {status} (attempt {attempt}/{MAX_ATTEMPTS})"
                );
                last_err = Some(anyhow!("b/result unexpected status {status}"));
                retry_after
            }
            Err(e) => {
                maybe_delivered = true;
                log::warn!(
                    "b/result task={task_id} network error: {e:#} (attempt {attempt}/{MAX_ATTEMPTS})"
                );
                last_err = Some(e);
                None
            }
        };
        if attempt < MAX_ATTEMPTS {
            let backoff = retry_hint.unwrap_or(Duration::from_secs(1 << (attempt - 1)));
            std::thread::sleep(backoff);
        }
    }
    Err(last_err.unwrap_or_else(|| anyhow!("b/result failed after {MAX_ATTEMPTS} attempts")))
}

// ---------------------------------------------------------------------------
// Task handlers.
// ---------------------------------------------------------------------------

fn b64_decode(v: &Value) -> Result<Vec<u8>> {
    let s = v
        .as_str()
        .ok_or_else(|| anyhow!("expected base64 string, got {v}"))?;
    base64::engine::general_purpose::STANDARD
        .decode(s.trim())
        .map_err(|e| anyhow!("bad base64: {e}"))
}

/// Attestation inputs pulled from a task payload:
/// `(attestation_application_id, challenge)`.
type AttestationContext = (Vec<u8>, Vec<u8>);

fn extract_attestation_context(payload: &Value) -> Result<AttestationContext> {
    // `attestation_application_id` may live at the top level or nested under
    // `device_attest_context` (the relay_server accepts both).
    let nested = payload.get("device_attest_context");
    let app_id = payload
        .get("attestation_application_id")
        .or_else(|| nested.and_then(|n| n.get("attestation_application_id")))
        .ok_or_else(|| anyhow!("payload missing attestation_application_id (tag 709)"))?;
    let challenge = payload
        .get("challenge")
        .ok_or_else(|| anyhow!("payload missing challenge"))?;

    let app_id_der = b64_decode(app_id).with_context(|| "decode attestation_application_id")?;
    let challenge = b64_decode(challenge).with_context(|| "decode challenge")?;
    Ok((app_id_der, challenge))
}

/// Parses the A-side requested key parameters from a task payload into a
/// [`tee_ops::KeySpec`]. Fields may live at the top level or nested under
/// `device_attest_context`; absent fields keep the KeySpec defaults (EC P-256,
/// SHA-256, etc.).
fn parse_key_spec(payload: &Value) -> Result<KeySpec> {
    let nested = payload.get("device_attest_context");
    let get =
        |k: &str| -> Option<&Value> { payload.get(k).or_else(|| nested.and_then(|n| n.get(k))) };
    let get_i64 = |k: &str| get(k).and_then(Value::as_i64);
    let get_arr = |k: &str| -> Vec<&Value> {
        get(k)
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .unwrap_or(&[])
            .iter()
            .collect()
    };

    // Algorithm family: prefer the explicit KeyMint `key_algorithm` int (raw
    // AIDL enum: 1 = RSA, 3 = EC); fall back to the top-level JCA `algorithm`
    // string. Reject unknown algorithms loudly instead of silently minting a
    // mismatched EC key.
    let algorithm = match get_i64("key_algorithm") {
        Some(1) => KeyAlgorithm::Rsa2048,
        Some(3) => KeyAlgorithm::EcP256,
        Some(other) => {
            return Err(anyhow!("unsupported key_algorithm: {other}"));
        }
        None => key_algorithm(payload),
    };

    let collect_enum = |vals: Vec<&Value>| -> Vec<i32> {
        vals.iter()
            .filter_map(|v| v.as_i64())
            .map(|n| n as i32)
            .collect()
    };
    let mgf_digest = parse_mgf_digest(get("mgf_digest"))?;

    Ok(KeySpec {
        attestation_key: parse_attestation_key(get("attestation_key"))?,
        algorithm,
        ec_curve: get_i64("ec_curve").and_then(|v| KmEcCurve::try_from(v as i32).ok()),
        key_size: get_i64("key_size").map(|v| v as u32),
        purposes: collect_enum(get_arr("purpose"))
            .iter()
            .filter_map(|&n| KmKeyPurpose::try_from(n).ok())
            .collect(),
        digests: collect_enum(get_arr("digest"))
            .iter()
            .filter_map(|&n| KmDigest::try_from(n).ok())
            .collect(),
        mgf_digest,
        paddings: collect_enum(get_arr("padding"))
            .iter()
            .filter_map(|&n| KmPadding::try_from(n).ok())
            .collect(),
        rsa_public_exponent: get_i64("rsa_public_exponent").map(|v| v as u64),
        cert_subject_der: get("certificate_subject")
            .map(|v| b64_decode(v).with_context(|| "decode certificate_subject"))
            .transpose()?,
        creation_datetime: get("creation_datetime_ms")
            .map(|value| {
                value
                    .as_i64()
                    .filter(|ms| *ms >= 0)
                    .map(|ms| DateTime { ms_since_epoch: ms })
                    .ok_or_else(|| {
                        keymint_error(
                            KmErrorCode::InvalidArgument,
                            "creation_datetime_ms must be non-negative i64 milliseconds",
                        )
                    })
            })
            .transpose()?,
        cert_not_before: get_i64("certificate_not_before_ms")
            .map(|ms| DateTime { ms_since_epoch: ms }),
        cert_not_after: get_i64("certificate_not_after_ms")
            .map(|ms| DateTime { ms_since_epoch: ms }),
        // `certificate_serial` (A-side CERTIFICATE_SERIAL tag) is optional;
        // when present the real TEE mints the leaf with that serial instead of
        // a random 16-byte value.
        cert_serial: get("certificate_serial")
            .map(|v| b64_decode(v).with_context(|| "decode certificate_serial"))
            .transpose()?,
        device_properties: parse_device_properties(get("device_properties"))?,
        usage_count_limit: match get("usage_count_limit") {
            None => None,
            Some(value) => {
                let raw = value
                    .as_u64()
                    .and_then(|v| u32::try_from(v).ok())
                    .filter(|v| *v >= 1)
                    .ok_or_else(|| {
                        keymint_error(
                            KmErrorCode::InvalidArgument,
                            format!("usage_count_limit must be an integer >= 1, got {value}"),
                        )
                    })?;
                Some(raw)
            }
        },
        wrap_key_decrypt_fallback: false,
        // User-authentication / authorization-list entries forwarded by the
        // A-side as `[tag, value]` pairs (502 USER_SECURE_ID, 503
        // NO_AUTH_REQUIRED, 504 USER_AUTH_TYPE, 505 AUTH_TIMEOUT, 506
        // ALLOW_WHILE_ON_BODY, 507 TRUSTED_USER_PRESENCE_REQUIRED, 508
        // TRUSTED_CONFIRMATION_REQUIRED, 509 UNLOCKED_DEVICE_REQUIRED). They are
        // Authentication is enforced by A. B keeps NO_AUTH_REQUIRED because
        // it cannot validate A's token, and forwards tag 509 independently.
        user_auth: {
            let mut tags = Vec::new();
            for pair in get("user_auth")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let Some(pair) = pair.as_array() else {
                    continue;
                };
                let Some(tag) = pair.first().and_then(Value::as_i64) else {
                    continue;
                };
                let Ok(tag) = u32::try_from(tag) else {
                    continue;
                };
                if !(502..=509).contains(&tag) || tags.iter().any(|(t, _)| *t == tag) {
                    continue;
                }
                let value = pair.get(1).and_then(Value::as_i64).unwrap_or(1);
                tags.push((tag, value));
            }
            if tags.iter().any(|(tag, _)| *tag != 503) {
                tags.retain(|(tag, _)| *tag != 503);
            }
            tags
        },
    })
}

/// Decode only the five public attestation IDs; malformed requests must fail
/// before a hardware lookup instead of silently losing a requested property.
fn parse_device_properties(value: Option<&Value>) -> Result<Vec<kmr_wire::keymint::KeyParam>> {
    use kmr_wire::keymint::KeyParam;

    let invalid = || keymint_error(KmErrorCode::InvalidArgument, "invalid device_properties");
    let Some(value) = value else {
        return Ok(Vec::new());
    };
    let entries = value.as_array().ok_or_else(invalid)?;
    let mut properties = Vec::new();
    for entry in entries {
        let pair = entry
            .as_array()
            .filter(|pair| pair.len() == 2)
            .ok_or_else(invalid)?;
        let tag = pair[0].as_u64().ok_or_else(invalid)?;
        let bytes = b64_decode(&pair[1]).map_err(|_| invalid())?;
        let property = match tag {
            710 => KeyParam::AttestationIdBrand(bytes),
            711 => KeyParam::AttestationIdDevice(bytes),
            712 => KeyParam::AttestationIdProduct(bytes),
            716 => KeyParam::AttestationIdManufacturer(bytes),
            717 => KeyParam::AttestationIdModel(bytes),
            _ => return Err(invalid()),
        };
        if properties
            .iter()
            .any(|existing: &KeyParam| existing.tag() == property.tag())
        {
            return Err(invalid());
        }
        properties.push(property);
    }
    Ok(properties)
}

fn parse_attestation_key(value: Option<&Value>) -> Result<Option<AttestationKeyRef>> {
    let Some(value) = value else { return Ok(None) };
    let invalid = || {
        keymint_error(
            KmErrorCode::InvalidArgument,
            "invalid attestation_key reference",
        )
    };
    let alias = value
        .get("alias")
        .and_then(Value::as_str)
        .filter(|alias| !alias.is_empty())
        .ok_or_else(invalid)?;
    let subject = value.get("issuer_subject_name").ok_or_else(invalid)?;
    let issuer_subject_name = b64_decode(subject).map_err(|_| invalid())?;
    if issuer_subject_name.is_empty() {
        return Err(invalid());
    }
    Ok(Some(AttestationKeyRef {
        alias: alias.to_string(),
        issuer_subject_name,
    }))
}

fn parse_mgf_digest(value: Option<&Value>) -> Result<Option<KmDigest>> {
    let Some(value) = value else {
        return Ok(None);
    };
    let raw = value
        .as_i64()
        .and_then(|raw| i32::try_from(raw).ok())
        .ok_or_else(|| {
            keymint_error(
                KmErrorCode::UnsupportedMgfDigest,
                format!("invalid mgf_digest value: {value}"),
            )
        })?;
    let digest = KmDigest::try_from(raw).map_err(|_| {
        keymint_error(
            KmErrorCode::UnsupportedMgfDigest,
            format!("unsupported mgf_digest value: {raw}"),
        )
    })?;
    if digest == KmDigest::None {
        return Err(keymint_error(
            KmErrorCode::UnsupportedMgfDigest,
            "OAEP MGF digest cannot be NONE",
        ));
    }
    Ok(Some(digest))
}

fn b64(v: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(v)
}

fn cert_chain_json(chain: &[Vec<u8>]) -> Vec<Value> {
    chain.iter().map(|der| Value::String(b64(der))).collect()
}

/// Logs every certificate in a chain: index, DER length and the parsed
/// subject/issuer when x509_cert can decode it (helps debugging what the real
/// TEE actually minted vs what the server expects).
fn log_cert_chain(tag: &str, chain: &[Vec<u8>]) {
    if chain.is_empty() {
        log::info!("cert_chain[{tag}]: EMPTY");
        return;
    }
    if !log::log_enabled!(log::Level::Debug) {
        return;
    }
    let mut lines = Vec::new();
    for (i, der) in chain.iter().enumerate() {
        let parsed = x509_cert::Certificate::from_der(der).ok().map(|c| {
            let tbs = c.tbs_certificate();
            format!("subject={} issuer={}", tbs.subject(), tbs.issuer())
        });
        match parsed {
            Some(info) => lines.push(format!("#{i} {}B {info}", der.len())),
            None => lines.push(format!("#{i} {}B (unparsable)", der.len())),
        }
    }
    log::debug!(
        "cert_chain[{tag}]: {} certs :: {}",
        chain.len(),
        lines.join(" | ")
    );
}

/// Picks a signing key algorithm from the payload (defaults to EC P-256).
fn key_algorithm(payload: &Value) -> KeyAlgorithm {
    let algo = payload
        .get("algorithm")
        .and_then(Value::as_str)
        .unwrap_or("");
    let up = algo.to_uppercase();
    if up.contains("RSA") {
        KeyAlgorithm::Rsa2048
    } else {
        KeyAlgorithm::EcP256
    }
}

fn alias_of(payload: &Value, default: &str) -> String {
    payload
        .get("alias")
        .and_then(Value::as_str)
        .unwrap_or(default)
        .to_string()
}

/// Native version expectations are opt-in and must remain distinct from the
/// legacy path. Parse all four u32 values before consulting any local state.
fn parse_attestation_version_request(payload: &Value) -> Result<Option<([u32; 4], String)>> {
    for field in [
        "version_policy",
        "expected_version_tags",
        "expected_version_revision",
    ] {
        if payload.get(field).is_some() {
            return Err(keymint_error(
                KmErrorCode::InvalidArgument,
                format!("{field} must be inside device_attest_context"),
            ));
        }
    }
    let context = payload.get("device_attest_context");
    let get = |field: &str| context.and_then(|context| context.get(field));
    let Some(policy) = get("version_policy") else {
        if get("expected_version_tags").is_some() || get("expected_version_revision").is_some() {
            return Err(keymint_error(
                KmErrorCode::InvalidArgument,
                "expected version fields require a-native-v1 version_policy",
            ));
        }
        return Ok(None);
    };
    if policy.as_str() != Some(NATIVE_VERSION_POLICY) {
        return Err(keymint_error(
            KmErrorCode::InvalidArgument,
            "unsupported version_policy",
        ));
    }
    let expected = get("expected_version_tags")
        .and_then(Value::as_object)
        .filter(|tags| tags.len() == VERSION_TAG_FIELDS.len())
        .ok_or_else(|| {
            keymint_error(
                KmErrorCode::InvalidArgument,
                "a-native-v1 requires all four expected_version_tags as u32 values",
            )
        })?;
    let mut tags = [0; 4];
    for (index, field) in VERSION_TAG_FIELDS.iter().enumerate() {
        tags[index] = expected
            .get(*field)
            .and_then(Value::as_u64)
            .and_then(|value| u32::try_from(value).ok())
            .ok_or_else(|| {
                keymint_error(
                    KmErrorCode::InvalidArgument,
                    format!("a-native-v1 requires expected_version_tags.{field} as u32"),
                )
            })?;
    }
    let revision = get("expected_version_revision")
        .and_then(Value::as_str)
        .filter(|revision| !revision.is_empty() && revision.len() <= 256)
        .ok_or_else(|| {
            keymint_error(
                KmErrorCode::InvalidArgument,
                "a-native-v1 requires a nonempty expected_version_revision string",
            )
        })?;
    // The established sample is from /default, not /strongbox. A TEE cache
    // must never be used to claim a native guarantee for another HAL service.
    if get("attestation_security_level").is_some_and(|level| level.as_i64() != Some(1)) {
        return Err(keymint_error(
            KmErrorCode::HardwareTypeUnavailable,
            "a-native-v1 version profile only covers the default TEE security level",
        ));
    }
    Ok(Some((tags, revision.to_string())))
}

/// The operation closure contains all task execution, including tee_start and
/// the first HAL call. Tests inject both closures and prove rejection runs none
/// of it. Missing/stale/mismatched native state never invokes a refresh probe.
fn with_attestation_version_gate<T>(
    payload: &Value,
    read_cache: impl FnOnce() -> Result<VersionSnapshot>,
    operation: impl FnOnce(Option<VersionSnapshot>) -> Result<T>,
) -> Result<T> {
    let snapshot = match parse_attestation_version_request(payload)? {
        Some((expected, revision)) => {
            let snapshot = read_cache()?;
            snapshot.validate_expected(&revision, &expected)?;
            Some(snapshot)
        }
        None => None,
    };
    operation(snapshot)
}

fn handle_generate_attest(cfg: &RelayConfig, _task_type: &str, payload: &Value) -> Result<Value> {
    let phase_start = Instant::now();
    with_attestation_version_gate(payload, tee_ops::cached_version_tags, |snapshot| {
        handle_generate_attest_validated(cfg, payload, phase_start, snapshot)
    })
}

fn handle_generate_attest_validated(
    cfg: &RelayConfig,
    payload: &Value,
    phase_start: Instant,
    version_snapshot: Option<VersionSnapshot>,
) -> Result<Value> {
    let (app_id_der, challenge) = extract_attestation_context(payload)?;
    check_app_id_der(&app_id_der).with_context(|| {
        "attestation_application_id is not a valid AttestationApplicationId DER"
    })?;
    let alias = alias_of(payload, "attest");
    let mut spec = parse_key_spec(payload)?;
    spec.wrap_key_decrypt_fallback = cfg.wrap_key_decrypt_fallback;
    // Preserve the requested purposes, including ATTEST_KEY. A HAL rejection
    // is authoritative; substituting SIGN would return an ordinary end-entity
    // certificate that cannot issue a child certificate.

    // The A-side forwards the requesting security level (1 = TEE, 2 = StrongBox)
    // in `device_attest_context.attestation_security_level`. A StrongBox request
    // is served by this B-side device's real `/strongbox` HAL when one exists;
    // otherwise we return an explicit error so the A-side falls back to its own
    // local software keybox (never silently mislabelling a TEE chain as StrongBox).
    let security_level = payload
        .get("device_attest_context")
        .and_then(|c| c.get("attestation_security_level"))
        .and_then(Value::as_i64)
        .unwrap_or(1);
    let parse_us = phase_start.elapsed().as_micros();

    let tee_start = Instant::now();
    let session = if security_level == 2 {
        match tee_ops::generate_attest_key_on(
            SYSTEM_KEYMINT_STRONGBOX,
            &alias,
            &challenge,
            &app_id_der,
            &spec,
        ) {
            Ok(session) => session,
            Err(e) => {
                let err_str = format!("{e:#}");
                // Distinguish the root cause so operators can tell apart:
                //   - HAL not present (binder connect failed)
                //   - HAL present but attestation keys not provisioned (-74)
                //   - HAL present but hardware unavailable (-68)
                //   - Parameter/version incompatibility (other KeyMint errors)
                // AOSP keystore2 does not retry on -74 (it is a hard
                // failure that propagates to the caller); the three-tier
                // server fallback then handles recovery without ever
                // mislabelling a TEE chain as StrongBox.
                let reason = if err_str.contains("[km_error=-74]") {
                    "HAL exists but attestation keys not provisioned (factory provisioning issue)"
                } else if err_str.contains("[km_error=-68]") {
                    "HAL exists but hardware type unavailable"
                } else if err_str.contains("[km_error=") {
                    "HAL rejected key generation (possible parameter/version mismatch)"
                } else if err_str.contains("connect")
                    || err_str.contains("NameNotFound")
                    || err_str.contains("not found")
                {
                    "StrongBox HAL service not present on this device"
                } else {
                    "strongbox generateKey failed"
                };
                log::warn!("B-side StrongBox unavailable ({reason}): {err_str}");
                let mut result = ommegaclient_b::keymaster::relay_tee::relay_error_result(&e);
                result["error"] = json!(format!("strongbox not supported: {reason}"));
                return Ok(result);
            }
        }
    } else {
        tee_ops::generate_attest_key(&alias, &challenge, &app_id_der, &spec)?
    };
    let tee_us = tee_start.elapsed().as_micros();
    let profile_start = Instant::now();
    let profile = tee_ops::identity_profile()?;
    if session.km_version != profile.hardware_version {
        anyhow::bail!(
            "KeyMint identity changed while minting: profile hardware={} session hardware={}",
            profile.hardware_version,
            session.km_version
        );
    }

    // No profile initialization here, including for legacy clients. For native
    // requests, do not label a result native if invalidation occurred in flight.
    let (version_policy, version_revision, version_tags) = match version_snapshot {
        Some(before) => {
            let after = tee_ops::cached_version_tags()?;
            if before.revision != after.revision {
                return Err(keymint_error(
                    KmErrorCode::VersionMismatch,
                    "B version revision changed while minting",
                ));
            }
            (NATIVE_VERSION_POLICY, Some(after.revision), after.tags)
        }
        None => (
            "legacy",
            None,
            tee_ops::cached_version_tags()
                .map(|snapshot| snapshot.tags)
                .unwrap_or(Value::Null),
        ),
    };
    let profile_us = profile_start.elapsed().as_micros();
    let encode_start = Instant::now();
    log_cert_chain("attest", &session.cert_chain);
    let result = json!({
        "alias": alias,
        "cert_chain": cert_chain_json(&session.cert_chain),
        "public_key": b64(&tee_ops::get_public_key(&alias)?),
        "remote_profile": {
            "version_tags": version_tags,
            "version_policy": version_policy,
            "version_revision": version_revision,
            "interface_version": profile.interface_version,
            "interface_hash": profile.interface_hash,
            "profile_version": profile.profile_version,
            "hardware_version": session.km_version,
            "security_level": security_level,
            "keymint_name": profile.keymint_name,
            "keymint_author": profile.keymint_author,
            "has_strongbox": profile.has_strongbox,
        },
    });
    let encode_us = encode_start.elapsed().as_micros();
    log::info!(
        "event=attest_phase parse_us={parse_us} tee_us={tee_us} profile_us={profile_us} encode_us={encode_us} total_us={}",
        phase_start.elapsed().as_micros()
    );
    Ok(result)
}

fn handle_profile(_task_type: &str, _payload: &Value) -> Result<Value> {
    let profile = tee_ops::identity_profile()?;
    let version = tee_ops::version_tags()?;
    Ok(json!({
        "version_tags": version.tags,
        "version_policy": NATIVE_VERSION_POLICY,
        "version_revision": version.revision,
        "interface_version": profile.interface_version,
        "interface_hash": profile.interface_hash,
        "profile_version": profile.profile_version,
        "hardware_version": profile.hardware_version,
        "security_level": profile.security_level,
        "keymint_name": profile.keymint_name,
        "keymint_author": profile.keymint_author,
        "has_strongbox": profile.has_strongbox,
        "app_identity": kmr_common::cpu_mask::Profile::read_device(),
    }))
}

fn handle_sign(_task_type: &str, payload: &Value) -> Result<Value> {
    let alias = alias_of(payload, "attest");
    let algorithm = payload
        .get("algorithm")
        .and_then(Value::as_str)
        .unwrap_or("SHA256withECDSA")
        .to_string();
    let data = b64_decode(
        payload
            .get("data")
            .ok_or_else(|| anyhow!("payload missing data"))?,
    )?;
    let sig = tee_ops::sign(&alias, &data, &algorithm)?;
    Ok(json!({
        "alias": alias,
        "algorithm": algorithm,
        "data": b64(&sig),
    }))
}

fn handle_decrypt(_task_type: &str, payload: &Value) -> Result<Value> {
    let alias = alias_of(payload, "attest");
    let algorithm = payload
        .get("algorithm")
        .and_then(Value::as_str)
        .unwrap_or("RSA/ECB/PKCS1Padding")
        .to_string();
    let data = b64_decode(
        payload
            .get("data")
            .ok_or_else(|| anyhow!("payload missing data"))?,
    )?;
    let plain = tee_ops::decrypt(&alias, &data, &algorithm)?;
    Ok(json!({
        "alias": alias,
        "algorithm": algorithm,
        "data": b64(&plain),
    }))
}

fn handle_agree(_task_type: &str, payload: &Value) -> Result<Value> {
    let alias = payload
        .get("alias")
        .and_then(Value::as_str)
        .filter(|alias| !alias.trim().is_empty())
        .ok_or_else(|| {
            keymint_error(KmErrorCode::InvalidArgument, "agreement requires an alias")
        })?;
    let encoded = payload
        .get("peer_public_key")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            keymint_error(
                KmErrorCode::InvalidArgument,
                "agreement requires base64 peer_public_key",
            )
        })?;
    if encoded.len() > 220 {
        return Err(keymint_error(
            KmErrorCode::InvalidInputLength,
            "peer_public_key exceeds the maximum DER SubjectPublicKeyInfo size",
        ));
    }
    let peer_public_key = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .map_err(|_| {
            keymint_error(
                KmErrorCode::InvalidArgument,
                "invalid peer_public_key base64",
            )
        })?;
    let secret = tee_ops::agree_key(alias, &peer_public_key)?;
    Ok(json!({
        "alias": alias,
        "data": b64(&secret),
    }))
}

fn validate_alias_field<'a>(payload: &'a Value, field: &str) -> Result<&'a str> {
    payload
        .get(field)
        .and_then(Value::as_str)
        .filter(|alias| !alias.trim().is_empty() && alias.len() <= 128)
        .ok_or_else(|| {
            keymint_error(
                KmErrorCode::InvalidArgument,
                format!("{field} must be a non-empty string of at most 128 bytes"),
            )
        })
}

fn decode_b64_bounded(payload: &Value, field: &str, max_bytes: usize) -> Result<Vec<u8>> {
    let encoded = payload.get(field).and_then(Value::as_str).ok_or_else(|| {
        keymint_error(
            KmErrorCode::InvalidArgument,
            format!("{field} must be a base64 string"),
        )
    })?;
    let max_b64 = max_bytes.div_ceil(3) * 4 + 4;
    if encoded.len() > max_b64 {
        return Err(keymint_error(
            KmErrorCode::InvalidInputLength,
            format!("{field} exceeds maximum size of {max_bytes} bytes"),
        ));
    }
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .map_err(|_| {
            keymint_error(
                KmErrorCode::InvalidArgument,
                format!("invalid base64 for {field}"),
            )
        })?;
    if decoded.len() > max_bytes {
        return Err(keymint_error(
            KmErrorCode::InvalidInputLength,
            format!("{field} exceeds maximum size of {max_bytes} bytes"),
        ));
    }
    Ok(decoded)
}

fn handle_import_wrapped_key(_task_type: &str, payload: &Value) -> Result<Value> {
    use kmr_wire::AsCborValue as _;
    let wrapping_alias = validate_alias_field(payload, "wrapping_alias")?;
    let imported_alias = validate_alias_field(payload, "imported_alias")?;
    let wrapped_key_data = decode_b64_bounded(payload, "wrapped_key_data", 16 * 1024)?;
    let masking_key = decode_b64_bounded(payload, "masking_key", 32)?;
    if masking_key.len() != 32 {
        return Err(keymint_error(
            KmErrorCode::InvalidArgument,
            "masking_key must be exactly 32 bytes",
        ));
    }
    let params_cbor = decode_b64_bounded(payload, "unwrapping_params_cbor", 16 * 1024)?;
    let unwrapping_params =
        <Vec<kmr_wire::keymint::KeyParam> as kmr_wire::AsCborValue>::from_slice(&params_cbor)
            .map_err(|_| {
                keymint_error(
                    KmErrorCode::InvalidArgument,
                    "invalid unwrapping_params_cbor",
                )
            })?;
    let password_sid = payload
        .get("password_sid")
        .and_then(Value::as_i64)
        .unwrap_or(-1);
    let biometric_sid = payload
        .get("biometric_sid")
        .and_then(Value::as_i64)
        .unwrap_or(-1);
    let imported = tee_ops::import_wrapped_key(
        wrapping_alias,
        imported_alias,
        &wrapped_key_data,
        &masking_key,
        &unwrapping_params,
        password_sid,
        biometric_sid,
    )?;
    let key_characteristics_cbor = imported
        .key_characteristics
        .into_vec()
        .map_err(|e| anyhow!("encode imported key characteristics CBOR: {e:?}"))?;
    Ok(json!({
        "alias": imported.alias,
        "key_characteristics_cbor": b64(&key_characteristics_cbor),
        "cert_chain": cert_chain_json(&imported.cert_chain),
    }))
}

fn handle_symmetric(_task_type: &str, payload: &Value) -> Result<Value> {
    let alias = validate_alias_field(payload, "alias")?;
    let raw_purpose = payload
        .get("purpose")
        .and_then(Value::as_i64)
        .and_then(|v| i32::try_from(v).ok())
        .filter(|v| (0..=3).contains(v))
        .ok_or_else(|| {
            keymint_error(
                KmErrorCode::IncompatiblePurpose,
                "symmetric purpose must be 0..=3",
            )
        })?;
    let purpose =
        ommegaclient_b::android::hardware::security::keymint::KeyPurpose::KeyPurpose(raw_purpose);
    let params_cbor = decode_b64_bounded(payload, "params_cbor", 16 * 1024)?;
    let op_params =
        <Vec<kmr_wire::keymint::KeyParam> as kmr_wire::AsCborValue>::from_slice(&params_cbor)
            .map_err(|_| keymint_error(KmErrorCode::InvalidArgument, "invalid params_cbor"))?;
    let data = decode_b64_bounded(payload, "data", 1 << 20)?;
    let aad = match payload.get("aad") {
        None | Some(Value::Null) => None,
        Some(_) => Some(decode_b64_bounded(payload, "aad", 64 * 1024)?),
    };
    let signature = match payload.get("signature") {
        None | Some(Value::Null) => None,
        Some(_) => Some(decode_b64_bounded(payload, "signature", 128)?),
    };
    let out = tee_ops::symmetric_op(
        alias,
        purpose,
        &op_params,
        aad.as_deref(),
        &data,
        signature.as_deref(),
    )?;
    Ok(json!({
        "alias": alias,
        "data": b64(&out),
    }))
}

/// A-side deleted a remote key: drop the persisted session for `alias`.
/// Idempotent (a missing alias reports `deleted: false`) and deliberately
/// makes no KeyMint/HAL/TEE call — deleting the persisted keyblob is what
/// makes the key unreachable for later operations.
fn handle_delete(_task_type: &str, payload: &Value) -> Result<Value> {
    let alias = payload
        .get("alias")
        .and_then(Value::as_str)
        .filter(|alias| !alias.trim().is_empty() && alias.len() <= 128)
        .ok_or_else(|| {
            keymint_error(
                KmErrorCode::InvalidArgument,
                "delete requires a non-empty alias of at most 128 bytes",
            )
        })?;
    let existed = tee_ops::delete_session(alias)?;
    Ok(json!({
        "deleted": existed,
        "alias": alias,
    }))
}

/// Whether the server's start-execution deadline has already passed. Work
/// claimed this late can no longer return a result in time and must not
/// enter the TEE at all.
fn start_deadline_passed(start_by: Option<Instant>, now: Instant) -> bool {
    start_by.is_some_and(|deadline| now >= deadline)
}

/// Upload a finished result and emit the per-task completion log, shared by
/// the detached uploader thread and the inline fallback path.
fn upload_result_and_log(
    cfg: &RelayConfig,
    task_id: &str,
    task_type: &str,
    result: &Value,
    outcome: &str,
    dispatch_us: u128,
    execute_us: u128,
) -> Result<()> {
    let upload_started = Instant::now();
    let posted = post_result(cfg, task_id, result);
    // `unknown`: a retry may have been delivered before the server replied
    // 404; neither confirmed nor failed.
    let upload_ok = match posted {
        Ok(UploadStatus::Delivered) => "true",
        Ok(UploadStatus::Unknown) => "unknown",
        Err(_) => "false",
    };
    log::info!(
        "event=relay_task task={task_id} type={task_type} outcome={outcome} \
         dispatch_us={dispatch_us} execute_us={execute_us} upload_us={} upload_ok={upload_ok}",
        upload_started.elapsed().as_micros(),
    );
    posted.map(|_| ())
}

/// Hand a finished result to a detached uploader thread so `post_result`
/// retries never stall the single TEE worker while the poll loop is holding
/// the next claimed task. Falls back to an inline upload if the spawn fails.
fn spawn_result_upload(
    cfg: RelayConfig,
    task_id: String,
    task_type: String,
    result: Value,
    outcome: &'static str,
    dispatch_us: u128,
    execute_us: u128,
) -> Result<()> {
    // Thread names are capped at 15 bytes; keep a short task-id prefix.
    let name = format!("upload-{}", task_id.chars().take(8).collect::<String>());
    let spawned = {
        let (cfg, task_id, task_type, result) = (
            cfg.clone(),
            task_id.clone(),
            task_type.clone(),
            result.clone(),
        );
        thread::Builder::new().name(name).spawn(move || {
            if let Err(e) = upload_result_and_log(
                &cfg,
                &task_id,
                &task_type,
                &result,
                outcome,
                dispatch_us,
                execute_us,
            ) {
                log::error!("result upload task={task_id} failed: {e:#}");
            }
        })
    };
    match spawned {
        Ok(_) => Ok(()),
        Err(e) => {
            log::warn!("result upload thread spawn failed: {e:#}; uploading inline");
            upload_result_and_log(
                &cfg,
                &task_id,
                &task_type,
                &result,
                outcome,
                dispatch_us,
                execute_us,
            )
        }
    }
}

fn handle_task(work: TeeWork) -> Result<()> {
    let TeeWork {
        cfg,
        task_id,
        task_type,
        payload,
        received_at,
        start_by,
    } = work;
    let dispatch_us = received_at.elapsed().as_micros();
    let handler: fn(&RelayConfig, &str, &Value) -> Result<Value> = match task_type.as_str() {
        "profile" => |_cfg, task_type, payload| handle_profile(task_type, payload),
        "attest" => |cfg, task_type, payload| handle_generate_attest(cfg, task_type, payload),
        "sign" => |_cfg, task_type, payload| handle_sign(task_type, payload),
        "decrypt" => |_cfg, task_type, payload| handle_decrypt(task_type, payload),
        "agree" => |_cfg, task_type, payload| handle_agree(task_type, payload),
        "import_wrapped_key" => {
            |_cfg, task_type, payload| handle_import_wrapped_key(task_type, payload)
        }
        "symmetric" => |_cfg, task_type, payload| handle_symmetric(task_type, payload),
        "delete" => |_cfg, task_type, payload| handle_delete(task_type, payload),
        "soter" => |cfg, _task_type, payload| {
            if !cfg.soter_enabled {
                return Err(anyhow!("B-side SOTER forwarding is disabled"));
            }
            ommegaclient_b::soter::handle(payload, cfg.soter_allow_mutation)
        },
        other => {
            log::warn!("task {task_id} type={other} not supported, reporting failure");
            post_result(
                &cfg,
                &task_id,
                &json!({ "error": format!("unsupported task type: {other}") }),
            )?;
            return Ok(());
        }
    };

    // A task already past its start deadline cannot return a result in time;
    // report the expiry without entering the TEE.
    if start_deadline_passed(start_by, Instant::now()) {
        log::warn!(
            "event=relay_task_expired task={task_id} type={task_type} \
             held_us={dispatch_us} reason=start deadline passed before execution"
        );
        post_result(
            &cfg,
            &task_id,
            &json!({"error": "task expired on B before execution: start deadline passed"}),
        )?;
        return Ok(());
    }

    let start = std::time::Instant::now();
    log::info!("processing task {task_id} type={task_type}");
    let result = match handler(&cfg, &task_type, &payload) {
        Ok(v) => v,
        Err(e) => {
            log::error!("task {task_id} type={task_type} failed: {e:#}");
            ommegaclient_b::keymaster::relay_tee::relay_error_result(&e)
        }
    };
    let outcome = if result.get("error").is_some() {
        "failed"
    } else {
        "ok"
    };
    let execute_us = start.elapsed().as_micros();
    spawn_result_upload(
        cfg,
        task_id,
        task_type,
        result,
        outcome,
        dispatch_us,
        execute_us,
    )
}

/// Background thread: hot-reload the config when `relay.conf` changes or the
/// `restart.all` marker appears. The live config is updated in place via the
/// shared `RwLock`, so the poll loop keeps running and never conflicts with the
/// wrapper (the wrapper does not kill the relay on config changes).
fn spawn_config_watcher(shared: Arc<RwLock<RelayConfig>>, last_mtime: u64) {
    thread::spawn(move || {
        let mut last = last_mtime;
        loop {
            thread::sleep(Duration::from_millis(RELOAD_POLL_MS));

            let restart_requested = std::path::Path::new(RESTART_MARKER).exists();
            let changed = file_mtime(CONF_PATH).is_some_and(|m| m != last);

            if !restart_requested && !changed {
                continue;
            }
            // Re-read; if it fails (e.g. transient), keep the previous config.
            let reloaded = match load_config() {
                Ok((cfg, source)) => Some((cfg, source)),
                Err(e) => {
                    log::warn!("config reload failed, keeping previous: {e:#}");
                    None
                }
            };
            if let Some((cfg, source)) = reloaded {
                if let Ok(mut guard) = shared.write() {
                    log::info!(
                        "config hot-reloaded from {source}: server={} device={}",
                        cfg.server,
                        cfg.device_id
                    );
                    set_uplink_config(&cfg);
                    *guard = cfg;
                    // Drop the HTTP client so the next request rebuilds it
                    // with fresh connections to the (possibly new) server.
                    reset_http_client();
                }
                if let Some(m) = file_mtime(CONF_PATH) {
                    last = m;
                }
            }
            // Clear the restart marker so a single touch triggers one reload.
            let _ = std::fs::remove_file(RESTART_MARKER);
        }
    });
}

struct TeeWork {
    cfg: RelayConfig,
    task_id: String,
    task_type: String,
    payload: Value,
    received_at: Instant,
    /// Local instant by which execution must start (`received_at` plus the
    /// server's `start_within_ms`); `None` on older servers or windowless work.
    start_by: Option<Instant>,
}

fn spawn_tee_workers() -> mpsc::SyncSender<TeeWork> {
    let (tx, rx) = mpsc::sync_channel::<TeeWork>(0);
    let rx = Arc::new(Mutex::new(rx));
    for i in 0..TEE_WORKERS {
        let rx = rx.clone();
        thread::Builder::new()
            .name(format!("tee-{i}"))
            .spawn(move || loop {
                let work = {
                    let guard = match rx.lock() {
                        Ok(g) => g,
                        Err(_) => return,
                    };
                    guard.recv()
                };
                match work {
                    Ok(work) => {
                        if let Err(e) = handle_task(work) {
                            log::error!("handle_task failed: {e:#}");
                        }
                    }
                    Err(_) => return,
                }
            })
            .unwrap_or_else(|e| panic!("spawn TEE worker {i}: {e}"));
    }
    tx
}

fn empty_poll_delay(elapsed: Duration) -> Duration {
    MIN_POLL_INTERVAL.saturating_sub(elapsed)
}

fn run_poll_loop(shared: Arc<RwLock<RelayConfig>>, tx: mpsc::SyncSender<TeeWork>) {
    let mut transient_ms = POLL_BACKOFF_MIN_MS;
    let mut rejected_ms = AUTH_BACKOFF_MIN_MS;
    let mut endpoint = String::new();
    let mut battery = BatteryTelemetry::default();
    loop {
        let cfg = match shared.read() {
            Ok(g) => g.clone(),
            Err(_) => {
                log::error!("config lock poisoned");
                thread::sleep(Duration::from_millis(1000));
                continue;
            }
        };
        // A changed server or token is a new credential to try: clear the
        // backoff so a fix made in the WebUI applies on the next poll rather
        // than after the current (possibly minutes-long) wait.
        let current_endpoint = format!("{}|{}", cfg.server, cfg.token);
        if current_endpoint != endpoint {
            if !endpoint.is_empty() {
                log::info!("relay endpoint or token changed; clearing poll backoff");
            }
            endpoint = current_endpoint;
            transient_ms = POLL_BACKOFF_MIN_MS;
            rejected_ms = AUTH_BACKOFF_MIN_MS;
        }
        let poll_started = std::time::Instant::now();
        match poll_tasks(&cfg, &mut battery) {
            Ok(Some(task)) => {
                let received_at = Instant::now();
                let start_by = task.start_within.map(|within| received_at + within);
                transient_ms = POLL_BACKOFF_MIN_MS;
                rejected_ms = AUTH_BACKOFF_MIN_MS;
                log::info!(
                    "poll received task {} type={}",
                    task.task_id,
                    task.task_type
                );
                if tx
                    .send(TeeWork {
                        cfg,
                        task_id: task.task_id,
                        task_type: task.task_type,
                        payload: task.payload,
                        received_at,
                        start_by,
                    })
                    .is_err()
                {
                    return;
                }
            }
            Ok(None) => {
                // Long poll timed out cleanly: the link is healthy.
                transient_ms = POLL_BACKOFF_MIN_MS;
                rejected_ms = AUTH_BACKOFF_MIN_MS;
                // A 204 that came back quickly means the long poll did not
                // actually hold (older server, proxy closing early); re-polling
                // at once would hammer the server.
                let delay = empty_poll_delay(poll_started.elapsed());
                if !delay.is_zero() {
                    thread::sleep(delay);
                }
            }
            Err(PollError { error, failure }) => {
                let (wait, next_transient, next_rejected) =
                    next_poll_backoff(failure, transient_ms, rejected_ms);
                transient_ms = next_transient;
                rejected_ms = next_rejected;
                match failure {
                    PollFailure::Rejected => log::warn!(
                        "poll rejected by server (check the relay token / card expiry): \
                         {error:#}; retrying in {}s",
                        wait.as_secs()
                    ),
                    PollFailure::Throttled(_) => log::warn!(
                        "poll throttled by server: {error:#}; retrying in {}s",
                        wait.as_secs()
                    ),
                    PollFailure::Transient => {
                        log::warn!("poll failed: {error:#}; retrying in {}ms", wait.as_millis())
                    }
                }
                thread::sleep(wait);
            }
        }
    }
}

fn spawn_wakelock_keeper(shared: Arc<RwLock<RelayConfig>>) {
    fn acquire() -> Option<wakelock::WakeLock> {
        match wakelock::WakeLock::acquire(wakelock::DEFAULT_NAME) {
            Ok(lock) if lock.held_now() => {
                log::info!("relay CPU wakelock acquired (90s lease)");
                Some(lock)
            }
            Ok(_) => {
                log::warn!("relay wakelock was not accepted by the kernel; screen-off availability is not guaranteed");
                None
            }
            Err(error) => {
                log::warn!("relay CPU wakelock unavailable: {error}; screen-off availability is not guaranteed");
                None
            }
        }
    }
    let enabled = shared.read().map(|cfg| cfg.wakelock).unwrap_or(true);
    let mut lock = if enabled {
        acquire()
    } else {
        wakelock::clear_stale(wakelock::DEFAULT_NAME);
        None
    };
    thread::spawn(move || loop {
        thread::sleep(WAKELOCK_CHECK_INTERVAL);
        let enabled = shared.read().map(|cfg| cfg.wakelock).unwrap_or(true);
        if !enabled {
            drop(lock.take());
            wakelock::clear_stale(wakelock::DEFAULT_NAME);
            continue;
        }
        if let Some(held) = &lock {
            if let Err(error) = held.refresh() {
                log::warn!("relay wakelock renewal failed: {error}");
                drop(lock.take());
            }
        } else {
            lock = acquire();
        }
    });
}

fn main() {
    let (log_enabled, log_level, logcat_enabled, logcat_level) = preload_log_config();
    ommegaclient_b::logging::init_logger(log_enabled, log_level, logcat_enabled, logcat_level);
    let _instance_lock = match acquire_instance_lock() {
        Ok(lock) => lock,
        Err(error) => {
            log::error!("relay refused duplicate startup: {error:#}");
            std::process::exit(1);
        }
    };
    let (cfg, source) = match load_config() {
        Ok(c) => c,
        Err(e) => {
            log::error!("relay config error: {e:#}");
            update_module_status("Ommega Attestation Relay Module ❌ 启动失败");
            std::process::exit(1);
        }
    };
    set_uplink_config(&cfg);
    let shared: Arc<RwLock<RelayConfig>> = Arc::new(RwLock::new(cfg));
    spawn_wakelock_keeper(shared.clone());
    let last_mtime = file_mtime(CONF_PATH).unwrap_or(0);
    spawn_config_watcher(shared.clone(), last_mtime);
    // We drive the real hardware keymint (a binder HAL) directly, so a binder
    // process state must be up before we start serving tasks.
    let _ = rsbinder::ProcessState::init_default();
    {
        let g = shared.read().map(|g| g.clone()).unwrap_or(RelayConfig {
            server: String::new(),
            device_id: String::new(),
            machine_id: String::new(),
            token: String::new(),
            soter_enabled: false,
            soter_allow_mutation: false,
            soter_probe: None,
            wakelock: true,
            bind_iface: "auto".to_string(),
            tls: TlsPolicy::Verify,
            wrap_key_decrypt_fallback: false,
        });
        log::info!(
            "relay daemon starting (config from {source}) server={} device={} machine={}",
            g.server,
            g.device_id,
            g.machine_id
        );
    }
    update_module_status("Ommega Attestation Relay Module ✅ 运行中");
    rsbinder::ProcessState::start_thread_pool();
    // Reload persisted TEE sessions so aliases from before a relay restart stay
    // usable (key blobs are self-contained and still valid for begin/finish).
    ommegaclient_b::keymaster::tee_ops::load_all_sessions();
    // One poll thread (this one) keeps a long-poll open while TEE_WORKERS run
    // generateKey, so Duck's parallel attested generateKey calls do not queue
    // behind a single HTTP round-trip after each TEE op.
    let tx = spawn_tee_workers();
    run_poll_loop(shared, tx);
}

#[cfg(test)]
mod attestation_version_gate_tests {
    use super::*;
    use ommegaclient_b::keymaster::relay_tee::relay_error_result;
    use ommegaclient_b::keymaster::tee_ops::ALIGNED_VERSION_TAG_FIELDS;
    use std::cell::Cell;

    fn snapshot() -> VersionSnapshot {
        VersionSnapshot {
            tags: json!({
                "os_version": 170000, "os_patchlevel": 202609,
                "vendor_patchlevel": 20260901, "boot_patchlevel": 20251201,
            }),
            revision: "test-profile-revision-1".to_string(),
        }
    }

    fn payload() -> Value {
        let snapshot = snapshot();
        json!({ "device_attest_context": {
            "version_policy": NATIVE_VERSION_POLICY,
            "expected_version_tags": snapshot.tags,
            "expected_version_revision": snapshot.revision,
            "attestation_security_level": 1,
        } })
    }

    fn assert_rejected_before_operation(payload: &Value, code: KmErrorCode, cache_reads: usize) {
        let reads = Cell::new(0);
        let operations = Cell::new(0);
        let result = with_attestation_version_gate(
            payload,
            || {
                reads.set(reads.get() + 1);
                Ok(snapshot())
            },
            |_| {
                operations.set(operations.get() + 1);
                Ok(())
            },
        );
        assert_eq!(
            relay_error_result(&result.unwrap_err())["keymint_error_code"],
            code as i32
        );
        assert_eq!(reads.get(), cache_reads);
        assert_eq!(operations.get(), 0);
    }

    #[test]
    fn valid_native_request_checks_cache_before_task_execution() {
        let reads = Cell::new(0);
        let operations = Cell::new(0);
        with_attestation_version_gate(
            &payload(),
            || {
                assert_eq!(operations.get(), 0);
                reads.set(reads.get() + 1);
                Ok(snapshot())
            },
            |checked| {
                assert_eq!(reads.get(), 1);
                assert_eq!(checked.unwrap(), snapshot());
                operations.set(operations.get() + 1);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(operations.get(), 1);
    }

    #[test]
    fn legacy_never_consults_native_cache_or_claims_a_native_snapshot() {
        for payload in [
            json!({}),
            json!({"device_attest_context": {"attestation_security_level": 2}}),
        ] {
            with_attestation_version_gate(
                &payload,
                || panic!("legacy cache gate"),
                |checked| {
                    assert!(checked.is_none());
                    Ok(())
                },
            )
            .unwrap();
        }
    }

    #[test]
    fn all_expected_tags_are_required_exact_u32_values_including_partition_tags() {
        for field in VERSION_TAG_FIELDS {
            let mut missing = payload();
            missing["device_attest_context"]["expected_version_tags"]
                .as_object_mut()
                .unwrap()
                .remove(field);
            assert_rejected_before_operation(&missing, KmErrorCode::InvalidArgument, 0);
            for value in [
                Value::Null,
                json!(-1),
                json!(4294967296_u64),
                json!(1.0),
                json!("20260901"),
                json!(true),
            ] {
                let mut malformed = payload();
                malformed["device_attest_context"]["expected_version_tags"][field] = value;
                assert_rejected_before_operation(&malformed, KmErrorCode::InvalidArgument, 0);
            }
        }
        let mut boundary = payload();
        boundary["device_attest_context"]["expected_version_tags"] = json!({
            "os_version": 0, "os_patchlevel": u32::MAX,
            "vendor_patchlevel": 0, "boot_patchlevel": u32::MAX,
        });
        assert_eq!(
            parse_attestation_version_request(&boundary)
                .unwrap()
                .unwrap()
                .0,
            [0, u32::MAX, 0, u32::MAX]
        );
    }

    #[test]
    fn missing_or_unknown_policy_and_invalid_revision_cannot_downgrade() {
        for field in [
            "version_policy",
            "expected_version_tags",
            "expected_version_revision",
        ] {
            let mut request = payload();
            request["device_attest_context"]
                .as_object_mut()
                .unwrap()
                .remove(field);
            assert_rejected_before_operation(&request, KmErrorCode::InvalidArgument, 0);
        }
        for value in [
            Value::Null,
            json!(""),
            json!("legacy"),
            json!("a-native-v2"),
            json!(1),
        ] {
            let mut request = payload();
            request["device_attest_context"]["version_policy"] = value;
            assert_rejected_before_operation(&request, KmErrorCode::InvalidArgument, 0);
        }
        for value in [Value::Null, json!(""), json!(1), json!("x".repeat(257))] {
            let mut request = payload();
            request["device_attest_context"]["expected_version_revision"] = value;
            assert_rejected_before_operation(&request, KmErrorCode::InvalidArgument, 0);
        }
        let mut misplaced = payload();
        misplaced["version_policy"] = json!(NATIVE_VERSION_POLICY);
        assert_rejected_before_operation(&misplaced, KmErrorCode::InvalidArgument, 0);
    }

    #[test]
    fn revision_and_each_tag_mismatch_are_business_errors_before_execution() {
        let mut revision = payload();
        revision["device_attest_context"]["expected_version_revision"] = json!("older-revision");
        assert_rejected_before_operation(&revision, KmErrorCode::VersionMismatch, 1);
        for field in ALIGNED_VERSION_TAG_FIELDS {
            let mut changed = payload();
            changed["device_attest_context"]["expected_version_tags"][field] = json!(1);
            assert_rejected_before_operation(&changed, KmErrorCode::VersionMismatch, 1);
        }
        // Boot SPL is per-device; in the integrity scheme an older boot date is
        // normal, so a differing boot value must still reach the operation.
        let operations = Cell::new(0);
        let mut boot_differs = payload();
        boot_differs["device_attest_context"]["expected_version_tags"]["boot_patchlevel"] =
            json!(20260901);
        with_attestation_version_gate(
            &boot_differs,
            || Ok(snapshot()),
            |_| {
                operations.set(operations.get() + 1);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(operations.get(), 1);
        let mut unsupported = payload();
        unsupported["device_attest_context"]["attestation_security_level"] = json!(2);
        assert_rejected_before_operation(&unsupported, KmErrorCode::HardwareTypeUnavailable, 0);
    }

    #[test]
    fn absent_or_stale_cache_cannot_execute_or_trigger_any_probe() {
        for message in ["cache not established", "cache stale"] {
            let result = with_attestation_version_gate(
                &payload(),
                || Err(keymint_error(KmErrorCode::KeymintNotConfigured, message)),
                |_| -> Result<()> { panic!("no task execution on cache miss/stale") },
            );
            assert_eq!(
                relay_error_result(&result.unwrap_err())["keymint_error_code"],
                -64
            );
        }
        // A missing boot tag is not a mismatch: boot SPL is informational and may
        // not be published by every HAL. It must not be invented from properties,
        // but it also must not block the relay.
        let mut incomplete = snapshot();
        incomplete.tags["boot_patchlevel"] = Value::Null;
        let operations = Cell::new(0);
        with_attestation_version_gate(
            &payload(),
            || Ok(incomplete),
            |_| {
                operations.set(operations.get() + 1);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(operations.get(), 1);
    }
}

#[cfg(test)]
mod device_properties_tests {
    use super::*;
    use kmr_wire::keymint::KeyParam;
    use ommegaclient_b::keymaster::relay_tee::relay_error_result;

    #[test]
    fn decode_preserves_absence_subset_and_bytes() {
        assert!(parse_key_spec(&json!({}))
            .unwrap()
            .device_properties
            .is_empty());
        let spec = parse_key_spec(&json!({"device_attest_context": {"device_properties": [
            [710, "T25lUGx1cw=="], [711, "T1A1OTFCTDE="], [712, "UEhCMTEw"],
            [716, "T25lUGx1cw=="], [717, "UEhCMTEw"]
        ]}}))
        .unwrap();
        assert_eq!(
            spec.device_properties,
            vec![
                KeyParam::AttestationIdBrand(b"OnePlus".to_vec()),
                KeyParam::AttestationIdDevice(b"OP591BL1".to_vec()),
                KeyParam::AttestationIdProduct(b"PHB110".to_vec()),
                KeyParam::AttestationIdManufacturer(b"OnePlus".to_vec()),
                KeyParam::AttestationIdModel(b"PHB110".to_vec()),
            ]
        );
        let spec =
            parse_key_spec(&json!({"device_properties": [[717, "AP9B"], [710, ""]]})).unwrap();
        assert_eq!(
            spec.device_properties,
            vec![
                KeyParam::AttestationIdModel(vec![0, 255, 65]),
                KeyParam::AttestationIdBrand(Vec::new())
            ]
        );
    }

    #[test]
    fn properties_coexist_with_native_issuer_and_explicit_no_auth() {
        let spec = parse_key_spec(&json!({"device_attest_context": {
            "attestation_key": {"alias": "native-parent", "issuer_subject_name": "MAA="},
            "user_auth": [[503, 1]],
            "device_properties": [[717, "UEhCMTEw"]]
        }}))
        .unwrap();
        assert_eq!(spec.attestation_key.unwrap().alias, "native-parent");
        assert_eq!(spec.user_auth, vec![(503, 1)]);
        assert_eq!(
            spec.device_properties,
            vec![KeyParam::AttestationIdModel(b"PHB110".to_vec())]
        );
    }

    #[test]
    fn invalid_properties_are_rejected_before_hardware() {
        for properties in [
            json!(null),
            json!({}),
            json!(["bad"]),
            json!([[710]]),
            json!([[710, "", "extra"]]),
            json!([[710, 42]]),
            json!([[710, "%%%"]]),
            json!([[713, ""]]),
            json!([[715, ""]]),
            json!([[-1, ""]]),
            json!([[710, ""], [710, ""]]),
        ] {
            let error = parse_key_spec(
                &json!({"device_attest_context": {"device_properties": properties}}),
            )
            .unwrap_err();
            assert_eq!(
                relay_error_result(&error)["keymint_error_code"],
                KmErrorCode::InvalidArgument as i32
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ommegaclient_b::keymaster::relay_tee::relay_error_result;

    #[test]
    fn soter_mutation_is_explicit_and_probe_slot_needs_both_fields() {
        assert!(!parse_bool("0"));
        assert!(!parse_bool("false"));
        assert!(parse_bool(" TRUE "));
        assert!(parse_soter_probe(Some("10001"), None).is_none());
        assert!(parse_soter_probe(None, Some("AuthKey")).is_none());
        assert!(parse_soter_probe(Some("-1"), Some("AuthKey")).is_none());
        assert!(parse_soter_probe(Some("10001"), Some(" ")).is_none());
        let slot = parse_soter_probe(Some("10001"), Some(" AuthKey ")).unwrap();
        assert_eq!(slot.uid, 10001);
        assert_eq!(slot.alias, "AuthKey");
    }

    #[test]
    fn relay_tls_verifies_by_default_and_rejects_bad_pins() {
        assert_eq!(tls_policy(None, None).unwrap(), TlsPolicy::Verify);
        assert_eq!(
            tls_policy(Some(""), Some("false")).unwrap(),
            TlsPolicy::Verify
        );
        assert_eq!(tls_policy(None, Some("true")).unwrap(), TlsPolicy::Insecure);
        let pin = "ab".repeat(32);
        assert_eq!(
            tls_policy(Some(&pin), Some("true")).unwrap(),
            TlsPolicy::Pinned(vec![[0xab; 32]])
        );
        let err = tls_policy(Some("bogus"), Some("true")).unwrap_err();
        assert!(err.downcast_ref::<InvalidTlsConfig>().is_some());
    }

    #[test]
    fn disabled_soter_never_probes_or_advertises_caps() {
        let cfg = RelayConfig {
            server: String::new(),
            device_id: String::new(),
            machine_id: String::new(),
            token: String::new(),
            soter_enabled: false,
            soter_allow_mutation: false,
            wakelock: true,
            bind_iface: "auto".to_string(),
            tls: TlsPolicy::Verify,
            wrap_key_decrypt_fallback: false,
            soter_probe: Some(ommegaclient_b::caps::SignProbeTarget {
                uid: 10001,
                alias: "AuthKey".to_string(),
            }),
        };
        assert_eq!(reported_caps(&cfg), "");
    }

    #[test]
    fn attestation_key_reference_is_preserved_from_the_nested_context() {
        let subject = b64(&[0x30, 0]);
        let spec = parse_key_spec(&json!({"device_attest_context": {
            "attestation_key": {"alias": "parent-key", "issuer_subject_name": subject},
        }}))
        .unwrap();
        let issuer = spec.attestation_key.unwrap();
        assert_eq!(issuer.alias, "parent-key");
        assert_eq!(issuer.issuer_subject_name, [0x30, 0]);
    }

    #[test]
    fn attestation_key_reference_cannot_silently_fall_back_to_the_batch_key() {
        assert!(parse_attestation_key(None).unwrap().is_none());
        for value in [
            Value::Null,
            json!({}),
            json!({"alias": "parent-key"}),
            json!({"alias": "", "issuer_subject_name": "MAA="}),
            json!({"alias": "parent-key", "issuer_subject_name": "!"}),
            json!({"alias": "parent-key", "issuer_subject_name": ""}),
        ] {
            let error = parse_attestation_key(Some(&value)).unwrap_err();
            assert_eq!(
                relay_error_result(&error)["keymint_error_code"],
                KmErrorCode::InvalidArgument as i32
            );
        }
    }

    fn assert_mgf_error(value: Value) {
        let error = parse_mgf_digest(Some(&value)).unwrap_err();
        assert_eq!(
            relay_error_result(&error)["keymint_error_code"],
            KmErrorCode::UnsupportedMgfDigest as i32
        );
    }

    #[test]
    fn a_rejected_credential_backs_off_instead_of_hammering() {
        // 40 invalid requests per hour is the server's per-address budget. At
        // the old flat 1s retry the relay spent it in 40 seconds and then sat
        // in "too many invalid requests" for the rest of the window.
        assert_eq!(poll_failure_for(401, None), PollFailure::Rejected);
        assert_eq!(poll_failure_for(403, None), PollFailure::Rejected);

        let mut rejected_ms = AUTH_BACKOFF_MIN_MS;
        let mut transient_ms = POLL_BACKOFF_MIN_MS;
        let mut total = Duration::ZERO;
        let mut attempts = 0;
        // One hour of continuous rejection must stay well inside the budget.
        while total < Duration::from_secs(3600) {
            let (wait, next_transient, next_rejected) =
                next_poll_backoff(PollFailure::Rejected, transient_ms, rejected_ms);
            assert!(
                wait >= Duration::from_millis(AUTH_BACKOFF_MIN_MS),
                "a rejection must never retry faster than the auth floor"
            );
            assert!(wait <= Duration::from_millis(AUTH_BACKOFF_MAX_MS));
            transient_ms = next_transient;
            rejected_ms = next_rejected;
            total += wait;
            attempts += 1;
        }
        assert!(
            attempts < 40,
            "{attempts} attempts in an hour would exhaust the server's 40-request \
             invalid budget and lock the device out"
        );
    }

    #[test]
    fn throttling_honours_the_servers_own_hint() {
        let hint = Duration::from_secs(12);
        assert_eq!(
            poll_failure_for(429, Some(hint)),
            PollFailure::Throttled(Some(hint))
        );
        let (wait, ..) = next_poll_backoff(
            PollFailure::Throttled(Some(hint)),
            POLL_BACKOFF_MIN_MS,
            AUTH_BACKOFF_MIN_MS,
        );
        assert_eq!(wait, hint);

        // No hint: fall back to a fixed, generous pause.
        assert_eq!(poll_failure_for(503, None), PollFailure::Throttled(None));
        let (wait, ..) = next_poll_backoff(
            PollFailure::Throttled(None),
            POLL_BACKOFF_MIN_MS,
            AUTH_BACKOFF_MIN_MS,
        );
        assert_eq!(wait, Duration::from_millis(THROTTLE_BACKOFF_MS));
    }

    #[test]
    fn transient_failures_grow_then_settle_at_the_ceiling() {
        assert_eq!(poll_failure_for(500, None), PollFailure::Transient);
        assert_eq!(poll_failure_for(502, None), PollFailure::Transient);

        let mut transient_ms = POLL_BACKOFF_MIN_MS;
        let rejected_ms = AUTH_BACKOFF_MIN_MS;
        let mut waits = Vec::new();
        for _ in 0..8 {
            let (wait, next_transient, _) =
                next_poll_backoff(PollFailure::Transient, transient_ms, rejected_ms);
            transient_ms = next_transient;
            waits.push(wait);
        }
        assert_eq!(waits[0], Duration::from_millis(POLL_BACKOFF_MIN_MS));
        assert!(waits[1] > waits[0], "backoff must grow");
        assert!(
            waits
                .iter()
                .all(|w| *w <= Duration::from_millis(POLL_BACKOFF_MAX_MS)),
            "backoff must stay bounded so a recovered server is noticed promptly"
        );
        assert_eq!(
            *waits.last().unwrap(),
            Duration::from_millis(POLL_BACKOFF_MAX_MS)
        );
    }

    #[test]
    fn poll_body_parses_start_within_and_rejects_a_missing_task_id() {
        let task = parse_polled_task(
            br#"{"task_id":"t1","task_type":"attest","payload":{},"start_within_ms":1500}"#,
        )
        .unwrap();
        assert_eq!(task.task_id, "t1");
        assert_eq!(task.task_type, "attest");
        assert_eq!(task.payload, json!({}));
        assert_eq!(task.start_within, Some(Duration::from_millis(1500)));
        for body in [
            br#"{"task_id":"t1","task_type":"sign","payload":{}}"# as &[u8],
            br#"{"task_id":"t1","task_type":"sign","start_within_ms":null}"#,
            br#"{"task_id":"t1","task_type":"sign","start_within_ms":-5}"#,
            br#"{"task_id":"t1","task_type":"sign","start_within_ms":"1500"}"#,
        ] {
            assert_eq!(parse_polled_task(body).unwrap().start_within, None);
        }
        assert!(parse_polled_task(br#"{"task_type":"sign"}"#).is_err());
    }

    #[test]
    fn start_deadline_is_passed_only_once_it_elapses() {
        let now = Instant::now();
        let past = now.checked_sub(Duration::from_millis(1)).unwrap_or(now);
        assert!(!start_deadline_passed(None, now));
        assert!(!start_deadline_passed(
            Some(now + Duration::from_secs(1)),
            now
        ));
        assert!(start_deadline_passed(Some(now), now));
        assert!(start_deadline_passed(Some(past), now));
    }

    #[test]
    fn a_throttled_result_upload_is_retried_not_discarded() {
        // The finished TEE work is already in hand; these only mean "wait".
        assert!(!result_status_is_permanent(429));
        assert!(!result_status_is_permanent(408));
        // A genuinely wrong request will not improve on retry.
        assert!(result_status_is_permanent(401));
        assert!(result_status_is_permanent(403));
        assert!(result_status_is_permanent(404));
        assert!(result_status_is_permanent(400));
        // 5xx is retried by the caller's own branch.
        assert!(!result_status_is_permanent(500));
        assert!(!result_status_is_permanent(503));
    }

    #[test]
    fn a_lost_ack_makes_a_late_404_unknown_not_failed() {
        // The first POST may have been recorded and its task pruned before
        // this retry arrived, so a 404 after a network error is not a
        // confirmed failure.
        assert_eq!(
            rejected_upload_status(404, true),
            Some(UploadStatus::Unknown)
        );
        // Without a transport failure the 404 stands on its own, and the
        // idempotent server keeps other rejections hard even after one.
        assert_eq!(rejected_upload_status(404, false), None);
        assert_eq!(rejected_upload_status(409, true), None);
        assert_eq!(rejected_upload_status(403, true), None);
    }

    #[test]
    fn creation_datetime_is_preserved_from_top_level_or_nested_context() {
        let requested = 1_793_284_488_065_i64;
        for payload in [
            json!({ "creation_datetime_ms": requested }),
            json!({ "device_attest_context": { "creation_datetime_ms": requested } }),
            json!({
                "creation_datetime_ms": requested,
                "device_attest_context": { "creation_datetime_ms": requested + 1 }
            }),
            json!({ "creation_datetime_ms": 0 }),
        ] {
            let expected = payload
                .get("creation_datetime_ms")
                .or_else(|| payload["device_attest_context"].get("creation_datetime_ms"))
                .and_then(Value::as_i64)
                .unwrap();
            assert_eq!(
                parse_key_spec(&payload)
                    .unwrap()
                    .creation_datetime
                    .map(|time| time.ms_since_epoch),
                Some(expected)
            );
        }
        for payload in [json!({}), json!({ "device_attest_context": {} })] {
            assert!(parse_key_spec(&payload)
                .unwrap()
                .creation_datetime
                .is_none());
        }
    }

    #[test]
    fn malformed_creation_datetime_is_rejected_before_hal() {
        for value in [
            json!(-1),
            json!("1793284488065"),
            json!(1.5),
            json!(u64::MAX),
            Value::Null,
        ] {
            for payload in [
                json!({ "creation_datetime_ms": value.clone() }),
                json!({ "device_attest_context": { "creation_datetime_ms": value.clone() } }),
            ] {
                let error = parse_key_spec(&payload).unwrap_err();
                assert!(format!("{error:#}").contains("creation_datetime_ms"));
            }
        }
    }

    #[test]
    fn mgf_digest_is_exact_or_absent() {
        assert_eq!(parse_mgf_digest(None).unwrap(), None);
        assert_eq!(
            parse_mgf_digest(Some(&json!(KmDigest::Sha224 as i32))).unwrap(),
            Some(KmDigest::Sha224)
        );
        assert_mgf_error(json!(KmDigest::None as i32));
        assert_mgf_error(json!(99));
        assert_mgf_error(json!("SHA-256"));
        assert_mgf_error(json!(i64::MAX));
    }

    #[test]
    fn agree_rejects_oversized_peer_spki_with_keymint_code() {
        let payload = json!({
            "alias": "synthetic",
            "peer_public_key": b64(&[0; 165]),
        });
        let error = handle_agree("agree", &payload).unwrap_err();
        assert_eq!(
            relay_error_result(&error)["keymint_error_code"],
            KmErrorCode::InvalidInputLength as i32
        );
    }

    #[test]
    fn agree_rejects_missing_alias_and_malformed_input_before_session_or_hal() {
        for payload in [
            json!({"peer_public_key": "AA=="}),
            json!({"alias": " ", "peer_public_key": "AA=="}),
            json!({"alias": "synthetic"}),
            json!({"alias": "synthetic", "peer_public_key": 5}),
            json!({"alias": "synthetic", "peer_public_key": "?"}),
            json!({"alias": "synthetic", "peer_public_key": ""}),
            json!({"alias": "synthetic", "peer_public_key": "AA=="}),
        ] {
            let error = handle_agree("agree", &payload).unwrap_err();
            assert_eq!(
                relay_error_result(&error)["keymint_error_code"],
                KmErrorCode::InvalidArgument as i32
            );
        }
    }

    #[test]
    fn parse_key_spec_validates_usage_count_limit() {
        assert_eq!(parse_key_spec(&json!({})).unwrap().usage_count_limit, None);
        assert_eq!(
            parse_key_spec(&json!({"device_attest_context": {"usage_count_limit": 1}}))
                .unwrap()
                .usage_count_limit,
            Some(1)
        );
        assert_eq!(
            parse_key_spec(&json!({"usage_count_limit": 5}))
                .unwrap()
                .usage_count_limit,
            Some(5)
        );
        for bad in [json!(0), json!(-1), json!("1"), json!(u64::MAX)] {
            let err = parse_key_spec(&json!({"usage_count_limit": bad})).unwrap_err();
            assert_eq!(
                relay_error_result(&err)["keymint_error_code"],
                KmErrorCode::InvalidArgument as i32
            );
        }
    }

    #[test]
    fn import_wrapped_key_and_symmetric_reject_malformed_inputs() {
        use kmr_wire::AsCborValue as _;
        let empty_params_b64 = b64(&Vec::<kmr_wire::keymint::KeyParam>::new()
            .into_vec()
            .unwrap());
        for bad_wrap in [
            json!({}),
            json!({"wrapping_alias": "w", "imported_alias": "i", "wrapped_key_data": "AA==", "masking_key": b64(&[0; 31]), "unwrapping_params_cbor": empty_params_b64}),
            json!({"wrapping_alias": "w", "imported_alias": "i", "wrapped_key_data": "?", "masking_key": b64(&[0; 32]), "unwrapping_params_cbor": empty_params_b64}),
            json!({"wrapping_alias": "w", "imported_alias": "i", "wrapped_key_data": "AA==", "masking_key": b64(&[0; 32]), "unwrapping_params_cbor": "AA=="}),
        ] {
            let err = handle_import_wrapped_key("import_wrapped_key", &bad_wrap).unwrap_err();
            assert_eq!(
                relay_error_result(&err)["keymint_error_code"],
                KmErrorCode::InvalidArgument as i32
            );
        }
        let oversized_wrap = json!({
            "wrapping_alias": "w",
            "imported_alias": "i",
            "wrapped_key_data": b64(&vec![0u8; 16 * 1024 + 1]),
            "masking_key": b64(&[0; 32]),
            "unwrapping_params_cbor": empty_params_b64,
        });
        assert_eq!(
            relay_error_result(
                &handle_import_wrapped_key("import_wrapped_key", &oversized_wrap).unwrap_err()
            )["keymint_error_code"],
            KmErrorCode::InvalidInputLength as i32
        );
        let bad_purpose =
            json!({"alias": "a", "purpose": 5, "params_cbor": empty_params_b64, "data": ""});
        assert_eq!(
            relay_error_result(&handle_symmetric("symmetric", &bad_purpose).unwrap_err())
                ["keymint_error_code"],
            KmErrorCode::IncompatiblePurpose as i32
        );
        let bad_params = json!({"alias": "a", "purpose": 0, "params_cbor": "AA==", "data": ""});
        assert_eq!(
            relay_error_result(&handle_symmetric("symmetric", &bad_params).unwrap_err())
                ["keymint_error_code"],
            KmErrorCode::InvalidArgument as i32
        );
        let bad_sig = json!({"alias": "a", "purpose": 3, "params_cbor": empty_params_b64, "data": "", "signature": b64(&[0u8; 129])});
        assert_eq!(
            relay_error_result(&handle_symmetric("symmetric", &bad_sig).unwrap_err())
                ["keymint_error_code"],
            KmErrorCode::InvalidInputLength as i32
        );
    }
}
