#!/usr/bin/env bash
# AET-WO-5104 item 4, inside the pinned tools image: /work holds rp2350-min.repl and the images, /work/out the logs.
# For each case: run 0.5 s of virtual time; if uart0 wrote nothing, read the log's last read of an unmapped
# address, tag that word 0xFFFFFFFF (every poll on this path waits for a bit to be set) and run again, up to
# MAX times. Each tag added is recorded in out/<case>.tags, in order.
set -uo pipefail
cd /work; mkdir -p out
echo "== survey"; command -v renode python3 mono; renode --version 2>&1 | head -3
RD=$(dirname "$(readlink -f "$(command -v renode)")"); echo "renode dir: $RD"
find / \( -iname '*rp2*' -o -iname '*m33*' \) -not -path '/proc/*' -not -path '/work/*' 2>/dev/null | head -10
sed -n '/^cpu:/,/^$/p;/^nvic:/,/^$/p' /opt/renode/platforms/cpus/stm32h7.repl 2>/dev/null | head -20
MAX=${MAX:-14}
run_case() { # name, load commands (one string)
  local name=$1 load=$2 i tags="" addr
  : > out/$name.tags
  for i in $(seq 0 $MAX); do
    local log=out/$name-$i.log uart=out/$name-$i.uart
    rm -f "$uart"
    timeout 120 renode --disable-gui --console --plain -e "mach create \"rp\"; machine LoadPlatformDescription @/work/rp2350-min.repl; $tags sysbus.uart0 CreateFileBackend @/work/$uart true; $load emulation RunFor \"0.5\"; cpu PC; cpu GetRegister 13; quit" > "$log" 2>&1
    echo "exit=$?" >> "$log"
    if [ -s "$uart" ]; then echo "$name: UART after $i tags: $(head -c 200 "$uart" | tr '\n' '|')"; return; fi
    addr=$(sed -nE 's/.*[Rr]ead[A-Za-z]* (from|on) non[- ]existing peripheral at (0x[0-9a-fA-F]+).*/\2/p' "$log" | tail -1)
    [ -z "$addr" ] && addr=$(grep -iE 'read' "$log" | grep -iE 'unhandled|unimplemented|non[- ]existing' | grep -oE 'at 0x[0-9a-fA-F]+' | tail -1 | cut -c4-)
    if [ -z "$addr" ]; then echo "$name: no UART and no unmapped read to tag after $i tags (pc: $(grep -oE '^0x[0-9a-fA-F]+' "$log" | tail -2 | tr '\n' ' '))"; return; fi
    if grep -qx "$addr" out/$name.tags; then echo "$name: $addr already tagged, still stuck after $i tags"; return; fi
    echo "$addr" >> out/$name.tags
    tags="$tags sysbus Tag <$addr 4> \"t$i\" 0xFFFFFFFF;"
  done
  echo "$name: no UART after $MAX tags"
}
run_case stub      "sysbus LoadBinary @/work/stub.bin 0x10000000; cpu VectorTableOffset 0x10000000; cpu SP 0x20001000; cpu PC 0x10000101;"
run_case hello-norom "sysbus LoadBinary @/work/hello_uart.bin 0x10000000; cpu VectorTableOffset 0x10000000; cpu SP 0x20082000; cpu PC 0x1000015b;"
run_case hello-rom   "sysbus LoadBinary @/work/bootrom-combined.bin 0x0; sysbus LoadBinary @/work/hello_uart.bin 0x10000000; cpu VectorTableOffset 0x10000000; cpu SP 0x20082000; cpu PC 0x1000015b;"
run_case boot        "sysbus LoadBinary @/work/bootrom-combined.bin 0x0; sysbus LoadBinary @/work/hello_uart.bin 0x10000000; cpu VectorTableOffset 0x0; cpu SP 0xf0000000; cpu PC 0xa1;"
echo "== done"
