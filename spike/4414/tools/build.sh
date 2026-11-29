#!/bin/bash
# build the CLI (dev profile, as gates' tests spawn it) in one scratch tree
set -euo pipefail
t=$1
cd ~/.cache/aet-4414/$t
export CARGO_BUILD_JOBS=6 RUST_TEST_THREADS=6 CARGO_TARGET_DIR=~/.cache/aet-4414/tg-$t
nice -n 10 cargo build --locked -p aethelgard-cli --bin aethelgard 2>&1 | tail -3
