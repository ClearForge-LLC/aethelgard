#!/bin/bash
# AET-WO-4421 (2), the 18:31Z ruling's live measurement, run by img.sh with REPO = a scratch checkout of the branch whose
# embedded model is the logging copy (mk-trace-built.py; its trace in the tool directory, which the CLI keeps) and
# TAG=4421trace. Pairs of s03-arm runs, interleaved: the trace CLI on its own emitted platform, and main's CLI
# (7a510862, /cache/target-4421main) on M2's platform; the first of each pair alternates. Host load (loadavg, free -m)
# before each run. Each verdict projected by proj.py --no-path against main's 2eed7756. Stops when the trace CLI has 2
# outliers (and main as many runs), or after MAX pairs. Usage: m8.sh [MAX]
set -u
umask 022
max=${1:-20}
{ cargo build --locked -p aethelgard-cli --bin aethelgard && cargo build --locked --manifest-path bridge/Cargo.toml; } > /cache/m8-build.log 2>&1 || { tail -20 /cache/m8-build.log; exit 2; }
T=$CARGO_TARGET_DIR/debug/aethelgard; M=/cache/target-4421main/debug/aethelgard
sha256sum $T $M models/renode/AethelgardSTM32DMA.cs
G=/cache/gen8; rm -rf $G; mkdir -p $G
$T generate --spec examples/sentinel-03.json --out "$G/sentinel-03" > "$G/sentinel-03.json" 2>&1 || exit 3
PT=$G/sentinel-03/board/sentinel-03.foreign.repl; PM=/cache/gen/sentinel-03/board/sentinel-03.foreign.repl
echo "platforms trace $(sha256sum < $PT | cut -c1-16) main $(sha256sum < $PM | cut -c1-16)"
elf=/cache/elf-ef6febf8/sentinel-03/arducopter.elf
NORMAL=2eed77565c6659e6a10e3d73a172aa059e55cb01c0882039908720899136b477
one() { # who k
  local who=$1 k=$2 bin plat name
  if [ "$who" = trace ]; then bin=$T; plat=$PT; else bin=$M; plat=$PM; fi
  name=m8-$who-$k
  echo "LOAD $name $(cut -d' ' -f1-3 /proc/loadavg) mem_avail_mib=$(awk '/MemAvailable/ {print int($2/1024)}' /proc/meminfo)"
  BIN=$bin bash /kit/sh/capture.sh "$name" -- simulate --spec examples/sentinel-03.json --platform "$plat" --firmware "$elf" \
    --foreign 12000ms --input crates/aethelgard-cli/tests/fixtures/4412/armread12.json | sed "s/^/RUN $name /"
  local h; h=$(python3 -I /kit/proj.py --no-path /cache/cap/$name/out.json | cut -c1-64)
  local v; v=$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1])).get("verdict"))' /cache/cap/$name/out.json)
  if [ "$h" = "$NORMAL" ]; then echo "PROJ $name normal $v"; else echo "PROJ $name OUTLIER ${h:0:16} $v"; [ "$who" = trace ] && outliers=$((outliers + 1)); fi
}
outliers=0
for k in $(seq 1 "$max"); do
  if [ $((k % 2)) = 1 ]; then one trace $k; one main $k; else one main $k; one trace $k; fi
  [ "$outliers" -ge 2 ] && break
done
echo "DONE pairs=$k trace_outliers=$outliers"
