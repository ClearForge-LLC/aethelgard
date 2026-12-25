#!/usr/bin/env bash
# AET-WO-4426 step 0 (4): the work order's cap model over runs.sh's jobs.tsv. Bash and awk (RUL-12).
# usage: spike/4426/cap.sh JOBS.tsv RUNS.tsv MINUTES...
# For each green code `ci` run, each tools shard's test step is capped at MINUTES (its job ends that much sooner), the
# aggregating `tools` job is moved to the last of what it waits on plus its own run time, and every other job, queue and
# prefix is kept. Prints the mean and median wall over the runs, uncapped and at each cap.
set -euo pipefail
export LC_ALL=C
jobs=$1 runs=$2; shift 2
for cap in none "$@"; do
  awk -F'\t' -v cap="$cap" '
    function t(s,  c) { gsub(/[-:TZ]/, " ", s); return mktime(s, 1) }
    FILENAME == ARGV[1] { if (FNR > 1 && $2 == "ci" && $8 == "code" && $7 == "success") { ok[$1] = 1; c0[$1] = t($9) } next }
    FNR == 1 || !($1 in ok) { next }
    { e = t($12); if ($8 ~ /^tools-shard / && cap != "none" && $15 != "" && $15 > cap * 60) e -= $15 - cap * 60
      if ($8 == "tools") { agg[$1] = $14; next }
      if (e > last[$1]) last[$1] = e }
    END { for (r in ok) { k++; w[k] = (last[r] + agg[r] - c0[r]) / 60; s += w[k] }
      n = asort(w); m = (n % 2) ? w[(n + 1) / 2] : (w[n / 2] + w[n / 2 + 1]) / 2
      printf "cap %-4s  %d runs  mean wall %.1f min  median %.1f\n", cap, n, s / n, m }' "$runs" "$jobs"
done
