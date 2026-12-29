#!/usr/bin/env bash
# AET-WO-4432 `final`, as AET-WO-4430 F10's: every shipped spec emitted (exit code, error kind, board hash, notes, to be
# compared with main's on the host), and Sentinel-03 judged as CI's s03 job judges it: check fill --expect with a3's rows
# compared byte for byte, check drc, and extract (its windows judged on the host by ci/s03-expect.py).
set -uo pipefail
[ -e /run/.containerenv ] || { echo "final.sh: not in a container; refusing" >&2; exit 2; }
o=/w/final; rm -rf $o; mkdir -p $o
cd /repo; export CARGO_HOME=/ch CARGO_TARGET_DIR=/t CARGO_BUILD_JOBS=6
echo "== build $(date -u +%H:%M:%SZ) $(git rev-parse --short HEAD 2>/dev/null)"; cargo build -q --locked -p aethelgard-cli || exit 1
a=/t/debug/aethelgard
for f in examples/*.json crates/aethelgard-cli/tests/fixtures/sentinel-01-bench.json; do
  n=$(basename $f .json); $a emit --file $f --out $o/$n > $o/$n.json 2> $o/$n.err; echo "emit $n $?" | tee -a $o/rc.txt
done
b=$o/sentinel-03/sentinel-03.kicad_pcb; s=examples/sentinel-03.json
echo "== fill $(date -u +%H:%M:%SZ)"
$a check fill --board $b --spec $s --expect ci/expect/s03-bound-fill.tsv --rows $o/rows.tsv > $o/fill.json; echo "fill-expect $?" | tee -a $o/rc.txt
sed -n "s/^a3\t//p" ci/expect/s03-bound-fill.tsv > $o/a3.tsv; cmp $o/a3.tsv $o/rows.tsv; echo "a3-cmp $?" | tee -a $o/rc.txt
echo "== drc $(date -u +%H:%M:%SZ)"; $a check drc --board $b > $o/drc.json; echo "drc $?" | tee -a $o/rc.txt
echo "== extract $(date -u +%H:%M:%SZ)"; $a extract --board $b --spec $s > $o/extract.json; echo "extract $?" | tee -a $o/rc.txt
echo "== end $(date -u +%H:%M:%SZ)"
