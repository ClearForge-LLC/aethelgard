#!/bin/bash
# AET-WO-4421 (1) M4 + M5, run by img.sh. M4: each S03 capture (pass 1) replayed stock with the logging copy, and
# s03-arm also with main's model unchanged (the control). M5: 4417's R5 capture as (a) (SKIP="timer dma", HSE 16 MHz),
# guarded, with the logging copy, as TVI-WO-1300d's M1.
set -u
umask 022
for c in s03-arm s03-dshot s03-reboot; do MODEL=/kit/trace.cs bash /kit/sh/replay.sh $c-1 1 trace; done
bash /kit/sh/replay.sh s03-arm-1 1 main
SKIP="timer dma" HSE=16000000 MODEL=/kit/trace.cs bash /kit/sh/replay-guarded.sh r5 1 guarded a-hse-trace > /cache/m5.log 2>&1; tail -3 /cache/m5.log
python3 -I /kit/summ.py /cache/rep/s03-arm-1-1-trace /cache/rep/s03-arm-1-1-main /cache/rep/s03-dshot-1-1-trace /cache/rep/s03-reboot-1-1-trace /cache/rep/r5-1-a-hse-trace
