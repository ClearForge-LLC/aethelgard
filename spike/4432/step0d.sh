#!/usr/bin/env bash
# AET-WO-4432 step 0, fourth pass: KiCad's fill of the board the zone_connect rule emits (step0c.sh), measured by
# `check fill --rows` (the zone_connect rule set for the reader too; judged against `a3`, which it is expected to fail only by the island the new stitch joins).
set -uo pipefail
[ -e /run/.containerenv ] || { echo "step0d.sh: not in a container; refusing" >&2; exit 2; }
o=/w/out; rm -rf $o/dumpz; mkdir -p $o/dumpz
cd /repo; a=/t/debug/aethelgard; export AET_4432_ZC0=/w/zc0.txt
echo "== check fill $(date -u +%H:%M:%SZ)"; AET_4432_DUMP=$o/dumpz $a check fill --board $o/s03z/sentinel-03.kicad_pcb \
  --spec examples/sentinel-03.json --rows $o/rows-z.tsv > $o/fill-z.json; echo rc=$?
AET_4432_DUMP=$o/dumpz $a check fill --board $o/s03z/sentinel-03.kicad_pcb --spec examples/sentinel-03.json \
  --expect ci/expect/s03-bound-fill.tsv > $o/fill-z-expect.json; echo expect-rc=$?
echo "== end $(date -u +%H:%M:%SZ)"
