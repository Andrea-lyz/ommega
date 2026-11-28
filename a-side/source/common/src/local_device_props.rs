//! Configuration and extracted keybox identity for the local device-property view.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub use crate::cpu_mask::{valid_package, Config};

pub const CONFIG_PATH: &str = "/data/misc/keystore/ommega/data/local-device-props.conf";
pub const PROFILE_PATH: &str = "/data/misc/keystore/ommega/data/local-device-profile.conf";
pub const PROFILE_VERSION: u32 = 1;
pub const MAX_PROFILE_BYTES: usize = 4 * 1024;
pub const SOURCE_STRONGBOX: &str = "keybox-strongbox.xml";
pub const SOURCE_TEE: &str = "keybox.xml";

pub fn validate_manufacturer(value: &str) -> Result<(), &'static str> {
    if value.is_empty() || value.len() >= 92 || value.contains(['\0', '\r', '\n']) {
        return Err("invalid manufacturer");
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LocalDeviceProfile {
    pub version: u32,
    pub source: String,
    pub manufacturer: String,
}

impl LocalDeviceProfile {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.version != PROFILE_VERSION {
            return Err("unsupported local device profile version");
        }
        if self.source != SOURCE_STRONGBOX && self.source != SOURCE_TEE {
            return Err("unsupported local device profile source");
        }
        validate_manufacturer(&self.manufacturer)
    }

    pub fn text(&self) -> Result<String, &'static str> {
        self.validate()?;
        Ok(format!(
            "version={PROFILE_VERSION}\nsource={}\nmanufacturer={}\n",
            self.source, self.manufacturer
        ))
    }

    pub fn parse(contents: &str) -> Result<Self, &'static str> {
        if contents.len() > MAX_PROFILE_BYTES {
            return Err("local device profile too large");
        }
        let mut fields = BTreeMap::new();
        for line in contents.lines() {
            let (key, value) = line.split_once('=').ok_or("invalid local device profile")?;
            if fields.insert(key, value).is_some() {
                return Err("duplicate local device profile setting");
            }
        }
        if fields.len() != 3 {
            return Err("incomplete local device profile");
        }
        let version = fields
            .remove("version")
            .ok_or("missing local device profile version")?
            .parse::<u32>()
            .map_err(|_| "invalid local device profile version")?;
        let source = fields
            .remove("source")
            .ok_or("missing local device profile source")?
            .to_string();
        let manufacturer = fields
            .remove("manufacturer")
            .ok_or("missing local device profile manufacturer")?
            .to_string();
        if !fields.is_empty() {
            return Err("unsupported local device profile setting");
        }
        let profile = Self {
            version,
            source,
            manufacturer,
        };
        profile.validate()?;
        Ok(profile)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_roundtrip() {
        let profile = LocalDeviceProfile {
            version: PROFILE_VERSION,
            source: SOURCE_STRONGBOX.to_string(),
            manufacturer: "Google".to_string(),
        };
        let text = profile.text().unwrap();
        assert_eq!(
            text,
            "version=1\nsource=keybox-strongbox.xml\nmanufacturer=Google\n"
        );
        assert_eq!(LocalDeviceProfile::parse(&text).unwrap(), profile);
    }

    #[test]
    fn manufacturer_length_boundaries() {
        assert!(validate_manufacturer(&"x".repeat(91)).is_ok());
        assert!(validate_manufacturer(&"x".repeat(92)).is_err());
        assert!(validate_manufacturer("").is_err());
        assert!(validate_manufacturer("a\nb").is_err());
        assert!(validate_manufacturer("a\rb").is_err());
        assert!(validate_manufacturer("a\0b").is_err());
    }

    #[test]
    fn strict_parse_rejects_bad_input() {
        for invalid in [
            "",
            "version=1\nsource=keybox.xml\n",
            "version=2\nsource=keybox.xml\nmanufacturer=Google\n",
            "version=1\nsource=other.xml\nmanufacturer=Google\n",
            "version=1\nsource=keybox.xml\nmanufacturer=Google\nextra=x\n",
            "version=1\nversion=1\nsource=keybox.xml\nmanufacturer=Google\n",
            "version=x\nsource=keybox.xml\nmanufacturer=Google\n",
        ] {
            assert!(LocalDeviceProfile::parse(invalid).is_err(), "{invalid}");
        }
    }
}
