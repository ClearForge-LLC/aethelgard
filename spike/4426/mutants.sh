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
I4a	ci/shard.sh	ci/test-shard.sh	if ($4 + 0 > lim) printf	if ($4 + 0 < lim) printf
I4b	ci/shard.sh	ci/test-shard.sh	lim = row * fct;	lim = row;
I4c	ci/shard.sh	ci/test-shard.sh	[ -f "$base/times.tsv" ] || die	[ -f "$base/times.tsv" ] || touch "$base/times.tsv" || die
I4d	ci/shard.sh	ci/test-shard.sh	[ -z "$o" ] || die	[ -z "$o" ] || true ||
I4e	ci/shard.sh	ci/test-shard.sh	if (($1 in lockb) && $4 + 0 < v + 0) v = $4	if (0) v = $4
I4f	ci/shard.sh	ci/test-shard.sh	id != "" { if (!(id in bt)	0 { if (!(id in bt)
I4g	ci/shard.sh	ci/test-shard.sh	up(m[k]) <= row + 0) return 0	up(m[k]) == row + 0) return 0
I4h	ci/shard.sh	ci/test-shard.sh	|| die "refit: $f: passed is not expected (a red run)"	|| true
I4i	ci/shard.sh	ci/test-shard.sh	|| die "refit: $f listed different tests from $first (refit runs of one list)"	|| true
I4j	ci/shard.sh	ci/test-shard.sh	[ -f "$f/times.tsv" ] || die "refit: $f left no times.tsv"	[ -f "$f/times.tsv" ] || continue
I1a	ci/shard.sh	ci/test-shard.sh	printf "%.6f\t%s\t%s\t%d\n", csec[bl[k]]	printf "%.6f\t%s\t%s\t%d\n", dflt
I1b	ci/shard.sh	ci/test-shard.sh	if ((eb[i] in cparted) && colo_id(eb[i], et[i]) == "")	if (0)
I1c	ci/shard.sh	ci/test-shard.sh	if ((f[1] "\t" nm[i]) in cmem) colo_bad(	if (0) colo_bad(
I1d	ci/shard.sh	ci/test-shard.sh	for (m in cmem) if (!(m in listed))	for (m in cmem) if (0)
I1e	ci/shard.sh	ci/test-shard.sh	if ((f[1] in cwhole) || (n == 2 && (f[1] in cparted))) colo_bad	if (0) colo_bad
I1f	ci/shard.sh	ci/test-shard.sh	colo_id($1, $2) == "" && !(($1 "\t" $2) in w)	!(($1 "\t" $2) in w)
I4k	ci/shard.sh	ci/test-shard.sh	bt[id] - b0[id] }	bt[id] }
I4l	ci/shard.sh	ci/test-shard.sh	[ -d "$f" ] || die "refit: $d holds no shard-$k	[ -d "$f" ] || break; : "refit: $d holds no shard-$k
I5a	ci/route.sh	ci/test-route.sh	if [ "$(sed -n 's/^class=//p' <<<"$res")" != docs ]; then echo "route: main push: the diff	if false; then echo "route: main push: the diff
I5b	ci/route.sh	ci/test-route.sh	or .conclusion != "success")	)
I5c	ci/route.sh	ci/test-route.sh	if [ "${PUSH_BEFORE:-}" != "$parent" ]; then	if false; then
I5d	ci/route.sh	ci/test-route.sh	if [ "$(git rev-list --parents -n 1 HEAD | wc -w)" -ne 2 ]; then echo "route: main push	if [ "$(git rev-list --parents -n 1 HEAD | wc -w)" -lt 2 ]; then echo "route: main push
I5e	ci/route.sh	ci/test-route.sh	"no ci push run on main at \($sha)"	""
I5f	ci/route.sh	ci/test-route.sh	select(.head_sha != $sha or 	select(
I5g	ci/route.sh	ci/test-route.sh	could not be read; unknown is code"; return; fi	could not be read; unknown is code"; fi
I5h	ci/route.sh	ci/test-route.sh	elif .total_count != (.workflow_runs | length) then	elif false then
I5i	ci/route.sh	ci/test-route.sh	<<<"$runs" 2>&1) || why="the answer is not a run list: ${why:0:120}"	<<<"$runs" 2>&1)
I5j	ci/route.sh	ci/test-route.sh	or .event != "push" or .head_branch != "main"	or false
I5k	ci/route.sh	ci/test-route.sh	or .path != ".github/workflows/ci.yml" 	or false 
I5l	ci/route.sh	ci/test-route.sh	if [ "$event" = push ] && [ "${GITHUB_REF:-}" = refs/heads/main ]; then	if [ "$event" = push ] || [ "$event" = workflow_dispatch ]; then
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
