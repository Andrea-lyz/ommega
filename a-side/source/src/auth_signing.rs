//! Runtime policy for newly created remote authentication-signing keys.

use anyhow::{anyhow, Context, Result};
use der::Decode;
use kmr_common::auth_signing::{self, Config, Mode};
use kmr_wire::keymint::KeyParam;
use std::{fs, os::unix::fs::MetadataExt, sync::Mutex};

use crate::plat::aaid::AttestationApplicationId;

const PATH: &str = "/data/misc/keystore/ommega/data/auth-signing.toml";
const MAX_CONFIG_BYTES: u64 = 512 * 1024;
type Stamp = (u64, u64, u64, i64, i64);
type Cached = Option<(Stamp, Result<Config, String>)>;
static CACHE: Mutex<Cached> = Mutex::new(None);

fn load() -> Result<Config> {
    let mut cache = CACHE
        .lock()
        .map_err(|_| anyhow!("auth-signing policy lock poisoned"))?;
    let file = match fs::File::open(PATH) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            *cache = None;
            return Ok(Config::default());
        }
        Err(e) => return Err(e).context("open auth-signing policy"),
    };
    let meta = file.metadata().context("stat auth-signing policy")?;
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
            return Err(anyhow!("invalid auth-signing policy file size/type"));
        }
        let mut contents = String::new();
        file.take(MAX_CONFIG_BYTES + 1)
            .read_to_string(&mut contents)
            .context("read auth-signing policy")?;
        if contents.len() as u64 > MAX_CONFIG_BYTES {
            return Err(anyhow!("auth-signing policy too large"));
        }
        let config: Config = toml::from_str(&contents).context("parse auth-signing policy")?;
        config.validate().map_err(|e| anyhow!(e))?;
        Ok(config)
    })()
    .map_err(|e: anyhow::Error| e.to_string());
    if let Err(error) = &result {
        log::error!("Invalid auth-signing policy: {error}");
    }
    *cache = Some((stamp, result.clone()));
    result.map_err(|e| anyhow!(e))
}

pub fn authorize_on_a(
    alias: Option<&str>,
    params: &[KeyParam],
    supplied_issuer: bool,
    caller_packages: &[String],
    caller_process: Option<&str>,
) -> Result<bool> {
    if supplied_issuer
        || !auth_signing::eligible(params)
        || !params
            .iter()
            .any(|p| matches!(p, KeyParam::AttestationChallenge(_)))
    {
        return Ok(false);
    }
    let config = load()?;
    let (mode, decision, probe_process_fallback) =
        decide_for_caller(&config, alias, params, caller_packages, caller_process)?;
    log::info!(
        "Auth-signing creation policy: mode={mode:?} authorize_on_a={decision} probe_process_fallback={probe_process_fallback}"
    );
    Ok(decision)
}

fn resolve_caller_packages(
    config: &Config,
    params: &[KeyParam],
    caller_packages: &[String],
) -> Result<Vec<String>> {
    if !caller_packages.is_empty() {
        return Ok(caller_packages.to_vec());
    }

    let app_id = params.iter().find_map(|p| match p {
        KeyParam::AttestationApplicationId(value) => Some(value.as_slice()),
        _ => None,
    });
    // Keep the AAID fallback for calls without an injector package resolution.
    let aaid = app_id
        .map(AttestationApplicationId::from_der)
        .transpose()
        .context("decode caller AAID for auth-signing policy")?;
    let packages: Vec<String> = aaid
        .as_ref()
        .into_iter()
        .flat_map(|id| id.package_info_records.iter())
        .map(|record| std::str::from_utf8(record.package_name.as_bytes()).map(str::to_owned))
        .collect::<Result<_, _>>()
        .context("decode caller package names")?;
    if !config.apps.is_empty() && packages.is_empty() {
        return Err(anyhow!(
            "caller AAID missing for auth-signing app exceptions"
        ));
    }
    Ok(packages)
}

fn decide_for_caller(
    config: &Config,
    alias: Option<&str>,
    params: &[KeyParam],
    caller_packages: &[String],
    caller_process: Option<&str>,
) -> Result<(Mode, bool, bool)> {
    let packages = resolve_caller_packages(config, params, caller_packages)?;
    let mode = config.mode_for_packages(packages.iter().map(String::as_str));
    let decision = auth_signing::authorize_on_a_for_caller(
        mode,
        alias,
        params,
        packages.iter().map(String::as_str),
        caller_process,
    );
    let probe_process_fallback = mode == Mode::Auto
        && auth_signing::eligible(params)
        && !auth_signing::known_probe(alias, params)
        && auth_signing::is_gms_probe_process_caller(
            packages.iter().map(String::as_str),
            caller_process,
        );
    Ok((mode, decision, probe_process_fallback))
}

#[cfg(test)]
fn mode_for_caller(
    config: &Config,
    params: &[KeyParam],
    caller_packages: &[String],
) -> Result<Mode> {
    let packages = resolve_caller_packages(config, params, caller_packages)?;
    Ok(config.mode_for_packages(packages.iter().map(String::as_str)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plat::aaid::PackageInfoRecord;
    use der::{
        asn1::{OctetString, SetOfVec},
        Encode,
    };

    #[test]
    fn forwarded_packages_match_overrides_even_when_absent_from_aaid() {
        let app = "com.example.app";
        let mut config = Config::default();
        for (encoded_package, caller_packages) in [
            // A scoped system app is identified by the injector, not the synthetic AAID.
            ("AndroidSystem", vec![app.to_owned()]),
            // A regular shared UID can have more packages than its AAID can encode.
            (
                "com.example.sibling",
                vec!["com.example.sibling".to_owned(), app.to_owned()],
            ),
        ] {
            let aaid = AttestationApplicationId {
                package_info_records: SetOfVec::from_iter([PackageInfoRecord {
                    package_name: OctetString::new(encoded_package.as_bytes()).unwrap(),
                    version: 1,
                }])
                .unwrap(),
                signature_digests: SetOfVec::new(),
            };
            let params = [KeyParam::AttestationApplicationId(aaid.to_der().unwrap())];
            for mode in [Mode::Compatibility, Mode::Preserve] {
                config.apps.insert(app.to_owned(), mode);
                assert_eq!(
                    mode_for_caller(&config, &params, &caller_packages).unwrap(),
                    mode
                );
                assert_eq!(mode_for_caller(&config, &params, &[]).unwrap(), Mode::Auto);
            }
        }
    }

    #[test]
    fn droidguard_process_falls_back_to_preserve_while_main_gms_and_banks_stay_compatible() {
        use kmr_wire::keymint::{Algorithm, Digest, EcCurve, KeyPurpose};

        let make_params = |aaid_pkg: &str| {
            let aaid = AttestationApplicationId {
                package_info_records: SetOfVec::from_iter([PackageInfoRecord {
                    package_name: OctetString::new(aaid_pkg.as_bytes()).unwrap(),
                    version: 1,
                }])
                .unwrap(),
                signature_digests: SetOfVec::new(),
            };
            vec![
                KeyParam::Purpose(KeyPurpose::Sign),
                KeyParam::Algorithm(Algorithm::Ec),
                KeyParam::EcCurve(EcCurve::P256),
                KeyParam::Digest(Digest::Sha256),
                KeyParam::UserSecureId(42),
                KeyParam::UserAuthType(2),
                KeyParam::AuthTimeout(3600),
                KeyParam::AttestationChallenge(vec![5; 16]),
                KeyParam::AttestationApplicationId(aaid.to_der().unwrap()),
            ]
        };

        let config = Config::default();

        // Dedicated DroidGuard sandbox process triggers fallback even when alias & params change.
        let params = make_params("AndroidSystem");
        let (mode, decision, fallback) = decide_for_caller(
            &config,
            Some("future-changed-dg-alias"),
            &params,
            &["com.google.android.gms".to_owned()],
            Some("com.google.android.gms.unstable"),
        )
        .unwrap();
        assert_eq!(mode, Mode::Auto);
        assert!(!decision);
        assert!(fallback);

        // AAID fallback also works when caller_packages is empty.
        let gms_aaid_params = make_params("com.google.android.gms");
        let (mode, decision, fallback) = decide_for_caller(
            &config,
            Some("future-changed-dg-alias"),
            &gms_aaid_params,
            &[],
            Some("com.google.android.gms.unstable"),
        )
        .unwrap();
        assert_eq!(mode, Mode::Auto);
        assert!(!decision);
        assert!(fallback);

        // Main GMS FIDO2/Passkey process keeps payment compatibility in Auto mode.
        let (mode, decision, fallback) = decide_for_caller(
            &config,
            Some("GooglePaymentsUserAuthKey"),
            &gms_aaid_params,
            &["com.google.android.gms".to_owned()],
            Some("com.google.android.gms"),
        )
        .unwrap();
        assert_eq!(mode, Mode::Auto);
        assert!(decision);
        assert!(!fallback);

        // GPay biometric payment keys keep payment compatibility in Auto mode.
        let gpay_params = make_params("com.google.android.apps.nbu.paisa.user");
        let (mode, decision, fallback) = decide_for_caller(
            &config,
            Some("upi-biometric-key"),
            &gpay_params,
            &["com.google.android.apps.nbu.paisa.user".to_owned()],
            Some("com.google.android.apps.nbu.paisa.user"),
        )
        .unwrap();
        assert_eq!(mode, Mode::Auto);
        assert!(decision);
        assert!(!fallback);

        // Explicit Compatibility override still overrides the DroidGuard process fallback.
        let mut compat_config = Config::default();
        compat_config
            .apps
            .insert("com.google.android.gms".to_owned(), Mode::Compatibility);
        let (mode, decision, fallback) = decide_for_caller(
            &compat_config,
            Some("future-changed-dg-alias"),
            &params,
            &["com.google.android.gms".to_owned()],
            Some("com.google.android.gms.unstable"),
        )
        .unwrap();
        assert_eq!(mode, Mode::Compatibility);
        assert!(decision);
        assert!(!fallback);

        // Ordinary third-party payment apps keep payment compatibility in Auto mode.
        let bank_params = make_params("net.one97.paytm");
        let (mode, decision, fallback) = decide_for_caller(
            &config,
            Some("upi-biometric-key"),
            &bank_params,
            &["net.one97.paytm".to_owned()],
            Some("net.one97.paytm"),
        )
        .unwrap();
        assert_eq!(mode, Mode::Auto);
        assert!(decision);
        assert!(!fallback);
    }
}
