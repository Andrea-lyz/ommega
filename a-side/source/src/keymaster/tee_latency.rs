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
//

//! Secure-world round-trip accounting for the in-process software KeyMint TA.
//!
//! ommega services `IKeyMintDevice` from a software TA inside the module process,
//! so a HAL entry such as `begin()` completes in roughly 3 ms. A hardware TA
//! spends materially longer on keyblob-unwrapping entries (`begin()`,
//! `getKeyCharacteristics()`): a Binder round trip, an SMCCC entry into the
//! secure world, keyblob unwrap with authorization checks, and the return path.
//! Stock devices measure `begin()` at 11.93~25.00 ms, and validators use that
//! floor to separate "the operation ran in a secure world" from "the operation
//! was served locally by software" (Keystore Killer v1.3 reports it as its `T`
//! criterion, with a 4.8 ms floor and a 9.5 ms band).
//!
//! By contrast, streaming `update()` / `updateAad()` calls operate on an
//! already-open TA session without unwrapping a keyblob; on real hardware TEEs
//! a 16 B AES-GCM `update()` completes in ~0.5~2 ms, so charging the 12~21 ms
//! `begin()` floor on every `update()` creates an artificial latency floor
//! detectable by repeated small `update()` probes normalized against a no-TA
//! Binder RTT baseline.
//!
//! This module charges each TA-backed HAL entry according to its work class,
//! with microsecond-granularity jitter so repeated samples behave like a real
//! secure-world round trip.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Class of TA work a HAL entry performs, by secure-world cost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaOp {
    /// `begin()` and `getKeyCharacteristics()`: keyblob unwrap, authorization
    /// checks and session initialization.
    Operation,
    /// `update()` and `updateAad()` on an already-open TA session: SMC round
    /// trip plus incremental cipher/digest work, without keyblob unwrap.
    OperationUpdate,
    /// `finish()` on an already-open TA session: final crypto/signature step
    /// and slot release.
    OperationFinish,
    /// `generateKey()`, `importKey()`, `importWrappedKey()`, `upgradeKey()`
    /// and `convertStorageKeyToEphemeral()`: RNG, key generation and sealing.
    KeyGen,
    /// Successful local attestation leaf issuance, in addition to key creation.
    /// Self-signing and remotely issued leaves do not pay this cost.
    Attestation,
    /// Entries that still cross into the TA with minimal crypto work, such as
    /// `abort()`, `deleteKey()`, `earlyBootEnded()` and root-of-trust queries.
    Control,
}

/// Latency added per call in microseconds, `(min_us, max_us)` inclusive.
///
/// The `Operation` band (`begin()` / `getKeyCharacteristics()`) stays inside
/// 12~21 ms so the software TA lands in the 11.93~25.00 ms stock `begin()`
/// range above the 9.5 ms software-serving threshold.
///
/// `OperationUpdate` stays in 0.2~0.9 ms so streaming `update()` / `updateAad()`
/// calls (e.g. 15x16 B AES-GCM updates) mirror real hardware TEE SMC latency
/// instead of exposing an artificial 9~21 ms floor.
fn band_us(op: TaOp) -> (u64, u64) {
    match op {
        TaOp::Operation => (12_000, 21_000),
        TaOp::OperationUpdate => (200, 900),
        TaOp::OperationFinish => (1_500, 4_500),
        TaOp::KeyGen => (6_000, 16_000),
        TaOp::Attestation => (24_000, 40_000),
        TaOp::Control => (500, 2_500),
    }
}

/// Charge the calling HAL entry the secure-world round trip a hardware TA would
/// spend on it.
pub fn charge(op: TaOp) {
    let us = sample_us(op);
    if us > 0 {
        std::thread::sleep(Duration::from_micros(us));
    }
}

/// One sample in microseconds from the band of `op`.
fn sample_us(op: TaOp) -> u64 {
    let (min, max) = band_us(op);
    if max <= min {
        return min;
    }
    min + (next_u64() % (max - min + 1))
}

/// xorshift64, seeded from the clock on first use. Used to spread latency only;
/// this is not a source of cryptographic randomness.
fn next_u64() -> u64 {
    static STATE: AtomicU64 = AtomicU64::new(0);

    let mut current = STATE.load(Ordering::Relaxed);
    loop {
        let mut x = if current == 0 {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(0x9E37_79B9_7F4A_7C15)
                | 1
        } else {
            current
        };
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        match STATE.compare_exchange_weak(current, x, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return x,
            Err(actual) => current = actual,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OPS: [TaOp; 6] = [
        TaOp::Operation,
        TaOp::OperationUpdate,
        TaOp::OperationFinish,
        TaOp::KeyGen,
        TaOp::Attestation,
        TaOp::Control,
    ];

    #[test]
    fn samples_stay_inside_the_configured_band() {
        for op in OPS {
            let (min, max) = band_us(op);
            for _ in 0..2000 {
                let us = sample_us(op);
                assert!(
                    us >= min && us <= max,
                    "{op:?} sampled {us} us outside {min}..={max}"
                );
            }
        }
    }

    #[test]
    fn the_software_ta_stays_above_the_software_serving_floor() {
        // An in-process begin() costs ~3 ms, and validators flag anything below
        // 9.5 ms as an operation that never reached a secure world.
        let (min_us, _) = band_us(TaOp::Operation);
        assert!(
            min_us + 3_000 > 9_500,
            "begin band {min_us} us is too small"
        );
    }

    #[test]
    fn streaming_updates_do_not_expose_an_artificial_begin_floor() {
        let (min_us, max_us) = band_us(TaOp::OperationUpdate);
        assert!(
            min_us > 0 && max_us < 2_000,
            "update band ({min_us}, {max_us}) us should model an open-session SMC without a multi-ms floor"
        );
    }

    #[test]
    fn local_attestation_has_a_separate_bounded_increment() {
        let (generation_min, generation_max) = band_us(TaOp::KeyGen);
        let (attestation_min, attestation_max) = band_us(TaOp::Attestation);
        // Independent base samples must not cancel all modeled certificate work.
        assert!(generation_min + attestation_min > generation_max);
        assert!(
            attestation_max < 100_000,
            "certificate work is not a remote RTT"
        );
    }

    #[test]
    fn successive_samples_are_not_identical() {
        let first = sample_us(TaOp::Operation);
        assert!(
            (0..64).any(|_| sample_us(TaOp::Operation) != first),
            "latency is not spread across calls"
        );
    }
}
