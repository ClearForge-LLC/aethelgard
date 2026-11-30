#!/bin/bash
set -u
for c in /k/cases/*/; do
  n=$(basename $c); rm -rf /k/run; cp -r $c /k/run
  (cd /k/run && kicad-cli pcb drc --exit-code-violations --format json --refill-zones -o /k/run/report.json input.kicad_pcb > /dev/null 2>&1; echo "$n exit $?")
  cp /k/run/report.json /k/cases/$n.report.json
done
