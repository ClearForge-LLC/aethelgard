#!/bin/bash
# S3′ (ruled 15:10Z): the unmodified capture with the container, and so Renode, pinned to host core 0 (CPUS=0);
# batches of 4, ending at the first S3′ run whose verdict is not "same". Kill at 25 min a run (WO §3).
export CPUS=0
D=/scratch/forge/aethelgard-2316/spike/2316/sh/drive.sh T=$HOME/.cache/aet-2316/runs/tally.tsv
ok() { ! awk -F'\t' '$1 == "s3p" && $15 != "same" { bad = 1 } END { exit !bad }' "$T"; }
bash $D s3p s3p-B1 3600 10000000000 1500 r01 r02 r03 r04 && ok || exit
bash $D s3p s3p-B2 3600 10000000000 1500 r05 r06 r07 r08 && ok || exit
bash $D s3p s3p-B3 2700 10000000000 1500 r09 r10 r11
