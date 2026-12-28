#!/usr/bin/env bash
# AET-WO-5108 Amendment 1 step 0, in the pinned image with --network none: the F405 hello on Renode run directly,
# with Antmicro's v1.5 mirror (5106's tree wrapper) and with ST's v1.7 (stm32f4-st-v17.repl), each SVD mounted
# read-only inside Renode's tree. Each wrapper runs twice: 5106's command, then with every peripheral access logged.
set -uo pipefail
[ -e /run/.containerenv ] || { echo "step0.sh: not in a container; refusing" >&2; exit 2; }
o=/w/out; mkdir -p $o
cp /repo/spike/5106/stm32f4-offline-tree.repl /w/v15.repl; cp /repo/spike/5108/stm32f4-st-v17.repl /w/v17.repl
step() { echo "== $1 $(date -u +%H:%M:%SZ)"; }
step network; (getent hosts dl.antmicro.com && echo "RESOLVED") || echo "no name resolution (rc=$?)"
step inputs; sha256sum /opt/renode/platforms/cpus/STM32F40x.svd.gz /opt/renode/platforms/cpus/STM32F405.svd /w/hello.elf /w/v15.repl /w/v17.repl
R=$(command -v renode)
for n in v15 v17; do
  for mode in plain traced; do
    t=""; [ $mode = traced ] && t="sysbus LogAllPeripheralsAccess true; "
    step "renode-direct $n $mode"; rm -f $o/uart-$n-$mode.txt
    timeout 120 $R --console --disable-xwt --plain -e "mach create; machine LoadPlatformDescription @/w/$n.repl; ${t}sysbus LoadELF @/w/hello.elf; usart1 CreateFileBackend @$o/uart-$n-$mode.txt true; start; sleep 2; pause; quit" > $o/renode-$n-$mode.log 2>&1
    echo rc=$?; grep -i 'error\|svd\|download' $o/renode-$n-$mode.log | head -6
    echo "uart:"; cat $o/uart-$n-$mode.txt 2>/dev/null; echo; sha256sum $o/uart-$n-$mode.txt 2>/dev/null
  done
done
step end
