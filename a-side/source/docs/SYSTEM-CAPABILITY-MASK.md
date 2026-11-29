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
     `default` TEE and unrelated HAL entry intact. Compatibility matrices and
     framework manifests are never touched.
   - Turning a switch off (or leaving an invalid policy) deletes all generated
     `/vendor` and `/odm` overlays and prunes empty directories on the next boot.

This requires the root manager's systemless file mounting support. Current
KernelSU versions use a mounting metamodule for module partitions. Late-loading
after Android has initialized `SystemConfig` does not apply changes until the
next normal boot. The dialog checks the visible XML, HAL runtime status and VINTF
overlays, and distinguishes the saved policy from the mounted policy; an absent
mount is reported explicitly.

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
   background pass waits for `sys.boot_completed=1` and a brief settle window so
   `early_hal`, `ISharedSecret` negotiation, and `earlyBootEnded` finish normally.
   It then runs a fail-closed isolation check against init `.rc` files, live
   processes, and `service list`, and stops the vendor StrongBox init service
   only when a single isolated StrongBox service is matched—distinct from TEE
   KeyMint (`IKeyMintDevice/default`) and free of co-hosted `IWeaver`,
   `IAuthSecret`, `IGatekeeper`, `ISecureElement`, `IConfirmationUI`, `critical`,
   or `reboot_on_failure` declarations. Stopping that process triggers
   `ServiceManager::binderDied()`, removing StrongBox entries from
   `servicemanager`'s runtime registry globally (including for apps whose module
   mounts are unmounted) without restarting `keystore2`. If the safety check does
   not pass, the HAL is left running and the reason is reported in the dialog and
   diagnostics.
4. **VINTF device manifests**: the mounted overlays hide StrongBox declarations
   from callers that see the module mount tree. Ommega never performs raw manual
   `mount --bind` calls into `/vendor` or `/odm`; apps whose root manager
   unmounts module overlays may still read the underlying partition XML files,
   while still observing `android.hardware.strongbox_keystore = false`,
   Keystore2 `HARDWARE_TYPE_UNAVAILABLE`, and no StrongBox entry in
   `servicemanager`.

If `daemon-injector` restarts `keystore2` during a hot update (or recovers from
an unexpected `keystore2` restart) while Ommega has stopped the vendor StrongBox
HAL, it temporarily starts that HAL before `keystore2` initializes, waits for
re-injection and `ISharedSecret` completion, and stops the HAL again. Uninstalling
Ommega restores the vendor StrongBox HAL before restarting `keystore2`.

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
