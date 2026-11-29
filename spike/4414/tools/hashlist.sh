#!/bin/bash
# hashlist.sh <label> <binary>: emit every examples/*.json, from the worktree,
# into ~/.cache/aet-4414/hl/<label>/<board>/; one row per emitted file:
#   label  board  exit  file  sha256
# into ~/.cache/aet-4414/hl/<label>.tsv. stdout and stderr are hashed as the
# files "stdout" and "stderr", with the run's output directory (which names
# the label) written as <OUT>. A counting binary (tools/apply-counts.py) also
# writes <board>/counts.tsv, and a cross-check one (tools/apply-xcheck.py)
# <board>/xcheck.tsv.
set -uo pipefail
label=$1 bin=$2
C=~/.cache/aet-4414
W=/home/forge/aethelgard-4414
out=$C/hl/$label
rm -rf "$out"; mkdir -p "$out"
: > "$C/hl/$label.tsv"
cd "$W"
for spec in examples/*.json; do
  b=$(basename "$spec" .json)
  d=$out/$b
  mkdir -p "$d"
  AET4414_COUNTS=$d/counts.tsv AET4414_XCHECK=$d/xcheck.tsv nice -n 10 "$bin" emit --file "$spec" --out "$d/o" >"$d/stdout" 2>"$d/stderr"
  code=$?
  for s in stdout stderr; do
    printf '%s\t%s\t%s\t%s\t%s\n' "$label" "$b" "$code" $s "$(sed "s|$d|<OUT>|g" "$d/$s" | sha256sum | cut -d' ' -f1)" >>"$C/hl/$label.tsv"
  done
  if [ -d "$d/o" ]; then
    (cd "$d/o" && find . -type f | sort | while read -r f; do
      printf '%s\t%s\t%s\t%s\t%s\n' "$label" "$b" "$code" "${f#./}" "$(sha256sum <"$f" | cut -d' ' -f1)"
    done) >>"$C/hl/$label.tsv"
  fi
  for f in counts xcheck; do
    [ -f "$d/$f.tsv" ] && sort -o "$d/$f.tsv" "$d/$f.tsv"
  done
done
echo "done $label $(date -u +%H:%M:%SZ)"
