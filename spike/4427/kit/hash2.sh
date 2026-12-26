#!/bin/bash
# AET-WO-4427 (1): every example emitted and check drc'd by the probe build twice, with no env (inertness: must be
# main's bytes) and with AET_PROBE_ANCHOR=1 ((c)'s reach); every output file hashed. Inside the image.
set -u
cd /repo; unset TMPDIR; B=/repo/target/img/debug/aethelgard
echo "start $(date -u +%FT%TZ) load $(cut -d' ' -f1-3 /proc/loadavg) bin $(sha256sum $B | cut -c1-16)"
for mode in none anchor; do
  O=/kit/4427/h-$mode; rm -rf $O; mkdir -p $O
  for s in examples/*.json; do
    n=$(basename $s .json); t0=$(date +%s)
    if [ $mode = anchor ]; then env AET_PROBE_ANCHOR=1 $B emit --file $s --out $O/$n > $O/$n.emit.json 2>&1; else $B emit --file $s --out $O/$n > $O/$n.emit.json 2>&1; fi
    e=$?; echo "$mode $n emit $e $(( $(date +%s)-t0 )) s"
    p=$(ls $O/$n/*.kicad_pcb 2>/dev/null) || continue
    $B check drc --board $p --spec $s --schematic $(ls $O/$n/*.kicad_sch) > $O/$n.drc.json 2>&1; echo "$mode $n drc $?"
  done
  (cd $O && find . -type f -path "./*/*" -print | sort | xargs sha256sum > $O/hashes.txt)
done
diff /kit/4427/h-none/hashes.txt /kit/4427/h-anchor/hashes.txt > /kit/4427/h-diff.txt; echo "diff lines $(grep -c '^[<>]' /kit/4427/h-diff.txt)"
echo "end $(date -u +%FT%TZ) load $(cut -d' ' -f1-3 /proc/loadavg)"
