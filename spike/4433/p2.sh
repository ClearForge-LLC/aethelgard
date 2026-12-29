#!/usr/bin/env bash
# AET-WO-4433 P2 (ruled 2026-12-29T13:42Z): KiCad's default zone connection, measured. Sentinel-03 4965fb81 with C95.2's
# `zone_connect 0` removed (absent: the zone's own connection) and C2.2's written `1` (relief); one `check fill --rows`.
# Both pieces those pads sit in are a3 islands on the shipped board; each row should go if the fill joins the pad.
set -uo pipefail
[ -e /run/.containerenv ] || { echo "p2.sh: not in a container; refusing" >&2; exit 2; }
cd /repo; export CARGO_BUILD_JOBS=6
echo "== build $(date -u +%H:%M:%SZ)"; cargo build -q --locked --offline -p aethelgard-cli || exit 1
a=$CARGO_TARGET_DIR/debug/aethelgard
for b in s03-p2; do
  echo "== check fill $b $(date -u +%H:%M:%SZ)"
  $a check fill --board /w/$b.kicad_pcb --spec examples/sentinel-03.json --rows /w/$b-a3.tsv --base-rows /w/$b-base.tsv > /w/$b-fill.json; echo rc=$?
done
echo "== end $(date -u +%H:%M:%SZ)"
