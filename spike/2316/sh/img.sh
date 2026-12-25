#!/bin/bash
# AET-WO-2316 runner, a copy of spike/2315/sh/img.sh (d62ad887) with 2316's paths (WO step 0 item 2):
# - waits for the 16 GiB floor first, then takes flock -o on the suite lock, and re-checks the floor once it holds it;
# - then logs df, and refuses with /scratch under 10 GiB free (WO §3);
# - one container: ~/bin/capped-run (8G, swap 0, TasksMax 8192, read back inside the scope), --rm, --network none, nice 10;
# - a start line and an end line (wall_s, rc) per container in caps.log, so the lock-held spend can be summed.
# Mounts: the detached d62ad887 worktree at /repo (the loop reads /repo/spike/2315/model/params.tsv), ~/.cache/aet-2316
# at /cache, this worktree's spike/2316 at /w read-only.
# Usage: img.sh tools|ardupilot 'shell command'   (CPUS=0-5 pins with taskset; TAG names the container in caps.log)
set -u
CACHE=$HOME/.cache/aet-2316
REPO=/scratch/forge/aethelgard-2316-loop
W=/scratch/forge/aethelgard-2316/spike/2316
LOG=$CACHE/kit/caps.log
export XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-/run/user/$(id -u)}
case $1 in
  tools) IMAGE=$(cat "$REPO/container/IMAGE");;
  ardupilot) IMAGE=$(head -1 "$REPO/container/ARDUPILOT-IMAGE");;
  *) echo "img.sh tools|ardupilot 'cmd'" >&2; exit 64;;
esac
avail() { awk '/MemAvailable/{print int($2/1048576)}' /proc/meminfo; }
mkdir -p "$CACHE/kit" "$CACHE/home"
exec 8>"$CACHE/kit/container.lock"; flock 8   # one of 2316's containers at a time
while :; do
  while [ "$(avail)" -lt 16 ]; do echo "$(date -u -Is) ${TAG:-} MemAvailable under 16 GiB; waiting" >> "$LOG"; sleep 60; done
  exec 9>"$HOME/.cache/aet-architect/full-suite.lock"; flock -o 9
  [ "$(avail)" -ge 16 ] && break
  exec 9>&-   # the floor fell while queued for the lock: let go, and wait again
done
free=$(df -BG --output=avail /scratch | tail -1 | tr -dc 0-9)
echo "$(date -u -Is) ${TAG:-} df /scratch avail ${free}G, cache fs avail $(df -BG --output=avail "$CACHE" | tail -1 | tr -dc 0-9)G" >> "$LOG"
[ "$free" -lt 10 ] && { echo "$(date -u -Is) ${TAG:-} STOP: /scratch under 10 GiB free" >> "$LOG"; exit 75; }
t0=$(date +%s.%N)
echo "$(date -u -Is) ${TAG:-} start image=$IMAGE mem=${MEM:-8G} cpus=${CPUS:-all} load=$(cut -d' ' -f1-3 /proc/loadavg) avail_gib=$(avail) cmd: $2" >> "$LOG"
pin=""; [ -n "${CPUS:-}" ] && pin="taskset -c $CPUS"
nice -n 10 ~/bin/capped-run --mem "${MEM:-8G}" --tasks 8192 -- --rm --userns=keep-id --user "$(id -u):$(id -g)" --network none \
  -v "$REPO:/repo" -v "$CACHE:/cache" -v "$W:/w:ro" --tmpfs "/run/user/$(id -u):rw,mode=0700,U" \
  -e CARGO_HOME=/cache/cargo-home -e CARGO_NET_OFFLINE=true -e CARGO_TARGET_DIR=/repo/target -e HOME=/cache/home \
  -e CARGO_BUILD_JOBS=6 -e RUST_TEST_THREADS=6 -w /repo \
  "$IMAGE" $pin bash -c "export PATH=/opt/cargo/bin:/usr/local/cargo/bin:\$PATH; $2" 2> >(tee -a "$LOG" >&2)
rc=$?
echo "$(date -u -Is) ${TAG:-} end rc=$rc wall_s=$(awk -v a="$t0" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') load=$(cut -d' ' -f1-3 /proc/loadavg)" >> "$LOG"
exit $rc
