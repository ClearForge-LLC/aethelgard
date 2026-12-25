#!/bin/bash
# AET-WO-2316 step 0 item 2, the comparator's plants (in the tools image, via img.sh), before any run:
# F1 vs F1b must split at event 19,900; t1 vs t2 must be identical; t1 against a copy with its last byte XOR 1 (the low
# byte of the last event's value, `84 03 1a <ns> 66 "baro.p" 1a <u32>`, so the CBOR still decodes) must differ.
set -u
B=/repo/target/aet2316/release/tracediff P=/cache/plants
rm -rf "$P/t1x"; cp -a "$P/t1" "$P/t1x"
f=$P/t1x/trace/trace.cbor; n=$(($(stat -c %s "$f") - 1))
printf "$(printf '\\x%02x' $(( $(od -A n -t u1 -j $n -N 1 "$f") ^ 1 )))" | dd of="$f" bs=1 seek=$n conv=notrunc status=none
cmp -l "$P/t1/trace/trace.cbor" "$f"
for p in "F1 F1b" "t1 t2" "t1 t1x"; do set -- $p; echo "## tracediff $1 $2"; "$B" "$P/$1/trace" "$P/$2/trace"; done
