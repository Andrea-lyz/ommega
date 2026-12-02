//! Creation-time policy for A-authorized remote signing. No routing heuristics.

use kmr_wire::{
    keymint::{Algorithm, Digest, EcCurve, KeyParam, KeyPurpose},
    KeySizeInBits,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    #[default]
    Auto,
    Compatibility,
    Preserve,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub version: u32,
    pub default: Mode,
    #[serde(default)]
    pub apps: BTreeMap<String, Mode>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: 1,
            default: Mode::Auto,
            apps: BTreeMap::new(),
        }
    }
}

pub fn valid_package(package: &str) -> bool {
    package.len() <= 255
        && package.split('.').count() >= 2
        && package.split('.').all(|part| {
            !part.is_empty()
                && part.as_bytes()[0].is_ascii_alphabetic()
                && part.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
        })
}

impl Config {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.version != 1 {
            return Err("unsupported auth-signing config version");
        }
        if self.apps.len() > 4096 || self.apps.keys().any(|p| !valid_package(p)) {
            return Err("invalid auth-signing app exceptions");
        }
        Ok(())
    }

    /// A shared UID has one AAID. Explicit preserve wins a conflict, followed
    /// by auto, then compatibility; inherited packages do not cancel overrides.
    pub fn mode_for_packages<'a>(&self, packages: impl IntoIterator<Item = &'a str>) -> Mode {
        packages
            .into_iter()
            .filter_map(|p| self.apps.get(p))
            .copied()
            .max_by_key(|m| match m {
                Mode::Preserve => 2,
                Mode::Auto => 1,
                Mode::Compatibility => 0,
            })
            .unwrap_or(self.default)
    }
}

/// This policy only supports HAT-bound asymmetric signing keys. Other purposes
/// and trusted-presence/confirmation requirements retain their existing path.
pub fn eligible(params: &[KeyParam]) -> bool {
    params.iter().any(|p| matches!(p, KeyParam::Purpose(KeyPurpose::Sign)))
        && params.iter().any(|p| matches!(p, KeyParam::Algorithm(Algorithm::Ec | Algorithm::Rsa)))
        && params.iter().any(|p| matches!(p, KeyParam::UserSecureId(_)))
        && params.iter().any(|p| matches!(p, KeyParam::UserAuthType(value) if *value != 0))
        && !params.iter().any(|p| matches!(p, KeyParam::Purpose(purpose) if !matches!(purpose, KeyPurpose::Sign | KeyPurpose::Verify)))
        && !params.iter().any(|p| matches!(p, KeyParam::NoAuthRequired | KeyParam::TrustedUserPresenceRequired | KeyParam::TrustedConfirmationRequired | KeyParam::AllowWhileOnBody))
}

fn trust_attestor_probe(alias: &str, params: &[KeyParam]) -> bool {
    let Some(uuid) = alias.strip_prefix("TrustAttestor_silent_auth_") else {
        return false;
    };
    let bytes = uuid.as_bytes();
    let uuid_v4 = bytes.len() == 36
        && bytes.iter().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                *byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
        && bytes[14] == b'4'
        && matches!(bytes[19], b'8' | b'9' | b'a' | b'b' | b'A' | b'B');

    uuid_v4
        && eligible(params)
        && params.contains(&KeyParam::Algorithm(Algorithm::Ec))
        && params.contains(&KeyParam::EcCurve(EcCurve::P256))
        && params.contains(&KeyParam::Purpose(KeyPurpose::Verify))
        && params.contains(&KeyParam::Digest(Digest::Sha256))
        && params.contains(&KeyParam::UserAuthType(3))
        && params
            .iter()
            .any(|p| matches!(p, KeyParam::AttestationChallenge(value) if value.len() == 32))
        && !params
            .iter()
            .any(|p| matches!(p, KeyParam::AuthTimeout(value) if *value != 0))
        && !params
            .iter()
            .any(|p| matches!(p, KeyParam::Digest(value) if *value != Digest::Sha256))
        && !params.contains(&KeyParam::UnlockedDeviceRequired)
}

fn is_canonical_i64(value: &str) -> bool {
    let digits = value.strip_prefix('-').unwrap_or(value);
    if digits.is_empty()
        || !digits.bytes().all(|byte| byte.is_ascii_digit())
        || (digits.len() > 1 && digits.starts_with('0'))
        || value == "-0"
    {
        return false;
    }
    value.parse::<i64>().is_ok()
}

/// Recognize DroidGuard's paired attestation probe key (`unstable.<hex>.B<i64>`),
/// generated alongside an unauthenticated `.A<i64>` sibling and checked only via
/// `begin()` + certificate inspection. Splitting `.B` onto A's local keybox would
/// mismatch `.A`'s B-side hardware certificate chain.
fn droidguard_attestation_probe(alias: &str, params: &[KeyParam]) -> bool {
    let Some(rest) = alias.strip_prefix("unstable.") else {
        return false;
    };
    let Some((hash, tag_and_id)) = rest.split_once('.') else {
        return false;
    };
    if tag_and_id.contains('.')
        || !matches!(hash.len(), 32 | 64)
        || !hash.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return false;
    }
    let Some(id) = tag_and_id.strip_prefix('B') else {
        return false;
    };
    if !is_canonical_i64(id) {
        return false;
    }

    let ec_p256 = params.contains(&KeyParam::EcCurve(EcCurve::P256))
        || (!params.iter().any(|p| matches!(p, KeyParam::EcCurve(_)))
            && params.contains(&KeyParam::KeySize(KeySizeInBits(256))));

    eligible(params)
        && params.contains(&KeyParam::Algorithm(Algorithm::Ec))
        && ec_p256
        && params.contains(&KeyParam::Digest(Digest::Sha512))
        && params
            .iter()
            .any(|p| matches!(p, KeyParam::UserAuthType(value) if matches!(*value, 1..=3)))
        && params
            .iter()
            .any(|p| matches!(p, KeyParam::AuthTimeout(value) if *value > 0))
        && params
            .iter()
            .any(|p| matches!(p, KeyParam::AttestationChallenge(value) if !value.is_empty()))
}

/// Recognize known authentication probes by their full creation contracts.
/// An alias alone, a random challenge or an auth type is never sufficient.
pub fn known_probe(alias: Option<&str>, params: &[KeyParam]) -> bool {
    let Some(alias) = alias else {
        return false;
    };
    trust_attestor_probe(alias, params) || droidguard_attestation_probe(alias, params)
}

/// Dedicated DroidGuard sandbox process whose attested auth-bound keys must stay
/// on B's hardware chain under `Mode::Auto` even if DroidGuard changes its alias
/// or parameter contract across updates or devices.
///
/// Main `com.google.android.gms` / `.ui` / `.persistent` processes and GPay /
/// Wallet packages are intentionally excluded because they host real user
/// fingerprint signing (FIDO2, Passkeys, `GooglePaymentsUserAuthKey`, UPI
/// biometrics) that must stay on A's local payment-compatibility path so
/// `finish()` does not fail with `KEY_USER_NOT_AUTHENTICATED (-26)`.
pub const AUTO_PRESERVE_PROBE_PROCESSES: &[&str] = &["com.google.android.gms.unstable"];

pub fn is_auto_preserve_probe_process(process: Option<&str>) -> bool {
    let Some(process) = process else {
        return false;
    };
    AUTO_PRESERVE_PROBE_PROCESSES.contains(&process)
        || process.starts_with("com.google.android.gms.unstable:")
}

pub fn is_gms_probe_process_caller<'a>(
    packages: impl IntoIterator<Item = &'a str>,
    caller_process: Option<&str>,
) -> bool {
    if !is_auto_preserve_probe_process(caller_process) {
        return false;
    }
    let mut iter = packages.into_iter().peekable();
    if iter.peek().is_none() {
        return true;
    }
    iter.any(|pkg| pkg == "com.google.android.gms")
}

/// Auto uses payment compatibility except for a recognized probe or a dedicated
/// GMS DroidGuard probe process. Explicit Compatibility/Preserve modes always win.
/// The choice changes only this new key's authorization placement, never caller routing.
pub fn authorize_on_a_for_caller<'a>(
    mode: Mode,
    alias: Option<&str>,
    params: &[KeyParam],
    packages: impl IntoIterator<Item = &'a str>,
    caller_process: Option<&str>,
) -> bool {
    eligible(params)
        && match mode {
            Mode::Auto => {
                !known_probe(alias, params)
                    && !is_gms_probe_process_caller(packages, caller_process)
            }
            Mode::Compatibility => true,
            Mode::Preserve => false,
        }
}

/// Auto uses payment compatibility except for a recognized probe. The choice
/// changes only this new key's authorization placement, never caller routing.
pub fn authorize_on_a(mode: Mode, alias: Option<&str>, params: &[KeyParam]) -> bool {
    authorize_on_a_for_caller(mode, alias, params, std::iter::empty(), None)
}

#[cfg(test)]
mod tests {
    use super::*;
    const ALIAS: &str = "TrustAttestor_silent_auth_14c21f61-4c15-4e09-92d7-3a33d665458c";

    fn probe() -> Vec<KeyParam> {
        vec![
            KeyParam::Purpose(KeyPurpose::Sign),
            KeyParam::Purpose(KeyPurpose::Verify),
            KeyParam::Algorithm(Algorithm::Ec),
            KeyParam::EcCurve(EcCurve::P256),
            KeyParam::Digest(Digest::Sha256),
            KeyParam::UserSecureId(42),
            KeyParam::UserAuthType(3),
            KeyParam::AttestationChallenge(vec![7; 32]),
        ]
    }

    #[test]
    fn auto_defaults_to_payment_compatibility_and_respects_explicit_modes() {
        for alias in [
            None,
            Some("ommega-auth-repro"),
            Some("payment"),
            Some("arbitrary-auth-key"),
            Some("TrustAttestor_silent_auth_bad"),
            Some("TrustAttestor_silent_other_14c21f61-4c15-4e09-92d7-3a33d665458c"),
        ] {
            let params = probe();
            assert!(authorize_on_a(Mode::Auto, alias, &params));
            assert!(authorize_on_a(Mode::Compatibility, alias, &params));
            assert!(!authorize_on_a(Mode::Preserve, alias, &params));
        }
        let params = probe();
        assert!(known_probe(Some(ALIAS), &params));
        assert!(!authorize_on_a(Mode::Auto, Some(ALIAS), &params));
        assert!(authorize_on_a(Mode::Compatibility, Some(ALIAS), &params));
        assert!(!authorize_on_a(Mode::Preserve, Some(ALIAS), &params));
    }

    #[test]
    fn a_probe_name_without_the_full_probe_contract_stays_compatible() {
        let mutations = [
            (KeyParam::AuthTimeout(30), None),
            (KeyParam::UnlockedDeviceRequired, None),
            (KeyParam::UserAuthType(2), Some(KeyParam::UserAuthType(3))),
            (
                KeyParam::AttestationChallenge(vec![7; 16]),
                Some(KeyParam::AttestationChallenge(vec![7; 32])),
            ),
            (
                KeyParam::EcCurve(EcCurve::P384),
                Some(KeyParam::EcCurve(EcCurve::P256)),
            ),
            (
                KeyParam::Digest(Digest::Sha512),
                Some(KeyParam::Digest(Digest::Sha256)),
            ),
        ];
        for (extra, removed) in mutations {
            let mut params = probe();
            if let Some(removed) = removed {
                params.retain(|p| p != &removed);
            }
            params.push(extra);
            assert!(!known_probe(Some(ALIAS), &params));
            assert!(authorize_on_a(Mode::Auto, Some(ALIAS), &params));
        }
        for alias in [
            "TrustAttestor_silent_auth_14c21f61-4c15-1e09-92d7-3a33d665458c",
            "TrustAttestor_silent_auth_14c21f61-4c15-4e09-12d7-3a33d665458c",
            "TrustAttestor_silent_auth_14c21f61-4c15-4e09-92d7-3a33d665458c-extra",
        ] {
            assert!(!known_probe(Some(alias), &probe()));
            assert!(authorize_on_a(Mode::Auto, Some(alias), &probe()));
        }
        let mut params = probe();
        params.retain(|p| *p != KeyParam::Purpose(KeyPurpose::Verify));
        assert!(!known_probe(Some(ALIAS), &params));
    }

    #[test]
    fn unsupported_requirements_never_relax_b_authentication() {
        for extra in [
            KeyParam::Purpose(KeyPurpose::Decrypt),
            KeyParam::Purpose(KeyPurpose::AgreeKey),
            KeyParam::TrustedConfirmationRequired,
            KeyParam::TrustedUserPresenceRequired,
            KeyParam::AllowWhileOnBody,
            KeyParam::NoAuthRequired,
        ] {
            let mut params = probe();
            params.push(extra);
            for mode in [Mode::Auto, Mode::Compatibility, Mode::Preserve] {
                assert!(!authorize_on_a(mode, None, &params));
            }
        }
        let mut params = probe();
        params.retain(|p| !matches!(p, KeyParam::UserSecureId(_)));
        assert!(!eligible(&params));
    }

    #[test]
    fn exceptions_and_shared_uid_resolution_are_deterministic() {
        let mut config = Config::default();
        config
            .apps
            .insert("com.example.pay".into(), Mode::Compatibility);
        config
            .apps
            .insert("com.example.probe".into(), Mode::Preserve);
        assert_eq!(
            config.mode_for_packages(["com.example.pay", "com.example.other"]),
            Mode::Compatibility
        );
        for packages in [
            ["com.example.pay", "com.example.probe"],
            ["com.example.probe", "com.example.pay"],
        ] {
            assert_eq!(config.mode_for_packages(packages), Mode::Preserve);
        }
        config.default = Mode::Preserve;
        assert_eq!(
            config.mode_for_packages(["com.unknown.app"]),
            Mode::Preserve
        );
        assert_eq!(
            config.mode_for_packages(["com.example.pay"]),
            Mode::Compatibility
        );
        assert!(config.validate().is_ok());
        config.apps.insert("com.bad;command".into(), Mode::Auto);
        assert!(config.validate().is_err());
    }

    #[test]
    fn app_auto_override_restores_payment_compatibility_under_preserve_default() {
        let config = Config {
            default: Mode::Preserve,
            apps: BTreeMap::from([("com.ommega.authrepro".into(), Mode::Auto)]),
            ..Config::default()
        };
        let mode = config.mode_for_packages(["com.ommega.authrepro"]);
        assert!(authorize_on_a(mode, Some("ommega-auth-repro"), &probe()));
        assert!(!authorize_on_a(mode, Some(ALIAS), &probe()));
        let inherited = config.mode_for_packages(["com.other.app"]);
        assert!(!authorize_on_a(
            inherited,
            Some("ommega-auth-repro"),
            &probe()
        ));
    }

    fn droidguard_probe() -> Vec<KeyParam> {
        vec![
            KeyParam::Purpose(KeyPurpose::Sign),
            KeyParam::Algorithm(Algorithm::Ec),
            KeyParam::EcCurve(EcCurve::P256),
            KeyParam::Digest(Digest::Sha512),
            KeyParam::UserSecureId(42),
            KeyParam::UserAuthType(2),
            KeyParam::AuthTimeout(86400),
            KeyParam::AttestationChallenge(vec![9; 20]),
        ]
    }

    #[test]
    fn droidguard_paired_probe_preserves_b_in_auto_and_respects_explicit_modes() {
        let valid_aliases = [
            "unstable.c7202ece89390c490b1b94d5b71225e1.B-680835221360016288",
            "unstable.c7202ece89390c490b1b94d5b71225e1.B5016236621582027283",
            "unstable.c7202ece89390c490b1b94d5b71225e1.B0",
            "unstable.0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef.B-9223372036854775808",
        ];
        for alias in valid_aliases {
            let params = droidguard_probe();
            assert!(known_probe(Some(alias), &params), "expected probe: {alias}");
            assert!(!authorize_on_a(Mode::Auto, Some(alias), &params));
            assert!(authorize_on_a(Mode::Compatibility, Some(alias), &params));
            assert!(!authorize_on_a(Mode::Preserve, Some(alias), &params));
        }

        // Accepts KeySize(256) without EcCurve, extra Sha256 digest, Verify purpose, or auth_type 3.
        let mut alt = droidguard_probe();
        alt.retain(|p| !matches!(p, KeyParam::EcCurve(_)));
        alt.push(KeyParam::KeySize(KeySizeInBits(256)));
        alt.push(KeyParam::Digest(Digest::Sha256));
        alt.push(KeyParam::Purpose(KeyPurpose::Verify));
        alt.retain(|p| !matches!(p, KeyParam::UserAuthType(_)));
        alt.push(KeyParam::UserAuthType(3));
        assert!(known_probe(Some(valid_aliases[0]), &alt));
        assert!(!authorize_on_a(Mode::Auto, Some(valid_aliases[0]), &alt));
    }

    #[test]
    fn droidguard_probe_rejects_malformed_aliases_and_non_matching_contracts() {
        let valid_alias = "unstable.c7202ece89390c490b1b94d5b71225e1.B-680835221360016288";
        for bad_alias in [
            "unstable.c7202ece89390c490b1b94d5b71225e1.A-680835221360016288",
            "unstable.c7202ece89390c490b1b94d5b71225e1.B",
            "unstable.c7202ece89390c490b1b94d5b71225e1.B-0",
            "unstable.c7202ece89390c490b1b94d5b71225e1.B+123",
            "unstable.c7202ece89390c490b1b94d5b71225e1.B0123",
            "unstable.c7202ece89390c490b1b94d5b71225e1.B99999999999999999999",
            "unstable.c7202ece89390c490b1b94d5b71225e1.B123.extra",
            "unstable.short.B123",
            "unstable.zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz.B123",
            "stable.c7202ece89390c490b1b94d5b71225e1.B123",
        ] {
            let params = droidguard_probe();
            assert!(
                !known_probe(Some(bad_alias), &params),
                "unexpectedly matched {bad_alias}"
            );
            assert!(authorize_on_a(Mode::Auto, Some(bad_alias), &params));
        }

        // Per-operation key (no timeout / zero timeout), wrong digest, wrong curve,
        // empty challenge, or non-EC key stay on payment compatibility.
        let mutations: Vec<(Option<KeyParam>, Option<KeyParam>)> = vec![
            (None, Some(KeyParam::AuthTimeout(86400))),
            (
                Some(KeyParam::AuthTimeout(0)),
                Some(KeyParam::AuthTimeout(86400)),
            ),
            (
                Some(KeyParam::Digest(Digest::Sha256)),
                Some(KeyParam::Digest(Digest::Sha512)),
            ),
            (
                Some(KeyParam::EcCurve(EcCurve::P384)),
                Some(KeyParam::EcCurve(EcCurve::P256)),
            ),
            (
                Some(KeyParam::AttestationChallenge(vec![])),
                Some(KeyParam::AttestationChallenge(vec![9; 20])),
            ),
            (
                Some(KeyParam::UserAuthType(4)),
                Some(KeyParam::UserAuthType(2)),
            ),
            (
                Some(KeyParam::Algorithm(Algorithm::Rsa)),
                Some(KeyParam::Algorithm(Algorithm::Ec)),
            ),
        ];
        for (extra, removed) in mutations {
            let mut params = droidguard_probe();
            if let Some(removed) = removed {
                params.retain(|p| p != &removed);
            }
            if let Some(extra) = extra {
                params.push(extra);
            }
            assert!(!known_probe(Some(valid_alias), &params));
            assert!(authorize_on_a(Mode::Auto, Some(valid_alias), &params));
        }
    }

    #[test]
    fn auto_preserves_droidguard_probe_process_without_breaking_main_gms_or_gpay() {
        let generic_params = probe();
        for process in [
            "com.google.android.gms.unstable",
            "com.google.android.gms.unstable:dg",
        ] {
            assert!(
                is_auto_preserve_probe_process(Some(process)),
                "expected probe process: {process}"
            );
            assert!(
                !authorize_on_a_for_caller(
                    Mode::Auto,
                    Some("future-droidguard-key"),
                    &generic_params,
                    ["com.google.android.gms"],
                    Some(process),
                ),
                "Auto must keep {process} on B even if probe shape changes"
            );
            // Shared UID with GMS + probe process also stays on B.
            assert!(!authorize_on_a_for_caller(
                Mode::Auto,
                Some("future-droidguard-key"),
                &generic_params,
                ["com.google.android.gsf", "com.google.android.gms"],
                Some(process),
            ));
            // Explicit Compatibility override still wins.
            assert!(authorize_on_a_for_caller(
                Mode::Compatibility,
                Some("future-droidguard-key"),
                &generic_params,
                ["com.google.android.gms"],
                Some(process),
            ));
            assert!(!authorize_on_a_for_caller(
                Mode::Preserve,
                Some("future-droidguard-key"),
                &generic_params,
                ["com.google.android.gms"],
                Some(process),
            ));
            // Non-GMS packages cannot trigger the GMS probe process fallback.
            assert!(authorize_on_a_for_caller(
                Mode::Auto,
                Some("bank-biometric-key"),
                &generic_params,
                ["com.example.bank"],
                Some(process),
            ));
        }

        // Main GMS FIDO2/Passkey processes, GPay, Wallet, Play Store, and banking apps
        // must keep payment compatibility in Auto mode so biometric finish() succeeds.
        for (pkg, proc_name) in [
            ("com.google.android.gms", Some("com.google.android.gms")),
            ("com.google.android.gms", Some("com.google.android.gms.ui")),
            (
                "com.google.android.gms",
                Some("com.google.android.gms.persistent"),
            ),
            (
                "com.google.android.gms",
                Some("com.google.android.gms.unstablefake"),
            ),
            ("com.google.android.gms", None),
            (
                "com.google.android.apps.nbu.paisa.user",
                Some("com.google.android.apps.nbu.paisa.user"),
            ),
            (
                "com.google.android.apps.walletnfcrel",
                Some("com.google.android.apps.walletnfcrel"),
            ),
            ("com.android.vending", Some("com.android.vending")),
            ("net.one97.paytm", Some("net.one97.paytm")),
        ] {
            assert!(
                authorize_on_a_for_caller(
                    Mode::Auto,
                    Some("GooglePaymentsUserAuthKey"),
                    &generic_params,
                    [pkg],
                    proc_name,
                ),
                "Auto must keep {pkg} ({proc_name:?}) on payment compatibility"
            );
        }
    }

    #[test]
    fn decisions_do_not_leak_between_concurrent_requests() {
        let threads: Vec<_> = (0..16)
            .map(|i| {
                std::thread::spawn(move || {
                    let mode = if i % 2 == 0 {
                        Mode::Preserve
                    } else {
                        Mode::Compatibility
                    };
                    for _ in 0..100 {
                        assert_eq!(authorize_on_a(mode, None, &probe()), i % 2 != 0);
                    }
                })
            })
            .collect();
        for thread in threads {
            thread.join().unwrap();
        }
    }
}
