#!/usr/bin/env bash
# AET-WO-1325 exit gate, host half: for every committed specification (39, outside spike/), run
# validate, generate and emit with BIN, and print one line per step and per output file:
#   <spec> <step> <exit> <sha256 of stdout, the run root replaced by ROOT>
#   <spec> file <path under the step's out dir> <sha256>
# Runs no external tool (generate and emit start no process). check drc on each emitted board is
# drc.sh's, in the pinned image.
#   hashes.sh BIN ROOT LIST   (ROOT: an absent directory under /scratch/forge; LIST: one spec path per line)
set -euo pipefail
bin=$1 root=$2 list=$3
[ ! -e "$root" ] || { echo "hashes.sh: $root exists; refusing" >&2; exit 2; }
mkdir -p "$root"
repo=$(git rev-parse --show-toplevel)
while read -r spec; do
  name=$(printf '%s' "$spec" | tr '/' '_' | sed 's/\.json$//')
  for step in validate generate emit; do
    out=$root/$name/$step
    case $step in
      validate) args=(validate --file "$repo/$spec") ;;
      generate) args=(generate --spec "$repo/$spec" --out "$out") ;;
      emit) args=(emit --file "$repo/$spec" --out "$out") ;;
    esac
    set +e
    stdout=$("$bin" "${args[@]}" 2>/dev/null)
    rc=$?
    set -e
    printf '%s %s %s %s\n' "$spec" "$step" "$rc" "$(printf '%s' "${stdout//$root/ROOT}" | sha256sum | cut -c1-64)"
    if [ -d "$out" ]; then
      (cd "$out" && find . -type f | LC_ALL=C sort | while read -r f; do
        printf '%s file %s/%s %s\n' "$spec" "$step" "${f#./}" "$(sha256sum <"$f" | cut -c1-64)"
      done)
    fi
  done
done <"$list"
