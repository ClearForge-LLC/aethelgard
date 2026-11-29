#!/bin/bash
# usage: run.sh <binary> <repo> <outdir>: emit + solve every committed specification, hash every output
set -u
bin=$1; repo=$2; out=$3
mkdir -p "$out"
cd "$repo"
: > "$out/hashes.tsv"
for f in examples/*.json crates/aethelgard-cli/tests/fixtures/*.json crates/aethelgard-ir/tests/fixtures/*.json; do
  [ -f "$f" ] || continue
  key=$(echo "$f" | sed 's#/#__#g; s#\.json$##')
  d="$out/$key"; rm -rf "$d"; mkdir -p "$d"
  rc=0; nice -n 10 "$bin" emit --file "$f" --out "$d/out" > "$d/emit.json" 2>&1 || rc=$?
  echo "$rc" > "$d/emit.rc"
  rc=0; nice -n 10 "$bin" solve --file "$f" > "$d/solve.json" 2>&1 || rc=$?
  echo "$rc" > "$d/solve.rc"
  (cd "$d" && find . -type f ! -name '*.rc' | sort | xargs sha256sum) | sed "s#^#$key\t#" >> "$out/hashes.tsv"
done
echo done
