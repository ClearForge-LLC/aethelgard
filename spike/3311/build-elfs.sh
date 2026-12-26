#!/usr/bin/env bash
# AET-WO-3311 step 0 item 4: inside the pinned image (container/IMAGE), from the checkout at /repo (main, read-only), with
# /work for output. Builds main's CLI, then generates and builds the kit's two main-built ELFs, sentinel-01-minimal and
# sentinel-02-bench, as spike/3310/build-elfs.sh did (its copy, less the ledger dump: step 0's dump is item 3's).
# Every sha256 goes to /work/SHA256SUMS.main. Bash only (RUL-12).
set -euo pipefail
cd /repo
cargo build -q --locked -p aethelgard-cli
A=$CARGO_TARGET_DIR/debug/aethelgard
for n in sentinel-01-minimal sentinel-02-bench; do
  rm -rf "/work/$n"; mkdir -p "/work/$n"
  "$A" generate --spec "examples/$n.json" --out "/work/$n/gen" > "/work/$n/generate.json"
  "$A" build --crate "/work/$n/gen/board" --out "/work/$n/$n.elf" > "/work/$n/build.json"
done
cd /work && sha256sum sentinel-01-minimal/sentinel-01-minimal.elf sentinel-02-bench/sentinel-02-bench.elf \
  /repo/examples/sentinel-01-minimal.json /repo/examples/sentinel-02-bench.json > SHA256SUMS.main
cat SHA256SUMS.main
