#!/bin/bash
# S1's batches (AET-WO-2316 §3: at most 4 a container), ending at the first S1 run whose verdict is not "same".
D=/scratch/forge/aethelgard-2316/spike/2316/sh/drive.sh T=$HOME/.cache/aet-2316/runs/tally.tsv
ok() { ! awk -F'\t' '$1 == "s1" && $15 != "same" { bad = 1 } END { exit !bad }' "$T"; }
bash $D s1 s1-B1 1600 10000000000 1500 r01 r02 r03 r04 && ok || exit
bash $D s1 s1-B2 1600 10000000000 1500 r05 r06 r07 r08 && ok || exit
bash $D s1 s1-B3 1200 10000000000 1500 r09 r10 r11
