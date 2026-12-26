#!/bin/bash
# (c) then (a), each in its own container, under the shared suite lock (flock -o). Quoted heredoc: no early expansion.
cd /scratch/forge
flock -o /home/forge/.cache/aet-architect/full-suite.lock bash -c '
I=/scratch/forge/aet-4424-cache/sh/img.sh; R=/scratch/forge/aethelgard-4427; B=/kit/4427/bin/aethelgard-probe
S=$(cat /scratch/forge/aet-4424-cache/4427/stitch.env)
echo "lock taken $(date -u +%FT%TZ)"
env REPO=$R MEM=24G $I env AET_PROBE_ANCHOR=1 bash /kit/4427/full2.sh c1 $B
env REPO=$R MEM=24G $I env AET_PROBE_STITCH="$S" bash /kit/4427/full2.sh aw $B
echo "all done $(date -u +%FT%TZ)"'
