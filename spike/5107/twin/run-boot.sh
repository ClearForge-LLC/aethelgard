#!/usr/bin/env bash
# AET-WO-5107: one container, every case, on spike/5107/rp2350.repl (mounted as /work, outputs in /work/out).
# A lock turn costs about an hour, so one run carries the platform probe, the two entries, the DCP question
# and the confound check from step 0. Per case it records: the UART bytes, the unique unmapped accesses with
# their PC, the nvic's fault lines, the final registers and (traced cases) the last PCs.
set -uo pipefail
cd /work; mkdir -p out
APP='sysbus LoadBinary @/work/in/hello_uart.bin 0x10000000;'
NODCP='sysbus LoadBinary @/work/in/hello_uart_nodcp.bin 0x10000000;'
STUB='sysbus LoadBinary @/work/in/stubrom.bin 0x0;'
A4='sysbus LoadBinary @/work/in/bootrom-combined.bin 0x0;'
# E1: crt0's own _enter_vtable_in_r0 with r0 = the app's vector table; crt0 writes VTOR and MSP itself.
E1='cpu SetRegister 0 0x10000000; cpu PC 0x1000014f;'
# E0: step 0's entry (the monitor sets VTOR, SP and PC), kept in case E1's SetRegister is refused.
E0='cpu VectorTableOffset 0x10000000; cpu SP 0x20082000; cpu PC 0x1000015b;'
LOGS='logLevel 0 nvic;'
DUMP='cpu PC; cpu SP; cpu LR; cpu GetRegister 0; cpu GetRegister 1; cpu GetRegister 2; cpu GetRegister 3; cpu GetRegister 4; cpu GetRegister 12;'
for a in 0xE000ED04 0xE000ED08 0xE000ED28 0xE000ED2C; do DUMP="$DUMP sysbus ReadDoubleWord $a;"; done
run() { # name, setup, time, traced (0/1)
  local name=$1 setup=$2 t=$3 traced=$4 extra=""
  [ "$traced" = 1 ] && extra="cpu CreateExecutionTracing \"tr\" @/work/out/$name.trace PC;"
  timeout 150 renode --disable-gui --console --plain -e "mach create \"rp\"; machine LoadPlatformDescription @/work/rp2350.repl; sysbus.uart0 CreateFileBackend @/work/out/$name.uart true; $setup $LOGS $extra emulation RunFor \"$t\"; $DUMP quit" > out/$name.log 2>&1
  echo "exit=$?" >> out/$name.log
  {
    echo "== $name"
    echo "uart: $(wc -c < out/$name.uart 2>/dev/null || echo none) bytes"; od -An -c out/$name.uart 2>/dev/null | head -4
    echo "unmapped (count, pc, access, address):"
    grep -oE '\[cpu: 0x[0-9A-Fa-f]+\] [A-Za-z]+ (from|to) non existing peripheral at 0x[0-9A-Fa-f]+' out/$name.log | sort | uniq -c | sort -rn | head -40
    echo "nvic / errors:"; grep -E 'nvic:|Lockup|rror|xception' out/$name.log | grep -v '^(monitor)' | sort | uniq -c | head -20
    echo "dump (PC SP LR r0 r1 r2 r3 r4 r12 ICSR VTOR CFSR HFSR):"; grep -E '^0x[0-9a-fA-F]+$' out/$name.log | tr '\n' ' '; echo
    if [ "$traced" = 1 ]; then echo "trace: $(wc -l < out/$name.trace) PCs; last 30:"; tail -30 out/$name.trace > out/$name.trace.tail; tr '\n' ' ' < out/$name.trace.tail; echo; fi
  } >> out/SUMMARY.txt
  echo "$name done"
}
: > out/SUMMARY.txt
# 0. The platform alone: the CLOCKS model through its aliases, and each constant stub.
#    Expected, in order: 1, 4, 2, 8, 1, 0x1fffffff, 0x80000000, 0x80000000, 0x80000000, 0x80, 0.
PROBE='sysbus ReadDoubleWord 0x40010038; sysbus WriteDoubleWord 0x40011030 2; sysbus ReadDoubleWord 0x40010038; sysbus ReadDoubleWord 0x40010030; sysbus WriteDoubleWord 0x40012030 1; sysbus ReadDoubleWord 0x40010038; sysbus WriteDoubleWord 0x40013030 3; sysbus ReadDoubleWord 0x40010038;'
PROBE="$PROBE sysbus ReadDoubleWord 0x40020008; sysbus ReadDoubleWord 0x40048004; sysbus ReadDoubleWord 0x40050000; sysbus ReadDoubleWord 0x40058000; sysbus ReadDoubleWord 0x400E0828; sysbus ReadDoubleWord 0xD0000000;"
timeout 60 renode --disable-gui --console --plain -e "mach create \"rp\"; machine LoadPlatformDescription @/work/rp2350.repl; $PROBE quit" > out/probe.log 2>&1
echo "exit=$?" >> out/probe.log
{ echo "== probe (expect 1 4 2 8 1 0x1fffffff 0x80000000 0x80000000 0x80000000 0x80 0x0)"; grep -E '^0x[0-9a-fA-F]+$' out/probe.log | tr '\n' ' '; echo; grep -iE 'rror|xception' out/probe.log | head -5; } >> out/SUMMARY.txt
# 1-2. The unmodified hello_uart, both entries. Expected: it stops at 0x10000f2c, the DCP instruction (mrc p4).
run hello-e1 "$STUB $APP $E1" 0.02 1
run hello-e0 "$STUB $APP $E0" 0.02 0
# 3. The same, with that one instruction skipped by a PC hook.
run hello-hook "$STUB $APP $E1 cpu AddHook 0x10000f2c \"self.PC = 0x10000f30\";" 0.02 1
# 4-5. hello_uart built with PICO_RUNTIME_SKIP_INIT_PER_CORE_ENABLE_COPROCESSORS=1: no DCP instruction at all.
run nodcp-e1 "$STUB $NODCP $E1" 0.02 1
run nodcp-e0 "$STUB $NODCP $E0" 0.02 0
# 6. Step 0's confound: the A4 bootrom answers the lookup, with CP7 enabled in CPACR first. Does CP7 execute?
run a4-cpacr "$A4 $NODCP sysbus WriteDoubleWord 0xE000ED88 0x0000C000; $E1" 0.02 1
echo "== done"
