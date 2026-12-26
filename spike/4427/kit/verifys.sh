#!/bin/bash
cd /scratch/forge
flock -o /home/forge/.cache/aet-architect/full-suite.lock bash -c '
echo "lock taken $(date -u +%FT%TZ)"
env REPO=/scratch/forge/aethelgard-4427 MEM=24G /scratch/forge/aet-4424-cache/sh/img.sh bash /kit/4427/verify2.sh "$(cat /scratch/forge/aet-4424-cache/4427/stitch.env)"'
