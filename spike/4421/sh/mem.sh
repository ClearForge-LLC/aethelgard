#!/bin/bash
# AET-WO-4421 close-out, the 20:48Z ruling: the peak RSS of the twin's Renode tree, no code change. Run by img.sh
# (TAG=4421, REPO = the 4421 worktree), under the full-suite lock, one Renode at a time.
#   CLI rows: main's CLI (/cache/target-4421main, 7a510862, 2cdb7669) as it runs today, stdin held (run.rs); the figure
#     is the verdict's memory.peak_rss_kib, the reaper's own sample (tree VmRSS, every 100 ms) that the cap judges.
#   (a): 4417's guarded run (Tviburi USART guard, R5, SKIP="timer dma", HSE 16 MHz, enforcing) with the built model
#     (99de0e55), by replay-guarded.sh: the CLI cannot run a guarded boot (BootPlan.tviburi is None in production).
#     Its figure is replay-guarded.sh's sampler (Renode processes' VmRSS summed every 100 ms, stdin held as run.rs).
#   calibration: a stock replay of a main s03-arm capture by the same sampler, so (a) can be read against the CLI rows.
#   own: one own-firmware simulate at 100 ms (MAX_VIRTUAL_NS); the board probed first, once each, unmeasured.
# Rounds rotate the row order. LOAD (loadavg, MemAvailable) before each run. Usage: mem.sh [ROUNDS]
set -u
umask 022
rounds=${1:-5}
B=/cache/target-4421main/debug/aethelgard
sha256sum $B /cache/built-99de0e55.cs
elf=/cache/elf-ef6febf8/sentinel-03/arducopter.elf; s03=examples/sentinel-03.json
P3=/cache/gen/sentinel-03/board/sentinel-03.foreign.repl; IN=crates/aethelgard-cli/tests/fixtures/4412
peak() { python3 -I -c 'import json,sys; m=json.load(open(sys.argv[1])).get("memory") or {}; v=json.load(open(sys.argv[1])).get("verdict"); print(m.get("peak_rss_kib"), v)' "$1"; }
load() { echo "LOAD $1 $(cut -d' ' -f1-3 /proc/loadavg) mem_avail_mib=$(awk '/MemAvailable/ {print int($2/1024)}' /proc/meminfo)"; }
# The own-firmware board: generate, build and boot each committed own board once; the heaviest is measured.
G=/cache/genm; mkdir -p $G; own=; ownpeak=0
for s in sentinel-01 sentinel-02-bench sentinel-03; do
  [ -f $G/$s/fw.elf ] || { rm -rf $G/$s; $B generate --spec examples/$s.json --out $G/$s > $G/$s.gen.json 2>&1 \
    && $B build --crate $G/$s/board --out $G/$s/fw.elf > $G/$s.build.json 2>&1 || { echo "PROBE $s build failed"; continue; }; }
  plat=$(ls $G/$s/board/*.repl | grep -v foreign | head -1)
  $B simulate --spec examples/$s.json --platform "$plat" --firmware $G/$s/fw.elf --for 100ms > $G/$s.probe.json 2> $G/$s.probe.err
  set -- $(peak $G/$s.probe.json); echo "PROBE $s peak_rss_kib=$1 verdict=$2"
  [ "${1:-0}" != None ] && [ "$1" -gt "$ownpeak" ] && { ownpeak=$1; own=$s; }
done
echo "OWN $own"
row() { # kind round
  local k=$1 r=$2 n=mem-$1-$2; load $n
  case $k in
    a) SKIP="timer dma" HSE=16000000 MODEL=/cache/built-99de0e55.cs bash /kit/sh/replay-guarded.sh r5 1 guarded mem-a-$r > /dev/null 2>&1
       echo "MEM $n $(grep -o 'peak_tree_vmrss_kib=[0-9]*' /cache/rep/r5-1-mem-a-$r/cost.txt | cut -d= -f2) rc=$(grep -o ' rc=[0-9]*' /cache/rep/r5-1-mem-a-$r/cost.txt) sampler=replay";;
    cal) bash /kit/sh/replay-guarded.sh s03-arm-main-1 1 stock mem-cal-$r > /dev/null 2>&1
       echo "MEM $n $(grep -o 'peak_tree_vmrss_kib=[0-9]*' /cache/rep/s03-arm-main-1-1-mem-cal-$r/cost.txt | cut -d= -f2) rc=$(grep -o ' rc=[0-9]*' /cache/rep/s03-arm-main-1-1-mem-cal-$r/cost.txt) sampler=replay";;
    arm|dshot|reboot) local i; case $k in arm) i=armread12;; dshot) i=dshot12;; reboot) i=reboot12;; esac
       $B simulate --spec $s03 --platform $P3 --firmware $elf --foreign 12000ms --input $IN/$i.json > /cache/mem/$n.json 2> /cache/mem/$n.err
       echo "MEM $n $(peak /cache/mem/$n.json) sampler=reaper";;
    own) plat=$(ls $G/$own/board/*.repl | grep -v foreign | head -1)
       $B simulate --spec examples/$own.json --platform "$plat" --firmware $G/$own/fw.elf --for 100ms > /cache/mem/$n.json 2> /cache/mem/$n.err
       echo "MEM $n $(peak /cache/mem/$n.json) sampler=reaper board=$own";;
  esac
}
mkdir -p /cache/mem
kinds=(a cal arm dshot reboot own)
for r in $(seq 1 "$rounds"); do
  for j in 0 1 2 3 4 5; do row ${kinds[$(( (j + r - 1) % 6 ))]} $r; done
done
echo DONE
