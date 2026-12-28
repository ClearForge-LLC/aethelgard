#!/usr/bin/env bash
# AET-WO-5108 item 2 rehearsal, containers B and C, with --network none and the CLI container A built.
# B: ST's SVD and its licence at their image paths and container A's manifest at /TOOLS-MANIFEST, as the new image
# holds them: doctor (Renode binds to the new pin), simulate --platform on the v1.7 wrapper, and the hello with Renode
# run directly. C (argument "old"): the pinned image as it is: doctor (Renode binds to the previous pin).
set -uo pipefail
[ -e /run/.containerenv ] || { echo "rehearse-b.sh: not in a container; refusing" >&2; exit 2; }
k=${1:?new or old}; o=/w/out/$k; mkdir -p $o; B=/t/debug/aethelgard
step() { echo "== $1 $(date -u +%H:%M:%SZ)"; }
step network; (getent hosts keilpack.azureedge.net && echo RESOLVED) || echo "no name resolution (rc=$?)"
step inputs; sha256sum /TOOLS-MANIFEST $B; ls /opt/renode/platforms/cpus/STM32F405.svd* 2>&1
step doctor; $B doctor > $o/doctor.json 2>$o/doctor.err; echo rc=$?
python3 -I -c "import json,sys; v=json.load(open(sys.argv[1])); [print(l['tool'], 'bound', l.get('bound')) for l in v['tools']]" $o/doctor.json
[ $k = new ] || { step end; exit 0; }
step "simulate --platform"; $B simulate --platform /repo/spike/5108/stm32f4-st-v17.repl > $o/sim.json 2>$o/sim.err; echo rc=$?
python3 -I -c "import json,sys; v=json.load(open(sys.argv[1])); print(v['verdict'], v['tool'], 'cpus', v['machine']['cpus'], 'peripherals', len(v['machine']['peripherals']))" $o/sim.json; head -c 600 $o/sim.err
step "renode direct, the hello"; rm -f $o/uart.txt
timeout 120 renode --console --disable-xwt --plain -e "mach create; machine LoadPlatformDescription @/repo/spike/5108/stm32f4-st-v17.repl; sysbus LoadELF @/w/hello.elf; usart1 CreateFileBackend @$o/uart.txt true; start; sleep 2; pause; quit" > $o/renode.log 2>&1
echo rc=$?; grep -i 'error\|warn\|svd' $o/renode.log | head -5; echo uart:; cat $o/uart.txt; echo; sha256sum $o/uart.txt
step end
