#!/bin/bash
# AET-WO-4420 stage A: one mutant per guard the stage adds or changes in container/check-tviburi.sh and
# container/tool-manifest.sh. Each mutant turns the guard's `|| no` into `|| :` on its one line. Each runs the script's
# `planted` mode in the pinned image, one container at a time, through capped-run. A mutant is killed when planted exits
# non-zero. Run from the repo root.
# Usage: spike/4420/stage-a/mutants.sh TVIBURI_DIR FORMAT2_DIR TOOLS_MANIFEST_DIR
set -u
tvi=$1 f2=$2 tm=$3
export XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-/run/user/$(id -u)}
image=$(cat container/IMAGE)
work=$(mktemp -d /scratch/forge/aet-4420-mutants.XXXXXX)
trap 'rm -rf "$work"' EXIT
run() { # run SCRIPT: planted of SCRIPT on the mutant tree in $work/c, prints the exit code
  ~/bin/capped-run --mem 4G --tasks 2048 -- --rm --network none -v "$work/c":/container:ro -v "$tvi":/side/tviburi:ro \
    -v "$f2":/plants:ro -v "$tm":/m:ro "$image" sh -c "$1" >"$work/out" 2>&1
  echo $?
}
tv='sh /container/check-tviburi.sh planted /side/tviburi /container/TVIBURI /opt/renode /plants/tviburi-0.1.0.tar'
tmp='sh /container/tool-manifest.sh planted /m/tools-manifest-5072d92f.txt /container/TOOLS'
killed=0 total=0
while IFS='|' read -r file cmd needle; do
  [ -z "$file" ] && continue
  rm -rf "$work/c"; cp -R container "$work/c"
  n=$(grep -cF -- "$needle" "$work/c/$file")
  [ "$n" -eq 1 ] || { echo "MUTANT SITE NOT UNIQUE ($n): $file: $needle"; exit 2; }
  line=$(grep -nF -- "$needle" "$work/c/$file" | cut -d: -f1)
  sed -i "${line}s/|| no /|| : /" "$work/c/$file"
  cmp -s "$work/c/$file" "container/$file" && { echo "MUTANT DID NOT APPLY: $file: $needle"; exit 2; }
  c=$tv; [ "$cmd" = tm ] && c=$tmp
  rc=$(run "$c"); total=$((total + 1))
  if [ "$rc" -ne 0 ]; then killed=$((killed + 1)); echo "killed   $file:$line $needle ($(grep -m1 '^PLANTED ' "$work/out" | cut -c1-120))"
  else echo "SURVIVED $file:$line $needle"; fi
done <<'LIST'
check-tviburi.sh|tv|no "the MANIFEST's format
check-tviburi.sh|tv|no "the tarball's members are not
check-tviburi.sh|tv|no "the tarball's $f is not its file line's
check-tviburi.sh|tv|no "LEDGER.jsonl's first line does not name
check-tviburi.sh|tv|no "the MANIFEST's stock lines
check-tviburi.sh|tv|no "$r/$f is not the stock file
check-tviburi.sh|tv|no "$d/$f is not the tarball's
check-tviburi.sh|tv|no "$d/model holds other
check-tviburi.sh|tv|no "$d/model/$f is not the tarball's
tool-manifest.sh|tm|no "$m's first line
tool-manifest.sh|tm|no "$t's files on disk
tool-manifest.sh|tm|no "$t: a file's bytes
tool-manifest.sh|tm|no "$t's set line
tool-manifest.sh|tm|no "$m's set lines
LIST
echo "MUTANTS: $killed of $total killed"
