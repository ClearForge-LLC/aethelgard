#!/usr/bin/env bash
# AET-WO-5102: the ratchet's hand matcher against rg with places.sh's TOK, every line in scope.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
out=${1:?out dir}; mkdir -p "$out"
TOK=$(bash spike/5100/places.sh tokens)
cp spike/5102/rul23_proof.rs crates/aethelgard-ir/tests/rul23_proof.rs
trap 'rm -f crates/aethelgard-ir/tests/rul23_proof.rs' EXIT
AET_RUL23_DUMP="$out/hand.txt" cargo test -q --offline -p aethelgard-ir --test rul23_proof >/dev/null
files=$(rg --files -g '*.rs' crates/*/src | rg -v '(^|/)tests?\.rs$|/tests/' | rg -v '^crates/aethelgard-ir/src/family\.rs$' | sort)
for f in $files; do { rg -n -i -e "$TOK" "$f" || true; } | cut -d: -f1 | sed "s|^|$f:|"; done | LC_ALL=C sort > "$out/rg.txt"
LC_ALL=C sort "$out/hand.txt" > "$out/hand.sorted.txt"
echo "hand $(wc -l < "$out/hand.sorted.txt") rg $(wc -l < "$out/rg.txt")"
diff "$out/rg.txt" "$out/hand.sorted.txt" && echo IDENTICAL
