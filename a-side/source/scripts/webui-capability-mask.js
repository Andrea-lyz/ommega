
// Global boot-time declarations. Saving never changes the running framework.
let ommegaCapabilityState = null, ommegaCapabilityDraft = null;
let ommegaCapabilityBusy = false, ommegaCapabilitySaving = false, ommegaCapabilitySession = 0;

function ommegaCapabilityValidate(config) {
  if (!config || typeof config.strongbox !== "boolean" ||
      typeof config.device_id_attestation !== "boolean" ||
      config.strongbox_hal_stop !== undefined && typeof config.strongbox_hal_stop !== "boolean")
    throw new Error("Invalid system capability settings");
  return config;
}

// The opt-in StrongBox HAL stop is written only when it applies, so policies
// without it keep the original two-key format.
function ommegaCapabilityText(config) {
  ommegaCapabilityValidate(config);
  return "version=1\nstrongbox=" + config.strongbox +
    "\ndevice_id_attestation=" + config.device_id_attestation + "\n" +
    (config.strongbox && config.strongbox_hal_stop ? "strongbox_hal_stop=true\n" : "");
}

function ommegaCapabilityNormalize(config) {
  return {...config, strongbox_hal_stop: Boolean(config.strongbox && config.strongbox_hal_stop)};
}

function ommegaCapabilityCommand(command, payload = null) {
  if (!["status", "write"].includes(command) || (command === "write") !== (payload !== null))
    throw new Error("Unsupported system capability command");
  const lines = ['set -e',
    'ommega_capability_writer="/data/adb/modules/ommega/libs/arm64-v8a/ommega-capability-policy"',
    'if [ ! -x "$ommega_capability_writer" ]; then ommega_capability_writer="/data/adb/modules/ommega/libs/x86_64/ommega-capability-policy"; fi',
    '[ -x "$ommega_capability_writer" ] || { echo "System capability writer unavailable; install the complete A module" >&2; exit 1; }'];
  lines.push(command === "status" ? '"$ommega_capability_writer" status' :
    "printf '%s' '" + ommegaSoterRemoteBase64(JSON.stringify(payload)) + "' | base64 -d | \"$ommega_capability_writer\" write");
  return lines.join("\n");
}

async function ommegaCapabilityRead() {
  const response = await ommegaReadOnly(ommegaCapabilityCommand("status"));
  if (Number(response.errno) !== 0) throw new Error(response.stderr || "Could not read system capability settings");
  const state = JSON.parse(response.stdout);
  ommegaCapabilityValidate(state.config);
  state.config = ommegaCapabilityNormalize(state.config);
  if (state.mounted !== null) ommegaCapabilityValidate(state.mounted);
  if (state.original !== null && typeof state.original !== "string" ||
      state.mount_error !== null && typeof state.mount_error !== "string") throw new Error("Invalid system capability response");
  return state;
}

function ommegaCapabilityStatus(message) {
  const status = document.getElementById("ommega-capability-status");
  if (status) status.textContent = message;
}

function ommegaCapabilityRuntimeText(state) {
  if (!state || (!state.hal && !state.vintf)) return "";
  const mountedStrongbox = Boolean(state.mounted && state.mounted.strongbox);
  const parts = [];
  if (mountedStrongbox) {
    const hal = state.hal;
    if (hal && typeof hal === "object") {
      const svc = typeof hal.service === "string" && hal.service ? " (" + hal.service + ")" : "";
      const reason = typeof hal.reason === "string" && hal.reason ? ": " + hal.reason : "";
      if (hal.state === "hal_stop_disabled") {
        parts.push(ommegaUiLocalize(
          "未开启 StrongBox HAL 停用，ServiceManager 仍可见 StrongBox 注册项 / StrongBox HAL stop is off; ServiceManager still lists StrongBox"));
      } else if (hal.state === "stopped" && hal.strongbox_registered === false) {
        parts.push(ommegaUiLocalize(
          "StrongBox HAL 已停用" + svc + "，ServiceManager 无注册项 / StrongBox HAL stopped" + svc + "; not registered in ServiceManager"));
      } else if (hal.state === "not_present") {
        parts.push(ommegaUiLocalize("当前设备无 StrongBox HAL / No StrongBox HAL present on this device"));
      } else if (hal.state === "skipped_unsafe" || hal.state === "unsafe") {
        parts.push(ommegaUiLocalize(
          "已跳过停用 StrongBox HAL（安全校验未通过" + reason + "），系统声明与 Keystore2 拦截仍生效 / StrongBox HAL kept running (safety check skipped" + reason + "); feature and Keystore2 masking stay active"));
      } else if (hal.state === "skipped_unmounted") {
        parts.push(ommegaUiLocalize(
          "系统配置未挂载，未停用 StrongBox HAL / System configuration not mounted; StrongBox HAL kept running"));
      } else if (hal.state === "respawned" || hal.strongbox_registered === true) {
        parts.push(ommegaUiLocalize(
          "StrongBox HAL 仍在运行或已被按需拉起" + svc + " / StrongBox HAL is running or respawned" + svc));
      } else if (hal.state === "waiting_unlock") {
        parts.push(ommegaUiLocalize(
          "等待本次开机首次解锁后再停用 StrongBox HAL / StrongBox HAL stop waits for the first unlock of this boot"));
      } else if (hal.state === "stopping" || hal.state === "restored_temporarily") {
        parts.push(ommegaUiLocalize(
          "StrongBox HAL 状态切换中" + svc + " / StrongBox HAL transition in progress" + svc));
      } else if (hal.state === "stop_incomplete" || hal.state === "error") {
        parts.push(ommegaUiLocalize(
          "StrongBox HAL 未完全停用" + svc + reason + " / StrongBox HAL did not stop cleanly" + svc + reason));
      } else if (hal.state === "restore_failed") {
        parts.push(ommegaUiLocalize(
          "StrongBox HAL 恢复失败" + svc + reason + "，已暂停 keystore2 重启 / StrongBox HAL restore failed" + svc + reason + "; keystore2 restart withheld"));
      } else if (hal.state === "not_running") {
        parts.push(ommegaUiLocalize(
          "StrongBox HAL 未运行，且不是本次开机由 Ommega 停用" + svc + " / StrongBox HAL is not running and was not stopped by Ommega in this boot" + svc));
      } else if (hal.state === "unknown" || hal.strongbox_registered === null) {
        parts.push(ommegaUiLocalize(
          "无法读取 ServiceManager 注册表，StrongBox HAL 状态未知" + svc + " / ServiceManager registry unavailable; StrongBox HAL state unknown" + svc));
      }
    }
    const vintf = state.vintf;
    if (vintf && typeof vintf === "object") {
      const count = Array.isArray(vintf.overlaid_vintf) ? vintf.overlaid_vintf.length : 0;
      if (count > 0) {
        parts.push(vintf.declared_on_disk
          ? ommegaUiLocalize(
            "VINTF 覆盖已准备 " + count + " 项，但当前挂载视图仍可见 StrongBox 声明 / Prepared " + count + " VINTF overlay(s), but StrongBox is still visible on disk")
          : ommegaUiLocalize(
            "VINTF 已覆盖 " + count + " 个清单文件（卸载模块挂载的应用仍可能读到原分区 XML） / Overlaid " + count + " VINTF manifest(s) (apps with module mounts unmounted may still read raw partition XML)"));
      } else if (vintf.declared_on_disk) {
        parts.push(ommegaUiLocalize(
          "当前挂载视图仍可见 StrongBox VINTF 声明 / StrongBox VINTF declaration is still visible in the current mount view"));
      }
      const skipped = (Array.isArray(vintf.unsupported_overlays) ? vintf.unsupported_overlays.length : 0) +
        (Array.isArray(vintf.overlay_errors) ? vintf.overlay_errors.length : 0);
      if (skipped > 0) {
        parts.push(ommegaUiLocalize(
          skipped + " 个覆盖无法由当前模块管理器挂载或写入 / " + skipped + " overlay(s) could not be mounted or written by this module manager"));
      }
      if (vintf.metamodule_mirror === "missing" || vintf.metamodule_mirror === "failed") {
        parts.push(ommegaUiLocalize(
          "meta-overlayfs 挂载树在准备阶段不可用，覆盖可能未生效 / meta-overlayfs mount tree was unavailable during preparation; overlays may not apply"));
      }
    }
  } else if (state.config && state.config.strongbox) {
    parts.push(state.config.strongbox_hal_stop
      ? ommegaUiLocalize(
        "StrongBox 的 VINTF 覆盖与 HAL 停用将在下次重启后生效 / StrongBox VINTF overlays and HAL stop take effect after the next restart")
      : ommegaUiLocalize(
        "StrongBox 的 VINTF 覆盖将在下次重启后生效 / StrongBox VINTF overlays take effect after the next restart"));
  }
  if (mountedStrongbox && state.config && state.config.strongbox_hal_stop !== Boolean(state.hal_stop_active)) {
    parts.push(ommegaUiLocalize(
      "HAL 停用设置的更改将在下次重启后生效 / The HAL stop change takes effect after the next restart"));
  }
  return parts.join(" · ");
}

function ommegaCapabilitySync() {
  const get = id => document.getElementById(id), dialog = get("ommega-capability-dialog");
  if (!dialog) return;
  dialog.setAttribute("aria-busy", String(ommegaCapabilityBusy));
  for (const control of dialog.querySelectorAll("button,input")) {
    control.disabled = control.id === "ommega-capability-back" ? ommegaCapabilitySaving :
      ommegaCapabilityBusy || !ommegaCapabilityDraft && control.id !== "ommega-capability-reload";
  }
  if (ommegaCapabilityDraft) {
    get("ommega-capability-strongbox").checked = ommegaCapabilityDraft.strongbox;
    get("ommega-capability-device-id").checked = ommegaCapabilityDraft.device_id_attestation;
    const halStop = get("ommega-capability-strongbox-hal");
    if (halStop) {
      halStop.checked = Boolean(ommegaCapabilityDraft.strongbox && ommegaCapabilityDraft.strongbox_hal_stop);
      // The sub-option applies only while StrongBox itself is masked.
      if (!ommegaCapabilityDraft.strongbox) halStop.disabled = true;
    }
  }
  if (ommegaCapabilityState) {
    const count = Number(ommegaCapabilityState.config.strongbox) + Number(ommegaCapabilityState.config.device_id_attestation);
    get("ommega-capability-summary").textContent = count ?
      ommegaUiLocalize("已选屏蔽项 / Selected masks") + ": " + count + " / 2" :
      ommegaUiLocalize("未启用屏蔽 / No masks enabled");
    get("ommega-capability-mount-note").textContent = ommegaCapabilityState.mount_error ||
      (ommegaCapabilityState.mounted === null ? ommegaUiLocalize(
        "系统配置尚未挂载。请确认模块管理器已启用系统挂载支持，并重启设备。 / System configuration is not mounted. Enable system file mounting in your module manager and restart the device.") : "");
    const runtimeNote = get("ommega-capability-runtime-note");
    if (runtimeNote) runtimeNote.textContent = ommegaCapabilityRuntimeText(ommegaCapabilityState);
  }
}

async function ommegaCapabilityRefresh() {
  if (ommegaCapabilityBusy) return;
  const session = ++ommegaCapabilitySession;
  ommegaCapabilityBusy = true; ommegaCapabilitySync();
  ommegaCapabilityStatus(ommegaUiLocalize("正在读取… / Loading…"));
  try {
    const state = await ommegaCapabilityRead();
    if (session !== ommegaCapabilitySession) return;
    ommegaCapabilityState = state; ommegaCapabilityDraft = {...state.config};
    if (typeof ommegaAuthOnCapabilityChange === "function") await ommegaAuthOnCapabilityChange();
    ommegaCapabilityStatus("");
  } catch (error) {
    if (session === ommegaCapabilitySession) {
      ommegaCapabilityState = null; ommegaCapabilityDraft = null;
      ommegaCapabilityStatus(ommegaUiLocalize("读取失败，请重试 / Could not load settings; retry") + ": " + error.message);
      document.getElementById("ommega-capability-summary").textContent = ommegaUiLocalize("状态不可用 / Status unavailable");
    }
  } finally {
    if (session === ommegaCapabilitySession) { ommegaCapabilityBusy = false; ommegaCapabilitySync(); }
  }
}

async function ommegaCapabilityOpen() {
  const dialog = document.getElementById("ommega-capability-dialog");
  if (dialog.open || ommegaCapabilitySaving) return;
  dialog.showModal();
  await ommegaCapabilityRefresh();
  if (dialog.open) document.getElementById(ommegaCapabilityDraft ? "ommega-capability-strongbox" : "ommega-capability-reload").focus();
}

async function ommegaCapabilitySave() {
  if (ommegaCapabilityBusy || !ommegaCapabilityState || !ommegaCapabilityDraft) return;
  const config = ommegaCapabilityNormalize(ommegaCapabilityDraft);
  ommegaCapabilityBusy = true; ommegaCapabilitySaving = true; ommegaCapabilitySync();
  ommegaCapabilityStatus(ommegaUiLocalize("正在保存… / Saving…"));
  try {
    const response = await _(ommegaCapabilityCommand("write", {
      expected:ommegaCapabilityState.original, replacement:ommegaCapabilityText(config)
    }));
    if (Number(response.errno) !== 0) throw new Error(response.stderr || "Could not save system capability settings");
    const state = await ommegaCapabilityRead();
    if (ommegaCapabilityText(state.config) !== ommegaCapabilityText(config)) throw new Error("System capability readback did not match");
    ommegaCapabilityState = state; ommegaCapabilityDraft = {...state.config};
    if (typeof ommegaAuthOnCapabilityChange === "function") await ommegaAuthOnCapabilityChange();
    ommegaCapabilityStatus(ommegaUiLocalize("已保存，重启设备后生效。 / Saved. Restart the device to apply these settings."));
  } catch (error) {
    ommegaCapabilityStatus(ommegaUiLocalize("保存失败，请重新读取后重试 / Could not save; reload and retry") + ": " + error.message);
  } finally { ommegaCapabilityBusy = false; ommegaCapabilitySaving = false; ommegaCapabilitySync(); }
}

function ommegaInstallCapabilityMask() {
  const slot = document.getElementById("om-capability-mask-slot");
  if (!slot || typeof slot.appendChild !== "function" || document.getElementById("ommega-capability-mask")) return false;
  const panel = document.createElement("section"); panel.id = "ommega-capability-mask";
  const back = '<svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><path d="m14 5-7 7 7 7"/></svg>';
  const forward = '<svg class="icon" viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><path d="m9 5 7 7-7 7"/></svg>';
  const shield = '<svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 2.8 19 5.5v5.7c0 4.4-2.6 7.8-7 10-4.4-2.2-7-5.6-7-10V5.5L12 2.8Z"/><path d="m9 12 2 2 4-4"/></svg>';
  panel.innerHTML = ommegaUiLocalizeHtml(
    '<button type="button" id="ommega-capability-open" class="action-row"><span class="row-icon">' + shield + '</span><span class="row-text"><strong>系统能力屏蔽 / System capability mask</strong><small id="ommega-capability-summary">正在读取… / Loading…</small></span>' + forward + '</button>' +
    '<dialog id="ommega-capability-dialog" class="ommega-auth-modal" aria-labelledby="ommega-capability-heading" aria-describedby="ommega-capability-note" data-om-return-focus="ommega-capability-open">' +
    '<header class="ommega-auth-toolbar"><button type="button" id="ommega-capability-back" class="om-button secondary">' + back + '<span>返回 / Back</span></button><h2 id="ommega-capability-heading">系统能力屏蔽 / System capability mask</h2></header>' +
    '<div class="ommega-auth-policy-content"><p id="ommega-capability-note" class="ommega-auth-note">开启开关以隐藏对应能力声明，对所有应用生效。开启 StrongBox 屏蔽后，重启时还会覆盖对应 VINTF 清单。保存后需重启设备。 / Turn on a switch to hide that capability from all apps. Masking StrongBox also overlays its VINTF declarations. Restart the device after saving.</p>' +
    '<label class="ommega-capability-row"><span><strong>屏蔽 StrongBox / Mask StrongBox</strong><small id="ommega-capability-strongbox-id" class="ommega-capability-id">android.hardware.strongbox_keystore</small></span><input type="checkbox" role="switch" class="ommega-capability-switch" id="ommega-capability-strongbox" aria-describedby="ommega-capability-strongbox-id"></label>' +
    '<label class="ommega-capability-row"><span><strong>同时停用 StrongBox HAL（实验性） / Also stop StrongBox HAL (experimental)</strong><small id="ommega-capability-strongbox-hal-note" class="ommega-capability-id">本次开机首次解锁后，仅在安全校验通过时停用独立的 StrongBox HAL，使 ServiceManager 不再列出 StrongBox。rkpd 后台预取会挂起；Weaver 与 StrongBox 共用安全芯片的机型需自行验证 PIN 解锁。 / After the first unlock of each boot, stops an isolated StrongBox HAL only when safety checks pass, so ServiceManager no longer lists StrongBox. rkpd background prefetch stalls; on devices whose Weaver shares the secure element, verify PIN unlock yourself.</small></span><input type="checkbox" role="switch" class="ommega-capability-switch" id="ommega-capability-strongbox-hal" aria-describedby="ommega-capability-strongbox-hal-note"></label>' +
    '<label class="ommega-capability-row"><span><strong>屏蔽设备 ID 证明 / Mask device ID attestation</strong><small id="ommega-capability-device-id-name" class="ommega-capability-id">android.software.device_id_attestation</small></span><input type="checkbox" role="switch" class="ommega-capability-switch" id="ommega-capability-device-id" aria-describedby="ommega-capability-device-id-name"></label>' +
    '<p id="ommega-capability-mount-note" class="ommega-auth-note"></p>' +
    '<p id="ommega-capability-runtime-note" class="ommega-auth-note"></p>' +
    '<p class="ommega-auth-note">若已启用独立的能力屏蔽模块，请先停用，再使用此处控制。 / Disable any standalone capability mask module before using these controls.</p>' +
    '<div id="ommega-capability-status" role="status" aria-live="polite" aria-atomic="true"></div>' +
    '<div class="ommega-auth-actions"><button type="button" id="ommega-capability-reload" class="om-button secondary">重新读取 / Reload</button><button type="button" id="ommega-capability-save" class="om-button">保存设置 / Save settings</button></div></div></dialog>');
  slot.appendChild(panel);
  const get = id => document.getElementById(id), dialog = get("ommega-capability-dialog");
  get("ommega-capability-open").addEventListener("click", ommegaCapabilityOpen);
  get("ommega-capability-reload").addEventListener("click", ommegaCapabilityRefresh);
  get("ommega-capability-save").addEventListener("click", ommegaCapabilitySave);
  get("ommega-capability-back").addEventListener("click", () => dialog.close());
  dialog.addEventListener("cancel", event => { if (ommegaCapabilitySaving) event.preventDefault(); });
  dialog.addEventListener("close", () => {
    if (!ommegaCapabilitySaving) {
      ++ommegaCapabilitySession; ommegaCapabilityBusy = false; ommegaCapabilityDraft = null;
    }
    get("ommega-capability-open").focus();
  });
  for (const [id, key] of [["strongbox", "strongbox"], ["device-id", "device_id_attestation"], ["strongbox-hal", "strongbox_hal_stop"]]) {
    get("ommega-capability-" + id).addEventListener("change", event => {
      if (ommegaCapabilityDraft) {
        ommegaCapabilityDraft[key] = event.target.checked;
        if (key === "strongbox" && !event.target.checked) ommegaCapabilityDraft.strongbox_hal_stop = false;
      }
      ommegaCapabilityStatus(ommegaUiLocalize("设置尚未保存 / Settings not saved yet"));
      ommegaCapabilitySync();
    });
  }
  document.addEventListener("ommega-app-changes", event => {
    if (dialog.open && ommegaCapabilityDraft && ommegaCapabilityState &&
        ommegaCapabilityText(ommegaCapabilityDraft) !== ommegaCapabilityText(ommegaCapabilityState.config)) event.detail.dirty = true;
  });
  ommegaCapabilityRefresh();
  return true;
}

ommegaInstallCapabilityMask();
if (typeof window !== "undefined") window.addEventListener("ommega-settings-ready", ommegaInstallCapabilityMask);
