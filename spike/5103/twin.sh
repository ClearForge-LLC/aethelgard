#!/usr/bin/env bash
# AET-WO-5103 step 4, in the pinned image: /repo is the probe worktree, /runs the run directory, /t a target dir.
# 1. build the probe CLI; 2. build the generated F405 board's firmware (aethelgard build); 3. boot it through
# simulate --firmware on the platform generate emitted; 4. load Renode's stock F4 platform through simulate;
# 5. build a bare UART hello for the F405; 6. ask simulate to boot it on the stock F4 platform;
# 7. boot it on the stock F4 platform in Renode directly, the UART to a file (the witness).
set -uo pipefail
[ -e /run/.containerenv ] || { echo "twin.sh: not in a container; refusing" >&2; exit 2; }
cd /repo
o=/runs/twin; mkdir -p $o
step() { echo "== $1 $(date -u +%H:%M:%SZ)"; }
step cli; cargo build -q -p aethelgard-cli 2>&1 | tail -5; cargo build -q --manifest-path bridge/Cargo.toml 2>&1 | tail -5; ls -la /t/debug/aethelgard-bridge; B=/t/debug/aethelgard; ls -la $B || exit 1
step build; $B build --crate /runs/f405.gen/board --out $o/f405-generated.elf > $o/build.json 2>$o/build.err; echo rc=$?; head -c 600 $o/build.json; echo
step simulate-generated; $B simulate --platform /runs/f405.gen/board/sentinel-01.repl --firmware $o/f405-generated.elf --spec /runs/f405.json --for 20ms > $o/sim-generated.json 2>$o/sim-generated.err; echo rc=$?; head -c 1500 $o/sim-generated.json; echo
step simulate-stock-f4; $B simulate --platform @platforms/cpus/stm32f4.repl > $o/sim-stock-f4.json 2>$o/sim-stock-f4.err; echo rc=$?; head -c 1500 $o/sim-stock-f4.json; echo
ls /opt/renode*/platforms/cpus/ 2>/dev/null | grep -i 'stm32f4' ; find / -path /proc -prune -o -name 'stm32f4*.repl' -print 2>/dev/null | head
step hello; cd /runs/hello && rustc --edition 2021 --target thumbv7em-none-eabihf -C opt-level=s -C panic=abort -C link-arg=-Tlink.x -C link-arg=--nmagic --crate-type bin -o $o/hello.elf hello.rs 2>&1 | tail -5; ls -la $o/hello.elf; sha256sum $o/hello.elf; cd /repo
step simulate-hello-stock; $B simulate --platform @platforms/cpus/stm32f4.repl --firmware $o/hello.elf --spec /runs/f405.json --foreign 10ms > $o/sim-hello-stock.json 2>$o/sim-hello-stock.err; echo rc=$?; head -c 800 $o/sim-hello-stock.json; echo
step simulate-hello-generated; $B simulate --platform /runs/f405.gen/board/sentinel-01.repl --firmware $o/hello.elf --spec /runs/f405.json --foreign 10ms > $o/sim-hello-gen.json 2>$o/sim-hello-gen.err; echo rc=$?; head -c 1500 $o/sim-hello-gen.json; echo
step renode-direct; R=$(command -v renode); echo renode=$R
timeout 120 $R --console --disable-xwt --plain -e "mach create; machine LoadPlatformDescription @platforms/cpus/stm32f4.repl; sysbus LoadELF @$o/hello.elf; usart1 CreateFileBackend @$o/uart.txt true; start; sleep 2; pause; quit" > $o/renode-direct.log 2>&1; echo rc=$?; tail -5 $o/renode-direct.log; echo "uart:"; cat $o/uart.txt 2>/dev/null; sha256sum $o/uart.txt 2>/dev/null
step end
