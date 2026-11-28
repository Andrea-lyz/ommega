//! Fixed-path CPU scope writer and status reader. No service or hardware calls.
#[path = "../attestation_counts.rs"]
pub mod attestation_counts;
use anyhow::{anyhow, Context, Result};
use kmr_common::{
    cpu_mask::{Config, Profile, CONFIG_PATH, MAX_PROFILE_BYTES, PROFILE_PATH},
    local_device_props,
    runtime::fs::atomic_compare_replace_preserving_metadata,
};
use serde::Deserialize;
use serde_json::json;
use std::{io::Read, path::Path};

const MAX_CONFIG: usize = 512 * 1024;
/// Written by the daemon whenever it resolves the relay configuration.
const RELAY_MODE_PATH: &str = "/data/misc/keystore/ommega/data/relay-mode";

/// Which counter table the status output reports. A missing or unreadable file
/// keeps the historical relay behaviour, so an older module still shows counts.
fn read_relay_source() -> attestation_counts::Source {
    match std::fs::read_to_string(RELAY_MODE_PATH) {
        Ok(contents) if contents.trim().eq_ignore_ascii_case("local") => {
            attestation_counts::Source::Local
        }
        _ => attestation_counts::Source::Remote,
    }
}

fn attestation_source_name(source: attestation_counts::Source) -> &'static str {
    match source {
        attestation_counts::Source::Remote => "remote",
        attestation_counts::Source::Local => "local",
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WriteRequest {
    expected: Option<String>,
    replacement: String,
}

fn read_optional(path: &str, max: usize, label: &str) -> Result<Option<String>> {
    match std::fs::read_to_string(path) {
        Ok(contents) if contents.len() <= max => Ok(Some(contents)),
        Ok(_) => Err(anyhow!("{label} too large")),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

fn read_config() -> Result<Option<String>> {
    read_optional(CONFIG_PATH, MAX_CONFIG, "CPU scope")
}

fn standalone_active() -> bool {
    let standalone = Path::new("/data/adb/modules/zygisk_maskcpu");
    standalone.is_dir()
        && !standalone.join("disable").exists()
        && !standalone.join("remove").exists()
}

fn read_write_request() -> Result<WriteRequest> {
    let mut bytes = Vec::new();
    std::io::stdin()
        .take((3 * MAX_CONFIG) as u64)
        .read_to_end(&mut bytes)?;
    if bytes.len() >= 3 * MAX_CONFIG {
        return Err(anyhow!("CPU scope request too large"));
    }
    let request: WriteRequest = serde_json::from_slice(&bytes)?;
    if request.replacement.len() > MAX_CONFIG
        || request
            .expected
            .as_ref()
            .is_some_and(|value| value.len() > MAX_CONFIG)
    {
        return Err(anyhow!("CPU scope too large"));
    }
    Ok(request)
}

fn execute() -> Result<()> {
    match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [command] if command == "status" => {
            let original = read_config()?;
            let config = original
                .as_deref()
                .map(Config::parse)
                .transpose()
                .map_err(|error| anyhow!(error))?
                .unwrap_or_default();
            let profile = std::fs::read_to_string(PROFILE_PATH)
                .ok()
                .filter(|contents| contents.len() <= MAX_PROFILE_BYTES)
                .and_then(|contents| Profile::parse(&contents).ok());
            let standalone_active = standalone_active();
            // The counters follow the mode the daemon published, so the same
            // tablet shows relay counts in remote mode and local counts in local
            // mode without the reader having to know the rule.
            let source = read_relay_source();
            let stats =
                attestation_counts::read_at(source, Path::new(attestation_counts::DATABASE_PATH))
                    .ok();
            println!(
                "{}",
                json!({"original": original, "config": config, "profile": profile,
                "engine": "exp6", "standalone_active": standalone_active,
                "attestation_source": attestation_source_name(source),
                "attestation_counts": stats.as_ref().and_then(|value| value.counts.as_ref()),
                "last_b_latency_ms": stats.as_ref().and_then(|value| value.last_b_latency_ms),
                "attestation_completed_at_ms": stats.as_ref().and_then(|value| value.completed_at_ms)})
            );
        }
        [command] if command == "write" => {
            let request = read_write_request()?;
            Config::parse(&request.replacement).map_err(|error| anyhow!(error))?;
            atomic_compare_replace_preserving_metadata(
                Path::new(CONFIG_PATH),
                request.expected.as_deref().map(str::as_bytes),
                request.replacement.as_bytes(),
                0o600,
                kmr_common::consts::KEYSTORE_UID,
                kmr_common::consts::KEYSTORE_GID,
            )
            .context("save CPU scope")?;
            println!("saved");
        }
        [command] if command == "local-status" => {
            let original = read_optional(
                local_device_props::CONFIG_PATH,
                MAX_CONFIG,
                "local device-property scope",
            )?;
            let config = original
                .as_deref()
                .map(Config::parse)
                .transpose()
                .map_err(|error| anyhow!(error))?
                .unwrap_or_default();
            let profile = read_optional(
                local_device_props::PROFILE_PATH,
                local_device_props::MAX_PROFILE_BYTES,
                "local device profile",
            )?
            .and_then(|contents| local_device_props::LocalDeviceProfile::parse(&contents).ok());
            let source = read_relay_source();
            println!(
                "{}",
                json!({"original": original, "config": config, "profile": profile,
                "engine": "exp6", "standalone_active": standalone_active(),
                "relay_mode": attestation_source_name(source)})
            );
        }
        [command] if command == "local-write" => {
            let request = read_write_request()?;
            Config::parse(&request.replacement).map_err(|error| anyhow!(error))?;
            atomic_compare_replace_preserving_metadata(
                Path::new(local_device_props::CONFIG_PATH),
                request.expected.as_deref().map(str::as_bytes),
                request.replacement.as_bytes(),
                0o600,
                kmr_common::consts::KEYSTORE_UID,
                kmr_common::consts::KEYSTORE_GID,
            )
            .context("save local device-property scope")?;
            println!("saved");
        }
        _ => {
            return Err(anyhow!(
            "usage: ommega-cpu-policy status | write | local-status | local-write < request.json"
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
