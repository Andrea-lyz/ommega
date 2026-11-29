
import test from "node:test";
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import vm from "node:vm";

const source = await readFile(new URL("./webui-diagnostics.js", import.meta.url), "utf8");

function load() {
  const context = {
    console,
    setTimeout,
    clearTimeout,
    btoa: value => Buffer.from(String(value), "binary").toString("base64"),
    localStorage: {getItem: () => null, setItem() {}, removeItem() {}},
    navigator: {},
    location: {hash: ""},
    window: {addEventListener() {}},
    document: {
      readyState: "loading",
      addEventListener() {},
      getElementById: () => null,
      querySelectorAll: () => [],
      createElement: () => ({style: {}, setAttribute() {}, appendChild() {}, remove() {}}),
      body: {appendChild() {}}
    },
    ommegaUiLocalize: value => String(value).split(" / ")[0],
    ommegaReadOnly: async () => ({errno: 0, stdout: "", stderr: ""}),
    _: async () => ({errno: 0, stdout: "", stderr: ""})
  };
  vm.createContext(context);
  vm.runInContext(source, context);
  return context;
}

const diag = load();

test("system identities are separated from app uids", () => {
  assert.equal(diag.ommegaDiagIsAppUid(1017), false);
  assert.equal(diag.ommegaDiagIsAppUid(1000), false);
  assert.equal(diag.ommegaDiagIsAppUid(10000), true);
  assert.equal(diag.ommegaDiagIsAppUid(10501), true);
});

test("repeated failures aggregate with count and last timestamp", () => {
  const rows = diag.ommegaDiagAggregateErrors([
    {code: "-26", uid: "10501", ts: "2026-11-08 22:00:01"},
    {code: "-26", uid: "10501", ts: "2026-11-08 22:05:02"},
    {code: "-33", uid: "10501", ts: "2026-11-08 21:00:00"}
  ]);
  assert.equal(rows.length, 2);
  const first = rows[0];
  assert.equal(first.code, "-26");
  assert.equal(first.count, 2);
  assert.equal(first.ts, "2026-11-08 22:05:02");
  assert.equal(rows[1].code, "-33");
});

test("probe output parses into rows", () => {
  const rows = diag.ommegaDiagParseProbe([
    "RESULT|A07|HIT|Device properties|attempt failed",
    "not a result",
    "RESULT|PT02|PASS|Key generation|ok"
  ].join("\n"));
  assert.equal(rows.length, 2);
  assert.equal(rows[0].id, "A07");
  assert.equal(rows[0].status, "HIT");
});

test("reason text stays human readable", () => {
  assert.match(diag.ommegaDiagReason("-26"), /认证|authenticated/i);
  assert.match(diag.ommegaDiagReason("-66"), /设备 ID|device id/i);
});

test("level-3 routes require the persisted unlock", () => {
  assert.equal(diag.ommegaDiagRouteAllowed("diagnostics", false), true);
  assert.equal(diag.ommegaDiagRouteAllowed("diag-keymint", false), false);
  assert.equal(diag.ommegaDiagRouteAllowed("diag-keymint", true), true);
});

test("a shared-uid package maps every uid it owns", () => {
  const map = diag.ommegaDiagParsePackageUids([
    "package:com.google.android.gms uid:10120,99910120",
    "package:com.microsoft.appmanager uid:10132"
  ].join("\n"));
  assert.equal(map.get("10120"), "com.google.android.gms");
  assert.equal(map.get("99910120"), "com.google.android.gms");
  assert.equal(map.get("10132"), "com.microsoft.appmanager");
  assert.equal(map.get("99999"), undefined);
});

test("keymint AID failures attribute to the requesting app", async () => {
  const ctx = load();
  const errors = [
    "==keymint",
    "2026-11-09 03:26:50 UTC [ERROR] keymint::keymaster::error - KeystoreOperation::finish",
    "Caused by:",
    "    0: src/keymaster/operation.rs:463 Finish failed for AppUid(10134)",
    "    1: Error::Km(ErrorCode(-30)) for AppUid(1017)",
    "==injector"
  ].join("\n");
  ctx.ommegaReadOnly = async command =>
    String(command).includes("pm list packages")
      ? {errno: 0, stdout: "package:com.microsoft.appmanager uid:10134\n"}
      : {errno: 0, stdout: errors};
  const rows = await ctx.ommegaDiagCollectErrors();
  assert.equal(rows.length, 1);
  assert.equal(rows[0].uid, "10134");
  assert.equal(rows[0].code, "-30");
  assert.equal(rows[0].pkg, "com.microsoft.appmanager");
});

test("checklist renders ticks, warnings and advice only when failing", () => {
  const target = {innerHTML: ""};
  diag.ommegaDiagRenderItems(target, [
    {ok: true, zh: "服务在运行", en: "service running", adviceZh: "", adviceEn: ""},
    {ok: false, zh: "失败 3 次", en: "3 failures", adviceZh: "打开请求异常", adviceEn: "open failures"}
  ]);
  assert.match(target.innerHTML, /✓/);
  assert.match(target.innerHTML, /⚠/);
  assert.match(target.innerHTML, /打开请求异常/);
  assert.doesNotMatch(target.innerHTML.split("⚠")[0], /建议/);
});

test("error rows carry the icon and the aggregated count", () => {
  const rows = diag.ommegaDiagErrorRows([
    {code: "-26", uid: "10501", ts: "2026-11-08 22:05:02", count: 3,
     pkg: "com.example.app", label: "Example", icon: "ksu://icon/com.example.app"}
  ]);
  assert.match(rows, /ksu:\/\/icon\/com.example.app/);
  assert.match(rows, /Example/);
  assert.match(rows, /发生 3 次/);
  assert.match(rows, /最后 11-08 22:05:02/);
});

test("keymint page turns failed generations into an advice row", () => {
  const output = [
    "==mode", 'enabled = true', 'device_id = "op11-b"',
    "==signals", "10", "3",
    "==recent", "2026-11-08 22:00:01 UTC [INFO] certificate_policy=local",
    "==tail", "tail line"
  ].join("\n");
  const items = diag.ommegaDiagPageItems({id: "diag-keymint"}, output);
  assert.equal(items.length, 5);
  assert.equal(items[0].ok, true);
  assert.match(items[0].zh, /中继/);
  const failed = items[2];
  assert.equal(failed.ok, false);
  assert.ok(failed.adviceZh.length > 0);
  assert.match(items[3].zh, /最近 15 分钟/);
});


const splStatus = (sources = {}, status = "unknown") => JSON.stringify({version:1, policy:"a-native-read-only", sources, match:{status}});

test("missing malformed or wrong-version SPL status stays unknown", () => {
  for (const raw of ["", "not json", "null", "[]", '{}', '{"version":2,"policy":"a-native-read-only","sources":{}}', '{"version":1,"policy":"other","sources":{}}']) {
    const items = diag.ommegaDiagSplItems(raw);
    assert.equal(items[0].ok, null, raw);
    assert.match(items[0].en, /unknown/);
    assert.equal(items.length, 7);
    assert.ok(items.slice(1).every(item => /system=unknown/.test(item.en)));
  }
});

test("property and HAL configuration never become firmware or observed TA values", () => {
  const value = {value:20261101, raw:"2026-11-01", source:"property read"};
  const items = diag.ommegaDiagSplItems(splStatus({android_properties:{system:value}, hal_configured:{system:value}, firmware:null, ta_observed:null}));
  const row = prefix => items.find(item => item.en.startsWith(prefix));
  assert.match(row("Android properties").en, /system=20261101/);
  assert.match(row("HAL configuration").en, /not TA proof/);
  assert.match(row("Firmware source").en, /system=unknown/);
  assert.match(row("Observed TA").en, /system=unknown/);
  assert.equal(items[0].ok, null);
});

test("published matches are neutral snapshots and raw values do not replace unknown", () => {
  const items = diag.ommegaDiagSplItems(splStatus({
    firmware:{system:{value:null,raw:"ro.build value",source:"native",state:"unavailable",reason:"not firmware authority"}},
    remote_profile:{system:{value:20261101}}, certificate:{system:{value:20261101}}
  }, "matched"));
  assert.equal(items[0].ok, null);
  assert.equal(items[0].informational, true);
  assert.match(items[0].en, /not certificate validation/);
  assert.match(items[1].en, /system=unknown.*raw=ro.build value.*unavailable: not firmware authority/);
  assert.match(items[5].en, /snapshot, not live HAL/);
  assert.match(items[6].en, /snapshot, not live HAL/);
  const target = {innerHTML:""};
  diag.ommegaDiagRenderItems(target, items);
  assert.doesNotMatch(target.innerHTML, /✓/);
  const mismatch = diag.ommegaDiagSplItems(splStatus({}, "mismatch"));
  assert.equal(mismatch[0].ok, false);
});

test("SPL status route only reads its published file without debug switch, profile fetch or HAL", async () => {
  const ctx = load(), commands = [];
  const out = {textContent:""}, summary = {innerHTML:""};
  ctx.document.getElementById = id => id === "om-diag-spl-out" ? out : id === "om-diag-spl-summary" ? summary : null;
  ctx.ommegaReadOnly = async command => {commands.push(command); return {errno:1,stdout:"",stderr:"missing"};};
  ctx._ = async () => {throw new Error("SPL diagnostics must never mutate");};
  const page = vm.runInContext('OMMEGA_DIAG_PAGES.find(page => page.id === "diag-spl")', ctx);
  await ctx.ommegaDiagLoad(page);
  assert.deepEqual(commands, ["cat '/data/misc/keystore/ommega/data/spl-status.json' 2>/dev/null"]);
  assert.match(summary.innerHTML, /未知/);
  assert.doesNotMatch(summary.innerHTML, /✓/);
  assert.equal(ctx.ommegaDiagRouteAllowed("diag-spl", false), true);
});

test("native diagnostics ignore old properties/config keys and report missing SPL authority as unknown", async () => {
  const ctx = load(), commands = [];
  ctx.ommegaReadOnly = async command => {
    commands.push(command);
    if (command.includes("spl-status.json")) return {errno:1,stdout:""};
    if (command.startsWith("ls ")) return {errno:0,stdout:"arm64-v8a.so"};
    return {errno:0,stdout:'==module\nversion=test\n==spl\n2026-11-01\nsecurity_patch = "auto"\nos_patchlevel = 202611\nvendor_patchlevel = 20261101\n==mode\nremote\n==mask\nenabled=false\n'};
  };
  ctx._ = async () => {throw new Error("unexpected write");};
  const items = await ctx.ommegaDiagNativeProbe();
  const spl = items.find(item => item.en.startsWith("Published SPL"));
  assert.equal(spl.ok, null);
  assert.match(spl.en, /unknown/);
  assert.ok(commands.some(command => command.includes("spl-status.json")));
  assert.ok(commands.every(command => !/getprop|profile.*fetch|service call|IKeyMint/.test(command)));
  assert.ok(items.every(item => !/set the patch level|patch.*rejected|请在「信任参数」中设置/.test(item.adviceZh + item.adviceEn)));
  const target = {innerHTML:""};
  ctx.ommegaDiagRenderNativeProbe(target, items);
  assert.match(target.innerHTML, /未知 1 项/);
});

test("cleared failures hide only entries up to the stored log timestamp", async () => {
  const ctx = load();
  const errors = [
    "==keymint",
    "2026-11-09 03:26:50 UTC Error::Km(ErrorCode(-30)) for AppUid(10134)",
    "2026-11-09 04:00:00 UTC Error::Km(ErrorCode(-30)) for AppUid(10134)",
    "==injector"
  ].join("\n");
  ctx.ommegaReadOnly = async command =>
    String(command).includes("pm list packages")
      ? {errno: 0, stdout: "package:com.example.app uid:10134\n"}
      : {errno: 0, stdout: errors};
  const all = await ctx.ommegaDiagCollectErrors("");
  assert.equal(all[0].count, 2);
  assert.equal(ctx.ommegaDiagErrorStats.latest, "2026-11-09 04:00:00");
  const later = await ctx.ommegaDiagCollectErrors("2026-11-09 03:26:50");
  assert.equal(later.length, 1);
  assert.equal(later[0].count, 1);
  assert.equal(ctx.ommegaDiagErrorStats.cleared, 1);
  assert.equal((await ctx.ommegaDiagCollectErrors("2026-11-09 04:00:00")).length, 0);
  assert.equal(ctx.ommegaDiagErrorStats.cleared, 2);
});

test("concurrent overview renders share one read, a forced one reads again", async () => {
  const ctx = load();
  let reads = 0, release;
  ctx.ommegaDiagRenderOverviewOnce = () => { reads++; return new Promise(r => { release = r; }); };
  const first = ctx.ommegaDiagRenderOverview();
  const second = ctx.ommegaDiagRenderOverview();
  assert.equal(first, second);
  assert.equal(reads, 1);
  ctx.ommegaDiagRenderOverview(true);
  release(); await new Promise(r => setTimeout(r, 0));
  assert.equal(reads, 2);
  release(); await first;
  assert.equal(reads, 2);
});

test("debug clear and rotation actions never request a service restart", async () => {
  const ctx = load(), commands = [], writes = [];
  ctx._ = async command => {
    commands.push(String(command));
    return {errno: 0, stdout: "count=2 bytes=2048", stderr: ""};
  };
  ctx.ommegaDiagWrite = async (path, text) => { writes.push([path, text]); return {errno: 0}; };
  ctx.ommegaDiagRefreshMaster = async () => {};

  await ctx.ommegaDiagSetMaster(true);

  const clearNote = {textContent: ""};
  ctx.document.getElementById = id => id === "om-diag-clear-note" ? clearNote : null;
  await ctx.ommegaDiagClearLogs();
  assert.match(clearNote.textContent, /服务会在下一条日志时自动新建文件/);

  const rotation = {dataset: {}, value: "8"};
  const rotationNote = {textContent: ""};
  const elements = {
    "om-diag-rotation": rotation,
    "om-diag-rotation-note": rotationNote
  };
  ctx.document.getElementById = id => elements[id] || null;
  ctx.ommegaDiagInit();
  assert.equal(typeof rotation.onchange, "function");
  await rotation.onchange();
  assert.match(rotationNote.textContent, /下次模块服务启动/);

  assert.ok(commands.length > 0);
  assert.ok(writes.length > 0);
  assert.ok(commands.every(command => !command.includes("restart.")));
});

test("a parsed page opened on the overview initialises the glue and routes after evaluation", async () => {
  const routed = [];
  const host = {querySelector: () => null, appendChild() {}};
  const context = {
    console, setTimeout, clearTimeout,
    btoa: value => Buffer.from(String(value), "binary").toString("base64"),
    localStorage: {getItem: () => null, setItem() {}, removeItem() {}},
    navigator: {},
    location: {hash: "#om-overview"},
    window: {addEventListener() {}},
    document: {
      readyState: "interactive",
      addEventListener() {},
      getElementById: id => { routed.push(id); return id === "om-overview" ? host : null; },
      querySelectorAll: () => [],
      createElement: () => ({style: {}, setAttribute() {}, appendChild() {}, remove() {}, querySelector: () => ({addEventListener() {}}), dataset: {}}),
      body: {appendChild() {}}
    },
    ommegaUiLocalize: value => String(value).split(" / ")[0],
    ommegaReadOnly: async () => ({errno: 0, stdout: "", stderr: ""}),
    _: async () => ({errno: 0, stdout: "", stderr: ""})
  };
  vm.createContext(context);
  assert.doesNotThrow(() => vm.runInContext(source, context));
  assert.equal(typeof context.window.ommegaDiagRoute, "function");
  await new Promise(resolve => setTimeout(resolve, 20));
  assert.ok(routed.includes("om-overview"), "the overview route ran after evaluation");
});


test("diag-cpu local mode uses the final app self-check, never the companion status", () => {
  const output = [
    "==mode", "local",
    "==config", "version=1", "enabled=true", "package=com.example.app",
    "==profile", "version=1", "source=keybox-strongbox.xml", "manufacturer=Google",
    "==log",
    "companion post-specialize shared status: areas=1 status=0 uid=10123 pidfd_bound=yes mode=local",
    "package=com.example.app local device-property view complete=yes manufacturer=Google (no keygen/KeyMint self-test)"
  ].join("\n");
  const items = diag.ommegaDiagPageItems({id:"diag-cpu"}, output);
  assert.equal(items.length, 3);
  assert.equal(items[0].ok, true);
  assert.equal(items[1].ok, true);
  assert.equal(items[2].ok, true);
  assert.match(items[2].zh, /com\.example\.app/);
  assert.match(items[2].zh, /非硬件证明/);
});

test("diag-cpu remote mode accepts the B identity final line", () => {
  const output = [
    "==mode", "remote",
    "==config", "version=1", "enabled=true", "package=com.example.app",
    "==profile", "present",
    "==log",
    "package=com.example.app B identity view complete=yes (no keygen/KeyMint self-test)"
  ].join("\n");
  const items = diag.ommegaDiagPageItems({id:"diag-cpu"}, output);
  assert.equal(items[2].ok, true);
});

test("diag-cpu ignores a wrong-mode final line", () => {
  const output = [
    "==mode", "local",
    "==config", "version=1", "enabled=true", "package=com.example.app",
    "==profile", "version=1", "source=keybox.xml", "manufacturer=Google",
    "==log",
    "package=com.example.app B identity view complete=yes (no keygen/KeyMint self-test)"
  ].join("\n");
  const items = diag.ommegaDiagPageItems({id:"diag-cpu"}, output);
  assert.equal(items[2].ok, null);
});

test("diag-cpu companion alone is never a success", () => {
  const output = [
    "==mode", "local",
    "==config", "version=1", "enabled=true", "package=com.example.app",
    "==profile", "version=1", "source=keybox.xml", "manufacturer=Google",
    "==log",
    "companion post-specialize shared status: areas=1 status=0 uid=10123 pidfd_bound=yes mode=local"
  ].join("\n");
  const items = diag.ommegaDiagPageItems({id:"diag-cpu"}, output);
  assert.equal(items[2].ok, null);
});

test("diag-cpu keeps the last same-mode final result", () => {
  const output = [
    "==mode", "local",
    "==config", "version=1", "enabled=true", "package=com.example.app",
    "==profile", "version=1", "source=keybox.xml", "manufacturer=Google",
    "==log",
    "package=com.example.app local device-property view complete=yes manufacturer=Google ",
    "package=com.example.app local device-property view complete=no manufacturer=Google "
  ].join("\n");
  const items = diag.ommegaDiagPageItems({id:"diag-cpu"}, output);
  assert.equal(items[2].ok, false);
});

test("diag-cpu newer unfinished companion resets a prior success to unverified", () => {
  const output = [
    "==mode", "local",
    "==config", "version=1", "enabled=true", "package=com.example.app",
    "==profile", "version=1", "source=keybox.xml", "manufacturer=Google",
    "==log",
    "package=com.example.app local device-property view complete=yes manufacturer=Google ",
    "companion post-specialize shared status: areas=1 status=0 uid=10123 pidfd_bound=yes mode=local"
  ].join("\n");
  const items = diag.ommegaDiagPageItems({id:"diag-cpu"}, output);
  assert.equal(items[2].ok, null);
});

test("diag-cpu stale success outside the active scope is hidden", () => {
  const output = [
    "==mode", "local",
    "==config", "version=1", "enabled=true", "package=com.other.app",
    "==profile", "version=1", "source=keybox.xml", "manufacturer=Google",
    "==log",
    "package=com.example.app local device-property view complete=yes manufacturer=Google "
  ].join("\n");
  const items = diag.ommegaDiagPageItems({id:"diag-cpu"}, output);
  assert.equal(items[2].ok, null);
});

test("diag-cpu invalid marker returns one neutral unverified item", () => {
  for (const marker of ["local\nremote", "LOCAL", "unknown", ""]) {
    const output = ["==mode", marker, "==log", ""].join("\n");
    const items = diag.ommegaDiagPageItems({id:"diag-cpu"}, output);
    assert.equal(items.length, 1);
    assert.equal(items[0].ok, null);
  }
});

test("diag-cpu local mode warns when keybox manufacturer is missing", () => {
  const output = [
    "==mode", "local",
    "==config", "version=1", "enabled=true",
    "==profile", "",
    "==log", ""
  ].join("\n");
  const items = diag.ommegaDiagPageItems({id:"diag-cpu"}, output);
  assert.equal(items[1].ok, false);
  assert.match(items[1].zh, /缺失/);
});

test("native diagnostics report local device properties when relay is off", async () => {
  const ctx = load();
  ctx.ommegaReadOnly = async command => {
    if (command.startsWith("ls ")) return {errno:0,stdout:"arm64-v8a.so"};
    if (command.includes("spl-status.json")) return {errno:1,stdout:""};
    return {errno:0,stdout:[
      "==module","version=test",
      "==services","android.security.keymint: found","android.security.keystore: found",
      "==keybox","1","2",
      "==mode","local",
      "==remote","remote: false",
      "==health","{}",
      "==mask","enabled=true",
      "==local-mask","version=1","enabled=true","package=com.example.app",
      "==local-profile","version=1","source=keybox.xml","manufacturer=Google",
      "==zygisk","arm64-v8a.so",
      "==soter","off",
      "==errors","0"
    ].join("\n")};
  };
  const items = await ctx.ommegaDiagNativeProbe();
  const local = items.find(item => item.en.startsWith("Local device property view"));
  assert.equal(local.ok, true);
  assert.match(local.en, /enabled/);
  const manufacturer = items.find(item => item.en.startsWith("Keybox manufacturer"));
  assert.equal(manufacturer.ok, true);
  assert.match(manufacturer.en, /Google/);
  assert.equal(items.some(item => item.en === "Device property view enabled"), false);
});

test("native diagnostics reject a multiline relay-mode marker", async () => {
  const ctx = load();
  ctx.ommegaReadOnly = async command => {
    if (command.startsWith("ls ")) return {errno:0,stdout:"arm64-v8a.so"};
    if (command.includes("spl-status.json")) return {errno:1,stdout:""};
    return {errno:0,stdout:[
      "==module","version=test",
      "==services","android.security.keymint: found","android.security.keystore: found",
      "==keybox","1","2",
      "==mode","local","remote",
      "==remote","remote: false",
      "==health","{}",
      "==mask","enabled=true",
      "==local-mask","version=1","enabled=true","package=com.example.app",
      "==local-profile","version=1","source=keybox.xml","manufacturer=Google",
      "==zygisk","arm64-v8a.so",
      "==soter","off",
      "==errors","0"
    ].join("\n")};
  };
  const items = await ctx.ommegaDiagNativeProbe();
  const mode = items.find(item => item.en.startsWith("Device property mode:"));
  assert.equal(mode.ok, null);
  assert.match(mode.en, /unpublished or unrecognized/);
  assert.equal(items.some(item => /^Local device property view/.test(item.en)), false,
    "a concatenated marker must not activate the local property block");
  assert.equal(items.some(item => /^Device property view/.test(item.en)), false,
    "a concatenated marker must not activate the relay property block");
  assert.equal(items.some(item => item.en.startsWith("Keybox manufacturer")), false,
    "the local profile is not trusted while the mode is unknown");
});

test("native diagnostics surface StrongBox deep-mask HAL and VINTF state", async () => {
  const ctx = load();
  ctx.ommegaReadOnly = async command => {
    if (command.startsWith("ls ")) return {errno:0,stdout:"arm64-v8a.so"};
    if (command.includes("spl-status.json")) return {errno:1,stdout:""};
    return {errno:0,stdout:[
      "==module","version=test",
      "==services","android.security.keymint: found","android.security.keystore: found",
      "==keybox","1","2",
      "==mode","remote",
      "==remote","remote: true",
      "==health","{}",
      "==mask","enabled=false",
      "==zygisk","arm64-v8a.so",
      "==soter","off",
      "==cap-status",'{"mounted":{"strongbox":true,"device_id_attestation":false},"vintf":{"declared_on_disk":false,"overlaid_vintf":["/odm/etc/vintf/manifest/sb.xml"]},"hal":{"state":"stopped","service":"vendor.keymint-strongbox","strongbox_registered":false,"reason":""}}',
      "==errors","0"
    ].join("\n")};
  };
  const items = await ctx.ommegaDiagNativeProbe();
  const row = items.find(item => item.en.startsWith("StrongBox deep mask:"));
  assert.ok(row);
  assert.equal(row.ok, true);
  assert.match(row.en, /HAL stopped \(vendor\.keymint-strongbox\).*1 VINTF overlay/);
});

test("native diagnostics mark safety-skipped StrongBox HAL as neutral with explanation", async () => {
  const ctx = load();
  ctx.ommegaReadOnly = async command => {
    if (command.startsWith("ls ")) return {errno:0,stdout:"arm64-v8a.so"};
    if (command.includes("spl-status.json")) return {errno:1,stdout:""};
    return {errno:0,stdout:[
      "==module","version=test",
      "==services","android.security.keymint: found","android.security.keystore: found",
      "==keybox","1","2",
      "==mode","remote",
      "==remote","remote: true",
      "==health","{}",
      "==mask","enabled=false",
      "==zygisk","arm64-v8a.so",
      "==soter","off",
      "==cap-status",'{"mounted":{"strongbox":true,"device_id_attestation":false},"vintf":{"declared_on_disk":false,"overlaid_vintf":[]},"hal":{"state":"skipped_unsafe","service":"vendor.keymint-strongbox","strongbox_registered":true,"reason":"co-hosts protected interface (IWeaver)"}}',
      "==errors","0"
    ].join("\n")};
  };
  const items = await ctx.ommegaDiagNativeProbe();
  const row = items.find(item => item.en.startsWith("StrongBox HAL kept running"));
  assert.ok(row);
  assert.equal(row.ok, null);
  assert.match(row.en, /IWeaver/);
});

test("native diagnostics show a StrongBox stop waiting for first unlock as neutral", async () => {
  const ctx = load();
  ctx.ommegaReadOnly = async command => {
    if (command.startsWith("ls ")) return {errno:0,stdout:"arm64-v8a.so"};
    if (command.includes("spl-status.json")) return {errno:1,stdout:""};
    return {errno:0,stdout:[
      "==module","version=test",
      "==services","android.security.keymint: found","android.security.keystore: found",
      "==keybox","1","2",
      "==mode","remote",
      "==remote","remote: true",
      "==health","{}",
      "==mask","enabled=false",
      "==zygisk","arm64-v8a.so",
      "==soter","off",
      "==cap-status",JSON.stringify({mounted:{strongbox:true,device_id_attestation:false},vintf:{declared_on_disk:false,overlaid_vintf:[]},hal:{state:"waiting_unlock",service:null,strongbox_registered:true,reason:""}}),
      "==errors","0"
    ].join("\n")};
  };
  const items = await ctx.ommegaDiagNativeProbe();
  const row = items.find(item => item.en.startsWith("StrongBox HAL stop waits for the first unlock"));
  assert.ok(row);
  assert.equal(row.ok, null);
});

test("native diagnostics show a disabled StrongBox HAL stop as neutral", async () => {
  const ctx = load();
  ctx.ommegaReadOnly = async command => {
    if (command.startsWith("ls ")) return {errno:0,stdout:"arm64-v8a.so"};
    if (command.includes("spl-status.json")) return {errno:1,stdout:""};
    return {errno:0,stdout:[
      "==module","version=test",
      "==services","android.security.keymint: found","android.security.keystore: found",
      "==keybox","1","2",
      "==mode","remote",
      "==remote","remote: true",
      "==health","{}",
      "==mask","enabled=false",
      "==zygisk","arm64-v8a.so",
      "==soter","off",
      "==cap-status",JSON.stringify({mounted:{strongbox:true,device_id_attestation:false},vintf:{declared_on_disk:false,overlaid_vintf:[]},hal:{state:"hal_stop_disabled",service:"vendor.keymint-strongbox",strongbox_registered:true,reason:""}}),
      "==errors","0"
    ].join("\n")};
  };
  const items = await ctx.ommegaDiagNativeProbe();
  const row = items.find(item => item.en.startsWith("StrongBox HAL stop is off"));
  assert.ok(row);
  assert.equal(row.ok, null);
  assert.equal(items.some(item => item.en.startsWith("StrongBox deep mask:")), false);
});

test("native diagnostics never report a respawned or unverifiable StrongBox stop as success", async () => {
  for (const [hal, vintf, expected] of [
    [{"state":"respawned","service":"vendor.keymint-strongbox","strongbox_registered":true,"reason":""}, {"declared_on_disk":false,"overlaid_vintf":[]}, /StrongBox HAL state: respawned/],
    [{"state":"unknown","service":"vendor.keymint-strongbox","strongbox_registered":null,"reason":""}, {"declared_on_disk":false,"overlaid_vintf":[]}, /StrongBox HAL state: unknown/],
    [{"state":"stopped","service":"vendor.keymint-strongbox","strongbox_registered":false,"reason":""}, {"declared_on_disk":true,"overlaid_vintf":["/odm/etc/vintf/manifest/sb.xml"]}, /VINTF declaration still visible/],
  ]) {
    const ctx = load();
    ctx.ommegaReadOnly = async command => {
      if (command.startsWith("ls ")) return {errno:0,stdout:"arm64-v8a.so"};
      if (command.includes("spl-status.json")) return {errno:1,stdout:""};
      return {errno:0,stdout:[
        "==module","version=test",
        "==services","android.security.keymint: found","android.security.keystore: found",
        "==keybox","1","2",
        "==mode","remote",
        "==remote","remote: true",
        "==health","{}",
        "==mask","enabled=false",
        "==zygisk","arm64-v8a.so",
        "==soter","off",
        "==cap-status",JSON.stringify({mounted:{strongbox:true,device_id_attestation:false},vintf,hal}),
        "==errors","0"
      ].join("\n")};
    };
    const items = await ctx.ommegaDiagNativeProbe();
    assert.equal(items.some(item => item.en.startsWith("StrongBox deep mask:")), false);
    const row = items.find(item => expected.test(item.en));
    assert.ok(row, "expected a row matching " + expected);
    assert.equal(row.ok, false);
  }
});
