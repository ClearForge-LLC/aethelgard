#!/bin/bash
# AET-WO-4420 stage A's hand run (never committed): the CLI of REPO with Ready's switch set locally (every run guarded:
# full map, revision V, no level). TAG names the run. The generated sentinel-02-bench firmware, clean and with 4417's
# MODF plant (SPI1's SSM cleared), each simulated guarded for 100 ms. Run by img.sh; v0.3.0 is mounted over
# /opt/renode/tviburi for the new engine.
set -u
TAG=$1
export CARGO_TARGET_DIR=/cache/target-$TAG
H=/cache/hand/$TAG; mkdir -p "$H"
{ cargo build --locked -p aethelgard-cli --bin aethelgard && cargo build --locked --manifest-path bridge/Cargo.toml; } > "$H/build.log" 2>&1 || { tail -30 "$H/build.log"; exit 2; }
A=$CARGO_TARGET_DIR/debug/aethelgard; S=examples/sentinel-02-bench.json; G=/cache/gen/$TAG
rm -rf "$G"; $A generate --spec "$S" --out "$G" > "$H/generate.json" || exit 3
plat=$(ls "$G"/board/*.repl | grep -v foreign | head -1)
$A build --crate "$G/board" --out "$H/s02b.elf" > "$H/build-clean.json" || exit 4
grep -rliE "0x8440_?0000" "$G/board" | xargs sed -i -E 's/0x8440_?0000/0x8040_0000/gI'
$A build --crate "$G/board" --out "$H/s02b-modf.elf" > "$H/build-modf.json" || exit 5
sha256sum "$plat" "$H"/s02b.elf "$H"/s02b-modf.elf /opt/renode/tviburi/MANIFEST /opt/renode/tviburi/LEDGER.jsonl | sed "s#$H/##" > "$H/inputs.sha256"
for f in s02b s02b-modf; do
  SECONDS=0
  "$A" simulate --platform "$plat" --firmware "$H/$f.elf" --spec "$S" --for 100000000ns > "$H/$f.json" 2> "$H/$f.err"
  echo "$TAG $f rc=$? wall_s=$SECONDS"
  python3 -I -c '
import json,sys,collections
v=json.load(open(sys.argv[1]))
f=[x for x in v.get("findings",[]) if x["severity"]!="info"]
b=v.get("boot") or {}
print("  ", v.get("verdict"), v.get("error"), "tviburi:", (b.get("tviburi") or v.get("tviburi")))
print("   findings:", dict(collections.Counter(x["kind"] for x in f)))
for x in f[:4]: print("    ", x["kind"], x["message"][:240])
' "$H/$f.json"
done
