#!/bin/bash
# h2b's Sentinel-03 seed table: each seed emitted alone (AET_SEED, scratch tree aet-4415-probe2) on probe f's
# specification at a 130 mm bound, judged by `check drc` against the same at Sentinel-03's 100 x 100; then
# `extract` on seed 0, the one `emit` returns at the real bound.
REPO=/scratch/forge/aet-4415-probe2 MEM=16G /scratch/forge/aet-4415-cache/sh/ci-img.sh bash -c '
cargo build -q --locked -p aethelgard-cli 2>&1 | tail -3; B=/repo/target/img/debug/aethelgard; H=/cache/h2b
for k in 0 1 2 3 4 5 6 7 8; do o=$H/bd/s$k; rm -rf $o; mkdir -p $H/bd
  AET_SEED=$k $B emit --file $H/s03-0603.json --out $o > $o.emit.json 2>&1; e=$?
  p=$(ls $o/*.kicad_pcb 2>/dev/null); d=-
  if [ -n "$p" ]; then $B check drc --board $p --spec $H/s03-b100.json --schematic $(ls $o/*.kicad_sch) > $o.drc.json 2>/dev/null; d=$?; fi
  echo "seed $k emit $e drc $d $(grep -A2 "(gr_rect" $p 2>/dev/null | tail -2 | tr -d "\n\t")"
done
$B extract --board $H/bd/s0/sentinel-03.kicad_pcb --spec $H/s03-b100.json > $H/bd/s0.x.json 2> $H/bd/s0.x.err; echo "extract s0 $?"' > /scratch/forge/aet-4415-cache/h2b/seeds.log 2>&1
echo EXIT $? >> /scratch/forge/aet-4415-cache/h2b/seeds.log
