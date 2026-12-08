#!/bin/bash
# one.sh <tag> <seed> [VAR=val ...]: emit one seed's board with the probe switches given
cd /scratch/forge/aet-4415-cache/h2-m/e
tag=$1 k=$2; shift 2
o=bd/$tag-$k; rm -rf $o; mkdir -p bd
env "$@" AET_DIAG=1 AET_SEED=$k systemd-run --user --scope -q -p MemoryMax=8G -p MemorySwapMax=0 --expand-environment=no -- ./aet-e emit --file s-0603.json --out $o > $o.json 2> $o.err
echo "$tag seed $k rc=$? $(grep OUTLINE $o.err | tail -1) $(grep 'DIAG block' $o.err | tail -1)" >> seeds.log
