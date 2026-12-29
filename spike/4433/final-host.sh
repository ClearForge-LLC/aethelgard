#!/usr/bin/env bash
# AET-WO-4433 `final`, host half: every shipped spec emitted at the head (no external tool), exit code, kind, board hash and notes
set -u
cd /scratch/forge/aethelgard-4432; B=/scratch/forge/aet-4432-host-target/debug/aethelgard; O=/scratch/forge/aet-4433-runs/final; rm -rf $O; mkdir -p $O
for f in examples/*.json crates/aethelgard-cli/tests/fixtures/sentinel-01-bench.json; do
  n=$(basename $f .json); $B emit --file $f --out $O/$n > $O/$n.json 2> $O/$n.err; echo "$n $?"
done
