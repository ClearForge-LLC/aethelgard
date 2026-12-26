#!/bin/bash
# The baseline's three batches in sequence (AET-WO-2316 §1); drive.sh posts each and waits 15 min after it.
D=/scratch/forge/aethelgard-2316/spike/2316/sh/drive.sh
bash $D base base-B1 1800 10000000000 1500 r01 r02 r03 r04 || exit
bash $D base base-B2 1800 10000000000 1500 r05 r06 r07 r08 || exit
bash $D base base-B3 1400 10000000000 1500 r09 r10 r11
