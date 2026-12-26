#!/usr/bin/env bash
# AET-WO-5104 item 4, second pass (after run 1, 20:26Z): SIO CPUID (0xD0000000) is tagged 0 (core 0; run 1's
# 0xFFFFFFFF made every case take the core-1 path), and each case runs on the platform as written and with
# `enableTrustZone: true` (run 1: the bootrom's SAU writes were ignored, "CPU without TrustZone implemented").
# Per case: run 0.5 s; if uart0 wrote nothing, tag the last unmapped read 0xFFFFFFFF (a status poll waits for a
# bit to be set); if the same address stalls again, re-tag it 0 once. Up to MAX tags. out2/<case>.tags lists them.
set -uo pipefail
cd /work; mkdir -p out2
sed 's/    cpuType: "cortex-m33"/    cpuType: "cortex-m33"\n    enableTrustZone: true/' rp2350-min.repl > out2/rp2350-tz.repl
grep -c enableTrustZone out2/rp2350-tz.repl
MAX=${MAX:-16}
run_case() { # name, repl, load commands
  local name=$1 repl=$2 load=$3 i addr tags='sysbus Tag <0xD0000000 4> "SIO.CPUID" 0x0;' log uart
  : > out2/$name.tags
  for i in $(seq 0 $MAX); do
    log=out2/$name-$i.log; uart=out2/$name-$i.uart; rm -f "$uart"
    timeout 30 renode --disable-gui --console --plain -e "mach create \"rp\"; machine LoadPlatformDescription @/work/$repl; $tags sysbus.uart0 CreateFileBackend @/work/$uart true; $load emulation RunFor \"0.5\"; cpu PC; quit" > "$log" 2>&1
    echo "exit=$?" >> "$log"
    if [ -s "$uart" ]; then echo "$name: UART after $i tags: $(head -c 200 "$uart" | tr '\n' '|')"; return; fi
    # the last read no tag answers yet; else the last tagged one (a poll the tag's value does not satisfy)
    addr=$(grep -v '(tag:' "$log" | sed -nE 's/.*Read[A-Za-z]* from non existing peripheral at (0x[0-9a-fA-F]+).*/\1/p' | tail -1)
    [ -z "$addr" ] && addr=$(sed -nE 's/.*\(tag:.*Read[A-Za-z]* from non existing peripheral at (0x[0-9a-fA-F]+).*/\1/p' "$log" | tail -1)
    if [ -z "$addr" ]; then echo "$name: no UART, no unmapped read after $i tags; pc $(grep -oE '^0x[0-9a-fA-F]+' "$log" | tail -1); last: $(grep -E 'WARN|ERROR' "$log" | tail -1 | cut -c1-160)"; return; fi
    if grep -q "^$addr 0xFFFFFFFF$" out2/$name.tags && ! grep -q "^$addr 0x0$" out2/$name.tags; then
      echo "$addr 0x0" >> out2/$name.tags; tags="$tags sysbus Tag <$addr 4> \"t${i}z\" 0x0;"
    elif grep -q "^$addr " out2/$name.tags; then
      echo "$name: $addr stalls with 0xFFFFFFFF and 0, after $i tags"; return
    else
      echo "$addr 0xFFFFFFFF" >> out2/$name.tags; tags="$tags sysbus Tag <$addr 4> \"t$i\" 0xFFFFFFFF;"
    fi
  done
  echo "$name: no UART after $MAX tags"
}
H='sysbus LoadBinary @/work/hello_uart.bin 0x10000000; cpu VectorTableOffset 0x10000000; cpu SP 0x20082000; cpu PC 0x1000015b;'
R='sysbus LoadBinary @/work/bootrom-combined.bin 0x0;'
B='cpu VectorTableOffset 0x0; cpu SP 0xf0000000; cpu PC 0xa1;'
run_case hello-norom rp2350-min.repl "$H"
run_case hello-rom rp2350-min.repl "$R $H"
run_case hello-rom-tz out2/rp2350-tz.repl "$R $H"
run_case boot rp2350-min.repl "$R sysbus LoadBinary @/work/hello_uart.bin 0x10000000; $B"
run_case boot-tz out2/rp2350-tz.repl "$R sysbus LoadBinary @/work/hello_uart.bin 0x10000000; $B"
echo "== done"
