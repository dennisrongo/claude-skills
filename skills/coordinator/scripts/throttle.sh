#!/usr/bin/env bash
# Usage: throttle.sh <command> [args...]
# Runs the command once one of COORD_SLOTS machine-wide slots is free (default 2), then frees the slot.
# COORD_DIR holds the slot folders (default ~/.local/state/coord-throttle); COORD_POLL is the wait in seconds
# between checks while every slot is taken (default 30). Use the same values for every caller on the machine.
set -u

slots=${COORD_SLOTS:-2}
state=${COORD_DIR:-$HOME/.local/state/coord-throttle}
poll=${COORD_POLL:-30}

case $slots in ''|*[!0-9]*|0) echo "throttle: COORD_SLOTS must be a positive integer, got '$slots'" >&2; exit 2;; esac
[ $# -gt 0 ] || { echo "usage: throttle.sh <command> [args...]" >&2; exit 2; }
mkdir -p "$state" || exit 1

held=""
clearing=""
child=""
poller=""
release() {
  [ -n "$poller" ] && kill "$poller" 2>/dev/null
  [ -n "$clearing" ] && rm -f "$clearing"
  [ -n "$held" ] || return 0
  rm -f "$held/owner"
  rmdir "$held" 2>/dev/null
  return 0
}
on_signal() {
  if [ -n "$child" ]; then kill -TERM "$child" 2>/dev/null; else exit 143; fi
}
trap release EXIT
trap on_signal INT TERM

# Creates the file with this process id, or fails if it exists. The shell opens it with O_EXCL, so only one caller
# wins; mkdir is not used as the lock because some versions report success for a folder another process just made.
claim() {
  (set -C; echo $$ > "$1") 2>/dev/null
}

dead() {
  [ -n "$1" ] && ! kill -0 "$1" 2>/dev/null
}

# 0 = slot taken (path in $held), 1 = all slots busy, 2 = a dead owner's slot was cleared, try again now
try_slots() {
  local n dir owner
  for n in $(seq 1 "$slots"); do
    dir="$state/slot-$n"
    mkdir -p "$dir" 2>/dev/null
    if claim "$dir/owner"; then
      held=$dir
      return 0
    fi
    owner=$(cat "$dir/owner" 2>/dev/null)
    # One caller clears at a time and reads the owner again first: another may have cleared and taken the slot since.
    if dead "$owner" && claim "$dir.clearing"; then
      clearing="$dir.clearing"
      owner=$(cat "$dir/owner" 2>/dev/null)
      if dead "$owner"; then
        rm -f "$dir/owner"
        rmdir "$dir" 2>/dev/null
      fi
      rm -f "$clearing"
      clearing=""
      return 2
    fi
  done
  return 1
}

while :; do
  try_slots
  case $? in
    0) break ;;
    2) continue ;;
  esac
  echo "throttle: all $slots slots busy, checking again in ${poll}s" >&2
  sleep "$poll" &
  poller=$!
  wait "$poller"
  poller=""
done

echo "throttle: running in $(basename "$held"): $*" >&2
"$@" <&0 &
child=$!
wait "$child"
status=$?
wait "$child" 2>/dev/null
exit $status
