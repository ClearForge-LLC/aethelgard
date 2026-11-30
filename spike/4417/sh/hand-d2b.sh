#!/bin/bash
# AET-WO-4417d2b's hand run (Q3, ruled 2026-11-30T11:37Z), run by img.sh with REPO=/scratch/forge/aethelgard-4417-hand:
# d2b's CLI with Ready's switch set locally (every run guarded: full map, revision V, no level), never committed.
# 1. the generated sentinel-02-bench firmware, guarded; 2. the same with SPI1's SSM cleared (modf.sh's plant), guarded;
# 3. that MODF firmware on the stock CLI in /cache/target (d2a's head, BootPlan.tviburi None).
set -u
export CARGO_TARGET_DIR=/cache/target-hand
{ cargo build --locked -p aethelgard-cli --bin aethelgard && cargo build --locked --manifest-path bridge/Cargo.toml; } > /cache/hand/build.log 2>&1 || { tail -30 /cache/hand/build.log; exit 2; }
A=/cache/target-hand/debug/aethelgard; S=examples/sentinel-02-bench.json; G=/cache/gen/hand-s02b
rm -rf "$G"; $A generate --spec "$S" --out "$G" > /cache/hand/generate.json || exit 3
plat=$(ls "$G"/board/*.repl | grep -v foreign | head -1)
$A build --crate "$G/board" --out /cache/hand/s02b.elf > /cache/hand/build-clean.json || exit 4
grep -rliE "0x8440_?0000" "$G/board" | xargs sed -i -E 's/0x8440_?0000/0x8040_0000/gI'
$A build --crate "$G/board" --out /cache/hand/s02b-modf.elf > /cache/hand/build-modf.json || exit 5
sha256sum "$plat" /cache/hand/s02b.elf /cache/hand/s02b-modf.elf /opt/renode/tviburi/MANIFEST /opt/renode/tviburi/LEDGER.jsonl > /cache/hand/inputs.sha256
run() { # name cli firmware
  SECONDS=0
  "$2" simulate --platform "$plat" --firmware "$3" --spec "$S" --for 100000000ns > /cache/hand/$1.json 2> /cache/hand/$1.err
  echo "$1 rc=$? wall_s=$SECONDS"
}
run guarded-clean "$A" /cache/hand/s02b.elf
run guarded-modf "$A" /cache/hand/s02b-modf.elf
run stock-modf /cache/target/debug/aethelgard /cache/hand/s02b-modf.elf
for n in guarded-clean guarded-modf stock-modf; do
  python3 -I -c '
import json,sys,collections
v=json.load(open(sys.argv[1]))
f=[x for x in v.get("findings",[]) if x["severity"]!="info"]
print(sys.argv[2], v.get("verdict"), v.get("error"), "tviburi:", v.get("tviburi"), "memory:", v.get("memory"))
print("  findings:", dict(collections.Counter(x["kind"] for x in f)))
for x in f[:3]: print("   ", x["kind"], x["message"][:220])
' /cache/hand/$n.json $n
done
