#!/usr/bin/env bash
# run.sh PLANTS.jsonl [validate|both] : one TSV row per plant
# want · validate kind · id · path · exit · [verify kind · id · path · exit · same]
set -uo pipefail
A=/scratch/forge/target-4425-host/debug/aethelgard
mode=${2:-validate}
w=$(mktemp -d /scratch/forge/aet-4425-run.XXXXXX); trap 'rm -rf "$w"' EXIT
n=0
while IFS= read -r line; do
  [ -z "$line" ] && continue; case $line in \#*) continue;; esac
  n=$((n+1)); want=$(jq -r .kind <<<"$line"); f=$w/p$n.json
  if ! ~/.cache/aet-4425/bin/plant.sh "$line" "$f" 2>$w/err; then printf '%s\tPLANT-ERROR\t%s\n' "$want" "$(head -c 200 $w/err|tr '\n\t' '  ')"; continue; fi
  if [ "$(jq -r '.file // empty' <<<"$line")" = dir ]; then f=$w; fi
  vo=$(cd $w && timeout 120 $A validate --file "$f" 2>/dev/null); vc=$?
  vk=$(jq -r '[.error.kind//(if .ok then "ok" else "?" end), .error.id//"-", .error.path//"-"]|@tsv' <<<"$vo" 2>/dev/null || echo "?	?	?")
  row="$want	$vk	$vc"
  if [ "$mode" = both ]; then
    so=$(cd $w && timeout 600 $A verify --spec "$f" 2>/dev/null); sc=$?
    sk=$(jq -r '[.error.kind//(if .ok then "ok" else (.verdict//"?") end), .error.id//"-", .error.path//"-"]|@tsv' <<<"$so" 2>/dev/null || echo "?	?	?")
    same=no; [ "$vo" = "$so" ] && [ $vc = $sc ] && same=yes
    row="$row	$sk	$sc	$same"
  fi
  printf '%s\n' "$row"
done < "$1"
