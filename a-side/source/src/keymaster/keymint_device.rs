// Copyright 2021, The Android Open Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Provide the [`KeyMintDevice`] wrapper for operating directly on a KeyMint device.

use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex, OnceLock, RwLock,
};

use crate::android::hardware::security::keymint::IKeyMintOperation::BnKeyMintOperation;
use crate::android::hardware::security::keymint::{
    HardwareAuthToken::HardwareAuthToken, IKeyMintDevice::IKeyMintDevice,
    IKeyMintOperation::IKeyMintOperation, KeyCharacteristics::KeyCharacteristics,
    KeyCreationResult::KeyCreationResult, KeyParameter::KeyParameter,
    KeyParameterValue::KeyParameterValue, KeyPurpose::KeyPurpose, SecurityLevel::SecurityLevel,
    Tag::Tag,
};
use crate::android::system::keystore2::{
    Domain::Domain, KeyDescriptor::KeyDescriptor, ResponseCode::ResponseCode,
};
use crate::config::{config, Config, CryptoConfig};
use crate::global::DB;
use crate::keymaster::db::Uuid;
use crate::keymaster::error::{map_km_error, map_ks_error};
use crate::keymaster::tee_latency::{charge, TaOp};
use crate::keymaster::utils::{
    key_characteristics_to_internal, key_creation_result_to_aidl,
    key_parameter_conversion_error_code, key_parameters_to_km, key_params_to_aidl,
    once_lock_get_or_try_init, AppUid,
};
use crate::keymint::{clock, sdd, soft};
use crate::{
    android::hardware::security::keymint::ErrorCode::ErrorCode,
    err,
    keymaster::{
        db::{
            BlobInfo, BlobMetaData, BlobMetaEntry, CertificateInfo, DateTime, KeyEntry,
            KeyEntryLoadBits, KeyIdGuard, KeyMetaData, KeyMetaEntry, KeyType,
            KeymasterDb as KeystoreDB, SubComponentType,
        },
        error::KsError as Error,
        super_key::KeyBlob,
    },
    watchdog as wd,
};
use anyhow::{anyhow, Context, Result};
use kmr_common::consts::AID_KEYSTORE;
use kmr_common::crypto::MonotonicClock;
use kmr_crypto_ommega::ec::OmmegaEc;
use kmr_crypto_ommega::hmac::OmmegaHmac;
use kmr_crypto_ommega::rng::OmmegaRng;
use kmr_crypto_ommega::rsa::OmmegaRsa;
use kmr_ta::device::CsrSigningAlgorithm;
use kmr_ta::{
    HardwareInfo, KeyMintHalVersion, KeyMintTa, RpcInfo, RpcInfoV3, UnrecognizedBeginTag,
};
use kmr_wire::keymint::{AttestationKey, KeyParam};
use kmr_wire::rpc::MINIMUM_SUPPORTED_KEYS_IN_CSR;
use kmr_wire::*;
use log::{error, info, warn};
use regex::Regex;
use rsbinder::{ExceptionCode, Interface, Status, Strong};

// The OS version property is of form "12" or "12.1" or "12.1.3".
const OS_VERSION_REGEX: &str = r"^(?P<major>\d{1,2})(\.(?P<minor>\d{1,2}))?(\.(?P<sub>\d{1,2}))?$";

// The patchlevel properties are of form "YYYY-MM-DD".
const PATCHLEVEL_REGEX: &str = r"^(?P<year>\d{4})-(?P<month>\d{2})-(?P<day>\d{2})$";

// Just use [`String`] for errors here.
type HalInfoError = String;

/// Retrieve a numeric value from a possible match.
fn extract_u32(value: Option<regex::Match>) -> std::result::Result<u32, HalInfoError> {
    match value {
        Some(m) => {
            let s = m.as_str();
            match s.parse::<u32>() {
                Ok(v) => Ok(v),
                Err(e) => Err(format!("failed to parse integer: {e:?}")),
            }
        }
        None => Err("failed to find match".to_string()),
    }
}

/// Extract a patchlevel in form YYYYMM from a "YYYY-MM-DD" property value.
pub(crate) fn extract_truncated_patchlevel(
    prop_value: &str,
) -> std::result::Result<u32, HalInfoError> {
    let patchlevel_regex = Regex::new(PATCHLEVEL_REGEX)
        .map_err(|e| format!("failed to compile patchlevel regexp: {e:?}"))?;

    let captures = patchlevel_regex
        .captures(prop_value)
        .ok_or_else(|| "failed to match patchlevel regex".to_string())?;
    let year = extract_u32(captures.name("year"))?;
    let month = extract_u32(captures.name("month"))?;
    if !(1..=12).contains(&month) {
        return Err(format!("month out of range: {month}"));
    }
    // no day
    Ok(year * 100 + month)
}

/// Extract a patchlevel in form YYYYMMDD from a "YYYY-MM-DD" property value.
pub(crate) fn extract_patchlevel(prop_value: &str) -> std::result::Result<u32, HalInfoError> {
    let patchlevel_regex = Regex::new(PATCHLEVEL_REGEX)
        .map_err(|e| format!("failed to compile patchlevel regexp: {e:?}"))?;

    let captures = patchlevel_regex
        .captures(prop_value)
        .ok_or_else(|| "failed to match patchlevel regex".to_string())?;
    let year = extract_u32(captures.name("year"))?;
    let month = extract_u32(captures.name("month"))?;
    if !(1..=12).contains(&month) {
        return Err(format!("month out of range: {month}"));
    }
    let day = extract_u32(captures.name("day"))?;
    if !(1..=31).contains(&day) {
        return Err(format!("day out of range: {day}"));
    }
    Ok(year * 10000 + month * 100 + day)
}

/// Extract the boot patchlevel as either its raw wire value or YYYYMMDD.
pub(crate) fn extract_boot_patchlevel(prop_value: &str) -> std::result::Result<u32, HalInfoError> {
    prop_value
        .parse::<u32>()
        .or_else(|_| extract_patchlevel(prop_value))
}

/// Convert a firmware Android release to its KeyMint MMmmss wire value.
pub(crate) fn extract_os_version(os_version: &str) -> std::result::Result<u32, HalInfoError> {
    let os_version_regex = Regex::new(OS_VERSION_REGEX)
        .map_err(|e| format!("failed to compile version regexp: {e:?}"))?;
    let captures = os_version_regex
        .captures(os_version)
        .ok_or_else(|| "failed to match OS version regex".to_string())?;
    let major = extract_u32(captures.name("major"))?;
    let minor = extract_u32(captures.name("minor")).unwrap_or(0u32);
    let sub = extract_u32(captures.name("sub")).unwrap_or(0u32);
    Ok((major * 10000) + (minor * 100) + sub)
}

#[cfg(test)]
fn populate_hal_info_from(
    os_version: &str,
    os_patchlevel: &str,
    vendor_patchlevel: &str,
) -> std::result::Result<SetHalInfoRequest, HalInfoError> {
    Ok(SetHalInfoRequest {
        os_version: extract_os_version(os_version)?,
        os_patchlevel: extract_truncated_patchlevel(os_patchlevel)?,
        vendor_patchlevel: extract_patchlevel(vendor_patchlevel)?,
    })
}

/// Wrapper for operating directly on a KeyMint device.
/// These methods often mirror methods in [`crate::security_level`]. However
/// the functions in [`crate::security_level`] make assumptions that hold, and has side effects
/// that make sense, only if called by an external client through binder.
/// In addition we are trying to maintain a separation between interface services
/// so that the architecture is compatible with a future move to multiple thread pools.
/// So the simplest approach today is to write new implementations of them for internal use.
/// Because these methods run very early, we don't even try to cooperate with
/// the operation slot database; we assume there will be plenty of slots.
pub struct KeyMintDevice {
    km_dev: KeyMintWrapper,
    version: i32,
    km_uuid: RwLock<Uuid>,
    security_level: SecurityLevel,
}

impl KeyMintDevice {
    /// Version number of KeyMasterDevice@V4_0
    pub const KEY_MASTER_V4_0: i32 = 40;
    /// Version number of KeyMasterDevice@V4_1
    pub const KEY_MASTER_V4_1: i32 = 41;
    /// Version number of KeyMintDevice@V1
    pub const KEY_MINT_V1: i32 = 100;
    /// Version number of KeyMintDevice@V2
    pub const KEY_MINT_V2: i32 = 200;
    /// Version number of KeyMintDevice@V3
    pub const KEY_MINT_V3: i32 = 300;
    /// Version number of KeyMintDevice@V4
    pub const KEY_MINT_V4: i32 = 400;
    /// Version number of KeyMintDevice@V5
    pub const KEY_MINT_V5: i32 = 500;

    /// Get a [`KeyMintDevice`] for the given [`SecurityLevel`]
    pub fn get(security_level: SecurityLevel) -> Result<KeyMintDevice> {
        let km_uuid = RwLock::new(Uuid::from(security_level));
        let wrapper: KeyMintWrapper = KeyMintWrapper::new(security_level)?;
        let version = wrapper
            .get_hardware_info()
            .context(err!("Failed to get hardware info"))?
            .version_number;
        Ok(KeyMintDevice {
            km_dev: wrapper,
            version,
            km_uuid,
            security_level,
        })
    }

    /// Get a [`KeyMintDevice`] for the given [`SecurityLevel`], return
    /// [`None`] if the error `HARDWARE_TYPE_UNAVAILABLE` is returned
    pub fn get_or_none(security_level: SecurityLevel) -> Result<Option<KeyMintDevice>> {
        KeyMintDevice::get(security_level).map(Some).or_else(|e| {
            match e.root_cause().downcast_ref::<Error>() {
                Some(Error::Km(ErrorCode::HARDWARE_TYPE_UNAVAILABLE)) => Ok(None),
                _ => Err(e),
            }
        })
    }

    pub fn uuid(&self) -> Uuid {
        *self.km_uuid.read().unwrap()
    }

    pub fn terminate_uuid(&mut self) -> Result<()> {
        DB.with(|db| {
            let mut db = db.borrow_mut();
            db.terminate_uuid(&self.km_uuid.read().unwrap())
                .context(err!("terminate_uuid failed"))
        })?;

        self.km_uuid = RwLock::new(Uuid::from(self.security_level));
        Ok(())
    }

    /// Returns the version of the underlying KeyMint/KeyMaster device.
    pub fn version(&self) -> i32 {
        self.version
    }

    /// Returns the self advertised security level of the KeyMint device.
    /// This may differ from the requested security level if the best security level
    /// on the device is Software.
    pub fn security_level(&self) -> SecurityLevel {
        self.security_level
    }

    /// Create a KM key and store in the database.
    pub fn create_and_store_key<F>(
        &self,
        db: &mut KeystoreDB,
        key_desc: &KeyDescriptor,
        key_type: KeyType,
        creator: F,
    ) -> Result<()>
    where
        F: FnOnce(&dyn IKeyMintDevice) -> Result<KeyCreationResult, rsbinder::Status>,
    {
        let creation_result =
            map_km_error(creator(&self.km_dev)).context(err!("creator failed"))?;
        let key_parameters = key_characteristics_to_internal(creation_result.keyCharacteristics);

        let creation_date = DateTime::now().context(err!("DateTime::now() failed"))?;

        let mut key_metadata = KeyMetaData::new();
        key_metadata.add(KeyMetaEntry::CreationDate(creation_date));
        let mut blob_metadata = BlobMetaData::new();
        let km_uuid = *self.km_uuid.read().unwrap();
        blob_metadata.add(BlobMetaEntry::KmUuid(km_uuid));

        db.store_new_key(
            key_desc,
            key_type,
            &key_parameters,
            &BlobInfo::new(&creation_result.keyBlob, &blob_metadata),
            &CertificateInfo::new(None, None),
            &key_metadata,
            &km_uuid,
        )
        .context(err!("store_new_key failed"))?;
        Ok(())
    }

    /// Generate a KeyDescriptor for internal-use keys.
    pub fn internal_descriptor(alias: String) -> KeyDescriptor {
        KeyDescriptor {
            domain: Domain::APP,
            nspace: AID_KEYSTORE as i64,
            alias: Some(alias),
            blob: None,
        }
    }

    /// Look up an internal-use key in the database given a key descriptor.
    fn lookup_from_desc(
        db: &mut KeystoreDB,
        key_desc: &KeyDescriptor,
        key_type: KeyType,
    ) -> Result<(KeyIdGuard, KeyEntry)> {
        db.load_key_entry(
            key_desc,
            key_type,
            KeyEntryLoadBits::KM,
            AppUid(AID_KEYSTORE as i64),
            |_, _| Ok(()),
        )
        .context(err!("load_key_entry failed."))
    }

    /// Look up the key in the database, and return None if it is absent.
    fn not_found_is_none(
        lookup: Result<(KeyIdGuard, KeyEntry)>,
    ) -> Result<Option<(KeyIdGuard, KeyEntry)>> {
        match lookup {
            Ok(result) => Ok(Some(result)),
            Err(e) => match e.root_cause().downcast_ref::<Error>() {
                Some(&Error::Rc(ResponseCode::KEY_NOT_FOUND)) => Ok(None),
                _ => Err(e),
            },
        }
    }

    /// This does the lookup and store in separate transactions; caller must
    /// hold a lock before calling.
    pub fn lookup_or_generate_key<F>(
        &self,
        db: &mut KeystoreDB,
        key_desc: &KeyDescriptor,
        key_type: KeyType,
        params: &[KeyParameter],
        validate_characteristics: F,
    ) -> Result<(KeyIdGuard, KeyBlob<'_>)>
    where
        F: FnOnce(&[KeyCharacteristics]) -> bool,
    {
        // We use a separate transaction for the lookup than for the store
        // - to keep the code simple
        // - because the caller needs to hold a lock in any case
        // - because it avoids holding database locks during slow
        //   KeyMint operations
        let lookup = Self::not_found_is_none(Self::lookup_from_desc(db, key_desc, key_type))
            .context(err!("first lookup failed"))?;

        if let Some((key_id_guard, mut key_entry)) = lookup {
            // If the key is associated with a different km instance
            // or if there is no blob metadata for some reason the key entry
            // is considered corrupted and needs to be replaced with a new one.
            let key_blob = key_entry
                .take_key_blob_info()
                .and_then(|(key_blob, blob_metadata)| {
                    if Some(*self.km_uuid.read().unwrap()) == blob_metadata.km_uuid().copied() {
                        Some(key_blob)
                    } else {
                        None
                    }
                });

            if let Some(key_blob_vec) = key_blob {
                let (key_characteristics, key_blob) = self
                    .upgrade_keyblob_if_required_with(
                        db,
                        &key_id_guard,
                        KeyBlob::NonSensitive(key_blob_vec),
                        |key_blob| {
                            map_km_error({
                                let _wp = wd::watch(concat!(
                                    "KeyMintDevice::lookup_or_generate_key: ",
                                    "calling IKeyMintDevice::getKeyCharacteristics."
                                ));
                                self.km_dev.getKeyCharacteristics(key_blob, &[], &[])
                            })
                        },
                    )
                    .context(err!("calling getKeyCharacteristics"))?;

                if validate_characteristics(&key_characteristics) {
                    return Ok((key_id_guard, key_blob));
                }

                // If this point is reached the existing key is considered outdated or corrupted
                // in some way. It will be replaced with a new key below.
            };
        }

        self.create_and_store_key(db, key_desc, key_type, |km_dev| {
            km_dev.generateKey(params, None)
        })
        .context(err!("generate_and_store_key failed"))?;
        Self::lookup_from_desc(db, key_desc, key_type)
            .and_then(|(key_id_guard, mut key_entry)| {
                Ok((
                    key_id_guard,
                    key_entry
                        .take_key_blob_info()
                        .ok_or(Error::Rc(ResponseCode::KEY_NOT_FOUND))
                        .map(|(key_blob, _)| KeyBlob::NonSensitive(key_blob))
                        .context(err!("Missing key blob info."))?,
                ))
            })
            .context(err!("second lookup failed"))
    }

    /// Call the passed closure; if it returns `KEY_REQUIRES_UPGRADE`, call upgradeKey, and
    /// write the upgraded key to the database.
    fn upgrade_keyblob_if_required_with<'a, T, F>(
        &self,
        db: &mut KeystoreDB,
        key_id_guard: &KeyIdGuard,
        key_blob: KeyBlob<'a>,
        f: F,
    ) -> Result<(T, KeyBlob<'a>)>
    where
        F: Fn(&[u8]) -> Result<T, Error>,
    {
        let (f_result, upgraded_blob) = crate::keymaster::utils::upgrade_keyblob_if_required_with(
            &self.km_dev,
            self.version(),
            &key_blob,
            &[],
            f,
            |upgraded_blob| {
                let mut new_blob_metadata = BlobMetaData::new();
                new_blob_metadata.add(BlobMetaEntry::KmUuid(*self.km_uuid.read().unwrap()));

                db.set_blob(
                    key_id_guard,
                    SubComponentType::KEY_BLOB,
                    Some(upgraded_blob),
                    Some(&new_blob_metadata),
                )
                .context(err!("Failed to insert upgraded blob into the database"))?;
                Ok(())
            },
        )?;
        let returned_blob = match upgraded_blob {
            None => key_blob,
            Some(upgraded_blob) => KeyBlob::NonSensitive(upgraded_blob),
        };
        Ok((f_result, returned_blob))
    }

    /// Use the created key in an operation that can be done with
    /// a call to begin followed by a call to finish.
    pub fn use_key_in_one_step(
        &self,
        db: &mut KeystoreDB,
        key_id_guard: &KeyIdGuard,
        one_step: OneStepKeyOperation<'_>,
    ) -> Result<Vec<u8>> {
        let key_blob = KeyBlob::Ref(one_step.key_blob);

        let (begin_result, _) = self
            .upgrade_keyblob_if_required_with(db, key_id_guard, key_blob, |blob| {
                let _wp =
                    wd::watch("KeyMintDevice::use_key_in_one_step: calling IKeyMintDevice::begin");
                let result: std::result::Result<
                    crate::android::hardware::security::keymint::BeginResult::BeginResult,
                    Status,
                > = self.km_dev.begin(
                    one_step.purpose,
                    blob,
                    one_step.parameters,
                    one_step.auth_token,
                );
                map_km_error(result)
            })
            .context(err!("Failed to begin operation."))?;
        let operation: Strong<dyn IKeyMintOperation> = begin_result
            .operation
            .ok_or_else(Error::sys)
            .context(err!("Operation missing"))?;
        let _wp = wd::watch("KeyMintDevice::use_key_in_one_step: calling IKeyMintDevice::finish");
        map_km_error(operation.finish(Some(one_step.input), None, None, None, None))
            .context(err!("Failed to finish operation."))
    }
}

pub struct OneStepKeyOperation<'a> {
    pub key_blob: &'a [u8],
    pub purpose: KeyPurpose,
    pub parameters: &'a [KeyParameter],
    pub auth_token: Option<&'a HardwareAuthToken>,
    pub input: &'a [u8],
}
static KM_WRAPPER_STRONGBOX: OnceLock<Arc<KeyMintWrapperInner>> = OnceLock::new();

static KM_WRAPPER_TEE: OnceLock<Arc<KeyMintWrapperInner>> = OnceLock::new();

static KM_WRAPPER_LIFECYCLE: Mutex<()> = Mutex::new(());
static EARLY_BOOT_ENDED: AtomicBool = AtomicBool::new(false);

#[derive(Clone)]
pub struct KeyMintWrapper {
    security_level: SecurityLevel,
    inner: Arc<KeyMintWrapperInner>,
}

struct KeyMintWrapperInner {
    keymint: Mutex<KeyMintTa>,
}

impl Interface for KeyMintWrapper {}

fn key_parameter_conversion_status(error: ValueNotRecognized) -> Status {
    map_ks_error(Error::Km(key_parameter_conversion_error_code(error)))
}

#[derive(Debug, PartialEq, Eq)]
struct BeginKeyParams {
    params: Vec<KeyParam>,
    unrecognized: Vec<UnrecognizedBeginTag>,
}

fn push_unrecognized(unrecognized: &mut Vec<UnrecognizedBeginTag>, tag: UnrecognizedBeginTag) {
    if !unrecognized.contains(&tag) {
        unrecognized.push(tag);
    }
}

/// Convert AIDL `begin()` / `upgradeKey()` parameters into internal `KeyParam`s.
///
/// Malformed AIDL union variants are always rejected immediately. Out-of-domain
/// enum integers on tags never consumed by `begin()` are skipped, and those on
/// algorithm-dependent tags are collected in `BeginKeyParams::unrecognized` for
/// TA-side validation against the decrypted key's algorithm and mode.
///
/// See `kmr_ta::UnrecognizedBeginTag` for the AOSP/VTS contract and the C/C++
/// commercial TEE vs. Rust `system/keymint` (Trusty/Pixel) behavioral split;
/// if a future host profile needs eager Rust `kmr_hal` rejection, enforce it at
/// the single boundary where `unrecognized` is passed from `KeyMintWrapper::begin`.
fn begin_key_parameters_to_km(
    params: &[KeyParameter],
    version_number: i32,
) -> std::result::Result<BeginKeyParams, ValueNotRecognized> {
    let mut km_params = Vec::with_capacity(params.len());
    let mut unrecognized = Vec::new();
    for param in params {
        match param.r#tag {
            Tag::ASSOCIATED_DATA | Tag::CONFIRMATION_TOKEN | Tag::UNIQUE_ID => match &param.r#value
            {
                KeyParameterValue::Blob(_) => continue,
                _ => return Err(ValueNotRecognized::Blob),
            },
            Tag::MIN_SECONDS_BETWEEN_OPS => match &param.r#value {
                KeyParameterValue::Integer(_) => continue,
                _ => return Err(ValueNotRecognized::Integer),
            },
            Tag::HARDWARE_TYPE => match &param.r#value {
                KeyParameterValue::SecurityLevel(_) => continue,
                _ => return Err(ValueNotRecognized::SecurityLevel),
            },
            Tag::IDENTITY_CREDENTIAL_KEY => match &param.r#value {
                KeyParameterValue::BoolValue(true) => continue,
                _ => return Err(ValueNotRecognized::Bool),
            },
            // Key-creation / metadata enum tags never consumed from begin() params:
            // keep strict union-type checking, but ignore out-of-domain or
            // out-of-profile enum values instead of failing before the TA runs.
            Tag::PURPOSE => match &param.r#value {
                KeyParameterValue::KeyPurpose(v) => {
                    if let Ok(purpose) = kmr_wire::keymint::KeyPurpose::try_from(v.0) {
                        km_params.push(KeyParam::Purpose(purpose));
                    }
                }
                _ => return Err(ValueNotRecognized::KeyPurpose),
            },
            Tag::ALGORITHM => match &param.r#value {
                KeyParameterValue::Algorithm(v) => {
                    if let Ok(algorithm) = kmr_wire::keymint::Algorithm::try_from(v.0) {
                        if version_number >= KeyMintDevice::KEY_MINT_V5
                            || algorithm != kmr_wire::keymint::Algorithm::MlDsa
                        {
                            km_params.push(KeyParam::Algorithm(algorithm));
                        }
                    }
                }
                _ => return Err(ValueNotRecognized::Algorithm),
            },
            Tag::EC_CURVE => match &param.r#value {
                KeyParameterValue::EcCurve(v) => {
                    if let Ok(curve) = kmr_wire::keymint::EcCurve::try_from(v.0) {
                        if version_number >= KeyMintDevice::KEY_MINT_V2
                            || curve != kmr_wire::keymint::EcCurve::Curve25519
                        {
                            km_params.push(KeyParam::EcCurve(curve));
                        }
                    }
                }
                _ => return Err(ValueNotRecognized::EcCurve),
            },
            Tag::ML_DSA_VARIANT if version_number < KeyMintDevice::KEY_MINT_V5 => continue,
            Tag::ML_DSA_VARIANT => match &param.r#value {
                KeyParameterValue::MlDsaVariant(v) => {
                    if let Ok(variant) = kmr_wire::keymint::MlDsaVariant::try_from(v.0) {
                        km_params.push(KeyParam::MlDsaVariant(variant));
                    }
                }
                _ => return Err(ValueNotRecognized::MlDsaVariant),
            },
            Tag::ORIGIN => match &param.r#value {
                KeyParameterValue::Origin(v) => {
                    if let Ok(origin) = kmr_wire::keymint::KeyOrigin::try_from(v.0) {
                        km_params.push(KeyParam::Origin(origin));
                    }
                }
                _ => return Err(ValueNotRecognized::KeyOrigin),
            },
            // Algorithm-dependent operation enum tags: defer out-of-domain enum
            // values to TA begin_operation so tags unused by the key's algorithm
            // and operation mode are ignored like stock C++ KeyMint HALs.
            Tag::BLOCK_MODE => match &param.r#value {
                KeyParameterValue::BlockMode(v) => {
                    match kmr_wire::keymint::BlockMode::try_from(v.0) {
                        Ok(mode) => km_params.push(KeyParam::BlockMode(mode)),
                        Err(_) => {
                            push_unrecognized(&mut unrecognized, UnrecognizedBeginTag::BlockMode)
                        }
                    }
                }
                _ => return Err(ValueNotRecognized::BlockMode),
            },
            Tag::PADDING => match &param.r#value {
                KeyParameterValue::PaddingMode(v) => {
                    match kmr_wire::keymint::PaddingMode::try_from(v.0) {
                        Ok(mode) => km_params.push(KeyParam::Padding(mode)),
                        Err(_) => {
                            push_unrecognized(&mut unrecognized, UnrecognizedBeginTag::Padding)
                        }
                    }
                }
                _ => return Err(ValueNotRecognized::PaddingMode),
            },
            Tag::DIGEST => match &param.r#value {
                KeyParameterValue::Digest(v) => match kmr_wire::keymint::Digest::try_from(v.0) {
                    Ok(digest) => km_params.push(KeyParam::Digest(digest)),
                    Err(_) => push_unrecognized(&mut unrecognized, UnrecognizedBeginTag::Digest),
                },
                _ => return Err(ValueNotRecognized::Digest),
            },
            Tag::RSA_OAEP_MGF_DIGEST => match &param.r#value {
                KeyParameterValue::Digest(v) => match kmr_wire::keymint::Digest::try_from(v.0) {
                    Ok(digest) => km_params.push(KeyParam::RsaOaepMgfDigest(digest)),
                    Err(_) => {
                        push_unrecognized(&mut unrecognized, UnrecognizedBeginTag::RsaOaepMgfDigest)
                    }
                },
                _ => return Err(ValueNotRecognized::Digest),
            },
            _ => {
                if let Some(km_param) = param.clone().to_km_optional(version_number)? {
                    km_params.push(km_param);
                }
            }
        }
    }
    Ok(BeginKeyParams {
        params: km_params,
        unrecognized,
    })
}

/// Convert AIDL `generateKey()` / `importKey()` parameters into internal `KeyParam`s.
///
/// Mirrors `begin_key_parameters_to_km` for key-creation endpoints:
/// - Malformed AIDL union variants, invalid `ALGORITHM`, and invalid `PURPOSE`
///   are always rejected immediately.
/// - Enum tags relevant to the declared algorithm (and purpose, for EC/ML-DSA
///   digests) remain strictly validated.
/// - Out-of-domain enum integers on tags irrelevant to the declared algorithm
///   (e.g. `Tag::BLOCK_MODE = 0x7FFFFFFF` on an EC or RSA key) are skipped
///   instead of failing eagerly at the Rust `kmr_hal` wrapper boundary, matching
///   commercial C/C++ KeyMint HAL behavior.
fn key_creation_parameters_to_km(
    params: &[KeyParameter],
    version_number: i32,
) -> std::result::Result<Vec<KeyParam>, ValueNotRecognized> {
    let mut declared_algorithm = None;
    let mut has_sign_or_verify = false;
    for param in params {
        match param.r#tag {
            Tag::ALGORITHM => match &param.r#value {
                KeyParameterValue::Algorithm(v) => {
                    let algorithm = kmr_wire::keymint::Algorithm::try_from(v.0)?;
                    if version_number < KeyMintDevice::KEY_MINT_V5
                        && algorithm == kmr_wire::keymint::Algorithm::MlDsa
                    {
                        return Err(ValueNotRecognized::Algorithm);
                    }
                    declared_algorithm = Some(algorithm);
                }
                _ => return Err(ValueNotRecognized::Algorithm),
            },
            Tag::PURPOSE => match &param.r#value {
                KeyParameterValue::KeyPurpose(v) => {
                    let purpose = kmr_wire::keymint::KeyPurpose::try_from(v.0)?;
                    if matches!(
                        purpose,
                        kmr_wire::keymint::KeyPurpose::Sign | kmr_wire::keymint::KeyPurpose::Verify
                    ) {
                        has_sign_or_verify = true;
                    }
                }
                _ => return Err(ValueNotRecognized::KeyPurpose),
            },
            _ => {}
        }
    }

    let Some(algorithm) = declared_algorithm else {
        return key_parameters_to_km(params, version_number);
    };

    let requires_block_mode = matches!(
        algorithm,
        kmr_wire::keymint::Algorithm::Aes | kmr_wire::keymint::Algorithm::TripleDes
    );
    let requires_padding = matches!(
        algorithm,
        kmr_wire::keymint::Algorithm::Aes
            | kmr_wire::keymint::Algorithm::TripleDes
            | kmr_wire::keymint::Algorithm::Rsa
    );
    let requires_digest = match algorithm {
        kmr_wire::keymint::Algorithm::Rsa | kmr_wire::keymint::Algorithm::Hmac => true,
        kmr_wire::keymint::Algorithm::Ec | kmr_wire::keymint::Algorithm::MlDsa => {
            has_sign_or_verify
        }
        kmr_wire::keymint::Algorithm::Aes | kmr_wire::keymint::Algorithm::TripleDes => false,
    };
    let requires_mgf_digest = matches!(algorithm, kmr_wire::keymint::Algorithm::Rsa);
    let requires_ec_curve = matches!(algorithm, kmr_wire::keymint::Algorithm::Ec);
    let requires_mldsa_variant = matches!(algorithm, kmr_wire::keymint::Algorithm::MlDsa);

    let mut km_params = Vec::with_capacity(params.len());
    for param in params {
        match param.r#tag {
            Tag::BLOCK_MODE if !requires_block_mode => match &param.r#value {
                KeyParameterValue::BlockMode(v) => {
                    if let Ok(mode) = kmr_wire::keymint::BlockMode::try_from(v.0) {
                        km_params.push(KeyParam::BlockMode(mode));
                    }
                }
                _ => return Err(ValueNotRecognized::BlockMode),
            },
            Tag::PADDING if !requires_padding => match &param.r#value {
                KeyParameterValue::PaddingMode(v) => {
                    if let Ok(mode) = kmr_wire::keymint::PaddingMode::try_from(v.0) {
                        km_params.push(KeyParam::Padding(mode));
                    }
                }
                _ => return Err(ValueNotRecognized::PaddingMode),
            },
            Tag::DIGEST if !requires_digest => match &param.r#value {
                KeyParameterValue::Digest(v) => {
                    if let Ok(digest) = kmr_wire::keymint::Digest::try_from(v.0) {
                        km_params.push(KeyParam::Digest(digest));
                    }
                }
                _ => return Err(ValueNotRecognized::Digest),
            },
            Tag::RSA_OAEP_MGF_DIGEST if !requires_mgf_digest => match &param.r#value {
                KeyParameterValue::Digest(v) => {
                    if let Ok(digest) = kmr_wire::keymint::Digest::try_from(v.0) {
                        km_params.push(KeyParam::RsaOaepMgfDigest(digest));
                    }
                }
                _ => return Err(ValueNotRecognized::Digest),
            },
            Tag::EC_CURVE if !requires_ec_curve => match &param.r#value {
                KeyParameterValue::EcCurve(v) => {
                    if let Ok(curve) = kmr_wire::keymint::EcCurve::try_from(v.0) {
                        if version_number >= KeyMintDevice::KEY_MINT_V2
                            || curve != kmr_wire::keymint::EcCurve::Curve25519
                        {
                            km_params.push(KeyParam::EcCurve(curve));
                        }
                    }
                }
                _ => return Err(ValueNotRecognized::EcCurve),
            },
            Tag::ML_DSA_VARIANT if !requires_mldsa_variant => {
                if version_number < KeyMintDevice::KEY_MINT_V5 {
                    continue;
                }
                match &param.r#value {
                    KeyParameterValue::MlDsaVariant(v) => {
                        if let Ok(variant) = kmr_wire::keymint::MlDsaVariant::try_from(v.0) {
                            km_params.push(KeyParam::MlDsaVariant(variant));
                        }
                    }
                    _ => return Err(ValueNotRecognized::MlDsaVariant),
                }
            }
            _ => {
                if let Some(km_param) = param.clone().to_km_optional(version_number)? {
                    km_params.push(km_param);
                }
            }
        }
    }
    Ok(km_params)
}

#[allow(non_snake_case)]
impl IKeyMintDevice for KeyMintWrapper {
    fn begin(
        &self,
        purpose: KeyPurpose,
        key_blob: &[u8],
        params: &[KeyParameter],
        auth_token: Option<&HardwareAuthToken>,
    ) -> Result<crate::android::hardware::security::keymint::BeginResult::BeginResult, Status> {
        let version_number = resolve_hardware_profile(self.security_level).version_number;
        let BeginKeyParams {
            params: km_params,
            unrecognized,
        } = begin_key_parameters_to_km(params, version_number)
            .map_err(key_parameter_conversion_status)?;

        let req = BeginRequest {
            purpose: kmr_wire::keymint::KeyPurpose::try_from(purpose.0)
                .map_err(key_parameter_conversion_status)?,
            key_blob: key_blob.to_vec(),
            params: km_params.clone(),
            auth_token: auth_token.map(|at| at.to_km()).transpose().map_err(|_| {
                Status::new_service_specific_error(ErrorCode::INVALID_ARGUMENT.0, None)
            })?,
        };

        charge(TaOp::Operation);
        let result = self
            .lock_ta_with_profile()
            .begin_with_unrecognized(req, &unrecognized);
        let result: InternalBeginResult = match result.rsp {
            Some(PerformOpRsp::DeviceBegin(rsp)) => rsp.ret,
            Some(_) => unreachable!("Unexpected response type"),
            None => return Err(Status::new_service_specific_error(result.error_code, None)),
        };

        let operation = crate::keymaster::keymint_operation::KeyMintOperation::new(
            self.clone(),
            result.challenge,
            km_params,
            result.op_handle,
        );
        let operation = BnKeyMintOperation::new_binder(operation);

        let out_params = key_params_to_aidl(&result.params, version_number);
        let out_params = out_params.map_err(|error| {
            log::error!("failed to convert begin out params to AIDL: {error:#}");
            Status::new_service_specific_error(ErrorCode::UNKNOWN_ERROR.0, None)
        })?;

        Ok(
            crate::android::hardware::security::keymint::BeginResult::BeginResult {
                operation: Some(operation),
                challenge: result.challenge,
                params: out_params,
            },
        )
    }

    fn getHardwareInfo(
        &self,
    ) -> Result<
        crate::android::hardware::security::keymint::KeyMintHardwareInfo::KeyMintHardwareInfo,
        Status,
    > {
        let hardware_info: keymint::KeyMintHardwareInfo =
            self.get_hardware_info().map_err(map_ks_error)?;

        Ok(
            crate::android::hardware::security::keymint::KeyMintHardwareInfo::KeyMintHardwareInfo {
                securityLevel: SecurityLevel(hardware_info.security_level as i32),
                versionNumber: hardware_info.version_number,
                keyMintName: hardware_info.key_mint_name,
                keyMintAuthorName: hardware_info.key_mint_author_name,
                timestampTokenRequired: hardware_info.timestamp_token_required,
            },
        )
    }

    fn addRngEntropy(&self, data: &[u8]) -> rsbinder::status::Result<()> {
        let req = PerformOpReq::DeviceAddRngEntropy(AddRngEntropyRequest {
            data: data.to_vec(),
        });
        self.process_status_only(req).map_err(map_ks_error)
    }

    fn generateKey(
        &self,
        keyParams: &[crate::android::hardware::security::keymint::KeyParameter::KeyParameter],
        attestation_key: Option<
            &crate::android::hardware::security::keymint::AttestationKey::AttestationKey,
        >,
    ) -> rsbinder::status::Result<
        crate::android::hardware::security::keymint::KeyCreationResult::KeyCreationResult,
    > {
        let decision =
            self.resolve_auth_signing(keyParams, attestation_key.is_some(), None, &[], None)?;
        self.generate_key_with_policy(keyParams, attestation_key, decision)
    }

    fn importKey(
        &self,
        key_params: &[crate::android::hardware::security::keymint::KeyParameter::KeyParameter],
        key_format: crate::android::hardware::security::keymint::KeyFormat::KeyFormat,
        key_data: &[u8],
        attestation_key: Option<
            &crate::android::hardware::security::keymint::AttestationKey::AttestationKey,
        >,
    ) -> rsbinder::status::Result<
        crate::android::hardware::security::keymint::KeyCreationResult::KeyCreationResult,
    > {
        let version_number = resolve_hardware_profile(self.security_level).version_number;
        let key_parameters = key_creation_parameters_to_km(key_params, version_number)
            .map_err(key_parameter_conversion_status)?;
        let attestation_key = if let Some(ak) = attestation_key {
            let key_parameters = key_parameters_to_km(&ak.attestKeyParams, version_number)
                .map_err(key_parameter_conversion_status)?;
            Some(AttestationKey {
                key_blob: ak.keyBlob.clone(),
                attest_key_params: key_parameters,
                issuer_subject_name: ak.issuerSubjectName.clone(),
            })
        } else {
            None
        };

        let key_format = kmr_wire::keymint::KeyFormat::try_from(key_format.0)
            .map_err(key_parameter_conversion_status)?;

        let req = PerformOpReq::DeviceImportKey(ImportKeyRequest {
            key_params: key_parameters,
            key_format,
            key_data: key_data.to_vec(),
            attestation_key,
        });
        charge(TaOp::KeyGen);
        let result = self.lock_ta_with_profile().process_req(req);
        let result = match result.rsp {
            Some(PerformOpRsp::DeviceImportKey(rsp)) => rsp.ret,
            Some(_) => unreachable!("Unexpected response type"),
            None => return Err(Status::new_service_specific_error(result.error_code, None)),
        };

        key_creation_result_to_aidl(result, version_number)
    }

    fn importWrappedKey(
        &self,
        wrapped_key_data: &[u8],
        wrapping_key_blob: &[u8],
        masking_key: &[u8],
        unwrapping_params: &[crate::android::hardware::security::keymint::KeyParameter::KeyParameter],
        password_sid: i64,
        biometric_sid: i64,
    ) -> rsbinder::status::Result<
        crate::android::hardware::security::keymint::KeyCreationResult::KeyCreationResult,
    > {
        let version_number = resolve_hardware_profile(self.security_level).version_number;
        let unwrapping_params = key_parameters_to_km(unwrapping_params, version_number)
            .map_err(key_parameter_conversion_status)?;

        let req = ImportWrappedKeyRequest {
            wrapped_key_data: wrapped_key_data.to_vec(),
            wrapping_key_blob: wrapping_key_blob.to_vec(),
            masking_key: masking_key.to_vec(),
            unwrapping_params,
            password_sid,
            biometric_sid,
        };

        charge(TaOp::KeyGen);
        let result = {
            let mut ta = self.lock_ta_with_profile();
            match ta.begin_import_wrapped_key(req) {
                kmr_ta::ImportWrappedKeyStep::Done(result) => result,
                kmr_ta::ImportWrappedKeyStep::Remote(remote) => {
                    drop(ta);
                    let outcome = remote.execute();
                    self.inner
                        .keymint
                        .lock()
                        .unwrap()
                        .finish_remote_import_wrapped_key(remote, outcome)
                }
            }
        };
        let result = match result.rsp {
            Some(PerformOpRsp::DeviceImportWrappedKey(rsp)) => rsp.ret,
            Some(_) => {
                return Err(Status::new_service_specific_error(
                    ErrorCode::UNKNOWN_ERROR.0,
                    None,
                ))
            }
            None => return Err(Status::new_service_specific_error(result.error_code, None)),
        };

        key_creation_result_to_aidl(result, version_number)
    }

    fn upgradeKey(
        &self,
        key_blob_to_upgrade: &[u8],
        upgrade_params: &[crate::android::hardware::security::keymint::KeyParameter::KeyParameter],
    ) -> rsbinder::status::Result<Vec<u8>> {
        let version_number = resolve_hardware_profile(self.security_level).version_number;
        let upgrade_params = begin_key_parameters_to_km(upgrade_params, version_number)
            .map_err(key_parameter_conversion_status)?
            .params;

        let req = PerformOpReq::DeviceUpgradeKey(UpgradeKeyRequest {
            key_blob_to_upgrade: key_blob_to_upgrade.to_vec(),
            upgrade_params,
        });

        charge(TaOp::KeyGen);
        let result = self.lock_ta_with_profile().process_req(req);
        let result = match result.rsp {
            Some(PerformOpRsp::DeviceUpgradeKey(rsp)) => rsp.ret,
            Some(_) => {
                return Err(Status::new_service_specific_error(
                    ErrorCode::UNKNOWN_ERROR.0,
                    None,
                ))
            }
            None => return Err(Status::new_service_specific_error(result.error_code, None)),
        };

        Ok(result)
    }

    fn deleteKey(&self, key_blob: &[u8]) -> rsbinder::status::Result<()> {
        self.delete_Key(key_blob).map_err(map_ks_error)
    }

    fn deleteAllKeys(&self) -> rsbinder::status::Result<()> {
        let req = PerformOpReq::DeviceDeleteAllKeys(DeleteAllKeysRequest {});
        self.process_status_only(req).map_err(map_ks_error)
    }

    fn destroyAttestationIds(&self) -> rsbinder::status::Result<()> {
        let req = PerformOpReq::DeviceDestroyAttestationIds(DestroyAttestationIdsRequest {});
        self.process_status_only(req).map_err(map_ks_error)
    }

    fn deviceLocked(
        &self,
        _password_only: bool,
        _timestamp_token: Option<
            &crate::android::hardware::security::secureclock::TimeStampToken::TimeStampToken,
        >,
    ) -> rsbinder::status::Result<()> {
        Result::Err(Status::from(ExceptionCode::UnsupportedOperation))
    }

    fn earlyBootEnded(&self) -> rsbinder::status::Result<()> {
        EARLY_BOOT_ENDED.store(true, Ordering::Release);
        let req = PerformOpReq::DeviceEarlyBootEnded(EarlyBootEndedRequest {});
        self.process_status_only(req).map_err(map_ks_error)
    }

    fn convertStorageKeyToEphemeral(
        &self,
        storage_key_blob: &[u8],
    ) -> rsbinder::status::Result<Vec<u8>> {
        let req =
            PerformOpReq::DeviceConvertStorageKeyToEphemeral(ConvertStorageKeyToEphemeralRequest {
                storage_key_blob: storage_key_blob.to_vec(),
            });

        charge(TaOp::KeyGen);
        let result = self.lock_ta_with_profile().process_req(req);
        let result = match result.rsp {
            Some(PerformOpRsp::DeviceConvertStorageKeyToEphemeral(rsp)) => rsp.ret,
            Some(_) => unreachable!("Unexpected response type"),
            None => return Err(Status::new_service_specific_error(result.error_code, None)),
        };

        Ok(result)
    }

    fn getKeyCharacteristics(
        &self,
        key_blob: &[u8],
        app_id: &[u8],
        app_data: &[u8],
    ) -> rsbinder::status::Result<
        Vec<crate::android::hardware::security::keymint::KeyCharacteristics::KeyCharacteristics>,
    > {
        let req = PerformOpReq::DeviceGetKeyCharacteristics(GetKeyCharacteristicsRequest {
            key_blob: key_blob.to_vec(),
            app_id: app_id.to_vec(),
            app_data: app_data.to_vec(),
        });

        charge(TaOp::Operation);
        let result = self.lock_ta_with_profile().process_req(req);
        let result = match result.rsp {
            Some(PerformOpRsp::DeviceGetKeyCharacteristics(rsp)) => rsp.ret,
            Some(_) => unreachable!("Unexpected response type"),
            None => return Err(Status::new_service_specific_error(result.error_code, None)),
        };

        let version_number = resolve_hardware_profile(self.security_level).version_number;
        result.iter().map(|kc| {
            let params = key_params_to_aidl(&kc.authorizations, version_number)
                .map_err(|_| Error::Km(ErrorCode::INVALID_ARGUMENT))
                .map_err(map_ks_error)?;

            Ok(crate::android::hardware::security::keymint::KeyCharacteristics::KeyCharacteristics {
                authorizations: params,
                securityLevel: SecurityLevel(kc.security_level as i32),
            })
        }).collect()
    }

    fn getRootOfTrustChallenge(&self) -> rsbinder::status::Result<[u8; 16]> {
        let req = PerformOpReq::GetRootOfTrustChallenge(GetRootOfTrustChallengeRequest {});

        charge(TaOp::Control);
        let result = self.inner.keymint.lock().unwrap().process_req(req);
        let result = match result.rsp {
            Some(PerformOpRsp::GetRootOfTrustChallenge(rsp)) => rsp.ret,
            Some(_) => {
                return Err(Status::new_service_specific_error(
                    ErrorCode::UNKNOWN_ERROR.0,
                    None,
                ))
            }
            None => return Err(Status::new_service_specific_error(result.error_code, None)),
        };

        Ok(result)
    }

    fn getRootOfTrust(&self, challenge: &[u8; 16]) -> rsbinder::status::Result<Vec<u8>> {
        let req = PerformOpReq::GetRootOfTrust(GetRootOfTrustRequest {
            challenge: *challenge,
        });

        charge(TaOp::Control);
        let result = self.inner.keymint.lock().unwrap().process_req(req);
        let result = match result.rsp {
            Some(PerformOpRsp::GetRootOfTrust(rsp)) => rsp.ret,
            Some(_) => unreachable!("Unexpected response type"),
            None => return Err(Status::new_service_specific_error(result.error_code, None)),
        };

        Ok(result)
    }

    fn sendRootOfTrust(&self, root_of_trust: &[u8]) -> rsbinder::status::Result<()> {
        let req = PerformOpReq::SendRootOfTrust(SendRootOfTrustRequest {
            root_of_trust: root_of_trust.to_vec(),
        });
        self.process_status_only(req).map_err(map_ks_error)
    }

    fn setAdditionalAttestationInfo(
        &self,
        info: &[crate::android::hardware::security::keymint::KeyParameter::KeyParameter],
    ) -> rsbinder::status::Result<()> {
        let version_number = resolve_hardware_profile(self.security_level).version_number;
        let additional_info =
            key_parameters_to_km(info, version_number).map_err(key_parameter_conversion_status)?;

        let req = PerformOpReq::SetAdditionalAttestationInfo(SetAdditionalAttestationInfoRequest {
            info: additional_info,
        });
        self.process_status_only(req).map_err(map_ks_error)
    }
}

impl KeyMintWrapper {
    pub fn resolve_auth_signing(
        &self,
        params: &[crate::android::hardware::security::keymint::KeyParameter::KeyParameter],
        supplied_issuer: bool,
        alias: Option<&str>,
        caller_packages: &[String],
        caller_process: Option<&str>,
    ) -> rsbinder::status::Result<bool> {
        if !crate::remote::remote_enabled() {
            return Ok(false);
        }
        let version = resolve_hardware_profile(self.security_level).version_number;
        let params =
            key_parameters_to_km(params, version).map_err(key_parameter_conversion_status)?;
        crate::auth_signing::authorize_on_a(
            alias,
            &params,
            supplied_issuer,
            caller_packages,
            caller_process,
        )
        .map_err(|error| {
            log::error!("Cannot resolve auth-signing policy: {error:#}");
            Status::new_service_specific_error(
                kmr_wire::keymint::ErrorCode::UnknownError as i32,
                None,
            )
        })
    }

    pub fn generate_key_with_policy(
        &self,
        key_params: &[crate::android::hardware::security::keymint::KeyParameter::KeyParameter],
        attestation_key: Option<
            &crate::android::hardware::security::keymint::AttestationKey::AttestationKey,
        >,
        authorize_on_a: bool,
    ) -> rsbinder::status::Result<
        crate::android::hardware::security::keymint::KeyCreationResult::KeyCreationResult,
    > {
        let version_number = resolve_hardware_profile(self.security_level).version_number;
        let key_parameters = key_creation_parameters_to_km(key_params, version_number)
            .map_err(key_parameter_conversion_status)?;
        let attestation_key = if let Some(ak) = attestation_key {
            let key_parameters = key_parameters_to_km(&ak.attestKeyParams, version_number)
                .map_err(key_parameter_conversion_status)?;
            Some(AttestationKey {
                key_blob: ak.keyBlob.clone(),
                attest_key_params: key_parameters,
                issuer_subject_name: ak.issuerSubjectName.clone(),
            })
        } else {
            None
        };

        let req = GenerateKeyRequest {
            key_params: key_parameters,
            attestation_key,
            authorize_on_a,
        };
        charge(TaOp::KeyGen);
        let result = {
            let mut ta = self.lock_ta_with_profile();
            match ta.begin_generate_key(req) {
                kmr_ta::GenerateKeyStep::Done(result) => result,
                kmr_ta::GenerateKeyStep::Remote(mut remote) => {
                    drop(ta);
                    let attestation = remote.attest();
                    self.inner
                        .keymint
                        .lock()
                        .unwrap()
                        .finish_remote_generate_key(remote, attestation)
                }
            }
        };
        let result = match result.rsp {
            Some(PerformOpRsp::DeviceGenerateKey(rsp)) => rsp.ret,
            Some(_) => unreachable!("Unexpected response type"),
            None => return Err(Status::new_service_specific_error(result.error_code, None)),
        };

        key_creation_result_to_aidl(result, version_number)
    }

    pub fn new(security_level: SecurityLevel) -> Result<Self> {
        if security_level == SecurityLevel::STRONGBOX
            && !crate::plat::keymint_profile::strongbox_available()
        {
            return Err(Error::Km(ErrorCode::HARDWARE_TYPE_UNAVAILABLE))
                .context(err!("StrongBox KeyMint HAL is unavailable"));
        }

        Ok(KeyMintWrapper {
            security_level,
            inner: shared_keymint_wrapper_inner(security_level)?,
        })
    }

    /// Wrapper used only to delete a stored keyblob. A blob created while
    /// StrongBox was usable is still owned by that TA, and only it can free
    /// the secure-deletion secret — even while the security level is hidden
    /// from callers by the global capability mask. Caller-visible paths must
    /// keep using [`KeyMintWrapper::new`].
    pub(crate) fn for_blob_deletion(security_level: SecurityLevel) -> Result<Self> {
        Ok(KeyMintWrapper {
            security_level,
            inner: shared_keymint_wrapper_inner(security_level)?,
        })
    }

    /// Lock the TA after filling the relay profile cache that keyblob
    /// version checks read, so no relay request runs under the lock.
    fn lock_ta_with_profile(&self) -> std::sync::MutexGuard<'_, KeyMintTa> {
        if self.security_level == SecurityLevel::TRUSTED_ENVIRONMENT {
            crate::remote::prefetch_remote_identity_profile();
        }
        self.inner.keymint.lock().unwrap()
    }

    pub fn clear_attestation_cache(&self) {
        self.inner.keymint.lock().unwrap().clear_attestation_cache();
    }

    pub fn localize_auth_token(&self, auth_token: &HardwareAuthToken) -> Result<HardwareAuthToken> {
        let rebased = rebase_auth_token_timestamp(auth_token, clock::StdClock::new().now().0);
        let km_token = rebased.to_km().context(err!("invalid auth token fields"))?;
        let mac_input = kmr_ta::hardware_auth_token_mac_input(&km_token)
            .map_err(|error| anyhow::anyhow!("{error:?}"))
            .context(err!("failed to build auth token MAC input"))?;
        let hmac_key = self
            .inner
            .keymint
            .lock()
            .unwrap()
            .get_hmac_key()
            .ok_or(Error::Km(ErrorCode::HARDWARE_NOT_YET_AVAILABLE))
            .context(err!("auth-token HMAC key is not initialized"))?;
        let mac = kmr_common::crypto::hmac_sha256(&OmmegaHmac, &hmac_key.0, &mac_input)
            .map_err(|error| anyhow::anyhow!("{error:?}"))
            .context(err!("failed to localize auth token MAC"))?;

        let mut localized = rebased;
        localized.mac = mac;
        Ok(localized)
    }

    pub fn get_hardware_info(&self) -> Result<keymint::KeyMintHardwareInfo, Error> {
        self.inner
            .keymint
            .lock()
            .unwrap()
            .get_hardware_info()
            .map_err(|_| Error::Km(ErrorCode::UNKNOWN_ERROR))
    }

    fn process_status_only(&self, req: PerformOpReq) -> Result<(), Error> {
        charge(TaOp::Control);
        let error_code = self
            .inner
            .keymint
            .lock()
            .unwrap()
            .process_req(req)
            .error_code;
        match error_code {
            0 => Ok(()),
            _ => Err(Error::Binder(ExceptionCode::ServiceSpecific, error_code)),
        }
    }

    pub fn op_update_aad(
        &self,
        op_handle: i64,
        input: &[u8],
        auth_token: Option<
            &crate::android::hardware::security::keymint::HardwareAuthToken::HardwareAuthToken,
        >,
        timestamp_token: Option<
            &crate::android::hardware::security::secureclock::TimeStampToken::TimeStampToken,
        >,
    ) -> Result<(), Error> {
        let hardware_auth_token = auth_token.map(|at| at.to_km()).transpose()?;
        let timestamp_token = timestamp_token.map(timestamp_token_to_wire);

        let req = PerformOpReq::OperationUpdateAad(UpdateAadRequest {
            op_handle,
            input: input.to_vec(),
            auth_token: hardware_auth_token,
            timestamp_token,
        });
        charge(TaOp::OperationUpdate);
        let result = self.inner.keymint.lock().unwrap().process_req(req);
        let error_code = result.error_code;
        let _result: UpdateAadResponse = match result.rsp {
            Some(PerformOpRsp::OperationUpdateAad(rsp)) => rsp,
            Some(_) => return Err(Error::Km(ErrorCode::UNKNOWN_ERROR)),
            None => return Err(Error::Binder(ExceptionCode::ServiceSpecific, error_code)),
        };

        Ok(())
    }

    pub fn op_update(
        &self,
        op_handle: i64,
        input: &[u8],
        auth_token: Option<
            &crate::android::hardware::security::keymint::HardwareAuthToken::HardwareAuthToken,
        >,
        timestamp_token: Option<
            &crate::android::hardware::security::secureclock::TimeStampToken::TimeStampToken,
        >,
    ) -> Result<Vec<u8>, Error> {
        let hardware_auth_token = auth_token.map(|at| at.to_km()).transpose()?;
        let timestamp_token = timestamp_token.map(timestamp_token_to_wire);

        let req = PerformOpReq::OperationUpdate(UpdateRequest {
            op_handle,
            input: input.to_vec(),
            auth_token: hardware_auth_token,
            timestamp_token,
        });
        charge(TaOp::OperationUpdate);
        let result = self.inner.keymint.lock().unwrap().process_req(req);
        let error_code = result.error_code;
        let result: UpdateResponse = match result.rsp {
            Some(PerformOpRsp::OperationUpdate(rsp)) => rsp,
            Some(_) => return Err(Error::Km(ErrorCode::UNKNOWN_ERROR)),
            None => return Err(Error::Binder(ExceptionCode::ServiceSpecific, error_code)),
        };

        Ok(result.ret)
    }

    pub fn op_finish(
        &self,
        op_handle: i64,
        input: Option<&[u8]>,
        signature: Option<&[u8]>,
        auth_token: Option<
            &crate::android::hardware::security::keymint::HardwareAuthToken::HardwareAuthToken,
        >,
        timestamp_token: Option<
            &crate::android::hardware::security::secureclock::TimeStampToken::TimeStampToken,
        >,
        confirmation_token: Option<&[u8]>,
    ) -> Result<Vec<u8>, Error> {
        let hardware_auth_token = auth_token.map(|at| at.to_km()).transpose()?;
        let timestamp_token = timestamp_token.map(timestamp_token_to_wire);
        let input = input.map(|i| i.to_vec());
        let signature = signature.map(|s| s.to_vec());
        let confirmation_token = confirmation_token.map(|c| c.to_vec());

        let req = FinishRequest {
            op_handle,
            input,
            signature,
            auth_token: hardware_auth_token,
            timestamp_token,
            confirmation_token,
        };
        charge(TaOp::OperationFinish);
        let result = {
            let mut ta = self.inner.keymint.lock().unwrap();
            match ta.take_unrestricted_remote_sign(&req) {
                Ok(Some(task)) => {
                    drop(ta);
                    task.execute()
                }
                Ok(None) => ta.process_req(PerformOpReq::OperationFinish(req)),
                Err(error) => kmr_ta::finish_response(Err(error)),
            }
        };
        let error_code = result.error_code;
        let result: FinishResponse = match result.rsp {
            Some(PerformOpRsp::OperationFinish(rsp)) => rsp,
            Some(_) => return Err(Error::Km(ErrorCode::UNKNOWN_ERROR)),
            None => return Err(Error::Binder(ExceptionCode::ServiceSpecific, error_code)),
        };

        Ok(result.ret)
    }

    pub fn op_abort(&self, op_handle: i64) -> Result<(), Error> {
        let req = PerformOpReq::OperationAbort(AbortRequest { op_handle });
        charge(TaOp::Control);
        let result = self.inner.keymint.lock().unwrap().process_req(req);
        let error_code = result.error_code;
        let _result: AbortResponse = match result.rsp {
            Some(PerformOpRsp::OperationAbort(rsp)) => rsp,
            Some(_) => return Err(Error::Km(ErrorCode::UNKNOWN_ERROR)),
            None => return Err(Error::Binder(ExceptionCode::ServiceSpecific, error_code)),
        };

        Ok(())
    }

    #[allow(non_snake_case)]
    pub fn delete_Key(&self, key_blob: &[u8]) -> Result<(), Error> {
        self.process_status_only(PerformOpReq::DeviceDeleteKey(DeleteKeyRequest {
            key_blob: key_blob.to_vec(),
        }))
    }
}

fn timestamp_token_to_wire(
    token: &crate::android::hardware::security::secureclock::TimeStampToken::TimeStampToken,
) -> kmr_wire::secureclock::TimeStampToken {
    kmr_wire::secureclock::TimeStampToken {
        challenge: token.challenge,
        timestamp: kmr_wire::secureclock::Timestamp {
            milliseconds: token.timestamp.milliSeconds,
        },
        mac: token.mac.clone(),
    }
}

pub fn get_keymint_security_level(
    security_level: SecurityLevel,
) -> Result<kmr_wire::keymint::SecurityLevel> {
    match security_level {
        SecurityLevel::TRUSTED_ENVIRONMENT => {
            Ok(kmr_wire::keymint::SecurityLevel::TrustedEnvironment)
        }
        SecurityLevel::STRONGBOX => Ok(kmr_wire::keymint::SecurityLevel::Strongbox),
        _ => Err(anyhow::anyhow!(err!("Unknown security level"))),
    }
}

pub fn get_keymaster_security_level(
    security_level: kmr_wire::keymint::SecurityLevel,
) -> Result<SecurityLevel> {
    match security_level {
        kmr_wire::keymint::SecurityLevel::TrustedEnvironment => {
            Ok(SecurityLevel::TRUSTED_ENVIRONMENT)
        }
        kmr_wire::keymint::SecurityLevel::Strongbox => Ok(SecurityLevel::STRONGBOX),
        _ => Err(anyhow::anyhow!(err!("Unknown security level"))),
    }
}

#[derive(Clone, Copy)]
struct ResolvedHardwareProfile {
    version_number: i32,
    impl_name: &'static str,
    author_name: &'static str,
    unique_id: &'static str,
    max_operations: Option<usize>,
    from_remote: bool,
}

static TEE_PROFILE: OnceLock<ResolvedHardwareProfile> = OnceLock::new();

fn resolve_hardware_profile(security_level: SecurityLevel) -> ResolvedHardwareProfile {
    static STRONGBOX_PROFILE: OnceLock<ResolvedHardwareProfile> = OnceLock::new();
    let build = || {
        let profile = crate::plat::keymint_profile::resolve_hardware_profile(security_level);
        ResolvedHardwareProfile {
            version_number: profile.version_number,
            impl_name: Box::leak(profile.impl_name.into_boxed_str()),
            author_name: Box::leak(profile.author_name.into_boxed_str()),
            unique_id: Box::leak(profile.unique_id.into_boxed_str()),
            max_operations: profile.max_operations,
            from_remote: profile.from_remote,
        }
    };

    match security_level {
        SecurityLevel::TRUSTED_ENVIRONMENT => *TEE_PROFILE.get_or_init(build),
        SecurityLevel::STRONGBOX => *STRONGBOX_PROFILE.get_or_init(build),
        _ => build(),
    }
}

/// Restart after a fetched relay identity cannot be represented by the TEE
/// identity frozen at process startup.
pub(crate) fn restart_if_frozen_identity_conflicts(remote: &crate::remote::RemoteIdentityProfile) {
    let Some(frozen) = TEE_PROFILE.get() else {
        return;
    };
    if crate::remote::frozen_ta_identity_conflicts(
        frozen.version_number,
        frozen.impl_name,
        frozen.author_name,
        frozen.max_operations,
        remote,
    ) {
        log::warn!(
            "relay identity profile version {} conflicts with frozen KeyMint identity version {}; restarting keymint",
            remote.profile_version,
            frozen.version_number
        );
        std::process::exit(0);
    }
}

/// Restart when relay mode has been disabled but the frozen TEE identity is
/// still the relay-side implementation.
pub(crate) fn restart_if_frozen_identity_is_remote() {
    if TEE_PROFILE.get().is_some_and(|profile| profile.from_remote) {
        log::warn!(
            "relay mode disabled while a relay KeyMint identity is frozen; restarting keymint"
        );
        std::process::exit(0);
    }
}

fn bootstrap_auth_token_hmac(ta: &mut KeyMintTa, crypto: &CryptoConfig) -> Result<()> {
    if let Some(key) = crypto.auth_token_hmac_key {
        ta.set_device_hmac_key(&key)
            .map_err(|error| anyhow::anyhow!("{error:?}"))
            .context(err!("Failed to configure auth-token HMAC key"))?;
        info!("initialized auth-token HMAC key from configured key material");
        return Ok(());
    }

    let params = kmr_wire::sharedsecret::SharedSecretParameters {
        seed: crypto.shared_secret_seed.to_vec(),
        nonce: crypto.shared_secret_nonce.to_vec(),
    };

    ta.set_shared_secret_params(params.clone())
        .map_err(|error| anyhow::anyhow!("{error:?}"))
        .context(err!("Failed to configure shared secret parameters"))?;

    let req = PerformOpReq::SharedSecretComputeSharedSecret(ComputeSharedSecretRequest {
        params: vec![params],
    });
    let resp = ta.process_req(req);
    if resp.error_code != 0 {
        return Err(Error::Km(ErrorCode::UNKNOWN_ERROR))
            .context(err!("Failed to bootstrap auth-token HMAC key"));
    }
    match resp.rsp {
        Some(PerformOpRsp::SharedSecretComputeSharedSecret(rsp)) if rsp.ret.len() == 32 => {
            info!("initialized auth-token HMAC key from configured shared-secret parameters");
            Ok(())
        }
        _ => Err(Error::Km(ErrorCode::UNKNOWN_ERROR))
            .context(err!("Unexpected shared-secret bootstrap response")),
    }
}

fn init_keymint_ta(security_level: SecurityLevel, config: &Config) -> Result<KeyMintTa> {
    let security_level = get_keymint_security_level(security_level)?;
    let profile = resolve_hardware_profile(get_keymaster_security_level(security_level)?);
    let remote_max_operations = profile.max_operations;

    let hw_info = HardwareInfo {
        version_number: profile.version_number,
        security_level,
        impl_name: profile.impl_name,
        author_name: profile.author_name,
        unique_id: profile.unique_id,
    };

    let rpc_info_v3 = RpcInfoV3 {
        author_name: profile.author_name,
        unique_id: profile.unique_id,
        fused: false,
        supported_num_of_keys_in_csr: MINIMUM_SUPPORTED_KEYS_IN_CSR,
    };

    let mut rng = OmmegaRng;

    let sdd_mgr: Option<Box<dyn kmr_common::keyblob::SecureDeletionSecretManager>> =
        match sdd::HostSddManager::new(&mut rng) {
            Result::Ok(v) => Some(Box::new(v)),
            Err(e) => {
                error!("failed to initialize secure deletion data manager: {:?}", e);
                None
            }
        };

    let clock = clock::StdClock;
    let rsa = OmmegaRsa::default();
    let ec = OmmegaEc::default();
    let hkdf: Box<dyn kmr_common::crypto::Hkdf> = Box::new(OmmegaHmac);
    let imp = kmr_common::crypto::Implementation {
        rng: Box::new(rng),
        clock: Some(Box::new(clock)),
        compare: Box::new(kmr_crypto_ommega::eq::OmmegaEq),
        aes: Box::new(kmr_crypto_ommega::aes::OmmegaAes),
        des: Box::new(kmr_crypto_ommega::des::OmmegaDes),
        hmac: Box::new(OmmegaHmac),
        rsa: Box::new(rsa),
        ec: Box::new(ec),
        ckdf: Box::new(kmr_crypto_ommega::aes_cmac::OmmegaAesCmac),
        hkdf,
        sha256: Box::new(kmr_crypto_ommega::sha256::OmmegaSha256),
        mldsa: Box::new(kmr_crypto_ommega::mldsa::OmmegaMlDsa),
    };

    let keys: Box<dyn kmr_ta::device::RetrieveKeyMaterial> = Box::new(soft::Keys::new(
        config.crypto.root_kek_seed,
        config.crypto.kak_seed,
    ));
    let rpc: Box<dyn kmr_ta::device::RetrieveRpcArtifacts> = Box::new(soft::RpcArtifacts::new(
        soft::Derive::default(),
        CsrSigningAlgorithm::EdDSA,
    ));

    // Remote backend. Both the TEE and STRONGBOX security levels route
    // attestation the same way (three-end consistent): through the relay
    // (`RemoteRelayBackend`) when `[remote].enabled` is set, otherwise through
    // the local software keybox (`sign_info` above). The requesting security
    // level is forwarded to the relay (`attestation_security_level`) so the
    // minted chain is tagged TEE vs StrongBox correctly. STRONGBOX is not
    // routed through a dedicated backend — driving the real `/strongbox` HAL
    // from the keystore context failed on devices where that HAL is declared
    // but not servable, so it is not wired in.
    let remote: Option<Arc<dyn kmr_ta::device::RemoteBackend>> = {
        if config.remote.enabled {
            log::info!("remote TEE relay backend enabled");
        }
        Some(Arc::new(crate::remote::RemoteRelayBackend))
    };

    let dev = kmr_ta::device::Implementation {
        keys,
        sign_info: Some(Box::new(crate::keybox::KeyboxManager { security_level })),
        remote,
        // HAL populates attestation IDs from properties.
        attest_ids: Some(Box::new(crate::att_mgr::AttestationIdMgr {})),
        sdd_mgr,
        // `BOOTLOADER_ONLY` keys not supported.
        bootloader: Box::new(kmr_ta::device::BootloaderDone),
        // `STORAGE_KEY` keys not supported.
        sk_wrapper: None,
        // `TRUSTED_USER_PRESENCE_REQUIRED` keys not supported
        tup: Box::new(kmr_ta::device::TrustedPresenceUnsupported),
        // No support for converting previous implementation's keyblobs.
        legacy_key: None,
        rpc,
    };

    let allowed_aidl_versions = match profile.version_number {
        100 => vec![KeyMintHalVersion::V1],
        200 => vec![KeyMintHalVersion::V2],
        300 => vec![KeyMintHalVersion::V3],
        400 => vec![KeyMintHalVersion::V4],
        500 => vec![KeyMintHalVersion::V5],
        _ => Vec::new(),
    };

    let mut ta = KeyMintTa::new_allowing_versions(
        hw_info,
        RpcInfo::V3(rpc_info_v3),
        imp,
        dev,
        allowed_aidl_versions,
    );
    let effective_max_operations = config
        .main
        .max_operations
        .or(remote_max_operations)
        .or_else(|| {
            get_keymaster_security_level(security_level)
                .ok()
                .and_then(crate::plat::keymint_profile::default_local_max_operations)
        });
    if let Some(limit) = effective_max_operations {
        ta.set_max_operations(limit)
            .map_err(|error| anyhow::anyhow!("{error:?}"))
            .context(err!("Failed to apply the operation limit"))?;
    }
    bootstrap_auth_token_hmac(&mut ta, &config.crypto)?;

    let native = crate::plat::vbmeta::native_version_target(&config.trust)
        .context(err!("Failed to establish the frozen native version target"))?;
    let hal_info = SetHalInfoRequest {
        os_version: native.os_version,
        os_patchlevel: native.os_patchlevel,
        vendor_patchlevel: native
            .vendor_patchlevel
            .context("native Vendor SPL is unknown")?,
    };
    let boot_patchlevel = native
        .boot_patchlevel
        .context("native Boot SPL is unknown")?;

    let resp = ta.process_req(PerformOpReq::SetBootInfo(kmr_wire::SetBootInfoRequest {
        verified_boot_state: if config.trust.verified_boot_state {
            0
        } else {
            2
        },
        verified_boot_hash: config.trust.vb_hash.clone().to_vec(),
        verified_boot_key: config.trust.vb_key.clone().to_vec(),
        device_boot_locked: config.trust.device_locked,
        boot_patchlevel,
    }));
    if resp.error_code != 0 {
        return Err(Error::Km(ErrorCode::UNKNOWN_ERROR)).context(err!("Failed to set boot info"));
    }

    let resp = ta.process_req(PerformOpReq::SetHalInfo(hal_info));
    if resp.error_code != 0 {
        return Err(Error::Km(ErrorCode::UNKNOWN_ERROR)).context(err!("Failed to set HAL info"));
    }

    let resp = ta.process_req(PerformOpReq::SetHalVersion(
        kmr_wire::SetHalVersionRequest {
            aidl_version: profile.version_number as u32,
        },
    ));
    if resp.error_code != 0 {
        return Err(Error::Km(ErrorCode::UNKNOWN_ERROR)).context(err!("Failed to set HAL version"));
    }

    if profile.version_number >= KeyMintDevice::KEY_MINT_V4 {
        if let Some(bundle) = crate::global::module_info_bundle() {
            let resp = ta.process_req(PerformOpReq::SetAdditionalAttestationInfo(
                kmr_wire::SetAdditionalAttestationInfoRequest {
                    info: vec![KeyParam::ModuleHash(bundle.sha256.clone())],
                },
            ));
            if resp.error_code != 0 {
                return Err(Error::Km(ErrorCode::UNKNOWN_ERROR))
                    .context(err!("Failed to set additional attestation info"));
            }
        } else {
            warn!("moduleHash attestation bootstrap skipped because APEX module info bundle is unavailable");
        }
    } else {
        info!(
            "Skipping moduleHash attestation bootstrap for KeyMint version {}",
            profile.version_number
        );
    }

    if EARLY_BOOT_ENDED.load(Ordering::Acquire) {
        let resp = ta.process_req(PerformOpReq::DeviceEarlyBootEnded(EarlyBootEndedRequest {}));
        if resp.error_code != 0 {
            return Err(Error::Km(ErrorCode::UNKNOWN_ERROR))
                .context(err!("Failed to restore early-boot-ended state"));
        }
    }

    Ok(ta)
}

pub fn get_keymint_wrapper(security_level: SecurityLevel) -> Result<KeyMintWrapper> {
    KeyMintWrapper::new(security_level)
}

fn rebase_auth_token_timestamp(token: &HardwareAuthToken, now_ms: i64) -> HardwareAuthToken {
    let mut rebased = token.clone();
    rebased.timestamp.milliSeconds = now_ms;
    rebased
}

pub fn localize_auth_token_for_ommega(auth_token: &HardwareAuthToken) -> Result<HardwareAuthToken> {
    get_keymint_wrapper(SecurityLevel::TRUSTED_ENVIRONMENT)?.localize_auth_token(auth_token)
}

pub fn apply_runtime_config_update(candidate: Config) -> Result<()> {
    // Keep the lifecycle/config lock order while leaving every existing TA and
    // outstanding operation untouched. Version authorizations are startup-only.
    let _lifecycle = KM_WRAPPER_LIFECYCLE
        .lock()
        .map_err(|_| anyhow!("keymint wrapper lifecycle lock poisoned"))?;
    let mut runtime = config()
        .write()
        .map_err(|_| anyhow!("config lock poisoned while applying config change"))?;
    validate_runtime_config_update(&runtime, &candidate)?;
    *runtime = candidate;
    Ok(())
}

fn validate_runtime_config_update(current: &Config, candidate: &Config) -> Result<()> {
    if candidate.trust != current.trust || candidate.crypto != current.crypto {
        return Err(anyhow!(
            "trust, native versions and key material are frozen until process restart"
        ));
    }
    Ok(())
}

pub fn clear_initialized_attestation_caches() {
    if let Some(wrapper) = KM_WRAPPER_TEE.get() {
        let keymint = KeyMintWrapper {
            security_level: SecurityLevel::TRUSTED_ENVIRONMENT,
            inner: wrapper.clone(),
        };
        keymint.clear_attestation_cache();
    }

    if let Some(wrapper) = KM_WRAPPER_STRONGBOX.get() {
        let keymint = KeyMintWrapper {
            security_level: SecurityLevel::STRONGBOX,
            inner: wrapper.clone(),
        };
        keymint.clear_attestation_cache();
    }
}

fn shared_keymint_wrapper_inner(security_level: SecurityLevel) -> Result<Arc<KeyMintWrapperInner>> {
    let wrapper = match security_level {
        SecurityLevel::STRONGBOX => &KM_WRAPPER_STRONGBOX,
        SecurityLevel::TRUSTED_ENVIRONMENT => &KM_WRAPPER_TEE,
        SecurityLevel::SOFTWARE => {
            return Err(Error::Km(ErrorCode::HARDWARE_TYPE_UNAVAILABLE))
                .context(err!("Software KeyMint not supported"))
        }
        _ => {
            return Err(Error::Km(ErrorCode::HARDWARE_TYPE_UNAVAILABLE))
                .context(err!("Unknown security level"))
        }
    };
    if let Some(wrapper) = wrapper.get() {
        return Ok(wrapper.clone());
    }
    // Relay profile resolution can wait indefinitely; keep it outside the lifecycle lock.
    let _ = resolve_hardware_profile(security_level);
    let _lifecycle = KM_WRAPPER_LIFECYCLE
        .lock()
        .map_err(|_| anyhow!("keymint wrapper lifecycle lock poisoned"))?;
    let snapshot = config()
        .read()
        .map_err(|_| anyhow!("config lock poisoned while initializing keymint wrapper"))?
        .clone();
    once_lock_get_or_try_init(wrapper, || {
        Ok(Arc::new(KeyMintWrapperInner {
            keymint: Mutex::new(init_keymint_ta(security_level, &snapshot)?),
        }))
    })
    .map(Arc::clone)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn param(tag: Tag, value: KeyParameterValue) -> KeyParameter {
        KeyParameter { tag, value }
    }

    #[test]
    fn hal_info_matches_aosp_encoding() {
        let tests = vec![
            (
                "12",
                "2021-02-02",
                "2022-03-04",
                SetHalInfoRequest {
                    os_version: 120000,
                    os_patchlevel: 202102,
                    vendor_patchlevel: 20220304,
                },
            ),
            (
                "12.5",
                "2021-02-02",
                "2022-03-04",
                SetHalInfoRequest {
                    os_version: 120500,
                    os_patchlevel: 202102,
                    vendor_patchlevel: 20220304,
                },
            ),
            (
                "12.5.7",
                "2021-02-02",
                "2022-03-04",
                SetHalInfoRequest {
                    os_version: 120507,
                    os_patchlevel: 202102,
                    vendor_patchlevel: 20220304,
                },
            ),
        ];
        for (os_version, os_patch, vendor_patch, want) in tests {
            let got = populate_hal_info_from(os_version, os_patch, vendor_patch).unwrap();
            assert_eq!(
                got, want,
                "Mismatch for input ({os_version}, {os_patch}, {vendor_patch})"
            );
        }
    }

    #[test]
    fn boot_patchlevel_accepts_wire_value_or_date() {
        assert_eq!(extract_boot_patchlevel("2025-06-05").unwrap(), 20250605);
        assert_eq!(extract_boot_patchlevel("20000000").unwrap(), 20000000);
        assert!(extract_boot_patchlevel("unavailable").is_err());
    }

    #[test]
    fn invalid_hal_info_matches_aosp_rejections() {
        let tests = vec![
            (
                "xx",
                "2021-02-02",
                "2022-03-04",
                "failed to match OS version",
            ),
            (
                "12.xx",
                "2021-02-02",
                "2022-03-04",
                "failed to match OS version",
            ),
            (
                "12.5.xx",
                "2021-02-02",
                "2022-03-04",
                "failed to match OS version",
            ),
            (
                "12",
                "20212-02-02",
                "2022-03-04",
                "failed to match patchlevel regex",
            ),
            (
                "12",
                "2021-xx-02",
                "2022-03-04",
                "failed to match patchlevel",
            ),
            ("12", "2021-13-02", "2022-03-04", "month out of range"),
            (
                "12",
                "2022-03-04",
                "2021-xx-02",
                "failed to match patchlevel",
            ),
            ("12", "2022-03-04", "2021-13-02", "month out of range"),
            ("12", "2022-03-04", "2021-03-32", "day out of range"),
        ];
        for (os_version, os_patch, vendor_patch, want_err) in tests {
            let result = populate_hal_info_from(os_version, os_patch, vendor_patch);
            assert!(result.is_err());
            let err = result.unwrap_err();
            assert!(
                err.contains(want_err),
                "Mismatch for input ({os_version}, {os_patch}, {vendor_patch}), got error '{err}', want '{want_err}'"
            );
        }
    }

    #[test]
    fn begin_conversion_skips_plain_accepted_metadata_tags() {
        let params = vec![
            param(
                Tag::PURPOSE,
                KeyParameterValue::KeyPurpose(KeyPurpose::SIGN),
            ),
            param(Tag::ASSOCIATED_DATA, KeyParameterValue::Blob(vec![1])),
            param(Tag::CONFIRMATION_TOKEN, KeyParameterValue::Blob(vec![2])),
            param(Tag::MIN_SECONDS_BETWEEN_OPS, KeyParameterValue::Integer(30)),
            param(
                Tag::HARDWARE_TYPE,
                KeyParameterValue::SecurityLevel(SecurityLevel::TRUSTED_ENVIRONMENT),
            ),
            param(Tag::UNIQUE_ID, KeyParameterValue::Blob(vec![3])),
            param(
                Tag::IDENTITY_CREDENTIAL_KEY,
                KeyParameterValue::BoolValue(true),
            ),
        ];

        assert_eq!(
            begin_key_parameters_to_km(&params, KeyMintDevice::KEY_MINT_V5).unwrap(),
            BeginKeyParams {
                params: vec![KeyParam::Purpose(kmr_wire::keymint::KeyPurpose::Sign)],
                unrecognized: Vec::new(),
            }
        );
    }

    #[test]
    fn begin_conversion_defers_or_skips_out_of_domain_enum_values() {
        use crate::android::hardware::security::keymint::{
            Algorithm::Algorithm, BlockMode::BlockMode, Digest::Digest, EcCurve::EcCurve,
            KeyOrigin::KeyOrigin, MlDsaVariant::MlDsaVariant, PaddingMode::PaddingMode,
        };

        let params = vec![
            param(
                Tag::PURPOSE,
                KeyParameterValue::KeyPurpose(KeyPurpose(i32::MAX)),
            ),
            param(
                Tag::ALGORITHM,
                KeyParameterValue::Algorithm(Algorithm(i32::MAX)),
            ),
            param(Tag::EC_CURVE, KeyParameterValue::EcCurve(EcCurve(i32::MAX))),
            param(
                Tag::ML_DSA_VARIANT,
                KeyParameterValue::MlDsaVariant(MlDsaVariant(i32::MAX)),
            ),
            param(Tag::ORIGIN, KeyParameterValue::Origin(KeyOrigin(i32::MAX))),
            param(Tag::DIGEST, KeyParameterValue::Digest(Digest::SHA_2_256)),
            param(
                Tag::BLOCK_MODE,
                KeyParameterValue::BlockMode(BlockMode(i32::MAX)),
            ),
            param(
                Tag::BLOCK_MODE,
                KeyParameterValue::BlockMode(BlockMode(i32::MAX - 1)),
            ),
            param(
                Tag::PADDING,
                KeyParameterValue::PaddingMode(PaddingMode(i32::MAX)),
            ),
            param(
                Tag::RSA_OAEP_MGF_DIGEST,
                KeyParameterValue::Digest(Digest(i32::MAX)),
            ),
        ];

        assert_eq!(
            begin_key_parameters_to_km(&params, KeyMintDevice::KEY_MINT_V5).unwrap(),
            BeginKeyParams {
                params: vec![KeyParam::Digest(kmr_wire::keymint::Digest::Sha256)],
                unrecognized: vec![
                    UnrecognizedBeginTag::BlockMode,
                    UnrecognizedBeginTag::Padding,
                    UnrecognizedBeginTag::RsaOaepMgfDigest,
                ],
            }
        );

        let v4_profile_params = vec![
            param(
                Tag::ALGORITHM,
                KeyParameterValue::Algorithm(Algorithm::ML_DSA),
            ),
            param(
                Tag::EC_CURVE,
                KeyParameterValue::EcCurve(EcCurve::CURVE_25519),
            ),
            param(
                Tag::ML_DSA_VARIANT,
                KeyParameterValue::MlDsaVariant(MlDsaVariant::ML_DSA_65),
            ),
        ];
        assert_eq!(
            begin_key_parameters_to_km(&v4_profile_params, KeyMintDevice::KEY_MINT_V1).unwrap(),
            BeginKeyParams {
                params: Vec::new(),
                unrecognized: Vec::new(),
            }
        );
    }

    #[test]
    fn begin_conversion_keeps_malformed_begin_params_rejected() {
        assert!(matches!(
            begin_key_parameters_to_km(
                &[param(Tag::USER_AUTH_TYPE, KeyParameterValue::Integer(2))],
                KeyMintDevice::KEY_MINT_V5
            ),
            Err(ValueNotRecognized::HardwareAuthenticatorType)
        ));
        assert!(matches!(
            begin_key_parameters_to_km(
                &[param(
                    Tag::IDENTITY_CREDENTIAL_KEY,
                    KeyParameterValue::BoolValue(false),
                )],
                KeyMintDevice::KEY_MINT_V5
            ),
            Err(ValueNotRecognized::Bool)
        ));
        assert!(matches!(
            begin_key_parameters_to_km(
                &[param(Tag::BLOCK_MODE, KeyParameterValue::Integer(i32::MAX))],
                KeyMintDevice::KEY_MINT_V5
            ),
            Err(ValueNotRecognized::BlockMode)
        ));
        assert!(matches!(
            begin_key_parameters_to_km(
                &[param(Tag::ALGORITHM, KeyParameterValue::Integer(3))],
                KeyMintDevice::KEY_MINT_V5
            ),
            Err(ValueNotRecognized::Algorithm)
        ));
    }

    #[test]
    fn ec_begin_accepts_out_of_domain_block_mode_while_aes_rejects_it() {
        use crate::android::hardware::security::keymint::{
            Algorithm::Algorithm, BlockMode::BlockMode, Digest::Digest, EcCurve::EcCurve,
            PaddingMode::PaddingMode,
        };

        let mut ta = test_ta();
        assert_eq!(set_boot_info(&mut ta), 0);
        assert_eq!(
            ta.process_req(PerformOpReq::SetHalInfo(SetHalInfoRequest {
                os_version: 160000,
                os_patchlevel: 202506,
                vendor_patchlevel: 20250605,
            }))
            .error_code,
            0
        );

        let ec_key = ta.process_req(PerformOpReq::DeviceGenerateKey(GenerateKeyRequest {
            key_params: vec![
                KeyParam::Purpose(kmr_wire::keymint::KeyPurpose::Sign),
                KeyParam::Purpose(kmr_wire::keymint::KeyPurpose::Verify),
                KeyParam::Algorithm(kmr_wire::keymint::Algorithm::Ec),
                KeyParam::EcCurve(kmr_wire::keymint::EcCurve::P256),
                KeyParam::Digest(kmr_wire::keymint::Digest::Sha256),
                KeyParam::CertificateNotBefore(kmr_wire::keymint::DateTime { ms_since_epoch: 0 }),
                KeyParam::CertificateNotAfter(kmr_wire::keymint::DateTime {
                    ms_since_epoch: 2_500_000_000_000,
                }),
                KeyParam::NoAuthRequired,
            ],
            attestation_key: None,
            authorize_on_a: false,
        }));
        assert_eq!(ec_key.error_code, 0);
        let ec_blob = match ec_key.rsp {
            Some(PerformOpRsp::DeviceGenerateKey(response)) => response.ret.key_blob,
            response => panic!("unexpected EC generate response: {response:?}"),
        };

        let ec_vector = vec![
            param(Tag::ALGORITHM, KeyParameterValue::Algorithm(Algorithm::EC)),
            param(Tag::DIGEST, KeyParameterValue::Digest(Digest::SHA_2_256)),
            param(Tag::EC_CURVE, KeyParameterValue::EcCurve(EcCurve::P_256)),
            param(
                Tag::BLOCK_MODE,
                KeyParameterValue::BlockMode(BlockMode(i32::MAX)),
            ),
        ];
        let BeginKeyParams {
            params,
            unrecognized,
        } = begin_key_parameters_to_km(&ec_vector, KeyMintDevice::KEY_MINT_V5).unwrap();
        let ec_begin = ta.begin_with_unrecognized(
            BeginRequest {
                purpose: kmr_wire::keymint::KeyPurpose::Sign,
                key_blob: ec_blob.clone(),
                params,
                auth_token: None,
            },
            &unrecognized,
        );
        assert_eq!(ec_begin.error_code, 0);

        let ec_bad_digest = vec![param(
            Tag::DIGEST,
            KeyParameterValue::Digest(Digest(i32::MAX)),
        )];
        let BeginKeyParams {
            params,
            unrecognized,
        } = begin_key_parameters_to_km(&ec_bad_digest, KeyMintDevice::KEY_MINT_V5).unwrap();
        let ec_bad_digest_begin = ta.begin_with_unrecognized(
            BeginRequest {
                purpose: kmr_wire::keymint::KeyPurpose::Sign,
                key_blob: ec_blob,
                params,
                auth_token: None,
            },
            &unrecognized,
        );
        assert_eq!(
            ec_bad_digest_begin.error_code,
            ErrorCode::UNSUPPORTED_DIGEST.0
        );

        let aes_key = ta.process_req(PerformOpReq::DeviceGenerateKey(GenerateKeyRequest {
            key_params: vec![
                KeyParam::Purpose(kmr_wire::keymint::KeyPurpose::Encrypt),
                KeyParam::Algorithm(kmr_wire::keymint::Algorithm::Aes),
                KeyParam::KeySize(KeySizeInBits(256)),
                KeyParam::BlockMode(kmr_wire::keymint::BlockMode::Cbc),
                KeyParam::Padding(kmr_wire::keymint::PaddingMode::Pkcs7),
                KeyParam::NoAuthRequired,
            ],
            attestation_key: None,
            authorize_on_a: false,
        }));
        assert_eq!(aes_key.error_code, 0);
        let aes_blob = match aes_key.rsp {
            Some(PerformOpRsp::DeviceGenerateKey(response)) => response.ret.key_blob,
            response => panic!("unexpected AES generate response: {response:?}"),
        };

        let aes_vector = vec![
            param(
                Tag::BLOCK_MODE,
                KeyParameterValue::BlockMode(BlockMode::CBC),
            ),
            param(
                Tag::BLOCK_MODE,
                KeyParameterValue::BlockMode(BlockMode(i32::MAX)),
            ),
            param(
                Tag::PADDING,
                KeyParameterValue::PaddingMode(PaddingMode::PKCS7),
            ),
        ];
        let BeginKeyParams {
            params,
            unrecognized,
        } = begin_key_parameters_to_km(&aes_vector, KeyMintDevice::KEY_MINT_V5).unwrap();
        let aes_begin = ta.begin_with_unrecognized(
            BeginRequest {
                purpose: kmr_wire::keymint::KeyPurpose::Encrypt,
                key_blob: aes_blob,
                params,
                auth_token: None,
            },
            &unrecognized,
        );
        assert_eq!(aes_begin.error_code, ErrorCode::UNSUPPORTED_BLOCK_MODE.0);
    }

    #[test]
    fn key_creation_params_ignore_irrelevant_out_of_domain_enums_and_reject_relevant_ones() {
        use crate::android::hardware::security::keymint::{
            Algorithm::Algorithm, BlockMode::BlockMode, Digest::Digest, EcCurve::EcCurve,
            MlDsaVariant::MlDsaVariant, PaddingMode::PaddingMode,
        };

        // EC SIGN ignores out-of-domain BLOCK_MODE, PADDING, RSA_OAEP_MGF_DIGEST, ML_DSA_VARIANT.
        let ec_sign = vec![
            param(Tag::ALGORITHM, KeyParameterValue::Algorithm(Algorithm::EC)),
            param(
                Tag::PURPOSE,
                KeyParameterValue::KeyPurpose(KeyPurpose::SIGN),
            ),
            param(Tag::EC_CURVE, KeyParameterValue::EcCurve(EcCurve::P_256)),
            param(Tag::DIGEST, KeyParameterValue::Digest(Digest::SHA_2_256)),
            param(
                Tag::BLOCK_MODE,
                KeyParameterValue::BlockMode(BlockMode(i32::MAX)),
            ),
            param(
                Tag::PADDING,
                KeyParameterValue::PaddingMode(PaddingMode(i32::MAX)),
            ),
            param(
                Tag::RSA_OAEP_MGF_DIGEST,
                KeyParameterValue::Digest(Digest(i32::MAX)),
            ),
            param(
                Tag::ML_DSA_VARIANT,
                KeyParameterValue::MlDsaVariant(MlDsaVariant(i32::MAX)),
            ),
        ];
        let converted =
            key_creation_parameters_to_km(&ec_sign, KeyMintDevice::KEY_MINT_V5).unwrap();
        assert!(converted
            .iter()
            .any(|p| matches!(p, KeyParam::Algorithm(kmr_wire::keymint::Algorithm::Ec))));
        assert!(!converted
            .iter()
            .any(|p| matches!(p, KeyParam::BlockMode(_) | KeyParam::Padding(_))));

        // EC SIGN still rejects out-of-domain DIGEST and EC_CURVE.
        let mut ec_bad_digest = ec_sign.clone();
        ec_bad_digest.push(param(Tag::DIGEST, KeyParameterValue::Digest(Digest(999))));
        assert!(matches!(
            key_creation_parameters_to_km(&ec_bad_digest, KeyMintDevice::KEY_MINT_V5),
            Err(ValueNotRecognized::Digest)
        ));

        // EC AGREE_KEY (no SIGN/VERIFY) ignores out-of-domain DIGEST.
        let ec_agree = vec![
            param(Tag::ALGORITHM, KeyParameterValue::Algorithm(Algorithm::EC)),
            param(
                Tag::PURPOSE,
                KeyParameterValue::KeyPurpose(KeyPurpose::AGREE_KEY),
            ),
            param(Tag::EC_CURVE, KeyParameterValue::EcCurve(EcCurve::P_256)),
            param(Tag::DIGEST, KeyParameterValue::Digest(Digest(i32::MAX))),
        ];
        assert!(key_creation_parameters_to_km(&ec_agree, KeyMintDevice::KEY_MINT_V5).is_ok());

        // AES still rejects out-of-domain BLOCK_MODE, but ignores out-of-domain EC_CURVE / DIGEST.
        let aes_ok = vec![
            param(Tag::ALGORITHM, KeyParameterValue::Algorithm(Algorithm::AES)),
            param(
                Tag::PURPOSE,
                KeyParameterValue::KeyPurpose(KeyPurpose::ENCRYPT),
            ),
            param(
                Tag::BLOCK_MODE,
                KeyParameterValue::BlockMode(BlockMode::CBC),
            ),
            param(
                Tag::PADDING,
                KeyParameterValue::PaddingMode(PaddingMode::PKCS7),
            ),
            param(Tag::EC_CURVE, KeyParameterValue::EcCurve(EcCurve(i32::MAX))),
            param(Tag::DIGEST, KeyParameterValue::Digest(Digest(i32::MAX))),
        ];
        assert!(key_creation_parameters_to_km(&aes_ok, KeyMintDevice::KEY_MINT_V5).is_ok());

        let mut aes_bad_bm = aes_ok.clone();
        aes_bad_bm.push(param(
            Tag::BLOCK_MODE,
            KeyParameterValue::BlockMode(BlockMode(i32::MAX)),
        ));
        assert!(matches!(
            key_creation_parameters_to_km(&aes_bad_bm, KeyMintDevice::KEY_MINT_V5),
            Err(ValueNotRecognized::BlockMode)
        ));

        // Malformed AIDL union variant is always rejected even on irrelevant tags.
        let ec_bad_union = vec![
            param(Tag::ALGORITHM, KeyParameterValue::Algorithm(Algorithm::EC)),
            param(
                Tag::PURPOSE,
                KeyParameterValue::KeyPurpose(KeyPurpose::SIGN),
            ),
            param(Tag::BLOCK_MODE, KeyParameterValue::Integer(i32::MAX)),
        ];
        assert!(matches!(
            key_creation_parameters_to_km(&ec_bad_union, KeyMintDevice::KEY_MINT_V5),
            Err(ValueNotRecognized::BlockMode)
        ));
    }

    fn test_crypto() -> kmr_common::crypto::Implementation {
        kmr_common::crypto::Implementation {
            rng: Box::new(OmmegaRng),
            clock: Some(Box::new(clock::StdClock)),
            compare: Box::new(kmr_crypto_ommega::eq::OmmegaEq),
            aes: Box::new(kmr_crypto_ommega::aes::OmmegaAes),
            des: Box::new(kmr_crypto_ommega::des::OmmegaDes),
            hmac: Box::new(OmmegaHmac),
            rsa: Box::new(OmmegaRsa::default()),
            ec: Box::new(OmmegaEc::default()),
            ckdf: Box::new(kmr_crypto_ommega::aes_cmac::OmmegaAesCmac),
            hkdf: Box::new(OmmegaHmac),
            sha256: Box::new(kmr_crypto_ommega::sha256::OmmegaSha256),
            mldsa: Box::new(kmr_crypto_ommega::mldsa::OmmegaMlDsa),
        }
    }

    fn test_ta() -> KeyMintTa {
        let hw_info = HardwareInfo {
            version_number: KeyMintDevice::KEY_MINT_V5,
            security_level: kmr_wire::keymint::SecurityLevel::TrustedEnvironment,
            impl_name: "test",
            author_name: "test",
            unique_id: "test",
        };
        let rpc_info = RpcInfoV3 {
            author_name: "test",
            unique_id: "test",
            fused: false,
            supported_num_of_keys_in_csr: MINIMUM_SUPPORTED_KEYS_IN_CSR,
        };
        let dev = kmr_ta::device::Implementation {
            keys: Box::new(soft::Keys::new([0; 32], [1; 32])),
            sign_info: None,
            remote: None,
            attest_ids: None,
            sdd_mgr: None,
            bootloader: Box::new(kmr_ta::device::BootloaderDone),
            sk_wrapper: None,
            tup: Box::new(kmr_ta::device::TrustedPresenceUnsupported),
            legacy_key: None,
            rpc: Box::new(kmr_ta::device::NoOpRetrieveRpcArtifacts),
        };

        KeyMintTa::new_allowing_versions(
            hw_info,
            RpcInfo::V3(rpc_info),
            test_crypto(),
            dev,
            vec![KeyMintHalVersion::V5],
        )
    }

    fn set_boot_info(ta: &mut KeyMintTa) -> i32 {
        ta.process_req(PerformOpReq::SetBootInfo(kmr_wire::SetBootInfoRequest {
            verified_boot_state: 0,
            verified_boot_hash: vec![0; 32],
            verified_boot_key: vec![0; 32],
            device_boot_locked: true,
            boot_patchlevel: 20250605,
        }))
        .error_code
    }

    #[test]
    fn keymint_ta_early_boot_ended_rejects_late_boot_info() {
        let mut ta = test_ta();
        assert_eq!(set_boot_info(&mut ta), 0);

        let resp = ta.process_req(PerformOpReq::DeviceEarlyBootEnded(EarlyBootEndedRequest {}));
        assert_eq!(resp.error_code, 0);

        assert_eq!(set_boot_info(&mut ta), ErrorCode::EARLY_BOOT_ENDED.0);
    }

    #[test]
    fn unchanged_versions_preserve_operations_and_use_counts() {
        let mut ta = test_ta();
        assert_eq!(set_boot_info(&mut ta), 0);
        assert_eq!(
            ta.process_req(PerformOpReq::SetHalInfo(SetHalInfoRequest {
                os_version: 160000,
                os_patchlevel: 202506,
                vendor_patchlevel: 20250605,
            }))
            .error_code,
            0
        );

        let generated = ta.process_req(PerformOpReq::DeviceGenerateKey(GenerateKeyRequest {
            key_params: vec![
                KeyParam::Purpose(kmr_wire::keymint::KeyPurpose::Sign),
                KeyParam::Algorithm(kmr_wire::keymint::Algorithm::Hmac),
                KeyParam::KeySize(KeySizeInBits(256)),
                KeyParam::Digest(kmr_wire::keymint::Digest::Sha256),
                KeyParam::MinMacLength(128),
                KeyParam::NoAuthRequired,
                KeyParam::MaxUsesPerBoot(1),
            ],
            attestation_key: None,
            authorize_on_a: false,
        }));
        assert_eq!(generated.error_code, 0);
        let key_blob = match generated.rsp {
            Some(PerformOpRsp::DeviceGenerateKey(response)) => response.ret.key_blob,
            response => panic!("unexpected generate response: {response:?}"),
        };

        let begin = ta.process_req(PerformOpReq::DeviceBegin(BeginRequest {
            purpose: kmr_wire::keymint::KeyPurpose::Sign,
            key_blob: key_blob.clone(),
            params: vec![
                KeyParam::Digest(kmr_wire::keymint::Digest::Sha256),
                KeyParam::MacLength(128),
            ],
            auth_token: None,
        }));
        assert_eq!(begin.error_code, 0);
        let op_handle = match begin.rsp {
            Some(PerformOpRsp::DeviceBegin(response)) => response.ret.op_handle,
            response => panic!("unexpected begin response: {response:?}"),
        };

        // Config reloads no longer mutate TA patchlevels or replace this TA.
        assert_eq!(
            ta.process_req(PerformOpReq::OperationFinish(FinishRequest {
                op_handle,
                input: Some(b"message".to_vec()),
                signature: None,
                auth_token: None,
                timestamp_token: None,
                confirmation_token: None,
            }))
            .error_code,
            0
        );

        let second_begin = ta.process_req(PerformOpReq::DeviceBegin(BeginRequest {
            purpose: kmr_wire::keymint::KeyPurpose::Sign,
            key_blob,
            params: vec![
                KeyParam::Digest(kmr_wire::keymint::Digest::Sha256),
                KeyParam::MacLength(128),
            ],
            auth_token: None,
        }));
        assert_eq!(second_begin.error_code, ErrorCode::KEY_MAX_OPS_EXCEEDED.0);
    }

    #[test]
    fn rebase_auth_token_timestamp_changes_only_the_timestamp() {
        let token = HardwareAuthToken {
            challenge: 7,
            userId: 11,
            authenticatorId: 13,
            mac: vec![1, 2, 3],
            ..Default::default()
        };
        let rebased = rebase_auth_token_timestamp(&token, 123456);
        assert_eq!(rebased.timestamp.milliSeconds, 123456);
        assert_eq!(rebased.challenge, token.challenge);
        assert_eq!(rebased.userId, token.userId);
        assert_eq!(rebased.authenticatorId, token.authenticatorId);
        assert_eq!(rebased.authenticatorType, token.authenticatorType);
        assert_eq!(rebased.mac, token.mac);
    }
}
