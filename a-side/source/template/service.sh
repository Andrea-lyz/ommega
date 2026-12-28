MODDIR=${0%/*}

# KeyMint runs as the keystore user; slots written by root (file manager, older
# imports) must be readable before the TA starts.
for _slot in /data/misc/keystore/ommega/keybox.xml /data/misc/keystore/ommega/keybox-strongbox.xml /data/misc/keystore/ommega/data/auth-signing-keybox.conf; do
  [ -f "$_slot" ] || continue
  _owner=$(stat -c %U "$_slot" 2>/dev/null)
  if [ "$_owner" != "keystore" ]; then
    chown keystore:keystore "$_slot" 2>/dev/null || true
  fi
  # These slots hold private keys; never leave them group/world accessible.
  chmod 600 "$_slot" 2>/dev/null || true
done
unset _slot _owner
STATE_DIR=/data/adb/ommega
PROP_FILE="$MODDIR/module.prop"

mkdir -p "$STATE_DIR"

# Update the module.prop description so the module card reflects runtime state.
# Mirrors the legacy A-side (client-a) behaviour.
update_status() {
  local status="$1"
  [ -f "$PROP_FILE" ] || return 0
  sed -i 's/^description=.*/description='"$status"'/' "$PROP_FILE" 2>/dev/null || true
}

pid_matches_script() {
  local pid script cmdline
  pid=$1
  script=$2
  [ -r "/proc/$pid/cmdline" ] || return 1
  cmdline=$(tr '\0' ' ' < "/proc/$pid/cmdline" 2>/dev/null)
  echo "$cmdline" | grep -F "$script" >/dev/null 2>&1
}

pid_is_session_leader() {
  local pid sid
  pid=$1
  [ -r "/proc/$pid/stat" ] || return 1
  sid=$(awk '{ sub(/^.*\)[[:space:]]+/, ""); print $4 }' "/proc/$pid/stat" 2>/dev/null)
  [ -n "$sid" ] && [ "$sid" = "$pid" ]
}

start_daemon() {
  local script pidfile pid
  script=$1
  pidfile=$2

  if [ -f "$pidfile" ]; then
    pid=$(cat "$pidfile" 2>/dev/null)
    if [ -n "$pid" ] && kill -0 "$pid" 2>/dev/null && pid_matches_script "$pid" "$script"; then
      return 0
    fi
    rm -f "$pidfile"
  fi

  sh "$script" </dev/null >/dev/null 2>&1 &
  pid=$!
  echo $pid > "$pidfile"
  sleep 1
  if ! kill -0 "$pid" 2>/dev/null || ! pid_matches_script "$pid" "$script"; then
    rm -f "$pidfile"
    return 1
  fi
  return 0
}

# WebUI is served by the KernelSU/APatch manager, which auto-detects the
# module's webroot/ folder and injects the window.ksu bridge. No separate
# web server is needed.

# Unconditionally clear any leftover module processes so a fresh start never
# coexists with a stale instance (e.g. after a module update or a manual
# restart where the old watchdog died but its children survived). Only
# module-owned paths are matched; the system keymint HAL is never touched.
kill_all() {
  pkill -9 -f 'modules/ommega/daemon' 2>/dev/null
  pkill -9 -f 'modules/ommega/libs' 2>/dev/null
  pkill -9 -f "$STATE_DIR/keymint" 2>/dev/null
  pkill -9 -f "$STATE_DIR/ommega-inject" 2>/dev/null
  pkill -9 -f "$STATE_DIR/soterta/soter-svc" 2>/dev/null
  pkill -9 -f 'soterta.sh' 2>/dev/null
  sleep 1
}

daemons_alive() {
  local spec pf sp p
  for spec in "$STATE_DIR/keymint-daemon.pid:$MODDIR/daemon" "$STATE_DIR/injector-daemon.pid:$MODDIR/daemon-injector"; do
    pf=${spec%%:*}
    sp=${spec#*:}
    [ -f "$pf" ] || return 1
    p=$(cat "$pf" 2>/dev/null)
    [ -n "$p" ] && kill -0 "$p" 2>/dev/null && pid_matches_script "$p" "$sp" && ! pid_is_session_leader "$p" || return 1
  done
  return 0
}

service_status=0
if daemons_alive; then
  update_status "Ommega ✅ 运行中"
else
  kill_all
  update_status "Ommega ⏳ 启动中"
  start_daemon "$MODDIR/daemon" "$STATE_DIR/keymint-daemon.pid" || service_status=1
  start_daemon "$MODDIR/daemon-injector" "$STATE_DIR/injector-daemon.pid" || service_status=1
fi
# The Soter watchdog runs whether or not the software TA is enabled: the enable
# flag is a file the WebUI writes, so something has to notice it, and the same
# loop is what restores the stock HAL after a daemon crash instead of leaving
# Soter stopped with nobody to fix it.
start_daemon "$MODDIR/soterta.sh" "$STATE_DIR/soterta-watchdog.pid" || service_status=1

# BEGIN VB_SYNC
# The first keymint start creates config.toml. Mirror only VB overrides; never
# change or reset existing SPL fields, and report a failed reload to the caller.
if [ -f "$MODDIR/webui-trust.sh" ]; then
  if ! sh "$MODDIR/webui-trust.sh" sync; then
    echo "ommega: Verified Boot config sync failed" >&2
    service_status=1
  fi
fi
# END VB_SYNC

# Stop an isolated vendor StrongBox HAL only after sys.boot_completed=1 and the
# first unlock of this boot, once keystore2 negotiation is confirmed.
# Runs asynchronously in the background and never restarts keystore2.
for _cap_bin in "$MODDIR/libs/arm64-v8a/ommega-capability-policy" \
                "$MODDIR/libs/x86_64/ommega-capability-policy"; do
  [ -x "$_cap_bin" ] || continue
  (
    if ! "$_cap_bin" hal-apply 2>&1; then
      log -t ommega "StrongBox HAL apply reported an error"
    fi
  ) >/dev/null 2>&1 &
  break
done
unset _cap_bin

exit "$service_status"
