# System capability mask

The A-side Settings page has a **System capability mask** dialog. Its two switches
independently hide `android.hardware.strongbox_keystore` and
`android.software.device_id_attestation`. Both default to off. Enabling a switch
hides that declaration for the whole system, including apps outside KeyMint's
scope. The switches do not enable hardware that the device does not have.

Save settings stores the policy atomically, verifies readback and displays a
restart notice. Returning without saving discards the draft. Saving does not
restart services or the device. The settings are independent of the CPU view,
authentication policy and KeyMint scope.

The Rust helper stores the policy in
`/data/misc/keystore/ommega/data/system-capability-mask.conf`. At `post-fs-data`,
before the root manager mounts module overlays and before Zygote starts,
`ommega-capability-policy prepare` prepares:

1. `system/etc/permissions/ommega-capability-mask.xml` with `<unavailable-feature>`
   entries so Android's `SystemConfig` removes the selected features before
   publishing capabilities and process feature caches.
2. Targeted overlays under `/vendor` and `/odm` (placed under top-level `vendor/`
   and `odm/` on KernelSU/APatch—and mirrored into `/data/adb/metamodule/mnt/<id>`
   when `meta-overlayfs` uses a dual-directory content tree—or `system/vendor/`
   and `system/odm/` on Magisk), preserving each target file's SELinux label:
   - OEM permissions XML files under `/vendor/etc/permissions` and
     `/odm/etc/permissions` have only the masked `<feature>` nodes removed.
   - When StrongBox masking is enabled, VINTF device manifests
     (`<manifest ... type="device">`) under `/vendor/etc/vintf` and
     `/odm/etc/vintf` have only `strongbox` instances removed from KeyMint,
     SharedSecret, Keymaster, and vendor KeyMint extension HAL entries.
     Standalone StrongBox fragments become valid empty device manifests
     (`<manifest version="1.0" type="device"/>`); merged manifests keep every
     `default` TEE and unrelated HAL entry intact. A manifest whose pruning
     would leave an instance-less `override="true"` HAL is left unchanged,
     because libvintf treats such an entry as disabling every same-name HAL.
     Compatibility matrices and framework manifests are never touched.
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

No LSPosed or Zygisk component is used by this feature. Vendor hard-coded feature
answers may bypass `SystemConfig` and need firmware-specific validation. Read-only
`ro.strongbox.*` system properties are left unchanged.

When StrongBox masking is active in the current boot, Ommega aligns all four
StrongBox surfaces while keeping `keystore2` startup and `ISharedSecret`
negotiation intact:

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
3. **ServiceManager runtime registry**: during `service.sh`, an asynchronous
   background pass waits for `sys.boot_completed=1` and a brief settle window. It
   requires evidence that the running `keystore2` finished shared-secret
   negotiation (and, on Android 16+, the RootOfTrust transfer that follows it and
   may call StrongBox) in that process's own log; the evidence is captured early
   so log rotation cannot hide it. Without that evidence the HAL keeps running.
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
   while still observing `android.hardware.strongbox_keystore = false`,
   Keystore2 `HARDWARE_TYPE_UNAVAILABLE`, and no StrongBox entry in
   `servicemanager`.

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

Stopping the HAL sends it a normal init stop while no Ommega component is calling
it; Ommega cannot observe whether another platform client (such as `rkpd`) is in
the middle of a StrongBox call at that instant, and clients that wait for every
declared `IRemotelyProvisionedComponent` instance may wait for the stopped one.
Validate this behavior on a disposable device before relying on it.

The mask does not change certificates or migrate existing keys. While the mask
is active, keys already created for `SecurityLevel::STRONGBOX` are unusable:
`IKeystoreService::getKeyEntry` returns `SYSTEM_ERROR` for them, matching stock
`keystore2` behavior when the key's KeyMint instance is missing. The same keys
work again after the mask is turned off and the device restarted.

To restore the device's own declarations and StrongBox HAL, turn both switches
off, save and restart A. Another enabled capability-mask module can still hide
the same declarations; disable the standalone StrongBoxCapabilityMask LSP module
when using these controls. Removing or disabling Ommega also removes all generated
overlays on the next boot. This feature and its restart notice apply only to the
A-side module.
