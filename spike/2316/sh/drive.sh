#!/bin/bash
# AET-WO-2316 §3: one batch, held to the spend cap, posted on the bus at its start and end, then the 15 min the lock
# stays free before the next. The spend is the sum of every 2316 container's lock-held wall_s in caps.log.
# Usage: drive.sh SETTING BATCH PREDICTED_S END_NS KILL_S RUN...
set -u
S=$1 B=$2 P=$3; shift 3
SH=$(dirname "$(readlink -f "$0")")
LOG=$HOME/.cache/aet-2316/kit/caps.log
BUS=$HOME/.cache/aet-bus/architect.md
spent() { awk '/ end rc=/{ sub(/.*wall_s=/, ""); s += $1 } END { printf "%.0f", s }' "$LOG" 2>/dev/null || echo 0; }
[ $(( $(spent) + P )) -le 36000 ] || { echo "cap: spent $(spent) s + predicted $P s > 36,000 s" | tee -a "$LOG"; exit 75; }
printf '\n## from aetslc, %s: AET-WO-2316 batch %s start (%s: %s; predicted %s s; lock-held so far %s s)\n' \
  "$(date -u +%FT%H:%MZ)" "$B" "$S" "$*" "$P" "$(spent)" >> "$BUS"
TAG=$B CPUS=${CPUS:-0-5} "$SH/img.sh" tools "bash /w/sh/batch.sh $S $B $*"
rc=$?
printf '\n## from aetslc, %s: AET-WO-2316 batch %s end (rc %s; %s; lock-held so far %s s)\n' "$(date -u +%FT%H:%MZ)" "$B" "$rc" \
  "$(awk -F'\t' -v b="$B" '$2 == b { printf "%s %s, ", $3, $15 }' "$HOME/.cache/aet-2316/runs/tally.tsv")" "$(spent)" >> "$BUS"
sleep 900
exit $rc
