#!/bin/sh
# kicad-cli DRC on each fixture, every severity, JSON out.
cd /kit/m/a-tie
kicad-cli version
for b in tie-notoken tie-token two-pad; do
  kicad-cli pcb drc --format json --severity-all --exit-code-violations -o $b.drc.json $b.kicad_pcb > $b.drc.log 2>&1; echo "$b exit $?"
done
