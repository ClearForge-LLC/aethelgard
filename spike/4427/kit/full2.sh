#!/bin/bash
# AET-WO-4427 (1): full.sh's two steps run side by side in one container, to fit the window. Usage: full2.sh TAG BIN
set -u
TAG=$1; B=$2; C=/kit/4427/s-$TAG; cd /repo; unset TMPDIR
echo "start $(date -u +%FT%TZ) load $(cut -d' ' -f1-3 /proc/loadavg) bin $(sha256sum $B | cut -c1-16) probes: $(env | grep '^AET_PROBE' | cut -c1-40 | tr '\n' ' ')"
( t0=$(date +%s); $B extract --board $C/board/sentinel-03.kicad_pcb --spec examples/sentinel-03.json > $C/x.json 2> $C/x.err; echo "extract $? $(( $(date +%s)-t0 )) s" ) &
V=$(awk '/VERIFY_S03: >-/{f=1;next} f&&!/^        /{exit} f' .github/workflows/ci.yml | tr -s ' \n' ' ' | sed "s#target/debug/aethelgard#$B#")
( rm -rf $C/package; t0=$(date +%s); $V --fab-out $C/package > $C/fab.json 2> $C/fab.err; echo "verify $? $(( $(date +%s)-t0 )) s" ) &
wait
echo "end $(date -u +%FT%TZ) load $(cut -d' ' -f1-3 /proc/loadavg)"
