use std::{path::Path, sync::OnceLock, thread, time::Duration};

use anyhow::{anyhow, bail, Context, Result};
use kmr_common::capability_mask::{
    monotonic_ms, mounted_strongbox_masked, PmFeatureProbe, StrongboxFeatureCache,
    STRONGBOX_FEATURE,
};
use kmr_common::crypto::Sha256;
use kmr_crypto_ommega::sha256::OmmegaSha256;
use rsbinder::{hub, ProcessState, Strong};

use super::resetprop;
use crate::android::hardware::security::keymint::{
    IKeyMintDevice::IKeyMintDevice, KeyMintHardwareInfo::KeyMintHardwareInfo,
    SecurityLevel::SecurityLevel,
};
use crate::keymaster::utils::get_interface_once;

const KEYMINT_V1: i32 = 100;
const KEYMINT_V2: i32 = 200;
const KEYMINT_V3: i32 = 300;
const KEYMINT_V4: i32 = 400;
const KEYMINT_V5: i32 = 500;
const KEYMINT_HAL_NAME: &str = "android.hardware.security.keymint";
const KEYMINT_DEVICE_INTERFACE: &str = "IKeyMintDevice";
const AOSP_AUTHOR_NAME: &str = "The Android Open Source Project";
const REMOTE_PROFILE_RETRY_INTERVAL: Duration = Duration::from_secs(2);
/// Qualcomm QTEE KeyMint supports 32 concurrent TEE operation slots (vs.
/// upstream `kmr_ta`'s 16-slot default). Matching this on QTI hosts keeps
/// 17-op concurrent probes alive while still pruning by 35 ops.
const QTI_TEE_MAX_OPERATIONS: usize = 32;
const QTI_KEYMINT_MARKER_PATHS: &[&str] = &[
    "/vendor/bin/hw/android.hardware.security.keymint-service-qti",
    "/vendor/etc/vintf/manifest/android.hardware.security.keymint-service-qti.xml",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct KeyMintHardwareProfile {
    pub version_number: i32,
    pub impl_name: String,
    pub author_name: String,
    pub unique_id: String,
    /// Operation limit reported by the mirrored implementation, if any.
    pub max_operations: Option<usize>,
    /// Whether this identity describes the relay-side KeyMint implementation.
    pub from_remote: bool,
}

pub(crate) fn strongbox_keymint_present() -> bool {
    static STRONGBOX_PRESENT: OnceLock<bool> = OnceLock::new();
    *STRONGBOX_PRESENT.get_or_init(detect_strongbox_keymint_present)
}

pub(crate) fn strongbox_feature_globally_hidden() -> bool {
    static STRONGBOX_FEATURE_CACHE: StrongboxFeatureCache = StrongboxFeatureCache::new();
    STRONGBOX_FEATURE_CACHE.is_globally_hidden_with(
        probe_strongbox_system_feature,
        mounted_strongbox_masked,
        monotonic_ms,
    )
}

pub(crate) fn strongbox_available() -> bool {
    !strongbox_feature_globally_hidden() && strongbox_keymint_present()
}

pub(crate) fn default_local_max_operations(security_level: SecurityLevel) -> Option<usize> {
    default_local_max_operations_with(security_level, resetprop::read_string_property, |path| {
        Path::new(path).exists()
    })
}

fn default_local_max_operations_with(
    security_level: SecurityLevel,
    read_property: impl Fn(&str) -> Option<String>,
    path_exists: impl Fn(&str) -> bool,
) -> Option<usize> {
    if security_level != SecurityLevel::TRUSTED_ENVIRONMENT {
        return None;
    }
    if is_qti_soc_with(&read_property, &path_exists) {
        Some(QTI_TEE_MAX_OPERATIONS)
    } else {
        None
    }
}

fn is_qti_soc_with(
    read_property: &impl Fn(&str) -> Option<String>,
    path_exists: &impl Fn(&str) -> bool,
) -> bool {
    if let Some(manufacturer) = read_property("ro.soc.manufacturer").and_then(clean_dynamic_value) {
        let lower = manufacturer.to_ascii_lowercase();
        if lower == "qti" || lower.contains("qualcomm") {
            return true;
        }
    }
    for prop in ["ro.hardware", "ro.boot.hardware"] {
        if let Some(value) = read_property(prop).and_then(clean_dynamic_value) {
            if value.eq_ignore_ascii_case("qcom") {
                return true;
            }
        }
    }
    for prop in ["ro.hardware.egl", "ro.hardware.vulkan"] {
        if let Some(value) = read_property(prop).and_then(clean_dynamic_value) {
            if value.to_ascii_lowercase().contains("adreno") {
                return true;
            }
        }
    }
    if let Some(platform) = read_property("ro.board.platform").and_then(clean_dynamic_value) {
        let lower = platform.to_ascii_lowercase();
        if ["msm", "sdm", "qcs", "apq"]
            .iter()
            .any(|prefix| lower.starts_with(prefix))
        {
            return true;
        }
    }
    QTI_KEYMINT_MARKER_PATHS
        .iter()
        .any(|path| path_exists(path))
}

fn probe_strongbox_system_feature() -> PmFeatureProbe {
    if !ProcessState::is_initialized() {
        return PmFeatureProbe::Unavailable;
    }
    let probe = kmr_common::capability_mask::probe_strongbox_system_feature();
    if probe == PmFeatureProbe::Resolved(false) {
        log::info!(
            "event=capability_mask feature={STRONGBOX_FEATURE} declared=false; disabling StrongBox KeyMint"
        );
    }
    probe
}

pub(crate) fn resolve_hardware_profile(security_level: SecurityLevel) -> KeyMintHardwareProfile {
    let version_number = probe_keymint_version_from_vintf(security_level)
        .unwrap_or_else(fallback_keymint_version_from_android);

    if security_level == SecurityLevel::TRUSTED_ENVIRONMENT && crate::remote::remote_enabled() {
        // The TA freezes its allowed AIDL version when this profile is returned.
        // Falling back to the local version after a transient boot-time network
        // failure would therefore make every later remote result fail identity
        // validation until the process is restarted.
        let mut attempts = 0_u64;
        loop {
            match crate::remote::startup_identity_profile() {
                Ok(remote) => {
                    let unique_id = derive_unique_id(
                        &remote.keymint_author,
                        &remote.keymint_name,
                        security_level,
                        remote.profile_version,
                    )
                    .unwrap_or_else(|| format!("remote-tee-keymint-{}", remote.interface_version));
                    log::info!(
                        "event=identity_profile local_keymint={} remote_profile={} remote_hardware={} remote_aidl={} remote_hash={} remote_strongbox={}",
                        version_number,
                        remote.profile_version,
                        remote.hardware_version,
                        remote.interface_version,
                        remote.interface_hash,
                        remote.has_strongbox
                    );
                    return KeyMintHardwareProfile {
                        version_number: remote.profile_version,
                        impl_name: remote.keymint_name,
                        author_name: remote.keymint_author,
                        unique_id,
                        max_operations: remote.max_operations,
                        from_remote: true,
                    };
                }
                Err(error) => {
                    attempts = attempts.saturating_add(1);
                    if !crate::remote::remote_enabled() {
                        log::warn!(
                            "event=identity_profile remote mode disabled while waiting for profile; using local profile {}",
                            version_number
                        );
                        break;
                    }
                    if attempts == 1 || attempts.is_multiple_of(10) {
                        log::warn!(
                            "event=identity_profile remote profile unavailable on attempt {attempts}: {error:#}; retrying in {} ms to avoid freezing a mismatched local profile",
                            REMOTE_PROFILE_RETRY_INTERVAL.as_millis()
                        );
                    }
                    thread::sleep(REMOTE_PROFILE_RETRY_INTERVAL);
                }
            }
        }
    }

    if let Some(profile) = resolve_property_profile_with(
        security_level,
        version_number,
        resetprop::read_string_property,
    ) {
        return profile;
    }

    match probe_system_keymint_hardware_info(security_level)
        .and_then(|info| profile_from_system_hardware_info(&info, security_level, version_number))
    {
        Ok(profile) => profile,
        Err(error) => {
            log::warn!("failed to resolve dynamic KeyMint hardware profile: {error:#}");
            fallback_profile(security_level, version_number)
        }
    }
}

fn detect_strongbox_keymint_present() -> bool {
    let security_level = SecurityLevel::STRONGBOX;
    if system_keymint_service_name(security_level).is_some_and(|service| {
        hub::is_declared(service) || keymint_instance_declared_in_vintf(security_level)
    }) {
        return true;
    }

    match probe_system_keymint_hardware_info(security_level)
        .and_then(|info| ensure_system_hardware_security_level(&info, security_level))
    {
        Ok(_) => true,
        Err(error) => {
            log::info!("optional StrongBox KeyMint HAL is not present: {error:#}");
            false
        }
    }
}

fn resolve_property_profile_with(
    security_level: SecurityLevel,
    version_number: i32,
    read_property: impl Fn(&str) -> Option<String>,
) -> Option<KeyMintHardwareProfile> {
    ["ro.product.vendor.", "ro.product."]
        .into_iter()
        .find_map(|prefix| {
            resolve_property_profile_from_namespace(
                prefix,
                security_level,
                version_number,
                &read_property,
            )
        })
}

fn resolve_property_profile_from_namespace(
    prefix: &str,
    security_level: SecurityLevel,
    version_number: i32,
    read_property: &impl Fn(&str) -> Option<String>,
) -> Option<KeyMintHardwareProfile> {
    let manufacturer = product_property(prefix, "manufacturer", read_property);
    let brand = product_property(prefix, "brand", read_property);
    let model = product_property(prefix, "model", read_property);
    let device = product_property(prefix, "device", read_property);
    let name = product_property(prefix, "name", read_property);

    let author_name = manufacturer.as_deref().or(brand.as_deref())?.to_string();
    let identity = device
        .as_deref()
        .or(name.as_deref())
        .or(model.as_deref())
        .or(brand.as_deref());
    let impl_name = build_impl_name(&author_name, identity, security_level);
    let unique_id = derive_unique_id(&author_name, &impl_name, security_level, version_number)?;

    Some(KeyMintHardwareProfile {
        max_operations: None,
        version_number,
        impl_name,
        author_name,
        unique_id,
        from_remote: false,
    })
}

fn product_property(
    prefix: &str,
    name: &str,
    read_property: &impl Fn(&str) -> Option<String>,
) -> Option<String> {
    read_property(&format!("{prefix}{name}")).and_then(clean_dynamic_value)
}

fn clean_dynamic_value(value: String) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }

    let lower = value.to_ascii_lowercase();
    if matches!(lower.as_str(), "unknown" | "unavailable" | "null" | "n/a") {
        return None;
    }

    Some(value.to_string())
}

fn build_impl_name(
    author_name: &str,
    identity: Option<&str>,
    security_level: SecurityLevel,
) -> String {
    let mut parts = vec![author_name.to_string()];
    if let Some(identity) = identity {
        if !identity
            .get(..author_name.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(author_name))
        {
            parts.push(identity.to_string());
        }
    }
    parts.push(security_level_label(security_level).to_string());
    parts.push("KeyMint".to_string());
    parts.join(" ")
}

fn probe_system_keymint_hardware_info(
    security_level: SecurityLevel,
) -> Result<KeyMintHardwareInfo> {
    let keymint = connect_system_keymint_device(security_level)?;
    let info = keymint
        .getHardwareInfo()
        .map_err(|status| anyhow!("getHardwareInfo from system KeyMint failed: {status}"))?;
    Ok(info)
}

pub(crate) fn connect_system_keymint_device(
    security_level: SecurityLevel,
) -> Result<Strong<dyn IKeyMintDevice>> {
    let service = system_keymint_service_name(security_level)
        .ok_or_else(|| anyhow!("unsupported security level for system KeyMint probe"))?;
    let keymint: Strong<dyn IKeyMintDevice> =
        get_interface_once(service).with_context(|| format!("connect {service}"))?;
    if keymint.as_binder().as_proxy().is_none() {
        bail!("system KeyMint service {service} resolved to a local binder");
    }
    Ok(keymint)
}

fn profile_from_system_hardware_info(
    info: &KeyMintHardwareInfo,
    security_level: SecurityLevel,
    version_number: i32,
) -> Result<KeyMintHardwareProfile> {
    ensure_system_hardware_security_level(info, security_level)?;

    let impl_name = clean_dynamic_value(info.keyMintName.clone())
        .ok_or_else(|| anyhow!("system KeyMint returned an empty implementation name"))?;
    let author_name = clean_dynamic_value(info.keyMintAuthorName.clone())
        .ok_or_else(|| anyhow!("system KeyMint returned an empty author name"))?;
    let unique_id = derive_unique_id(&author_name, &impl_name, security_level, version_number)
        .ok_or_else(|| anyhow!("failed to derive KeyMint unique id"))?;

    Ok(KeyMintHardwareProfile {
        max_operations: None,
        version_number,
        impl_name,
        author_name,
        unique_id,
        from_remote: false,
    })
}

fn ensure_system_hardware_security_level(
    info: &KeyMintHardwareInfo,
    security_level: SecurityLevel,
) -> Result<()> {
    if info.securityLevel != security_level {
        bail!(
            "system KeyMint security level mismatch: expected {:?}, got {:?}",
            security_level,
            info.securityLevel
        );
    }

    Ok(())
}

fn system_keymint_service_name(security_level: SecurityLevel) -> Option<&'static str> {
    match security_level {
        SecurityLevel::TRUSTED_ENVIRONMENT => {
            Some("android.hardware.security.keymint.IKeyMintDevice/default")
        }
        SecurityLevel::STRONGBOX => {
            Some("android.hardware.security.keymint.IKeyMintDevice/strongbox")
        }
        _ => None,
    }
}

fn probe_keymint_version_from_vintf(security_level: SecurityLevel) -> Option<i32> {
    let instance = security_level_instance(security_level)?;
    match kmr_common::vintf::resolve_aidl_hal_version(
        kmr_common::vintf::ManifestKind::Device,
        KEYMINT_HAL_NAME,
        KEYMINT_DEVICE_INTERFACE,
        instance,
    ) {
        Ok(Some(version)) => normalize_keymint_version(version).or_else(|| {
            log::warn!("unsupported KeyMint AIDL version {version} resolved from VINTF");
            None
        }),
        Ok(None) => None,
        Err(error) => {
            log::warn!("failed to resolve KeyMint AIDL version from VINTF: {error:#}");
            None
        }
    }
}

fn keymint_instance_declared_in_vintf(security_level: SecurityLevel) -> bool {
    let Some(instance) = security_level_instance(security_level) else {
        return false;
    };
    match kmr_common::vintf::resolve_aidl_hal_version(
        kmr_common::vintf::ManifestKind::Device,
        KEYMINT_HAL_NAME,
        KEYMINT_DEVICE_INTERFACE,
        instance,
    ) {
        Ok(Some(_)) => true,
        Ok(None) => false,
        Err(error) => {
            log::warn!("failed to resolve KeyMint instance from VINTF: {error:#}");
            false
        }
    }
}

fn fallback_keymint_version_from_android() -> i32 {
    match kmr_common::android_version::android_major_version() {
        Some(version) if version >= 17 => KEYMINT_V5,
        Some(16) => KEYMINT_V4,
        Some(14 | 15) => KEYMINT_V3,
        Some(13) => KEYMINT_V2,
        Some(12) => KEYMINT_V1,
        _ => KEYMINT_V4,
    }
}

fn normalize_keymint_version(version: i32) -> Option<i32> {
    match version {
        1..=5 => Some(version * 100),
        KEYMINT_V1 | KEYMINT_V2 | KEYMINT_V3 | KEYMINT_V4 | KEYMINT_V5 => Some(version),
        _ => None,
    }
}

fn fallback_profile(security_level: SecurityLevel, version_number: i32) -> KeyMintHardwareProfile {
    let line = version_number / 100;
    let sec_label = security_level_label(security_level);
    KeyMintHardwareProfile {
        version_number,
        impl_name: format!("Android {sec_label} KeyMint {line}"),
        author_name: AOSP_AUTHOR_NAME.to_string(),
        unique_id: format!("android-{sec_label}-keymint-{line}"),
        max_operations: None,
        from_remote: false,
    }
}

fn derive_unique_id(
    author_name: &str,
    impl_name: &str,
    security_level: SecurityLevel,
    version_number: i32,
) -> Option<String> {
    let input = format!("{author_name}\n{impl_name}\n{security_level:?}\n{version_number}");
    let digest = OmmegaSha256 {}.hash(input.as_bytes()).ok()?;
    let digest = hex::encode(&digest[..6]);
    Some(format!(
        "keymint-{}-{}-{digest}",
        security_level_slug(security_level),
        version_number / 100
    ))
}

fn security_level_instance(security_level: SecurityLevel) -> Option<&'static str> {
    match security_level {
        SecurityLevel::TRUSTED_ENVIRONMENT => Some("default"),
        SecurityLevel::STRONGBOX => Some("strongbox"),
        _ => None,
    }
}

fn security_level_label(security_level: SecurityLevel) -> &'static str {
    match security_level {
        SecurityLevel::TRUSTED_ENVIRONMENT => "TEE",
        SecurityLevel::STRONGBOX => "StrongBox",
        SecurityLevel::SOFTWARE => "Software",
        _ => "Unknown",
    }
}

fn security_level_slug(security_level: SecurityLevel) -> &'static str {
    match security_level {
        SecurityLevel::TRUSTED_ENVIRONMENT => "tee",
        SecurityLevel::STRONGBOX => "strongbox",
        SecurityLevel::SOFTWARE => "software",
        _ => "unknown",
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn property_reader<'a>(
        values: &'a HashMap<&'a str, &'a str>,
    ) -> impl Fn(&str) -> Option<String> + 'a {
        move |name| values.get(name).map(|value| value.to_string())
    }

    #[test]
    fn property_profile_prefers_vendor_properties() {
        let values = HashMap::from([
            ("ro.product.manufacturer", "ProductCorp"),
            ("ro.product.brand", "ProductBrand"),
            ("ro.product.vendor.brand", "VendorCorp"),
            ("ro.product.model", "ProductModel"),
            ("ro.product.vendor.device", "VendorDevice"),
        ]);

        let profile = resolve_property_profile_with(
            SecurityLevel::TRUSTED_ENVIRONMENT,
            KEYMINT_V4,
            property_reader(&values),
        )
        .unwrap();

        assert_eq!(profile.author_name, "VendorCorp");
        assert_eq!(profile.impl_name, "VendorCorp VendorDevice TEE KeyMint");
        assert_eq!(profile.version_number, KEYMINT_V4);
    }

    #[test]
    fn property_profile_prefers_device_over_model_and_name() {
        let values = HashMap::from([
            ("ro.product.vendor.brand", "Pixel"),
            ("ro.product.vendor.name", "pixel-9-pro"),
            ("ro.product.vendor.model", "Pixel 9 Pro XL"),
            ("ro.product.vendor.device", "akita"),
        ]);

        let profile = resolve_property_profile_with(
            SecurityLevel::STRONGBOX,
            KEYMINT_V4,
            property_reader(&values),
        )
        .unwrap();

        assert_eq!(profile.author_name, "Pixel");
        assert_eq!(profile.impl_name, "Pixel akita StrongBox KeyMint");
    }

    #[test]
    fn fallback_profile_preserves_legacy_strings() {
        let tee = fallback_profile(SecurityLevel::TRUSTED_ENVIRONMENT, KEYMINT_V4);
        let strongbox = fallback_profile(SecurityLevel::STRONGBOX, KEYMINT_V4);

        assert_eq!(tee.impl_name, "Android TEE KeyMint 4");
        assert_eq!(tee.author_name, AOSP_AUTHOR_NAME);
        assert_eq!(tee.unique_id, "android-TEE-keymint-4");
        assert_eq!(strongbox.impl_name, "Android StrongBox KeyMint 4");
        assert_eq!(strongbox.author_name, AOSP_AUTHOR_NAME);
        assert_eq!(strongbox.unique_id, "android-StrongBox-keymint-4");
    }

    #[test]
    fn unique_id_is_stable_ascii_bounded_and_security_level_specific() {
        let values = HashMap::from([
            ("ro.product.vendor.manufacturer", "Google"),
            ("ro.product.vendor.model", "Pixel 9"),
        ]);
        let tee = resolve_property_profile_with(
            SecurityLevel::TRUSTED_ENVIRONMENT,
            KEYMINT_V4,
            property_reader(&values),
        )
        .unwrap();
        let tee_again = resolve_property_profile_with(
            SecurityLevel::TRUSTED_ENVIRONMENT,
            KEYMINT_V4,
            property_reader(&values),
        )
        .unwrap();
        let strongbox = resolve_property_profile_with(
            SecurityLevel::STRONGBOX,
            KEYMINT_V4,
            property_reader(&values),
        )
        .unwrap();

        assert_eq!(tee.unique_id, tee_again.unique_id);
        assert_ne!(tee.unique_id, strongbox.unique_id);
        assert!(tee.unique_id.len() <= 32);
        assert!(strongbox.unique_id.len() <= 32);
        assert!(tee.unique_id.is_ascii());
        assert!(strongbox.unique_id.is_ascii());
    }

    #[test]
    fn keymint_version_normalization_allows_known_versions_only() {
        assert_eq!(normalize_keymint_version(1), Some(100));
        assert_eq!(normalize_keymint_version(4), Some(400));
        assert_eq!(normalize_keymint_version(100), Some(100));
        assert_eq!(normalize_keymint_version(400), Some(400));
        assert_eq!(normalize_keymint_version(999), None);
    }

    #[test]
    fn android_major_version_uses_sdk_when_release_is_codename() {
        let values = HashMap::from([
            ("ro.build.version.release_or_codename", "Baklava"),
            ("ro.build.version.sdk", "36"),
        ]);

        assert_eq!(
            kmr_common::android_version::android_major_version_with(property_reader(&values)),
            Some(16)
        );
    }

    #[test]
    fn system_hardware_info_keeps_canonical_version() {
        let info = KeyMintHardwareInfo {
            versionNumber: 999,
            securityLevel: SecurityLevel::TRUSTED_ENVIRONMENT,
            keyMintName: "VendorKeyMint".to_string(),
            keyMintAuthorName: "Vendor".to_string(),
            timestampTokenRequired: false,
        };

        let profile = profile_from_system_hardware_info(
            &info,
            SecurityLevel::TRUSTED_ENVIRONMENT,
            KEYMINT_V4,
        )
        .unwrap();

        assert_eq!(profile.version_number, KEYMINT_V4);
        assert_eq!(profile.impl_name, "VendorKeyMint");
        assert_eq!(profile.author_name, "Vendor");
    }

    #[test]
    fn system_hardware_info_rejects_empty_names_and_mismatched_security_level() {
        let empty = KeyMintHardwareInfo {
            versionNumber: 4,
            securityLevel: SecurityLevel::TRUSTED_ENVIRONMENT,
            keyMintName: " ".to_string(),
            keyMintAuthorName: "Vendor".to_string(),
            timestampTokenRequired: false,
        };
        assert!(profile_from_system_hardware_info(
            &empty,
            SecurityLevel::TRUSTED_ENVIRONMENT,
            KEYMINT_V4
        )
        .is_err());

        let mismatched = KeyMintHardwareInfo {
            keyMintName: "VendorKeyMint".to_string(),
            keyMintAuthorName: "Vendor".to_string(),
            securityLevel: SecurityLevel::STRONGBOX,
            ..empty
        };
        assert!(profile_from_system_hardware_info(
            &mismatched,
            SecurityLevel::TRUSTED_ENVIRONMENT,
            KEYMINT_V4
        )
        .is_err());
    }

    #[test]
    fn system_hardware_presence_only_checks_security_level() {
        let info = KeyMintHardwareInfo {
            versionNumber: 999,
            securityLevel: SecurityLevel::STRONGBOX,
            keyMintName: String::new(),
            keyMintAuthorName: String::new(),
            timestampTokenRequired: false,
        };

        assert!(ensure_system_hardware_security_level(&info, SecurityLevel::STRONGBOX).is_ok());
        assert!(
            profile_from_system_hardware_info(&info, SecurityLevel::STRONGBOX, KEYMINT_V4).is_err()
        );
    }

    #[test]
    fn qti_soc_defaults_tee_to_32_operations_and_preserves_strongbox_and_non_qti() {
        let qti_manufacturer = HashMap::from([("ro.soc.manufacturer", "QTI")]);
        assert_eq!(
            default_local_max_operations_with(
                SecurityLevel::TRUSTED_ENVIRONMENT,
                property_reader(&qti_manufacturer),
                |_| false,
            ),
            Some(32)
        );
        assert_eq!(
            default_local_max_operations_with(
                SecurityLevel::STRONGBOX,
                property_reader(&qti_manufacturer),
                |_| false,
            ),
            None
        );

        let qcom_hw = HashMap::from([("ro.hardware", "qcom")]);
        assert_eq!(
            default_local_max_operations_with(
                SecurityLevel::TRUSTED_ENVIRONMENT,
                property_reader(&qcom_hw),
                |_| false,
            ),
            Some(32)
        );

        let adreno_gpu = HashMap::from([("ro.hardware.vulkan", "adreno")]);
        assert_eq!(
            default_local_max_operations_with(
                SecurityLevel::TRUSTED_ENVIRONMENT,
                property_reader(&adreno_gpu),
                |_| false,
            ),
            Some(32)
        );

        let mtk = HashMap::from([
            ("ro.soc.manufacturer", "Mediatek"),
            ("ro.hardware", "mt6769"),
            ("ro.board.platform", "mt6768"),
        ]);
        assert_eq!(
            default_local_max_operations_with(
                SecurityLevel::TRUSTED_ENVIRONMENT,
                property_reader(&mtk),
                |_| false,
            ),
            None
        );
        assert_eq!(
            default_local_max_operations_with(
                SecurityLevel::TRUSTED_ENVIRONMENT,
                property_reader(&mtk),
                |path| path == QTI_KEYMINT_MARKER_PATHS[0],
            ),
            Some(32)
        );
    }
}
