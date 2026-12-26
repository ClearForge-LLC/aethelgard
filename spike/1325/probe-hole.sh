#!/usr/bin/env bash
# AET-WO-1325 step 0, R4: every gate on the planted boards (plant-hole.sh) and their controls, in the pinned
# image with its KiCad. Prints `<board> <gate> <exit> <kind>` and keeps each stdout in OUT.
#   probe-hole.sh BIN PROBE_DIR OUT   (in the image; PROBE_DIR holds {min,four}-{control,plain,board_only}.kicad_pcb
#                                       and {min,four}.kicad_sch)
set -euo pipefail
[ -e /run/.containerenv ] || { echo "probe-hole.sh: not in a container; refusing" >&2; exit 2; }
bin=$1 p=$2 out=$3
mkdir -p "$out"
mkdir -m 711 /opt/p
declare -A spec=([min]=/repo/examples/sentinel-01-minimal.json [four]=/repo/crates/aethelgard-cli/tests/fixtures/four-layer.json)
for b in min four; do
  for v in control plain board_only; do
    w=$(mktemp -d /opt/p/b.XXXXXX); chmod 711 "$w"
    cp "$p/$b-$v.kicad_pcb" "$w/board.kicad_pcb"
    cp "$p/$b.kicad_sch" "$w/board.kicad_sch"
    for gate in drc drc-spec drc-parity extract support fill; do
      case $gate in
        drc) args=(check drc --board "$w/board.kicad_pcb") ;;
        drc-spec) args=(check drc --board "$w/board.kicad_pcb" --spec "${spec[$b]}") ;;
        drc-parity) args=(check drc --board "$w/board.kicad_pcb" --spec "${spec[$b]}" --schematic "$w/board.kicad_sch") ;;
        extract) args=(extract --board "$w/board.kicad_pcb" --spec "${spec[$b]}") ;;
        support) args=(check support --schematic "$w/board.kicad_sch" --board "$w/board.kicad_pcb" --spec "${spec[$b]}") ;;
        fill) args=(check fill --board "$w/board.kicad_pcb" --spec "${spec[$b]}") ;;
      esac
      t=$(mktemp -d /opt/p/t.XXXXXX); chmod 711 "$t"
      set +e
      stdout=$(env -i HOME=/root TMPDIR="$t" PATH=/usr/local/bin:/usr/bin:/bin "$bin" "${args[@]}" 2>/dev/null)
      rc=$?
      set -e
      printf '%s\n' "$stdout" >"$out/$b-$v.$gate.json"
      kind=$(printf '%s' "$stdout" | grep -oE '"(kind|status)": *"[^"]*"' | head -3 | tr "\n" " " || true)
      printf '%s-%s %s %s %s\n' "$b" "$v" "$gate" "$rc" "$kind"
    done
  done
done
