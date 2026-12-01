#!/bin/bash
# AET-WO-4421 (2): s03-arm twice more with the CLI m6.sh built (the merged model, 3317a7aa), on m6.sh's platform:
# is the moved s03-arm projection run-to-run noise or the merge?
set -u
umask 022
plat=/cache/gen6/sentinel-03/board/sentinel-03.foreign.repl
elf=/cache/elf-ef6febf8/sentinel-03/arducopter.elf
for k in b c; do
  bash /kit/sh/capture.sh "s03-arm-built-$k" -- simulate --spec examples/sentinel-03.json --platform "$plat" --firmware "$elf" \
    --foreign 12000ms --input crates/aethelgard-cli/tests/fixtures/4412/armread12.json | sed "s/^/M6b s03-arm-built-$k /"
done
