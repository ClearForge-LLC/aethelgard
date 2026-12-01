#!/bin/bash
# AET-WO-4417 (1): run one CLI command (stock, unpatched) inside the tools image, and capture every Renode process that
# loads an ELF: its argv bytes (/proc/<pid>/cmdline), environment, cwd, and a copy of the CLI's whole scratch (TMPDIR)
# taken as Renode starts, as Tviburi's spike/1150/harness/capture-foreign.sh does. The scratch lives at a fixed path,
# /cache/scr/NAME, so replay.sh can restore it at the same absolute path. Run by img.sh.
# AET-WO-4421: 4417's capture.sh with the CLI at $BIN (default /cache/target-4421/debug/aethelgard).
# Usage: capture.sh NAME -- aethelgard-args...
set -u
umask 022
name=$1; shift; [ "$1" = -- ] && shift
C=/cache/cap/$name; S=/cache/scr/$name
rm -rf "$C" "$S"; mkdir -p "$C" "$S"
(
  declare -A seen
  n=0
  while :; do
    for c in /proc/[0-9]*/cmdline; do
      p=${c#/proc/}; p=${p%/cmdline}
      [ -n "${seen[$p]:-}" ] && continue
      grep -qa 'sysbus LoadELF' "$c" 2>/dev/null || continue
      grep -qa -- '--console' "$c" 2>/dev/null || continue
      grep -qa -- 'aethelgard-internal-reaper' "$c" 2>/dev/null && continue
      seen[$p]=1
      n=$((n + 1))
      mkdir -p "$C/$n"
      cp "$c" "$C/$n/argv.bin"
      tr '\0' '\n' < "/proc/$p/environ" > "$C/$n/environ.txt" 2>/dev/null
      readlink "/proc/$p/cwd" > "$C/$n/cwd.txt"
      cp -r "$S" "$C/$n/scr" 2> "$C/$n/cp.err"
      echo "$n $p $(date +%s.%N) $(readlink /proc/$p/cwd)" >> "$C/index.txt"
    done
    sleep 0.02
  done
) &
w=$!
t0=$(date +%s.%N)
TMPDIR=$S "${BIN:-/cache/target-4421/debug/aethelgard}" "$@" > "$C/out.json" 2> "$C/err.txt"
rc=$?
t1=$(date +%s.%N)
kill $w
echo "rc=$rc wall_s=$(awk -v a=$t0 -v b=$t1 'BEGIN{printf "%.2f", b-a}') boots=$(wc -l < "$C/index.txt" 2>/dev/null || echo 0) load=$(cut -d' ' -f1-3 /proc/loadavg)" | tee "$C/cost.txt"
