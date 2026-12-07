#!/bin/bash
# check drc on every emitted probe-e board (rc 0 emits only), in the pinned image
cd /scratch/forge/aet-4415-probe
MEM=16G /scratch/forge/aet-4415-cache/sh/ci-img.sh bash -c '
cargo build -q --locked -p aethelgard-cli 2>&1 | tail -2; B=/repo/target/img/debug/aethelgard; H=/cache/h2-m/e
for d in $H/bd/*/; do n=$(basename $d); [ -f $d/sentinel-03.kicad_pcb ] || continue; [ -f $H/bd/$n.drc.json ] && continue
  $B check drc --board $d/sentinel-03.kicad_pcb --spec $H/s-0603.json --schematic $d/sentinel-03.kicad_sch > $H/bd/$n.drc.json 2>/dev/null; echo "$n $?"
done' > /scratch/forge/aet-4415-cache/h2-m/e/drc.log 2>&1
echo EXIT $? >> /scratch/forge/aet-4415-cache/h2-m/e/drc.log
