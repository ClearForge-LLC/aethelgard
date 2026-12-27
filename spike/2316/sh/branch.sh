#!/bin/bash
# AET-WO-2316, the one measurement asked at 16:55Z: 25 s runs of the unmodified capture until one takes the cd94775a
# branch. Renode's log is flushed per line, so the branch shows at the firmware's SPI2 reconfiguration: 8.133838510 s on
# cd94775a, 8.133842920 s on 1427ae02 (out/compare.txt). A run on 1427ae02 is stopped there (its process group only).
# Usage, in the tools image via img.sh: bash /w/sh/branch.sh LABEL RUN...   (runs go to /cache/runs/LABEL)
set -u
BIN=/repo/target/aet2316/release D=/cache/runs/$1 CAP=/cache/cap/cli12/2; shift
mkdir -p "$D"
for R in "$@"; do
  [ -e "$D/$R" ] && { echo "$D/$R exists" >&2; exit 65; }
  AET_RESC=/run/user/$(id -u)/q.resc setsid timeout -k 30 7200 "$BIN/loop" "$D/$R" 100000 25000000000 \
    /cache/in/flight25b.json "$CAP" > "$D/$R.out" 2>&1 &
  pid=$! b=
  while kill -0 "$pid" 2>/dev/null; do
    b=$(grep -m1 -o '^\[00:00:08\.1338\(38510\|42920\)\].*spi2' "$D/$R/renode.log" 2>/dev/null | cut -c2-19)
    [ -n "$b" ] && break; sleep 5
  done
  echo "$R branch at SPI2: ${b:-none seen}"
  if [ "$b" = 00:00:08.133842920 ]; then kill -TERM -- "-$pid"; wait "$pid"; echo "$R stopped (1427ae02)"; continue; fi
  wait "$pid"; echo "$R rc=$?"; exit 0
done
