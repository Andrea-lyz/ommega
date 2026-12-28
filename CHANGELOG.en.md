# Changelog

This file records per-version notes for A / B / Server and the optional APKs from
2.0.0 onward. Full notes for earlier releases are on
[GitHub Releases](https://github.com/Andrea-lyz/ommega/releases). The last section
summarizes early fixes that still shape current behavior.

A / B / Server / B-app / StrongBoxCapabilityMask share one version number. Unless
stated otherwise, updating the module ZIPs from a release does not update the
running Server and does not install the optional APKs.

The README no longer embeds per-version notes: a release only bumps the version
and appends an entry here. See [RELEASING.md](RELEASING.md) for the steps.

## 2.5.7 — 2026-12-28

This release changes A, B and Server. B-app and StrongBoxCapabilityMask only receive the synchronized product version and behave the same. The bundled AProbe is unchanged.

- **Wrapped key import in relay mode ([#132](https://github.com/Andrea-lyz/ommega/pull/132), fixes [#130](https://github.com/Andrea-lyz/ommega/issues/130)).**
  - In relay mode, `importWrappedKey` with an attested RSA `WRAP_KEY` always failed with `-38` (detector item A10 `att_char_wrap_diff`). A now forwards the request through the new Server endpoint `/api/import_wrapped_key/` to B's KeyMint. The imported key stays on B, and A registers it only after checking the security level and the OS and patch versions. A's KeyMint lock is not held during the network wait. Local wrapping keys without attestation are handled as before.
  - Imported AES, 3DES and HMAC keys can encrypt, decrypt, sign and verify. Operations run on B through the new `/api/symmetric/` endpoint, with up to 1 MiB of data and 64 KiB of AAD each. **Limitation:** an imported AES or 3DES key without `CALLER_NONCE` can only encrypt in ECB mode; other modes return `CALLER_NONCE_PROHIBITED`. Decryption is not affected.
  - Certificates issued through the relay now include `usageCountLimit` for `setMaxUsageCount()`, which was missing before: a limit of 1 goes to `teeEnforced`, larger limits go to `softwareEnforced`.
  - When Server or B reports that it does not support the new endpoint, A falls back to the existing `/api/decrypt/` to recover the transport key and finishes the import locally. Real HAL errors never trigger the fallback. `server_keybox` mode always uses this path and only supports OAEP with a SHA-256 digest.
  - If the result of a wrapped import or symmetric operation is lost after B claimed it, Server returns an error instead of dispatching it again.
  - `relay.conf` on B accepts `OMMEGA_RELAY_WRAP_KEY_DECRYPT_FALLBACK`, off by default. When on, B adds the `DECRYPT` purpose to RSA-OAEP `WRAP_KEY` keys it generates, for older A versions that can only use `/api/decrypt/`. This changes the key purposes shown in the certificate, so most setups should leave it off.
- **A: apps that quit a few seconds after launch ([#131](https://github.com/Andrea-lyz/ommega/pull/131)).** WorldFirst (`com.worldfirst.mobile`) quit by itself whenever Ommega was enabled, even with the global scope off or the app excluded. Daemons started with `setsid` early in boot formed their own process group, which the app could notice when probing process groups. Daemons now keep the root manager's process group, and `service.sh` restarts any daemon still running from the old method.
- **A: the device property view keeps A's build time ([#133](https://github.com/Andrea-lyz/ommega/pull/133)).** In relay mode the view kept A's security patch date but replaced `ro.build.date.utc` and `Build.TIME` with B's values. The two could be almost a year apart, which detectors flag (AProbe ENV17). Both the build time and the patch date now keep A's values. They are checked before and after the Java fields are written, and a mismatch reverts all Java changes. The snapshot format and local mode are unchanged.
- **B WebUI: smoothness, back gesture and dock ([#134](https://github.com/Andrea-lyz/ommega/pull/134)).**
  - The status refresh every 10 seconds is now asynchronous. On the B device, one refresh used to freeze the interface for 0.7–1.3 s; now there are no frames over 50 ms in 22 s of idle time. Page load dropped from about 0.8 s to 0.15–0.26 s.
  - The dock no longer slides off the screen during page switches. Pages sliding in were briefly wider than the screen, so WebView enlarged the layout and pushed the dock down. Fixed in both interface styles.
  - Going back from any page returns to Overview, and going back again exits, instead of stepping through every page visited. An open sheet closes first. Opening the device properties sheet no longer raises the keyboard.
  - Background refreshes no longer flash an unknown connection state or hide a token you chose to show, and the refresh message no longer pushes the page down. Sheets now animate when closing.
  - Shared assets in the A WebUI are updated too, with no change in behavior.

Upgrade: in relay mode, update A, B and Server; wrapped key import and usage count limits need all three. Replace `relay_rs` on Server separately. The order does not matter. Until all three are updated, attested wrapping keys that declare only `WRAP_KEY` still cannot import keys through a hardware relay (physical mode). In local mode, only A needs updating. Update A with the full package and reboot. After updating the B module, reload it with the `service.sh` service-level flow described in the README; do not hard reboot B. Symmetric keys imported to B with this version cannot be used on 2.5.6 or earlier, so keep that in mind before downgrading.

Validation: CI passed for #131–#134, including Server unit tests, cpu-mask host tests and UI checks. Android unit tests for A and B are only compiled in CI, not run. For #132, the hardware behavior for `WRAP_KEY`-only imports and usage count limits was confirmed on PHB110 (Android 16) through the system `AndroidKeyStore`, and the design follows from it. **The new endpoints have not been deployed to devices or a Server for end-to-end testing.** For #131, the exit was reproduced side by side on the A test device (OnePlus 13 / `PJZ110`), and WorldFirst started and stayed running after the fix was deployed and the device rebooted. #133 only passed host tests and cross-compilation and was not rechecked on a device. For #134, refresh, startup, back gesture and dock were tested on the B device (PHB110, Android 16, WebView 134); saving the configuration and applying SPL were not exercised there, and the shared assets were not checked on an A device.

## 2.5.6 — 2026-12-23

This release only changes A (native Keystore2/KeyMint/injector and system capability masking). B, Server, B-app and StrongBoxCapabilityMask only receive the synchronized product version and behave the same. The bundled AProbe is unchanged.

- **A Keystore2 error parity, early-boot state, update latency and QTI operation slots ([#128](https://github.com/Andrea-lyz/ommega/pull/128)).**
  - Synthetic `IKeystoreOperation` `abort()` / `finish()` tombstones and `OPERATION_BUSY` replies now return AOSP `system/security/keystore2/src/operation.rs` `KeystoreOperation::with_locked_operation` `anyhow` error stacks (parcel > 24 B) instead of empty-body `EX_SERVICE_SPECIFIC(-28)` / `18` replies.
  - `normalize_source_path` maps local module filenames to AOSP `keystore2` paths (`db.rs` → `database.rs`, `keymint_device.rs` → `raw_device.rs`, `boot_key.rs` → `boot_level_keys.rs`, `global.rs` → `globals.rs`, `plat/utils.rs` → `utils.rs`, normalizing backslashes) and removes non-AOSP wording from client-reachable error messages.
  - `replay_early_boot_ended()` now runs synchronously right after `SuperKeyManager::set_up_boot_level_cache` instead of gating on `sys.boot_completed=1`, and `begin()` checks `BootloaderOnly` / `EarlyBootOnly` before parameter validation so `TAG_EARLY_BOOT_ONLY` (`0x70000131`) keys consistently fail post-boot `createOperation()` with `EARLY_BOOT_ENDED(-73)`.
  - TA latency simulation is now microsecond-granular and split by operation kind (`begin` / `getKeyCharacteristics` stay 12–21 ms, `update` / `updateAad` drop to 0.2–0.9 ms, `finish` 1.5–4.5 ms, `abort` and control ops 0.5–2.5 ms), removing the artificial multi-millisecond floor on streaming AES-GCM `update()` calls.
  - On Qualcomm QTI hosts, local TEE KeyMint defaults to 32 concurrent operation slots (StrongBox stays 4, non-QTI stays 16) without mutating the frozen remote hardware profile.
- **A StrongBox system capability masking hardening ([#129](https://github.com/Andrea-lyz/ommega/pull/129)).**
  - OEM permissions XML files under `/vendor/etc/permissions` and `/odm/etc/permissions` whose filenames contain `strongbox` now strip masked features and StrongBox-identifying comments and are hidden via standard `0,0` character-device whiteouts (OverlayFS / Magic Mount / NoMount) when empty or when every remaining `<feature>` is already declared in non-StrongBox permissions XML files; non-redundant `<feature>` entries are preserved in a neutral sibling XML (`android.hardware.hardware_keystore.features.xml`), files with non-`<feature>` elements fall back to in-place rewriting, and environments without `mknod` fall back to cleaned XML.
  - Emptied VINTF device manifest fragments under `*/etc/vintf/manifest/` are hidden via `0,0` whiteouts with StrongBox comments stripped, and in-place rewritten overlays preserve original file `atime`/`mtime` via `utimensat`.
  - Isolated StrongBox-only init `.rc` files under `/vendor/etc/init` and `/odm/etc/init` (excluding any file co-hosting TEE default or protected subsystems) are hidden via `0,0` whiteouts while `prepare` snapshots pre-mount init service definitions into `capability-prepare.json` so post-boot `hal-apply` and `status` continue to classify and stop/restore the StrongBox HAL normally.
  - When partition overlays eliminate every on-disk `android.hardware.strongbox_keystore` declaration across all partitions (including OEM `my_*`) with no unsupported or failed permissions overlays, `<unavailable-feature name="android.hardware.strongbox_keystore" />` is omitted (and `/system/etc/permissions/ommega-capability-mask.xml` is removed when `device_id_attestation` is also off), while Magisk or incomplete overlay setups keep the system XML fallback. `atomic_replace_preserving_metadata` also no longer inherits `0000` permissions when replacing a whiteout node, and `ro.strongbox.*` properties remain untouched to avoid `/dev/__properties__` trie holes.
  - `ommega-injector`'s `strongbox_unavailable_reply()` now carries a non-empty AOSP `system/security/keystore2/src/service.rs` `KeystoreService::get_security_level` error stack for `HARDWARE_TYPE_UNAVAILABLE(-68)`.

Upgrade: update A with the full package and reboot (a cold reboot is needed for updated `post-fs-data` whiteouts and permissions cleanup when Mask StrongBox is enabled). B and Server do not need updating.

Validation: On clean `origin/master` worktrees, `cargo fmt --all -- --check`, `cargo clippy --target aarch64-linux-android --workspace --all-targets -- -D warnings`, and compiling all 17 Android workspace test targets passed for both #128 and #129. On the A test device (OnePlus 13 / `PJZ110`, Android 17, KernelSU + NoMount), the new Android unit tests (`kmr_ta` 6/6, `keymint` 7/7, `ommega_inject` 8/8, `kmr_common capability_mask` 34/34, `ommega_capability_policy` 8/8 unprivileged and 8/8 root), direct `libbinder_ndk` 5-oracle checks, and post-reboot end-to-end verification passed with all 5 `/odm` whiteouts active, `hal.state="stopped"`, and zero `Property Modified` flags. Not tested on B, Magisk, or non-QTI hardware.

## 2.5.5 — 2026-12-14

This release changes A (native and WebUI) and the B WebUI. B services, Server, B-app and StrongBoxCapabilityMask only receive the synchronized product version and behave the same. The bundled AProbe is unchanged.

- **A hardening and lower daemon overhead ([#126](https://github.com/Andrea-lyz/ommega/pull/126)).**
  - For scoped callers, malformed Parcels on known `IKeystoreService`, `IKeystoreSecurityLevel` and Ommega-routed `IKeystoreOperation` transactions now block System `keystore2` and return the AOSP-equivalent Binder error (`EX_NULL_POINTER` or a raw `status_t`) instead of falling through. Delegated isolated-caller scope is evaluated before parsing and fails closed the same way; unscoped callers and unknown transaction codes still pass through.
  - The injector recognizes `isolated_*` (for example `isolated_compute_app`) and `app_zygote` domains (still gated on an isolated UID). `keymint` gains `AID_READPROC` (3009) as a supplementary group and `sepolicy.rule` lets `keystore` read `/proc` of `isolated_app_all` and `app_zygote`, so isolated grantees can be inspected under `hidepid=2,gid=3009`. When their `/proc` still cannot be read, `grant()` keeps AOSP semantics: it succeeds with no scope and logs a warning, while delegated scope stays fail-closed.
  - `generateKey` / `importKey` validate enums per algorithm, as `begin()` does since 2.5.2: out-of-domain enum integers on tags irrelevant to the declared algorithm and purpose are ignored, while malformed unions, invalid `ALGORITHM` / `PURPOSE`, and out-of-domain values on relevant tags are still rejected.
  - `daemon` backs off its steady-state poll from 2 s to 5 s once boot settles. `daemon-injector` caches the injector and injected PID, checks with shell builtins (`kill -0`, reading `/proc/$pid/comm`) instead of spawning `pidof` / `awk` / `grep` / `chmod` / `chcon` / `date`, and backs off to 10 s. `soterta.sh` adds a lightweight check every 3 s with a full converge every 30 s.
- **A / B WebUI: Simple and Liquid Glass styles ([#127](https://github.com/Andrea-lyz/ommega/pull/127)).**
  - Settings → Interface style offers the default Simple style (no WebGL, SVG refraction or backdrop blur) and Liquid Glass (WebGL2, with fallback, reduced transparency and reduced motion). Switching needs no reload and is remembered.
  - The overview status emblem, dock, search, menus, switches, settings sheets and sub-pages are unified; existing pages, forms, back navigation and focus handling are unchanged. App rows update their scope label as soon as the global scope is saved and read back.
  - Dock page switches gain a transition that uses the dock lens's spring; device reads, control mounting and URL updates wait for the motion to end. Tapping the dock no longer moves focus, settings row icons and the settings search persist across pages, and off-screen app rows no longer run loading animations. On the A test device, dropped frames per page switch fell from about 13.4 to about 7.5, and frames over 20 ms from 3.3 to 1.9.
  - While the keyboard is up, the dock stays in place behind it instead of moving with it.
  - The Clear action under Recent request failures is a capsule inside the card, and app icons are shown in color again.
  - UI assets ship offline inside each module.

Upgrade: update A with the full package and reboot. B only changes its WebUI and its services behave the same; you can skip updating B until you want the new interface. Server does not need updating.

Validation: CI passed for PRs #126 and #127 (A, B, both APKs, both Server builds and UI checks). For #126, `cargo fmt` and `clippy` (`-D warnings`) passed, the scope-blocking, delegated-scope, key-creation enum and supplementary-group unit tests ran on the A device (Android 17), and a hot update on A confirmed `keymint` groups `3003 3009`, a healthy `keystore2` injection, no AVC denials, and running daemons and `soterta-svc`. For #127, the cross-module asset checks and the editions smoke test passed, and the dock, keyboard, search, sheet return and style switching were verified on A (Android 17 / WebView 158). The WebUI was not deployed or tested on a B device.

## 2.5.3 — 2026-12-08

This release only changes A. B, Server, B-app and StrongBoxCapabilityMask only receive the synchronized product version and behave the same. The bundled AProbe is unchanged.

- **Switch `cpu-mask` mount-namespace inspection and entry to `pidfd` `setns`, eliminating `/proc/<pid>/ns/mnt` ctime drift ([#125](https://github.com/Andrea-lyz/ommega/pull/125)).**
  - Linux procfs instantiates the `/proc/<pid>/ns/mnt` symlink inode and pins its `i_ctime` in dcache on first lookup. Previously, `cpu-mask`'s root companion directly called `open`/`stat` on `/proc/<pid>/ns/mnt` during `preAppSpecialize`, `postAppSpecialize`, and `namespaceExclusiveTo()`, causing early startup mount checks (such as Duck Detector's FutileHide check) to observe a negative `/proc/self/ns/mnt` ctime delta and also prematurely stamping other processes (including idle USAP workers).
  - On Linux 5.8+, the companion worker opens its own `/proc/thread-self/ns` directory handle and enters target and peer mount namespaces via `pidfd_open` + `setns(pidfd, CLONE_NEWNS)`, reading namespace IDs through `fstatat(ownNsDir, "mnt", ..., 0)` so neither `/proc/<pid>/ns/mnt` nor `/proc/<pid>/task/<tid>/ns/mnt` is touched on target or sibling processes.
  - The companion captures `preUnshareParent` via `pidfd` before replying to `ScopeRequest` (removing both `/proc/thread-self/ns/mnt` opens from the target app process), and re-verifies the entered namespace ID after `namespaceExclusiveTo()` to close the TOCTOU window.
  - On legacy kernels without `pidfd` `setns` support (< Linux 5.8) or if `setns` fails for an individual peer process, inspection falls back to `/proc/<pid>/task/<tid>/ns/mnt` (a distinct procfs dentry/inode) without instantiating `/proc/<pid>/ns/mnt`.
  - Bumped the internal companion protocol to `MCPA`, added `ns=pidfd|task` to the `companion metadata reply` log line, and added contract assertions forbidding `/proc/%d/ns/mnt`, `/proc/%ld/ns/mnt`, and `/proc/self/ns/mnt` in `property_view.cpp`.

Upgrade: update A with the full package and reboot. B and Server do not need updating.

Validation: PR #125 CI passed for A, B, both APKs, both Server builds and UI checks. Local `cpu-mask` contract tests (3/3) and warning-free `arm64-v8a` / `x86_64` NDK builds passed, with no `/proc/%d/ns/mnt`, `/proc/%ld/ns/mnt`, or `/proc/self/ns/mnt` strings in the built binary. On-device validation passed.

## 2.5.2 — 2026-12-05

This release only changes A. B, Server, B-app and StrongBoxCapabilityMask only receive the synchronized product version and behave the same. The bundled AProbe is unchanged.

- **Algorithm-aware deferred validation for out-of-domain enum parameters in `begin()` ([#124](https://github.com/Andrea-lyz/ommega/pull/124)).**
  - Stock C++ KeyMint HALs (`system/keymaster`) validate the AIDL `KeyParameterValue` union variant during parameter translation but keep raw enum integers, checking only the tags used by the key's algorithm and operation inside `BeginOperation`. Unused tags (such as `BLOCK_MODE = 0x7FFFFFFF` on an EC `SIGN` operation) are ignored. Ommega previously ran strong `try_from` enum decoding before entering the TA, returning `UNSUPPORTED_BLOCK_MODE (-7)` early and exposing a decoding-strictness fingerprint.
  - Added `UnrecognizedBeginTag` (`BlockMode`, `Padding`, `Digest`, `RsaOaepMgfDigest`) and `KeyMintTa::begin_with_unrecognized` (keeping `BeginRequest` CBOR/CDDL wire compatibility unchanged) so out-of-domain enum values are evaluated after decrypting the keyblob:
    - **EC**: `SIGN` ignores out-of-domain `BlockMode`, `Padding`, and `RsaOaepMgfDigest`, and still rejects out-of-domain `Digest` (`-12`); `AGREE_KEY` and `ATTEST_KEY` also ignore out-of-domain `Digest`.
    - **ML-DSA**: `SIGN` rejects only out-of-domain `Digest`; other purposes ignore all four.
    - **RSA**: ignores out-of-domain `BlockMode`; rejects out-of-domain `Padding` (`-10`); rejects out-of-domain `Digest` (`-12`) only for `SIGN` or `OAEP`, and out-of-domain `RsaOaepMgfDigest` (`-94`) only for `OAEP`.
    - **AES / 3DES**: continues to reject out-of-domain `BlockMode` (`-7`) and `Padding` (`-10`), and returns `INVALID_TAG` (`-40`) for out-of-domain `Digest` / `RsaOaepMgfDigest` consistent with existing tag rejection.
    - **HMAC**: continues to reject out-of-domain `Digest` (`-12`), and returns `INVALID_TAG` (`-40`) for out-of-domain `BlockMode` / `Padding` / `RsaOaepMgfDigest`.
  - `begin_key_parameters_to_km` keeps strict AIDL union-variant rejection (for example, `Tag::BLOCK_MODE` with `Integer` still fails), skips out-of-domain or out-of-profile values for tags never consumed by `begin()` (`PURPOSE`, `ALGORITHM`, `EC_CURVE`, `ML_DSA_VARIANT`, `ORIGIN`), and defers out-of-domain operation enums to the TA. `upgradeKey` uses the same converter so `KEY_REQUIRES_UPGRADE` retries during `createOperation` are not blocked by forwarded `operation_parameters`. `generateKey`, `importKey`, `importWrappedKey`, and `setAdditionalAttestationInfo` keep their existing strict validation.
  - Added unit tests covering the TA algorithm/purpose matrix, `KeyMintWrapper` EC/AES end-to-end behavior, and `ommega-injector` parcel preservation of out-of-domain `BlockMode(i32::MAX)` in `createOperation`.

Upgrade: update A with the full package and reboot. B and Server do not need updating.

Validation: PR #124 CI passed for A, B, both APKs, both Server builds and UI checks. On-device Android unit tests on OnePlus PJZ110 passed (`kmr_ta` 125/125, `keymint` targeted 30/30, `ommega_inject` targeted 2/2). Release hot-update validation on OnePlus PJZ110 confirmed `CustomMyKeymint Detector` reports `CustomMyKeymint not detected`, with `injector.log` and `keymint.log` showing both `SecurityLevel(1)` `CreateOperation` calls (gate and `BLOCK_MODE = 0x7FFFFFFF` vector) routed through Ommega and succeeding cleanly.

## 2.5.1 — 2026-12-03

This release mainly changes A. B's module only picks up the shared WebUI assets and behaves the same. Server, B-app and StrongBoxCapabilityMask only receive the synchronized product version. The bundled AProbe is unchanged.

- **DroidGuard auth-signing in Auto mode ([#122](https://github.com/Andrea-lyz/ommega/pull/122), [#123](https://github.com/Andrea-lyz/ommega/pull/123)).**
  - Auto mode recognized only the TrustAttestor probe, so every other auth-bound key stayed on A's local payment-compatibility path. DroidGuard's integrity keys were in that set: it generates a pair, `.A` (no auth) and `.B` (auth), and only compares whether the two certificate chains pair up. Splitting `.B` onto A's local keybox left the pair unmatched.
  - The paired `.B` probe is now recognized by its full contract — alias `unstable.<32-or-64-hex>.B<i64>`, EC P-256 (or `KeySize 256`), SHA-512, auth type 1..=3, positive `AUTH_TIMEOUT`, non-empty `AttestationChallenge`, plus the general eligibility rules — and keeps B's real hardware chain. A `.A` alias, a non-canonical `i64` (leading zero, `-0`, `+`, overflow), a short or non-hex hash, or an extra alias segment does not match.
  - As a defensive fallback, calls from GMS's DroidGuard sandbox process `com.google.android.gms.unstable` (and its `:suffix` forms) stay on B even if DroidGuard changes the alias or parameters. The fallback requires caller package `com.google.android.gms` and also applies when the injector reports no package list.
  - Payment compatibility is unchanged: main GMS processes, `.ui`, `.persistent`, Google Pay, Google Wallet, Play Store and banking apps keep their fingerprint keys on A, so FIDO2, Passkey and UPI `finish()` keeps working. Explicit Compatibility and Preserve still override Auto.
  - The injector resolves the caller's literal `/proc/<pid>/cmdline` `argv[0]` while the synchronous Binder call is live and passes it as a new trusted `callerProcess` argument of `ISecurityLevel.generateKey`; the A side falls back to AAID package names when the injector sends none. Key creation now logs `probe_process_fallback=`.
- **The issuer keybox degrades automatically while Mask StrongBox is on ([#122](https://github.com/Andrea-lyz/ommega/pull/122)).**
  - New `strongbox_mask_enabled()` treats masking as on when either this boot's mounted permissions XML or the saved configuration says so, so neither reboot transition window is missed.
  - With masking on, the TA rewrites `source=strongbox` to TEE at runtime and logs `event=auth_signing chain_override=tee reason=strongbox_masked`.
  - The WebUI greys out the StrongBox slot in both keybox pickers and labels it "Mask StrongBox enabled", showing TEE as the selection. A saved `source=strongbox` is rewritten to `tee` (temp file, `chown keystore`, `600`, rename), and toggling the mask re-syncs immediately without reopening the WebUI.
  - `a-side/source/docs/AUTH-SIGNING-POLICY.md` now documents the probe contracts, the process fallback and the degradation rule.
- **Injector: an untracked `BC_ACQUIRE_DONE` no longer leaks completion entries ([#121](https://github.com/Andrea-lyz/ommega/pull/121)).**
  - Write-buffer parsing registered a completion entry for every `BC_ACQUIRE_DONE`. An acquire that was not tracked still registered one, and because that record carried no acquire target it was queued as a transaction completion.
  - The next real `BR_TRANSACTION_COMPLETE` then consumed the phantom record, leaving the genuine entry queued, so the sync-transaction "expects reply" state drifted from the actual completions.
  - Completion commands are now typed (`WriteCompletionKind::{AcquireDone, Transaction}`): only an acquire that is waiting for publication confirmation registers, and an untracked one registers nothing.
  - A new end-to-end test covers a tracked, consumed `BC_ACQUIRE_DONE` followed by a synchronous `BC_TRANSACTION`: the acquire must commit and the completion queue must hold exactly one entry that moves the sync transaction to `AwaitingReply`. A Drop guard restores the ioctl hook, the publication state and the fd lifecycle, so a failing assertion cannot leak into later tests.

Upgrade: update A with the full package and reboot. On devices with Mask StrongBox enabled the issuer keybox shows as the TEE slot; existing keys are untouched and only newly created locally signed certificates are affected. B and Server do not need updating.

Validation: CI is green for A, B, both APKs, both Server builds, the UI checks and the release job. New unit tests cover the DroidGuard alias and parameter contract, the process fallback, main GMS / GPay / Wallet / Play Store / banking apps staying on payment compatibility, both masking sources for the keybox decision, and suppression of untracked acquire completions. Still to be accepted on a device: DroidGuard's end-to-end integrity check, which needs a real Google services environment, and the WebUI degradation path while masking is active.

## 2.5.0 — 2026-11-29

This release mainly changes A. B's module only picks up the shared WebUI assets and behaves the same. Server, B-app and StrongBoxCapabilityMask only receive the synchronized product version. The bundled AProbe is unchanged.

- **Auth-state and availability fixes so apps no longer get logged out or lose fingerprint keys.**
  - When Ommega is unavailable, scoped apps get `SYSTEM_ERROR` instead of silently falling through to the system keystore.
  - System calls are no longer intercepted or rewritten when the mirror cannot be confirmed. The lock-state event queue grows from 64 to 1024 entries.
  - After keymint restarts on its own, the injector replays each user's lock state and unlock-derived secret, and the request that triggers the reconnect waits up to 2 s for that replay. Fingerprint keys therefore keep working without re-entering the lock-screen credential.
  - The `IKeystoreAuthorization` transaction-code mismatch on Android 16 QPR1+ is fixed.
  - The Boot patch level no longer triggers a "future version" rejection: it is sealed from B in relay mode and from A in local mode. Switching modes no longer turns existing key blobs into `INVALID_KEY_BLOB`.
  - Waiting for B's profile no longer holds the lifecycle lock. The profile is saved to `data/remote-profile.json`, so keymint can start while B is offline.
  - On a root-of-trust mismatch the old database is archived to `data/rot-backup/` instead of being deleted.
  - SOTER no longer allows signing when it fails to read the fingerprint counter.
  - In the WebUI, the debug-log switch, Clear logs and the rotation size no longer restart any service (previously they killed the system keystore2).
- **SOTER private keys are encrypted at rest.**
  - The `state.json` ledger and imported identity key files are sealed with AES-256-GCM, using a key derived from `root_kek_seed` in `config.toml`, instead of being stored as plaintext PEM.
  - Existing files are rewritten as ciphertext on first load.
  - If the seed is unavailable or does not match the ciphertext, the SOTER daemon refuses to start rather than falling back to plaintext.
- **Mask StrongBox now also covers VINTF and the HAL ([#116](https://github.com/Andrea-lyz/ommega/pull/116)).**
  - When enabled, the next boot generates overlays of the `/vendor` and `/odm` device manifests that drop only the `strongbox` instances, and prunes the StrongBox feature from OEM permissions XMLs. `ro.strongbox.*` properties are left untouched.
  - A new experimental sub-option, "Also stop StrongBox HAL", is off by default. When enabled, the HAL is stopped only after the first unlock of the boot and only once every fail-closed isolation check passes. Before a keystore2 restart the HAL is restored and its re-registration verified.
  - Known side effect: rkpd's daily RKP pool refill stops working; on-demand attestation still works.
- **Per-app device-property view in local mode ([#115](https://github.com/Andrea-lyz/ommega/pull/115), [#117](https://github.com/Andrea-lyz/ommega/pull/117)).**
  - Local mode extracts the manufacturer from the RKP extension of the keybox certificates, preferring `keybox-strongbox.xml` and falling back to `keybox.xml`. Selected apps see a matching `ro.product.manufacturer` and `Build.MANUFACTURER`.
  - This manufacturer is not used as a KeyMint attestation ID: an explicit request for a different manufacturer returns `CANNOT_ATTEST_IDS`.
  - The WebUI shows separate cards for relay and local mode, including a new "Device properties" card for local mode.
  - Moving or deleting a keybox now reloads and republishes the manufacturer immediately.
- **The cpu-mask property view is harder to detect ([#118](https://github.com/Andrea-lyz/ommega/pull/118), [#119](https://github.com/Andrea-lyz/ommega/pull/119)).**
  - The recursive `MS_PRIVATE` on `/dev` is replaced by a non-recursive `MS_SLAVE` on only the mounts that hold property files, so mount group IDs no longer jump.
  - Readable partition `build.prop` files are rewritten along with the property view, which fixes the OhmyProbe ENV19 "property rewritten" hit. If this projection fails, only the projection is dropped and the property view keeps working.
  - Temporary snapshot names no longer carry a module-specific name.
- **Other A-side fixes.**
  - Key blobs upgraded in local mode are still registered, so switching back to relay no longer deletes B sessions that are still in use.
  - `ommega-remote-gc` no longer spins.
  - If B's profile conflicts with the frozen identity, keymint exits and the daemon restarts it.
  - Keybox import no longer races with keymint reading an unreadable temporary file.
  - Hot updates no longer inject the injector twice, and the daemon scripts' `pkill` matches only the process itself.
  - When an A-side refresh is incomplete, the WebUI shows the specific reason B's connection status could not be read.
- **A-side WebUI redesign ([#112](https://github.com/Andrea-lyz/ommega/pull/112), [#113](https://github.com/Andrea-lyz/ommega/pull/113), [#120](https://github.com/Andrea-lyz/ommega/pull/120)).**
  - Commands run through async `ksu.spawn`, so the UI no longer stalls: switching back to Overview drops from about 608 ms to about 140 ms.
  - Liquid-glass dock, cards and dialogs.
  - Redesigned switches; an upright green/white status emblem; separate icons for Overview and Apps.
  - The "Recent request errors" card can be cleared, and a bug that kept it from showing is fixed.
  - Pages no longer stretch-deform on overscroll.
  - The Boot Hash and Boot Key fields have a fixed size.
- **Positive key ID compatibility is deprecated.** Its switch no longer appears in the WebUI settings. The code is kept and an existing `target-compat.toml` still applies, but it can only be changed by editing that file.

Upgrade: update A with the full package and reboot. The Mask StrongBox VINTF overlays and the HAL sub-option take effect on the next boot.

The SOTER key migration is one-way:
- after upgrading, do not downgrade to 2.4.6 or earlier, because older versions cannot read the sealed keys;
- keep `root_kek_seed` in `config.toml`, because the SOTER identities cannot be recovered without it.

Behavior change: when Ommega is unavailable, scoped apps' keystore calls now fail outright instead of falling back to the system keystore. B and Server do not need updating.

Validation:
- CI is green.
- Verified on A (PJZ110):
  - the WebUI redesign;
  - fingerprint use without re-entering the credential after a keymint-only restart;
  - the StrongBox HAL stop and restore (on a build before it became a sub-option).
- No on-device validation is recorded yet for:
  - the SOTER key migration;
  - the rest of the auth-state fixes;
  - the local device-property view;
  - the cpu-mask mount and `build.prop` changes;
  - the HAL stop after it became an opt-in sub-option.

## 2.4.6 — 2026-11-22

This release changes B and Server. A, B-app and StrongBoxCapabilityMask only receive the synchronized product version. The bundled AProbe is unchanged.

- **Relay tasks are time-bounded and expired work no longer enters the TEE ([#111](https://github.com/Andrea-lyz/ommega/pull/111)).** In physical mode, `attest`, `profile`, `decrypt` and `agree` wait at most 25 s (or `RELAY_WAIT_RESULT_TIMEOUT` if lower). After 20 s a task is no longer dispatched to B; after 22.5 s B refuses to start it and reports `task expired on B before execution` without calling the HAL. Previously every task type except `attest` could still be executed by B for up to 300 s after A had given up, and a reclaimed `decrypt` was dispatched again. A lost `attest` assignment is no longer replayed (a replay would replace the key at that alias), and its late result is rejected. `sign` / `delete` are unchanged.
- **Result uploads on B no longer block the TEE.** Uploads and their retries run on a separate thread instead of holding up the next task; TEE calls stay strictly serial. After a network drop, the poll retry interval is capped at 5 s instead of 15 s.
- **A resend after a lost ack is no longer counted as a failure.** When B resends a result identical to one the Server already recorded, the Server acknowledges it as a duplicate (200, `duplicate: true`) instead of returning 409. A 404 after a network error is logged as `upload_ok=unknown`.

Upgrade: the full effect needs both Server and B updated. With only Server updated, the time limits and no-replay apply, but expired tasks B has already claimed still run. With only B updated there are no deadlines, but the other improvements apply. A does not need updating. Behavior change: A's attest and other relay requests now fail after about 25 s (previously up to about 63 s), so requests made while B is offline for more than about 20 s fail outright.

Validation: Server unit tests (queue 30, handlers 32) pass; B passes fmt, clippy and test compilation for the Android target, and the new B tests are compile-only; CI is green. Not deployed or tested on B or Server.

## 2.4.5 — 2026-11-21

This release changes A, B and Server. B-app and StrongBoxCapabilityMask only receive the synchronized product version. The bundled AProbe is updated to 1.9.4-review.

- **A hidden StrongBox declaration now hides StrongBox from every app ([#110](https://github.com/Andrea-lyz/ommega/pull/110)).** While `android.hardware.strongbox_keystore` is globally hidden (A's "Mask StrongBox" switch or another global mask module), keystore2 rejects StrongBox requests from every caller, including apps outside the scope, with `HARDWARE_TYPE_UNAVAILABLE` (`StrongBoxUnavailableException`), matching PackageManager. Per-app "StrongBox" mode and `use_native_strongbox` do not apply while the mask is active. Existing StrongBox keys are unusable while masked (reading them returns `SYSTEM_ERROR`) and become usable again after the mask is turned off and the device restarts. The system StrongBox HAL keeps running, and ordinary TEE requests are unaffected.
- **Deleting a relayed key also deletes its session on B / Server ([#109](https://github.com/Andrea-lyz/ommega/pull/109)).** When an app deletes a key, clears its data or is uninstalled, A queues a deletion once the last keyblob referencing that alias is collected and calls the Server's new `/api/delete/` in the background. In physical mode B removes the session file (no TEE call); in server_keybox mode the Server removes its session. Failures retry from 1 minute up to every 6 hours and are dropped after 30 days. Remote keys created before this release and never used afterwards are not registered and stay on B after deletion.
- **KeyMint behavior alignment ([#108](https://github.com/Andrea-lyz/ommega/pull/108)).** Key generation accepts and enforces `MIN_SECONDS_BETWEEN_OPS` (it used to return `INVALID_ARGUMENT`); a second use inside the window returns `KEY_RATE_LIMIT_EXCEEDED`. `earlyBootEnded` still notifies KeyMint when the boot-level cache setup fails.
- **Other fixes.** Deleting an old StrongBox key while the mask is active no longer aborts keymint; the first request after injection can no longer bypass interception; `getHardwareInfo` returns an error code instead of crashing; unused legacy permission helpers are removed.

Upgrade: update A as a complete module so KeyMint and the injector stay in sync. Relayed-key deletion needs A, B and Server on 2.4.5; with only A updated, deletions keep retrying without affecting anything else. On devices using "Mask StrongBox", StrongBox requests fail for every app after the update, so apps relying on StrongBox may need to recreate keys or fall back to TEE.

Validation: all three PRs passed fmt, clippy and test compilation for the A/B Android targets, Server unit tests and the WebUI tests. The relevant A test binaries ran on an A device, and a release hot update on A confirmed `MIN_SECONDS_BETWEEN_OPS` rate limiting, the StrongBox mask (-68 inside and outside the scope) and relayed-key registration and queuing. The B and Server deletion endpoints have unit tests only and were not deployed to production; `SYSTEM_ERROR` for old StrongBox keys while masked is covered by unit tests only.

## 2.4.4 — 2026-11-19

This release changes A, B, Server and B-app with security hardening and stability fixes. StrongBoxCapabilityMask only receives the synchronized product version, and the bundled AProbe is unchanged.

- **Relay TLS is verified by default, with public-key pinning ([#102](https://github.com/Andrea-lyz/ommega/pull/102)).** A now defaults `tls_insecure` to `false` and reports an error on a config-lock failure instead of falling back to no verification. The B relay no longer accepts every certificate. Both sides gain SPKI SHA-256 pinning: `remote.tls_pin_sha256` on A and `OMMEGA_RELAY_TLS_PIN_SHA256` on B, plus `OMMEGA_RELAY_TLS_INSECURE` on B (default `false`). With a pin set, only a server holding that key is accepted; a malformed pin is a configuration error and never downgrades to no check. The A WebUI relay dialog gains a pin field, and "Disable TLS verification" is unchecked when no config exists.
- **B tokens are bound to devices, and contact lookups no longer return full tokens ([#101](https://github.com/Andrea-lyz/ommega/pull/101)).** `/api/card/query/` returns only masked order ids and tokens; a full token is redeemed only with the random order id. A DB-issued B token serves only the `device_id`s an admin bound to it (`api_token.allowed_device_ids`, added automatically on first use); otherwise `b_poll`, `b_result`, identity upload and revoke return 403. The static `RELAY_TOKEN` is unaffected. `b_poll` requires a non-empty `machine_id`, and a second machine for the same device gets 409; the B relay falls back to the kernel `boot_id`, and B-app uses `ANDROID_ID` from service start. The admin console can bind devices when issuing a token or later.
- **Server rate limits and lottery hardening ([#99](https://github.com/Andrea-lyz/ommega/pull/99), [#100](https://github.com/Andrea-lyz/ommega/pull/100)).** The lottery allows 3 draws per client per day, counts an IPv6 /64 as one client, and caps wins at 5 per day across the site. The five sliding-window limiters share one implementation, hold at most 4096 keys per map and store over-long keys as hashes. Login is limited per IP (20 per minute) and per IP and username (5 per minute), so anonymous requests can no longer grow memory without bound.
- **Injection fixes in the admin console and the A WebUI ([#97](https://github.com/Andrea-lyz/ommega/pull/97), [#98](https://github.com/Andrea-lyz/ommega/pull/98)).** Admin console buttons use `data-*` attributes and delegated listeners instead of inline scripts built from the DeviceID, and keybox upload accepts only DeviceIDs matching `[A-Za-z0-9._-]` of 1–128 bytes. The A WebUI escapes app names and the keybox picker's file names, folder names and paths, and single-quotes the paths in its root shell commands, so a crafted file name in shared storage can no longer run commands.
- **KeyMint relay requests leave the TA mutex ([#105](https://github.com/Andrea-lyz/ommega/pull/105)).** Keyblob version checks read only the cached relay profile, which is prefetched once before the lock is taken and backs off from 2 s up to 30 s after failures. A challenged remote generateKey finishes relay attestation outside the lock and then re-locks to seal the keyblob. When the relay is unreachable, other KeyMint calls at the same security level no longer queue behind network timeouts. Routing, error mapping and auth-bound key storage are unchanged.
- **cpu-mask in-app logs follow the debug switch ([#104](https://github.com/Andrea-lyz/ommega/pull/104), [#106](https://github.com/Andrea-lyz/ommega/pull/106)).** `MaskCPU` logcat lines inside the target app are written only while Diagnostics → Enable debug logging is on, in release and debug builds alike. The root companion reads the switch at each target-app launch, so restart the target app after changing it. With the switch off a masked app cannot read these traces; the root companion's `MaskCPU` lines are always written, and the WebUI "Device property view" diagnostic relies on them. KeyMint's default `log_level` is now `info`, so debug logging starts off on new installs.
- **Documentation ([#103](https://github.com/Andrea-lyz/ommega/pull/103)).** The READMEs and the Server README describe the behavior and limits above.

Upgrade: for relay mode, update A, B, Server and B-app together. A Server with a self-signed certificate needs its public-key pin on both A and B (or an explicit opt-in to no verification); otherwise requests fail certificate verification. An A config that already saved `tls_insecure = true` keeps its behavior. Existing DB-issued B tokens start unbound after the upgrade and serve nothing until an admin binds their `device_id`s. Keybox uploads with other characters in the DeviceID are rejected. A saved `log_level = "debug"` on existing devices is not rewritten, so debug logging stays on until you turn it off in WebUI. Update A as a complete module so KeyMint and the injector stay in sync, then refresh WebUI.

Validation: each PR passed host-side fmt, clippy and test compilation for the A/B Android targets, Server unit tests, and the WebUI and UI tests; #97 and #101 were also checked end to end against a local Server and database. This release was not tested on a device; relay TLS, B device binding and the out-of-lock KeyMint requests still need on-device acceptance.

## 2.4.3 — 2026-11-19

This release changes A, B and Server. B-app and StrongBoxCapabilityMask only receive the synchronized product version.

- **Read-only A-side SPL ([#91](https://github.com/Andrea-lyz/ommega/pull/91), [#92](https://github.com/Andrea-lyz/ommega/pull/92)).** A uses its native firmware version snapshot from startup. SPL editors and legacy override replay are removed, and the application property view retains the host SPL. Settings → Diagnostics and support → SPL sources and differences shows published sources and status without requesting a relay profile or calling a HAL.
- **Guarded relay attestation ([#91](https://github.com/Andrea-lyz/ommega/pull/91), [#93](https://github.com/Andrea-lyz/ommega/pull/93)).** Physical B checks its version snapshot and revision before hardware key creation. A and B must agree on OS version, System SPL and Vendor SPL. Boot SPL differences are informational, and a missing Boot field on B is not by itself a rejection. Returned certificates are still checked against B's snapshot. Server-side keybox fulfilment does not substitute for the guarded physical-B path.
- **Transient unavailability is distinct from failed verification ([#94](https://github.com/Andrea-lyz/ommega/pull/94)).** An unreachable relay profile is treated as unavailable rather than as a mismatch. Confirmed version or certificate mismatches still fail. Local fallback remains opt-in and is limited to new requests that do not require a remote hardware chain.
- **Per-app authentication signing ([#95](https://github.com/Andrea-lyz/ommega/pull/95)).** Auto remains the default. For eligible new keys, Payment compatibility authenticates and signs on A with local keybox issuance; Preserve authentication keeps the requirements and signs on B. Overrides apply to ordinary apps in global scope and to manually added system apps that pass the existing identity checks. WebUI distinguishes inheritance from an explicit choice, and AProbe installation no longer changes these choices. Existing keys are unchanged.
- **Bundled AProbe ([#96](https://github.com/Andrea-lyz/ommega/pull/96)).** Updates from 1.8.8-paytm (versionCode 19) to 1.8.9-paytm (versionCode 20) with the same signing certificate. The paired dAtt diagnostic reports an inconclusive result instead of a false hit when local key-generation timing shaping makes the comparison unreliable.

Upgrade: local mode only needs the A update; use matching A, B and Server builds for relay mode. Update A as a complete module so KeyMint and the injector stay in sync, then refresh WebUI. Existing explicit OS/SPL overrides report `migration-required` with the original configuration and keys preserved. Do not lower patch levels or clear Keystore or credential data as a workaround.

Validation: the release pipeline checks the A/B Android modules, Server for both Linux architectures, the APKs, WebUI and the complete asset manifest. This release was not deployed or tested on a device; relay and authentication signing still require normal on-device acceptance.

## 2.4.2 — 2026-11-12

A-side automatic renewal, local attestation timing and a dark-mode WebUI fix
(A only; B and Server are unchanged, no Server update is required).

**Three independent defects in automatic renewal**

- **It could silently skip issuance.** The renewal thread waited with a relative
  `thread::sleep`, which on Android runs on a clock that excludes deep sleep. A
  wait of "seven awake hours" therefore stayed pending across a full night of
  suspension: a TEE chain could enter its renewal window, pass its due time, and
  never be re-issued, while the page and logs still looked healthy — because no
  attempt had started at all. That is the reported case: policy enabled, seed
  decryptable, TEE already `due`, and the thread still holding the wait it
  scheduled that morning. The thread now waits on an **absolute wall-clock
  deadline** (`clock_nanosleep` with `CLOCK_REALTIME` and `TIMER_ABSTIME`), so
  suspended time and clock corrections both count. An interrupted wait reuses the
  same deadline instead of restarting a delay, and an unexpected kernel error logs
  and backs off two minutes rather than busy-looping. The wait stays clamped
  between two minutes and one day. **It does not wake a suspended device**; an
  elapsed deadline is handled as soon as the device resumes.
- **It deadlocked on its own lock.** `auto-run` took the issuance lock and then
  called `issue()`, which took the same file lock again. `flock` is held per open
  file description, so the second acquisition inside one process always failed:
  every unattended renewal reported "an issuance is already in progress" and never
  issued, while the six-hour backoff pushed the retry even further out. It is now
  split into caller-locked `issue_locked()` and self-locking `issue()`.
- **It hid its failures.** An unattended failure was only written to
  `feedback.json`, which the next status read replaces, and `policy.json` kept an
  empty `last_error`, so the page showed a healthy card for days. The reason is
  now persisted next to the attempt time, exposed in `status` and rendered on the
  RKP card.

**Local attestation timing**

- A local attested `generateKey` spent the same secure-world band as an
  unchallenged one, so a validator pairing the two generations measured a
  near-zero increment: 4–6 of 10 paired deltas were non-positive and
  `dAtt/initSign` stayed near 0.1. Ordinary Operation latency cannot close that,
  because both paths pay it.
- A `RetrieveCertSigningInfo` hook now accounts one sampled 24–40 ms of
  certificate work after a local leaf is encoded and before the key can be sealed
  or observed. It covers a warm keybox cache, a caller-selected local issuer,
  locally certified authentication-compatible keys and permitted remote fallback;
  self-signed leaves, failed generation and remotely returned chains do not pay it.
- Measured on the A device: `dAtt` 2.0/−2.2/−2.9 ms became 32.9/39.2/35.0 ms, and
  non-positive pairs 4/6/5 became 0/0/0.

**WebUI dark mode**

- Diagnostics log boxes were unreadable in dark mode. Two mistakes compounded: the
  background referenced `--om-surface-alt`, which no theme block ever defined, so
  it always took a light literal fallback; and the only dark override was scoped to
  `.om-modern[data-theme=dark]` while the theme is written to `:root`, so it could
  never match. The measured dark contrast was about 1.04. The token is now defined
  for light and both dark paths, the box references the token alone, and the
  measured dark result is `rgb(240,239,247)` on `rgb(27,30,39)`, meeting WCAG AA.

**Bundled component**

- The bundled AProbe moves from 1.6 (versionCode 7) to 1.8.8-paytm
  (versionCode 19), carrying the focused timing diagnostics. The signing identity
  is unchanged (`CN=Ommega AProbe`), so it upgrades in place.

Upgrade notes: update the A-side module ZIP only; B and Server need no change.

- The renewal fixes live inside the keymint daemon, so they **require the module
  deployment flow to reload the daemon — replacing the `ommega-rkp` tool alone has
  no effect**. Existing policy, the imported seed and every issued keybox are kept.
- The attestation-timing change spans KeyMint and the TA and likewise needs the
  daemon reloaded.
- The WebUI fix needs the module to be repackaged and the page refreshed; a forced
  refresh avoids a stale WebView cache.
- If your TEE chain is already near or past expiry, this update does not
  retroactively renew it: check Settings → Automation after deploying and issue
  manually if needed. A manual issuance spends one registration identity and is a
  device-side operation.

Validation: CI is green (A, B, Server, APKs, UI). Seven renewal-timing
regressions, three theme-contrast regressions and the paired timing assertions
pass locally; reverting to the relative wait, restoring the literal fallback or
dropping the timing charge makes the matching regression fail. The dark log box
was measured with computed colours in desktop Chromium using the same CSS, and the
attestation timing was measured on the A device. **It has not been verified inside
a real-device WebView, and automatic renewal was not observed firing on a
device**; both still need on-device acceptance.

## 2.4.1 — 2026-11-09

Diagnostics accuracy in local mode (A only; B and Server are unchanged).

- The KeyMint page no longer reports relay mode while the daemon runs locally;
  the mode now comes from `data/relay-mode`.
- Toggling the debug-logging switch updates the unlock button immediately instead
  of waiting for the throttled refresh.
- Failures reported against the keystore proxy (uid 1017) are attributed to the
  requesting app instead of being hidden as a system identity.
- Shared-uid packages such as Google Play services (10120 / 99910120) resolve to
  their package name.
- Packages outside the managed list get their real label through the KernelSU
  bridge.
- Diagnostics tests grew to 10 cases covering failure attribution and shared-uid
  parsing.

Upgrade notes: update the A-side module ZIP only; installing over an older
version keeps data and every issued keybox.

## 2.4.0 — 2026-11-09

Tiered diagnostics pages and the in-app device physical on the A side (A only;
B and Server are unchanged).

- Settings → Diagnostics becomes a tiered page: one debug-logging master switch,
  a reproduce-then-unlock gate, and seven feature subpages (request failures,
  device check, KeyMint, injector, relay, property view, SOTER). Failures
  aggregate per app with label, package and reason, and the overview mirrors them.
- The device check is native inside the WebUI; AProbe ships as an optional
  signed component that installs in one tap and joins the property view and the
  automatic authorization policy.
- Fingerprint signing certificate issuance gains a keybox choice: either the TEE
  or the StrongBox slot, including a directly imported Samsung StrongBox keybox,
  with an explicit fallback notice when a slot is missing.
- Authentication-bound fingerprint signing is now attested locally on the A side,
  so relay mode no longer surfaces `KEY_USER_NOT_AUTHENTICATED`.
- Property view fixes: publish the target identity to `*_for_attestation`, skip
  long properties that cannot be rewritten, and no longer abort the view when the
  host lacks a property (resolves -66 for some apps).
- Log control: the master switch also drives local and relay KeyMint / injector
  levels, with log clearing, a rotation cap and a detailed SOTER narrative.
- Keybox slots and the issuance keybox selection file are owned by
  `keystore:keystore` at 0600 and normalized on import and at startup.
- The WebUI switches faster: diagnostics caching and throttling, bounded log
  reads and off-screen app-list rendering.

Upgrade notes: update the A-side module ZIP only.

## 2.3.1 — 2026-11-02

Fixes the missing `ommega-rkp` in the 2.3.0 package.

- The 2.3.0 ZIP contained `ommega-rkp`, but the installer extracts binaries by
  name and the new tool was never added to that list, so after installation the
  whole Settings → Automation page reported its backend as unavailable.
- The installer now extracts and verifies `ommega-rkp` per ABI and aborts instead
  of silently leaving it out.
- CI now checks in `prepare` that every binary packaged by `build.py` also appears
  in the installer list.
- Only the installer changed; A-side behaviour is identical to 2.3.0. Devices on
  2.3.0 can install 2.3.1 over it and keep all data and issued keyboxes.

## 2.3.0 — 2026-11-02

A-side automation page and RKP issuance (A only; B and Server are unchanged, no
Server update is required).

- Settings → Automation is a full page instead of a sheet. The four keybox
  download sources are gone: the page imports the user's own CDI material bundle
  and keybox files, one slot each for TEE and StrongBox, never shared.
- The bundle keeps the RKP workbench version 1 contract (`dice_chain_hex`,
  `signing`, `device`, `issuance`). It is stored AES-256-GCM encrypted at
  `data/rkp/seed.enc` with a per-install key at `data/rkp/master.key` (both 0600);
  a blob copied from another device reports as undecryptable instead of failing at
  issue time. The module ships no seed and no keybox.
- The RKP engine is ported from Duck ToolBox (MIT, `a-side/source/rkp-engine`):
  each issuance requests a fresh challenge, generates a new P-256 attestation key,
  signs CSR v3 with the imported leaf identity and exports the verified chain. An
  issued keybox passes the same slot checks as an imported one: the chain level and
  `O=` must match the slot.
- New `ommega-rkp` tool: `status`, `due`, `seed-import`, `seed-remove`,
  `keybox-import`, `policy`, `issue`, `auto-run`. Issuance rewrites
  `security_level` in the stored bundle to the target slot, so material captured
  for TEE cannot be spent on a StrongBox request.
- Automatic renewal follows the server-provided `time_to_refresh_hours`. The
  keymint daemon checks five minutes after start and then sleeps to the next
  renewal instant (capped at one day, so one check per day while idle); a failed
  attempt is not retried for six hours. It shares an flock with the manual path,
  and the network and keybox work run in a child process, never in the TA.
- The per-app policy page hides the authentication-signing, local-keygen EWMA and
  CPU/device-property cards in local mode; remote mode is unchanged.
- Fixed the top refresh reporting "some status could not be read" in local mode.
- Fixed keybox expiry parsing treating a two-digit UTCTime year as four digits,
  which displayed 2611.

Upgrade: update the A module ZIP only. B and Server need no change. Refresh the
WebUI afterwards; the deploy flow reloads keymint, no reboot needed.

Verified: CI green (A, B, Server, APKs, UI). On a PJZ110 device both TEE and
StrongBox issuance completed and installed into their slots (chains
`O=TEE` / `O=StrongBox`, four certificates each), the 29 engine unit tests pass on
the device, and the first automatic check reported "not due" without spending a
request.

## 2.2.2 — 2026-11-01

Per-application SOTER identities and request counters on A.

- The A-side SOTER TA resolves an application to a named identity: local random,
  imported private key, or remote relay, chosen per package. Packages without an
  assignment use the default identity. The store lives at
  `/data/misc/keystore/ommega/data/soter/identities.json` (0600) and any parse
  error fails closed.
- A master switch on the identity page writes only the watchdog flag: turning
  SOTER off keeps assignments but falls back to the stock HAL for every app. The
  separate "restart software TA" action is gone.
- The application list shows a "SOTER N" badge with the same pill shape as the
  certificate counter in a different colour, rendered only while SOTER is on.
- Identity management uses the Rust writer (`soter-read` / `soter-write` /
  `soter-import`) with a directory lock, compare-and-swap, atomic replace, fsync
  and readback; private keys are read on device by path and never enter the page.
- Relay identities work per application with optional UID mapping and TLS-skip,
  and a named relay no longer receives this device ledger id.
- The anti-rollback counter is monotonic per application with a clock floor,
  fixing `counter is not greater than that in server` when registering WeChat.
- The watchdog status note is derived from the published state, so a re-enable no
  longer repeats an old failure reason.
- Fixes a compatibility regression in automatic authentication signing.

Upgrade: only the A module and its WebUI change; B and Server have no code
changes in this release (versions stay in step). Installing the A module restarts
the injector and the bare service; SOTER state and identity assignments persist,
so bound applications such as WeChat do not need to register again.

Validation: local Rust (fmt / clippy `-D warnings` / 52 tests) and UI (148 tests,
including a packaged browser run) pass; on device A, WeChat fingerprint payment
registration, `SoterChecker`, and a loopback relay probe for one application were
verified. B was not re-tested because it does not change in this release.

## 2.1.4 — 2026-10-29

B WebUI server-status card fix.

- The Server connection card no longer depends on WebView-side curl/wget. With
  `curl`, it reads Server's `/api/status/`; without it, or when the request fails,
  it reads the last `b/poll status=` from the relay log and shows 200/204, 429,
  401/403, 5xx or stale.
- Fixes the false "Invalid server response" / "Some status reads failed" on stock
  Android without `/system/bin/curl`; a real poll of 204 now shows "Server
  connected" and the last poll time. The incompatible busybox wget status path is
  removed.
- Only the B WebUI changed; B relay code, A/Server, `service.sh` and TEE/KeyMint
  are untouched. The Server 2.1.3 poll-budget fix is retained.
- A/Server, B-app and StrongBoxCapabilityMask differ from 2.1.3 by the version
  string only. Updating the B module is enough for the status-card fix; both APKs
  remain debug-signed.
- Validation: all 26 B refresh/status tests pass, UI checks and master CI are
  green, and the customer test device shows "Server connected / Relay last poll
  succeeded (HTTP 204)".

## 2.1.3 — 2026-10-29

- **Server**: the B heartbeat `GET /api/b/poll/` moved out of the relay work
  budget onto its own `RELAY_POLL_RATE_LIMIT_REQUESTS` (default 0, disabled). The
  2.1.2 80 ms short poll (~12.5/s, ~45k/h) exhausted the default 20k/h work budget
  in about 27 minutes, then returned 429 with `Retry-After`; the device disappeared
  from the online list and tasks were delayed. Heartbeats no longer spend the
  A-task / `b/result` budget, while `RELAY_DATA_RATE_LIMIT_REQUESTS` still limits
  work in both directions.
- **A/B**: `version` authorizations now come from the real B TEE `profile`
  snapshot (a one-shot AES-256/GCM key, deleted immediately after the read), so
  local generation, import and remote attestation share one source. A certificate
  whose tags differ from the profile is rejected; older relays stay compatible
  with a warning. The tag 701 `creationDateTime` fix is retained.
- **A**: remote signing derives the algorithm from key characteristics, fixing
  `missing tag Algorithm` / `SERVICE_ERROR` / `Failed to begin operation`; the
  injector accepts Android's nonzero Parcelable presence markers (0 is still
  null), avoiding a split keystore view.
- **A**: software crypto is aligned with KeyMint for 3DES ECB/CBC PKCS#7,
  NONEwithRSA, the 16-byte AES-CTR initial counter, AES-192-GCM and 12–16-byte GCM
  tags; KmProbe reaches 10/10 on A.
- Upgrade: replace the Server `relay_rs` separately (the poll fix is server-side);
  update the A/B modules as needed. B-app and StrongBoxCapabilityMask differ from
  2.1.2 by the version string only.

## 2.1.2 — 2026-10-29

- Fixes most Apps rows showing raw package ids instead of application names. The
  manager exposes its package bridge as an injected Android WebView object, and a
  method only works when it is called through that object. The old code took the
  method off the object and called it later, so WebView rejected every batch with
  "Java bridge method can't be invoked on a non-injected object"; only the
  packaged `applist.json` names survived. Batched and per-package lookups now keep
  the live `ksu` receiver, and the Apps page shows real names again.
- The browser preview bridge rejects detached calls the same way, so the smoke
  tests and the new regression case run under that rule instead of letting this
  class of bug reach a device.
- Only the A-side WebUI changed; B, Server and both optional APKs differ from
  2.1.1 by the version string only.

## 2.1.1 — 2026-10-29

- Fixes the A-side Apps search field that needed two taps before the keyboard
  appeared on a cold start and could not accept Chinese candidates. Android
  WebView does not establish a text-input connection for an input parsed with the
  document (the system reports `TYPE_NULL`), so committed Chinese text was dropped
  while key-based English still worked. The field is now recreated when the Apps
  view opens, without taking focus, so one tap raises the keyboard and Chinese
  input works.
- The Apps search is an independent native input with its own controller: it no
  longer reuses the old Material field's events, styles or clear behaviour, list
  refreshes never read or write editor text, filtering waits for IME composition,
  and closing the app menu no longer pulls focus back to its button.
- Apart from search and this focus fix, every component differs from 2.1.0 by the
  version string only.

## 2.1.0 — 2026-10-29

- Both WebUIs share a Material You design system: tonal colors, rounded surfaces,
  status cards, bottom navigation/side rail and common form controls across
  Overview, Apps, Settings and Connection, including nested dialogs. Simplified
  Chinese / English and light / dark themes are retained, with responsive layouts
  from 320 to 1024 px.
- A's Apps page is now the system's installed-app list, re-enumerated at startup
  and on manual refresh instead of being filtered by `target.txt`. Each app opens a
  policy page for individual scope, takeover mode (global default / StrongBox /
  TEE), authentication signing (Auto / Payment compatibility / Preserve) and
  CPU/device properties.
- Scope writes now come only from one app's own switch: enabling or disabling its
  scope edits `target.txt`; there is no bulk write, "show all" filter or
  uninstalled-app cleanup. Refreshing after an uninstall removes the row but keeps
  the file entry. Global scope ignores `target.txt` and pauses individual scope
  switches, while other per-app policies remain available.
- A adds per-app certificate counts and the latest B-side latency. A count is
  recorded only after the certificate chain and key storage succeed, in the
  existing `keymaster.db`; shared UIDs are marked, and failed calls or internal
  retries are not counted.
- A adds a system-capability mask dialog for independently hiding StrongBox and
  device-ID attestation capability while retaining `app_attest_key`. CPU/device
  properties continue to use exp6's Zygisk view with values supplied by B and no
  manual value editing. Authentication-signing mode is saved per app on its policy
  page; positive-key-ID compatibility remains a separate global switch.
- B's WebUI is rebuilt; SPL/OS state is read through a read-only query while
  settings still save and apply, and connection drafts, token masking, language and
  theme behavior are retained. B adds read-only battery
  telemetry to its existing authenticated poll, and Server exposes
  `battery_percent`, `battery_charging` and `battery_updated_at_ms` on its status
  response. Missing, invalid or stale values remain unknown; zero and last-known
  values are never substituted.
- Server validates battery fields independently and updates queue metadata while
  remaining compatible with older B relays and servers; protocol, bounds and
  malformed-state tests plus `server/source/README.md` are included. A/B top
  refresh now awaits the complete read, exposes a busy state, queues one explicit
  follow-up and releases the action after failure.
- Added shared UI sources, a design preview and offline browser smoke coverage for
  A/B locales and themes, 320–1024 px layouts, the app list/scope flow, refresh,
  battery and capability dialogs, plus WebUI bundle-patch and release-package
  verification scripts.
- Upgrade A/B modules and Server separately. Restart A after installing so Zygisk
  loads the new library. Existing `target.txt` entries are retained and can be
  toggled per app in the Apps page.

## 2.0.1 — 2026-10-26

- A adds an independent "CPU and device properties" settings entry. A secondary
  app list supports search by name or package, shows app icons and lets you set a
  custom scope and include system apps; this scope is independent of the KeyMint
  app list and the global switch.
- Property values are supplied by B automatically; A no longer hardcodes a device
  model and offers no manual value entry. The exp6 Zygisk property view logic is
  retained; the configuration defaults to off with an empty scope, and missing or
  invalid configuration skips the app.
- App icon loading and default icons were adjusted, and dialogs now share the
  system back gesture, browser back and Escape behavior.
- When migrating from the standalone `zygisk_maskcpu` module, disable it first,
  then enable the built-in Ommega feature; restart A after installation so Zygisk
  loads the new library.

## 2.0.0 — 2026-10-23

- The authentication signing policy decides per app whether an auth-bound key
  stays local. Global scope covers ordinary apps only (app ids 10000–19999 per
  user), and engineering mode requires its matching Binder SELinux context and
  exact process name. The policy and global scope live in Settings; the Apps page
  and Overview no longer repeat those cards.
- SOTER keeps ASK, AuthKey and sign sessions on one backend. A `local_only` choice
  is written to the ledger and survives reloads, and sessions use an opaque handle
  assigned by A. Network and remote authentication errors never turn into a local
  signature.
- A valid grant brings an isolated process into the same Ommega caller scope. The
  delegation binds the real UID, anchor PID, start time and boot ID, and key access
  still enforces the grant `GET_INFO` / `USE` vector. Revocation, process exit or
  UID reuse ends it.
- Also: App AttestKey returns only the delegated leaf, local auth-key signing, GMS
  auth windows, system_server grant probing, nested settings dialogs and back
  gestures, and faster CI caching and toolchain setup.

## Early fixes

Full notes for 1.9.0 and earlier are on Releases. These fixes still directly shape
current behavior:

- **1.6.0**: an ommega-routed call is no longer answered with `SYSTEM_ERROR` while
  a mirror replay is in flight (bounded wait; poisoned lanes stay fail-closed); EC
  key generation restores AOSP semantics (EC + ENCRYPT warns instead of failing);
  RSA and ECDSA select their signature scheme from the digest the key was created
  for, fixing non-SHA-256 RSA signing failures and silently mismatched signatures.
  B's `spl-control.sh` refuses SPL/OS downgrades, and A logs `event=local_sign`.
- **1.4.6**: detector compatibility became a global positive-key-ID switch in
  `target-compat.toml` (`[positive_key_id]`), off by default and affecting only
  keys created afterwards.
- **1.4.5**: every HAL entry reaching the software TA now records a secure-world
  round trip; `debug_logging` records `event=remote_attest_chain`.
- **1.4.2**: overlapping calls on the same operation return `OPERATION_BUSY` at the
  injector boundary, matching the AOSP concurrency contract.
- **1.4.1**: covered remote profile, attestation/signing/decryption,
  P-256/P-384/P-521/X25519 agreement, and authentication keys across an A reboot.
