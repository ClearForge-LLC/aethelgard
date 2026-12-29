#!/usr/bin/env bash
# AET-WO-4432 step 0, third pass: the join test with every `zone_connect 0` pad left out (the uncommitted
# AET_4432_ZC0 hack, the pads read from the emitted board): Sentinel-03 emitted again, its notes and vias compared.
set -uo pipefail
[ -e /run/.containerenv ] || { echo "step0c.sh: not in a container; refusing" >&2; exit 2; }
o=/w/out; rm -rf $o/s03z $o/probe3.tsv*
export CARGO_HOME=/ch CARGO_TARGET_DIR=/t CARGO_BUILD_JOBS=6
cd /repo; cargo build --offline --locked -p aethelgard-cli 2>&1 | tail -1
echo "== emit $(date -u +%H:%M:%SZ)"; AET_4432_ZC0=/w/zc0.txt AET_4432_NEVER=$o/dump/never.kicad_pcb AET_4432_OUT=$o/probe3.tsv \
  /t/debug/aethelgard emit --file examples/sentinel-03.json --out $o/s03z > $o/emit-z.json; echo rc=$?
sha256sum $o/s03/sentinel-03.kicad_pcb $o/s03z/sentinel-03.kicad_pcb
echo "== end $(date -u +%H:%M:%SZ)"
