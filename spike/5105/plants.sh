#!/usr/bin/env bash
# AET-WO-5105 step 0: the three plants at every CLI gate, on an unpatched build. Bash and jq only (RUL-12).
#
# usage: spike/5105/plants.sh BIN OUTDIR GENDIR     from the repository root; BIN is the `aethelgard` binary of the tree
# under test. OUTDIR must be inside the repository (a scenario's base is relative, inside the root). GENDIR takes what a
# gate writes (boards, crates, archives), outside the repository. Writes OUTDIR/<plant>.json (each plant's specification),
# OUTDIR/<gate>.<plant>.out (stdout and stderr) and OUTDIR/table.tsv: gate, plant, exit code, the refusal's kind (the
# first "kind" in the output, or "-"). The board gates read the board `emit` wrote for the H7 of the plant's own base.
set -uo pipefail
bin=${1:?usage: plants.sh BIN OUTDIR GENDIR}; out=${2:?usage: plants.sh BIN OUTDIR GENDIR}; gen=${3:?usage: plants.sh BIN OUTDIR GENDIR}
mkdir -p "$out" "$gen"; root=$(pwd)
plant() { # name base part
  jq --arg p "$3" '.mcu.part = $p' "$root/examples/$2.json" >"$out/$1.json"
}
plant P1 sentinel-01-minimal STM32F405RGTx
plant P2 sentinel-01-minimal RP2350A
plant P3 sentinel-01-minimal NOPE123
plant P3b sentinel-02-bench NOPE123
cp "$root/examples/sentinel-01-minimal.json" "$out/H7.json"
cp "$root/examples/sentinel-02-bench.json" "$out/H7b.json"
# the topology plants: the H7's own solved topology, `mcu` edited
"$bin" solve --file "$out/H7.json" >"$out/H7.topology.json" 2>/dev/null
for p in P1:STM32F405RGTx P2:RP2350A P3:NOPE123; do
  jq --arg m "${p#*:}" '.mcu = $m' "$out/H7.topology.json" >"$out/${p%%:*}.topology.json"
done
# a scenario whose base is each plant (campaign)
for p in H7 H7b P1 P2 P3 P3b; do
  jq --arg b "$p.json" '.base = $b' "$root/scenarios/sentinel-01-bench/pullup-3k3.json" >"$out/$p.scenario.json"
done
elf=$root/fab/sentinel-01-bench/package/sentinel-01-bench.elf
# each base's H7 board and schematic, as `emit` writes them, and the H7's generated crate (prove)
"$bin" emit --file "$out/H7.json" --out "$gen/h7" >/dev/null 2>&1
"$bin" emit --file "$out/H7b.json" --out "$gen/h7b" >/dev/null 2>&1
"$bin" generate --spec "$out/H7.json" --out "$gen/h7-tree" >/dev/null 2>&1
: >"$out/table.tsv"
run() { # gate plant cmd...
  local g=$1 p=$2; shift 2
  local o="$out/$g.$p.out"
  "$@" >"$o" 2>&1; local rc=$?
  local kind; kind=$(grep -oE '"kind": ?"[A-Za-z0-9]+"' "$o" | head -1 | sed -E 's/.*"([A-Za-z0-9]+)"$/\1/')
  printf '%s\t%s\t%s\t%s\n' "$g" "$p" "$rc" "${kind:--}" >>"$out/table.tsv"
}
for p in H7 H7b P1 P2 P3 P3b; do
  s=$out/$p.json
  case $p in H7b | P3b) b=h7b ;; *) b=h7 ;; esac
  board=$(ls "$gen/$b"/*.kicad_pcb); sch=$(ls "$gen/$b"/*.kicad_sch)
  run validate "$p" "$bin" validate --file "$s"
  run solve "$p" "$bin" solve --file "$s"
  run emit "$p" "$bin" emit --file "$s" --out "$gen/emit.$p"
  run generate "$p" "$bin" generate --spec "$s" --out "$gen/generate.$p"
  run check-speeds "$p" "$bin" check speeds --spec "$s"
  run check-support "$p" "$bin" check support --schematic "$sch" --board "$board" --spec "$s"
  run check-drc "$p" "$bin" check drc --board "$board" --spec "$s"
  run check-fill "$p" "$bin" check fill --board "$board" --spec "$s"
  run extract "$p" "$bin" extract --board "$board" --spec "$s"
  run verify "$p" "$bin" verify --spec "$s"
  run simulate-spec "$p" "$bin" simulate --platform @platforms/cpus/stm32h753.repl --firmware "$elf" --spec "$s" --for 1ms
  run campaign "$p" "$bin" campaign --scenarios "$out/$p.scenario.json" --firmware "$elf" --archive "$gen/archive.$p"
  run prove "$p" "$bin" prove --crate "$gen/h7-tree/board" --harness none --spec "$s"
done
for p in H7 P1 P2 P3; do
  t=$out/$p.topology.json; [ "$p" = H7 ] && t=$out/H7.topology.json
  run generate-hwdef "$p" "$bin" generate hwdef --topology "$t" --out "$gen/hwdef.$p"
  run check-pinout "$p" "$bin" check pinout --topology "$t" --elf "$elf"
done
column -t "$out/table.tsv"
