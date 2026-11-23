#!/usr/bin/env bash
# Runs one command with a limit on its run time and on its resident memory, so that a proof made
# on a laptop cannot take the machine with it.
#
#   scripts/m5-guard.sh SECONDS GIB command [argument...]
#
# The command runs with its output unchanged. About once a second the resident memory of its process
# and of that process's children is read with `ps`, so that the command may also be `/usr/bin/time
# ...`. Past SECONDS, or when one of these processes has GIB (units of 2^30 bytes) or more, all of
# them are stopped and the script ends with exit code 124 (time) or 125 (memory); otherwise it ends
# with the command's own exit code. The last line it prints, on standard error, says what it saw.
# The memory is a sample: a peak between two samples is not seen (what the command prints about its
# own peak is exact).
set -euo pipefail
if [ "$#" -lt 3 ]; then
  sed -n '2,14p' "$0" >&2
  exit 2
fi
LIMIT_S="$1" LIMIT_GIB="$2"
shift 2

"$@" &
PID=$!
# The command's process and its children, the children first.
family() { pgrep -P "$PID" 2>/dev/null || true; echo "$PID"; }
stop() { local p; for p in $(family); do kill "$p" 2>/dev/null || true; done; }
trap 'stop' INT TERM
START=$SECONDS
PEAK_KIB=0
STOPPED=""
while kill -0 "$PID" 2>/dev/null; do
  sleep 1
  for p in $(family); do
    RSS_KIB="$(ps -o rss= -p "$p" 2>/dev/null | tr -d ' ' || true)"
    [ -n "$RSS_KIB" ] || continue
    [ "$RSS_KIB" -le "$PEAK_KIB" ] || PEAK_KIB="$RSS_KIB"
    if [ "$((RSS_KIB / 1048576))" -ge "$LIMIT_GIB" ]; then STOPPED="memory"; fi
  done
  if [ "$((SECONDS - START))" -gt "$LIMIT_S" ]; then STOPPED="time"; fi
  if [ -n "$STOPPED" ]; then
    stop
    break
  fi
done
CODE=0
wait "$PID" || CODE=$?
SEEN="after $((SECONDS - START)) s; largest resident memory seen ${PEAK_KIB} KiB; limits ${LIMIT_S} s and ${LIMIT_GIB} GiB"
case "$STOPPED" in
  time) echo "GUARD: stopped for time, $SEEN" >&2; exit 124 ;;
  memory) echo "GUARD: stopped for memory, $SEEN" >&2; exit 125 ;;
esac
echo "GUARD: not stopped, the command ended $SEEN" >&2
exit "$CODE"
