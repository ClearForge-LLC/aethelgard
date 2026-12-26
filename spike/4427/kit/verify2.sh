#!/bin/bash
# AET-WO-4427 (1): verify --fab-out for (c) and (a), side by side in one container, with the probe build in
# target/img/debug (b92c36a5) so the bridge is beside it. Usage: verify2.sh "<stitch points>"
set -u
cd /repo; unset TMPDIR; B=/repo/target/img/debug/aethelgard
echo "start $(date -u +%FT%TZ) load $(cut -d' ' -f1-3 /proc/loadavg) bin $(sha256sum $B | cut -c1-16)"
V=$(awk '/VERIFY_S03: >-/{f=1;next} f&&!/^        /{exit} f' .github/workflows/ci.yml | tr -s ' \n' ' ' | sed "s#target/debug/aethelgard#$B#")
for t in c1 aw; do
  C=/kit/4427/s-$t; rm -rf $C/package
  if [ $t = c1 ]; then E="AET_PROBE_ANCHOR=1"; else E="AET_PROBE_STITCH=$1"; fi
  ( t0=$(date +%s); env "$E" $V --fab-out $C/package > $C/fab.json 2> $C/fab.err; echo "$t verify $? $(( $(date +%s)-t0 )) s" ) &
done
wait
echo "end $(date -u +%FT%TZ) load $(cut -d' ' -f1-3 /proc/loadavg)"
