#!/usr/bin/env bash
# AET-WO-4418 (1): the reproductions that need a tool, inside the pinned tools image (container/IMAGE), from /repo.
#
#   spike/4418/probe/image.sh build          the CLI, network on (CARGO_HOME and CARGO_TARGET_DIR from the caller)
#   spike/4418/probe/image.sh v5 OUT         V5 (and T1's timings): verify on sentinel-02-bench, no --scenarios
#   spike/4418/probe/image.sh e1 OUT         E1: check erc on the emitted schematic and on its two mutations (e1.py)
#
# Each run prints one `ANSWER 4418 <id>: exit=<n> ...` line; its stdout is kept in OUT/<id>.json.
set -euo pipefail
bin=$CARGO_TARGET_DIR/debug/aethelgard
run() {
  local id=$1 out=$2; shift 2
  local rc=0 t0
  t0=$(date +%s)
  "$bin" "$@" > "$out/$id.json" 2> "$out/$id.err" || rc=$?
  echo "ANSWER 4418 $id: exit=$rc wall=$(( $(date +%s) - t0 ))s $(head -c 400 "$out/$id.json" | tr '\n' ' ')"
}
case $1 in
  build) cargo build --locked -p aethelgard-cli ;;
  v5) run v5 "$2" verify --spec examples/sentinel-02-bench.json ;;
  e1)
    for s in control retyped conflict; do
      run "e1-$s" "$2" check erc --schematic "$2/e1-$s.kicad_sch"
    done ;;
  *) echo "usage: image.sh build | v5 OUT | e1 OUT" >&2; exit 2 ;;
esac
