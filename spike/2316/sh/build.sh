#!/bin/bash
# AET-WO-2316 step 0 item 2: the loop and tracediff from d62ad887 with spike/2316/loop.patch (each setup command's
# answer saved, for the read-back), built offline and --locked in the tools image. Both sha256s go to kit/binaries.txt.
# Usage: build.sh [CMD]   (CMD runs in the same container after the build, so step 0 waits for the lock once)
set -eu
REPO=/scratch/forge/aethelgard-2316-loop
SH=$(dirname "$(readlink -f "$0")")
[ "$(git -C "$REPO" rev-parse HEAD)" = d62ad8874ef989ef3f1502f6b1ed850cccd7e65e ]
git -C "$REPO" checkout -- spike/2315/loop
git -C "$REPO" apply "$SH/../loop.patch"
[ "$(git -C "$REPO" status --porcelain --untracked-files=no)" = " M spike/2315/loop/src/main.rs" ]
TAG=build "$SH/img.sh" tools 'cd spike/2315/loop && cargo build --offline --locked --release --bin loop --bin tracediff \
  --target-dir /repo/target/aet2316 2>&1 | grep -E "^(error|warning)|-->|Finished"; cd /repo/target/aet2316/release &&
  sha256sum loop tracediff | tee /cache/kit/binaries.txt'"${1:+; cd /repo; $1}"
