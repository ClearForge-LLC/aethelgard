#!/usr/bin/env bash
# AET-WO-1325: every board gate on one emitted directory, in the pinned image with its KiCad.
# Prints `<gate> <exit> <kinds>` and keeps each stdout in OUT/<gate>.json.
#   gates.sh BIN DIR SPEC OUT   (in the image; DIR holds one .kicad_pcb and one .kicad_sch)
set -euo pipefail
[ -e /run/.containerenv ] || { echo "gates.sh: not in a container; refusing" >&2; exit 2; }
bin=$1 dir=$2 spec=$3 out=$4
mkdir -p "$out"
mkdir -p -m 711 /opt/p
w=$(mktemp -d /opt/p/b.XXXXXX); chmod 711 "$w"
cp "$dir"/*.kicad_pcb "$w/board.kicad_pcb"
cp "$dir"/*.kicad_sch "$w/board.kicad_sch"
for gate in drc drc-spec drc-parity erc extract support fill; do
  case $gate in
    drc) args=(check drc --board "$w/board.kicad_pcb") ;;
    drc-spec) args=(check drc --board "$w/board.kicad_pcb" --spec "$spec") ;;
    drc-parity) args=(check drc --board "$w/board.kicad_pcb" --spec "$spec" --schematic "$w/board.kicad_sch") ;;
    erc) args=(check erc --schematic "$w/board.kicad_sch") ;;
    extract) args=(extract --board "$w/board.kicad_pcb" --spec "$spec") ;;
    support) args=(check support --schematic "$w/board.kicad_sch" --board "$w/board.kicad_pcb" --spec "$spec") ;;
    fill) args=(check fill --board "$w/board.kicad_pcb" --spec "$spec") ;;
  esac
  t=$(mktemp -d /opt/p/t.XXXXXX); chmod 711 "$t"
  set +e
  stdout=$(env -i HOME=/root TMPDIR="$t" PATH=/usr/local/bin:/usr/bin:/bin "$bin" "${args[@]}" 2>/dev/null)
  rc=$?
  set -e
  printf '%s\n' "$stdout" >"$out/$gate.json"
  kinds=$(printf '%s' "$stdout" | grep -oE '"(kind|type)": *"[^"]*"' | sort | uniq -c | tr -s ' ' | tr "\n" ";" || true)
  printf '%s %s %s\n' "$gate" "$rc" "$kinds"
done
