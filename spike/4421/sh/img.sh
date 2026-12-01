#!/bin/bash
# AET-WO-4421 kit (4417's img.sh, its own cache): one command inside the pinned tools image under ~/bin/capped-run
# (MEM default 8G, swap 0, TasksMax 8192, read back in the scope), --rm, --network none, one container at a time
# (flock), nice -n 10. Mounts REPO (default the 4421 worktree) at /repo, ~/.cache/aet-4421 at /cache, the kit at /kit
# read-only. CARGO_TARGET_DIR is /cache/target-$TAG (TAG required): never a shared target.
# Usage: TAG=x img.sh 'shell command'
set -u
: "${TAG:?TAG is required (the per-tag target)}"
CACHE=$HOME/.cache/aet-4421
REPO=${REPO:-/scratch/forge/aethelgard-4421}
IMAGE=$(cat "$REPO/container/IMAGE")
export XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-/run/user/$(id -u)}
exec 9>"$CACHE/kit/container.lock"; flock 9
echo "$(date -u -Is) tag=$TAG image=$IMAGE mem=${MEM:-8G} repo=$REPO cmd: $1" >> "$CACHE/kit/caps.log"
exec nice -n 10 ~/bin/capped-run --mem "${MEM:-8G}" --tasks 8192 -- --rm --userns=keep-id --user "$(id -u):$(id -g)" \
  --network none -v "$REPO:/repo" -v "$CACHE:/cache" -v "$CACHE/kit:/kit:ro" --tmpfs "/run/user/$(id -u):rw,mode=0700,U" \
  -e CARGO_HOME=/cache/cargo-home -e CARGO_TARGET_DIR=/cache/target-$TAG -e HOME=/cache/home -e CARGO_BUILD_JOBS=6 -e RUST_TEST_THREADS=6 -w /repo \
  "$IMAGE" bash -c "export PATH=/usr/local/cargo/bin:\$PATH; mkdir -p /cache/home; $1"
