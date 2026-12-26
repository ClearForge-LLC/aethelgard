#!/bin/bash
# F-GROW (AET-WO-2316): one 25 s run of the unmodified capture, after S1's chain has ended; kill at 60 min.
while kill -0 2204104 2>/dev/null; do sleep 30; done
bash /scratch/forge/aethelgard-2316/spike/2316/sh/drive.sh grow grow-B1 1800 25000000000 3600 r01
