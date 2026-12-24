#!/bin/bash
# AET-WO-4420 stage A: the two hand runs, one container at a time. Never committed.
set -u
K=$HOME/.cache/aet-4420/kit
for r in base 030; do
  M=""; [ $r = 030 ] && M="$HOME/.cache/aet-4420/tvi-030:/opt/renode/tviburi:ro"
  echo "== hand-$r start $(date -u +%H:%M:%SZ) load $(cut -d' ' -f1-3 /proc/loadavg) MemAvailable $(awk '/MemAvailable/{print int($2/1048576)}' /proc/meminfo) GiB"
  if [ ! -e $HOME/.cache/aet-4420/cargo-home/.fetched ]; then
    NET=1 REPO=/scratch/forge/aethelgard-4420-hand-$r $K/img.sh 'cargo fetch --locked >/dev/null && cargo fetch --locked --manifest-path bridge/Cargo.toml >/dev/null && touch /cache/cargo-home/.fetched' || { echo fetch failed; exit 1; }
  fi
  MOUNT="$M" REPO=/scratch/forge/aethelgard-4420-hand-$r $K/img.sh "/spike/hand.sh hand-$r"
  echo "== hand-$r end $(date -u +%H:%M:%SZ) rc=$? load $(cut -d' ' -f1-3 /proc/loadavg)"
done
