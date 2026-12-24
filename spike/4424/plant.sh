#!/bin/bash
# AET-WO-4424 (1): the planted board (ci/plant-s03-bound.py on main's spec, hashes from the CLI's refusal, as CI does),
# emitted, then check drc, check erc, extract, check fill --rows, [verify]. Env passes through to the run (AET_PROBE_*).
# Usage: plant.sh <tag> [verify]
set -u
TAG=$1; V=${2:-}
R=/scratch/forge/aethelgard-4424; H=/scratch/forge/aet-4424-cache/m/p-$TAG; C=/kit/m/p-$TAG
IMG=/scratch/forge/aet-4424-cache/sh/img.sh
PROBE="${AET_PROBE_TIE:+export AET_PROBE_TIE=$AET_PROBE_TIE;}"
rm -rf $H; mkdir -p $H
flock -o ~/.cache/aet-architect/full-suite.lock bash -c '
set -u; H='$H'; C='$C'; R='$R'; IMG='$IMG'; V='"'$V'"'
echo "start $(date -Is) load $(cut -d" " -f1-3 /proc/loadavg) avail $(awk "/MemAvailable/{print int(\$2/1048576)}" /proc/meminfo) GiB"
cd $R && python3 -I ci/plant-s03-bound.py $H/s03-bound || exit 5
env MEM=16G $IMG bash -c "cd /repo && cargo build -q --locked --offline -p aethelgard-cli && cargo build -q --locked --offline --manifest-path bridge/Cargo.toml && cd $C/s03-bound && /repo/target/img/debug/aethelgard validate --file s03-bound.json > $C/drift.json; echo validate \$?"
cd $R && python3 -I ci/plant-s03-bound.py $H/s03-bound $H/drift.json || exit 6
env MEM=24G $IMG bash -c "
'"$PROBE"' cd $C/s03-bound; echo probe tie \${AET_PROBE_TIE:-none}; B=/repo/target/img/debug/aethelgard; t0=\$(date +%s)
\$B emit --file s03-bound.json --out $C/board > $C/emit.json 2>&1; echo emit \$? \$(( \$(date +%s)-t0 )) s
\$B check drc --board $C/board/*.kicad_pcb --spec s03-bound.json --schematic $C/board/*.kicad_sch > $C/drc.json 2>&1; echo drc \$?
\$B check erc --schematic $C/board/*.kicad_sch > $C/erc.json 2>&1; echo erc \$?
t0=\$(date +%s); \$B extract --board $C/board/*.kicad_pcb --spec s03-bound.json > $C/x.json 2> $C/x.err; echo extract \$? \$(( \$(date +%s)-t0 )) s
\$B check fill --board $C/board/sentinel-03.kicad_pcb --spec s03-bound.json --rows $C/fill.rows > $C/fill.json 2> $C/fill.err; echo fill-rows \$?
if [ -n \"$V\" ]; then t0=\$(date +%s); \$B verify --spec s03-bound.json --scenarios \$(ls scenarios/sentinel-03/*.json | sort) --fab-out $C/package > $C/verify.json 2>&1; echo verify \$? \$(( \$(date +%s)-t0 )) s; fi"
echo "end $(date -Is) load $(cut -d" " -f1-3 /proc/loadavg)"
' > $H.log 2>&1
echo EXIT $? >> $H.log
