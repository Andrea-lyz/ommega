# System capability mask

The A-side Settings page has a **System capability mask** dialog. Its two mask
switches independently hide `android.hardware.strongbox_keystore` and
`android.software.device_id_attestation`. Under **Mask StrongBox**, the
sub-option **Also stop StrongBox HAL (experimental)** controls the ServiceManager
registry layer. All three controls default to off, and the sub-option can be used
only while **Mask StrongBox** is on. Enabling a mask switch hides that declaration
for the whole system, including apps outside KeyMint's scope. The switches do not
enable hardware that the device does not have.

Save settings stores the policy atomically, verifies readback and displays a
restart notice. Returning without saving discards the draft. Saving does not
restart services or the device. The settings are independent of the CPU view,
authentication policy and KeyMint scope. The sub-option is stored as
`strongbox_hal_stop=true`; that key is written only when the sub-option is
enabled, and a policy without it keeps the StrongBox HAL running. Changes take
effect after the next restart.

The Rust helper stores the policy in
`/data/misc/keystore/ommega/data/system-capability-mask.conf`. At `post-fs-data`,
before the root manager mounts module overlays and before Zygote starts,
`ommega-capability-policy prepare` prepares:

1. `system/etc/permissions/ommega-capability-mask.xml` with `<unavailable-feature>`
   entries when needed—specifically for `android.software.device_id_attestation`,
   or as a fallback for `android.hardware.strongbox_keystore` when partition
   overlays could not eliminate every on-disk StrongBox declaration (for example
   a standalone `/odm` partition under Magisk). When partition overlays already
   remove every StrongBox declaration cleanly and `device_id_attestation` is
   off, `ommega-capability-mask.xml` is omitted so no `<unavailable-feature>`
   mask file is exposed in `/system/etc/permissions/`.
2. Targeted overlays under `/vendor` and `/odm` (placed under top-level `vendor/`
   and `odm/` on KernelSU/APatch—and mirrored into `/data/adb/metamodule/mnt/<id>`
   when `meta-overlayfs` uses a dual-directory content tree—or `system/vendor/`
   and `system/odm/` on Magisk), preserving each target file's SELinux label:
   - OEM permissions XML files under `/vendor/etc/permissions` and
     `/odm/etc/permissions` have the masked `<feature>` nodes (and, when
     StrongBox masking is enabled, any StrongBox-identifying XML comments)
     removed. Files whose filename contains `strongbox` and whose remaining
     elements are empty or already declared in non-StrongBox permissions XML
     files are hidden with a `0,0` character-device whiteout (the standard
     OverlayFS / Magic Mount / NoMount whiteout convention, falling back to an
     in-place XML rewrite if device-node creation is unavailable). When a
     whiteouted `*strongbox*` permissions XML contains a non-redundant
     `<feature>` (such as `android.hardware.keystore.app_attest_key` when not
     declared elsewhere), a clean sibling XML preserves that feature.
   - When StrongBox masking is enabled, VINTF device manifests
     (`<manifest ... type="device">`) under `/vendor/etc/vintf` and
     `/odm/etc/vintf` have only `strongbox` instances (and StrongBox-identifying
     comments) removed from KeyMint, SharedSecret, Keymaster, and vendor KeyMint
     extension HAL entries. Emptied fragment files under `*/etc/vintf/manifest/`
     are hidden with a `0,0` whiteout (with an empty device manifest fallback);
     merged manifests keep every `default` TEE and unrelated HAL entry intact
     and preserve original file timestamps. A manifest whose pruning would leave
     an instance-less `override="true"` HAL is left unchanged, because libvintf
     treats such an entry as disabling every same-name HAL. Compatibility
     matrices and framework manifests are never touched.
   - When StrongBox masking is enabled, isolated StrongBox-only init `.rc` files
     under `/vendor/etc/init` and `/odm/etc/init` (filename containing
     `strongbox` and defining only StrongBox HAL service(s) with no TEE-default
     or protected subsystem co-hosting) are hidden with a `0,0` whiteout after
     `prepare` snapshots the pre-mount init service definitions for this boot.
     Android `init` has already parsed `.rc` files prior to `post-fs-data`, and
     post-boot `hal-apply` / `status` merge the pre-mount snapshot so StrongBox
     HAL ownership classification and stop/restore remain intact.
   - Overlays are written as a recoverable batch: the module's overlay manifest
     lists every file before it is written, so an interrupted run is cleaned up
     by the next one. A file whose overlay or SELinux label cannot be written is
     dropped and reported. Magisk cannot mount a standalone `/odm` partition, so
     such files are reported as unsupported instead of being written.
   - Turning a switch off (or leaving an invalid policy) deletes all generated
     `/vendor` and `/odm` overlays and prunes empty directories on the next cold
     boot.
   - A lifecycle replay inside the same kernel boot (for example a KernelSU
     soft-reboot) refreshes only the system declaration XML. The partition
     overlays are already mounted at that point, so they change on the next cold
     boot only, and the StrongBox HAL record of the current boot is kept.

This requires the root manager's systemless file mounting support. Current
KernelSU versions use a mounting metamodule for module partitions. Late-loading
after Android has initialized `SystemConfig` does not apply changes until the
next normal boot. The dialog and diagnostics read the live status: the visible
XML, the current ServiceManager registry, whether StrongBox VINTF declarations are
still visible in the current mount view, unsupported or failed overlays, and a
`meta-overlayfs` mount tree that was missing during preparation. They distinguish
the saved policy from the mounted policy; an absent mount is reported explicitly.
The status exposes the saved sub-option as `config.strongbox_hal_stop` and the
current boot's snapshot as `hal_stop_active`; when they differ, the HAL stop
change takes effect after the next restart.

No LSPosed or Zygisk component is used by this feature. Vendor hard-coded feature
answers may bypass `SystemConfig` and need firmware-specific validation. Read-only
`ro.strongbox.*` system properties are left unchanged because deleting them via
`resetprop --delete` leaves trie holes in `/dev/__properties__/`.

When StrongBox masking is active in the current boot, Ommega aligns the
PackageManager, Keystore2 and VINTF surfaces—and, when the HAL stop sub-option is
active, the ServiceManager registry—while keeping `keystore2` startup and
`ISharedSecret` negotiation intact:

1. **PackageManager / SystemConfig**: `android.hardware.strongbox_keystore` is
   removed globally via `ommega-capability-mask.xml` and OEM permissions overlays.
2. **Keystore2 runtime**: both `ommega-injector` (for all callers to `keystore2`,
   including apps outside Ommega's scope) and Ommega's KeyMint return
   `HARDWARE_TYPE_UNAVAILABLE` (`StrongBoxUnavailableException`) for
   `SecurityLevel::STRONGBOX` whenever `android.hardware.strongbox_keystore` is
   globally hidden in the active boot (whether by Ommega or by another global
   feature mask). While that global mask is active, `main.use_native_strongbox`
   and per-app StrongBox overrides are suppressed so StrongBox declaration and
   Keystore2 behavior remain consistent; ordinary TEE requests continue normally.
   When a direct feature query is unavailable, each runtime falls back to the
   mounted XML and then to the saved config, so the mask still applies inside
   processes that cannot read the module-mounted XML.
3. **ServiceManager runtime registry**: this layer runs only when **Also stop
   StrongBox HAL (experimental)** was enabled at `post-fs-data` of the current
   boot. `prepare` snapshots that decision for the boot. Otherwise `hal-watch`
   does nothing, `hal-apply` records `hal_stop_disabled`, and the HAL keeps
   running, so ServiceManager still lists StrongBox while the other mask layers
   still apply. Enabling or disabling the sub-option changes this layer after the
   next restart. When the snapshot is on, an asynchronous background pass during
   `service.sh` waits for `sys.boot_completed=1`, then without a deadline for
   the first unlock of user 0 in this boot (`sys.user.0.ce_available=true`,
   reported as `waiting_unlock`), and then a brief settle window. The StrongBox
   HAL is therefore never stopped before the first credential unlock, which on
   devices whose Weaver shares the secure element with StrongBox keeps that unlock
   independent of the stop. The re-stop after a `keystore2` restart also waits for
   that first unlock. It
   requires evidence that the running `keystore2` finished shared-secret
   negotiation (and, on Android 16+, the RootOfTrust transfer that follows it and
   may call StrongBox) in that process's own log, read from the `main` and
   `system` buffers (`keystore2` runs as a system UID, so its own messages land
   in `system`). Boot-time log volume can rotate those lines out within a
   minute, so `post-fs-data.sh`
   starts `ommega-capability-policy hal-watch` in the background, seconds after
   `keystore2` started: it follows that process's log for up to 120 seconds and
   records the result for this boot in `/data/adb/ommega/keystore-negotiation.proof`
   (boot ID and `keystore2` PID). The record only counts while that `keystore2`
   is still running; otherwise the log is checked again. Without evidence the HAL
   keeps running.
   The pass then stops the vendor StrongBox init service only when ownership is
   proven from runtime data:
   - the registry comes from `servicemanager`'s `getServiceDebugInfo()` (names
     and host PIDs, without contacting any registered service);
   - every registered `*/strongbox` instance resolves to one host PID, that PID
     runs the matched init service's binary (and matches init's own PID record
     when published), and no other registered service lives in that process;
   - the matched init service is unique, defined consistently, not `critical`
     or `reboot_on_failure` in any definition (parsed by section keyword as init
     does, independent of indentation), not HIDL, and does not declare or share a
     binary with TEE KeyMint or `IWeaver`, `IAuthSecret`, `IGatekeeper`,
     `ISecureElement` or `IConfirmationUI`;
   - `servicemanager` still declares `IKeyMintDevice/strongbox`, so the HAL can
     re-register after a restore.
   Stopping that process triggers `ServiceManager::binderDied()`, removing
   StrongBox entries from `servicemanager`'s runtime registry without restarting
   `keystore2`. The stop counts as complete only when init reports `stopped`, the
   registry has no `*/strongbox` entry and the host process is gone; otherwise it
   is reported as `stop_incomplete`. Anything that cannot be proven leaves the HAL
   running, and the reason is reported in the dialog and diagnostics.
4. **VINTF device manifests**: the mounted overlays hide StrongBox declarations
   from callers that see the module mount tree. Ommega never performs raw manual
   `mount --bind` calls into `/vendor` or `/odm`; apps whose root manager
   unmounts module overlays may still read the underlying partition XML files,
   while still observing `android.hardware.strongbox_keystore = false` and
   Keystore2 `HARDWARE_TYPE_UNAVAILABLE`. They observe no StrongBox entry in
   `servicemanager` only while the HAL stop sub-option is active and its safety
   checks have stopped the HAL.

If `daemon-injector` restarts `keystore2` during a hot update (or recovers from
an unexpected `keystore2` restart) while Ommega has stopped the vendor StrongBox
HAL, it first restores that HAL and requires its `IKeyMintDevice/strongbox`
registration to come back; if the restore cannot be verified, the HAL record is
kept as `restore_failed` and `keystore2` is not restarted. The restored state is
recorded in the HAL state file rather than in the daemon's memory, and the
post-boot pass does not stop the HAL while that window is open. After the fresh
`keystore2` is re-injected and its own log shows completed negotiation, the HAL
is stopped again; until then it keeps running. Uninstalling Ommega restores the
vendor StrongBox HAL before restarting `keystore2`, and skips that restart when
the restore fails.

When the sub-option is active, stopping the HAL is the only way to remove its
names from the registry that ordinary apps can read: `servicemanager` gates
`listServices()` and `getServiceDebugInfo()` with a single `list` check, which
platform policy grants to `untrusted_app_all`, and returns every registered name
without per-name filtering.

The sub-option has these platform side effects while the HAL stop is active:

- **`rkpd` periodic provisioning blocks.** Its daily `PeriodicProvisioner`
  (scheduled for network, charging and battery-not-low) enumerates every declared
  `IRemotelyProvisionedComponent` and calls `waitForDeclaredService()` on each.
  StrongBox stays declared, so the worker waits indefinitely while holding
  `rkpd`'s periodic lock; later periodic runs queue behind it until the `rkpd`
  process is recycled. Each run ends at the JobScheduler timeout. This stops
  ahead-of-time key-pool refills and the periodic revoked-key cleanup.
- **On-demand TEE attestation keys keep working.** When `keystore2` requests a key
  for `IRemotelyProvisionedComponent/default`, `rkpd` waits only for that
  instance, drops expiring keys, provisions synchronously when no valid key is
  left and refills after each consumed key. The first attestation after the pool
  runs out therefore needs network access to the RKP server and takes longer.
  Keys served by Ommega's KeyMint do not use the `rkpd` pool.
- **StrongBox OMAPI sessions are released.** A StrongBox HAL that reaches the
  embedded secure element through OMAPI holds a session in
  `com.android.se`; stopping it lets `SecureElementService` release that session
  through its client-death cleanup.
- **In-flight calls are not observable.** The stop is an ordinary init stop.
  Ommega cannot see whether another platform client is inside a StrongBox call at
  that instant.

Validate NFC, secure-element readers and attestation of apps outside Ommega's
scope on a disposable device before enabling the StrongBox HAL stop sub-option on
a device you rely on.

The mask does not change certificates or migrate existing keys. While the mask
is active, keys already created for `SecurityLevel::STRONGBOX` are unusable:
`IKeystoreService::getKeyEntry` returns `SYSTEM_ERROR` for them, matching stock
`keystore2` behavior when the key's KeyMint instance is missing. The same keys
work again after the mask is turned off and the device restarted.

To restore the device's own declarations and StrongBox HAL, turn **Mask
StrongBox** off, save and restart A; this also clears the HAL stop sub-option. To
restore only the StrongBox HAL while keeping the other StrongBox mask layers,
turn the sub-option off, save and restart A. Another enabled capability-mask
module can still hide the same declarations; disable the standalone
StrongBoxCapabilityMask LSP module when using these controls. Removing or
disabling Ommega also removes all generated overlays on the next boot. This
feature and its restart notice apply only to the A-side module.
