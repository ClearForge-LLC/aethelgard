#!/bin/bash
# AET-WO-4417 kit (from 4412's): one command inside the pinned tools image under ~/bin/capped-run (MEM default 8G, swap 0,
# TasksMax 8192, read back in the scope), --rm, --network none unless NET=1, one container at a time (flock), nice -n 10.
# Mounts: REPO (default this worktree) at /repo, ~/.cache/aet-4417 at /cache (the CLI's target in /cache/target, so the
# host's target/ is never shared), the spike read-only at /spike.
# Usage: img.sh 'shell command'
set -u
CACHE=$HOME/.cache/aet-4417
REPO=${REPO:-$HOME/aethelgard-4417}
SPIKE=$HOME/aethelgard-4417/spike/4417
IMAGE=$(cat "$REPO/container/IMAGE")
export XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-/run/user/$(id -u)}
exec 9>"$CACHE/kit/container.lock"; flock 9
echo "$(date -u -Is) image=$IMAGE mem=${MEM:-8G} repo=$REPO cmd: $1" >> "$CACHE/kit/caps.log"
exec nice -n 10 ~/bin/capped-run --mem "${MEM:-8G}" --tasks 8192 -- --rm --userns=keep-id --user "$(id -u):$(id -g)" \
  $( [ "${NET:-0}" = 1 ] || echo --network none ) \
  -v "$REPO:/repo" -v "$CACHE:/cache" -v "$SPIKE:/spike:ro" --tmpfs "/run/user/$(id -u):rw,mode=0700,U" \
  -e CARGO_HOME=/cache/cargo-home -e CARGO_TARGET_DIR=/cache/target -e HOME=/cache/home -e CARGO_BUILD_JOBS=6 -e RUST_TEST_THREADS=6 -w /repo \
  "$IMAGE" bash -c "export PATH=/usr/local/cargo/bin:\$PATH; mkdir -p /cache/home; $1"
