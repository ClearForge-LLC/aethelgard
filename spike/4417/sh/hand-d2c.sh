#!/bin/bash
# AET-WO-4417d2c's hand run, run by img.sh with REPO=/scratch/forge/aethelgard-4417-hand (d2c's head plus the local switch:
# every run guarded, full map, revision V, no level; never committed). One scenario on sentinel-02-bench, no override, through
# `campaign`, then `replay` of its run (check_archived): guarded, by the hand CLI. Stock campaigns are d2c's against-fab sweep.
set -u
export CARGO_TARGET_DIR=/cache/target-hand
cargo build --locked -q -p aethelgard-cli --bin aethelgard > /cache/hand/build-d2c.log 2>&1 || { tail -30 /cache/hand/build-d2c.log; exit 2; }
mkdir -p spike/4417/hand
printf '{"schema_version":1,"name":"guarded-nominal","base":"../../../examples/sentinel-02-bench.json","expect":"pass","expect_findings":[],"overrides":[]}\n' > spike/4417/hand/nominal.json
for who in guarded:/cache/target-hand/debug/aethelgard; do
  n=${who%%:*}; A=${who#*:}; out=/cache/hand/camp-$n; rm -rf "$out"; mkdir -p "$out"
  "$A" campaign --scenarios spike/4417/hand/nominal.json --firmware /cache/hand/s02b.elf --archive "$out/runs" > "$out/campaign.jsonl" 2> "$out/campaign.err"
  echo "$n campaign rc=$?"; tail -1 "$out/campaign.jsonl" | head -c 400; echo
  run=$(ls -d "$out"/runs/*/ | head -1)
  "$A" replay --archive "$run" > "$out/replay.json" 2> "$out/replay.err"; echo "$n replay rc=$?"
  python3 -I -c 'import json,sys; v=json.load(open(sys.argv[1])); print("  ", {k: v[k] for k in v if k in ("ok","verdict","check","matched","tools","state_sequence_hash","error")})' "$out/replay.json"
done
