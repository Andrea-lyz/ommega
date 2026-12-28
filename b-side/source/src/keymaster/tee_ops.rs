//! Native relay operations on the selected B-side KeyMint HAL.
//!
//! Building on top of [`super::attest_proxy`], this module exposes the subset
//! of hardware operations used by the native relay protocol:
//!
//!   * generate an attestation/signing key (with an A-side supplied appid / 709)
//!   * derive a signing key attested by an attestation key
//!   * fetch the certificate chain / public key of a previously generated key
//!   * sign data / sign a challenge
//!   * decrypt data / perform EC key agreement
//!
//! Key generation and private-key operations here use the selected real KeyMint
//! HAL. This does not move A-side storage, authorization or local software-key
//! operations to B. Generation preserves key purposes and the requested
//! authorization list. B cannot verify an A-side auth token, so operations on
//! auth-bound hardware keys can still be rejected; generation does not relax
//! the policy to make such operations succeed.
//!
//! Sessions are cached by alias and persisted atomically. A hardware-requested
//! keyblob upgrade is saved before begin is retried; it never generates a new key.

use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{anyhow, Context, Result};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine as _;
use der::{Decode, Encode};
use kmr_wire::{
    keymint::{
        Algorithm as KmAlgorithm, DateTime, Digest as KmDigest, EcCurve as KmEcCurve,
        ErrorCode as KmErrorCode, KeyParam, KeyPurpose as KmKeyPurpose, PaddingMode as KmPadding,
    },
    KeySizeInBits, RsaExponent,
};

/// Certificate validity bound (now). Real TEEs require NOT_BEFORE/NOT_AFTER
/// when minting an attestation key, otherwise generateKey fails with
/// MISSING_NOT_BEFORE (ErrorCode -80).
fn now_date_time() -> DateTime {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;
    DateTime {
        ms_since_epoch: now,
    }
}

/// Certificate validity bound (now + ~10 years).
fn after_date_time() -> DateTime {
    const TEN_YEARS_MS: i64 = 10 * 365 * 24 * 3600 * 1000;
    DateTime {
        ms_since_epoch: now_date_time().ms_since_epoch + TEN_YEARS_MS,
    }
}

use crate::android::hardware::security::keymint::KeyParameter::KeyParameter as KmKeyParameter;
use crate::android::hardware::security::keymint::KeyPurpose::KeyPurpose;
use crate::android::hardware::security::keymint::{
    AttestationKey::AttestationKey as NativeAttestationKey, IKeyMintDevice::IKeyMintDevice,
};
use crate::err as ks_err;
use crate::keymaster::relay_tee::{
    clear_system_keymint, extract_km_error_code, get_system_keymint, key_characteristics_from_aidl,
    key_params_to_aidl, keymint_cache_generation, keymint_error, keymint_status_error,
    normalize_keymint_version, probe_keymint_version, KEY_MINT_V5,
};

use super::attest_proxy::{SYSTEM_KEYMINT_DEFAULT, SYSTEM_KEYMINT_STRONGBOX};

/// How a generated key is meant to be used.  Mirrors the `KeyPurpose`s the
/// legacy agent used. Only distinguishes EC vs RSA (used for begin()-parameter
/// construction); the actual size/curve is carried in [`KeySpec`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeyAlgorithm {
    #[default]
    EcP256,
    Rsa2048,
    Aes,
    Hmac,
    TripleDes,
}

/// Key created on the real B-side HAL via `importWrappedKey`.
#[derive(Clone, Debug)]
pub struct ImportedWrappedKey {
    pub alias: String,
    pub key_characteristics: Vec<kmr_wire::keymint::KeyCharacteristics>,
    pub cert_chain: Vec<Vec<u8>>,
}

/// Key parameters requested by the A-side app, forwarded from the A-side
/// KeyMint params. The real TEE mints a key matching these instead of a fixed
/// default. Absent fields fall back to the legacy defaults (EC P-256, SHA-256,
/// etc.).
#[derive(Clone, Debug, Default)]
pub struct KeySpec {
    /// Existing native ATTEST_KEY that must issue this key's certificate.
    pub attestation_key: Option<AttestationKeyRef>,
    /// EC vs RSA key family (also drives later begin() parameter construction).
    pub algorithm: KeyAlgorithm,
    /// EC curve; defaults to P256.
    pub ec_curve: Option<KmEcCurve>,
    /// Key size in bits; defaults to 256 (EC) / 2048 (RSA).
    pub key_size: Option<u32>,
    /// Requested purposes, forwarded unchanged, including AttestKey and AgreeKey.
    pub purposes: Vec<KmKeyPurpose>,
    /// Requested digests, forwarded unchanged.
    pub digests: Vec<KmDigest>,
    /// Requested MGF1 digest (RSA-OAEP), when the app specified one.
    pub mgf_digest: Option<KmDigest>,
    /// Requested paddings (RSA only), forwarded unchanged.
    pub paddings: Vec<KmPadding>,
    /// RSA public exponent; defaults to 65537.
    pub rsa_public_exponent: Option<u64>,
    /// Certificate subject (DER-encoded X500Name); optional.
    pub cert_subject_der: Option<Vec<u8>>,
    /// Keystore creation time supplied by A, in Unix-epoch milliseconds.
    /// Legacy requests without it use B's current time, not certificate validity.
    pub creation_datetime: Option<DateTime>,
    /// Certificate validity bounds; default to now / now+10y.
    pub cert_not_before: Option<DateTime>,
    pub cert_not_after: Option<DateTime>,
    /// Certificate serial (A-side CERTIFICATE_SERIAL tag); optional.
    pub cert_serial: Option<Vec<u8>>,
    /// User-authentication / authorization-list entries requested by the app, as
    /// `(KeyMint tag, value)` pairs (502 `USER_SECURE_ID`, 503
    /// `NO_AUTH_REQUIRED`, 504 `USER_AUTH_TYPE`, 505
    /// `AUTH_TIMEOUT`, 506 `ALLOW_WHILE_ON_BODY`, 507
    /// `TRUSTED_USER_PRESENCE_REQUIRED`, 508
    /// `TRUSTED_CONFIRMATION_REQUIRED`, 509
    /// `UNLOCKED_DEVICE_REQUIRED`).
    ///
    /// Preserve the requested policy in the real hardware key and its
    /// attestation. A also enforces its local policy, but its HAT cannot
    /// authorize an operation on an auth-bound B-side key.
    pub user_auth: Vec<(u32, i64)>,
    /// Public attestation-ID parameters explicitly requested by the app.
    pub device_properties: Vec<KeyParam>,
    /// Optional `USAGE_COUNT_LIMIT` (tag 405) forwarded verbatim (`1` -> TEE, `>1` -> SW).
    pub usage_count_limit: Option<u32>,
    /// Opt-in PR #41 fallback mode: append `DECRYPT` to RSA-OAEP `WRAP_KEY` requests
    /// when serving older A-side clients that fall back to `/api/decrypt/`.
    pub wrap_key_decrypt_fallback: bool,
}

#[derive(Clone, Debug)]
pub struct AttestationKeyRef {
    pub alias: String,
    pub issuer_subject_name: Vec<u8>,
}

/// A single generated key, held for the lifetime of the relay process.
#[derive(Clone, Debug)]
pub struct TeeSession {
    pub key_blob: Vec<u8>,
    pub cert_chain: Vec<Vec<u8>>,
    pub algorithm: KeyAlgorithm,
    /// Which KeyMint HAL service minted this key (`SYSTEM_KEYMINT_DEFAULT`
    /// for TEE, `SYSTEM_KEYMINT_STRONGBOX` for StrongBox).  Sign/decrypt
    /// operations must drive the *same* HAL or the key blob is rejected with
    /// `INVALID_KEY_BLOB` — StrongBox blobs are not usable in the TEE and
    /// vice versa.
    pub hal_service: &'static str,
    /// Canonical KeyMint version (100..500) used for parameter encoding.
    pub km_version: i32,
}

struct CachedSession {
    session: TeeSession,
    // Memory only. Do not discard a hardware-upgraded blob when a disk write
    // fails, but do not use it for an operation until persistence succeeds.
    needs_persistence: bool,
}

impl From<TeeSession> for CachedSession {
    fn from(session: TeeSession) -> Self {
        Self {
            session,
            needs_persistence: false,
        }
    }
}

/// Stable identity exposed by the real B-side KeyMint HAL.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyMintIdentityProfile {
    pub interface_version: i32,
    pub interface_hash: String,
    pub profile_version: i32,
    pub hardware_version: i32,
    pub security_level: i32,
    pub keymint_name: String,
    pub keymint_author: String,
    pub has_strongbox: bool,
}

fn stable_aidl_version(
    keymint: &rsbinder::Strong<
        dyn crate::android::hardware::security::keymint::IKeyMintDevice::IKeyMintDevice,
    >,
) -> Result<i32> {
    let binder = keymint.as_binder();
    let proxy = binder
        .as_proxy()
        .ok_or_else(|| anyhow!("KeyMint service resolved to a local binder"))?;
    let data = proxy
        .prepare_transact(true)
        .context("prepare getInterfaceVersion transaction")?;
    let mut reply = proxy
        .submit_transact(
            rsbinder::FIRST_CALL_TRANSACTION + 16_777_214,
            &data,
            rsbinder::FLAG_PRIVATE_LOCAL | rsbinder::FLAG_CLEAR_BUF,
        )
        .context("submit getInterfaceVersion transaction")?
        .ok_or_else(|| anyhow!("getInterfaceVersion returned no parcel"))?;
    let status: rsbinder::Status = reply.read().context("read getInterfaceVersion status")?;
    if !status.is_ok() {
        return Err(anyhow!("getInterfaceVersion failed: {status}"));
    }
    reply.read().context("read getInterfaceVersion result")
}

fn stable_aidl_hash(
    keymint: &rsbinder::Strong<
        dyn crate::android::hardware::security::keymint::IKeyMintDevice::IKeyMintDevice,
    >,
) -> Result<String> {
    let binder = keymint.as_binder();
    let proxy = binder
        .as_proxy()
        .ok_or_else(|| anyhow!("KeyMint service resolved to a local binder"))?;
    let data = proxy
        .prepare_transact(true)
        .context("prepare getInterfaceHash transaction")?;
    let mut reply = proxy
        .submit_transact(
            rsbinder::FIRST_CALL_TRANSACTION + 16_777_213,
            &data,
            rsbinder::FLAG_PRIVATE_LOCAL | rsbinder::FLAG_CLEAR_BUF,
        )
        .context("submit getInterfaceHash transaction")?
        .ok_or_else(|| anyhow!("getInterfaceHash returned no parcel"))?;
    let status: rsbinder::Status = reply.read().context("read getInterfaceHash status")?;
    if !status.is_ok() {
        return Err(anyhow!("getInterfaceHash failed: {status}"));
    }
    reply.read().context("read getInterfaceHash result")
}

/// Reads the remote identity before A constructs its software KeyMint TA.
/// Values come from the same real HAL that later mints the attestation chain.
pub fn identity_profile() -> Result<KeyMintIdentityProfile> {
    static PROFILE: OnceLock<KeyMintIdentityProfile> = OnceLock::new();
    if let Some(profile) = PROFILE.get() {
        return Ok(profile.clone());
    }
    let keymint = get_system_keymint(SYSTEM_KEYMINT_DEFAULT)
        .context("connect default KeyMint for identity profile")?;
    let hardware = keymint
        .getHardwareInfo()
        .map_err(|status| anyhow!("default KeyMint getHardwareInfo failed: {status}"))?;
    let interface_version = stable_aidl_version(&keymint)?;
    let interface_hash = stable_aidl_hash(&keymint)?;
    let has_strongbox = get_system_keymint(SYSTEM_KEYMINT_STRONGBOX)
        .and_then(|strongbox| {
            strongbox
                .getHardwareInfo()
                .map_err(|status| anyhow!("StrongBox getHardwareInfo failed: {status}"))
        })
        .is_ok();

    let profile = KeyMintIdentityProfile {
        interface_version,
        interface_hash,
        profile_version: interface_version * 100,
        hardware_version: normalize_keymint_version(hardware.versionNumber),
        security_level: hardware.securityLevel.0,
        keymint_name: hardware.keyMintName,
        keymint_author: hardware.keyMintAuthorName,
        has_strongbox,
    };
    let _ = PROFILE.set(profile.clone());
    Ok(PROFILE.get().cloned().unwrap_or(profile))
}

/// The native policy compares against a previously established HAL sample,
/// never against properties and never by probing the HAL during an attest task.
pub const NATIVE_VERSION_POLICY: &str = "a-native-v1";
pub const VERSION_TAG_FIELDS: [&str; 4] = [
    "os_version",
    "os_patchlevel",
    "vendor_patchlevel",
    "boot_patchlevel",
];
/// Fields that must match between A and B. Boot SPL describes each device's own
/// boot image and is legitimately older than system/vendor in the integrity
/// scheme, so two different devices never agree on it; it is compared for
/// diagnostics only.
pub const ALIGNED_VERSION_TAG_FIELDS: [&str; 3] =
    ["os_version", "os_patchlevel", "vendor_patchlevel"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VersionSnapshot {
    pub tags: serde_json::Value,
    pub revision: String,
}

impl VersionSnapshot {
    /// Expected fields have already been parsed as four exact u32 values.
    pub fn validate_expected(&self, revision: &str, expected: &[u32; 4]) -> Result<()> {
        if revision != self.revision {
            return Err(keymint_error(
                KmErrorCode::VersionMismatch,
                "a-native-v1 version revision does not match the established B profile",
            ));
        }
        for (index, field) in ALIGNED_VERSION_TAG_FIELDS.iter().enumerate() {
            if self.tags.get(*field).and_then(serde_json::Value::as_u64)
                != Some(u64::from(expected[index]))
            {
                return Err(keymint_error(
                    KmErrorCode::VersionMismatch,
                    format!("a-native-v1 {field} does not match the HAL-sampled B profile"),
                ));
            }
        }
        // Boot SPL is device-specific: in the integrity scheme an older boot
        // date than system/vendor is the normal, accepted case. Report a
        // difference, never reject on it.
        if self
            .tags
            .get("boot_patchlevel")
            .and_then(serde_json::Value::as_u64)
            != Some(u64::from(expected[3]))
        {
            log::info!(
                "a-native-v1 boot_patchlevel differs from A (informational; boot SPL is per-device and may be older)"
            );
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
struct VersionEnvironment {
    hal_generation: u64,
    // Raw values are used ONLY to invalidate a HAL sample. They do not become
    // tags, establish hardware acceptance, or authorize a property write.
    properties: [Option<String>; 5],
}

impl VersionEnvironment {
    fn read() -> Result<Self> {
        let hal_generation = keymint_cache_generation();
        let properties = kmr_common::android_version::version_property_snapshot();
        if keymint_cache_generation() != hal_generation {
            return Err(version_cache_error(
                "KeyMint generation changed while reading properties",
            ));
        }
        Ok(Self {
            hal_generation,
            properties,
        })
    }
}

struct CachedVersionSnapshot {
    snapshot: VersionSnapshot,
    environment: VersionEnvironment,
}

#[derive(Default)]
struct VersionTagCache {
    established: Option<CachedVersionSnapshot>,
    stale: bool,
}

static VERSION_TAG_CACHE: Mutex<VersionTagCache> = Mutex::new(VersionTagCache {
    established: None,
    stale: false,
});

fn version_cache_error(message: impl Into<String>) -> anyhow::Error {
    keymint_error(KmErrorCode::KeymintNotConfigured, message)
}

impl VersionTagCache {
    fn observe(&mut self, environment: Result<VersionEnvironment>) -> Result<VersionEnvironment> {
        environment.inspect_err(|_| self.stale = true)
    }

    fn read(&mut self, environment: &VersionEnvironment) -> Result<VersionSnapshot> {
        let Some(cached) = &self.established else {
            return Err(version_cache_error(
                "a-native-v1 requires an established B profile",
            ));
        };
        if cached.environment != *environment {
            self.stale = true;
        }
        if self.stale {
            return Err(version_cache_error(
                "B version cache is stale; establish a new profile through the normal profile path",
            ));
        }
        Ok(cached.snapshot.clone())
    }

    /// Only the normal profile handler calls this. A stale or absent cache
    /// never causes sampling from the attest gate or its response builder.
    fn establish(
        &mut self,
        before: VersionEnvironment,
        sample: impl FnOnce() -> Result<serde_json::Value>,
        read_after: impl FnOnce() -> Result<VersionEnvironment>,
        revision: impl FnOnce(&VersionEnvironment, &serde_json::Value) -> String,
    ) -> Result<VersionSnapshot> {
        if let Ok(snapshot) = self.read(&before) {
            return Ok(snapshot);
        }
        // Sampling failure must not make a previously invalidated cache usable.
        self.stale = true;
        let tags = sample()?;
        let after = self.observe(read_after())?;
        if before != after {
            return Err(version_cache_error(
                "B version state changed during profile sampling",
            ));
        }
        let snapshot = VersionSnapshot {
            revision: revision(&after, &tags),
            tags,
        };
        self.established = Some(CachedVersionSnapshot {
            snapshot: snapshot.clone(),
            environment: after,
        });
        self.stale = false;
        Ok(snapshot)
    }
}

/// Read-only cache lookup. It does not connect, reconnect, generate a key or
/// refresh any HAL data, including on cache miss, property change or HAL death.
pub fn cached_version_tags() -> Result<VersionSnapshot> {
    let mut cache = VERSION_TAG_CACHE
        .lock()
        .map_err(|_| version_cache_error("version tag cache poisoned"))?;
    let environment = cache.observe(VersionEnvironment::read())?;
    cache.read(&environment)
}

/// Establish version authorizations ONLY through the normal profile task.
/// A short-lived AES key reads the HAL's state without requesting attestation,
/// changing SPL, or saving a session. Existing valid samples are reused.
pub fn version_tags() -> Result<VersionSnapshot> {
    let mut cache = VERSION_TAG_CACHE
        .lock()
        .map_err(|_| version_cache_error("version tag cache poisoned"))?;
    let before = cache.observe(VersionEnvironment::read())?;
    cache.establish(
        before,
        sample_version_tags,
        VersionEnvironment::read,
        version_revision,
    )
}

fn version_revision(environment: &VersionEnvironment, tags: &serde_json::Value) -> String {
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let sampled_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let mut digest = DefaultHasher::new();
    environment.hash(&mut digest);
    tags.to_string().hash(&mut digest);
    // This is an opaque identity for one immutable in-memory HAL sample, not
    // a cryptographic proof or a hardware-attestation claim.
    format!(
        "b-v1-{sampled_at:x}-{:x}-{sequence:x}-{:016x}",
        std::process::id(),
        digest.finish()
    )
}

fn sample_version_tags() -> Result<serde_json::Value> {
    let keymint = get_system_keymint(SYSTEM_KEYMINT_DEFAULT)
        .context("connect default KeyMint for version authorizations")?;
    let params = key_params_to_aidl(&version_sample_params(), probe_keymint_version(&keymint))?;
    let generated = keymint
        .generateKey(&params, None)
        .map_err(|status| keymint_status_error(&status, "read HAL version authorizations"))?;
    let tags = version_tags_from_characteristics(&generated.keyCharacteristics);
    // Cleanup also runs when the returned characteristics are malformed. No
    // alias, persistent blob, or attestation key is created for this snapshot.
    keymint
        .deleteKey(&generated.keyBlob)
        .map_err(|status| keymint_status_error(&status, "delete version snapshot key"))?;
    let tags = tags?;
    log::info!("event=keymint_version_tags source=hal tags={tags}");
    Ok(tags)
}

fn version_sample_params() -> Vec<KeyParam> {
    vec![
        KeyParam::Algorithm(KmAlgorithm::Aes),
        KeyParam::KeySize(KeySizeInBits(256)),
        KeyParam::Purpose(KmKeyPurpose::Encrypt),
        KeyParam::Purpose(KmKeyPurpose::Decrypt),
        KeyParam::BlockMode(kmr_wire::keymint::BlockMode::Gcm),
        KeyParam::Padding(KmPadding::None),
        KeyParam::MinMacLength(128),
        KeyParam::NoAuthRequired,
    ]
}

fn version_tags_from_characteristics(
    characteristics: &[crate::android::hardware::security::keymint::KeyCharacteristics::KeyCharacteristics],
) -> Result<serde_json::Value> {
    use crate::android::hardware::security::keymint::{
        KeyParameterValue::KeyParameterValue, SecurityLevel::SecurityLevel, Tag::Tag,
    };
    let mut values = [None; 4];
    for param in characteristics
        .iter()
        .filter(|chars| chars.securityLevel == SecurityLevel::TRUSTED_ENVIRONMENT)
        .flat_map(|chars| &chars.authorizations)
    {
        let index = match param.tag {
            Tag::OS_VERSION => 0,
            Tag::OS_PATCHLEVEL => 1,
            Tag::VENDOR_PATCHLEVEL => 2,
            Tag::BOOT_PATCHLEVEL => 3,
            _ => continue,
        };
        let value = match param.value {
            KeyParameterValue::Integer(value) => u32::try_from(value)
                .map_err(|_| anyhow!("negative HAL version authorization {:?}", param.tag))?,
            _ => anyhow::bail!("invalid HAL version authorization {:?}", param.tag),
        };
        if values[index].replace(value).is_some() {
            anyhow::bail!("duplicate HAL version authorization {:?}", param.tag);
        }
    }
    let os_version = values[0].context("HAL version authorizations missing OS_VERSION")?;
    let os_patchlevel = values[1].context("HAL version authorizations missing OS_PATCHLEVEL")?;
    Ok(serde_json::json!({
        "os_version": os_version,
        "os_patchlevel": os_patchlevel,
        "vendor_patchlevel": values[2],
        "boot_patchlevel": values[3],
    }))
}

/// Session persistence directory.  Key blobs minted by the real TEE are
/// self-contained and remain usable after a relay restart (begin/finish works
/// on the persisted blob), so we persist every generated session here to keep
/// the A-side `isRemote` keys usable across relay restarts.
fn sessions_dir() -> PathBuf {
    PathBuf::from("/data/adb/ommega/sessions")
}

fn ensure_sessions_dir() -> Result<PathBuf> {
    let path = sessions_dir();
    std::fs::create_dir_all(&path)
        .with_context(|| format!("create session directory {}", path.display()))?;
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700))
        .with_context(|| format!("chmod session directory {}", path.display()))?;
    Ok(path)
}

/// Alias -> safe file stem.  Aliases can contain arbitrary UTF-8, so we keep
/// the printable prefix and append a short hash to guarantee uniqueness.
fn session_stem(alias: &str) -> String {
    let mut hasher = DefaultHasher::new();
    alias.hash(&mut hasher);
    let digest = hasher.finish();
    let safe: String = alias
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .take(48)
        .collect();
    format!("{safe}_{digest:016x}")
}

fn session_path(alias: &str) -> PathBuf {
    session_path_in(&sessions_dir(), alias)
}

fn session_path_in(dir: &Path, alias: &str) -> PathBuf {
    dir.join(format!("{}.json", session_stem(alias)))
}

fn load_session_from_disk(alias: &str) -> Option<TeeSession> {
    load_session_from_path(&session_path(alias))
}

fn load_session_from_path(path: &Path) -> Option<TeeSession> {
    let data = std::fs::read_to_string(path).ok()?;
    let value: serde_json::Value = serde_json::from_str(&data).ok()?;
    let key_blob_b64 = value.get("key_blob")?.as_str()?;
    let key_blob = B64.decode(key_blob_b64).ok()?;
    let cert_chain = value
        .get("cert_chain")?
        .as_array()?
        .iter()
        .map(|c| B64.decode(c.as_str()?).ok())
        .collect::<Option<Vec<Vec<u8>>>>()?;
    let algorithm = match value.get("algorithm")?.as_str()? {
        "EcP256" => KeyAlgorithm::EcP256,
        "Rsa2048" => KeyAlgorithm::Rsa2048,
        "Aes" => KeyAlgorithm::Aes,
        "Hmac" => KeyAlgorithm::Hmac,
        "TripleDes" => KeyAlgorithm::TripleDes,
        _ => return None,
    };
    // `hal_service` was added later; old sessions without this field default
    // to the TEE HAL (the only service that existed at the time).
    let hal_service = match value.get("hal_service").and_then(|v| v.as_str()) {
        Some("strongbox") => SYSTEM_KEYMINT_STRONGBOX,
        _ => SYSTEM_KEYMINT_DEFAULT,
    };
    let km_version = value
        .get("km_version")
        .and_then(|value| value.as_i64())
        .map(|value| normalize_keymint_version(value as i32))
        .unwrap_or(KEY_MINT_V5);
    Some(TeeSession {
        key_blob,
        cert_chain,
        algorithm,
        hal_service,
        km_version,
    })
}

fn save_session_to_disk(alias: &str, session: &TeeSession) -> Result<()> {
    let path = session_path(alias);
    ensure_sessions_dir()?;
    save_session_at(&path, alias, session)
}

fn save_session_at(path: &Path, alias: &str, session: &TeeSession) -> Result<()> {
    let algorithm = match session.algorithm {
        KeyAlgorithm::EcP256 => "EcP256",
        KeyAlgorithm::Rsa2048 => "Rsa2048",
        KeyAlgorithm::Aes => "Aes",
        KeyAlgorithm::Hmac => "Hmac",
        KeyAlgorithm::TripleDes => "TripleDes",
    };
    let hal_service_label = if session.hal_service == SYSTEM_KEYMINT_STRONGBOX {
        "strongbox"
    } else {
        "tee"
    };
    let value = serde_json::json!({
        "alias": alias,
        "key_blob": B64.encode(&session.key_blob),
        "cert_chain": session.cert_chain.iter().map(|c| B64.encode(c)).collect::<Vec<_>>(),
        "algorithm": algorithm,
        "hal_service": hal_service_label,
        "km_version": session.km_version,
    });
    static SAVE_COUNTER: AtomicU64 = AtomicU64::new(0);
    let counter = SAVE_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temp = path.with_extension(format!("tmp-{}-{counter}", std::process::id()));
    let encoded = serde_json::to_vec(&value).context("serialize TEE session")?;
    let write_result = (|| -> Result<()> {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
            .with_context(|| format!("create temporary session {}", temp.display()))?;
        file.set_permissions(std::fs::Permissions::from_mode(0o600))
            .with_context(|| format!("chmod temporary session {}", temp.display()))?;
        file.write_all(&encoded)
            .with_context(|| format!("write temporary session {}", temp.display()))?;
        file.sync_all()
            .with_context(|| format!("sync temporary session {}", temp.display()))?;
        std::fs::rename(&temp, path)
            .with_context(|| format!("replace session {}", path.display()))?;
        // The temp file already has mode 0600. Sync the rename as well as its
        // contents so a successful save survives a relay/device restart.
        let directory = path.parent().context("session path has no parent")?;
        std::fs::File::open(directory)
            .and_then(|directory| directory.sync_all())
            .with_context(|| format!("sync session directory {}", directory.display()))?;
        Ok(())
    })();
    if write_result.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    write_result
}

fn sessions() -> &'static Mutex<HashMap<String, CachedSession>> {
    static SESSIONS: OnceLock<Mutex<HashMap<String, CachedSession>>> = OnceLock::new();
    SESSIONS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn session_put(alias: &str, session: TeeSession) -> Result<()> {
    // Serialize disk publication with upgrades and cache-miss recovery. An
    // older operation must not overwrite a newly generated key at this alias.
    let mut sessions = sessions().lock().unwrap();
    save_session_to_disk(alias, &session)?;
    sessions.insert(alias.to_string(), session.into());
    Ok(())
}

fn session_get(alias: &str) -> Result<TeeSession> {
    let mut sessions = sessions().lock().unwrap();
    if !sessions.contains_key(alias) {
        let session = load_session_from_disk(alias)
            .ok_or_else(|| anyhow!("no key for alias '{alias}' (call attest first)"))?;
        sessions.insert(alias.to_string(), session.into());
        log::info!("recovered persisted session for alias '{alias}'");
    }
    let cached = sessions.get_mut(alias).expect("session was loaded");
    persist_pending_session(cached, |session| save_session_to_disk(alias, session))?;
    Ok(cached.session.clone())
}

fn persist_pending_session(
    cached: &mut CachedSession,
    persist: impl FnOnce(&TeeSession) -> Result<()>,
) -> Result<()> {
    if cached.needs_persistence {
        persist(&cached.session)?;
        cached.needs_persistence = false;
    }
    Ok(())
}

/// Drops the persisted session for `alias` from both the in-memory cache and
/// disk. The `sessions()` mutex is held for the whole operation: every session
/// writer (`session_put`, `session_get` recovery, pending-persist, and
/// upgrade repersistence) serializes on it, so an in-flight operation that
/// cloned the session before the deletion cannot republish it afterwards.
/// A missing cache entry or file is a successful no-op; only a fresh
/// `attest`/`session_put` may create the alias again.
///
/// No KeyMint/HAL/TEE call is made: the hardware keyblob is simply no longer
/// reachable for subsequent `session_get` lookups.
///
/// Returns whether either store contained the alias.
pub fn delete_session(alias: &str) -> Result<bool> {
    delete_session_in(&sessions_dir(), alias)
}

fn delete_session_in(dir: &Path, alias: &str) -> Result<bool> {
    let mut sessions = sessions().lock().unwrap();
    let cached = sessions.remove(alias).is_some();
    let path = session_path_in(dir, alias);
    let file_existed = match std::fs::remove_file(&path) {
        Ok(()) => true,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
        Err(error) => {
            return Err(error).with_context(|| format!("remove session {}", path.display()));
        }
    };
    // Durably commit the directory metadata so a restart cannot resurrect
    // the deleted file.
    std::fs::File::open(dir)
        .and_then(|d| d.sync_all())
        .with_context(|| format!("sync session directory {}", dir.display()))?;
    Ok(cached || file_existed)
}

fn recover_upgraded_session(
    cached: &mut CachedSession,
    observed: &TeeSession,
    upgrade: impl FnOnce(&[u8]) -> Result<Vec<u8>>,
    persist: impl FnOnce(&TeeSession) -> Result<()>,
) -> Result<TeeSession> {
    if cached.session.cert_chain != observed.cert_chain
        || cached.session.algorithm != observed.algorithm
        || cached.session.hal_service != observed.hal_service
        || cached.session.km_version != observed.km_version
    {
        return Err(keymint_status_error(
            &rsbinder::Status::new_service_specific_error(KmErrorCode::InvalidKeyBlob as i32, None),
            "session was replaced during keyblob upgrade",
        ));
    }
    // Another worker may have upgraded this same key while begin was running.
    if cached.session.key_blob == observed.key_blob && !cached.needs_persistence {
        let upgraded = upgrade(&cached.session.key_blob)?;
        if upgraded.is_empty() {
            return Err(anyhow!("real KeyMint upgradeKey returned an empty keyblob"));
        }
        cached.session.key_blob = upgraded;
        cached.needs_persistence = true;
    }
    persist_pending_session(cached, persist)?;
    Ok(cached.session.clone())
}

/// Loads every persisted session into memory.  Called once at startup so that
/// an alias generated before a relay restart is immediately usable.
pub fn load_all_sessions() {
    let Ok(directory) = ensure_sessions_dir() else {
        return;
    };
    let Some(entries) = std::fs::read_dir(directory).ok() else {
        return;
    };
    let mut loaded = 0usize;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".json") {
            continue;
        }
        // Recover the alias by scanning the file's JSON (we cannot reverse the
        // filename hash); read each file and store by its alias key.
        let Ok(data) = std::fs::read_to_string(entry.path()) else {
            continue;
        };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&data) else {
            continue;
        };
        let Some(alias) = value.get("alias").and_then(|a| a.as_str()) else {
            continue;
        };
        let key_blob_b64 = value.get("key_blob").and_then(|v| v.as_str());
        let Some(key_blob) = key_blob_b64.and_then(|s| B64.decode(s).ok()) else {
            continue;
        };
        let cert_chain = value
            .get("cert_chain")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|c| c.as_str().and_then(|s| B64.decode(s).ok()))
                    .collect::<Vec<Vec<u8>>>()
            })
            .unwrap_or_default();
        let algorithm = match value.get("algorithm").and_then(|v| v.as_str()) {
            Some("Rsa2048") => KeyAlgorithm::Rsa2048,
            Some("Aes") => KeyAlgorithm::Aes,
            Some("Hmac") => KeyAlgorithm::Hmac,
            Some("TripleDes") => KeyAlgorithm::TripleDes,
            _ => KeyAlgorithm::EcP256,
        };
        let hal_service = match value.get("hal_service").and_then(|v| v.as_str()) {
            Some("strongbox") => SYSTEM_KEYMINT_STRONGBOX,
            _ => SYSTEM_KEYMINT_DEFAULT,
        };
        let km_version = value
            .get("km_version")
            .and_then(|value| value.as_i64())
            .map(|value| normalize_keymint_version(value as i32))
            .unwrap_or(KEY_MINT_V5);
        let _ = std::fs::set_permissions(entry.path(), std::fs::Permissions::from_mode(0o600));
        sessions().lock().unwrap().insert(
            alias.to_string(),
            TeeSession {
                key_blob,
                cert_chain,
                algorithm,
                hal_service,
                km_version,
            }
            .into(),
        );
        loaded += 1;
    }
    if loaded > 0 {
        log::info!("loaded {loaded} persisted TEE sessions");
    }
}

// ---------------------------------------------------------------------------
// Key generation.
// ---------------------------------------------------------------------------

/// Generates a fresh key with the *real* TEE, embedding the A-side requested
/// `AttestationApplicationId` (tag 709) in the attestation extension of the
/// returned certificate chain. The key is minted to match the A-side requested
/// [`KeySpec`] (size/curve/purpose/digest/padding/subject/validity/serial).
pub fn generate_attest_key(
    alias: &str,
    challenge: &[u8],
    app_id_der: &[u8],
    spec: &KeySpec,
) -> Result<TeeSession> {
    generate_attest_key_on(SYSTEM_KEYMINT_DEFAULT, alias, challenge, app_id_der, spec)
}

/// Same as [`generate_attest_key`] but drives a caller-chosen real KeyMint HAL
/// service. Used to mint a StrongBox attestation via the B-side device's real
/// `/strongbox` HAL when the A-side requested `security_level=StrongBox`.
pub fn generate_attest_key_on(
    service: &'static str,
    alias: &str,
    challenge: &[u8],
    app_id_der: &[u8],
    spec: &KeySpec,
) -> Result<TeeSession> {
    let parent = match spec.attestation_key.as_ref() {
        Some(issuer) => {
            if issuer.alias.is_empty() || issuer.alias == alias {
                return Err(keymint_error(
                    KmErrorCode::InvalidArgument,
                    "invalid issuer alias",
                ));
            }
            Some(session_get(&issuer.alias)?)
        }
        None => None,
    };
    let native_issuer = match (&spec.attestation_key, &parent) {
        (Some(issuer), Some(parent)) => Some(native_attestation_key(issuer, parent, service)?),
        _ => None,
    };
    let keymint = get_system_keymint(service)
        .with_context(|| ks_err!("real keymint {service} connect failed"))?;
    // Probe the actual HAL version instead of assuming V5. A StrongBox HAL
    // may only implement KeyMint V2/V3; sending V5-encoded parameters can
    // cause version-mismatch errors that look like "not supported".
    let km_version = probe_keymint_version(&keymint);
    let params = build_attestation_params(app_id_der, challenge, spec, km_version)?;

    let generated = if let (Some(issuer), Some(parent), Some(native)) =
        (&spec.attestation_key, &parent, &native_issuer)
    {
        with_keyblob_upgrade_retry(
            parent,
            |blob| {
                let mut native = native.clone();
                native.keyBlob = blob.to_vec();
                keymint.generateKey(&params, Some(&native))
            },
            || upgrade_session_for_use(&issuer.alias, parent, &*keymint),
        )
        .with_context(|| "native delegated generateKey failed")?
    } else {
        match keymint.generateKey(&params, None) {
            Ok(result) => result,
            Err(status) => {
                if is_dead_object_status(&status) {
                    clear_system_keymint(service);
                }
                // Extract the KeyMint ErrorCode (e.g., -74, -68) so the caller can
                // distinguish "HAL not provisioned" from "parameter rejected".
                return Err(keymint_status_error(
                    &status,
                    &format!("real keymint {service} generateKey failed"),
                ));
            }
        }
    };

    if spec.purposes.contains(&KmKeyPurpose::AttestKey) {
        validate_native_attestation_characteristics(&generated.keyCharacteristics, service)?;
        if generated.certificateChain.is_empty() {
            return Err(keymint_error(
                KmErrorCode::VerificationFailed,
                "attestation issuer certificate missing",
            ));
        }
    }
    let mut cert_chain: Vec<Vec<u8>> = generated
        .certificateChain
        .into_iter()
        .map(|cert| cert.encodedCertificate)
        .collect();
    if let Some(parent) = &parent {
        append_issuer_chain(&mut cert_chain, &parent.cert_chain)?;
    }

    let session = TeeSession {
        key_blob: generated.keyBlob,
        cert_chain,
        algorithm: spec.algorithm,
        hal_service: service,
        km_version,
    };
    session_put(alias, session.clone())?;
    Ok(session)
}

fn validate_native_attestation_characteristics(
    characteristics: &[crate::android::hardware::security::keymint::KeyCharacteristics::KeyCharacteristics],
    service: &str,
) -> Result<()> {
    use crate::android::hardware::security::keymint::{
        KeyParameterValue::KeyParameterValue, SecurityLevel::SecurityLevel, Tag::Tag,
    };
    let expected = if service == SYSTEM_KEYMINT_STRONGBOX {
        SecurityLevel::STRONGBOX
    } else {
        SecurityLevel::TRUSTED_ENVIRONMENT
    };
    // Follow native KeyMint: authority comes from the hardware keyblob, not
    // the CA/KeyUsage appearance of its public certificate. Check the HAL's
    // result instead of merely trusting the requested purpose.
    let attest_only = characteristics
        .iter()
        .filter(|chars| chars.securityLevel == expected)
        .flat_map(|chars| &chars.authorizations)
        .filter(|param| param.tag == Tag::PURPOSE)
        .map(|param| &param.value)
        .eq([&KeyParameterValue::KeyPurpose(KeyPurpose::ATTEST_KEY)]);
    if !attest_only {
        return Err(keymint_error(
            KmErrorCode::IncompatiblePurpose,
            "HAL did not authorize an exclusive hardware ATTEST_KEY",
        ));
    }
    Ok(())
}

fn native_attestation_key(
    request: &AttestationKeyRef,
    parent: &TeeSession,
    service: &str,
) -> Result<NativeAttestationKey> {
    if parent.hal_service != service {
        return Err(keymint_error(
            KmErrorCode::InvalidKeyBlob,
            "issuer belongs to another HAL",
        ));
    }
    let cert = parent
        .cert_chain
        .first()
        .ok_or_else(|| keymint_error(KmErrorCode::InvalidKeyBlob, "issuer certificate missing"))?;
    // generateKey(..., AttestationKey) enforces the parent's keyblob purpose.
    // Do not substitute a general-purpose PKIX CA permission check here.
    let cert = x509_cert::Certificate::from_der(cert).context("parse native issuer certificate")?;
    if cert.tbs_certificate().subject().to_der()? != request.issuer_subject_name {
        return Err(keymint_error(
            KmErrorCode::InvalidArgument,
            "issuer subject mismatch",
        ));
    }
    Ok(NativeAttestationKey {
        keyBlob: parent.key_blob.clone(),
        attestKeyParams: vec![],
        issuerSubjectName: request.issuer_subject_name.clone(),
    })
}

fn append_issuer_chain(chain: &mut Vec<Vec<u8>>, parent: &[Vec<u8>]) -> Result<()> {
    if chain.is_empty() || parent.is_empty() {
        return Err(keymint_error(
            KmErrorCode::VerificationFailed,
            "delegated certificate missing",
        ));
    }
    if chain.len() == 1 {
        chain.extend_from_slice(parent);
    } else if chain[1..] != *parent {
        return Err(keymint_error(
            KmErrorCode::VerificationFailed,
            "unexpected delegated chain",
        ));
    }
    Ok(())
}

fn build_attestation_params(
    app_id_der: &[u8],
    challenge: &[u8],
    spec: &KeySpec,
    km_version: i32,
) -> Result<Vec<KmKeyParameter>> {
    let (algo, default_size) = match spec.algorithm {
        KeyAlgorithm::EcP256 => (KmAlgorithm::Ec, 256u32),
        KeyAlgorithm::Rsa2048 => (KmAlgorithm::Rsa, 2048u32),
        other => {
            return Err(keymint_error(
                KmErrorCode::UnsupportedAlgorithm,
                format!("unsupported attestation key algorithm {other:?}"),
            ));
        }
    };
    let key_size = spec.key_size.unwrap_or(default_size);
    let mut params = vec![
        KeyParam::Algorithm(algo),
        KeyParam::KeySize(KeySizeInBits(key_size)),
        KeyParam::AttestationChallenge(challenge.to_vec()),
        KeyParam::AttestationApplicationId(app_id_der.to_vec()),
        // AOSP Keystore2 adds tag 701 for KeyMint 1.0 and newer. Calling the
        // HAL directly skips that layer: preserve A's creation time, or add
        // the current time for legacy requests. The HAL signs it into the
        // software-enforced list; certificate validity is independent.
        KeyParam::CreationDatetime(spec.creation_datetime.unwrap_or_else(now_date_time)),
    ];
    params.extend(spec.device_properties.iter().cloned());

    // A SIGN certificate is not an attestation issuer: it lacks CA/keyCertSign.
    // Preserve ATTEST_KEY and let the HAL report unsupported purposes instead
    // of returning a key with different privileges.
    let mut purposes = spec.purposes.clone();
    if spec.wrap_key_decrypt_fallback
        && algo == KmAlgorithm::Rsa
        && purposes.contains(&KmKeyPurpose::WrapKey)
        && !purposes.contains(&KmKeyPurpose::Decrypt)
        && spec.paddings.contains(&KmPadding::RsaOaep)
    {
        purposes.push(KmKeyPurpose::Decrypt);
    }
    for p in purposes {
        params.push(KeyParam::Purpose(p));
    }
    if let Some(limit) = spec.usage_count_limit {
        params.push(KeyParam::UsageCountLimit(limit));
    }

    for d in &spec.digests {
        params.push(KeyParam::Digest(*d));
    }

    match algo {
        KmAlgorithm::Rsa => {
            // Real keymint requires RSA_PUBLIC_EXPONENT on every RSA key;
            // without it generateKey fails with INVALID_ARGUMENT.
            params.push(KeyParam::RsaPublicExponent(RsaExponent(
                spec.rsa_public_exponent.unwrap_or(65537),
            )));
            // Padding set: only the app's requested paddings. We used to force
            // all four RSA paddings (PKCS1Sign/PSS/PKCS1Encrypt/OAEP) so the
            // relay's own operations could always begin(), but that also lets
            // *unauthorized* uses succeed, which a probe like DuckDetector's
            // "RSA-PSS key must reject PKCS1 sign" rejects. The relay's begin
            // padding always matches the app's (it derives from the A-side
            // algorithm string, which derives from the app's begin params), so
            // only the requested paddings are needed.
            for p in spec.paddings.iter() {
                params.push(KeyParam::Padding(*p));
            }
            // MGF1 digest for RSA-OAEP. Always push an explicit MGF1 digest so
            // the TEE's key authorization carries the tag. begin(DECRYPT)
            // always sends RsaOaepMgfDigest (see decrypt_begin_params; SHA1 is
            // the default when the app didn't set one). If the authorization
            // omits the tag, the real TEE rejects the operation with
            // INCOMPATIBLE_MGF_DIGEST (-78), whereas a local software keymint
            // would never check it.
            if spec.paddings.contains(&KmPadding::RsaOaep) {
                let mgf = spec.mgf_digest.unwrap_or(KmDigest::Sha1);
                params.push(KeyParam::RsaOaepMgfDigest(mgf));
            }
        }
        KmAlgorithm::Ec => {
            // The real TEE requires an explicit curve for EC keys; without it
            // generateKey fails with UNSUPPORTED_KEY_SIZE (ErrorCode -6).
            params.push(KeyParam::EcCurve(spec.ec_curve.unwrap_or(KmEcCurve::P256)));
        }
        _ => {}
    }

    // The hardware key and its certificate must describe the requested
    // authorization policy. Local enforcement on A does not justify turning
    // an auth-bound B-side key into a NO_AUTH_REQUIRED key.
    params.extend(relay_authorization_params(&spec.user_auth)?);

    // Certificate validity bounds (app-specified or default now / now+10y);
    // real TEEs require NOT_BEFORE/NOT_AFTER (else MISSING_NOT_BEFORE -80).
    params.push(KeyParam::CertificateNotBefore(
        spec.cert_not_before.unwrap_or_else(now_date_time),
    ));
    params.push(KeyParam::CertificateNotAfter(
        spec.cert_not_after.unwrap_or_else(after_date_time),
    ));

    // Certificate subject (DER X500Name), when the app requested one.
    if let Some(subject) = &spec.cert_subject_der {
        params.push(KeyParam::CertificateSubject(subject.clone()));
    }
    // A-side requested certificate serial (CERTIFICATE_SERIAL tag). When
    // absent the TEE mints a random 16-byte serial (looks like garbage to
    // the A-side); passing it through makes the leaf serial deterministic.
    if let Some(serial) = &spec.cert_serial {
        params.push(KeyParam::CertificateSerial(serial.clone()));
    }
    key_params_to_aidl(&params, km_version)
        .with_context(|| ks_err!("encode real TEE attestation parameters"))
}

fn algorithm_from_characteristics(
    chars: &[kmr_wire::keymint::KeyCharacteristics],
) -> Result<KeyAlgorithm> {
    for entry in chars {
        for param in &entry.authorizations {
            if let KeyParam::Algorithm(algo) = param {
                return match algo {
                    KmAlgorithm::Rsa => Ok(KeyAlgorithm::Rsa2048),
                    KmAlgorithm::Ec => Ok(KeyAlgorithm::EcP256),
                    KmAlgorithm::Aes => Ok(KeyAlgorithm::Aes),
                    KmAlgorithm::Hmac => Ok(KeyAlgorithm::Hmac),
                    KmAlgorithm::TripleDes => Ok(KeyAlgorithm::TripleDes),
                    other => Err(keymint_error(
                        KmErrorCode::UnsupportedAlgorithm,
                        format!("unsupported imported wrapped key algorithm {other:?}"),
                    )),
                };
            }
        }
    }
    Err(keymint_error(
        KmErrorCode::InvalidKeyBlob,
        "imported wrapped key characteristics missing algorithm",
    ))
}

/// Imports a wrapped key via the same real HAL that holds `wrapping_alias`,
/// persists the newly created hardware keyblob under `imported_alias`, and
/// returns its converted characteristics and optional certificate chain.
pub fn import_wrapped_key(
    wrapping_alias: &str,
    imported_alias: &str,
    wrapped_key_data: &[u8],
    masking_key: &[u8],
    unwrapping_params: &[KeyParam],
    password_sid: i64,
    biometric_sid: i64,
) -> Result<ImportedWrappedKey> {
    let wrapping = session_get(wrapping_alias)?;
    let keymint = get_system_keymint(wrapping.hal_service)
        .with_context(|| ks_err!("real keymint {} connect failed", wrapping.hal_service))?;
    let aidl_params = key_params_to_aidl(unwrapping_params, wrapping.km_version)
        .with_context(|| ks_err!("encode importWrappedKey unwrapping parameters"))?;

    let created = with_keyblob_upgrade_retry(
        &wrapping,
        |blob| {
            keymint.importWrappedKey(
                wrapped_key_data,
                blob,
                masking_key,
                &aidl_params,
                password_sid,
                biometric_sid,
            )
        },
        || upgrade_session_for_use(wrapping_alias, &wrapping, &*keymint),
    )?;

    let key_characteristics = key_characteristics_from_aidl(&created.keyCharacteristics)
        .context("convert imported wrapped key characteristics")?;
    let algorithm = algorithm_from_characteristics(&key_characteristics)?;
    let cert_chain: Vec<Vec<u8>> = created
        .certificateChain
        .into_iter()
        .map(|cert| cert.encodedCertificate)
        .collect();
    let session = TeeSession {
        key_blob: created.keyBlob,
        cert_chain: cert_chain.clone(),
        algorithm,
        hal_service: wrapping.hal_service,
        km_version: wrapping.km_version,
    };
    session_put(imported_alias, session)?;
    Ok(ImportedWrappedKey {
        alias: imported_alias.to_string(),
        key_characteristics,
        cert_chain,
    })
}

/// Runs a symmetric (`AES`, `3DES`, `HMAC`) operation on the real B-side HAL.
pub fn symmetric_op(
    alias: &str,
    purpose: KeyPurpose,
    op_params: &[KeyParam],
    aad: Option<&[u8]>,
    data: &[u8],
    signature: Option<&[u8]>,
) -> Result<Vec<u8>> {
    let session = session_get(alias)?;
    let keymint = get_system_keymint(session.hal_service)
        .with_context(|| ks_err!("real keymint {} connect failed", session.hal_service))?;
    let aidl_params = key_params_to_aidl(op_params, session.km_version)
        .with_context(|| ks_err!("encode symmetric begin parameters"))?;
    let begin = with_keyblob_upgrade_retry(
        &session,
        |blob| keymint.begin(purpose, blob, &aidl_params, None),
        || upgrade_session_for_use(alias, &session, &*keymint),
    )?;
    let Some(operation) = begin.operation else {
        return Err(anyhow!(
            "real keymint {} begin returned no operation",
            session.hal_service
        ));
    };
    complete_symmetric_op(
        session.hal_service,
        aad,
        data,
        signature,
        |aad_bytes| operation.updateAad(aad_bytes, None, None),
        |chunk| operation.update(chunk, None, None),
        |sig| operation.finish(None, sig, None, None, None),
        || {
            let _ = operation.r#abort();
        },
    )
}

#[allow(clippy::too_many_arguments)]
fn complete_symmetric_op(
    hal_service: &str,
    aad: Option<&[u8]>,
    data: &[u8],
    signature: Option<&[u8]>,
    update_aad: impl FnOnce(&[u8]) -> rsbinder::status::Result<()>,
    update: impl FnOnce(&[u8]) -> rsbinder::status::Result<Vec<u8>>,
    finish: impl FnOnce(Option<&[u8]>) -> rsbinder::status::Result<Vec<u8>>,
    abort: impl FnOnce(),
) -> Result<Vec<u8>> {
    let result = (|| -> Result<Vec<u8>> {
        if let Some(aad_bytes) = aad.filter(|bytes| !bytes.is_empty()) {
            update_aad(aad_bytes).map_err(|status| {
                keymint_status_error(
                    &status,
                    &format!("real keymint {hal_service} updateAad failed"),
                )
            })?;
        }
        let mut out = if !data.is_empty() {
            update(data).map_err(|status| {
                keymint_status_error(
                    &status,
                    &format!("real keymint {hal_service} update failed"),
                )
            })?
        } else {
            Vec::new()
        };
        out.extend_from_slice(&finish(signature).map_err(|status| {
            keymint_status_error(
                &status,
                &format!("real keymint {hal_service} finish failed"),
            )
        })?);
        Ok(out)
    })();
    if result.is_err() {
        abort();
    }
    result
}

/// Preserve the caller's authentication and independent authorization tags.
///
/// Only a request with no explicit authentication policy gets the relay's
/// default NO_AUTH_REQUIRED tag. Explicit policies, including invalid or
/// unsupported combinations, remain for the HAL to validate without silently
/// weakening them. A's HAT is not valid on B, so subsequent hardware operations
/// may still require authentication that the relay cannot provide.
fn relay_authorization_params(user_auth: &[(u32, i64)]) -> Result<Vec<KeyParam>> {
    let mut params = Vec::with_capacity(user_auth.len() + 1);
    if !user_auth.iter().any(|(tag, _)| matches!(*tag, 502..=504)) {
        params.push(KeyParam::NoAuthRequired);
    }
    for (tag, value) in user_auth {
        params.push(match *tag {
            502 => KeyParam::UserSecureId(*value as u64),
            503 => KeyParam::NoAuthRequired,
            504 => KeyParam::UserAuthType(*value as u32),
            505 => KeyParam::AuthTimeout(*value as u32),
            506 => KeyParam::AllowWhileOnBody,
            507 => KeyParam::TrustedUserPresenceRequired,
            508 => KeyParam::TrustedConfirmationRequired,
            509 => KeyParam::UnlockedDeviceRequired,
            other => return Err(anyhow!("unsupported user-auth tag {other}")),
        });
    }
    Ok(params)
}

// ---------------------------------------------------------------------------
// Read-only helpers.
// ---------------------------------------------------------------------------

/// Returns the certificate chain (DER) for `alias`, leaf first.
pub fn get_cert_chain(alias: &str) -> Result<Vec<Vec<u8>>> {
    Ok(session_get(alias)?.cert_chain)
}

/// Returns the SubjectPublicKeyInfo (SPKI, DER) of the leaf certificate.
pub fn get_public_key(alias: &str) -> Result<Vec<u8>> {
    let session = session_get(alias)?;
    let leaf = session
        .cert_chain
        .first()
        .ok_or_else(|| anyhow!("certificate chain empty for '{alias}'"))?;
    spki_from_cert_der(leaf)
}

// ---------------------------------------------------------------------------
// Sign / decrypt / key-agreement operations (real TEE begin/update/finish).
// ---------------------------------------------------------------------------

/// Signs `data` with the TEE key for `alias`.
pub fn sign(alias: &str, data: &[u8], algorithm: &str) -> Result<Vec<u8>> {
    let session = session_get(alias)?;
    let op_params = sign_begin_params(algorithm, session.algorithm, session.km_version)
        .with_context(|| ks_err!("unsupported sign algorithm {algorithm}"))?;
    run_single_input_op(alias, &session, KeyPurpose::SIGN, &op_params, data)
}

/// Decrypts `data` with the TEE key for `alias`.
pub fn decrypt(alias: &str, data: &[u8], algorithm: &str) -> Result<Vec<u8>> {
    let session = session_get(alias)?;
    let op_params = decrypt_begin_params(algorithm, session.algorithm, session.km_version)
        .with_context(|| ks_err!("unsupported decrypt algorithm {algorithm}"))?;
    run_single_input_op(alias, &session, KeyPurpose::DECRYPT, &op_params, data)
}

/// Performs EC key agreement with the TEE key for `alias`. `peer_public_key`
/// must be a DER SubjectPublicKeyInfo, matching the KeyMint operation contract.
pub fn agree_key(alias: &str, peer_public_key: &[u8]) -> Result<Vec<u8>> {
    // Validate before session lookup (which can persist a pending upgrade),
    // and before opening a Binder operation.
    let peer_curve = agreement_peer_curve(peer_public_key)?;
    let session = session_get(alias)?;
    if session.algorithm != KeyAlgorithm::EcP256 {
        return Err(keymint_error(
            KmErrorCode::IncompatibleAlgorithm,
            "agreement requires an EC key",
        ));
    }
    let public_key = session
        .cert_chain
        .first()
        .ok_or_else(|| {
            keymint_error(
                KmErrorCode::InvalidKeyBlob,
                "agreement key has no certificate",
            )
        })
        .and_then(|leaf| {
            spki_from_cert_der(leaf).map_err(|_| {
                keymint_error(
                    KmErrorCode::InvalidKeyBlob,
                    "invalid agreement key certificate",
                )
            })
        })?;
    let local_curve = agreement_peer_curve(&public_key)
        .map_err(|_| keymint_error(KmErrorCode::InvalidKeyBlob, "invalid agreement key SPKI"))?;
    if peer_curve != local_curve {
        return Err(keymint_error(
            KmErrorCode::InvalidArgument,
            "agreement curve mismatch",
        ));
    }
    run_single_input_op(alias, &session, KeyPurpose::AGREE_KEY, &[], peer_public_key)
}

/// Check DER, algorithm, curve and point encoding only. The HAL still validates
/// the public point and the key's authorized purposes. No private key is read.
fn agreement_peer_curve(input: &[u8]) -> Result<KmEcCurve> {
    use der::Decode as _;
    use kmr_common::crypto::ec;
    if input.len() > 164 {
        return Err(keymint_error(
            KmErrorCode::InvalidInputLength,
            "agreement SPKI exceeds 164 bytes",
        ));
    }
    let invalid = || keymint_error(KmErrorCode::InvalidArgument, "invalid agreement peer SPKI");
    let spki = x509_cert::spki::SubjectPublicKeyInfoRef::from_der(input).map_err(|_| invalid())?;
    let point = spki.subject_public_key.as_bytes().ok_or_else(invalid)?;
    if spki.algorithm.oid == ec::X509_X25519_OID {
        if spki.algorithm.parameters.is_some() || point.len() != 32 {
            return Err(invalid());
        }
        return Ok(KmEcCurve::Curve25519);
    }
    if spki.algorithm.oid != ec::X509_NIST_OID {
        return Err(invalid());
    }
    let oid = spki
        .algorithm
        .parameters
        .ok_or_else(invalid)?
        .decode_as::<der::asn1::ObjectIdentifier>()
        .map_err(|_| invalid())?;
    let (curve, size) = match oid {
        ec::ALGO_PARAM_P224_OID => (KmEcCurve::P224, 28),
        ec::ALGO_PARAM_P256_OID => (KmEcCurve::P256, 32),
        ec::ALGO_PARAM_P384_OID => (KmEcCurve::P384, 48),
        ec::ALGO_PARAM_P521_OID => (KmEcCurve::P521, 66),
        _ => return Err(invalid()),
    };
    let valid = match point.first() {
        Some(4) => point.len() == 1 + 2 * size,
        Some(2 | 3) => point.len() == 1 + size,
        _ => false,
    };
    if !valid {
        return Err(invalid());
    }
    Ok(curve)
}

fn with_keyblob_upgrade_retry<T>(
    session: &TeeSession,
    mut begin: impl FnMut(&[u8]) -> rsbinder::status::Result<T>,
    recover: impl FnOnce() -> Result<TeeSession>,
) -> Result<T> {
    let result = match begin(&session.key_blob) {
        Err(status)
            if extract_km_error_code(&status) == Some(KmErrorCode::KeyRequiresUpgrade as i32) =>
        {
            let upgraded = recover()?;
            // Exactly one retry. No update/finish input has been submitted yet.
            begin(&upgraded.key_blob)
        }
        result => result,
    };
    result.map_err(|status| {
        if is_dead_object_status(&status) {
            clear_system_keymint(session.hal_service);
        }
        keymint_status_error(
            &status,
            &format!("real keymint {} key operation failed", session.hal_service),
        )
    })
}

fn run_single_input_op(
    alias: &str,
    session: &TeeSession,
    purpose: KeyPurpose,
    op_params: &[KmKeyParameter],
    input: &[u8],
) -> Result<Vec<u8>> {
    let hal_service = session.hal_service;
    let keymint = get_system_keymint(hal_service)
        .with_context(|| ks_err!("real keymint {hal_service} connect failed"))?;

    let begin = with_keyblob_upgrade_retry(
        session,
        |blob| keymint.begin(purpose, blob, op_params, None),
        || upgrade_session_for_use(alias, session, &*keymint),
    )?;

    let Some(operation) = begin.operation else {
        return Err(anyhow!(
            "real keymint {hal_service} begin returned no operation"
        ));
    };

    complete_single_input_op(
        hal_service,
        purpose,
        input,
        |data| operation.update(data, None, None),
        |data| operation.finish(data, None, None, None, None),
        || {
            let _ = operation.r#abort();
        },
    )
}

fn upgrade_session_for_use(
    alias: &str,
    session: &TeeSession,
    keymint: &dyn IKeyMintDevice,
) -> Result<TeeSession> {
    // Preserve the established persist-before-retry protocol for both begin
    // and native generateKey calls using an existing attestation key. The
    // entry may have been deleted between the caller's `session_get` clone and
    // this lock acquisition; a missing alias must surface the same error a
    // fresh lookup would and must not repersist the stale session.
    let mut sessions = sessions().lock().unwrap();
    let cached = sessions
        .get_mut(alias)
        .ok_or_else(|| anyhow!("no key for alias '{alias}' (call attest first)"))?;
    let upgraded = recover_upgraded_session(
        cached,
        session,
        |blob| {
            keymint.upgradeKey(blob, &[]).map_err(|status| {
                if is_dead_object_status(&status) {
                    clear_system_keymint(session.hal_service);
                }
                keymint_status_error(&status, "real keymint upgradeKey failed")
            })
        },
        |updated| save_session_to_disk(alias, updated),
    )?;
    log::info!(
        "event=keyblob_upgrade_ready alias={alias} hal={}",
        session.hal_service
    );
    Ok(upgraded)
}

fn complete_single_input_op(
    hal_service: &str,
    purpose: KeyPurpose,
    input: &[u8],
    update: impl FnOnce(&[u8]) -> rsbinder::status::Result<Vec<u8>>,
    finish: impl FnOnce(Option<&[u8]>) -> rsbinder::status::Result<Vec<u8>>,
    abort: impl FnOnce(),
) -> Result<Vec<u8>> {
    // Agreement follows Android's one-shot finish(peer SPKI) path. It has no
    // streaming output. Sign/decrypt retain their existing update + finish path.
    // update() may
    // return output early (e.g. a single-block RSA decrypt can deliver the
    // plaintext from update); finish() then returns whatever is left, so both
    // outputs must be concatenated or the operation's result is silently lost.
    let result = (|| -> Result<Vec<u8>> {
        if purpose == KeyPurpose::AGREE_KEY {
            return finish(Some(input)).map_err(|status| {
                keymint_status_error(
                    &status,
                    &format!("real keymint {hal_service} finish failed"),
                )
            });
        }
        let mut out = update(input).map_err(|status| {
            keymint_status_error(
                &status,
                &format!("real keymint {hal_service} update failed"),
            )
        })?;
        out.extend_from_slice(&finish(None).map_err(|status| {
            keymint_status_error(
                &status,
                &format!("real keymint {hal_service} finish failed"),
            )
        })?);
        Ok(out)
    })();

    if result.is_err() {
        abort();
    }
    result
}

// ---------------------------------------------------------------------------
// Begin-parameter builders.
// ---------------------------------------------------------------------------

fn sign_begin_params(
    algorithm: &str,
    key_algorithm: KeyAlgorithm,
    km_version: i32,
) -> Result<Vec<KmKeyParameter>> {
    let params = sign_key_params(algorithm, key_algorithm)?;
    key_params_to_aidl(&params, km_version).with_context(|| ks_err!("encode sign begin parameters"))
}

fn sign_key_params(algorithm: &str, key_algorithm: KeyAlgorithm) -> Result<Vec<KeyParam>> {
    let digest = digest_for_algorithm(algorithm)?;
    let normalized = algorithm.trim().to_ascii_uppercase();
    let scheme = normalized
        .split_once("WITH")
        .map(|(_, scheme)| scheme)
        .ok_or_else(|| {
            keymint_error(
                KmErrorCode::IncompatibleAlgorithm,
                format!("unsupported sign algorithm: {algorithm}"),
            )
        })?;
    Ok(match key_algorithm {
        KeyAlgorithm::EcP256 => {
            if scheme != "ECDSA" {
                return Err(keymint_error(
                    KmErrorCode::IncompatibleAlgorithm,
                    format!("EC key cannot use sign algorithm: {algorithm}"),
                ));
            }
            vec![KeyParam::Digest(digest)]
        }
        KeyAlgorithm::Rsa2048 => {
            let padding = if scheme == "RSA/NOPADDING" {
                if digest != KmDigest::None {
                    return Err(keymint_error(
                        KmErrorCode::IncompatibleDigest,
                        format!("RSA NoPadding requires Digest::NONE: {algorithm}"),
                    ));
                }
                KmPadding::None
            } else if scheme == "RSA/PSS" {
                if digest == KmDigest::None {
                    return Err(keymint_error(
                        KmErrorCode::UnsupportedDigest,
                        format!("RSA-PSS does not support Digest::NONE: {algorithm}"),
                    ));
                }
                KmPadding::RsaPss
            } else if scheme == "RSA" {
                KmPadding::RsaPkcs115Sign
            } else if scheme.starts_with("RSA/") {
                return Err(keymint_error(
                    KmErrorCode::UnsupportedPaddingMode,
                    format!("unsupported RSA sign algorithm: {algorithm}"),
                ));
            } else {
                return Err(keymint_error(
                    KmErrorCode::IncompatibleAlgorithm,
                    format!("RSA key cannot use sign algorithm: {algorithm}"),
                ));
            };
            let mut p = vec![KeyParam::Digest(digest), KeyParam::Padding(padding)];
            if padding == KmPadding::RsaPss {
                // Real TEEs require the MGF digest for PSS; without it
                // begin(SIGN) fails with INCOMPATIBLE_MGF_DIGEST. PSS uses the
                // message digest as its MGF digest.
                p.push(KeyParam::RsaOaepMgfDigest(digest));
            }
            p
        }
        other => {
            return Err(keymint_error(
                KmErrorCode::IncompatibleAlgorithm,
                format!("symmetric key {other:?} cannot use sign algorithm: {algorithm}"),
            ));
        }
    })
}

fn decrypt_begin_params(
    algorithm: &str,
    key_algorithm: KeyAlgorithm,
    km_version: i32,
) -> Result<Vec<KmKeyParameter>> {
    let params = decrypt_key_params(algorithm, key_algorithm)?;
    key_params_to_aidl(&params, km_version)
        .with_context(|| ks_err!("encode decrypt begin parameters"))
}

fn decrypt_key_params(algorithm: &str, key_algorithm: KeyAlgorithm) -> Result<Vec<KeyParam>> {
    if matches!(
        key_algorithm,
        KeyAlgorithm::EcP256 | KeyAlgorithm::Aes | KeyAlgorithm::Hmac | KeyAlgorithm::TripleDes
    ) {
        return Err(keymint_error(
            KmErrorCode::IncompatiblePurpose,
            "non-RSA keys cannot be used for asymmetric decrypt",
        ));
    }

    let normalized = algorithm.trim().to_ascii_uppercase();
    if normalized.starts_with("RSA/OAEP/") {
        let digest = digest_for_algorithm(algorithm)?;
        let mgf = mgf_digest_for_algorithm(algorithm)?;
        // OAEP requires both the digest and the MGF digest at begin(DECRYPT),
        // and the MGF digest must match the one the encryptor requested.
        Ok(vec![
            KeyParam::Padding(KmPadding::RsaOaep),
            KeyParam::Digest(digest),
            KeyParam::RsaOaepMgfDigest(mgf),
        ])
    } else if normalized == "RSA/ECB/NOPADDING" {
        Ok(vec![KeyParam::Padding(KmPadding::None)])
    } else if normalized == "RSA/ECB/PKCS1PADDING" {
        Ok(vec![KeyParam::Padding(KmPadding::RsaPkcs115Encrypt)])
    } else {
        Err(keymint_error(
            KmErrorCode::UnsupportedPaddingMode,
            format!("unsupported RSA decrypt algorithm: {algorithm}"),
        ))
    }
}

/// Parses the MGF1 digest from an OAEP algorithm string like
/// `RSA/OAEP/SHA-256/MGF1-SHA1`. Defaults to SHA1 (the standard OAEP default
/// when no MGF1 is specified).
fn mgf_digest_for_algorithm(algorithm: &str) -> Result<KmDigest> {
    let up = algorithm.to_uppercase();
    if let Some(pos) = up.find("/MGF1-") {
        let token = &up[pos + 6..];
        let digest = parse_digest_token(token).ok_or_else(|| {
            keymint_error(
                KmErrorCode::UnsupportedMgfDigest,
                format!("unsupported OAEP MGF digest in algorithm: {algorithm}"),
            )
        })?;
        if digest == KmDigest::None {
            return Err(keymint_error(
                KmErrorCode::UnsupportedMgfDigest,
                format!("OAEP MGF digest cannot be NONE: {algorithm}"),
            ));
        }
        return Ok(digest);
    }
    Ok(KmDigest::Sha1)
}

fn digest_for_algorithm(algorithm: &str) -> Result<KmDigest> {
    let up = algorithm.trim().to_ascii_uppercase();
    let token = if let Some(rest) = up.strip_prefix("RSA/OAEP/") {
        rest.split('/').next()
    } else {
        up.split_once("WITH").map(|(digest, _)| digest)
    };
    token.and_then(parse_digest_token).ok_or_else(|| {
        keymint_error(
            KmErrorCode::UnsupportedDigest,
            format!("unsupported digest algorithm: {algorithm}"),
        )
    })
}

fn parse_digest_token(token: &str) -> Option<KmDigest> {
    let normalized = token.trim().replace('-', "");
    match normalized.as_str() {
        "NONE" => Some(KmDigest::None),
        "MD5" => Some(KmDigest::Md5),
        "SHA1" => Some(KmDigest::Sha1),
        "SHA224" => Some(KmDigest::Sha224),
        "SHA256" => Some(KmDigest::Sha256),
        "SHA384" => Some(KmDigest::Sha384),
        "SHA512" => Some(KmDigest::Sha512),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// X.509 helpers.
// ---------------------------------------------------------------------------

fn spki_from_cert_der(der: &[u8]) -> Result<Vec<u8>> {
    use x509_cert::{der::Decode as _, der::Encode as _, Certificate};
    let cert = Certificate::from_der(der).with_context(|| ks_err!("parse leaf certificate"))?;
    cert.tbs_certificate()
        .subject_public_key_info()
        .to_der()
        .with_context(|| ks_err!("encode subject public key info"))
}

fn is_dead_object_status(status: &rsbinder::Status) -> bool {
    status.exception_code() == rsbinder::ExceptionCode::TransactionFailed
        && status.transaction_error() == rsbinder::StatusCode::DeadObject
}

#[cfg(test)]
mod version_cache_tests {
    use super::*;
    use crate::keymaster::relay_tee::relay_error_result;
    use std::cell::Cell;

    fn environment() -> VersionEnvironment {
        VersionEnvironment {
            hal_generation: 7,
            properties: ["17", "2026-09-01", "2026-09-01", "2025-12-01", "2025-12-01"]
                .map(|value| Some(value.to_string())),
        }
    }

    fn tags() -> serde_json::Value {
        serde_json::json!({
            "os_version": 170000, "os_patchlevel": 202609,
            "vendor_patchlevel": 20260901, "boot_patchlevel": 20251201,
        })
    }

    fn establish(
        cache: &mut VersionTagCache,
        state: &VersionEnvironment,
        revision: &str,
    ) -> VersionSnapshot {
        cache
            .establish(
                state.clone(),
                || Ok(tags()),
                || Ok(state.clone()),
                |_, _| revision.to_string(),
            )
            .unwrap()
    }

    fn assert_not_configured(result: Result<VersionSnapshot>) {
        assert_eq!(
            relay_error_result(&result.unwrap_err())["keymint_error_code"],
            -64
        );
    }

    #[test]
    fn cache_reads_and_repeated_profiles_reuse_one_established_sample() {
        let mut cache = VersionTagCache::default();
        let state = environment();
        assert_not_configured(cache.read(&state));
        let samples = Cell::new(0);
        for _ in 0..3 {
            let snapshot = cache
                .establish(
                    state.clone(),
                    || {
                        samples.set(samples.get() + 1);
                        Ok(tags())
                    },
                    || Ok(state.clone()),
                    |_, _| "one-real-sample".to_string(),
                )
                .unwrap();
            assert_eq!(snapshot.revision, "one-real-sample");
            assert_eq!(cache.read(&state).unwrap(), snapshot);
        }
        assert_eq!(samples.get(), 1);
    }

    #[test]
    fn every_spl_property_change_latches_stale_until_normal_profile_sampling() {
        let original = environment();
        for index in 0..original.properties.len() {
            let mut cache = VersionTagCache::default();
            let old = establish(&mut cache, &original, "old-profile");
            let mut changed = original.clone();
            changed.properties[index] = Some("new-raw-value".to_string());
            assert_not_configured(cache.read(&changed));
            // Restoring the old raw values cannot revive stale HAL evidence.
            assert_not_configured(cache.read(&original));
            let new = establish(&mut cache, &changed, "new-profile");
            assert_eq!(new.tags, old.tags);
            assert_ne!(new.revision, old.revision);
            assert_eq!(cache.read(&changed).unwrap(), new);
            assert_eq!(
                relay_error_result(
                    &new.validate_expected(&old.revision, &[170000, 202609, 20260901, 20251201])
                        .unwrap_err()
                )["keymint_error_code"],
                -101
            );
        }
    }

    #[test]
    fn hal_generation_change_invalidates_even_with_identical_properties_and_tags() {
        let mut cache = VersionTagCache::default();
        let before = environment();
        establish(&mut cache, &before, "before-hal-restart");
        let mut after = before.clone();
        after.hal_generation += 1;
        assert_not_configured(cache.read(&after));
        assert_not_configured(cache.read(&before));
        let fresh = establish(&mut cache, &after, "after-hal-restart");
        assert_eq!(cache.read(&after).unwrap(), fresh);
    }

    #[test]
    fn unknown_properties_or_failed_profile_sampling_cannot_revive_old_evidence() {
        let mut cache = VersionTagCache::default();
        let state = environment();
        establish(&mut cache, &state, "first");
        assert!(cache
            .observe(Err(version_cache_error("property read unavailable")))
            .is_err());
        assert_not_configured(cache.read(&state));
        assert_not_configured(cache.establish(
            state.clone(),
            || Err(version_cache_error("sample failed")),
            || Ok(state.clone()),
            |_, _| panic!("failed samples have no revision"),
        ));
        assert_not_configured(cache.read(&state));
        establish(&mut cache, &state, "recovered-through-profile");
        assert!(cache.read(&state).is_ok());
    }

    #[test]
    fn state_changes_during_sampling_are_rejected_without_retry_or_publication() {
        let state = environment();
        for change_generation in [false, true] {
            let mut cache = VersionTagCache::default();
            let mut after = state.clone();
            if change_generation {
                after.hal_generation += 1;
            } else {
                after.properties[1] = Some("2026-10-01".to_string());
            }
            let samples = Cell::new(0);
            assert_not_configured(cache.establish(
                state.clone(),
                || {
                    samples.set(samples.get() + 1);
                    Ok(tags())
                },
                || Ok(after),
                |_, _| panic!("unstable samples have no revision"),
            ));
            assert_eq!(samples.get(), 1);
            assert_not_configured(cache.read(&state));
        }
    }

    #[test]
    fn raw_properties_are_not_converted_to_expected_tags_or_hardware_acceptance() {
        let mut cache = VersionTagCache::default();
        let mut state = environment();
        state.properties[4] = Some("2026-09-01".to_string());
        let snapshot = establish(&mut cache, &state, "hal-values-only");
        snapshot
            .validate_expected("hal-values-only", &[170000, 202609, 20260901, 20251201])
            .unwrap();
        assert!(snapshot
            .validate_expected("hal-values-only", &[170000, 202609, 20260901, 20260901])
            .is_err());
    }

    #[test]
    fn revision_is_stable_for_one_sample_and_new_for_each_explicit_reestablishment() {
        let mut cache = VersionTagCache::default();
        let first_state = environment();
        let first = cache
            .establish(
                first_state.clone(),
                || Ok(tags()),
                || Ok(first_state.clone()),
                version_revision,
            )
            .unwrap();
        assert_eq!(cache.read(&first_state).unwrap().revision, first.revision);
        let mut second_state = first_state;
        second_state.hal_generation += 1;
        let second = cache
            .establish(
                second_state.clone(),
                || Ok(tags()),
                || Ok(second_state.clone()),
                version_revision,
            )
            .unwrap();
        assert_ne!(first.revision, second.revision);
    }
}

#[cfg(test)]
mod version_tag_tests {
    use super::*;
    use crate::android::hardware::security::keymint::{
        KeyCharacteristics::KeyCharacteristics, KeyParameterValue::KeyParameterValue,
        SecurityLevel::SecurityLevel, Tag::Tag,
    };

    fn characteristics() -> Vec<KeyCharacteristics> {
        vec![KeyCharacteristics {
            securityLevel: SecurityLevel::TRUSTED_ENVIRONMENT,
            authorizations: [
                (Tag::OS_VERSION, 170000),
                (Tag::OS_PATCHLEVEL, 202609),
                (Tag::VENDOR_PATCHLEVEL, 20260901),
                (Tag::BOOT_PATCHLEVEL, 20251201),
            ]
            .into_iter()
            .map(|(tag, value)| KmKeyParameter {
                tag,
                value: KeyParameterValue::Integer(value),
            })
            .collect(),
        }]
    }

    #[test]
    fn reads_hardware_dates_without_using_properties_or_software_tags() {
        let mut chars = characteristics();
        let mut software = characteristics().remove(0);
        software.securityLevel = SecurityLevel::KEYSTORE;
        software.authorizations[3].value = KeyParameterValue::Integer(20260901);
        chars.push(software);
        assert_eq!(
            version_tags_from_characteristics(&chars).unwrap(),
            serde_json::json!({
                "os_version": 170000, "os_patchlevel": 202609,
                "vendor_patchlevel": 20260901, "boot_patchlevel": 20251201,
            })
        );
    }

    #[test]
    fn optional_partition_tags_are_absent_and_malformed_or_duplicate_values_fail() {
        let mut chars = characteristics();
        chars[0].authorizations.truncate(2);
        assert!(version_tags_from_characteristics(&chars).unwrap()["boot_patchlevel"].is_null());
        chars[0].authorizations[0].value = KeyParameterValue::Integer(-1);
        assert!(version_tags_from_characteristics(&chars).is_err());
        let mut chars = characteristics();
        let duplicate = chars[0].authorizations[0].clone();
        chars[0].authorizations.push(duplicate);
        assert!(version_tags_from_characteristics(&chars).is_err());
        assert!(version_tags_from_characteristics(&[]).is_err());
    }

    #[test]
    fn snapshot_uses_only_standard_ephemeral_aes_params_for_every_keymint_version() {
        let params = version_sample_params();
        assert!(!params.iter().any(|param| matches!(
            param,
            KeyParam::AttestationChallenge(_)
                | KeyParam::RollbackResistance
                | KeyParam::OsVersion(_)
                | KeyParam::BootPatchlevel(_)
        )));
        for version in [100, 200, 300, 400, 500] {
            assert_eq!(
                key_params_to_aidl(&params, version).unwrap().len(),
                params.len()
            );
        }
    }
}

#[cfg(test)]
mod creation_datetime_tests {
    use super::*;
    use crate::android::hardware::security::keymint::{
        KeyParameterValue::KeyParameterValue, Tag::Tag,
    };

    // Parameter construction only: no Binder, key generation, or TEE calls.
    fn creation_timestamps(spec: &KeySpec, version: i32) -> Vec<i64> {
        build_attestation_params(b"app", b"challenge", spec, version)
            .unwrap()
            .into_iter()
            .filter(|param| param.tag == Tag::CREATION_DATETIME)
            .map(|param| match param.value {
                KeyParameterValue::DateTime(ms) => ms,
                other => panic!("creation time must use the AIDL DateTime variant: {other:?}"),
            })
            .collect()
    }

    #[test]
    fn forwarded_creation_datetime_reaches_each_keymint_version_once() {
        let requested = 1_793_284_488_065;
        for version in [100, 200, 300, 400, 500] {
            for algorithm in [KeyAlgorithm::EcP256, KeyAlgorithm::Rsa2048] {
                let spec = KeySpec {
                    algorithm,
                    purposes: vec![KmKeyPurpose::Sign, KmKeyPurpose::Verify],
                    digests: vec![KmDigest::Sha256],
                    creation_datetime: Some(DateTime {
                        ms_since_epoch: requested,
                    }),
                    cert_not_before: Some(DateTime { ms_since_epoch: 0 }),
                    cert_not_after: Some(DateTime {
                        ms_since_epoch: 253_402_300_799_000,
                    }),
                    ..Default::default()
                };
                assert_eq!(creation_timestamps(&spec, version), vec![requested]);
            }
        }
    }

    #[test]
    fn legacy_request_uses_current_time_instead_of_certificate_not_before() {
        let spec = KeySpec {
            purposes: vec![KmKeyPurpose::Sign, KmKeyPurpose::Verify],
            digests: vec![KmDigest::Sha256],
            cert_not_before: Some(DateTime { ms_since_epoch: 0 }),
            ..Default::default()
        };
        for version in [100, 200, 300, 400, 500] {
            let before = now_date_time().ms_since_epoch;
            let values = creation_timestamps(&spec, version);
            let after = now_date_time().ms_since_epoch;
            assert_eq!(values.len(), 1);
            assert!((before..=after).contains(&values[0]));
        }
    }
}
#[cfg(test)]
mod device_property_forwarding_tests {
    use super::*;
    use crate::android::hardware::security::keymint::KeyParameterValue::KeyParameterValue;

    // Only constructs AIDL values; never connects to Binder or invokes a TEE.
    fn request_properties(properties: Vec<KeyParam>, version: i32) -> Vec<(u32, Vec<u8>)> {
        let spec = KeySpec {
            purposes: vec![KmKeyPurpose::Sign, KmKeyPurpose::Verify],
            digests: vec![KmDigest::Sha256],
            device_properties: properties,
            ..Default::default()
        };
        build_attestation_params(&[1], &[2], &spec, version)
            .unwrap()
            .into_iter()
            .filter_map(|param| {
                let tag = param.tag.0 as u32 & 0x0fff_ffff;
                if (710..=717).contains(&tag) {
                    let KeyParameterValue::Blob(bytes) = param.value else {
                        panic!("device ID must be a blob")
                    };
                    Some((tag, bytes))
                } else {
                    None
                }
            })
            .collect()
    }

    #[test]
    fn requested_properties_reach_aidl_without_implicit_ids() {
        for version in [100, 200, 300, 400, 500] {
            assert!(request_properties(Vec::new(), version).is_empty());
            assert_eq!(
                request_properties(
                    vec![
                        KeyParam::AttestationIdBrand(b"OnePlus".to_vec()),
                        KeyParam::AttestationIdDevice(b"OP591BL1".to_vec()),
                        KeyParam::AttestationIdProduct(b"PHB110".to_vec()),
                        KeyParam::AttestationIdManufacturer(b"OnePlus".to_vec()),
                        KeyParam::AttestationIdModel(b"PHB110".to_vec()),
                    ],
                    version
                ),
                vec![
                    (710, b"OnePlus".to_vec()),
                    (711, b"OP591BL1".to_vec()),
                    (712, b"PHB110".to_vec()),
                    (716, b"OnePlus".to_vec()),
                    (717, b"PHB110".to_vec()),
                ]
            );
            assert_eq!(
                request_properties(
                    vec![
                        KeyParam::AttestationIdModel(vec![0, 255, 65]),
                        KeyParam::AttestationIdBrand(Vec::new())
                    ],
                    version
                ),
                vec![(717, vec![0, 255, 65]), (710, Vec::new())]
            );
        }
    }
}

#[cfg(test)]
mod identity_profile_tests {
    use super::*;

    fn generate_ephemeral_session(mut params: Vec<KeyParam>) -> TeeSession {
        let algorithm = if params.contains(&KeyParam::Algorithm(KmAlgorithm::Rsa)) {
            KeyAlgorithm::Rsa2048
        } else {
            KeyAlgorithm::EcP256
        };
        let keymint = get_system_keymint(SYSTEM_KEYMINT_DEFAULT).unwrap();
        let km_version = probe_keymint_version(&keymint);
        params.extend([
            KeyParam::NoAuthRequired,
            KeyParam::CertificateNotBefore(now_date_time()),
            KeyParam::CertificateNotAfter(after_date_time()),
        ]);
        let params = key_params_to_aidl(&params, km_version).unwrap();
        let result = keymint.generateKey(&params, None).unwrap_or_else(|status| {
            panic!(
                "{}",
                keymint_status_error(&status, "ephemeral capability generateKey failed")
            )
        });
        TeeSession {
            key_blob: result.keyBlob,
            cert_chain: result
                .certificateChain
                .into_iter()
                .map(|cert| cert.encodedCertificate)
                .collect(),
            algorithm,
            hal_service: SYSTEM_KEYMINT_DEFAULT,
            km_version,
        }
    }

    fn generate_ephemeral_key(params: Vec<KeyParam>) -> (Vec<u8>, i32) {
        let session = generate_ephemeral_session(params);
        (session.key_blob, session.km_version)
    }

    fn begin_ephemeral_key(
        key_blob: &[u8],
        km_version: i32,
        purpose: KeyPurpose,
        params: Vec<KeyParam>,
    ) -> rsbinder::Strong<
        dyn crate::android::hardware::security::keymint::IKeyMintOperation::IKeyMintOperation,
    > {
        let keymint = get_system_keymint(SYSTEM_KEYMINT_DEFAULT).unwrap();
        let params = key_params_to_aidl(&params, km_version).unwrap();
        let result = keymint
            .begin(purpose, key_blob, &params, None)
            .unwrap_or_else(|status| {
                panic!(
                    "{}",
                    keymint_status_error(&status, "ephemeral capability begin failed")
                )
            });
        result
            .operation
            .expect("capability begin returned no operation")
    }

    fn run_ephemeral_key(
        key_blob: &[u8],
        km_version: i32,
        purpose: KeyPurpose,
        params: Vec<KeyParam>,
        input: &[u8],
    ) -> Vec<u8> {
        let operation = begin_ephemeral_key(key_blob, km_version, purpose, params);
        let mut output = operation
            .update(input, None, None)
            .unwrap_or_else(|status| {
                panic!(
                    "{}",
                    keymint_status_error(&status, "ephemeral capability update failed")
                )
            });
        output.extend_from_slice(
            &operation
                .finish(None, None, None, None, None)
                .unwrap_or_else(|status| {
                    panic!(
                        "{}",
                        keymint_status_error(&status, "ephemeral capability finish failed")
                    )
                }),
        );
        output
    }

    #[test]
    #[ignore = "requires a connected Android device with a real KeyMint HAL"]
    fn live_default_keymint_profile_is_self_consistent() {
        rsbinder::ProcessState::init_default().expect("initialize Binder process state");
        let profile = identity_profile().expect("read real KeyMint identity profile");
        println!("profile={profile:?}");
        assert_eq!(profile.security_level, 1);
        assert_eq!(profile.profile_version, profile.interface_version * 100);
        assert!(matches!(
            profile.hardware_version,
            100 | 200 | 300 | 400 | 500
        ));
        assert_eq!(profile.interface_hash.len(), 40);
        assert!(profile
            .interface_hash
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit()));
        assert!(!profile.keymint_name.trim().is_empty());
    }

    #[test]
    #[ignore = "requires a connected Android device with a real KeyMint HAL"]
    fn live_default_keymint_algorithm_capabilities() {
        rsbinder::ProcessState::init_default().expect("initialize Binder process state");

        let (raw_rsa, km_version) = generate_ephemeral_key(vec![
            KeyParam::Algorithm(KmAlgorithm::Rsa),
            KeyParam::KeySize(KeySizeInBits(2048)),
            KeyParam::RsaPublicExponent(RsaExponent(65537)),
            KeyParam::Purpose(KmKeyPurpose::Sign),
            KeyParam::Purpose(KmKeyPurpose::Decrypt),
            KeyParam::Digest(KmDigest::None),
            KeyParam::Padding(KmPadding::None),
        ]);
        let raw_signature = run_ephemeral_key(
            &raw_rsa,
            km_version,
            KeyPurpose::SIGN,
            sign_key_params("NONEwithRSA/NoPadding", KeyAlgorithm::Rsa2048).unwrap(),
            b"raw-rsa",
        );
        assert_eq!(raw_signature.len(), 256);
        let raw_plaintext = run_ephemeral_key(
            &raw_rsa,
            km_version,
            KeyPurpose::DECRYPT,
            decrypt_key_params("RSA/ECB/NoPadding", KeyAlgorithm::Rsa2048).unwrap(),
            &[0; 256],
        );
        assert!(!raw_plaintext.is_empty());

        let (sha224_rsa, km_version) = generate_ephemeral_key(vec![
            KeyParam::Algorithm(KmAlgorithm::Rsa),
            KeyParam::KeySize(KeySizeInBits(2048)),
            KeyParam::RsaPublicExponent(RsaExponent(65537)),
            KeyParam::Purpose(KmKeyPurpose::Sign),
            KeyParam::Digest(KmDigest::Sha224),
            KeyParam::Padding(KmPadding::RsaPkcs115Sign),
            KeyParam::Padding(KmPadding::RsaPss),
        ]);
        for algorithm in ["SHA224withRSA", "SHA224withRSA/PSS"] {
            let signature = run_ephemeral_key(
                &sha224_rsa,
                km_version,
                KeyPurpose::SIGN,
                sign_key_params(algorithm, KeyAlgorithm::Rsa2048).unwrap(),
                b"sha224-rsa",
            );
            assert_eq!(signature.len(), 256, "algorithm={algorithm}");
        }

        let (md5_rsa, km_version) = generate_ephemeral_key(vec![
            KeyParam::Algorithm(KmAlgorithm::Rsa),
            KeyParam::KeySize(KeySizeInBits(2048)),
            KeyParam::RsaPublicExponent(RsaExponent(65537)),
            KeyParam::Purpose(KmKeyPurpose::Sign),
            KeyParam::Digest(KmDigest::Md5),
            KeyParam::Padding(KmPadding::RsaPkcs115Sign),
            KeyParam::Padding(KmPadding::RsaPss),
        ]);
        for algorithm in ["MD5withRSA", "MD5withRSA/PSS"] {
            let signature = run_ephemeral_key(
                &md5_rsa,
                km_version,
                KeyPurpose::SIGN,
                sign_key_params(algorithm, KeyAlgorithm::Rsa2048).unwrap(),
                b"md5-rsa",
            );
            assert_eq!(signature.len(), 256, "algorithm={algorithm}");
        }

        let (sha224_oaep, km_version) = generate_ephemeral_key(vec![
            KeyParam::Algorithm(KmAlgorithm::Rsa),
            KeyParam::KeySize(KeySizeInBits(2048)),
            KeyParam::RsaPublicExponent(RsaExponent(65537)),
            KeyParam::Purpose(KmKeyPurpose::Decrypt),
            KeyParam::Digest(KmDigest::Sha224),
            KeyParam::Padding(KmPadding::RsaOaep),
            KeyParam::RsaOaepMgfDigest(KmDigest::Sha224),
        ]);
        let operation = begin_ephemeral_key(
            &sha224_oaep,
            km_version,
            KeyPurpose::DECRYPT,
            decrypt_key_params("RSA/OAEP/SHA-224/MGF1-SHA224", KeyAlgorithm::Rsa2048).unwrap(),
        );
        operation.r#abort().unwrap();

        let (md5_oaep, km_version) = generate_ephemeral_key(vec![
            KeyParam::Algorithm(KmAlgorithm::Rsa),
            KeyParam::KeySize(KeySizeInBits(2048)),
            KeyParam::RsaPublicExponent(RsaExponent(65537)),
            KeyParam::Purpose(KmKeyPurpose::Decrypt),
            KeyParam::Digest(KmDigest::Md5),
            KeyParam::Padding(KmPadding::RsaOaep),
            KeyParam::RsaOaepMgfDigest(KmDigest::Md5),
        ]);
        let operation = begin_ephemeral_key(
            &md5_oaep,
            km_version,
            KeyPurpose::DECRYPT,
            decrypt_key_params("RSA/OAEP/MD5/MGF1-MD5", KeyAlgorithm::Rsa2048).unwrap(),
        );
        operation.r#abort().unwrap();

        let (ec, km_version) = generate_ephemeral_key(vec![
            KeyParam::Algorithm(KmAlgorithm::Ec),
            KeyParam::KeySize(KeySizeInBits(256)),
            KeyParam::EcCurve(KmEcCurve::P256),
            KeyParam::Purpose(KmKeyPurpose::Sign),
            KeyParam::Digest(KmDigest::None),
            KeyParam::Digest(KmDigest::Sha224),
        ]);
        for algorithm in ["NONEwithECDSA", "SHA224withECDSA"] {
            let signature = run_ephemeral_key(
                &ec,
                km_version,
                KeyPurpose::SIGN,
                sign_key_params(algorithm, KeyAlgorithm::EcP256).unwrap(),
                b"ec-sign",
            );
            assert!(!signature.is_empty(), "algorithm={algorithm}");
        }
    }
}

#[cfg(test)]
mod native_attestation_tests {
    use super::*;
    use crate::keymaster::relay_tee::relay_error_result;

    fn parent(ca: bool, cert_sign: bool) -> TeeSession {
        let key = rcgen::KeyPair::generate().unwrap();
        let mut params = rcgen::CertificateParams::new(Vec::<String>::new()).unwrap();
        params.is_ca = if ca {
            rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained)
        } else {
            rcgen::IsCa::ExplicitNoCa
        };
        params.key_usages = vec![if cert_sign {
            rcgen::KeyUsagePurpose::KeyCertSign
        } else {
            rcgen::KeyUsagePurpose::DigitalSignature
        }];
        let certificate = params.self_signed(&key).unwrap();
        TeeSession {
            key_blob: vec![1, 2, 3],
            cert_chain: vec![certificate.der().to_vec()],
            algorithm: KeyAlgorithm::EcP256,
            hal_service: SYSTEM_KEYMINT_DEFAULT,
            km_version: 500,
        }
    }

    fn request(parent: &TeeSession) -> AttestationKeyRef {
        let cert = x509_cert::Certificate::from_der(&parent.cert_chain[0]).unwrap();
        AttestationKeyRef {
            alias: "test-attest-key".into(),
            issuer_subject_name: cert.tbs_certificate().subject().to_der().unwrap(),
        }
    }

    #[test]
    fn native_issuer_uses_the_existing_blob_without_pkix_ca_gating() {
        for (ca, cert_sign) in [(false, false), (false, true), (true, false), (true, true)] {
            let parent = parent(ca, cert_sign);
            let request = request(&parent);
            let native = native_attestation_key(&request, &parent, SYSTEM_KEYMINT_DEFAULT).unwrap();
            assert_eq!(native.keyBlob, parent.key_blob);
            assert_eq!(native.issuerSubjectName, request.issuer_subject_name);
            assert!(native.attestKeyParams.is_empty());
        }
    }

    #[test]
    fn hal_must_authorize_an_exclusive_attest_key_in_the_correct_hardware() {
        use crate::android::hardware::security::keymint::{
            KeyCharacteristics::KeyCharacteristics, SecurityLevel::SecurityLevel,
        };
        for (level, purposes, service, accepted) in [
            (
                SecurityLevel::TRUSTED_ENVIRONMENT,
                vec![KmKeyPurpose::AttestKey],
                SYSTEM_KEYMINT_DEFAULT,
                true,
            ),
            (
                SecurityLevel::STRONGBOX,
                vec![KmKeyPurpose::AttestKey],
                SYSTEM_KEYMINT_STRONGBOX,
                true,
            ),
            (
                SecurityLevel::TRUSTED_ENVIRONMENT,
                vec![KmKeyPurpose::Sign],
                SYSTEM_KEYMINT_DEFAULT,
                false,
            ),
            (
                SecurityLevel::SOFTWARE,
                vec![KmKeyPurpose::AttestKey],
                SYSTEM_KEYMINT_DEFAULT,
                false,
            ),
            (
                SecurityLevel::TRUSTED_ENVIRONMENT,
                vec![KmKeyPurpose::AttestKey, KmKeyPurpose::Sign],
                SYSTEM_KEYMINT_DEFAULT,
                false,
            ),
            (
                SecurityLevel::TRUSTED_ENVIRONMENT,
                vec![KmKeyPurpose::AttestKey],
                SYSTEM_KEYMINT_STRONGBOX,
                false,
            ),
        ] {
            let params: Vec<_> = purposes.into_iter().map(KeyParam::Purpose).collect();
            let chars = [KeyCharacteristics {
                securityLevel: level,
                authorizations: key_params_to_aidl(&params, 200).unwrap(),
            }];
            let result = validate_native_attestation_characteristics(&chars, service);
            assert_eq!(result.is_ok(), accepted);
            if let Err(error) = result {
                assert_eq!(
                    relay_error_result(&error)["keymint_error_code"],
                    KmErrorCode::IncompatiblePurpose as i32
                );
            }
        }
        assert!(validate_native_attestation_characteristics(&[], SYSTEM_KEYMINT_DEFAULT).is_err());
    }

    #[test]
    fn native_issuer_rejects_wrong_hal_and_subject_without_a_hal_call() {
        let parent = parent(true, true);
        let mut request = request(&parent);
        let error =
            native_attestation_key(&request, &parent, SYSTEM_KEYMINT_STRONGBOX).unwrap_err();
        assert_eq!(
            relay_error_result(&error)["keymint_error_code"],
            KmErrorCode::InvalidKeyBlob as i32
        );
        request.issuer_subject_name = vec![0x30, 0];
        let error = native_attestation_key(&request, &parent, SYSTEM_KEYMINT_DEFAULT).unwrap_err();
        assert_eq!(
            relay_error_result(&error)["keymint_error_code"],
            KmErrorCode::InvalidArgument as i32
        );
    }

    #[test]
    fn native_leaf_is_joined_to_the_unchanged_parent_chain_once() {
        let parent = vec![vec![2], vec![3]];
        let mut chain = vec![vec![1]];
        append_issuer_chain(&mut chain, &parent).unwrap();
        assert_eq!(chain, vec![vec![1], vec![2], vec![3]]);
        append_issuer_chain(&mut chain, &parent).unwrap();
        assert_eq!(chain, vec![vec![1], vec![2], vec![3]]);
        assert!(append_issuer_chain(&mut vec![vec![1], vec![9]], &parent).is_err());
        assert!(append_issuer_chain(&mut vec![], &parent).is_err());
    }

    #[test]
    fn auth_and_unlock_constraints_reach_every_supported_keymint_version() {
        use crate::android::hardware::security::keymint::Tag::Tag;
        let spec = KeySpec {
            purposes: vec![KmKeyPurpose::Sign],
            user_auth: vec![(502, 42), (504, 2), (505, 5), (509, 1)],
            ..KeySpec::default()
        };
        for version in [100, 200, 300, 400, 500] {
            let params = build_attestation_params(b"app", b"challenge", &spec, version).unwrap();
            let auths: Vec<_> = params
                .into_iter()
                .filter(|param| {
                    matches!(
                        param.tag,
                        Tag::USER_SECURE_ID
                            | Tag::USER_AUTH_TYPE
                            | Tag::AUTH_TIMEOUT
                            | Tag::NO_AUTH_REQUIRED
                            | Tag::UNLOCKED_DEVICE_REQUIRED
                    )
                })
                .collect();
            assert_eq!(
                auths,
                key_params_to_aidl(
                    &[
                        KeyParam::UserSecureId(42),
                        KeyParam::UserAuthType(2),
                        KeyParam::AuthTimeout(5),
                        KeyParam::UnlockedDeviceRequired,
                    ],
                    version
                )
                .unwrap()
            );
        }
    }
}

#[cfg(test)]
mod attestation_purpose_tests {
    use super::*;
    use crate::android::hardware::security::keymint::Tag::Tag;

    #[test]
    fn attest_key_is_not_replaced_with_a_signing_key() {
        for algorithm in [KeyAlgorithm::EcP256, KeyAlgorithm::Rsa2048] {
            for explicit_signing_params in [false, true] {
                let spec = KeySpec {
                    algorithm,
                    purposes: vec![KmKeyPurpose::AttestKey],
                    digests: if explicit_signing_params {
                        vec![KmDigest::Sha384]
                    } else {
                        vec![]
                    },
                    paddings: if explicit_signing_params && algorithm == KeyAlgorithm::Rsa2048 {
                        vec![KmPadding::RsaPss]
                    } else {
                        vec![]
                    },
                    ..KeySpec::default()
                };
                for version in [100, 200, 300, 400, 500] {
                    let params =
                        build_attestation_params(b"appid", b"challenge", &spec, version).unwrap();
                    let actual: Vec<_> = params
                        .iter()
                        .filter(|p| matches!(p.tag, Tag::PURPOSE | Tag::DIGEST | Tag::PADDING))
                        .collect();
                    let mut expected = vec![KeyParam::Purpose(KmKeyPurpose::AttestKey)];
                    expected.extend(spec.digests.iter().copied().map(KeyParam::Digest));
                    expected.extend(spec.paddings.iter().copied().map(KeyParam::Padding));
                    let expected = key_params_to_aidl(&expected, version).unwrap();
                    assert_eq!(actual, expected.iter().collect::<Vec<_>>());
                }
            }
        }
    }
}

#[cfg(test)]
mod agreement_tests {
    use super::*;
    use crate::keymaster::relay_tee::relay_error_result;
    use der::{
        asn1::{BitStringRef, ObjectIdentifier},
        AnyRef, Encode,
    };
    use kmr_common::crypto::ec;
    use std::cell::Cell;

    fn spki(oid: ObjectIdentifier, curve: Option<ObjectIdentifier>, point: &[u8]) -> Vec<u8> {
        x509_cert::spki::SubjectPublicKeyInfoRef {
            algorithm: x509_cert::spki::AlgorithmIdentifierRef {
                oid,
                parameters: curve.as_ref().map(AnyRef::from),
            },
            subject_public_key: BitStringRef::from_bytes(point).unwrap(),
        }
        .to_der()
        .unwrap()
    }

    #[test]
    fn peer_spki_checks_encoding_without_hal() {
        for (oid, curve, size) in [
            (ec::ALGO_PARAM_P224_OID, KmEcCurve::P224, 28),
            (ec::ALGO_PARAM_P256_OID, KmEcCurve::P256, 32),
            (ec::ALGO_PARAM_P384_OID, KmEcCurve::P384, 48),
            (ec::ALGO_PARAM_P521_OID, KmEcCurve::P521, 66),
        ] {
            // Synthetic points exercise encoding only, never sent to a HAL.
            let mut point = vec![1; 1 + 2 * size];
            point[0] = 4;
            let encoded = spki(ec::X509_NIST_OID, Some(oid), &point);
            assert_eq!(agreement_peer_curve(&encoded).unwrap(), curve);
            let mut trailing = encoded.clone();
            trailing.push(0);
            assert!(agreement_peer_curve(&trailing).is_err());
            assert!(agreement_peer_curve(&encoded[..encoded.len() - 1]).is_err());
        }
        let xdh = spki(ec::X509_X25519_OID, None, &[1; 32]);
        assert_eq!(agreement_peer_curve(&xdh).unwrap(), KmEcCurve::Curve25519);
        for invalid in [
            vec![],
            vec![0],
            spki(ec::X509_ED25519_OID, None, &[1; 32]),
            spki(ec::X509_X25519_OID, None, &[1; 31]),
            spki(ec::X509_X25519_OID, Some(ec::ALGO_PARAM_P256_OID), &[1; 32]),
            spki(ec::X509_NIST_OID, None, &[1; 65]),
            spki(ec::X509_NIST_OID, Some(ec::ALGO_PARAM_P256_OID), &[1; 65]),
        ] {
            let error = agreement_peer_curve(&invalid).unwrap_err();
            assert_eq!(relay_error_result(&error)["keymint_error_code"], -38);
        }
        assert_eq!(
            relay_error_result(&agreement_peer_curve(&[0; 165]).unwrap_err())["keymint_error_code"],
            -21
        );
    }

    #[test]
    fn agreement_uses_only_finish_and_keeps_raw_output() {
        let expected = vec![0; 32];
        let output = complete_single_input_op(
            "mock",
            KeyPurpose::AGREE_KEY,
            b"peer-spki",
            |_| panic!("agreement must not call update"),
            |input| {
                assert_eq!(input, Some(b"peer-spki".as_slice()));
                Ok(expected.clone())
            },
            || panic!("successful finish must not abort"),
        )
        .unwrap();
        assert_eq!(output, expected);
    }

    #[test]
    fn agreement_error_is_preserved_without_repeating_finish() {
        let aborted = Cell::new(0);
        let error = complete_single_input_op(
            "mock",
            KeyPurpose::AGREE_KEY,
            b"peer-spki",
            |_| panic!("agreement must not call update"),
            |_| Err(rsbinder::Status::new_service_specific_error(-38, None)),
            || aborted.set(aborted.get() + 1),
        )
        .unwrap_err();
        assert_eq!(relay_error_result(&error)["keymint_error_code"], -38);
        assert_eq!(aborted.get(), 1);
    }

    #[test]
    fn sign_and_decrypt_still_concatenate_update_and_finish_output() {
        for purpose in [KeyPurpose::SIGN, KeyPurpose::DECRYPT] {
            let output = complete_single_input_op(
                "mock",
                purpose,
                b"input",
                |input| {
                    assert_eq!(input, b"input");
                    Ok(vec![1, 2])
                },
                |input| {
                    assert!(input.is_none());
                    Ok(vec![3])
                },
                || panic!("successful operation must not abort"),
            )
            .unwrap();
            assert_eq!(output, [1, 2, 3]);
        }
    }

    #[test]
    fn agreement_generation_does_not_add_sign_digest_or_padding() {
        use crate::android::hardware::security::keymint::Tag::Tag;
        for curve in [
            KmEcCurve::P224,
            KmEcCurve::P256,
            KmEcCurve::P384,
            KmEcCurve::P521,
            KmEcCurve::Curve25519,
        ] {
            let spec = KeySpec {
                ec_curve: Some(curve),
                key_size: Some(ec::curve_to_key_size(curve).0),
                purposes: vec![KmKeyPurpose::AgreeKey],
                ..KeySpec::default()
            };
            for version in [100, 200, 300, 400, 500] {
                let params =
                    build_attestation_params(b"synthetic-appid", b"challenge", &spec, version)
                        .unwrap();
                let purposes: Vec<_> = params.iter().filter(|p| p.tag == Tag::PURPOSE).collect();
                let expected =
                    key_params_to_aidl(&[KeyParam::Purpose(KmKeyPurpose::AgreeKey)], version)
                        .unwrap();
                assert_eq!(purposes, expected.iter().collect::<Vec<_>>());
                assert!(params.iter().all(|p| p.tag != Tag::DIGEST
                    && p.tag != Tag::PADDING
                    && p.tag != Tag::RSA_OAEP_MGF_DIGEST));
            }
        }
    }
}

#[cfg(test)]
mod algorithm_mapping_tests {
    use super::*;
    use crate::keymaster::relay_tee::relay_error_result;

    fn assert_keymint_error(error: anyhow::Error, expected: KmErrorCode) {
        assert_eq!(
            relay_error_result(&error)["keymint_error_code"],
            expected as i32
        );
    }

    #[test]
    fn existing_sha256_pss_oaep_and_pkcs1_params_are_unchanged() {
        assert_eq!(
            sign_key_params("SHA256withRSA/PSS", KeyAlgorithm::Rsa2048).unwrap(),
            vec![
                KeyParam::Digest(KmDigest::Sha256),
                KeyParam::Padding(KmPadding::RsaPss),
                KeyParam::RsaOaepMgfDigest(KmDigest::Sha256),
            ]
        );
        assert_eq!(
            decrypt_key_params("RSA/OAEP/SHA-256/MGF1-SHA1", KeyAlgorithm::Rsa2048,).unwrap(),
            vec![
                KeyParam::Padding(KmPadding::RsaOaep),
                KeyParam::Digest(KmDigest::Sha256),
                KeyParam::RsaOaepMgfDigest(KmDigest::Sha1),
            ]
        );
        assert_eq!(
            decrypt_key_params("RSA/OAEP/SHA-256", KeyAlgorithm::Rsa2048).unwrap(),
            vec![
                KeyParam::Padding(KmPadding::RsaOaep),
                KeyParam::Digest(KmDigest::Sha256),
                KeyParam::RsaOaepMgfDigest(KmDigest::Sha1),
            ]
        );
        assert_eq!(
            decrypt_key_params("RSA/ECB/PKCS1Padding", KeyAlgorithm::Rsa2048).unwrap(),
            vec![KeyParam::Padding(KmPadding::RsaPkcs115Encrypt)]
        );
    }

    #[test]
    fn no_padding_sha224_and_none_map_exactly() {
        assert_eq!(
            sign_key_params("NONEwithRSA/NoPadding", KeyAlgorithm::Rsa2048).unwrap(),
            vec![
                KeyParam::Digest(KmDigest::None),
                KeyParam::Padding(KmPadding::None),
            ]
        );
        assert_eq!(
            sign_key_params("NONEwithRSA", KeyAlgorithm::Rsa2048).unwrap(),
            vec![
                KeyParam::Digest(KmDigest::None),
                KeyParam::Padding(KmPadding::RsaPkcs115Sign),
            ]
        );
        assert_eq!(
            decrypt_key_params("RSA/ECB/NoPadding", KeyAlgorithm::Rsa2048).unwrap(),
            vec![KeyParam::Padding(KmPadding::None)]
        );
        assert_eq!(
            sign_key_params("SHA224withECDSA", KeyAlgorithm::EcP256).unwrap(),
            vec![KeyParam::Digest(KmDigest::Sha224)]
        );
        assert_eq!(
            sign_key_params("NONEwithECDSA", KeyAlgorithm::EcP256).unwrap(),
            vec![KeyParam::Digest(KmDigest::None)]
        );
        assert_eq!(
            decrypt_key_params("RSA/OAEP/SHA-224/MGF1-SHA224", KeyAlgorithm::Rsa2048,).unwrap(),
            vec![
                KeyParam::Padding(KmPadding::RsaOaep),
                KeyParam::Digest(KmDigest::Sha224),
                KeyParam::RsaOaepMgfDigest(KmDigest::Sha224),
            ]
        );
        assert_eq!(
            sign_key_params("MD5withRSA/PSS", KeyAlgorithm::Rsa2048).unwrap(),
            vec![
                KeyParam::Digest(KmDigest::Md5),
                KeyParam::Padding(KmPadding::RsaPss),
                KeyParam::RsaOaepMgfDigest(KmDigest::Md5),
            ]
        );
        assert_eq!(
            decrypt_key_params("RSA/OAEP/MD5/MGF1-MD5", KeyAlgorithm::Rsa2048).unwrap(),
            vec![
                KeyParam::Padding(KmPadding::RsaOaep),
                KeyParam::Digest(KmDigest::Md5),
                KeyParam::RsaOaepMgfDigest(KmDigest::Md5),
            ]
        );
    }

    #[test]
    fn malformed_algorithms_keep_specific_keymint_error_codes() {
        assert_keymint_error(
            decrypt_key_params("RSA/OAEP/SHA-256/MGF1-SHA999", KeyAlgorithm::Rsa2048).unwrap_err(),
            KmErrorCode::UnsupportedMgfDigest,
        );
        assert_keymint_error(
            decrypt_key_params("RSA/OAEP/SHA999/MGF1-SHA256", KeyAlgorithm::Rsa2048).unwrap_err(),
            KmErrorCode::UnsupportedDigest,
        );
        assert_keymint_error(
            decrypt_key_params("RSA/ECB/UnknownPadding", KeyAlgorithm::Rsa2048).unwrap_err(),
            KmErrorCode::UnsupportedPaddingMode,
        );
        assert_keymint_error(
            sign_key_params("SHA256withRSA/NoPadding", KeyAlgorithm::Rsa2048).unwrap_err(),
            KmErrorCode::IncompatibleDigest,
        );
        assert_keymint_error(
            sign_key_params("SHA256withRSA/UnknownPadding", KeyAlgorithm::Rsa2048).unwrap_err(),
            KmErrorCode::UnsupportedPaddingMode,
        );
        assert_keymint_error(
            sign_key_params("SHA256withRSA", KeyAlgorithm::EcP256).unwrap_err(),
            KmErrorCode::IncompatibleAlgorithm,
        );
    }
}

#[cfg(test)]
mod upgrade_tests {
    use super::*;
    use crate::keymaster::relay_tee::relay_error_result;
    use std::cell::{Cell, RefCell};
    use std::sync::{Arc, Barrier};

    fn session() -> TeeSession {
        TeeSession {
            key_blob: vec![1],
            cert_chain: vec![vec![3, 4], vec![5, 6]],
            algorithm: KeyAlgorithm::EcP256,
            hal_service: SYSTEM_KEYMINT_DEFAULT,
            km_version: 400,
        }
    }

    fn status(code: KmErrorCode) -> rsbinder::Status {
        rsbinder::Status::new_service_specific_error(code as i32, None)
    }

    #[test]
    fn normal_begin_never_upgrades_or_persists() {
        let result = with_keyblob_upgrade_retry(
            &session(),
            |blob| Ok(blob.to_vec()),
            || panic!("successful begin must not recover"),
        )
        .unwrap();
        assert_eq!(result, [1]);
    }

    #[test]
    fn other_hal_and_transport_errors_do_not_upgrade() {
        for code in [
            KmErrorCode::KeyUserNotAuthenticated,
            KmErrorCode::InvalidKeyBlob,
            KmErrorCode::VerificationFailed,
            KmErrorCode::HardwareTypeUnavailable,
        ] {
            let error = with_keyblob_upgrade_retry::<()>(
                &session(),
                |_| Err(status(code)),
                || panic!("non-upgrade HAL failure must not recover"),
            )
            .unwrap_err();
            assert_eq!(
                relay_error_result(&error)["keymint_error_code"],
                code as i32
            );
        }
        let error = with_keyblob_upgrade_retry::<()>(
            &session(),
            |_| Err(rsbinder::Status::from(rsbinder::StatusCode::DeadObject)),
            || panic!("transport failure must not upgrade"),
        )
        .unwrap_err();
        assert!(relay_error_result(&error)
            .get("keymint_error_code")
            .is_none());
    }

    #[test]
    fn upgrade_is_saved_before_retry_and_preserves_identity() {
        let observed = session();
        let mut cached = CachedSession::from(observed.clone());
        let events = RefCell::new(Vec::new());
        let result = with_keyblob_upgrade_retry(
            &observed,
            |blob| {
                if blob == [1] {
                    events.borrow_mut().push("begin old");
                    Err(status(KmErrorCode::KeyRequiresUpgrade))
                } else {
                    assert_eq!(blob, [2]);
                    events.borrow_mut().push("begin upgraded");
                    Ok(42)
                }
            },
            || {
                recover_upgraded_session(
                    &mut cached,
                    &observed,
                    |blob| {
                        assert_eq!(blob, [1]);
                        events.borrow_mut().push("upgrade");
                        Ok(vec![2])
                    },
                    |updated| {
                        assert_eq!(updated.key_blob, [2]);
                        assert_eq!(updated.cert_chain, observed.cert_chain);
                        assert_eq!(updated.algorithm, observed.algorithm);
                        assert_eq!(updated.hal_service, observed.hal_service);
                        assert_eq!(updated.km_version, observed.km_version);
                        events.borrow_mut().push("persist");
                        Ok(())
                    },
                )
            },
        )
        .unwrap();
        assert_eq!(result, 42);
        assert!(!cached.needs_persistence);
        assert_eq!(
            *events.borrow(),
            ["begin old", "upgrade", "persist", "begin upgraded"]
        );
    }

    #[test]
    fn upgrade_required_on_retry_is_returned_without_a_loop() {
        let attempts = Cell::new(0);
        let recoveries = Cell::new(0);
        let error = with_keyblob_upgrade_retry::<()>(
            &session(),
            |_| {
                attempts.set(attempts.get() + 1);
                Err(status(KmErrorCode::KeyRequiresUpgrade))
            },
            || {
                recoveries.set(recoveries.get() + 1);
                Ok(TeeSession {
                    key_blob: vec![2],
                    ..session()
                })
            },
        )
        .unwrap_err();
        assert_eq!(attempts.get(), 2);
        assert_eq!(recoveries.get(), 1);
        assert_eq!(relay_error_result(&error)["keymint_error_code"], -62);
    }

    #[test]
    fn failed_upgrade_keeps_old_blob_and_preserves_error() {
        let observed = session();
        let mut cached = CachedSession::from(observed.clone());
        let error = recover_upgraded_session(
            &mut cached,
            &observed,
            |_| {
                Err(keymint_status_error(
                    &status(KmErrorCode::InvalidArgument),
                    "upgradeKey",
                ))
            },
            |_| panic!("failed upgrade must not persist"),
        )
        .unwrap_err();
        assert_eq!(relay_error_result(&error)["keymint_error_code"], -38);
        assert_eq!(cached.session.key_blob, observed.key_blob);
        assert!(!cached.needs_persistence);
    }

    #[test]
    fn empty_upgrade_result_is_rejected_without_overwriting() {
        let observed = session();
        let mut cached = CachedSession::from(observed.clone());
        assert!(recover_upgraded_session(
            &mut cached,
            &observed,
            |_| Ok(Vec::new()),
            |_| panic!("empty blob must not be saved"),
        )
        .is_err());
        assert_eq!(cached.session.key_blob, observed.key_blob);
        assert!(!cached.needs_persistence);
    }

    #[test]
    fn failed_save_stops_retry_and_pending_blob_is_not_lost() {
        let observed = session();
        let mut cached = CachedSession::from(observed.clone());
        let attempts = Cell::new(0);
        let error = with_keyblob_upgrade_retry::<()>(
            &observed,
            |_| {
                attempts.set(attempts.get() + 1);
                Err(status(KmErrorCode::KeyRequiresUpgrade))
            },
            || {
                recover_upgraded_session(
                    &mut cached,
                    &observed,
                    |_| Ok(vec![2]),
                    |_| Err(anyhow!("simulated disk full")),
                )
            },
        )
        .unwrap_err();
        assert!(error.to_string().contains("disk full"));
        assert_eq!(attempts.get(), 1);
        assert_eq!(cached.session.key_blob, [2]);
        assert!(cached.needs_persistence);
        assert!(persist_pending_session(&mut cached, |_| Err(anyhow!("still full"))).is_err());
        assert!(cached.needs_persistence);
        let fresh = recover_upgraded_session(
            &mut cached,
            &observed,
            |_| panic!("pending blob must not be upgraded again"),
            |updated| {
                assert_eq!(updated.key_blob, [2]);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(fresh.key_blob, [2]);
        assert!(!cached.needs_persistence);
    }

    #[test]
    fn replaced_alias_is_not_overwritten_by_stale_upgrade() {
        let observed = session();
        for replacement in [
            TeeSession {
                cert_chain: vec![vec![9]],
                ..session()
            },
            TeeSession {
                hal_service: SYSTEM_KEYMINT_STRONGBOX,
                ..session()
            },
            TeeSession {
                algorithm: KeyAlgorithm::Rsa2048,
                ..session()
            },
        ] {
            let mut cached = CachedSession::from(replacement);
            let error = recover_upgraded_session(
                &mut cached,
                &observed,
                |_| panic!("different key identity must not upgrade"),
                |_| panic!("different key identity must not overwrite the alias"),
            )
            .unwrap_err();
            assert_eq!(relay_error_result(&error)["keymint_error_code"], -33);
        }
    }

    #[test]
    fn persisted_upgrade_survives_cache_reconstruction() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("session.json");
        let observed = session();
        save_session_at(&path, "synthetic-key", &observed).unwrap();
        let mut cached = CachedSession::from(load_session_from_path(&path).unwrap());
        recover_upgraded_session(
            &mut cached,
            &observed,
            |_| Ok(vec![2, 3, 4]),
            |session| save_session_at(&path, "synthetic-key", session),
        )
        .unwrap();
        drop(cached);
        let restored = load_session_from_path(&path).unwrap();
        assert_eq!(restored.key_blob, [2, 3, 4]);
        assert_eq!(restored.cert_chain, observed.cert_chain);
        assert_eq!(restored.algorithm, observed.algorithm);
        assert_eq!(restored.hal_service, observed.hal_service);
        assert_eq!(restored.km_version, observed.km_version);
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 1);
    }

    #[test]
    fn concurrent_stale_snapshots_share_one_updated_blob() {
        let cached = Arc::new(Mutex::new(CachedSession::from(session())));
        let barrier = Arc::new(Barrier::new(2));
        let upgrades = std::sync::atomic::AtomicUsize::new(0);
        let saves = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for _ in 0..2 {
                let cached = cached.clone();
                let barrier = barrier.clone();
                let upgrades = &upgrades;
                let saves = &saves;
                scope.spawn(move || {
                    let observed = session();
                    let mut first = true;
                    let result = with_keyblob_upgrade_retry(
                        &observed,
                        |blob| {
                            if first {
                                first = false;
                                barrier.wait();
                                Err(status(KmErrorCode::KeyRequiresUpgrade))
                            } else {
                                assert_eq!(blob, [2]);
                                assert_eq!(saves.load(Ordering::SeqCst), 1);
                                Ok(())
                            }
                        },
                        || {
                            recover_upgraded_session(
                                &mut cached.lock().unwrap(),
                                &observed,
                                |_| {
                                    upgrades.fetch_add(1, Ordering::SeqCst);
                                    Ok(vec![2])
                                },
                                |_| {
                                    saves.fetch_add(1, Ordering::SeqCst);
                                    Ok(())
                                },
                            )
                        },
                    );
                    result.unwrap();
                });
            }
        });
        assert_eq!(upgrades.load(Ordering::SeqCst), 1);
        assert_eq!(saves.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn delete_session_removes_cache_and_file_and_is_idempotent() {
        let directory = tempfile::tempdir().unwrap();
        let alias = "delete-session-idempotent";
        let path = session_path_in(directory.path(), alias);
        save_session_at(&path, alias, &session()).unwrap();
        sessions()
            .lock()
            .unwrap()
            .insert(alias.to_string(), session().into());
        assert!(delete_session_in(directory.path(), alias).unwrap());
        assert!(!path.exists());
        assert!(!sessions().lock().unwrap().contains_key(alias));
        // A second deletion is a successful no-op.
        assert!(!delete_session_in(directory.path(), alias).unwrap());
        // A later lookup finds neither a cache entry nor a persisted file,
        // so session_get-style resolution fails with "no key for alias".
        assert!(sessions().lock().unwrap().get(alias).is_none());
        assert!(load_session_from_path(&path).is_none());
    }

    #[test]
    fn deleted_alias_cannot_be_repersisted_by_stale_state() {
        let directory = tempfile::tempdir().unwrap();
        let alias = "delete-session-resurrect";
        let path = session_path_in(directory.path(), alias);
        save_session_at(&path, alias, &session()).unwrap();
        sessions().lock().unwrap().insert(
            alias.to_string(),
            CachedSession {
                session: session(),
                needs_persistence: true,
            },
        );
        // An in-flight operation cloned the session; then the alias is
        // deleted. The write paths that could repersist stale state resolve
        // the alias through the session map under the same lock, so the
        // missing entry makes them fail before any persist runs.
        let _stale_clone = sessions().lock().unwrap()[alias].session.clone();
        assert!(delete_session_in(directory.path(), alias).unwrap());
        assert!(sessions().lock().unwrap().get_mut(alias).is_none());
        assert!(!path.exists());
        assert!(load_session_from_path(&path).is_none());
        // The pending-persist flag died with the cache entry; nothing
        // recreates the file.
        assert!(!delete_session_in(directory.path(), alias).unwrap());
    }
}

#[cfg(test)]
mod relay_auth_policy_tests {
    use super::*;
    use crate::android::hardware::security::keymint::{
        HardwareAuthenticatorType::HardwareAuthenticatorType, KeyParameterValue::KeyParameterValue,
        Tag::Tag,
    };

    #[test]
    fn auth_bound_generation_preserves_per_use_and_timed_hal_policy() {
        for timeout in [None, Some(0), Some(86_400)] {
            let mut user_auth = vec![(502, 4242), (504, 3)];
            let mut expected = vec![
                (Tag::USER_SECURE_ID, KeyParameterValue::LongInteger(4242)),
                (
                    Tag::USER_AUTH_TYPE,
                    KeyParameterValue::HardwareAuthenticatorType(HardwareAuthenticatorType(3)),
                ),
            ];
            if let Some(timeout) = timeout {
                user_auth.push((505, timeout));
                expected.push((
                    Tag::AUTH_TIMEOUT,
                    KeyParameterValue::Integer(timeout as i32),
                ));
            }
            let spec = KeySpec {
                user_auth,
                ..Default::default()
            };
            let actual: Vec<_> = build_attestation_params(&[], &[1], &spec, KEY_MINT_V5)
                .unwrap()
                .into_iter()
                .filter(|param| (502..=509).contains(&(param.tag.0 as u32 & 0x0fff_ffff)))
                .map(|param| (param.tag, param.value))
                .collect();
            assert_eq!(actual, expected, "timeout={timeout:?}");
        }
    }

    #[test]
    fn no_auth_generation_gets_exactly_one_unrestricted_hal_tag() {
        for user_auth in [
            vec![],
            vec![(503, 1)],
            vec![(509, 1)],
            vec![(503, 1), (509, 1)],
        ] {
            let unlocked = user_auth.iter().any(|(tag, _)| *tag == 509);
            let spec = KeySpec {
                user_auth,
                ..Default::default()
            };
            let params = build_attestation_params(&[], &[1], &spec, KEY_MINT_V5).unwrap();
            assert_eq!(
                params
                    .iter()
                    .filter(|param| param.tag == Tag::NO_AUTH_REQUIRED)
                    .count(),
                1
            );
            assert_eq!(
                params
                    .iter()
                    .any(|param| param.tag == Tag::UNLOCKED_DEVICE_REQUIRED),
                unlocked
            );
            assert!(!params.iter().any(|param| param.tag == Tag::USER_AUTH_TYPE));
        }
    }

    #[test]
    fn auth_constraints_are_preserved_without_a_no_auth_override() {
        assert_eq!(
            relay_authorization_params(&[
                (502, -1),
                (504, 2),
                (505, 5),
                (506, 1),
                (507, 1),
                (508, 1),
                (509, 1),
            ])
            .unwrap(),
            vec![
                KeyParam::UserSecureId(u64::MAX),
                KeyParam::UserAuthType(2),
                KeyParam::AuthTimeout(5),
                KeyParam::AllowWhileOnBody,
                KeyParam::TrustedUserPresenceRequired,
                KeyParam::TrustedConfirmationRequired,
                KeyParam::UnlockedDeviceRequired,
            ]
        );
        assert_eq!(
            relay_authorization_params(&[(504, 3)]).unwrap(),
            vec![KeyParam::UserAuthType(3)]
        );
    }

    #[test]
    fn unknown_auth_tags_fail_instead_of_becoming_unrestricted() {
        let spec = KeySpec {
            user_auth: vec![(510, 1)],
            ..Default::default()
        };
        let error = build_attestation_params(&[], &[1], &spec, KEY_MINT_V5).unwrap_err();
        assert!(error.to_string().contains("unsupported user-auth tag 510"));
    }

    #[test]
    fn attestation_params_forward_usage_count_limit_and_gate_wrap_decrypt_fallback() {
        let base = KeySpec {
            algorithm: KeyAlgorithm::Rsa2048,
            key_size: Some(2048),
            purposes: vec![KmKeyPurpose::WrapKey],
            digests: vec![KmDigest::Sha256],
            paddings: vec![KmPadding::RsaOaep],
            usage_count_limit: Some(1),
            wrap_key_decrypt_fallback: false,
            ..Default::default()
        };
        let pure = build_attestation_params(&[0x30, 0], &[1], &base, KEY_MINT_V5).unwrap();
        assert!(pure.iter().any(|p| {
            p.tag == Tag::USAGE_COUNT_LIMIT
                && matches!(
                    p.value,
                    crate::android::hardware::security::keymint::KeyParameterValue::KeyParameterValue::Integer(1)
                )
        }));
        let pure_purposes: Vec<i32> = pure
            .iter()
            .filter(|p| p.tag == Tag::PURPOSE)
            .filter_map(|p| match p.value {
                crate::android::hardware::security::keymint::KeyParameterValue::KeyParameterValue::KeyPurpose(v) => Some(v.0),
                _ => None,
            })
            .collect();
        assert_eq!(pure_purposes, vec![KmKeyPurpose::WrapKey as i32]);

        let fallback = KeySpec {
            wrap_key_decrypt_fallback: true,
            ..base
        };
        let with_dec = build_attestation_params(&[0x30, 0], &[1], &fallback, KEY_MINT_V5).unwrap();
        let dec_purposes: Vec<i32> = with_dec
            .iter()
            .filter(|p| p.tag == Tag::PURPOSE)
            .filter_map(|p| match p.value {
                crate::android::hardware::security::keymint::KeyParameterValue::KeyParameterValue::KeyPurpose(v) => Some(v.0),
                _ => None,
            })
            .collect();
        assert_eq!(
            dec_purposes,
            vec![KmKeyPurpose::WrapKey as i32, KmKeyPurpose::Decrypt as i32]
        );
    }

    #[test]
    fn symmetric_session_persistence_round_trip() {
        let dir = std::env::temp_dir().join(format!("ommega-sym-sess-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for alg in [
            KeyAlgorithm::Aes,
            KeyAlgorithm::Hmac,
            KeyAlgorithm::TripleDes,
        ] {
            let path = session_path_in(&dir, &format!("alias-{alg:?}"));
            let session = TeeSession {
                key_blob: vec![1, 2, 3],
                cert_chain: Vec::new(),
                algorithm: alg,
                hal_service: SYSTEM_KEYMINT_DEFAULT,
                km_version: KEY_MINT_V5,
            };
            save_session_at(&path, "alias", &session).unwrap();
            let loaded = load_session_from_path(&path).unwrap();
            assert_eq!(loaded.algorithm, alg);
            assert!(loaded.cert_chain.is_empty());
            assert_eq!(loaded.key_blob, vec![1, 2, 3]);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn complete_symmetric_op_handles_aad_concat_and_abort() {
        let aborted = std::cell::Cell::new(false);
        let saw_aad = std::cell::Cell::new(false);
        let out = complete_symmetric_op(
            SYSTEM_KEYMINT_DEFAULT,
            Some(b"aad"),
            b"plain",
            None,
            |a| {
                assert_eq!(a, b"aad");
                saw_aad.set(true);
                Ok(())
            },
            |d| {
                assert_eq!(d, b"plain");
                Ok(vec![1, 2])
            },
            |sig| {
                assert!(sig.is_none());
                Ok(vec![3, 4])
            },
            || aborted.set(true),
        )
        .unwrap();
        assert!(saw_aad.get());
        assert!(!aborted.get());
        assert_eq!(out, vec![1, 2, 3, 4]);

        let err = complete_symmetric_op(
            SYSTEM_KEYMINT_DEFAULT,
            None,
            b"data",
            Some(b"bad"),
            |_| panic!("must not call updateAad"),
            |_| Ok(Vec::new()),
            |_| Err(rsbinder::Status::new_service_specific_error(-30, None)),
            || aborted.set(true),
        )
        .unwrap_err();
        assert!(aborted.get());
        assert_eq!(
            crate::keymaster::relay_tee::relay_error_result(&err)["keymint_error_code"],
            -30
        );
    }
}
