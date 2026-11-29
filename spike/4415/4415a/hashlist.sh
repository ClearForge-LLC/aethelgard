#!/bin/bash
# hashlist.sh <label> <binary> <tree>: for every examples/*.json, emit (files, stdout, stderr, exit) and
# extract on its own board (stdout, exit); one TSV row per example and step, sha256 prefixes.
set -u
label=$1 bin=$2 tree=$3
out=~/.cache/aet-4415/a/hl/$label
rm -rf "$out"; mkdir -p "$out"
cd "$tree"
for spec in examples/*.json; do
  name=$(basename "$spec" .json)
  o=$out/$name; mkdir -p "$o/emit"
  nice -n 10 "$bin" emit --file "$spec" --out "$o/emit" > "$o/emit.stdout" 2> "$o/emit.stderr"
  ecode=$?
  files=$( (cd "$o/emit" && sha256sum * 2>/dev/null) | sha256sum | cut -c1-16)
  printf '%s\temit\t%s\t%s\t%s\t%s\n' "$name" "$ecode" "$files" "$(sed "s#$o#OUT#g" "$o/emit.stdout" | sha256sum | cut -c1-16)" "$(sha256sum < "$o/emit.stderr" | cut -c1-16)" >> "$out/rows.tsv"
  pcb=$(ls "$o"/emit/*.kicad_pcb 2>/dev/null | head -1)
  if [ -n "$pcb" ]; then
    nice -n 10 "$bin" extract --board "$pcb" --spec "$spec" > "$o/extract.stdout" 2> "$o/extract.stderr"
    xcode=$?
    printf '%s\textract\t%s\t-\t%s\t%s\n' "$name" "$xcode" "$(sed "s#$o#OUT#g" "$o/extract.stdout" | sha256sum | cut -c1-16)" "$(sha256sum < "$o/extract.stderr" | cut -c1-16)" >> "$out/rows.tsv"
  fi
done
