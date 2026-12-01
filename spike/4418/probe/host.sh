#!/usr/bin/env bash
# AET-WO-4418 (1): the high findings that need no tool, reproduced on main with the audit's inputs, on the host.
#
#   spike/4418/probe/host.sh BIN OUT    from the repository root
#
# BIN is the CLI built at the base commit; OUT an absent directory for the inputs and outputs. Each probe prints one
# `ANSWER 4418 <id>: exit=<n> <what it printed>` line. Bash, jq and python3 (for the decoy ELF only).
set -euo pipefail
bin=$1 out=$2
mkdir "$out"
s01m=examples/sentinel-01-minimal.json
s03=examples/sentinel-03.json

# probe ID CMD...: runs CMD, keeps its stdout in OUT/ID.json, prints the exit code and a short form of the verdict.
probe() {
  local id=$1; shift
  local rc=0
  "$@" > "$out/$id.json" 2> "$out/$id.err" || rc=$?
  printf 'ANSWER 4418 %s: exit=%s %s\n' "$id" "$rc" \
    "$(jq -c '{ok, verdict, kind: (.error.kind // .kind), id: (.error.id // .id), decodes, identity, findings: ((.findings // []) | length)}' "$out/$id.json" 2>/dev/null || head -c 200 "$out/$id.json")"
}
# mut ID SRC JQ WANT: writes OUT/ID.spec.json, SRC under the jq program JQ, and stops unless exactly WANT leaf values
# differ from SRC's (a selector that matched nothing, or matched more than meant, is no reproduction).
mut() {
  jq "$3" "$2" > "$out/$1.spec.json"
  local n
  n=$(jq -n --slurpfile a "$2" --slurpfile b "$out/$1.spec.json" \
    '[$a[0], $b[0]] as [$x, $y] | [([$x | paths(scalars or . == null)] + [$y | paths(scalars or . == null)]) | unique[] as $p
      | select(($x | getpath($p)) != ($y | getpath($p)))] | length')
  echo "ANSWER 4418 $1-mutation: $n leaf values differ from $2"
  [ "$4" = any ] || [ "$n" = "$4" ] || { echo "probe: $1 moved $n leaf values, not $4" >&2; exit 1; }
}

# I1: a 4 GOhm pull-up validates and solves.
mut i1 "$s01m" '.i2c_buses[0].pull_up_ohms = 4000000000' 1
probe i1-validate "$bin" validate --file "$out/i1.spec.json"
probe i1-solve "$bin" solve --file "$out/i1.spec.json"

# I2: a device's load deleted; every load set to 1 mA.
# A deletion shifts every later element, so the leaf count says nothing: held by the loads instead.
mut i2-del "$s03" 'del(.power.loads[] | select(.reference == "U4"))' any
[ "$(jq '[.power.loads[] | select(.reference == "U4")] | length' "$out/i2-del.spec.json")" = 0 ] \
  && [ "$(jq '.power.loads | length' "$out/i2-del.spec.json")" = $(( $(jq '.power.loads | length' "$s03") - 1 )) ] \
  || { echo "probe: i2-del did not remove exactly U4's load" >&2; exit 1; }
probe i2-del "$bin" validate --file "$out/i2-del.spec.json"
mut i2-1ma "$s03" '.power.loads |= map(.milliamps = 1)' 6
probe i2-1ma "$bin" validate --file "$out/i2-1ma.spec.json"

# I3: crystal load capacitors of 1 fF; a start-up maximum of 1 us.
mut i3-caps "$s03" '.mcu.hse.crystal.load_caps_femtofarads = [1, 1]' 2
probe i3-caps "$bin" validate --file "$out/i3-caps.spec.json"
mut i3-startup "$s03" '.mcu.hse.crystal.startup_max_us = 1' 1
probe i3-startup "$bin" validate --file "$out/i3-startup.spec.json"

# I4: the acknowledged U10 junction loss moved from 1170 mW to 1; and the committed drift (U11's ack says 550, 570 declared).
mut i4 "$s03" '(.power.regulators[] | select(.reference == "U10" and has("junction")) | .junction.loss_milliwatts.value) |= 1' 1
probe i4 "$bin" validate --file "$out/i4.spec.json"
grep -n "U11's 550 mW" "$s03" | sed 's/^/ANSWER 4418 i4-drift: ack /'
jq -c '.power.regulators[] | select(.reference == "U11" and has("junction")) | {U11_loss_mw: .junction.loss_milliwatts.value}' "$s03" \
  | sed 's/^/ANSWER 4418 i4-drift: declared /'

# I10: an MCU part with no row.
mut i10 "$s01m" '.mcu.part = "BMP581"' 1
probe i10 "$bin" validate --file "$out/i10.spec.json"

# F2: Sentinel-03 with its HSE external at 16 MHz; and with its core supply in bypass. generate hwdef from each
# topology, and the non-comment lines compared with the crystal/LDO board's.
hwdef() {
  local id=$1 spec=$2
  probe "$id-solve" "$bin" solve --file "$spec"
  probe "$id" "$bin" generate hwdef --topology "$out/$id-solve.json" --out "$out/$id.hwdef.dat"
}
hwdef f2-base "$s03"
# The external shape is hse-external-8.json's, at Sentinel-03's 16 MHz.
mut f2-ext "$s03" '.mcu.hse = {external: {hz_num: 16000000, hz_den: 1, ppm: 50, source: "AET-WO-4418 probe: a declared 16 MHz oscillator at +/-50 ppm", startup_max_us: .mcu.hse.crystal.startup_max_us, startup_source: .mcu.hse.crystal.startup_source}}' 15
hwdef f2-ext "$out/f2-ext.spec.json"
mut f2-byp "$s03" '.mcu.core_supply.mode = "bypass"' 1
hwdef f2-byp "$out/f2-byp.spec.json"
for v in ext byp; do
  if [ -f "$out/f2-$v.hwdef.dat" ]; then
    n=$(diff <(grep -v '^#' "$out/f2-base.hwdef.dat") <(grep -v '^#' "$out/f2-$v.hwdef.dat") | grep -c '^[<>]' || true)
    echo "ANSWER 4418 f2-$v-diff: $n non-comment lines differ from the crystal/LDO board's"
  fi
done

# F1: a decoy with no code, holding only a real ELF's gpio_default_config, against that build's own topology.
# F1_KIT holds arducopter.elf, hwdef.h and topology.json from one build. The control: the real ELF with its hwdef.h,
# and without it; then the decoy without hwdef.h (the audit's input) and with the real hwdef.h.
f1() {
  local tag=$1 kit=$2
  python3 -I spike/4418/probe/decoy.py "$kit/arducopter.elf" "$out/$tag-decoy.elf" | sed "s/^/ANSWER 4418 $tag-decoy-built: /"
  probe "$tag-real-hwdef" "$bin" check pinout --topology "$kit/topology.json" --elf "$kit/arducopter.elf" --hwdef-h "$kit/hwdef.h"
  probe "$tag-real" "$bin" check pinout --topology "$kit/topology.json" --elf "$kit/arducopter.elf"
  probe "$tag-decoy" "$bin" check pinout --topology "$kit/topology.json" --elf "$out/$tag-decoy.elf"
  probe "$tag-decoy-hwdef" "$bin" check pinout --topology "$kit/topology.json" --elf "$out/$tag-decoy.elf" --hwdef-h "$kit/hwdef.h"
}
[ -n "${F1_KIT:-}" ] && f1 f1-s03 "$F1_KIT"
[ -n "${F1_KIT2:-}" ] && f1 f1-s02 "$F1_KIT2"
true
