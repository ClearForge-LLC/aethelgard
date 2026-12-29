#!/usr/bin/env bash
# AET-WO-4432 step 0, second pass: the probed emit alone, against step0.sh's never-removing fill, with the fill table
# and each fill's overlap with each raster piece.
set -uo pipefail
[ -e /run/.containerenv ] || { echo "step0b.sh: not in a container; refusing" >&2; exit 2; }
o=/w/out; rm -rf $o/s03q $o/probe2.tsv*
export CARGO_HOME=/ch CARGO_TARGET_DIR=/t CARGO_BUILD_JOBS=6
cd /repo; echo "== build $(date -u +%H:%M:%SZ)"; cargo build --offline --locked -p aethelgard-cli 2>&1 | tail -1
echo "== emit $(date -u +%H:%M:%SZ)"; AET_4432_NEVER=$o/dump/never.kicad_pcb AET_4432_OUT=$o/probe2.tsv /t/debug/aethelgard emit \
  --file examples/sentinel-03.json --out $o/s03q > $o/emit-q.json; echo rc=$?
cmp $o/s03/sentinel-03.kicad_pcb $o/s03q/sentinel-03.kicad_pcb && echo BOARDS-EQUAL
wc -l $o/probe2.tsv*; echo "== end $(date -u +%H:%M:%SZ)"
