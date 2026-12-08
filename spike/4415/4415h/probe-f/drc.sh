#!/bin/bash
# check drc on every emitted probe-f board, against its own specification (R91 from the name), in the pinned image
cd /scratch/forge/aet-4415-probe
MEM=16G /scratch/forge/aet-4415-cache/sh/ci-img.sh bash -c '
cargo build -q --locked -p aethelgard-cli 2>&1 | tail -2; B=/repo/target/img/debug/aethelgard; H=/cache/h2-m/f
for d in $H/bd/*/; do n=$(basename $d); [ -f $d/sentinel-03.kicad_pcb ] || continue; [ -f $H/bd/$n.drc.json ] && continue
  r=$(echo $n | cut -d- -f2)
  $B check drc --board $d/sentinel-03.kicad_pcb --spec $H/s-$r.json --schematic $d/sentinel-03.kicad_sch > $H/bd/$n.drc.json 2>/dev/null; echo "$n $?"
done' > /scratch/forge/aet-4415-cache/h2-m/f/drc.log 2>&1
echo EXIT $? >> /scratch/forge/aet-4415-cache/h2-m/f/drc.log
