#!/usr/bin/env bash
# AET-WO-5106 run 2, in the pinned image with --network none. Run 1 (twin.sh): the engine refused the /inputs and
# beside wrappers ("listed a CPU and also reported a load error"); its sandbox reads only Renode's own tree. Here:
# the SVD mounted read-only inside that tree (-tree), and no SVD (-nosvd), each through the engine and directly.
set -uo pipefail
[ -e /run/.containerenv ] || { echo "twin2.sh: not in a container; refusing" >&2; exit 2; }
o=/w/out; mkdir -p $o; cp /repo/spike/5106/stm32f4-offline-tree.repl /repo/spike/5106/stm32f4-offline-nosvd.repl /w/
step() { echo "== $1 $(date -u +%H:%M:%SZ)"; }
step network; (getent hosts dl.antmicro.com && echo "RESOLVED") || echo "no name resolution (rc=$?)"
step svd-in-tree; sha256sum /opt/renode/platforms/cpus/STM32F40x.svd.gz
R=$(command -v renode); B=/t/debug/aethelgard; ls -la $B || exit 1
for n in stm32f4-offline-tree stm32f4-offline-nosvd; do
  step "simulate-platform /w/$n.repl"; $B simulate --platform /w/$n.repl > $o/sim-$n.json 2>$o/sim-$n.err; echo rc=$?; head -c 1500 $o/sim-$n.json; echo
done
cp /w/out-run1/hello.elf $o/hello.elf; sha256sum $o/hello.elf
for n in stm32f4-offline-tree stm32f4-offline-nosvd; do
  step "renode-direct /w/$n.repl"; rm -f $o/uart-$n.txt
  timeout 120 $R --console --disable-xwt --plain -e "mach create; machine LoadPlatformDescription @/w/$n.repl; sysbus LoadELF @$o/hello.elf; usart1 CreateFileBackend @$o/uart-$n.txt true; start; sleep 2; pause; quit" > $o/renode-$n.log 2>&1
  echo rc=$?; grep -i 'error\|svd\|download' $o/renode-$n.log | head -6; echo "uart:"; cat $o/uart-$n.txt 2>/dev/null; echo; sha256sum $o/uart-$n.txt 2>/dev/null
done
step end
