#!/usr/bin/env bash
# AET-WO-5102 (item 2 as ruled): every committed specification and fixture, as committed and with mcu.part set
# to STM32H743ZITx and TEST_PART, through validate and solve: exit code and stdout's sha256, one row each.
# Usage: allspecs.sh <aethelgard binary> <scratch dir>. Compare two runs with cmp.
set -uo pipefail
B=$1; W=$2; mkdir -p "$W"; cd "$(git rev-parse --show-toplevel)"
for s in $(git ls-files 'examples/*.json' 'crates/*/tests/fixtures/*.json' 'crates/*/tests/fixtures/**/*.json' | sort -u); do
  jq -e 'type == "object" and has("mcu") and (.mcu | type == "object")' "$s" >/dev/null 2>&1 || continue
  for p in - STM32H743ZITx TEST_PART; do
    if [ "$p" = - ]; then cp "$s" "$W/s.json"; else jq --arg p "$p" '.mcu.part = $p' "$s" > "$W/s.json"; fi
    for e in validate solve; do
      "$B" "$e" --file "$W/s.json" > "$W/o" 2>/dev/null; x=$?
      printf '%s\t%s\t%s\t%s\t%s\n' "$s" "$p" "$e" "$x" "$(sha256sum < "$W/o" | cut -c1-16)"
    done
  done
done
