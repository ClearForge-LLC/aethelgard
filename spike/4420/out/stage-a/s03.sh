#!/bin/bash
# AET-WO-4420 stage A: S03's DShot foreign run (4417's s03-dshot: 12 s, dshot12 input) by REPO's hand CLI (switch: the S03
# subset (a′), VBAT 1.581818). Never committed. Usage: s03.sh TAG
set -u
TAG=$1
export CARGO_TARGET_DIR=/cache/target-$TAG
H=/cache/hand/$TAG; mkdir -p "$H"
cargo build --locked -q -p aethelgard-cli --bin aethelgard > "$H/build-s03.log" 2>&1 || { tail -30 "$H/build-s03.log"; exit 2; }
A=$CARGO_TARGET_DIR/debug/aethelgard; S=examples/sentinel-03.json; G=/cache/gen/$TAG-s03
rm -rf "$G"; $A generate --spec "$S" --out "$G" > "$H/generate-s03.json" || exit 3
plat=$G/board/sentinel-03.foreign.repl
sha256sum "$plat" /cache/elf/s03-arducopter.elf /opt/renode/tviburi/MANIFEST | sed "s#/cache/##" > "$H/inputs-s03.sha256"
SECONDS=0
"$A" simulate --spec "$S" --platform "$plat" --firmware /cache/elf/s03-arducopter.elf --foreign 12000ms \
  --input crates/aethelgard-cli/tests/fixtures/4412/dshot12.json > "$H/s03-dshot.json" 2> "$H/s03-dshot.err"
echo "$TAG s03-dshot rc=$? wall_s=$SECONDS"
python3 -I -c '
import json,sys,collections
v=json.load(open(sys.argv[1]))
b=v.get("boot") or {}
t=(b.get("dshot") or {}).get("transfers") or []
print("  ", v.get("verdict"), "tviburi:", (v.get("tviburi") or {}).get("release"), "error:", v.get("error"))
print("   dshot:", [(x["timer"], x["count"], x["first_ns"], [p["frames"] for p in x["positions"]]) for x in t])
f=[x for x in v.get("findings",[]) if x["severity"]!="info"]
print("   findings:", dict(collections.Counter(x["kind"] for x in f)))
for x in f[:3]: print("    ", x["kind"], x["message"][:240])
' "$H/s03-dshot.json"
