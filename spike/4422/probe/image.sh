#!/usr/bin/env bash
# AET-WO-4422 (1): measurements inside the pinned tools image (container/IMAGE), from /repo; scratch at /w.
#
#   image.sh build              the CLI (CARGO_HOME, CARGO_TARGET_DIR from the caller)
#   image.sh gen NAME SPEC      generate NAME's board, build its firmware ELF, boot it 100 ms
#   image.sh sweep NAME SPEC    boot NAME's ELF for each window in T_TIMES; one line per window: each device step's status
#
# Each run prints one `ANSWER 4422 <id>: ...` line; its stdout is kept in /w/out/<id>.json.
set -euo pipefail
bin=$CARGO_TARGET_DIR/debug/aethelgard
out=/w/out
mkdir -p "$out"
run() {
  local id=$1; shift
  local rc=0 t0
  t0=$(date +%s)
  "$bin" "$@" > "$out/$id.json" 2> "$out/$id.err" || rc=$?
  echo "ANSWER 4422 $id: exit=$rc wall=$(( $(date +%s) - t0 ))s"
}
steps() {
  python3 -I - "$1" <<'EOF'
import json, sys
try:
    d = json.loads(open(sys.argv[1]).read())
except Exception as e:
    print("unreadable", e); sys.exit()
b = d.get("boot", {})
seen = {}
for bus in ("i2c", "spi"):
    for s in b.get(bus, []) or []:
        seen.setdefault(s.get("reference"), []).append(f'{s.get("step")}:{s.get("status")}')
print("verdict=%s %s" % (d.get("verdict"), json.dumps(seen, sort_keys=True)))
EOF
}
case $1 in
  build) cargo build --locked -p aethelgard-cli && cargo build --manifest-path bridge/Cargo.toml --locked ;;
  gen)
    name=$2 spec=$3
    rm -rf "/w/gen/$name" "/w/gen/$name.elf"; mkdir -p /w/gen
    run "$name-generate" generate --spec "$spec" --out "/w/gen/$name"
    run "$name-build" build --crate "/w/gen/$name/board" --out "/w/gen/$name.elf"
    repl=$(ls /w/gen/$name/board/*.repl | grep -v foreign | head -1)
    run "$name-boot" simulate --spec "$spec" --platform "$repl" --firmware "/w/gen/$name.elf" --for 100ms
    echo "ANSWER 4422 $name-boot steps: $(steps "$out/$name-boot.json")" ;;
  sweep)
    name=$2 spec=$3
    repl=$(ls /w/gen/$name/board/*.repl | grep -v foreign | head -1)
    for t in ${T_TIMES:-20us 50us 1ms 2ms 3ms}; do
      run "$name-for-$t" simulate --spec "$spec" --platform "$repl" --firmware "/w/gen/$name.elf" --for "$t" > /dev/null
      echo "ANSWER 4422 $name for=$t: $(steps "$out/$name-for-$t.json")"
    done ;;
esac
