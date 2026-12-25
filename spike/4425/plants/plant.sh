#!/usr/bin/env bash
# plant.sh '<plant json line>' OUT : writes the planted specification to OUT
set -euo pipefail
line=$1; out=$2; here=$(cd "$(dirname "$0")" && pwd); R=$(cd "$here/../../.." && pwd)
if raw=$(jq -er '.raw // empty' <<<"$line"); then printf '%s' "$raw" > "$out"; exit 0; fi
base=$(jq -r .base <<<"$line")
jq -n --argjson l "$line" --slurpfile b "$R/$base" '{doc: $b[0], edits: ($l.edits // [])}' \
  | jq -f "$here/apply.jq" > "$out"
