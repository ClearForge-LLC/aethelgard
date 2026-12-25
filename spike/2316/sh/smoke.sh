#!/bin/bash
# AET-WO-2316 step 0 item 5, in the tools image after the build: a 0.5 s smoke per setting (base runs the unmodified
# capture). Each prints the loop's setup.cmds against F1b's, paths normalised (the setting's line is the only other
# difference allowed), and the setting's answers from setup.out (the read-back).
# Usage: bash /w/sh/smoke.sh SETTING...
set -u
BIN=/repo/target/aet2316/release
norm() { sed -E 's#/cache/[^ ]*/tool/#TOOL/#g' "$1"; }
mkdir -p /cache/smoke
for S in "$@"; do
  CAP=/cache/cap/$S; [ "$S" = base ] && CAP=/cache/cap/cli12/2
  D=/cache/smoke/$S; rm -rf "$D"
  AET_RESC=/run/user/$(id -u)/q.resc timeout -k 30 600 "$BIN/loop" "$D" 100000 500000000 /cache/in/flight25b.json "$CAP" \
    > "$D.out" 2>&1
  echo "## $S rc=$? $(tr -d ' \n' < "$D/summary.json" 2>/dev/null | grep -o '"replay_ok":[a-z]*')"
  echo "setup.cmds against F1b's, paths normalised:"; diff <(norm /cache/plants/F1b/setup.cmds) <(norm "$D/setup.cmds")
  echo "read-back:"; grep -A1 -E 'SerialExecution|PerformanceInMips' "$D/setup.out"
done
