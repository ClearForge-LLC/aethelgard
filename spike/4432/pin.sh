#!/usr/bin/env bash
# AET-WO-4432 (a), ruled 2026-12-29T06:45Z: re-pin s03-bound-fill.tsv. Emit Sentinel-03 with the ruled join rule, then one
# `check fill` run writes both blocks (`--rows` for a3, `--base-rows` for base), as the file's header says; a second run
# judges the board against the re-pinned file (`--expect`).
set -uo pipefail
[ -e /run/.containerenv ] || { echo "pin.sh: not in a container; refusing" >&2; exit 2; }
o=/w/pin; rm -rf $o; mkdir -p $o
cd /repo; export CARGO_HOME=/ch CARGO_TARGET_DIR=/t CARGO_BUILD_JOBS=6
echo "== build $(date -u +%H:%M:%SZ)"; cargo build -q -p aethelgard-cli || exit 1
a=/t/debug/aethelgard
echo "== emit $(date -u +%H:%M:%SZ)"; $a emit --file examples/sentinel-03.json --out $o/s03 > $o/emit.json; echo rc=$?
sha256sum $o/s03/sentinel-03.kicad_pcb
echo "== check fill --rows --base-rows $(date -u +%H:%M:%SZ)"
$a check fill --board $o/s03/sentinel-03.kicad_pcb --spec examples/sentinel-03.json --rows $o/a3.tsv --base-rows $o/base.tsv > $o/fill.json; echo rc=$?
echo "== end $(date -u +%H:%M:%SZ)"
