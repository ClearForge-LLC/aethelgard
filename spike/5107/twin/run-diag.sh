#!/usr/bin/env bash
# AET-WO-5107 step 0: diagnose the fault after CPUID, changing nothing in the platform (5104's rp2350-min.repl,
# CPUID tagged 0 as in 5104's pass 2). Per case:
#   a) 1 ms with a PC execution trace, function names from the ELF's symbols, cpu and nvic logs at debug;
#   b) 0.5 s plain; after each run, the core registers, the SCB fault registers and the top of the stack.
set -uo pipefail
cd /work; mkdir -p out3
TAG='sysbus Tag <0xD0000000 4> "SIO.CPUID" 0x0;'
SYM='sysbus LoadSymbolsFrom @/work/hello_uart.elf;'
H='sysbus LoadBinary @/work/hello_uart.bin 0x10000000; cpu VectorTableOffset 0x10000000; cpu SP 0x20082000; cpu PC 0x1000015b;'
R='sysbus LoadBinary @/work/bootrom-combined.bin 0x0;'
# Printed in this order, each one value per line, safe reads first (an error may end the command chain):
# ICSR VTOR SHCSR CFSR HFSR MMFAR BFAR, then 16 stack words 0x20081FC0.., then PC SP LR, then r0 r1 r2 r3 r4 r12 r14 r15 r16 r25.
DUMP=""
for a in 0xE000ED04 0xE000ED08 0xE000ED24 0xE000ED28 0xE000ED2C 0xE000ED34 0xE000ED38; do DUMP="$DUMP sysbus ReadDoubleWord $a;"; done
for o in $(seq 0 4 60); do DUMP="$DUMP sysbus ReadDoubleWord $((0x20081FC0 + o)) ;"; done
DUMP="$DUMP cpu PC; cpu SP; cpu LR;"
for n in 0 1 2 3 4 12 14 15 16 25; do DUMP="$DUMP cpu GetRegister $n;"; done
run() { # name, repl, load, time, extra-before-run
  local name=$1 repl=$2 load=$3 t=$4 extra=$5
  timeout 90 renode --disable-gui --console --plain -e "mach create \"rp\"; machine LoadPlatformDescription @/work/$repl; $TAG sysbus.uart0 CreateFileBackend @/work/out3/$name.uart true; $load $extra emulation RunFor \"$t\"; $DUMP quit" > out3/$name.log 2>&1
  echo "exit=$?" >> out3/$name.log
  echo "$name: $(grep -c . out3/$name.log) log lines; trace $(wc -l < out3/$name.trace 2>/dev/null || echo 0) lines"
}
TR() { echo "sysbus LoadSymbolsFrom @/work/hello_uart.elf; cpu CreateExecutionTracing \"tr\" @/work/out3/$1.trace PC; cpu LogFunctionNames true; logLevel 0 cpu; logLevel 0 nvic;"; }
sed 's/    cpuType: "cortex-m33"/    cpuType: "cortex-m33"\n    enableTrustZone: true/' rp2350-min.repl > out3/rp2350-tz.repl
run norom rp2350-min.repl "$H" 0.5 ""
run rom rp2350-min.repl "$R $H" 0.5 ""
run norom-fn rp2350-min.repl "$H" 0.001 "sysbus LoadSymbolsFrom @/work/hello_uart.elf; cpu LogFunctionNames true; logLevel 0 cpu; logLevel 0 nvic;"
run norom-trace rp2350-min.repl "$H" 0.001 "$(TR norom-trace)"
run rom-trace rp2350-min.repl "$R $H" 0.001 "$(TR rom-trace)"
run boot-tz-trace out3/rp2350-tz.repl "$R sysbus LoadBinary @/work/hello_uart.bin 0x10000000; cpu VectorTableOffset 0x0; cpu SP 0xf0000000; cpu PC 0xa1;" 0.001 "$(TR boot-tz-trace)"
for f in out3/*.trace; do [ -f "$f" ] && { head -c 2000000 "$f" > "$f.head"; tail -n 300 "$f" > "$f.tail"; }; done
echo "== done"
