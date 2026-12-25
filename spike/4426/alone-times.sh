#!/usr/bin/env bash
# AET-WO-4426 step 0 (2, 3): the throwaway's alone and family times, from each shard's alone.log (75cd7649's THROWAWAY in
# ci/shard.sh run). Bash and awk (RUL-12).
#
# usage: spike/4426/alone-times.sh DIR...     each DIR a downloaded `shard-K` artifact holding alone.log
# One row per invocation: shard, kind, binary, the names (comma-separated), the binary's libtest `finished in` (the time:
# one name on one thread for `alone`, the family's names in one process at the default threads for `family`), the tests
# it ran and passed, cargo's exit, and the invocation's wall (its ALONE-END stamp less its ALONE-BEGIN, the 194 binaries'
# start-up included). An invocation whose binary printed no result, or ran a test count other than its names', is
# printed with `?` and named on stderr: refused, never read as a time.
set -euo pipefail
export LC_ALL=C
printf 'shard\tkind\tbinary\tnames\tfinished_s\tran\tpassed\trc\twall_s\tcpu\n'
for d in "$@"; do
  log=$d/alone.log
  [ -r "$log" ] || { echo "alone-times: no $log" >&2; continue; }
  k=${d##*shard-}; k=${k%%[!0-9]*}
  awk -v k="$k" -v lf="$log" '
    function out(  ok) { ok = (fin != "" && ran == want)
      if (!ok) printf "alone-times: %s: %s %s: %s\n", lf, kind, names, (fin == "" ? "no result from its binary" : "ran " ran " of " want) > "/dev/stderr"
      printf "%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%.1f\t%s\n", k, kind, bin, names, (ok ? fin : "?"), ran, pass, rc, endt - begt, cpu }
    { gsub(/\033\[[0-9;]*[A-Za-z]/, "") }
    /^model name/ { cpu = $0; sub(/^model name[ \t]*:[ \t]*/, "", cpu); gsub(/\t/, " ", cpu); next }
    /^ALONE-BEGIN / { kind = $2; bin = $3; names = $4; begt = $5; want = split(names, _n, ","); cur = ""; fin = ""; ran = 0; pass = 0; next }
    /^ALONE-END / { rc = $4; sub(/^rc=/, "", rc); endt = $5; out(); next }
    /^ +Running / { cur = $2; next }
    /^test result: / && cur == bin {
      p = $4 + 0; f = $6 + 0; ran = p + f; pass = p
      if (match($0, /finished in [0-9.]+s/)) { fin = substr($0, RSTART + 12, RLENGTH - 13) } }
  ' "$log"
done
