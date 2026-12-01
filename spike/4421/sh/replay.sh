#!/bin/bash
# AET-WO-4421 (1): replay one capture.sh capture's Renode run in stock form (4417's replay.sh `stock` mode, no Tviburi),
# with the DMA model the capture loaded replaced by $MODEL when set, and $AET4421_TRACE passed to Renode (the logging
# copy appends every EN transition there). Run by img.sh. Writes /cache/rep/CAP-N-TAG/: console.txt, trace.txt, cost.txt.
# Usage: [MODEL=/kit/trace.cs] replay.sh CAP N TAG
set -u
cap=$1; n=$2; tag=$3
O=/cache/rep/$cap-$n-$tag; rm -rf "$O"; mkdir -p "$O"
rm -rf /cache/scr/$cap; mkdir -p /cache/scr/$cap; cp -r /cache/cap/$cap/$n/scr/. /cache/scr/$cap/
mapfile -d '' args < /cache/cap/$cap/$n/argv.bin
args=("${args[@]:1}")
d=""; for i in "${!args[@]}"; do [ "${args[$i]}" = "--config" ] && d=$(dirname "${args[$((i + 1))]}"); done
m=$(find /cache/scr/$cap -name AethelgardSTM32DMA.cs)
[ "$(printf '%s\n' "$m" | grep -c .)" = 1 ] || { echo "replay: not one DMA model in the capture: $m" >&2; exit 3; }
sha256sum "$m" > "$O/model-captured.sha256"
[ -z "${MODEL:-}" ] || cp "$MODEL" "$m"
sha256sum "$m" > "$O/model-run.sha256"
cd "$d"
fifo=$O/stdin.fifo; rm -f "$fifo"; mkfifo "$fifo"
( printf 'quit\n'; exec sleep 100000 ) > "$fifo" &
spid=$!
start=$(date +%s.%N)
env -i HOME="$d" TMPDIR="$d" DOTNET_EnableDiagnostics=0 DOTNET_EnableWriteXorExecute=0 AET4421_TRACE="$O/trace.txt" \
  /usr/local/bin/renode "${args[@]}" < "$fifo" > "$O/console.txt" 2>&1
rc=$?
kill $spid 2>/dev/null
wall=$(awk -v a=$start -v b=$(date +%s.%N) 'BEGIN{printf "%.2f", b-a}')
echo "cap=$cap n=$n tag=$tag rc=$rc wall_s=$wall model=$(cut -c1-16 "$O/model-run.sha256") trace_lines=$(wc -l < "$O/trace.txt" 2>/dev/null || echo 0)" | tee "$O/cost.txt"
