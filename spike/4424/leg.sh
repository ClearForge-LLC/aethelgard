#!/bin/bash
# PROBE-4424-LEG on p-b2's board: build, then extract with AET_PROBE_LEG (it exits after printing the bounds).
set -u
flock -o ~/.cache/aet-architect/full-suite.lock env MEM=24G /scratch/forge/aet-4424-cache/sh/img.sh bash -c "cd /repo && cargo build -q --locked --offline -p aethelgard-cli && cd /kit/m/p-b2/s03-bound && t0=\$(date +%s); AET_PROBE_LEG=VDD_3V3_RF:R92:1:U30:1 /repo/target/img/debug/aethelgard extract --board /kit/m/p-b2/board/sentinel-03.kicad_pcb --spec s03-probe-load.json > /kit/m/p-b2/x-leg.json 2> /kit/m/p-b2/x-leg.err; echo extract \$? \$(( \$(date +%s)-t0 )) s; cut -d' ' -f1-3 /proc/loadavg"
