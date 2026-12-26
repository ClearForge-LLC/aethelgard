#!/usr/bin/env bash
# AET-WO-4426 step 0 (4): the plan on the measured weights, with each block split as SPLITS says. Bash and awk (RUL-12).
#
# usage: spike/4426/plan.sh ENTRIES SPLITS OUTDIR N...
#   ENTRIES  a run's shard-0 entries.tsv (the full test list)
#   SPLITS   binary<TAB>part<TAB>seconds<TAB>names (space-separated). A part of one name is that test's row in
#            test-weights.tsv; a part of several is a block of them. Every test of a split binary must be in exactly one
#            part (refused otherwise); the binary's colocate.tsv row is dropped.
#   Other rows keep ci/test-weights.tsv and ci/colocate.tsv (REFIT RULE rows from SPLITS's measurements replace none of
#   them). A block part is modelled as a pseudo-binary `binary#part` in a copy of ENTRIES: ci/shard.sh assign keys a block
#   on its binary, so this is the block format item 1 would need, modelled without changing assign.
#   PLAN_ROWS (optional, a file): rows that replace today's, `w<TAB>binary<TAB>test<TAB>seconds` in test-weights.tsv or
#   `c<TAB>binary<TAB>seconds` in colocate.tsv, in both plans (the measured worst of a stale row).
# For each N: the planned seconds of the slowest shard and the mean, against today's plan.
set -euo pipefail
export LC_ALL=C
here=$(cd "$(dirname "$0")/../.." && pwd)
entries=$1 splits=$2 out=$3; shift 3
mkdir -p "$out"
TAB=$(printf '\t')
LOCKED='tests/board_tier2.rs tests/against_fab_tier2.rs tests/twin_tier2.rs'
awk -F'\t' -v sf="$splits" -v ew="$out/entries.tsv" -v ww="$out/weights.tsv" -v cw="$out/colocate.tsv" \
  -v wf="$here/ci/test-weights.tsv" -v cf="$here/ci/colocate.tsv" -v rf="${PLAN_ROWS:-/dev/null}" '
  function bad(m) { print "plan: " m > "/dev/stderr"; exit 1 }
  FILENAME == sf { if ($0 ~ /^#/ || $0 == "") next
    if (NF != 4) bad(sf ":" FNR ": want 4 fields")
    split($4, nm, " "); c = 0; for (i in nm) c++
    split_bin[$1] = 1
    for (i = 1; i <= c; i++) { k = $1 "\t" nm[i]; if (k in part) bad(nm[i] " is in two parts"); part[k] = $2; parts[$1 "\t" $2] = c; psec[$1 "\t" $2] = $3 }
    next }
  FILENAME == rf { if ($1 == "w") ow2[$2 "\t" $3] = $4; else if ($1 == "c") oc2[$2] = $3; else if ($0 !~ /^#/ && $0 != "") bad(rf ":" FNR ": want w or c"); next }
  FILENAME == wf { if ($0 ~ /^#/ || $0 == "") next; w[$1 "\t" $2] = (($1 "\t" $2) in ow2) ? ow2[$1 "\t" $2] : $3; next }
  FILENAME == cf { if ($0 ~ /^#/ || $0 == "") next; blk[$1] = ($1 in oc2) ? oc2[$1] : $2; next }
  { k = $2 "\t" $3
    if ($2 in split_bin) { if (!(k in part)) bad($2 " " $3 " is in no part"); seen[k] = 1
      p = part[k]; orig = $2
      if (parts[orig "\t" p] > 1) { $2 = orig "#" p; pb[$2] = psec[orig "\t" p] } else ow[k] = psec[orig "\t" p] }
    print $1 "\t" $2 "\t" $3 > ew }
  END {
    for (k in part) if (!(k in seen)) bad(k " is in a part but not in the list")
    for (k in w) { split(k, kk, "\t"); if (!(kk[1] in split_bin)) print k "\t" w[k] > ww }
    for (k in ow) print k "\t" ow[k] > ww
    for (b in blk) if (!(b in split_bin)) print b "\t" blk[b] > cw
    for (b in pb) print b "\t" pb[b] > cw }
' "${PLAN_ROWS:-/dev/null}" "$splits" "$here/ci/test-weights.tsv" "$here/ci/colocate.tsv" "$entries"
# Today's plan with the same replaced rows and no split.
awk -F'\t' -v rf="${PLAN_ROWS:-/dev/null}" -v ww="$out/base-weights.tsv" -v cw="$out/base-colocate.tsv" -v wf="$here/ci/test-weights.tsv" '
  FILENAME == rf { if ($1 == "w") ow2[$2 "\t" $3] = $4; else if ($1 == "c") oc2[$2] = $3; next }
  FILENAME == wf { if ($0 ~ /^#/ || $0 == "") next; print $1 "\t" $2 "\t" ((($1 "\t" $2) in ow2) ? ow2[$1 "\t" $2] : $3) > ww; next }
  { if ($0 ~ /^#/ || $0 == "") next; print $1 "\t" (($1 in oc2) ? oc2[$1] : $2) > cw }
' "${PLAN_ROWS:-/dev/null}" "$here/ci/test-weights.tsv" "$here/ci/colocate.tsv"
for n in "$@"; do
  for which in base split; do
    if [ "$which" = base ]; then w=$out/base-weights.tsv c=$out/base-colocate.tsv e=$entries
    else w=$out/weights.tsv c=$out/colocate.tsv e=$out/entries.tsv; fi
    bash "$here/ci/shard.sh" assign "$n" "$w" "$e" "$out/$which-$n" 37 "$c" "$LOCKED" >"$out/$which-$n.txt"
    awk -v n="$n" -v which="$which" '{ s = $(NF - 1) + 0; t += s; if (s > m) { m = s; at = $2 } }
      END { sub(/:$/, "", at); printf "%-5s N=%-3d slowest %5.0f s (shard %s)  mean %5.0f s\n", which, n, m, at, t / NR }' "$out/$which-$n.txt"
  done
done
