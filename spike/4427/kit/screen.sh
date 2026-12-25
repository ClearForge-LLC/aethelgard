#!/bin/bash
# AET-WO-4427 (1) screen, inside the image: Sentinel-03 emitted, check drc, check fill --rows on the board as emitted
# (a3) and with its sense keep-outs stripped (base, 4424's method), check fill --expect, KiCad's pieces at the gated
# pads (pieces.py on the always re-saves, kept by AET_PROBE_KEEP when the binary carries PROBE-4427-KEEP), and the
# engine's pours from emit's report. Usage: screen.sh TAG BIN   (AET_PROBE_* pass through from the caller's env)
set -u
TAG=$1; B=$2; C=/kit/4427/s-$TAG; rm -rf $C; mkdir -p $C
cd /repo; unset TMPDIR
echo "start $(date -u +%FT%TZ) load $(cut -d' ' -f1-3 /proc/loadavg) bin $(sha256sum $B | cut -c1-16) probes: $(env | grep '^AET_PROBE' | tr '\n' ' ')"
t0=$(date +%s); $B emit --file examples/sentinel-03.json --out $C/board > $C/emit.json 2> $C/emit.err; echo "emit $? $(( $(date +%s)-t0 )) s"
P=$C/board/sentinel-03.kicad_pcb; [ -f $P ] || { echo "no board"; exit 1; }
echo "board $(sha256sum $P | cut -c1-16)"
$B check drc --board $P --spec examples/sentinel-03.json --schematic $C/board/sentinel-03.kicad_sch > $C/drc.json 2>&1; echo "drc $?"
mkdir -p $C/keep-a3 $C/keep-base
AET_PROBE_KEEP=$C/keep-a3 $B check fill --board $P --spec examples/sentinel-03.json --rows $C/a3.rows > $C/fill-a3.json 2> $C/fill-a3.err; echo "fill-a3 $?"
$B check fill --board $P --spec examples/sentinel-03.json --expect ci/expect/s03-bound-fill.tsv > $C/expect.json 2> $C/expect.err; echo "expect $?"
python3 -I /kit/4427/strip-sense.py $P $C/base.kicad_pcb
AET_PROBE_KEEP=$C/keep-base $B check fill --board $C/base.kicad_pcb --spec examples/sentinel-03.json --rows $C/base.rows > $C/fill-base.json 2> $C/fill-base.err; echo "fill-base $?"
for k in a3 base; do [ -f $C/keep-$k/always.kicad_pcb ] && python3 /kit/4427/pieces.py $C/keep-$k/always.kicad_pcb | sed "s/^/$k /"; done > $C/pieces.tsv 2> $C/pieces.err; echo "pieces $(wc -l < $C/pieces.tsv) rows"
echo "end $(date -u +%FT%TZ) load $(cut -d' ' -f1-3 /proc/loadavg)"
