#!/usr/bin/env bash
# AET-WO-4432 step 0, in the tools image: build the CLI with the uncommitted probe (pour.rs `probe_4432`, fill.rs
# `AET_4432_DUMP`), emit Sentinel-03, have KiCad fill it as `check fill` does (both re-saves kept), then emit again
# with the probe reading the never-removing fill, and hold the two emitted boards equal.
set -uo pipefail
[ -e /run/.containerenv ] || { echo "step0.sh: not in a container; refusing" >&2; exit 2; }
o=/w/out; rm -rf $o; mkdir -p $o/dump
step() { echo "== $1 $(date -u +%H:%M:%SZ)"; }
export CARGO_HOME=/ch CARGO_TARGET_DIR=/t CARGO_BUILD_JOBS=6
cd /repo
step build; cargo build --locked -p aethelgard-cli 2>&1 | tail -2; a=/t/debug/aethelgard
step "emit s03"; $a emit --file examples/sentinel-03.json --out $o/s03 > $o/emit.json; echo rc=$?
sha256sum $o/s03/sentinel-03.kicad_pcb
step "check fill, the re-saves kept"; AET_4432_DUMP=$o/dump $a check fill --board $o/s03/sentinel-03.kicad_pcb \
  --spec examples/sentinel-03.json --expect ci/expect/s03-bound-fill.tsv --rows $o/rows.tsv > $o/fill.json; echo rc=$?
ls -la $o/dump; sha256sum $o/dump/*
step "emit s03 with the probe"; AET_4432_NEVER=$o/dump/never.kicad_pcb AET_4432_OUT=$o/probe.tsv $a emit \
  --file examples/sentinel-03.json --out $o/s03p > $o/emit-p.json; echo rc=$?
cmp $o/s03/sentinel-03.kicad_pcb $o/s03p/sentinel-03.kicad_pcb && echo BOARDS-EQUAL
wc -l $o/probe.tsv
step end
