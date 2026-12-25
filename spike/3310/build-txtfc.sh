#!/usr/bin/env bash
# AET-WO-3310 F19 (ruled 2026-12-24T21:30Z): inside the pinned image (container/IMAGE), from this branch's checkout at
# /repo, with /work for output. Builds this branch's CLI, then generates and builds examples/sentinel-02-bench.json
# into /work/txtfc/sentinel-02-bench-txtfc.elf, the TXTF fix's ELF. It is the same spec as build-elfs.sh's
# sentinel-02-bench (main's, never run), so the two generated trees differ by the fix alone. Bash only (RUL-12).
set -euo pipefail
cd /repo
cargo build -q --locked -p aethelgard-cli
A=$CARGO_TARGET_DIR/debug/aethelgard
rm -rf /work/txtfc; mkdir -p /work/txtfc
"$A" generate --spec examples/sentinel-02-bench.json --out /work/txtfc/gen > /work/txtfc/generate.json
"$A" build --crate /work/txtfc/gen/board --out /work/txtfc/sentinel-02-bench-txtfc.elf > /work/txtfc/build.json
cd /work && sha256sum txtfc/sentinel-02-bench-txtfc.elf sentinel-02-bench/sentinel-02-bench.elf \
  /repo/examples/sentinel-02-bench.json > txtfc/SHA256SUMS
cat txtfc/SHA256SUMS
