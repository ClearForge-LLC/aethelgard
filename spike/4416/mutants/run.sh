#!/bin/bash
# AET-WO-4416 (2): one mutant per guard this work order adds, each against the
# suite it lives in. Usage: run.sh <mutants.tsv> <out>. Each row:
#   id <TAB> file <TAB> python-literal old <TAB> python-literal new <TAB> cargo test args
# A mutant is KILLED when its suite fails, SURVIVED when it passes; the
# source is restored from a copy and touched (an mv'd restore keeps an old
# mtime, and cargo would reuse the mutant's binary).
set -u
tsv=$1; out=$2
cd "$(git rev-parse --show-toplevel)"
export PATH=$HOME/.cargo/bin:$PATH CARGO_BUILD_JOBS=6 RUST_TEST_THREADS=6
: > "$out"
while IFS=$'\t' read -r id file old new args; do
  [ -z "$id" ] || [ "${id:0:1}" = "#" ] && continue
  cp "$file" "$file.orig"
  if ! python3 -I -c '
import sys, ast
p, old, new = sys.argv[1], ast.literal_eval(sys.argv[2]), ast.literal_eval(sys.argv[3])
s = open(p).read()
if s.count(old) != 1:
    sys.exit("pattern count %d" % s.count(old))
open(p, "w").write(s.replace(old, new))' "$file" "$old" "$new"; then
    printf '%s\tNOT-APPLIED\n' "$id" | tee -a "$out"
    mv "$file.orig" "$file"; touch "$file"; continue
  fi
  # shellcheck disable=SC2086
  if nice -n 10 cargo test -q $args > "$out.$id.log" 2>&1; then
    printf '%s\tSURVIVED\n' "$id" | tee -a "$out"
  else
    if grep -q "^error\[E" "$out.$id.log"; then r=KILLED-COMPILE; else r=KILLED; fi
    printf '%s\t%s\n' "$id" "$r" | tee -a "$out"
  fi
  mv "$file.orig" "$file"; touch "$file"
done < "$tsv"
