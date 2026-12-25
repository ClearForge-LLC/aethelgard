#!/usr/bin/env bash
# AET-WO-4426: one mutant per guard this work order adds, each against the suite it lives in. Bash only (RUL-12).
#
# usage: spike/4426/mutants.sh [ID...]     from the repository root; with no ID, every mutant
# Each mutant replaces one exact text, which must occur exactly once in its file, runs its suite, and restores the file
# (from a copy, then `git diff --exit-code` on it). Killed: the suite exits nonzero and its log names a FAIL line.
# A mutant whose text is not found is an error, never a kill. Prints one line per mutant and the count killed.
set -uo pipefail
export LC_ALL=C
log=${MUTANT_LOG:-spike/4426/out/mutants.txt}
mkdir -p "$(dirname "$log")"
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT

# id<TAB>file<TAB>suite<TAB>old<TAB>new  (tab-separated: old and new are literal text and may hold `|`)
mutants() {
  cat <<'M'
I3a	ci/shard.sh	ci/test-shard.sh	cargo test --workspace "${FEATURES[@]}" --no-fail-fast -- --exact	cargo test --workspace "${FEATURES[@]}" -- --exact
I3b	ci/shard.sh	ci/test-shard.sh	cargo test "${BRIDGE[@]}" --no-fail-fast -- --exact	cargo test "${BRIDGE[@]}" -- --exact
I3c	ci/gates.sh	ci/test-shard.sh	cargo test --workspace --locked --no-fail-fast --lib --bins	cargo test --workspace --locked --lib --bins
I3d	ci/gates.sh	ci/test-shard.sh	cargo test --workspace --locked --no-fail-fast --doc	cargo test --workspace --locked --doc
I3e	ci/gates.sh	ci/test-shard.sh	--lib --bins "${args[@]}" || status=1	--lib --bins "${args[@]}"
M
}

killed=0 total=0
{ echo "## $(date -u +%Y-%m-%dT%H:%MZ) at $(git rev-parse --short HEAD)$(git diff --quiet || echo ' (uncommitted changes)')"; } >>"$log"
# The list is read first: a loop fed by a process substitution leaves its descriptor open in what it runs (step 0's fd 63).
mapfile -t lines < <(mutants)
for line in "${lines[@]}"; do
  [ -n "$line" ] || continue
  IFS=$'\t' read -r id file suite old new <<<"$line"
  [ -n "$new" ] || { echo "$id ERROR: want 5 tab-separated fields" | tee -a "$log"; continue; }
  if [ "$#" -gt 0 ]; then case " $* " in *" $id "*) ;; *) continue ;; esac; fi
  total=$((total + 1))
  cp "$file" "$tmp/orig"
  n=$(OLD=$old awk 'BEGIN { o = ENVIRON["OLD"] } { s = $0; while ((i = index(s, o)) > 0) { c++; s = substr(s, i + length(o)) } } END { print c + 0 }' "$file")
  if [ "$n" -ne 1 ]; then echo "$id ERROR: its text occurs $n times in $file" | tee -a "$log"; continue; fi
  OLD=$old NEW=$new awk 'BEGIN { o = ENVIRON["OLD"]; w = ENVIRON["NEW"] } { i = index($0, o); if (i) $0 = substr($0, 1, i - 1) w substr($0, i + length(o)); print }' "$tmp/orig" >"$file"
  bash "$suite" >"$tmp/out" 2>&1; st=$?
  cp "$tmp/orig" "$file"; touch "$file"
  git diff --quiet -- "$file" || { echo "$id ERROR: $file not restored" | tee -a "$log"; exit 1; }
  if [ "$st" -ne 0 ] && grep -q '^FAIL' "$tmp/out"; then
    killed=$((killed + 1)); echo "$id killed by $suite: $(grep -m1 '^FAIL' "$tmp/out" | cut -c1-200)" | tee -a "$log"
  else
    echo "$id SURVIVED ($suite exit $st)" | tee -a "$log"
  fi
done
echo "killed $killed of $total" | tee -a "$log"
