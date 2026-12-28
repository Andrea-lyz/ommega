//! Relay support: a self-contained, minimal bridge to the *real* hardware TEE.
//!
//! This module gathers the few primitives that the relay / attest_proxy /
//! tee_ops forwarding path needs in order to talk to the real on-device
//! keymint HAL, **without** pulling in the rest of the (software) keystore
//! stack:
//!
//!   * `get_system_keymint` / `clear_system_keymint` — connect (and cache) the
//!     real TEE `IKeyMintDevice` binder proxy;
//!   * `key_params_to_aidl` — convert `kmr_wire::KeyParam` (the canonical,
//!     wire-format key parameters) into the AIDL `KeyParameter` list the real
//!     HAL understands;
//!   * the `KEY_MINT_V*` HAL version constants;
//!   * `get_interface_once` — the cached service lookup helper.
//!
//! Everything here depends only on AIDL-generated keymint types and `rsbinder`,
//! so this module can survive on its own if the software keystore modules are
//! removed.

use std::{
    cell::RefCell,
    collections::HashMap,
    sync::atomic::{AtomicU64, Ordering},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use anyhow::{Context, Result};
use kmr_wire::keymint::{ErrorCode, KeyParam};
use log::error;
use rsbinder::{hub, DeathRecipient, FromIBinder, StatusCode, Strong, WIBinder};

use crate::android::hardware::security::keymint::{
    Algorithm::Algorithm, EcCurve::EcCurve, HardwareAuthenticatorType::HardwareAuthenticatorType,
    IKeyMintDevice::IKeyMintDevice,
    KeyCharacteristics::KeyCharacteristics as AidlKeyCharacteristics, KeyOrigin::KeyOrigin,
    KeyParameter::KeyParameter as KmKeyParameter, KeyParameterValue::KeyParameterValue,
    KeyPurpose::KeyPurpose, MlDsaVariant::MlDsaVariant as AidlMlDsaVariant, Tag::Tag,
};

// ---------------------------------------------------------------------------
// HAL version constants (previously defined on `KeyMintDevice`).
// ---------------------------------------------------------------------------

pub const KEY_MINT_V3: i32 = 300;
pub const KEY_MINT_V4: i32 = 400;
pub const KEY_MINT_V5: i32 = 500;

// ---------------------------------------------------------------------------
// Service lookup.
// ---------------------------------------------------------------------------

/// Performs a single `getService` lookup for the named binder service without
/// inheriting version-dependent wait behaviour.  Mirrors the implementation in
/// `keymaster/utils.rs` so the relay path does not depend on it.
///
/// A transport or permission failure keeps its own `StatusCode` instead of
/// being collapsed into `NameNotFound`: this text is the only diagnostic the
/// server ever sees (it is stored verbatim as the device's `tee_error`), so
/// "service manager unreachable" and "SELinux denied find" must stay
/// distinguishable from "no such service registered".
pub(crate) fn get_interface_once<T: FromIBinder + ?Sized>(
    name: &str,
) -> Result<Strong<T>, StatusCode> {
    match hub::try_get_service(name) {
        Ok(Some(binder)) => FromIBinder::try_from(binder),
        Ok(None) => Err(StatusCode::NameNotFound),
        Err(code) => {
            log::warn!("getService('{name}') failed: {code:?}");
            Err(code)
        }
    }
}

// ---------------------------------------------------------------------------
// Diagnostics: what does this device actually expose?
// ---------------------------------------------------------------------------

/// Service names of the AIDL KeyMint/Keymaster interfaces currently registered
/// with the system service manager, as `ShortInterface/instance` pairs
/// (for example `IKeyMintDevice/default`).
fn keymint_aidl_instances() -> Vec<String> {
    // `listServices(dumpPriority)` filters by a dump-priority bitmask on some
    // releases (where 0 means "everything") and returns all of them on others;
    // retry with all three priority bits so neither behaviour yields an empty
    // and therefore misleading list.
    let mut all = hub::list_services(0);
    if all.is_empty() {
        all = hub::list_services(0x7);
    }
    let mut out: Vec<String> = all
        .into_iter()
        .filter_map(|full| {
            let (iface, instance) = full.split_once('/')?;
            let short = iface.rsplit('.').next()?;
            if short.contains("IKeyMint") || short.contains("IKeymaster") {
                Some(format!("{short}/{instance}"))
            } else {
                None
            }
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

/// HIDL keymaster versions whose *client* library is present on the device
/// (`android.hardware.keymaster@4.1.so` and friends). A device that predates
/// AIDL KeyMint ships only these, in which case no amount of `getService`
/// retrying will ever find `IKeyMintDevice` - it simply does not exist there.
fn hidl_keymaster_versions() -> Vec<String> {
    const DIRS: [&str; 4] = [
        "/vendor/lib64",
        "/vendor/lib",
        "/system/lib64",
        "/system/lib",
    ];
    let mut out = Vec::new();
    for dir in DIRS {
        // Unreadable directories (SELinux, missing partition) are expected on
        // some devices and simply contribute nothing.
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if let Some(version) = name
                .strip_prefix("android.hardware.keymaster@")
                .and_then(|rest| rest.strip_suffix(".so"))
            {
                out.push(version.to_string());
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// Joins at most `max` entries, keeping the result short enough to survive the
/// server's truncation of the failure text.
fn join_capped(items: &[String], max: usize, max_chars: usize) -> String {
    if items.is_empty() {
        return "-".to_string();
    }
    let mut text: String = items
        .iter()
        .take(max)
        .cloned()
        .collect::<Vec<_>>()
        .join(",");
    if items.len() > max {
        text.push_str(",+");
    }
    if text.chars().count() > max_chars {
        text = text.chars().take(max_chars).collect();
        text.push('~');
    }
    text
}

/// One-line description of the KeyMint/Keymaster situation on this device,
/// appended to lookup failures: is the service declared in the VINTF manifest,
/// which AIDL instances are actually registered, and does the device ship HIDL
/// keymaster client libraries (an AIDL-KeyMint-less legacy device).
///
/// The probe issues service-manager queries, lists services and scans four
/// HIDL directories; a device's failure reason does not change from request to
/// request, so the result is cached for ten seconds.
const DIAGNOSIS_TTL: Duration = Duration::from_secs(10);

pub fn keymint_diagnosis(service: &str) -> String {
    static CACHE: Mutex<Option<(Instant, String, String)>> = Mutex::new(None);
    {
        let guard = CACHE
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((stamp, cached_service, text)) = guard.as_ref() {
            if cached_service == service && stamp.elapsed() < DIAGNOSIS_TTL {
                return text.clone();
            }
        }
    }
    let text = format!(
        "decl={} aidl={} hidl_km={}",
        hub::is_declared(service),
        join_capped(&keymint_aidl_instances(), 2, 60),
        join_capped(&hidl_keymaster_versions(), 2, 24),
    );
    let mut guard = CACHE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    *guard = Some((Instant::now(), service.to_string(), text.clone()));
    text
}

// ---------------------------------------------------------------------------
// Real TEE keymint proxy (cached).
// ---------------------------------------------------------------------------

/// Global generation counter for keymint cache invalidation.  Incremented
/// whenever a service death is detected, so every thread's thread-local cache
/// is invalidated on the next `get_system_keymint` call.
static KEYMINT_CACHE_GEN: AtomicU64 = AtomicU64::new(0);

/// Read-only invalidation epoch for data sampled from the cached HAL. This does
/// not connect to a service or prove that any version property was accepted.
pub fn keymint_cache_generation() -> u64 {
    KEYMINT_CACHE_GEN.load(Ordering::Acquire)
}

thread_local! {
    static SYSTEM_KEYMINT_CACHE: RefCell<Option<HashMap<&'static str, Strong<dyn IKeyMintDevice>>>> =
        const { RefCell::new(None) };
    static SYSTEM_KEYMINT_DEATH: RefCell<Option<HashMap<&'static str, Arc<dyn DeathRecipient>>>> =
        const { RefCell::new(None) };
    /// Thread-local snapshot of KEYMINT_CACHE_GEN at last cache build.
    static KEYMINT_CACHE_LOCAL_GEN: RefCell<u64> = const { RefCell::new(0) };
}

struct SystemKeymintDeath {
    service: &'static str,
}

impl DeathRecipient for SystemKeymintDeath {
    fn binder_died(&self, _who: &WIBinder) {
        clear_system_keymint(self.service);
        log::warn!(
            "system KeyMint verifier service {} died; cache cleared",
            self.service
        );
    }
}

/// Connects to the real hardware keymint HAL for the given service name
/// (e.g. `android.hardware.security.keymint.IKeyMintDevice/default`), caching
/// the proxy and watching for death.
///
/// The cache is thread-local but invalidated globally: when any thread detects
/// a binder death it bumps a global generation counter, and the next call on
/// *any* thread rebuilds its own cache from scratch.
pub fn get_system_keymint(service: &'static str) -> Result<Strong<dyn IKeyMintDevice>> {
    // Fast path: check global generation against thread-local snapshot.
    // If they differ, the cache is stale (some thread observed a death).
    let global_gen = KEYMINT_CACHE_GEN.load(Ordering::Acquire);
    let stale = KEYMINT_CACHE_LOCAL_GEN.with(|g| *g.borrow() != global_gen);
    if stale {
        clear_thread_local_keymint();
        KEYMINT_CACHE_LOCAL_GEN.with(|g| *g.borrow_mut() = global_gen);
    }

    SYSTEM_KEYMINT_CACHE.with(|cache| {
        if let Some(keymint) = cache
            .borrow()
            .as_ref()
            .and_then(|services| services.get(service).cloned())
        {
            return Ok(keymint);
        }

        let keymint: Strong<dyn IKeyMintDevice> = get_interface_once(service)
            .with_context(|| format!("connect {service} ({})", keymint_diagnosis(service)))?;
        let recipient: Arc<dyn DeathRecipient> = Arc::new(SystemKeymintDeath { service });
        keymint
            .as_binder()
            .link_to_death(Arc::downgrade(&recipient))
            .with_context(|| format!("watch {service} death"))?;
        SYSTEM_KEYMINT_DEATH.with(|death| {
            death
                .borrow_mut()
                .get_or_insert_with(HashMap::new)
                .insert(service, recipient);
        });
        cache
            .borrow_mut()
            .get_or_insert_with(HashMap::new)
            .insert(service, keymint.clone());
        Ok(keymint)
    })
}

/// Clears the current thread's keymint cache and death recipients.
fn clear_thread_local_keymint() {
    SYSTEM_KEYMINT_CACHE.with(|cache| {
        *cache.borrow_mut() = None;
    });
    SYSTEM_KEYMINT_DEATH.with(|death| {
        *death.borrow_mut() = None;
    });
}

/// Drops the cached proxy (and death recipient) for `service` across all
/// threads by bumping the global generation counter.  Each thread will
/// rebuild its own cache lazily on the next `get_system_keymint` call.
pub fn clear_system_keymint(_service: &'static str) {
    // Bump the global generation so every thread invalidates its cache on
    // the next lookup.  We pass the service name for logging clarity but
    // invalidate all services — the cost of a full rebuild per thread is
    // negligible compared to a dead binder proxy, and keeping the logic
    // simple (single counter) avoids per-service atomic bookkeeping.
    KEYMINT_CACHE_GEN.fetch_add(1, Ordering::Release);
    log::warn!("system KeyMint cache invalidated (generation bumped); all threads will reconnect on next use");
}

// ---------------------------------------------------------------------------
// KeyMint error-code extraction & HAL version probing.
// ---------------------------------------------------------------------------

/// Extracts a KeyMint `ErrorCode` from a binder `Status` when it carries a
/// service-specific error (the convention AOSP `map_km_error` uses). Returns
/// `None` for non-service-specific failures so callers can tell e.g. -74
/// (ATTESTATION_KEYS_NOT_PROVISIONED) from a generic binder error.
pub fn extract_km_error_code(status: &rsbinder::Status) -> Option<i32> {
    if status.exception_code() == rsbinder::ExceptionCode::ServiceSpecific {
        let se = status.service_specific_error();
        if se < 0 {
            return Some(se);
        }
    }
    None
}

/// Preserve HAL business errors through anyhow contexts without parsing log text.
#[derive(Debug)]
struct KeyMintFailure(i32);

impl std::fmt::Display for KeyMintFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[km_error={}]", self.0)
    }
}

impl std::error::Error for KeyMintFailure {}

/// Build a typed KeyMint business error for relay-side validation failures
/// that happen before a HAL call (for example an unsupported algorithm token).
/// Keeping the same carrier as HAL errors preserves the numeric code through
/// B -> server -> A without parsing diagnostic text.
pub fn keymint_error(code: ErrorCode, context: impl Into<String>) -> anyhow::Error {
    anyhow::Error::new(KeyMintFailure(code as i32)).context(context.into())
}

pub fn keymint_status_error(status: &rsbinder::Status, context: &str) -> anyhow::Error {
    let message = format!("{context}: {status}");
    match extract_km_error_code(status) {
        Some(code) => anyhow::Error::new(KeyMintFailure(code)).context(message),
        None => anyhow::anyhow!(message),
    }
}

/// The optional numeric field is additive: old relay servers still see `error`.
pub fn relay_error_result(error: &anyhow::Error) -> serde_json::Value {
    let mut result = serde_json::json!({ "error": format!("{error:#}") });
    if let Some(code) = error.downcast_ref::<KeyMintFailure>() {
        result["keymint_error_code"] = serde_json::json!(code.0);
    }
    result
}

/// Probes the real KeyMint HAL for its implementation version via
/// `getHardwareInfo()` instead of assuming V5. A StrongBox HAL may only
/// implement KeyMint V2/V3; encoding parameters for a newer version can
/// cause version-mismatch errors that look like "not supported".
/// Falls back to `KEY_MINT_V5` if the probe itself fails.
pub fn probe_keymint_version(keymint: &Strong<dyn IKeyMintDevice>) -> i32 {
    match keymint.getHardwareInfo() {
        Ok(info) => {
            let normalized = normalize_keymint_version(info.versionNumber);
            log::info!(
                "KeyMint HAL: versionNumber={} normalized={} securityLevel={:?} name={}",
                info.versionNumber,
                normalized,
                info.securityLevel,
                info.keyMintName
            );
            normalized
        }
        Err(status) => {
            log::warn!("getHardwareInfo failed: {status:?}; falling back to KEY_MINT_V5");
            KEY_MINT_V5
        }
    }
}

pub fn normalize_keymint_version(version: i32) -> i32 {
    match version {
        1..=5 => version * 100,
        100 | 200 | KEY_MINT_V3 | KEY_MINT_V4 | KEY_MINT_V5 => version,
        _ => {
            log::warn!("unknown KeyMint version {version}; using v5 parameter encoding");
            KEY_MINT_V5
        }
    }
}

// ---------------------------------------------------------------------------
// Key parameter conversion (kmr_wire::KeyParam -> AIDL KeyParameter).
// ---------------------------------------------------------------------------

pub fn key_params_to_aidl(params: &[KeyParam], km_dev_version: i32) -> Result<Vec<KmKeyParameter>> {
    params
        .iter()
        .cloned()
        .map(|param| key_param_to_aidl(param, km_dev_version))
        .collect()
}

pub fn key_param_to_aidl(kp: KeyParam, km_dev_version: i32) -> Result<KmKeyParameter> {
    use kmr_wire::{keymint::KeyParam as KP, KeySizeInBits};
    let mut tag = Tag(kp.tag() as i32);
    let value = match kp {
        KP::Purpose(v) => KeyParameterValue::KeyPurpose(KeyPurpose(v as i32)),
        KP::Algorithm(v) => KeyParameterValue::Algorithm(Algorithm(v as i32)),
        KP::KeySize(KeySizeInBits(v)) => KeyParameterValue::Integer(v as i32),
        KP::BlockMode(v) => KeyParameterValue::BlockMode(
            crate::android::hardware::security::keymint::BlockMode::BlockMode(v as i32),
        ),
        KP::Digest(v) => KeyParameterValue::Digest(
            crate::android::hardware::security::keymint::Digest::Digest(v as i32),
        ),
        KP::Padding(v) => KeyParameterValue::PaddingMode(
            crate::android::hardware::security::keymint::PaddingMode::PaddingMode(v as i32),
        ),
        KP::CallerNonce => KeyParameterValue::BoolValue(true),
        KP::MinMacLength(v) => KeyParameterValue::Integer(v as i32),
        KP::EcCurve(v) => KeyParameterValue::EcCurve(EcCurve(v as i32)),
        KP::MlDsaVariant(v) if km_dev_version < KEY_MINT_V5 => {
            error!("TA emitted ML_DSA_VARIANT tag but HAL v5 is not supported");
            tag = Tag::INVALID;
            KeyParameterValue::Integer(v as i32)
        }
        KP::MlDsaVariant(v) => KeyParameterValue::MlDsaVariant(AidlMlDsaVariant(v as i32)),
        KP::RsaPublicExponent(kmr_wire::RsaExponent(v)) => KeyParameterValue::LongInteger(v as i64),
        KP::IncludeUniqueId => KeyParameterValue::BoolValue(true),
        KP::RsaOaepMgfDigest(v) => KeyParameterValue::Digest(
            crate::android::hardware::security::keymint::Digest::Digest(v as i32),
        ),
        KP::BootloaderOnly
        | KP::RollbackResistance
        | KP::EarlyBootOnly
        | KP::NoAuthRequired
        | KP::AllowWhileOnBody
        | KP::TrustedUserPresenceRequired
        | KP::TrustedConfirmationRequired
        | KP::UnlockedDeviceRequired
        | KP::DeviceUniqueAttestation
        | KP::StorageKey
        | KP::ResetSinceIdRotation => KeyParameterValue::BoolValue(true),
        KP::ActiveDatetime(v)
        | KP::OriginationExpireDatetime(v)
        | KP::UsageExpireDatetime(v)
        | KP::CreationDatetime(v)
        | KP::CertificateNotBefore(v)
        | KP::CertificateNotAfter(v) => KeyParameterValue::DateTime(v.ms_since_epoch),
        KP::MaxUsesPerBoot(v)
        | KP::UsageCountLimit(v)
        | KP::UserId(v)
        | KP::AuthTimeout(v)
        | KP::OsVersion(v)
        | KP::OsPatchlevel(v)
        | KP::VendorPatchlevel(v)
        | KP::BootPatchlevel(v)
        | KP::MacLength(v)
        | KP::MaxBootLevel(v) => KeyParameterValue::Integer(v as i32),
        KP::UserAuthType(v) => {
            KeyParameterValue::HardwareAuthenticatorType(HardwareAuthenticatorType(v as i32))
        }
        KP::UserSecureId(v) => KeyParameterValue::LongInteger(v as i64),
        KP::ApplicationId(v)
        | KP::ApplicationData(v)
        | KP::RootOfTrust(v)
        | KP::AttestationChallenge(v)
        | KP::AttestationApplicationId(v)
        | KP::AttestationIdBrand(v)
        | KP::AttestationIdDevice(v)
        | KP::AttestationIdProduct(v)
        | KP::AttestationIdSerial(v)
        | KP::AttestationIdImei(v)
        | KP::AttestationIdMeid(v)
        | KP::AttestationIdManufacturer(v)
        | KP::AttestationIdModel(v)
        | KP::Nonce(v)
        | KP::CertificateSerial(v)
        | KP::CertificateSubject(v) => KeyParameterValue::Blob(v),
        KP::AttestationIdSecondImei(v) if km_dev_version < KEY_MINT_V3 => {
            error!("TA emitted ATTESTATION_ID_SECOND_IMEI tag but HAL v3 is not supported");
            tag = Tag::INVALID;
            KeyParameterValue::Blob(v)
        }
        KP::AttestationIdSecondImei(v) => KeyParameterValue::Blob(v),
        KP::ModuleHash(v) if km_dev_version < KEY_MINT_V4 => {
            error!("TA emitted MODULE_HASH tag but HAL v4 is not supported");
            tag = Tag::INVALID;
            KeyParameterValue::Blob(v)
        }
        KP::ModuleHash(v) => KeyParameterValue::Blob(v),
        KP::Origin(v) => KeyParameterValue::Origin(KeyOrigin(v as i32)),
    };

    Ok(KmKeyParameter { tag, value })
}

pub fn key_characteristics_from_aidl(
    chars: &[AidlKeyCharacteristics],
) -> Result<Vec<kmr_wire::keymint::KeyCharacteristics>> {
    use kmr_wire::keymint::{KeyCharacteristics as KmKeyCharacteristics, SecurityLevel as KmSl};
    let mut out = Vec::with_capacity(chars.len());
    for entry in chars {
        let security_level = KmSl::try_from(entry.securityLevel.0)
            .map_err(|_| anyhow::anyhow!("unsupported security level {}", entry.securityLevel.0))?;
        let mut authorizations = Vec::with_capacity(entry.authorizations.len());
        for param in &entry.authorizations {
            if let Some(converted) = key_param_from_aidl(param)? {
                authorizations.push(converted);
            }
        }
        out.push(KmKeyCharacteristics {
            security_level,
            authorizations,
        });
    }
    Ok(out)
}

pub fn key_param_from_aidl(param: &KmKeyParameter) -> Result<Option<KeyParam>> {
    use kmr_wire::keymint::{
        Algorithm as KmAlg, BlockMode as KmBm, DateTime as KmDt, Digest as KmDig, EcCurve as KmEc,
        KeyOrigin as KmOrigin, KeyPurpose as KmPurpose, MlDsaVariant as KmMlDsa,
        PaddingMode as KmPad, Tag as KmTag,
    };
    use kmr_wire::{KeySizeInBits, RsaExponent};

    let Ok(tag) = KmTag::try_from(param.tag.0) else {
        log::debug!("skipping unknown KeyMint tag 0x{:x}", param.tag.0);
        return Ok(None);
    };
    let mismatch = || anyhow::anyhow!("tag {tag:?} has unexpected AIDL value {:?}", param.value);
    let as_int = || match param.value {
        KeyParameterValue::Integer(v) => Ok(v),
        _ => Err(mismatch()),
    };
    let as_long = || match param.value {
        KeyParameterValue::LongInteger(v) => Ok(v),
        _ => Err(mismatch()),
    };
    let as_date = || match param.value {
        KeyParameterValue::DateTime(v) => Ok(KmDt { ms_since_epoch: v }),
        _ => Err(mismatch()),
    };
    let as_blob = || match &param.value {
        KeyParameterValue::Blob(v) => Ok(v.clone()),
        _ => Err(mismatch()),
    };
    let as_bool = || match param.value {
        KeyParameterValue::BoolValue(v) => Ok(v),
        _ => Err(mismatch()),
    };

    let kp = match tag {
        KmTag::Invalid => return Ok(None),
        KmTag::Purpose => match param.value {
            KeyParameterValue::KeyPurpose(v) => KmPurpose::try_from(v.0)
                .map(KeyParam::Purpose)
                .map_err(|_| anyhow::anyhow!("unknown KeyPurpose {}", v.0))?,
            _ => return Err(mismatch()),
        },
        KmTag::Algorithm => match param.value {
            KeyParameterValue::Algorithm(v) => KmAlg::try_from(v.0)
                .map(KeyParam::Algorithm)
                .map_err(|_| anyhow::anyhow!("unknown Algorithm {}", v.0))?,
            _ => return Err(mismatch()),
        },
        KmTag::KeySize => KeyParam::KeySize(KeySizeInBits(as_int()? as u32)),
        KmTag::BlockMode => match param.value {
            KeyParameterValue::BlockMode(v) => KmBm::try_from(v.0)
                .map(KeyParam::BlockMode)
                .map_err(|_| anyhow::anyhow!("unknown BlockMode {}", v.0))?,
            _ => return Err(mismatch()),
        },
        KmTag::Digest => match param.value {
            KeyParameterValue::Digest(v) => KmDig::try_from(v.0)
                .map(KeyParam::Digest)
                .map_err(|_| anyhow::anyhow!("unknown Digest {}", v.0))?,
            _ => return Err(mismatch()),
        },
        KmTag::Padding => match param.value {
            KeyParameterValue::PaddingMode(v) => KmPad::try_from(v.0)
                .map(KeyParam::Padding)
                .map_err(|_| anyhow::anyhow!("unknown PaddingMode {}", v.0))?,
            _ => return Err(mismatch()),
        },
        KmTag::CallerNonce => {
            if !as_bool()? {
                return Ok(None);
            }
            KeyParam::CallerNonce
        }
        KmTag::MinMacLength => KeyParam::MinMacLength(as_int()? as u32),
        KmTag::EcCurve => match param.value {
            KeyParameterValue::EcCurve(v) => KmEc::try_from(v.0)
                .map(KeyParam::EcCurve)
                .map_err(|_| anyhow::anyhow!("unknown EcCurve {}", v.0))?,
            _ => return Err(mismatch()),
        },
        KmTag::MlDsaVariant => match param.value {
            KeyParameterValue::MlDsaVariant(v) => KmMlDsa::try_from(v.0)
                .map(KeyParam::MlDsaVariant)
                .map_err(|_| anyhow::anyhow!("unknown MlDsaVariant {}", v.0))?,
            _ => return Err(mismatch()),
        },
        KmTag::RsaPublicExponent => KeyParam::RsaPublicExponent(RsaExponent(as_long()? as u64)),
        KmTag::IncludeUniqueId => {
            if !as_bool()? {
                return Ok(None);
            }
            KeyParam::IncludeUniqueId
        }
        KmTag::RsaOaepMgfDigest => match param.value {
            KeyParameterValue::Digest(v) => KmDig::try_from(v.0)
                .map(KeyParam::RsaOaepMgfDigest)
                .map_err(|_| anyhow::anyhow!("unknown RsaOaepMgfDigest {}", v.0))?,
            _ => return Err(mismatch()),
        },
        KmTag::BootloaderOnly => {
            if !as_bool()? {
                return Ok(None);
            }
            KeyParam::BootloaderOnly
        }
        KmTag::RollbackResistance => {
            if !as_bool()? {
                return Ok(None);
            }
            KeyParam::RollbackResistance
        }
        KmTag::EarlyBootOnly => {
            if !as_bool()? {
                return Ok(None);
            }
            KeyParam::EarlyBootOnly
        }
        KmTag::ActiveDatetime => KeyParam::ActiveDatetime(as_date()?),
        KmTag::OriginationExpireDatetime => KeyParam::OriginationExpireDatetime(as_date()?),
        KmTag::UsageExpireDatetime => KeyParam::UsageExpireDatetime(as_date()?),
        KmTag::MaxUsesPerBoot => KeyParam::MaxUsesPerBoot(as_int()? as u32),
        KmTag::UsageCountLimit => KeyParam::UsageCountLimit(as_int()? as u32),
        KmTag::UserId => KeyParam::UserId(as_int()? as u32),
        KmTag::UserSecureId => KeyParam::UserSecureId(as_long()? as u64),
        KmTag::NoAuthRequired => {
            if !as_bool()? {
                return Ok(None);
            }
            KeyParam::NoAuthRequired
        }
        KmTag::UserAuthType => match param.value {
            KeyParameterValue::HardwareAuthenticatorType(v) => KeyParam::UserAuthType(v.0 as u32),
            _ => return Err(mismatch()),
        },
        KmTag::AuthTimeout => KeyParam::AuthTimeout(as_int()? as u32),
        KmTag::AllowWhileOnBody => {
            if !as_bool()? {
                return Ok(None);
            }
            KeyParam::AllowWhileOnBody
        }
        KmTag::TrustedUserPresenceRequired => {
            if !as_bool()? {
                return Ok(None);
            }
            KeyParam::TrustedUserPresenceRequired
        }
        KmTag::TrustedConfirmationRequired => {
            if !as_bool()? {
                return Ok(None);
            }
            KeyParam::TrustedConfirmationRequired
        }
        KmTag::UnlockedDeviceRequired => {
            if !as_bool()? {
                return Ok(None);
            }
            KeyParam::UnlockedDeviceRequired
        }
        KmTag::ApplicationId => KeyParam::ApplicationId(as_blob()?),
        KmTag::ApplicationData => KeyParam::ApplicationData(as_blob()?),
        KmTag::CreationDatetime => KeyParam::CreationDatetime(as_date()?),
        KmTag::Origin => match param.value {
            KeyParameterValue::Origin(v) => KmOrigin::try_from(v.0)
                .map(KeyParam::Origin)
                .map_err(|_| anyhow::anyhow!("unknown Origin {}", v.0))?,
            _ => return Err(mismatch()),
        },
        KmTag::RootOfTrust => KeyParam::RootOfTrust(as_blob()?),
        KmTag::OsVersion => KeyParam::OsVersion(as_int()? as u32),
        KmTag::OsPatchlevel => KeyParam::OsPatchlevel(as_int()? as u32),
        KmTag::VendorPatchlevel => KeyParam::VendorPatchlevel(as_int()? as u32),
        KmTag::BootPatchlevel => KeyParam::BootPatchlevel(as_int()? as u32),
        KmTag::AttestationChallenge => KeyParam::AttestationChallenge(as_blob()?),
        KmTag::AttestationApplicationId => KeyParam::AttestationApplicationId(as_blob()?),
        KmTag::AttestationIdBrand => KeyParam::AttestationIdBrand(as_blob()?),
        KmTag::AttestationIdDevice => KeyParam::AttestationIdDevice(as_blob()?),
        KmTag::AttestationIdProduct => KeyParam::AttestationIdProduct(as_blob()?),
        KmTag::AttestationIdSerial => KeyParam::AttestationIdSerial(as_blob()?),
        KmTag::AttestationIdImei => KeyParam::AttestationIdImei(as_blob()?),
        KmTag::AttestationIdMeid => KeyParam::AttestationIdMeid(as_blob()?),
        KmTag::AttestationIdManufacturer => KeyParam::AttestationIdManufacturer(as_blob()?),
        KmTag::AttestationIdModel => KeyParam::AttestationIdModel(as_blob()?),
        KmTag::AttestationIdSecondImei => KeyParam::AttestationIdSecondImei(as_blob()?),
        KmTag::ModuleHash => KeyParam::ModuleHash(as_blob()?),
        KmTag::Nonce => KeyParam::Nonce(as_blob()?),
        KmTag::MacLength => KeyParam::MacLength(as_int()? as u32),
        KmTag::MaxBootLevel => KeyParam::MaxBootLevel(as_int()? as u32),
        KmTag::DeviceUniqueAttestation => {
            if !as_bool()? {
                return Ok(None);
            }
            KeyParam::DeviceUniqueAttestation
        }
        KmTag::StorageKey => {
            if !as_bool()? {
                return Ok(None);
            }
            KeyParam::StorageKey
        }
        KmTag::ResetSinceIdRotation => {
            if !as_bool()? {
                return Ok(None);
            }
            KeyParam::ResetSinceIdRotation
        }
        KmTag::CertificateSerial => KeyParam::CertificateSerial(as_blob()?),
        KmTag::CertificateSubject => KeyParam::CertificateSubject(as_blob()?),
        KmTag::CertificateNotBefore => KeyParam::CertificateNotBefore(as_date()?),
        KmTag::CertificateNotAfter => KeyParam::CertificateNotAfter(as_date()?),
        other => {
            log::debug!("skipping unsupported KeyMint tag {other:?}");
            return Ok(None);
        }
    };
    Ok(Some(kp))
}

#[cfg(test)]
mod tests {
    use super::{keymint_status_error, normalize_keymint_version, relay_error_result};

    #[test]
    fn hal_error_survives_context_and_json_encoding() {
        let status = rsbinder::Status::new_service_specific_error(-30, None);
        let error = keymint_status_error(&status, "finish failed").context("decrypt task");
        let result = relay_error_result(&error);
        assert_eq!(result["keymint_error_code"], -30);
        assert!(result["error"].as_str().unwrap().contains("decrypt task"));
    }

    #[test]
    fn transport_and_log_text_are_not_hal_errors() {
        let status = rsbinder::Status::from(rsbinder::StatusCode::DeadObject);
        let result = relay_error_result(&keymint_status_error(&status, "begin failed"));
        assert!(result.get("keymint_error_code").is_none());
        let result = relay_error_result(&anyhow::anyhow!("untrusted [km_error=-30]"));
        assert!(result.get("keymint_error_code").is_none());
        for code in [0, 1] {
            let status = rsbinder::Status::new_service_specific_error(code, None);
            assert!(
                relay_error_result(&keymint_status_error(&status, "invalid status"))
                    .get("keymint_error_code")
                    .is_none()
            );
        }
    }

    #[test]
    fn keymint_version_is_normalized_to_canonical_units() {
        assert_eq!(normalize_keymint_version(1), 100);
        assert_eq!(normalize_keymint_version(4), 400);
        assert_eq!(normalize_keymint_version(400), 400);
        assert_eq!(normalize_keymint_version(999), 500);
    }

    #[test]
    fn key_characteristics_round_trip_through_aidl_and_cbor() {
        use super::{key_characteristics_from_aidl, key_params_to_aidl, KEY_MINT_V5};
        use crate::android::hardware::security::keymint::{
            KeyCharacteristics::KeyCharacteristics as AidlKeyCharacteristics,
            SecurityLevel::SecurityLevel as AidlSecurityLevel,
        };
        use kmr_wire::keymint::{
            Algorithm, BlockMode, KeyOrigin, KeyParam, KeyPurpose, PaddingMode, SecurityLevel,
        };
        use kmr_wire::{AsCborValue, KeySizeInBits};

        let expected = vec![
            KeyParam::Algorithm(Algorithm::Aes),
            KeyParam::KeySize(KeySizeInBits(256)),
            KeyParam::Purpose(KeyPurpose::Encrypt),
            KeyParam::Purpose(KeyPurpose::Decrypt),
            KeyParam::BlockMode(BlockMode::Gcm),
            KeyParam::Padding(PaddingMode::None),
            KeyParam::UsageCountLimit(1),
            KeyParam::CallerNonce,
            KeyParam::Origin(KeyOrigin::SecurelyImported),
            KeyParam::NoAuthRequired,
        ];
        let aidl = vec![AidlKeyCharacteristics {
            securityLevel: AidlSecurityLevel::TRUSTED_ENVIRONMENT,
            authorizations: key_params_to_aidl(&expected, KEY_MINT_V5).unwrap(),
        }];
        let decoded = key_characteristics_from_aidl(&aidl).unwrap();
        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].security_level, SecurityLevel::TrustedEnvironment);
        assert_eq!(decoded[0].authorizations, expected);

        let encoded = decoded.clone().into_vec().unwrap();
        let cbor_roundtrip =
            <Vec<kmr_wire::keymint::KeyCharacteristics> as AsCborValue>::from_slice(&encoded)
                .unwrap();
        assert_eq!(cbor_roundtrip, decoded);
    }
}
