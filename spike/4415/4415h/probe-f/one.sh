#!/bin/bash
# one.sh <tag> <r91:0603|0402> <seed> [VAR=val ...]: emit one seed's board on probe e's layout (band 22, turn 270) with the probe switches given
cd /scratch/forge/aet-4415-cache/h2-m/f
tag=$1 r=$2 k=$3; shift 3
o=bd/$tag-$r-$k; rm -rf $o; mkdir -p bd
env AET_BAND=22 AET_TURN=270 "$@" AET_DIAG=1 AET_SEED=$k systemd-run --user --scope -q -p MemoryMax=8G -p MemorySwapMax=0 --expand-environment=no -- ./aet-f emit --file s-$r.json --out $o > $o.json 2> $o.err
echo "$tag-$r seed $k rc=$? $(grep OUTLINE $o.err | tail -1)" >> seeds.log
