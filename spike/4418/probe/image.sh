#!/usr/bin/env bash
# AET-WO-4418 (1): the reproductions that need a tool, inside the pinned tools image (container/IMAGE), from /repo.
#
#   spike/4418/probe/image.sh build          the CLI, network on (CARGO_HOME and CARGO_TARGET_DIR from the caller)
#   spike/4418/probe/image.sh v5 OUT         V5 (and T1's timings): verify on sentinel-02-bench, no --scenarios
#   spike/4418/probe/image.sh t1 OUT         T1: our own generated firmware for sentinel-02-bench booted for 100 ms; each
#                                            device step's observed_ns (the twin's time of the witnessed access)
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
  build) cargo build --locked -p aethelgard-cli && cargo build --manifest-path bridge/Cargo.toml --locked ;;
  v5) run v5 "$2" verify --spec examples/sentinel-02-bench.json ;;
  t1)
    rm -rf "$2/t1-gen"
    run t1-generate "$2" generate --spec examples/sentinel-02-bench.json --out "$2/t1-gen"
    run t1-build "$2" build --crate "$2/t1-gen/board" --out "$2/t1.elf"
    run t1-simulate "$2" simulate --spec examples/sentinel-02-bench.json --platform "$2/t1-gen/board/sentinel-02-bench.repl" \
      --firmware "$2/t1.elf" --for 100ms ;;
  t1-sweep)
    # The identity witnesses' first appearance, bracketed by the window: a step witnessed in a run of --for T
    # happened before T (the logs carry no stamps into the verdict).
    for t in ${T1_TIMES:-200us 500us 1ms 2ms 3ms 5ms 10ms 20ms}; do
      run "t1-for-$t" "$2" simulate --spec examples/sentinel-02-bench.json --platform "$2/t1-gen/board/sentinel-02-bench.repl" \
        --firmware "$2/t1.elf" --for "$t" > /dev/null
      true
    done ;;
  v1)
    # V1, live: Sentinel-03's own ArduPilot (with its defaults.parm, DShot600 from MOT_PWM_TYPE) in a foreign window
    # that ends before its first DShot frame (about 5.3 s in 4421's captures): the timer declared DShot is fed nothing.
    # OUT holds s03-arducopter.elf.
    rm -rf "$2/v1-gen"
    run v1-generate "$2" generate --spec examples/sentinel-03.json --out "$2/v1-gen"
    run v1-foreign-5s "$2" simulate --spec examples/sentinel-03.json --platform "$2/v1-gen/board/sentinel-03.foreign.repl" \
      --firmware "$2/s03-arducopter.elf" --foreign 5000ms ;;
  e1)
    for s in control retyped conflict; do
      run "e1-$s" "$2" check erc --schematic "$2/e1-$s.kicad_sch"
    done ;;
  *) echo "usage: image.sh build | v5 OUT | t1 OUT | e1 OUT" >&2; exit 2 ;;
esac
