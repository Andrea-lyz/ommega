#!/system/bin/sh
# Ommega (A-side) module uninstall hook.
#
# Runs automatically when the module is removed via a root manager
# (KernelSU / Magisk / APatch). Removes every runtime artifact the A-side
# creates so an uninstall leaves no residue: daemon processes, the whole
# /data/misc/keystore/ommega tree, A-side files under the shared
# /data/adb/ommega state dir, and WebUI temp files.

MODDIR=${0%/*}
STATE_DIR=/data/adb/ommega
OMMEGA_DIR=/data/misc/keystore/ommega

# ---------------------------------------------------------------------------
# 1. Stop runtime processes
#    The daemon watchdog loops respawn the keymint/ommega-inject binaries, so kill
#    the daemons first (matched by their module path), then their children.
#    Only paths under the module / hot-update dirs are matched so the system's
#    own keymint HAL process is never touched.
# ---------------------------------------------------------------------------
pkill -9 -f 'modules/ommega/daemon' 2>/dev/null
pkill -9 -f 'modules/ommega/libs' 2>/dev/null
pkill -9 -f "$STATE_DIR/keymint" 2>/dev/null
pkill -9 -f "$STATE_DIR/ommega-inject" 2>/dev/null
# Hand the Soter service name back before the module disappears: a leftover
# software TA would keep the stock HAL stopped with nothing left to fix it.
"$MODDIR/soterta.sh" disable >/dev/null 2>&1
pkill -9 -f "$STATE_DIR/soterta/soter-svc" 2>/dev/null
pkill -9 -f 'soterta.sh' 2>/dev/null
sleep 1

# Restore any isolated vendor StrongBox HAL that Ommega stopped during this
# boot BEFORE restarting keystore2, so the respawned keystore2 can complete
# ISharedSecret negotiation cleanly without waiting on a stopped HAL.
HAL_STATE_FILE="$STATE_DIR/strongbox-hal.state"
if [ -f "$HAL_STATE_FILE" ]; then
  _restored=0
  for _cap_bin in "$MODDIR/libs/arm64-v8a/ommega-capability-policy" \
                  "$MODDIR/libs/x86_64/ommega-capability-policy"; do
    [ -x "$_cap_bin" ] || continue
    if "$_cap_bin" hal-restore >/dev/null 2>&1; then
      _restored=1
    fi
    break
  done
  if [ "$_restored" -eq 0 ]; then
    _cur_boot=$(cat /proc/sys/kernel/random/boot_id 2>/dev/null)
    _state_boot=$(sed -n 's/^boot_id=//p' "$HAL_STATE_FILE" 2>/dev/null | head -n 1)
    _stopped=$(sed -n 's/^stopped_by_ommega=//p' "$HAL_STATE_FILE" 2>/dev/null | head -n 1)
    _sb_svc=$(sed -n 's/^service=//p' "$HAL_STATE_FILE" 2>/dev/null | head -n 1)
    case "$_sb_svc" in
      ''|*[!A-Za-z0-9._-]*) _sb_svc= ;;
    esac
    if [ "$_stopped" = "true" ] && [ -n "$_sb_svc" ] && { [ -z "$_cur_boot" ] || [ "$_state_boot" = "$_cur_boot" ]; }; then
      start "$_sb_svc" 2>/dev/null || true
      _i=0
      while [ "$_i" -lt 24 ]; do
        [ "$(getprop "init.svc.$_sb_svc" 2>/dev/null)" = "running" ] && break
        sleep 0.25
        _i=$((_i + 1))
      done
    fi
  fi
  unset _restored _cap_bin _cur_boot _state_boot _stopped _sb_svc _i
fi

# Restart keystore2 so it drops any Ommega payload the injector loaded into it.
# The system service manager respawns keystore2 automatically; the fresh
# process no longer carries the injected library and falls back to the stock
# hardware keymint HAL.
K2=$(pidof keystore2 2>/dev/null | awk '{print $1}')
if [ -n "$K2" ] && kill -0 "$K2" 2>/dev/null; then
  kill -TERM "$K2" 2>/dev/null
  sleep 2
  kill -0 "$K2" 2>/dev/null && kill -KILL "$K2" 2>/dev/null
fi

# ---------------------------------------------------------------------------
# 2. Remove the A-side data tree
#    Keymaster DB, config, keybox, logs, RPC socket, crash counter, webroot
#    cache, etc. This is A-side-only, so deleting it wholesale is safe.
# ---------------------------------------------------------------------------
rm -rf "$OMMEGA_DIR"

# ---------------------------------------------------------------------------
# 3. Remove A-side files under the shared state dir
#    /data/adb/ommega is shared with the B-side module (ommegaclient_b), so we
#    only touch A-side-owned entries and leave relay/relay.conf/logs intact.
# ---------------------------------------------------------------------------
rm -f "$STATE_DIR/ommegadata"          # symlink -> /data/misc/keystore/ommega
rm -f "$STATE_DIR/keymint"             # hot-update binary
rm -f "$STATE_DIR/ommega-inject"       # hot-update binary
rm -f "$STATE_DIR/injector"            # legacy hot-update binary
rm -f "$STATE_DIR/restart.keymint"
rm -f "$STATE_DIR/restart.injector"
rm -f "$STATE_DIR/restart.all"
rm -f "$STATE_DIR/keymint-daemon.pid"
rm -f "$STATE_DIR/injector-daemon.pid"
rm -rf "$STATE_DIR/soterta"           # software Soter TA ledger, flag, status
rm -f "$STATE_DIR/soterta-watchdog.pid"
rm -f "$STATE_DIR/strongbox-hal.state"
rm -f "$STATE_DIR/.strongbox-hal.lock"
rm -f "$STATE_DIR/capability-prepare.json"

# ---------------------------------------------------------------------------
# 4. WebUI temp files
# ---------------------------------------------------------------------------
rm -f /data/local/tmp/ommega_save.log /data/local/tmp/ommega_*.log 2>/dev/null

# ---------------------------------------------------------------------------
# 5. Drop the shared state dir only if it is now completely empty (i.e. the
#    B-side module is not installed either).
# ---------------------------------------------------------------------------
[ -z "$(ls -A "$STATE_DIR" 2>/dev/null)" ] && rmdir "$STATE_DIR" 2>/dev/null

exit 0
