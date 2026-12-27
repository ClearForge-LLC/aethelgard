#!/usr/bin/env bash
# AET-WO-5106, in the pinned image with --network none: /repo is this branch, /inputs the pinned SVD (read-only),
# /w the run directory, /t a target dir, /ch CARGO_HOME. Each step prints its command's exit code and answer.
set -uo pipefail
[ -e /run/.containerenv ] || { echo "twin.sh: not in a container; refusing" >&2; exit 2; }
o=/w/out; mkdir -p $o /w/beside; cp /inputs/STM32F40x.svd.gz /w/beside/; cp /repo/spike/5106/*.repl /w/
step() { echo "== $1 $(date -u +%H:%M:%SZ)"; }
step network; (getent hosts dl.antmicro.com && echo "RESOLVED") || echo "no name resolution (rc=$?)"; cat /proc/net/route | wc -l
step svd; sha256sum /inputs/STM32F40x.svd.gz /w/beside/STM32F40x.svd.gz
R=$(command -v renode); step renode-version; $R --version 2>&1 | head -3
step cli; cd /repo && cargo build -q --offline --locked -p aethelgard-cli 2>&1 | tail -5; B=/t/debug/aethelgard; ls -la $B || exit 1
step validate-f405; $B validate --file /repo/spike/5103/runs/f405.json > $o/validate-f405.json 2>&1; echo rc=$?; head -c 600 $o/validate-f405.json; echo
for p in @platforms/cpus/stm32f4.repl /w/stm32f4-offline-inputs.repl /w/stm32f4-offline-beside.repl; do
  n=$(basename $p .repl); step "simulate-platform $p"
  $B simulate --platform $p > $o/sim-$n.json 2>$o/sim-$n.err; echo rc=$?; head -c 1200 $o/sim-$n.json; echo
done
step hello; cd /repo/spike/5103/hello && rustc --edition 2021 --target thumbv7em-none-eabihf -C opt-level=s -C panic=abort -C link-arg=-Tlink.x -C link-arg=--nmagic --crate-type bin -o $o/hello.elf hello.rs 2>&1 | tail -5; sha256sum $o/hello.elf
for p in @platforms/cpus/stm32f4.repl @/w/stm32f4-offline-inputs.repl; do
  n=$(basename $p .repl); step "renode-direct $p"
  rm -f $o/uart-$n.txt
  timeout 120 $R --console --disable-xwt --plain -e "mach create; machine LoadPlatformDescription $p; sysbus LoadELF @$o/hello.elf; usart1 CreateFileBackend @$o/uart-$n.txt true; start; sleep 2; pause; quit" > $o/renode-$n.log 2>&1
  echo rc=$?; grep -i 'error\|svd\|download\|warning' $o/renode-$n.log | head -6; echo "uart:"; cat $o/uart-$n.txt 2>/dev/null; echo; sha256sum $o/uart-$n.txt 2>/dev/null
done
step end
