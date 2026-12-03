# Authentication-signing policy

The WebUI's **Apps > [app] > Authentication signing** card controls eligible new
EC/RSA signing keys in relay mode. The default mode is Auto:

| Mode | New eligible key |
| --- | --- |
| Auto (default) | Preserve the requested authentication policy for a recognized probe (relayed to B); certify other eligible requests locally on A. |
| Payment compatibility | A verifies authentication and signs locally. A's local keybox issues the certificate. |
| Preserve authentication | B keeps the requested authentication requirements and signs with its hardware key. |

The compatibility path keeps the caller's authentication policy and certifies
the key locally: A's keybox signs the chain and A's KeyMint enforces the token the
app produced, so USER_AUTH_TYPE, AUTH_TIMEOUT and the absence of
NO_AUTH_REQUIRED describe the key exactly as the app requested. The existing A
authorization path checks the HAT MAC, user/authenticator ID, allowed
authentication type and operation challenge or timeout; password fallback is
supported. No relay request is made for these keys, so B never holds an
authentication-bound key it cannot use.

This policy applies only with remote mode enabled, an attestation challenge,
no caller-supplied attestation issuer, a user secure ID and nonzero auth type,
and purposes limited to SIGN/VERIFY. Decrypt/agreement, attestation issuers,
trusted presence, trusted confirmation and on-body requirements retain their
existing behavior. Requests without a challenge retain local generation.
When a request selects B, remote unavailability returns an error rather than
switching to a local keybox. A's native StrongBox backend is outside this policy.

## Token verification boundary

Localization also rebases the token timestamp onto A's boot clock, so timeout checks compare one clock.

Before a system HAT is re-MACed with Ommega's local key, its shape and original
MAC are verified through A's native KeyMint verifier. This applies to direct and
mirrored ingestion. System addAuthToken success means caching, not a TEE MAC
verdict. A mirrored verification/localization failure is logged and dropped from
Ommega while preserving the successful System result; a direct failure is returned.
Invalid tokens never reach ENFORCEMENTS through this default path.

The existing main.force_skip_system_biometric_hat_verification setting is an
explicit insecure override, defaults to false and emits a warning when used. It
is not automatically enabled for mirrored calls. Turning it on removes the original
MAC guarantee and must not be counted as passing the strict authentication gate.
The verifier may generate/cache a native A-side HMAC verification key; it never
contacts B. Deployment requires A-side authentication/lockscreen regression tests.
No credential, CE super-key, request-flag or key-storage policy is changed.

## Creation policy

Auto makes a decision for each new key. Its known authentication probes must
match a complete creation contract:

- **TrustAttestor probe**: alias `TrustAttestor_silent_auth_<UUID-v4>`, EC P-256,
  SIGN/VERIFY, SHA-256 only, auth type 3, a 32-byte attestation challenge,
  per-operation authentication (timeout absent or zero), and no unlocked-device
  requirement.
- **DroidGuard paired attestation probe**: alias `unstable.<32-or-64-hex>.B<i64>`
  (generated alongside an unauthenticated `.A<i64>` sibling and verified via
  `begin()` + certificate comparison without `finish()`), EC P-256, SHA-512,
  standard auth type (`1..=3`), positive `AUTH_TIMEOUT`, and a non-empty
  attestation challenge.

The general eligibility checks above also apply. A probe name alone or generic
biometric key parameters do not select preservation for ordinary apps.

As a defensive fallback in **Auto** mode, calls from GMS's dedicated DroidGuard
sandbox process (`com.google.android.gms.unstable`, verified via the trusted
injector's literal `/proc/<pid>/cmdline` `argv[0]` together with caller package
`com.google.android.gms`) also preserve B's hardware chain even if DroidGuard
changes its alias or key parameters across updates or devices. Main GMS
processes (`com.google.android.gms`, `.ui`, `.persistent`), Google Pay, Google
Wallet, Play Store, and banking apps keep payment compatibility for eligible
auth-bound keys so FIDO2, Passkey, and UPI biometric `finish()` signing continue
to work on A (while their non-auth integrity keys already bypass this policy and
stay on B).

For eligible requests, explicit Payment compatibility always uses the A-side
local key and explicit Preserve authentication always uses B. Neither explicit
mode is subject to Auto recognition. B's hardware key cannot be authenticated
with A's HAT, so a preserved key can return -26 after A authentication.

The decision is resolved once per creation and reused through retries. There is
no mutable global or thread-local request mode. Existing keys are not changed.

## Scope and exceptions

Scope first decides whether a caller reaches Ommega. An app exception overrides
the default auth-signing mode only for callers already in scope. Exceptions
remain saved and effective when global scope is enabled, and do not enroll an
out-of-scope app. Core system-service exclusions remain unchanged.

At key creation, the trusted injector supplies the caller package identities
for both individual and global scope. A manually added system app admitted by
its process and SELinux identity uses its resolved package. Regular app UIDs use
the complete package list, independent of the size limit on the attestation AAID.
If overrides for a shared UID conflict, Preserve wins over Auto, which wins over
Compatibility; packages without an override do not cancel an explicit override.

The Apps page places **Global scope** below its search bar. Search uses a native
text input outside the legacy header, with its own controller and text-selection
styles. The retired vendor editor is disabled and hidden. Android WebView does
not give a document-parsed input a text-editor connection, so the field is
recreated once when the Apps view opens, before the user touches it, and focus
is always left to that touch; preparing it during the tap loses the connection.
Navigation does not focus an editor or request the soft keyboard. App-list
refreshes notify the search controller without reading or writing editor text;
filtering waits until IME composition finishes. Search matches app names and
package ids, not policy or certificate badges. Only the explicit Clear action
resets the search text.
App names come from the manager's injected package bridge. Android WebView only
answers a bridge method called through its injected object, so every label query
keeps the live `ksu` receiver; the page falls back to the packaged
`applist.json`, then to the package id, when the bridge is unavailable.
Each app can inherit the global default or explicitly choose Auto, Payment
compatibility, or Preserve authentication. Choosing a mode saves an override
for just that app, even when it matches the current default. Selecting **Use
global default** removes just that app's override. The policy page remains
accessible in global scope.
Browser history, native WebView back events, Escape and the Back button return
to the application list.
The **Positive key ID compatibility** switch is a separate global setting in
Settings and is saved independently of the application scope list.

## Storage and saving

The policy file is `/data/misc/keystore/ommega/data/auth-signing.toml`. The manager
reads the same file through `/data/adb/ommega/ommegadata/data/auth-signing.toml`:

```toml
version = 1
default = "auto"

[apps]
"com.example.app" = "preserve"
```

Allowed modes are `auto`, `compatibility` and `preserve`. No file means Auto
without exceptions. Unsupported versions, malformed files and unreadable
configurations cause an explicit error for affected new-key requests; they
never silently select a different policy. Parsing is cached by file metadata,
and atomic replacements are observed on subsequent key creation without a
service restart. Neither TEE nor StrongBox reads a separate copy.

The WebUI uses the packaged Rust `ommega-auth-policy` writer. It validates the
replacement, locks the data directory across the source-byte comparison and
atomic rename, preserves metadata, fsyncs the file and directory, and rejects
stale input or a concurrent editor. Locks release when the process exits. Its
operations use fixed destinations and do not initialize Binder, HALs or a daemon.
The same executable separately writes the app scope, system-app list and security-mode files;
its auth operation writes only the auth policy. The UI verifies the saved
policy by reading it back. Scope changes and the optional AProbe setup leave
this file unchanged. Read/parse/save failures remain
visible and do not report successful payment or detector validation.

Only newly created keys use changed policy. Existing keys keep their keyblob,
public key and B policy; they never change backend or regenerate after an
authentication failure. Re-enrollment through an application's normal flow may
be needed to create a new key and register its public key. Do not clear system
Keystore or GMS data as a policy update step.

## Trust boundary and validation

Authentication in compatibility mode is enforced by A's software service, not
B's hardware. The application key is held and used on A; the relay and B are not
involved. This mode does not provide B-side hardware user authentication.

A detector's probe result does not establish the compatibility key's hardware
authentication guarantees. Authenticated signing, detector acceptance and
wallet/payment acceptance require separate device tests. The A-side injector
and KeyMint daemon are built from the same release. The policy needs no B-module
or server update.

## Locally certified keys and the StrongBox keybox

Keys certified on A keep their authentication policy in the certificate. The
chain that signs those certificates is selectable between the two keybox slots:

- **TEE** (default) uses `keybox.xml`, the ordinary batch chain.
- **StrongBox** uses `keybox-strongbox.xml`. Install the dedicated StrongBox
  keybox first; without it the request falls back to the TEE chain and logs
  `chain=strongbox-unavailable`. When **System capability mask > Mask StrongBox**
  is enabled, the StrongBox slot is disabled in the WebUI and automatically
  degrades to the TEE slot; at runtime the TA also overrides `source=strongbox`
  to TEE and logs `chain_override=tee reason=strongbox_masked`.

The selection lives in `/data/adb/ommega/ommegadata/data/auth-signing-keybox.conf`
as `source=tee` or `source=strongbox`, and is changed from **Settings > Fingerprint
signing keybox**. It only affects certificates issued after the change;
existing keys are not re-signed.

The decision is logged per request:

```
event=auth_signing authorization=A signer=A certificate_policy=local ...
event=auth_signing chain=tee
```

Only the chain changes: the key's own security level, the KeyDescription fields
and A's token enforcement stay exactly as before.
