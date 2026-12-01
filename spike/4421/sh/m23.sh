#!/bin/bash
# AET-WO-4421 (1) M2 + M3, run by img.sh (TAG=4421) from the worktree root, main's tree.
# M3: every example's and CI fixture spec's emitted platforms, grepped for the DMA model.
# M2: Sentinel-03's three foreign runs (ci/foreign-judge.sh s03-*), twice each, each captured for M4's replays.
set -u
umask 022
{ cargo build --locked -p aethelgard-cli --bin aethelgard && cargo build --locked --manifest-path bridge/Cargo.toml; } > /cache/m23-build.log 2>&1 || { tail -20 /cache/m23-build.log; exit 2; }
A=/cache/target-4421/debug/aethelgard
sha256sum $A > /cache/m23-cli.sha256
G=/cache/gen; rm -rf $G; mkdir -p $G
for s in examples/*.json crates/aethelgard-cli/tests/fixtures/sentinel-02-own.json crates/aethelgard-cli/tests/fixtures/four-port.json crates/aethelgard-cli/tests/fixtures/serial-dshot-9600.json; do
  n=$(basename "$s" .json); $A generate --spec "$s" --out "$G/$n" > "$G/$n.json" 2>&1; rc=$?
  for p in $(find "$G/$n" -name '*.repl' | sort); do
    echo "M3 $n rc=$rc ${p#$G/} dma_model=$(grep -c 'AethelgardSTM32DMA' "$p") header_pin=$(grep -c 'a530046cfa6e5c07' "$p")"
  done
  [ -d "$G/$n" ] || echo "M3 $n rc=$rc (no tree)"
done
plat=$G/sentinel-03/board/sentinel-03.foreign.repl
elf=/cache/elf-ef6febf8/sentinel-03/arducopter.elf
for k in 1 2; do
  for r in armread12:s03-arm dshot12:s03-dshot reboot12:s03-reboot; do
    name=${r#*:}-$k
    bash /kit/sh/capture.sh "$name" -- simulate --spec examples/sentinel-03.json --platform "$plat" --firmware "$elf" \
      --foreign 12000ms --input "crates/aethelgard-cli/tests/fixtures/4412/${r%%:*}.json" | sed "s/^/M2 $name /"
  done
done
