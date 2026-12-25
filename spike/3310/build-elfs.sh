#!/usr/bin/env bash
# AET-WO-3310 (1): inside the pinned image (container/IMAGE), from the checkout at /repo (main), with /work for output.
# Builds main's CLI; generates and builds the two ELFs the bench rows name (sentinel-02-bench, 3304's; the reference
# sentinel-01-minimal, 4230's ledger rows); dumps main's reference bench rows with ledger_tier1's own AET_LEDGER_DUMP.
# Every sha256 is printed to /work/SHA256SUMS.main. Bash only (RUL-12).
set -euo pipefail
cd /repo
cargo build -q --locked -p aethelgard-cli
A=$CARGO_TARGET_DIR/debug/aethelgard
for n in sentinel-02-bench sentinel-01-minimal; do
  rm -rf "/work/$n"; mkdir -p "/work/$n"
  "$A" generate --spec "examples/$n.json" --out "/work/$n/gen" > "/work/$n/generate.json"
  "$A" build --crate "/work/$n/gen/board" --out "/work/$n/$n.elf" > "/work/$n/build.json"
done
mkdir -p /work/rows
AET_LEDGER_DUMP=/work/rows cargo test -q --locked -p aethelgard-cli --test ledger_tier1 the_reference_s_bench_rows_are_pinned
cd /work && sha256sum sentinel-02-bench/sentinel-02-bench.elf sentinel-01-minimal/sentinel-01-minimal.elf \
  rows/bench-rows-reference.md /repo/examples/sentinel-02-bench.json /repo/examples/sentinel-01-minimal.json > SHA256SUMS.main
cat SHA256SUMS.main
