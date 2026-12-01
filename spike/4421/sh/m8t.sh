#!/bin/bash
# AET-WO-4421 (2), the 18:31Z ruling's D1/D2 count, second batch. m8.sh's traces were lost: the CLI removes its scratch
# (and the tool directory the logging copy writes to) at exit, and capture.sh copies the scratch only as Renode starts.
# This runs the trace CLI alone (m8.sh's batch already met count (i): main 9 runs) and, while each run lives, hard-links
# tool/aet4421-trace.txt and its .first into /cache/trc/NAME (same mount as /cache/scr), so the inode outlives the
# CLI's cleanup. Run by img.sh with REPO = the trace checkout and TAG=4421trace, after m8.sh (reuses its build and
# /cache/gen8). Stops at 2 outliers, or after MAX runs; aborts if run 1 leaves no trace. Usage: m8t.sh [MAX]
set -u
umask 022
max=${1:-20}
T=$CARGO_TARGET_DIR/debug/aethelgard; PT=/cache/gen8/sentinel-03/board/sentinel-03.foreign.repl
sha256sum $T $PT
elf=/cache/elf-ef6febf8/sentinel-03/arducopter.elf
NORMAL=2eed77565c6659e6a10e3d73a172aa059e55cb01c0882039908720899136b477
outliers=0
for k in $(seq 1 "$max"); do
  name=m8t-$k; D=/cache/trc/$name; rm -rf "$D"; mkdir -p "$D"
  ( for f in aet4421-trace.txt aet4421-trace.txt.first; do
      until ls /cache/scr/$name/aethelgard-*/tool/$f > /dev/null 2>&1; do sleep 0.05; done
      ln /cache/scr/$name/aethelgard-*/tool/$f "$D/$f"
    done ) &
  wl=$!
  echo "LOAD $name $(cut -d' ' -f1-3 /proc/loadavg) mem_avail_mib=$(awk '/MemAvailable/ {print int($2/1024)}' /proc/meminfo)"
  BIN=$T bash /kit/sh/capture.sh "$name" -- simulate --spec examples/sentinel-03.json --platform "$PT" --firmware "$elf" \
    --foreign 12000ms --input crates/aethelgard-cli/tests/fixtures/4412/armread12.json | sed "s/^/RUN $name /"
  kill $wl 2> /dev/null; wait $wl 2> /dev/null
  lines=$(cat "$D/aet4421-trace.txt" 2> /dev/null | wc -l)
  echo "TRACE $name lines=$lines first=$(cat "$D/aet4421-trace.txt.first" 2> /dev/null | wc -l)"
  [ "$k" = 1 ] && [ "$lines" = 0 ] && { echo "ABORT no trace on run 1"; exit 4; }
  h=$(python3 -I /kit/proj.py --no-path /cache/cap/$name/out.json | cut -c1-64)
  v=$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1])).get("verdict"))' /cache/cap/$name/out.json)
  if [ "$h" = "$NORMAL" ]; then echo "PROJ $name normal $v"; else echo "PROJ $name OUTLIER ${h:0:16} $v"; outliers=$((outliers + 1)); fi
  [ "$outliers" -ge 2 ] && break
done
echo "DONE runs=$k trace_outliers=$outliers"
