#!/bin/sh
# Host-only contract tests for boot daemon launch and session-leader guard.
# Never execute complete boot or service scripts; extract functions into a
# disposable /tmp tree only.
set -eu
SOURCE=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
TEMPLATE=$SOURCE/template

for file in post-fs-data.sh service.sh daemon daemon-injector soterta.sh; do
  sh -n "$TEMPLATE/$file"
done
sh -n "$0"

# Ensure no non-comment line in any boot/daemon script invokes setsid.
for file in post-fs-data.sh service.sh daemon daemon-injector soterta.sh; do
  if awk '
    /^[[:space:]]*#/ { next }
    /(^|[^A-Za-z0-9_])setsid([^A-Za-z0-9_]|$)/ { found=1; print FILENAME ":" NR ":" $0 }
    END { exit (found ? 0 : 1) }
  ' "$TEMPLATE/$file"; then
    echo "FAIL: unexpected setsid invocation in $file" >&2
    exit 1
  fi
done

TEST_ROOT=$(mktemp -d /tmp/ommega-boot-daemons.XXXXXX)
case "$TEST_ROOT" in /tmp/ommega-boot-daemons.*) ;; *) exit 1 ;; esac
MOCK_PID=
cleanup() {
  if [ -n "$MOCK_PID" ]; then
    kill "$MOCK_PID" 2>/dev/null || true
    wait "$MOCK_PID" 2>/dev/null || true
  fi
  case "$TEST_ROOT" in
    /tmp/ommega-boot-daemons.*)
      rm -rf -- "$TEST_ROOT"
      [ ! -e "$TEST_ROOT" ] || exit 1
      printf 'temporary mock tree cleaned\n'
      ;;
    *) exit 1 ;;
  esac
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM

mkdir -p "$TEST_ROOT/bin" "$TEST_ROOT/proc"

# Poison setsid first on PATH so any invocation fails immediately.
printf '#!/bin/sh\nexit 99\n' > "$TEST_ROOT/bin/setsid"
chmod 755 "$TEST_ROOT/bin/setsid"
PATH="$TEST_ROOT/bin:$PATH"
export PATH

count=0
ok() {
  count=$((count + 1))
  printf 'ok %s - %s\n' "$count" "$1"
}

expect_nonzero() {
  if "$@"; then
    echo "FAIL: expected non-zero status from $*" >&2
    exit 1
  fi
}

# Extract pid_is_session_leader from service.sh, rewriting /proc/ to the mock tree.
awk -v root="$TEST_ROOT" '
  /^pid_is_session_leader\(\)/ { in_fn=1 }
  in_fn { gsub("/proc/", root "/proc/"); print }
  in_fn && /^}$/ { exit }
' "$TEMPLATE/service.sh" > "$TEST_ROOT/session-leader.sh"
grep -q '^pid_is_session_leader()' "$TEST_ROOT/session-leader.sh"
. "$TEST_ROOT/session-leader.sh"

mkdir -p "$TEST_ROOT/proc/1979" "$TEST_ROOT/proc/1923" "$TEST_ROOT/proc/500" "$TEST_ROOT/proc/501"
printf '1979 (busybox) S 1 0 0 0 -1\n' > "$TEST_ROOT/proc/1979/stat"
printf '1923 (sh) S 1 1923 1923 0 -1\n' > "$TEST_ROOT/proc/1923/stat"
printf '500 (weird ) name) S 1 400 400 0 -1\n' > "$TEST_ROOT/proc/500/stat"
printf '501 (weird ) name) S 1 501 501 0 -1\n' > "$TEST_ROOT/proc/501/stat"

expect_nonzero pid_is_session_leader 1979
ok 'inherited pgrp=0 sid=0 is not a session leader'

pid_is_session_leader 1923
ok 'setsid pgrp=pid sid=pid is detected as a session leader'

expect_nonzero pid_is_session_leader 500
ok 'comm with spaces and ) and sid!=pid is not a session leader'

pid_is_session_leader 501
ok 'comm with spaces and ) and sid=pid is detected as a session leader'

expect_nonzero pid_is_session_leader 999999
ok 'missing /proc/<pid>/stat returns non-zero'

# Extract start_daemon_early from post-fs-data.sh and run against a mock script.
awk '
  /^start_daemon_early\(\)/ { in_fn=1 }
  in_fn { print }
  in_fn && /^}$/ { exit }
' "$TEMPLATE/post-fs-data.sh" > "$TEST_ROOT/start-daemon-early.sh"
grep -q '^start_daemon_early()' "$TEST_ROOT/start-daemon-early.sh"
. "$TEST_ROOT/start-daemon-early.sh"

pid_matches_script() {
  kill -0 "$1" 2>/dev/null
}
sleep() {
  :
}

MOCK_SCRIPT="$TEST_ROOT/mock-daemon.sh"
PIDFILE="$TEST_ROOT/mock-daemon.pid"
printf '#!/bin/sh\ncommand sleep 5\n' > "$MOCK_SCRIPT"
chmod 755 "$MOCK_SCRIPT"

start_daemon_early "$MOCK_SCRIPT" "$PIDFILE"
[ -f "$PIDFILE" ]
MOCK_PID=$(cat "$PIDFILE")
[ -n "$MOCK_PID" ]
kill -0 "$MOCK_PID" 2>/dev/null
ok 'start_daemon_early launches daemon without invoking setsid and records live pid'

printf 'PASS: %s boot-daemon contracts; 6 sh -n syntax checks\n' "$count"
