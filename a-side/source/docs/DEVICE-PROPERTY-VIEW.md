# Device-property view

Some applications attest *device properties* (brand, device, product,
manufacturer, model, SoC) together with their key. Android's keystore client
collects those identifiers from the application-visible properties before key
generation. When an application
runs on A but its attestation is signed by the relay peer B, the identifiers A
supplies do not belong to B, and B answers `CANNOT_ATTEST_IDS` (-66). The
device-property view closes that gap: for selected applications only, the
properties A reports are replaced with the identity recorded in the relay
profile.

## Scope

The view is applied inside the selected application's mount namespace. Host
properties are not modified, and applications that are not selected keep the
host identity.

Enable it per package and choose the profile in **Settings → App policies →
CPU and device properties**. The configuration lives in
`/data/misc/keystore/ommega/data/cpu-mask.conf`:

```
version=1
enabled=true
package=net.one97.paytm
```

The profile is the snapshot the relay published at
`/data/misc/keystore/ommega/data/cpu-mask-profile.conf`. The view only applies
to processes started after it is enabled; restart the target application.

## What is replaced

- The identity five (`ro.product.brand`, `device`, `name`, `manufacturer`,
  `model`) and `ro.soc.model` are mandatory. A profile missing any of them is
  rejected before anything is mounted.
- Partition aliases (`ro.product.vendor.*`, `ro.product.system.*` and the other
  product partitions) follow the identity values.
- The dedicated attestation properties (`ro.product.*_for_attestation`) receive
  the target identity instead of being cleared. Vendors disagree here: many
  leave them unset, while some (Xiaomi, for example) keep the real values. The
  application reads these properties first, so publishing the target identity
  makes it request exactly what the relay can attest.
- `ro.build.version.security_patch` and `Build.VERSION.SECURITY_PATCH` retain
  A's original values, even when B's 95-field identity snapshot contains a
  different SPL. The wire slot is retained but is not a target for a B SPL write.
  Other supported B identity, SoC and build fields keep their existing projection.
- Values longer than the 92-byte short-property form (build fingerprints,
  `ro.build.version.known_codenames`) are left untouched. The readonly property
  area cannot carry them, and the host snapshot cannot represent them either, so
  they are reported as `long property retained` and skipped.
- Properties the host never defines (the `ro.product.odm_dlkm.*` family on
  devices without that partition) stay absent. The readonly area cannot gain
  entries, so they are reported and skipped rather than failing the view.


## Local manufacturer mode

When the daemon is in local mode, **Settings → App policies → Device properties**
configures a separate local view in
`/data/misc/keystore/ommega/data/local-device-props.conf`, using the same
version/enabled/package scope format. The KeyMint daemon extracts the
manufacturer from the RKP provisioning-information extension in the nearest
keybox certificate to the root, preferring the StrongBox keybox and falling back
to the TEE keybox only when that keybox is authoritative. It publishes the result
as `/data/misc/keystore/ommega/data/local-device-profile.conf`.

Adding, replacing, renaming away or deleting `keybox.xml` or
`keybox-strongbox.xml` immediately republishes the local manufacturer: the
StrongBox keybox is preferred, then `keybox.xml`, and the profile is cleared
when neither carries one. Already-running target apps must be reopened to see
the new value.

This local view is deliberately narrow. It projects only
`ro.product.manufacturer` and, when the host already defines it,
`ro.product.manufacturer_for_attestation`; Java `Build.MANUFACTURER` follows the
same value. If the attestation-specific property is absent on the host it stays
absent; if Java carries a concrete manufacturer override while the native
property is absent, the Java override is cleared so Android Keystore falls back
to `Build.MANUFACTURER`. Brand, model, device, product, SoC, SPL, fingerprints,
partition aliases and unrelated properties are not modified.

The projected manufacturer is a display value only. KeyMint never uses it for
attestation: every caller, regardless of package, shared UID or keybox, is
checked against the TA's provisioned manufacturer ID, and a mismatching
requested ID fails with `CANNOT_ATTEST_IDS`. An unrequested manufacturer is not added to the certificate by this
feature. A requested manufacturer that cannot be attested fails the request.

Local and remote policy are strictly isolated by the `relay-mode` marker. A
missing, unreadable or unrecognized marker disables the property view without
fallback to either config family, and writes for the inactive mode are
rejected. A missing or invalid keybox manufacturer makes enabling the view
unavailable. An active standalone MaskCPU module is rejected in both modes.
The local view applies to newly started scoped app processes; reopen the target
app after saving.

The `companion post-specialize shared status` line is not a final result: it
only records that injection was attempted. Diagnostics treats the per-app
`local device-property view complete=yes/no` / `B identity view complete=yes/no`
line as the final app self-check, requires **Diagnostics → Enable debug
logging** plus an app restart for those lines, and reports them as an in-app
view self-check, never as hardware attestation.

## Self-check

After the mount the companion compares the native and child tuples with the
expected values. The check mirrors the injection policy: long values, values
absent on the host, and dedicated properties without a target are not treated
as errors for B-projected fields. The retained A SPL is stricter: native
get/find/read/callback and child-listing checks must agree with the captured A
value; a missing nonempty A value or a substituted B value fails the check. Java
SECURITY_PATCH is read before and after the other Java writes, never written.
A Java failure rolls back those Java writes and reports an incomplete view; a
successful native phase alone is not complete. Partition aliases that remain
uncovered are counted as informational.

## Logs

The root companion always writes its `MaskCPU` logcat lines. In-app details
(scope, private view, post-specialize status, Java and native/child self-checks)
are written only when the first matching `log_level` in
`/data/misc/keystore/ommega/config.toml` is `debug` or `trace`, as controlled by
**Diagnostics → Enable debug logging** through the WebUI's
`/data/adb/ommega/ommegadata/config.toml` link. The companion reads this setting
for each target-app launch, so restart the target app after changing it.
Missing, unreadable, oversized or non-debug configuration keeps in-app logging off.

A successful view logs, from the companion:

```
MaskCPU : host original readonly values unchanged=yes checked=<n> uncovered_partition_aliases=<n>
MaskCPU : companion metadata reply: sent=yes areas=<n> patches=<n> reply_fds=0 status=0
MaskCPU : companion post-specialize shared status: areas=<n> build_props=<n> status=0 uid=<uid> pidfd_bound=yes mode=<relay|local>
MaskCPU : build.prop view: readable=<n> projected=<n> checked=<n> mismatches=<n> verified=<yes|no>
```

These lines confirm only the companion stage; the app's final self-check
is reported separately.

Refusals are explicit. `experiment refused: ...` names the property and reason.
An optional B property absent on the host is reported as
`host lacks property, keeping it absent`. No property record is inserted.

## Limits

The view does not change A's global properties, does not affect unselected
applications, and does not add properties the host does not define. Readable
partition build-property files that assign properties rewritten by the active
view are projected once in the application's final mount namespace with
read-only bind mounts so they agree with live property values; root-only or
unchanged files and unpatched properties (such as retained host SPL or long
unpatchable fingerprints) stay untouched, and covering mounts are detached only
with non-recursive `MS_SLAVE` so mount peer-group continuity is preserved.

This projection is best effort and never decides whether the view succeeded: a
file that cannot be read, rewritten, labelled, written or bound is skipped and
reported, the property-area view stays installed, and `build_props` in the
companion status line reports how many files were actually mounted. Snapshots
use neutral `.tmp-<pid>-*` names so no module name reaches mountinfo, keep the
original SELinux context, owner, mode and timestamps, and are unlinked after the
mounts are installed.

Projected files are still distinguishable from the partition files they cover:
mountinfo carries a file-level tmpfs mount whose root names the deleted
snapshot, and `stat`/`statfs` on the path report the tmpfs device, filesystem
type and inode, with a `ctime` from when the snapshot was created. The in-app
self-check reads only files that report the `/dev` device, so unprojected files
are counted as unprojected instead of as mismatches.
Kernel and hardware behavior remain A's. This view neither changes native firmware version sources
nor bypasses the remote `a-native-v1` admission contract. B must independently
match A's native four-tag target and revision; a product-identity view is not
proof of hardware acceptance, Wallet compatibility or payment/card support.

The SPL status page reads only
`/data/misc/keystore/ommega/data/spl-status.json`; opening or refreshing it does
not acquire a B profile or invoke a HAL. Firmware, Android properties, frozen
software-TA configuration, cached B profile and certificate observations are
distinct sources. Unknown TA/certificate observations stay unknown. See
[Software keyblob version checks](KEYBLOB-VERSIONS.md) and
[Relay integrity](RELAY-INTEGRITY.md).
