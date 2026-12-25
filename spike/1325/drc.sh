#!/usr/bin/env bash
# AET-WO-1325 exit gate, image half: `check drc` on every board hashes.sh emitted, plain and with
# --spec, so main's binary and the branch's can be compared line by line:
#   <spec> <drc|drc-spec> <exit> <sha256 of stdout, the work dir replaced by W>
#   drc.sh BIN ROOT LIST   (in the image; ROOT: hashes.sh's run root; specs read under /repo)
set -euo pipefail
[ -e /run/.containerenv ] || { echo "drc.sh: not in a container; refusing" >&2; exit 2; }
bin=$1 root=$2 list=$3
mkdir -p -m 711 /opt/p
while read -r spec; do
  name=$(printf '%s' "$spec" | tr '/' '_' | sed 's/\.json$//')
  # a specification emit refuses leaves no directory
  pcb=$(find "$root/$name/emit" -maxdepth 1 -name '*.kicad_pcb' 2>/dev/null | head -1 || true)
  [ -n "$pcb" ] || continue
  for gate in drc drc-spec; do
    w=$(mktemp -d /opt/p/b.XXXXXX); chmod 711 "$w"
    cp "$pcb" "$w/board.kicad_pcb"
    args=(check drc --board "$w/board.kicad_pcb")
    [ "$gate" = drc ] || args+=(--spec "/repo/$spec")
    set +e
    stdout=$(env -i HOME=/root TMPDIR="$w" PATH=/usr/local/bin:/usr/bin:/bin "$bin" "${args[@]}" 2>/dev/null)
    rc=$?
    set -e
    printf '%s %s %s %s\n' "$spec" "$gate" "$rc" "$(printf '%s' "${stdout//$w/W}" | sha256sum | cut -c1-64)"
    rm -rf "$w"
  done
done <"$list"
