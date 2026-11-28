//! Runtime scope for the local-mode device-property attestation override.

use anyhow::{anyhow, Context, Result};
use der::Decode;
use kmr_common::local_device_props::{Config, LocalDeviceProfile, CONFIG_PATH};
use std::{fs, os::unix::fs::MetadataExt, sync::Mutex};

use crate::plat::aaid::AttestationApplicationId;

const MAX_CONFIG_BYTES: u64 = 512 * 1024;
type Stamp = (u64, u64, u64, i64, i64);
type Cached = Option<(Stamp, Result<Config, String>)>;
static CACHE: Mutex<Cached> = Mutex::new(None);

fn load() -> Result<Config> {
    let mut cache = CACHE
        .lock()
        .map_err(|_| anyhow!("local device-property policy lock poisoned"))?;
    let file = match fs::File::open(CONFIG_PATH) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            *cache = None;
            return Ok(Config::default());
        }
        Err(e) => return Err(e).context("open local device-property policy"),
    };
    let meta = file
        .metadata()
        .context("stat local device-property policy")?;
    let stamp = (
        meta.dev(),
        meta.ino(),
        meta.len(),
        meta.mtime(),
        meta.mtime_nsec(),
    );
    if let Some((previous, result)) = cache.as_ref() {
        if *previous == stamp {
            return result.clone().map_err(|e| anyhow!(e));
        }
    }
    let result = (|| {
        use std::io::Read;
        if !meta.is_file() || meta.len() > MAX_CONFIG_BYTES {
            return Err(anyhow!(
                "invalid local device-property policy file size/type"
            ));
        }
        let mut contents = String::new();
        file.take(MAX_CONFIG_BYTES + 1)
            .read_to_string(&mut contents)
            .context("read local device-property policy")?;
        if contents.len() as u64 > MAX_CONFIG_BYTES {
            return Err(anyhow!("local device-property policy too large"));
        }
        Config::parse(&contents).map_err(|e| anyhow!(e))
    })()
    .map_err(|e: anyhow::Error| e.to_string());
    if let Err(error) = &result {
        log::error!("Invalid local device-property policy: {error}");
    }
    *cache = Some((stamp, result.clone()));
    result.map_err(|e| anyhow!(e))
}

fn matched_caller(config: &Config, aaid_der: Option<&[u8]>, caller_packages: &[String]) -> bool {
    if !caller_packages.is_empty() {
        return caller_packages
            .iter()
            .any(|package| config.packages.contains(package));
    }
    let Some(aaid_der) = aaid_der else {
        return false;
    };
    let aaid = match AttestationApplicationId::from_der(aaid_der) {
        Ok(aaid) => aaid,
        Err(error) => {
            log::debug!("local device-property AAID decode failed: {error:?}");
            return false;
        }
    };
    aaid.package_info_records.iter().any(|record| {
        std::str::from_utf8(record.package_name.as_bytes())
            .ok()
            .is_some_and(|package| config.packages.contains(package))
    })
}

fn override_for_match(
    config: &Config,
    profile: Option<&LocalDeviceProfile>,
    aaid_der: Option<&[u8]>,
    caller_packages: &[String],
) -> Option<Vec<u8>> {
    if !config.enabled || config.packages.is_empty() {
        log::debug!("local device-property override inactive or unscoped");
        return None;
    }
    if !matched_caller(config, aaid_der, caller_packages) {
        log::debug!(
            "local device-property override caller not in scope packages={:?}",
            caller_packages
        );
        return None;
    }
    let Some(profile) = profile else {
        log::debug!("local device-property keybox manufacturer unavailable");
        return None;
    };
    log::debug!(
        "local device-property override matched caller packages={:?}",
        caller_packages
    );
    log::info!(
        "event=local_device_props_attestation manufacturer={} source={}",
        profile.manufacturer,
        profile.source
    );
    Some(profile.manufacturer.as_bytes().to_vec())
}

pub fn manufacturer_override_for_caller(
    has_manufacturer_tag: bool,
    aaid_der: Option<&[u8]>,
    caller_packages: &[String],
) -> Option<Vec<u8>> {
    if !has_manufacturer_tag || crate::remote::remote_enabled() {
        return None;
    }
    let config = match load() {
        Ok(config) => config,
        Err(error) => {
            log::debug!("local device-property policy unavailable: {error:#}");
            return None;
        }
    };
    override_for_match(
        &config,
        crate::keybox::current_local_manufacturer().as_ref(),
        aaid_der,
        caller_packages,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plat::aaid::PackageInfoRecord;
    use der::{
        asn1::{OctetString, SetOfVec},
        Encode,
    };
    use kmr_common::local_device_props::{PROFILE_VERSION, SOURCE_STRONGBOX};

    fn profile() -> LocalDeviceProfile {
        LocalDeviceProfile {
            version: PROFILE_VERSION,
            source: SOURCE_STRONGBOX.to_string(),
            manufacturer: "Google".to_string(),
        }
    }

    fn scoped_config(enabled: bool, package: &str) -> Config {
        let mut config = Config {
            enabled,
            ..Config::default()
        };
        config.packages.insert(package.to_string());
        config
    }

    fn aaid(package: &str) -> Vec<u8> {
        AttestationApplicationId {
            package_info_records: SetOfVec::from_iter([PackageInfoRecord {
                package_name: OctetString::new(package.as_bytes()).unwrap(),
                version: 1,
            }])
            .unwrap(),
            signature_digests: SetOfVec::new(),
        }
        .to_der()
        .unwrap()
    }

    #[test]
    fn matching_uses_forwarded_packages_before_aaid() {
        let config = scoped_config(true, "com.example.app");
        let profile = profile();
        assert_eq!(
            override_for_match(
                &config,
                Some(&profile),
                None,
                &["com.example.app".to_string()],
            ),
            Some(b"Google".to_vec())
        );
        assert_eq!(
            override_for_match(
                &config,
                Some(&profile),
                Some(&aaid("com.example.other")),
                &["com.example.app".to_string()],
            ),
            Some(b"Google".to_vec())
        );
    }

    #[test]
    fn matching_falls_back_to_aaid() {
        let config = scoped_config(true, "com.example.app");
        let profile = profile();
        assert_eq!(
            override_for_match(&config, Some(&profile), Some(&aaid("com.example.app")), &[]),
            Some(b"Google".to_vec())
        );
        assert_eq!(
            override_for_match(
                &config,
                Some(&profile),
                Some(&aaid("com.example.other")),
                &[]
            ),
            None
        );
    }

    #[test]
    fn inactive_unmatched_or_missing_profile_produces_no_override() {
        let scoped = scoped_config(true, "com.example.app");
        let profile = profile();
        assert_eq!(
            override_for_match(&scoped, None, None, &["com.example.app".to_string()]),
            None
        );
        assert_eq!(
            override_for_match(
                &scoped,
                Some(&profile),
                None,
                &["com.example.other".to_string()]
            ),
            None
        );
        let disabled = scoped_config(false, "com.example.app");
        assert_eq!(
            override_for_match(
                &disabled,
                Some(&profile),
                None,
                &["com.example.app".to_string()]
            ),
            None
        );
    }
}
