#!/bin/bash
# AET-WO-2316 §3: one batch in one container (via img.sh, which holds the lock): runs of one setting from flight25b at
# 100 µs, CPUs as img.sh pins them. Each run is compared with the setting's first counted run: tracediff, trace_sha256
# and state_hash (§1). A setting's batch ends at the first run that differs; the baseline's never does (all 11 run).
# A kill (KILL_S of wall) or an error ends the batch. One line per run started goes to /cache/runs/tally.tsv.
# Usage: bash /w/sh/batch.sh SETTING BATCH END_NS KILL_S RUN...   (SETTING base runs the unmodified capture)
set -u
S=$1 B=$2 END=$3 KILL=$4; shift 4
D=/cache/runs/$S
CAP=/cache/cap/$S; [ "$S" = base ] && CAP=/cache/cap/cli12/2
BIN=/repo/target/aet2316/release
mkdir -p "$D"
T=/cache/runs/tally.tsv
[ -s "$T" ] || printf 'setting\tbatch\trun\tstart_utc\tload1\tavail_gib\twall_s\trc\ttrace_sha256\tstate_hash\treplay_ok\tend_reads\twoken\ttracediff_vs_first\tverdict\n' > "$T"
for R in "$@"; do
  [ -e "$D/$R" ] && { echo "$D/$R exists" >&2; exit 65; }
  start=$(date -u -Is) load=$(cut -d' ' -f1 /proc/loadavg) avail=$(awk '/MemAvailable/{print int($2/1048576)}' /proc/meminfo)
  AET_RESC=/run/user/$(id -u)/q.resc timeout -k 30 "$KILL" "$BIN/loop" "$D/$R" 100000 "$END" /cache/in/flight25b.json "$CAP" \
    > "$D/$R.out" 2>&1
  rc=$?
  j=$(tr -d ' \n' < "$D/$R/summary.json" 2>/dev/null)
  f() { grep -o "\"$1\":$2" <<< "$j" | head -1 | cut -d: -f2 | tr -d '"'; }
  sha=$(f trace_sha256 '"[0-9a-f]*"') st=$(f state_hash '"[0-9a-f]*"') ok=$(f replay_ok '[a-z]*') er=$(f end_reads '\[[0-9,]*\]')
  grep -h 'Thread has been woken up' "$D/$R/renode.log" 2>/dev/null | cut -c2-19 > "$D/$R/woken.txt"
  td=- verdict=error
  if [ "$rc" = 124 ] || [ "$rc" = 137 ]; then verdict=killed
  elif [ "$rc" = 0 ] && [ -n "$sha" ]; then
    [ -s "$D/first" ] || echo "$R $sha $st" > "$D/first"
    read -r R1 sha1 st1 < "$D/first"
    td=$("$BIN/tracediff" "$D/$R1/trace" "$D/$R/trace" | sed -n 2p)
    verdict=differs; [ "$td" = identical ] && [ "$sha $st" = "$sha1 $st1" ] && verdict=same
  fi
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$S" "$B" "$R" "$start" "$load" "$avail" \
    "$(f wall_s '[0-9.]*')" "$rc" "$sha" "$st" "$ok" "$er" "$(grep -c '' "$D/$R/woken.txt")" "$td" "$verdict" >> "$T"
  echo "$S $R rc=$rc $verdict ($td)"
  case $verdict in same) ;; differs) [ "$S" = base ] || exit 0;; *) exit 0;; esac
done
