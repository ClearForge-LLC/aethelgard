#!/usr/bin/env bash
# AET-WO-4418 (1): the out/ files that come from verdicts rather than from a probe's own ANSWER lines, regenerated on
# the host (the tools image has no jq).
#
#   spike/4418/probe/parse.sh RUNS CAPTURES BIN    from the repository root
#
# RUNS is image.sh's OUT root (holding v5/, t1/, v1/), CAPTURES 4421's ~/.cache/aet-4421/cap (its S03 foreign runs
# at 7a510862), BIN the host CLI at the base commit (for I10's extra probe). Writes spike/4418/out/{v5,t1-sweep,v1,
# v2-captures,i10}.txt.
set -euo pipefail
runs=$1 cap=$2 bin=$3 out=spike/4418/out
jq -c '{verdict, ok, ran: [.ran[] | select(.gate == "campaign" or .gate == "attribute")], gates: [.gates[] | .gate + ":" + .verdict]}' \
  "$runs/v5/v5.json" | sed 's/^/ANSWER 4418 v5: /' > "$out/v5.txt"
for t in 20us 50us 100us 150us 200us 500us 1ms 2ms 3ms 5ms 10ms 20ms; do
  echo "ANSWER 4418 t1-sweep for=$t: verdict=$(jq -r '.verdict // .error.kind' "$runs/t1/t1-for-$t.json") identity_witnessed=$(jq -c \
    '[(.boot.i2c_witness // [])[], (.boot.spi_witness // [])[]] | map(select(.step == "identity") | {(.reference): (.observed | length > 0)}) | add' \
    "$runs/t1/t1-for-$t.json")"
done > "$out/t1-sweep.txt"
jq -c '{verdict, findings: ([.findings[] | {kind, severity}] | group_by(.kind) | map({kind: .[0].kind, severity: .[0].severity, n: length})),
  dshot: .boot.dshot, motor: [.findings[] | select(.kind | test("dshot|motor")) | .message]}' "$runs/v1/v1-foreign-5s.json" \
  | sed 's/^/ANSWER 4418 v1-foreign-5s: /' > "$out/v1.txt"
for r in s03-arm-1 s03-dshot-1 s03-reboot-1; do
  echo "ANSWER 4418 v2 $r: $(jq -c '{verdict, armed: .boot.input.witness.armed, dshot: (.boot.dshot.transfers | map({timer, first_ns,
    positions: (.positions | map({frames, last_throttle}))}))}' "$cap/$r/out.json")"
done > "$out/v2-captures.txt"
tmp=$(mktemp); trap 'rm -f "$tmp"' EXIT
for spec in examples/sentinel-01-minimal.json examples/sentinel-03.json examples/sentinel-02-bench.json \
  crates/aethelgard-cli/tests/fixtures/spi-only.json; do
  for part in BMP581 STM32H999XX NOTAPART; do
    rc=0
    jq --arg p "$part" '.mcu.part = $p' "$spec" | "$bin" validate > "$tmp" 2>&1 || rc=$?
    echo "ANSWER 4418 i10-extra $spec mcu.part=$part: exit=$rc $(jq -c '{ok, kind: .error.kind, id: .error.id}' "$tmp")"
  done
done > "$out/i10.txt"
