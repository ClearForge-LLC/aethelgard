#!/bin/bash
# AET-WO-2315 kit (from 4412's): one command in a pinned image (R4: the digests read from this worktree's
# container/IMAGE and container/ARDUPILOT-IMAGE at its base, 2d9f8337).
# - ~/bin/capped-run (MEM default 8G, swap 0, TasksMax 8192, read back inside the scope), --rm, --network none.
# - nice -n 10, one container at a time, under flock -o on the project's suite lock (WO §2).
# - Waits while the host has under 16 GiB available (Furnace's floor).
# Mounts: the worktree at /repo, ~/.cache/aet-2315 at /cache, a copy of the host's crate cache as CARGO_HOME (offline).
# Usage: img.sh tools|ardupilot 'shell command'   (CPUS=0-5 pins with taskset)
set -u
CACHE=$HOME/.cache/aet-2315
REPO=/scratch/forge/aethelgard-2315
export XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-/run/user/$(id -u)}
case $1 in
  tools) IMAGE=$(cat "$REPO/container/IMAGE");;
  ardupilot) IMAGE=$(head -1 "$REPO/container/ARDUPILOT-IMAGE");;
  *) echo "img.sh tools|ardupilot 'cmd'" >&2; exit 64;;
esac
mkdir -p "$CACHE/kit" "$CACHE/home"
exec 8>"$CACHE/kit/container.lock"; flock 8
exec 9>"$HOME/.cache/aet-architect/full-suite.lock"; flock -o 9
while [ "$(awk '/MemAvailable/{print int($2/1048576)}' /proc/meminfo)" -lt 16 ]; do
  echo "$(date -u -Is) MemAvailable under 16 GiB; waiting" >> "$CACHE/kit/caps.log"; sleep 60
done
echo "$(date -u -Is) image=$IMAGE mem=${MEM:-8G} cpus=${CPUS:-all} load=$(cut -d' ' -f1-3 /proc/loadavg) avail_gib=$(awk '/MemAvailable/{print int($2/1048576)}' /proc/meminfo) cmd: $2" >> "$CACHE/kit/caps.log"
pin=""; [ -n "${CPUS:-}" ] && pin="taskset -c $CPUS"
who=(--userns=keep-id --user "$(id -u):$(id -g)"); [ "${ROOT:-0}" = 1 ] && who=()   # ROOT=1: the image's root (the ArduPilot tree)
exec nice -n 10 ~/bin/capped-run --mem "${MEM:-8G}" --tasks 8192 -- --rm "${who[@]}" --network none \
  -v "$REPO:/repo" -v "$CACHE:/cache" --tmpfs "/run/user/$(id -u):rw,mode=0700,U" \
  -e CARGO_HOME=/cache/cargo-home -e CARGO_NET_OFFLINE=true -e CARGO_TARGET_DIR=/repo/target -e HOME=/cache/home \
  -e CARGO_BUILD_JOBS=6 -e RUST_TEST_THREADS=6 -w /repo \
  "$IMAGE" $pin bash -c "export PATH=/opt/cargo/bin:/usr/local/cargo/bin:\$PATH; $2" 2> >(tee -a "$CACHE/kit/caps.log" >&2)
