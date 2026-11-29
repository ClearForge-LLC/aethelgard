#!/bin/bash
# hashlist-all.sh <label> <binary> <tree> <list>: for every specification in <list> (paths in <tree>), emit
# (files, stdout with the out dir masked, stderr, exit) and, where a board is written, extract on it (stdout,
# stderr, exit); one TSV row per specification and step, sha256 prefixes.
set -u
label=$1 bin=$2 tree=$3 list=$4
out=$HOME/.cache/aet-4415/b/hl/$label
rm -rf "$out"; mkdir -p "$out"
cd "$tree"
while read -r spec; do
  name=$(echo "$spec" | tr '/' '_' | sed 's/\.json$//')
  o=$out/$name; mkdir -p "$o/emit"
  nice -n 10 "$bin" emit --file "$spec" --out "$o/emit" > "$o/emit.stdout" 2> "$o/emit.stderr"
  ecode=$?
  files=$( (cd "$o/emit" && sha256sum * 2>/dev/null) | sha256sum | cut -c1-16)
  printf '%s\temit\t%s\t%s\t%s\t%s\n' "$spec" "$ecode" "$files" "$(sed "s#$o#OUT#g" "$o/emit.stdout" | sha256sum | cut -c1-16)" "$(sha256sum < "$o/emit.stderr" | cut -c1-16)" >> "$out/rows.tsv"
  pcb=$(ls "$o"/emit/*.kicad_pcb 2>/dev/null | head -1)
  if [ -n "$pcb" ]; then
    nice -n 10 "$bin" extract --board "$pcb" --spec "$spec" > "$o/extract.stdout" 2> "$o/extract.stderr"
    xcode=$?
    printf '%s\textract\t%s\t-\t%s\t%s\n' "$spec" "$xcode" "$(sed "s#$o#OUT#g" "$o/extract.stdout" | sha256sum | cut -c1-16)" "$(sha256sum < "$o/extract.stderr" | cut -c1-16)" >> "$out/rows.tsv"
  fi
  rm -rf "$o/emit"
done < "$list"
