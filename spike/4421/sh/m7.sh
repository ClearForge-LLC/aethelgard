#!/bin/bash
# AET-WO-4421 (2): is s03-arm's moved projection (one run of the reduction's build) noise? s03-arm N times with a CLI
# built from REPO (main 7a510862's detached checkout, or the branch), on the platform PLAT, captured as NAME-k.
# Run by img.sh with REPO and TAG set. Usage: m7.sh NAME PLAT N
set -u
umask 022
name=$1; plat=$2; n=$3
{ cargo build --locked -p aethelgard-cli --bin aethelgard && cargo build --locked --manifest-path bridge/Cargo.toml; } > /cache/$name-build.log 2>&1 || { tail -20 /cache/$name-build.log; exit 2; }
BIN=$CARGO_TARGET_DIR/debug/aethelgard; sha256sum $BIN models/renode/AethelgardSTM32DMA.cs
elf=/cache/elf-ef6febf8/sentinel-03/arducopter.elf
for k in $(seq 1 "$n"); do
  BIN=$BIN bash /kit/sh/capture.sh "$name-$k" -- simulate --spec examples/sentinel-03.json --platform "$plat" --firmware "$elf" \
    --foreign 12000ms --input crates/aethelgard-cli/tests/fixtures/4412/armread12.json | sed "s/^/M7 $name-$k /"
done
