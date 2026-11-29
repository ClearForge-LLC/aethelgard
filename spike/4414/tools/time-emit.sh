#!/bin/bash
# time-emit.sh <label> <tree> <binary> [taskset cpus]: one Sentinel-03 emit, timed; one TSV row
set -uo pipefail
label=$1 tree=$2 bin=$3 cpus=${4:-}
out=~/.cache/aet-4414/runs/$label
rm -rf "$out"; mkdir -p "$out"
cd ~/.cache/aet-4414/$tree
load0=$(cut -d' ' -f1 /proc/loadavg)
pre=()
[ -n "$cpus" ] && pre=(taskset -c "$cpus")
/usr/bin/time -f '%e %U %S %M' -o "$out/time" "${pre[@]}" nice -n 10 "$bin" emit --file examples/sentinel-03.json --out "$out/o" >"$out/stdout" 2>"$out/stderr"
code=$?
load1=$(cut -d' ' -f1 /proc/loadavg)
h=$(cd "$out/o" && sha256sum * | sha256sum | cut -c1-16)
printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$label" "$(date -u +%H:%M:%SZ)" "$code" "$(cat $out/time)" "$load0" "$load1" "$h" "$cpus" >> ~/.cache/aet-4414/runs.tsv
