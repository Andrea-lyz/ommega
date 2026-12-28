# Ommega UI

The A/B module WebUIs share local CSS tokens and small JavaScript presentation helpers. The existing one-A / one-B routing and configuration formats are retained. The B Android app uses Compose Material 3 with the same colors and information hierarchy.

## Surfaces

| Surface | Navigation | Runtime data |
| --- | --- | --- |
| A module WebUI | Overview / Apps / Settings | Recorded KeyMint relay verdict, daemon PID, SOTER watchdog snapshot, installed version |
| B module WebUI | Overview / Connection / Settings | Local relay PID, current OS/SPL properties, saved connection summary |
| B Android app | Overview / Connection / Settings | Android relay StateFlow, configuration drafts, manual diagnostic results |

A SOTER identity management opens full list/detail pages with one master switch; turning SOTER off keeps assignments but stops the software TA, and every app policy card shows that state. App policy cards inherit the configured default or select one ready identity, with shared-UID groups updated together. Private-key import submits only an on-device file path to the Rust policy writer; no private PEM enters the WebUI. Changes compare the loaded snapshot and are verified before showing success. See the [SOTER identity contract](../a-side/source/docs/SOTER-ROUTING.md) for session, failure and UID-less metadata semantics.

KeyMint and SOTER are separate paths from A through Server to B. A SOTER `ledger` value indicates that its ledger file exists; it is not a key count. The A relay health file is event driven, not a heartbeat. A running B process is not proof of a server connection. Missing data stays unknown, and expired SOTER snapshots are labeled stale.

Language defaults to the system: Chinese locales use simplified Chinese; other locales use English. System / Chinese / English and system / light / dark overrides are available. Only appearance and app-list sort preferences are written to WebView storage. Tokens are masked, and configuration credentials stay in the existing device configuration files. Language changes ask before discarding unsaved form values.

A places Global scope directly below the app search bar. Each application opens a policy page with individual scope, takeover mode, authentication signing and CPU/device-property controls. The authentication-signing, local-keygen-EWMA and CPU/device-property cards only matter with a relay in the path, so they are hidden while the daemon reports the local mode in `data/relay-mode`; scope and takeover mode stay available in both modes. Global scope pauses the individual scope switch while app policies remain available. Browser history, native WebView back events and the Back button return to the list. An inherited auth policy remains effective until a specific mode is selected.

Positive key ID compatibility is deprecated and has no switch in A's Settings. Its glue (reader, compare-and-swap writer and Settings refresh) is kept behind `OMMEGA_COMPAT_SETTING_SHOWN` in `webui-compat.js`, so an existing `target-compat.toml` is still parsed but can no longer be changed from the WebUI.

A's System capability mask entry opens a dialog with independent StrongBox and
device ID attestation mask switches. Both default to off. Saving verifies the
stored policy and keeps the restart notice visible. The dialog uses the existing
theme, scroll and back handling, wraps feature names on narrow screens and shows
when its system configuration is not mounted. See the
[capability mask contract](../a-side/source/docs/SYSTEM-CAPABILITY-MASK.md).

A's Apps overflow menu appears below global scope and contains refresh, add-system-app, Sort by SOTER requests and Sort by certificate requests. Counter sorts order whole app rows from most requests to least, preserve ties and search visibility, and a second click on the selected sort restores the default order. The selection is remembered in WebView storage. Actions use compact single-line labels and 48px touch targets; the active counter sort has a checkmark and supports Enter or Space. The opaque menu surface has a themed border and shadow with a dimmed backdrop; styling applies to the component's painted Shadow DOM surface, not its display-contents host. Bulk select/deselect actions are not exposed: scope changes only through an application's own page. Each individual scope switch compares `target.txt` with the read snapshot before writing, changes only that package's entry, and verifies the result. The list is always the system's installed-app set, so an app that was never added to the scope is still visible with its switch off. Global scope ignores `target.txt` during interception and pauses individual scope switches. Adding or removing a system app only changes `system_app`; it never writes `target.txt`. If the CPU feature is disabled with other apps already saved, use the CPU settings available on that app page to avoid silently enabling the other apps. Global configuration, language, help and about are in Settings. The remote dialog masks the token by default and groups advanced options without changing their saved values. A packages only the English and simplified Chinese translation files.

App-list certificate badges count successful attestation requests after the chain is validated and the generated key is saved. Relay and local attestations are counted in separate tables of the existing A-side `keymaster.db`, and the status reader reports the table that matches the mode the daemon published in `data/relay-mode`, so both the badges and the overview follow the active mode. Failed calls and internal retries are not counted. The counters begin with this version; ordinary restarts preserve them, while resetting that database also resets them. Writes run asynchronously and never change the attestation result; a full queue, an interrupted pending write, or a persistently unavailable database can lose a sample. If the authenticated caller shares a UID, each package in that UID displays the same shared count with a shared-UID label; individual callers cannot be distinguished. Server-keybox responses count as relay requests.

The A/B top refresh buttons await their complete status read, expose a busy state and queue one fresh follow-up when explicitly requested during a read. Automatic polling pauses in hidden pages; manual reads bypass polling throttles. Read-only callbacks stop waiting after 12 seconds of command run time without terminating any device process. Failed or partial reads are reported and release the action for retry. Writes and SPL apply operations do not gain a timeout, cancellation or automatic retry. Refresh motion follows the system's reduced-motion preference.

A's top refresh reads local health, SOTER, version, saved scope count, the effective relay mode, both keybox slots, cached B properties and the configured B's live server status/battery. In Apps it also re-enumerates installed user apps and visible system apps, reloads policies/counters and preserves search and the editor's original compare-and-swap snapshot. The Apps menu refresh invokes this same reader and suppresses the vendor's duplicate loader. Startup and later legacy app-load entry points also join this queue, so a delayed bootstrap cannot clear a manually refreshed list or search. First-load app labels use the local dictionary, then small metadata batches; a rejected batch is retried package-by-package so one bad reply cannot turn a whole page of apps into raw package ids. If only global scope is unreadable, the readable list remains visible, scope controls stay disabled and refresh reports an incomplete read.

The Apps list is rebuilt from the system's currently installed packages on every startup and manual refresh. It is not filtered or projected from `target.txt`: every installed app is shown, with the per-app switch reflecting whether its package is currently in `target.txt`. Refresh never writes `target.txt`, and an uninstalled package remains in the file until the user changes that app's scope; no uninstall cleanup runs. When global scope is enabled, the backend ignores `target.txt` for scope decisions and the individual switches are paused. The search field is a native `<input>` rather than a Material text field, so Android IME composition is handled by the platform instead of being reset by component re-renders. Settings refresh re-reads compatibility and system capability summaries; dialog reload actions remain separate. A local status read does not issue a new attestation or regenerate a property snapshot.

B's top refresh works on Overview, Connection and Settings and awaits saved relay configuration, process/version/OS/SPL status, read-only SPL minimum/applied-target status and the configured device's server status. It bypasses the 20-second server throttle. Connection reread, SPL reread and opening SPL/About also refresh these sources. Automatic and global reads preserve dirty relay/SPL drafts; explicit section rereads ask before replacing only that section's draft. A newer saved config refreshes summaries and the server target without advancing an unsaved editor's original CAS digest. `spl-control.sh status --readonly` computes the same floors without creating origin/baseline/applied/config files or applying properties/restarting a service.

A's relay badge and icon report the recorded outcome of the last request; the record time is shown in the card footer. A certificate response that fails validation or key storage also records a failure after the HTTP response, while a more specific server error is retained. Only a recent failure raises an alarm; an older one stays visible as a record, and a recovered relay is not reported as a failure. The daemon publishes the verdict of the last request next to the timestamps, because a failure and a success inside the same second cannot be ordered by time. The reason the relay gave is shown below the result. The B overview reads the locally saved property snapshot and shows the device ID configured in the WebUI file; this ID does not prove a connection. In local mode (`remote: false` in the flat relay config, or the `[remote]` table when that file is absent) the B card is replaced by the material this device signs with: the security level each keybox slot carries, read from its leaf certificate's `O`/`T`, the remaining validity, the newest local key generation taken from the keymint log and the local attestation total. A slot whose level disagrees with its file, a missing TEE chain or an expired certificate is listed as a warning chip, which is the same mismatch the AProbe detector reports as A20. The relay badge, latency and battery rows belong to the B card and are not shown in local mode, and the trust diagram reads A → local TA → keybox. The verdict card switches with the mode as well. Local mode has no relay request to report, so it follows the newest `event=generate_total` line of the local keymint log and never reads `remote-health.json`; `attestation_completed_at_ms` and the per-app certificate counters are written by the relay path only, so neither drives this card. The label, card title, badge (relative age), footer labels (`签发时间` / `执行方`) and emblem are worded and drawn for the local path, and the shield stays visible on an old result where the relay icon falls back to a bare clock. The connection badge checks the server's public status for that device's recent polling and becomes unknown if the status cannot be read. Complete-request latency is shown only for a successful validated response carrying a B task ID; a server-keybox result clears it, and a failed latest relay verdict displays no latency. B battery data is taken from the exact configured device row in `GET /api/status/`: integer `battery_percent` (0–100), nullable boolean `battery_charging` and `battery_updated_at_ms` (server receipt time). A shows percentage and known active charging state only for an online device whose report is at most 90 seconds old and no more than 60 seconds ahead of the response's `server_time_ms` (falling back to A's clock only for older servers without that field). Missing, unsupported, malformed, offline or stale data clears the display instead of keeping an old value or inventing 0%. B samples read-only battery sysfs with a five-second in-memory cache and carries optional telemetry on its existing authenticated poll. Neither a new HAL/TEE request nor a persistent runtime file is needed. Both the B relay and server must support telemetry; older servers/APK producers remain compatible but show no battery data. See the [B telemetry protocol](../b-side/source/README.md#battery-heartbeat-telemetry).

A runs its root commands through `ksu.spawn` when the manager answers a one-time `true` probe with a clean exit within 3 seconds; otherwise it keeps `ksu.exec`. `ksu.exec` executes the whole command inside the JavaScript call and freezes taps and scrolling for its full duration, while spawn returns after a fixed start cost and streams output lines that are joined exactly as exec returns them. Spawned commands still run one at a time in issue order, and each waits until no finger is down and scrolling has been quiet for 160 ms, or until it has waited 600 ms. Spawn reports only zero or non-zero exit status, which is all the WebUI distinguishes.

B uses the same bridge. The reads of one refresh are independent and run side by side; saves run alone and have no timeout. Background polls skip the SPL and OS property read (about a second) while its sheet is closed, keep the last server verdict on screen while they ask again, and leave the refresh button alone.

B keeps at most one history entry above the overview, however many tabs were visited: back returns to the overview, and back from there leaves the WebUI. An open sheet takes the first back. A page must not overflow sideways while it slides: Android would widen the layout viewport and drop the dock below the screen (see `b-modern.css`; `editions-smoke.mjs` checks it).

Both module WebUIs default to Solid. Settings > Interface style switches immediately to Liquid Glass and back without reloading the page. Only the choice (ommega.ui.edition) is saved. Solid uses native controls without WebGL, SVG refraction or backdrop blur. Liquid Glass enhances the same pages with WebGL2 where available; a failed/lost context keeps readable CSS and native controls. Reduced transparency forces opaque rendering without changing the saved choice.

The A page scrolls inside `body` while the document root never scrolls, because Android's native overscroll stretch distorts the whole WebView, fixed dock included, and CSS `overscroll-behavior` does not reach it; there is therefore no overscroll bounce. `body` extends 1px past the viewport so Chromium does not promote it to an implicit root scroller, and the app detail page saves and restores the list position on `body`. On phones the dock rests 5px above the bottom inset, leaving about the same visible gap above the gesture bar as below it once its shadow is taken into account. The diagnostics glue routes the initial view after the whole bundle has been evaluated, so opening the WebUI on the overview always builds the recent failures card.

The side rail and desktop navigation start at 761px; narrower WebViews keep the bottom dock. The B connection log controls stack in one column so their level selects stay readable beside the rail.

B's Overview, Connection and Settings use the shared dashboard, form-card and action-row surfaces. The relay, SPL and configuration commands and their element IDs are unchanged.

Legacy setting dialogs keep their original handlers while the simple forms use the design field and switch markup: boot hash/key, SOTER toggles, help and about are rebuilt on the sheet surface, and the remote vendor controls use the shared field skin. Automation is a full page now, not a sheet: it imports the user's own CDI seed bundle and keybox files (nothing is shipped with the module), shows the resolved security level, chain kind and expiry of both keybox slots, and renews RKP chains on the schedule the server publishes in `time_to_refresh_hours`. A manual issuance needs two clicks, the second one after the "frequent issuance" warning, because the registration identity behind a chain is tracked server-side. On narrow screens they open as a bottom sheet with a handle, header and close control. The app list keeps the vendor DOM and uses the design panel with flush rows and scope hints. There is no save button: the detail switches and global scope persist themselves. The search field is a native input (not a Material text field) so Android IME composition for Chinese/Japanese/Korean is not reset by component re-rendering. Keybox, mode, file selector, uninstall and add-system-app dialogs use the same sheet surface and design controls.

While a dialog is open the navigation and floating actions fade with the covered page and stop looking actionable. The back gesture closes the topmost dialog instead of switching the dashboard view. The app list keeps enough room to scroll its last card clear of the navigation dock.

B SPL and OS values can only increase. Their minimum is the highest of the device original, currently reported value and recorded applied target; blank fields keep the current effective value. The settings dialog separately displays original values, `FLOOR_*` minimums and `APPLIED_*` targets. Recorded dates are retained. Restoring factory dates requires a factory reset; see [B date controls](../b-side/source/SPL-PERMANENT-DATE-IDENTITY.md).

## Build and previews

```sh
npm ci --prefix ui/liquid-preview --ignore-scripts --no-audit --no-fund
npm run --prefix ui/liquid-preview build:webui
npm run --prefix ui/liquid-preview check:webui
node ui/build.mjs --check
node ui/build.mjs --side=a  # or --side=b
node --test ui/tests/*.test.mjs
npm ci --prefix ui
npm run --prefix ui design:build
node ui/preview.mjs
```

`build:webui` regenerates the checked-in, dependency-free `ui/shared/editions.js` and `editions.css`, then updates both module webroots. `check:webui` and `node ui/build.mjs --check` are read-only consistency checks. `node ui/build.mjs --side=a` or `--side=b` copies the checked-in generated bundles offline without npm. The fixed upstream Git-blob cache under `ui/liquid-preview/.glass` is needed only when regenerating the shared edition bundle. Only the production `module.jsx` entry ships in A/B; the separate `npm run --prefix ui/liquid-preview build` output remains the standalone preview and is not part of either module. `node ui/tests/editions-smoke.mjs` checks the packaged A/B pages against the local `node ui/preview.mjs` mock server after installing the locked `ui/liquid-preview` dependencies; it blocks external requests and does not touch any device.

Open `http://127.0.0.1:4179/a/`, `/b/`, or `/openui/`. The A/B previews use inert fixtures and block mutation commands; no device is connected. The OpenUI preview uses actual `@openuidev/react-ui` Card, Button and ThemeProvider components and local sample data. It is a development artifact and is not included in either device module. OpenUI primitives work without an LLM; no cloud/model endpoint is required by these previews.

The shared design layer lives in `ui/shared/material-you.css` (tokens and components) and `ui/shared/icons.js` (the 31 line glyphs copied from `ui/material-you-preview`, plus a staggered dashboard glyph so Overview and Apps stay distinct). `ui/shared/modern.css` only aliases those tokens for the older `om-*` selectors, so the design preview and the packaged pages keep one visual source.

The shared assets are copied into both independent module packages. CI checks that they match their sources. A's existing prebuilt app list and all dialog IDs are preserved. Its compatibility glue is regenerated using `python a-side/source/scripts/webui-patch.py`; the baseline reflects the already-modified vendor bundle from master `1d214a4`, verified before updating it.

Browser smoke test (against the preview server, with Playwright installed or `PLAYWRIGHT_MODULE` set to a local Playwright package):

```sh
node ui/tests/browser-smoke.mjs
```

It checks Chinese/English, light/dark, 320–1024 px layout, refresh loading/duplicate-click/error/retry behavior, reduced-motion support, A remote dialogs and SOTER identity pages, B form loading and token visibility, B SPL minimum/applied-target display, and the OpenUI prototype. Screenshots and results are written to ignored `ui/test-results/`.

`node ui/tests/refresh-battery-smoke.mjs` loads the actual packaged A/B pages with in-memory bridge fixtures and local browser routes, without a listening server or device. It checks percentage boundaries, charging/unknown/stale/offline/device isolation, app list and settings rereads, delayed-bootstrap and cross-control queuing, retained drafts/search, forced server polling, completion ordering, missing-callback retry and 320–1024 px layouts in Chinese/dark and English/light. `ui/tests/refresh.test.mjs` covers shared forced/queued/hidden/error semantics; `ui/tests/b-refresh.test.mjs` executes the B controller with mock DOM/bridge and virtual timers.

`node ui/tests/capability-smoke.mjs` checks the A capability dialog with the same
Playwright setup. It loads packaged assets directly with an in-memory bridge,
requires no preview server and writes screenshots to `ui/test-results/`.

`node ui/tests/soter-smoke.mjs` loads the actual packaged A page with local asset routes and an in-memory bridge. It covers identity list/detail navigation, rename, file-path-only key imports with persistence failure/success, defaults, shared-UID app selection, stale-write rejection, disabled empty defaults and 320/393/1024 px layouts. It never contacts a device or relay. `ui/tests/soter-policy.test.mjs` covers the same management error boundaries without a browser.

## Android preview and validation

```sh
cd b-app/source
./gradlew :app:assembleDebug -PuiPreview=true
```

The preview has application ID `org.ommega.deviceb.preview`. Relay service and boot receiver are disabled in its manifest, action callbacks do not run, and the UI clearly labels all state as sample data. Normal builds omit `-PuiPreview=true`; CI creates the regular B APK. Compose BOM 2025.12.01 intentionally matches the existing SDK 36 / AGP 8 toolchain.

Local validation on 2026-10-21:

- 50 host JavaScript tests passed: presentation 8, B configuration 10, A compatibility 11, stubbed B SPL controller 21. No real HAL/device calls were used.
- B Android Release assembled, lintVital passed, two native unit tests passed. Preview Debug assembled.
- Five browser smoke cases passed without JavaScript runtime errors, including a real OpenUI component render and nested-dialog closure through buttons, browser back and native WebView back.
- Mobile MCP on A (`PJZ110`) verified the separate native preview, Chinese system adaptation, manual English switching, and dark theme. Production A/B modules and the real relay/TEE paths were not deployed or exercised as part of this UI change.
- Compose compiler: 10/10 named restartable composables skippable; all composables 67/76 (88.2%), Strong Skipping enabled. See [Compose audit](../b-app/source/COMPOSE-AUDIT-REPORT.md).

## Deployment and rollback

Keep the existing module/APK as the rollback artifact. For A, replace only the module UI through the normal tested module package, preserving its device configuration. B deployment requires the separate explicit approval and preflight in `AGENTS.md`; local implementation and CI are not B deployment approval. Do not run manual Keystore diagnostics or restart services merely to validate the new UI. A WebUI-only deployment can be rolled back by restoring the backed-up webroot; no reboot or HAL reload is needed for static assets.

Restoring B UI assets does not lower an applied date. Preserve B's `spl-applied.conf` and its recorded floor when changing module versions.

Design reference: [OpenUI standalone components](https://github.com/thesysdev/openui/tree/main/packages/react-ui), [Compose state](https://developer.android.com/develop/ui/compose/state), [Compose lifecycle](https://developer.android.com/develop/ui/compose/lifecycle).

## Diagnostics

The A-side WebUI ships a staged diagnostics area instead of scattered debug
switches:

- **Settings → Diagnostics and support** is the only entry point.
- **Level 2** owns the single debug-logging master switch. Turning it on writes
  `config.toml [main].log_level` (debug, or trace when already trace),
  `[remote].debug_logging` and the flat `debug_logging` key. KeyMint applies the
  level through its config watcher and nothing is restarted. The old switch
  inside the remote-connection dialog was removed.
- After reproducing a problem the user unlocks the feature pages; the unlock is
  persisted in `localStorage` and cleared when the master switch is turned off.
- **Level 3** pages, each a problem/result/advice checklist:
  request failures, native device probe, KeyMint, injector, relay, device
  property view, SOTER.
- The request-failure page aggregates one row per app and error code with the
  occurrence count and last timestamp, hides system identities (uid < 10000 such
  as keystore), and offers a copy-summary button.
- The device probe runs read-only checks through the root bridge. The optional
  AProbe app ships in `probe/a-probe.apk` (release signed) and is installed from
  the page, which also registers the package for CPU/device properties and sets
  its auth-signing policy to auto.
- **Clear logs** deletes every module log. The services recreate their log
  files on the next write, so nothing is restarted.

Strings are bilingual through `text(zh, en)` / `ommegaUiLocalize`. Unit tests
for the pure parsers live in `a-side/source/scripts/webui-diagnostics.test.mjs`.

Run them with:

```sh
node --test --experimental-test-isolation=none scripts/webui-diagnostics.test.mjs
```
