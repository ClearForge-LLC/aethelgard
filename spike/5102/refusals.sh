#!/usr/bin/env bash
# AET-WO-5102 step 0 item 2: where an unknown part is refused today, by entry.
# Usage: refusals.sh <aethelgard binary> <scratch dir>. Prints entry<TAB>part<TAB>exit<TAB>kind<TAB>id<TAB>message.
set -uo pipefail
B=$1; W=$2; cd "$(git rev-parse --show-toplevel)"
PARTS=("STM32H753ZITx" "STM32H743ZITx" "STM32H753ZITX" "stm32h753zitx" "STM32H753ZITx " "STM32H753ZITxx" "BMP581" "")
base=examples/sentinel-01.json
"$B" solve --file "$base" > "$W/base-topology.json" 2>/dev/null || { echo "base solve failed" >&2; exit 1; }
row() { # entry part exit stdout-file
  local k i m
  k=$(jq -r 'if .ok then "ok" else (.error.kind // .kind // "-") end' "$4" 2>/dev/null | head -1)
  i=$(jq -r '(.error.id // "-") + " @" + (.error.path // "-")' "$4" 2>/dev/null | head -1)
  m=$(jq -r '.error.message // "-"' "$4" 2>/dev/null | head -1 | cut -c1-140)
  printf '%s\t%q\t%s\t%s\t%s\t%s\n' "$1" "$2" "$3" "${k:--}" "${i:--}" "${m:--}"
}
n=0
for p in "${PARTS[@]}"; do
  n=$((n+1)); d="$W/p$n"; rm -rf "$d"; mkdir -p "$d"
  jq --arg p "$p" '.mcu.part = $p' "$base" > "$d/spec.json"
  jq --arg p "$p" '.mcu = $p' "$W/base-topology.json" > "$d/topology.json"
  printf 'x' > "$d/fake.elf"
  "$B" validate --file "$d/spec.json" > "$d/validate.out" 2>/dev/null; row validate "$p" $? "$d/validate.out"
  "$B" solve --file "$d/spec.json" > "$d/solve.out" 2>/dev/null; row solve "$p" $? "$d/solve.out"
  "$B" emit --file "$d/spec.json" --out "$d/emit" > "$d/emit.out" 2>/dev/null; row emit "$p" $? "$d/emit.out"
  "$B" generate --spec "$d/spec.json" --out "$d/gen" > "$d/generate.out" 2>/dev/null; row generate "$p" $? "$d/generate.out"
  "$B" check speeds --spec "$d/spec.json" > "$d/speeds.out" 2>/dev/null; row "check speeds" "$p" $? "$d/speeds.out"
  "$B" generate hwdef --topology "$d/topology.json" --out "$d/hwdef.dat" > "$d/hwdef.out" 2>/dev/null; row "generate hwdef" "$p" $? "$d/hwdef.out"
  "$B" check pinout --topology "$d/topology.json" --elf "$d/fake.elf" > "$d/pinout.out" 2>/dev/null; row "check pinout" "$p" $? "$d/pinout.out"
  : > "$d/x.repl"
  "$B" simulate --platform "$d/x.repl" --firmware "$d/fake.elf" --spec "$d/spec.json" --for 1ms > "$d/simulate.out" 2>/dev/null; row "simulate --firmware" "$p" $? "$d/simulate.out"
done
