#!/bin/bash
# AET-WO-4421 (2), run by img.sh (TAG=4421) from the worktree root, the built tree. The acceptance:
#  - the hash list: Sentinel-03's three foreign runs with a CLI built from this tree (the built model embedded), each
#    verdict's projection (proj.py) against M2's on main; /input/sha256 is the one listed move;
#  - (a) by hand (Q1): 4417's R5 capture, guarded (Tviburi v0.1.0's tarball and 53478fa's restatements, as M5: the kit
#    reads format 2, and v0.2.0's format 3 ships its restatements as members), SKIP="timer dma", HSE 16 MHz, enforcing,
#    with the logging copy of the built model (mk-trace-built.py).
set -u
umask 022
{ cargo build --locked -p aethelgard-cli --bin aethelgard && cargo build --locked --manifest-path bridge/Cargo.toml; } > /cache/m6-build.log 2>&1 || { tail -20 /cache/m6-build.log; exit 2; }
A=/cache/target-4421/debug/aethelgard
sha256sum $A models/renode/AethelgardSTM32DMA.cs
G=/cache/gen6; rm -rf $G; mkdir -p $G
$A generate --spec examples/sentinel-03.json --out "$G/sentinel-03" > "$G/sentinel-03.json" 2>&1 || exit 3
plat=$G/sentinel-03/board/sentinel-03.foreign.repl
echo "platform $(sha256sum < "$plat" | cut -c1-64) dma_model=$(grep -c AethelgardSTM32DMA "$plat") header_pin_new=$(grep -c "$(sha256sum models/renode/AethelgardSTM32DMA.cs | cut -c1-16)" "$plat") header_pin_old=$(grep -c a530046cfa6e5c07 "$plat")"
elf=/cache/elf-ef6febf8/sentinel-03/arducopter.elf
for r in armread12:s03-arm dshot12:s03-dshot reboot12:s03-reboot; do
  name=${r#*:}-built
  bash /kit/sh/capture.sh "$name" -- simulate --spec examples/sentinel-03.json --platform "$plat" --firmware "$elf" \
    --foreign 12000ms --input "crates/aethelgard-cli/tests/fixtures/4412/${r%%:*}.json" | sed "s/^/M6 $name /"
done
python3 -I /kit/mk-trace-built.py models/renode/AethelgardSTM32DMA.cs /cache/trace-built.cs || exit 4
SKIP="timer dma" HSE=16000000 MODEL=/cache/trace-built.cs bash /kit/sh/replay-guarded.sh r5 1 guarded a-built > /cache/m6a.log 2>&1; tail -3 /cache/m6a.log
python3 -I /kit/summ.py /cache/rep/r5-1-a-built
F=/cache/rep/r5-1-a-built/trace.txt.first
echo "first items after a rise: $(wc -l < $F 2>/dev/null || echo 0); at M0AR: $(awk '$6 == $8' $F 2>/dev/null | wc -l); elsewhere: $(awk '$6 != $8' $F 2>/dev/null | wc -l)"
awk '$6 != $8' $F 2>/dev/null | sort | uniq -c | head
