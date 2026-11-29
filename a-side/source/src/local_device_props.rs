//! Publish display metadata for the local process view, never attestation IDs.

use kmr_common::{
    consts::{KEYSTORE_GID, KEYSTORE_UID},
    local_device_props::{LocalDeviceProfile, PROFILE_PATH as LOCAL_DEVICE_PROFILE_PATH},
};
use log::{debug, error, info};

pub(crate) fn publish(profile: Option<LocalDeviceProfile>) {
    if cfg!(test) {
        return;
    }
    match profile {
        Some(profile) => {
            let text = match profile.text() {
                Ok(text) => text,
                Err(error) => {
                    error!("invalid local device profile derived from keybox: {error}");
                    return;
                }
            };
            let existing = std::fs::read(LOCAL_DEVICE_PROFILE_PATH).ok();
            if existing.as_deref() == Some(text.as_bytes()) {
                debug!("local device profile unchanged at {LOCAL_DEVICE_PROFILE_PATH}");
                return;
            }
            match kmr_common::runtime::fs::atomic_compare_replace_preserving_metadata(
                std::path::Path::new(LOCAL_DEVICE_PROFILE_PATH),
                existing.as_deref(),
                text.as_bytes(),
                0o600,
                KEYSTORE_UID,
                KEYSTORE_GID,
            ) {
                Ok(()) => info!(
                    "local device profile updated manufacturer={} source={}",
                    profile.manufacturer, profile.source
                ),
                Err(error) => error!("failed to persist local device profile: {error:#}"),
            }
        }
        None => match std::fs::remove_file(LOCAL_DEVICE_PROFILE_PATH) {
            Ok(()) => info!("local device profile cleared"),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                debug!("local device profile already absent")
            }
            Err(error) => error!("failed to clear local device profile: {error:#}"),
        },
    }
}
