#!/usr/bin/env bash
# AET-WO-4419: the verdict hash list. For every example specification, emit it, then run each check
# whose tool output a reader this work order changes (drc without and with --spec, erc, support, fill) with the image's real
# KiCad, and print `<example> <check> <exit> <sha256 of stdout>`. Run in the pinned image only.
#   hashes.sh BIN
set -euo pipefail
[ -e /run/.containerenv ] || { echo "hashes.sh: not in a container; refusing" >&2; exit 2; }
bin=$1
work=/opt/h
mkdir -m 711 "$work"
for spec in /repo/examples/sentinel-*.json; do
  name=$(basename "$spec" .json)
  out=$work/$name
  if ! "$bin" emit --file "$spec" --out "$out" >/dev/null; then printf "%s emit refused (draws no board)\n" "$name"; continue; fi
  sch=$(ls "$out"/*.kicad_sch) pcb=$(ls "$out"/*.kicad_pcb)
  for check in drc drc-spec erc support fill; do
    case $check in
      drc) args=(check drc --board "$pcb") ;;
      drc-spec) args=(check drc --board "$pcb" --spec "$spec") ;;
      erc) args=(check erc --schematic "$sch") ;;
      support) args=(check support --schematic "$sch" --board "$pcb" --spec "$spec") ;;
      fill) args=(check fill --board "$pcb" --spec "$spec") ;;
    esac
    tmp=$work/t-$name-$check
    mkdir -m 711 "$tmp"
    set +e
    stdout=$(env -i HOME=/root TMPDIR="$tmp" PATH=/usr/local/bin:/usr/bin:/bin "$bin" "${args[@]}" 2>/dev/null)
    rc=$?
    set -e
    printf '%s %s %s %s\n' "$name" "$check" "$rc" "$(printf '%s' "$stdout" | sha256sum | cut -c1-64)"
    printf '%s\n' "$stdout" >"$work/$name.$check.json"
  done
done
mkdir -p /repo/target/spike4419/verdicts
cp "$work"/*.json /repo/target/spike4419/verdicts/
