#!/bin/bash
# AET-WO-2315 (from 4412's sh/capture.sh): one unmodified `simulate --foreign` by main's CLI, with the Renode process
# that loads the ELF captured (argv bytes, cwd, a copy of the CLI's tool scratch). The loop replays its setup.
# Usage (tools image): capture.sh NAME WINDOW INPUT   -> /cache/cap/NAME/
set -u
name=$1; w=$2; in=$3
O=/cache/cap/$name; rm -rf "$O"; mkdir -p "$O"
B=/cache/boards/s03; A=target/debug/aethelgard
(
  declare -A seen; n=0
  while :; do
    for c in /proc/[0-9]*/cmdline; do
      p=${c#/proc/}; p=${p%/cmdline}
      [ -n "${seen[$p]:-}" ] && continue
      grep -qa 'sysbus LoadELF' "$c" 2>/dev/null || continue
      seen[$p]=1; n=$((n + 1)); mkdir -p "$O/$n"
      cp "$c" "$O/$n/argv.bin"; readlink "/proc/$p/cwd" > "$O/$n/cwd.txt"
      cp -r --no-preserve=ownership "$(readlink "/proc/$p/cwd")" "$O/$n/tool" 2> "$O/$n/cp.err"
    done
    sleep 0.02
  done
) &
wp=$!
t0=$(date +%s.%N)
$A simulate --platform $B/gen/board/sentinel-03.foreign.repl --spec examples/sentinel-03.json --firmware $B/arducopter.elf \
  --foreign "$w" --input "$in" > "$O/verdict.json" 2> "$O/stderr.txt"
rc=$?; echo "simulate exit $rc wall $(awk -v a="$t0" -v b="$(date +%s.%N)" 'BEGIN{print b-a}')" > "$O/index.txt"
kill $wp
ls "$O" >> "$O/index.txt"
