#!/bin/bash
# AET-WO-4417 (1), the scar: the generated sentinel-02-bench firmware with SPI1's software slave management off
# (CFG2.SSM cleared: MASTER | AFCNTR only), the first scar's shape (northstar §2, AET-WO-3302). Generates the board crate,
# plants the one word, builds it, and captures `simulate` on it (stock) for replay.sh. Run by img.sh.
set -u
A=/cache/target/debug/aethelgard; S=examples/sentinel-02-bench.json; G=/cache/gen/s02b
rm -rf "$G"; $A generate --spec "$S" --out "$G" > /cache/gen/s02b.generate.json || exit 3
want=$(printf '0x%08X' $(( (1 << 22) | (1 << 26) | (1 << 31) )))
grep -rniE "0x8440_?0000" "$G" | head -5 > /cache/gen/s02b.modf-sites.txt
cat /cache/gen/s02b.modf-sites.txt
n=$(grep -rliE "0x8440_?0000" "$G/board" | wc -l)
[ "$n" -ge 1 ] || { echo "modf: no CFG2 word $want in the generated crate" >&2; exit 4; }
grep -rliE "0x8440_?0000" "$G/board" | xargs sed -i -E 's/0x8440_?0000/0x8040_0000/gI'
grep -rniE "0x8040_?0000" "$G/board" | head -3
boot=$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1])).get("boot_time",""))' /cache/gen/s02b.generate.json)
$A build --crate "$G/board" --out /cache/gen/s02b-modf.elf > /cache/gen/s02b-modf.build.json || { cat /cache/gen/s02b-modf.build.json; exit 5; }
plat=$(ls "$G"/board/*.repl | grep -v foreign | head -1)
bash /spike/sh/capture.sh modf -- simulate --platform "$plat" --firmware /cache/gen/s02b-modf.elf --spec "$S" --for "${FOR:-100000000ns}"
python3 -I -c 'import json,sys; v=json.load(open(sys.argv[1])); print(v.get("verdict"), v.get("error"), [f["kind"] for f in v.get("findings",[]) if f["severity"]!="info"])' /cache/cap/modf/out.json
