#!/bin/bash
# AET-WO-4427 (1) full run, inside the image, on a screened board: extract (the windows and credits, as CI's
# bench-package-s03-bound runs it) and verify --fab-out (VERIFY_S03 read from ci.yml, as bench-package-s03 runs it).
# Usage: full.sh TAG BIN   (AET_PROBE_* pass through: verify emits again, so the probe must be set as for the screen)
set -u
TAG=$1; B=$2; C=/kit/4427/s-$TAG; cd /repo; unset TMPDIR
echo "start $(date -u +%FT%TZ) load $(cut -d' ' -f1-3 /proc/loadavg) bin $(sha256sum $B | cut -c1-16) probes: $(env | grep '^AET_PROBE' | tr '\n' ' ')"
t0=$(date +%s); $B extract --board $C/board/sentinel-03.kicad_pcb --spec examples/sentinel-03.json > $C/x.json 2> $C/x.err; echo "extract $? $(( $(date +%s)-t0 )) s"
V=$(awk '/VERIFY_S03: >-/{f=1;next} f&&!/^        /{exit} f' .github/workflows/ci.yml | tr -s ' \n' ' ' | sed "s#target/debug/aethelgard#$B#")
rm -rf $C/package; t0=$(date +%s); $V --fab-out $C/package > $C/fab.json 2> $C/fab.err; echo "verify $? $(( $(date +%s)-t0 )) s"
echo "end $(date -u +%FT%TZ) load $(cut -d' ' -f1-3 /proc/loadavg)"
