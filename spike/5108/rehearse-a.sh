#!/usr/bin/env bash
# AET-WO-5108 item 2 rehearsal, container A: the pinned image (8fa6db49) with the network. The Dockerfile's own new RUN
# instruction, read from /repo/container/Dockerfile and run as Docker runs it (sh -c); then the same text with a wrong
# pack hash and with a wrong SVD hash, each of which must fail naming its file; then the manifest the image build
# writes, checked against the new container/TOOLS; then the CLI, built plain (no stand-ins), for containers B and C.
set -uo pipefail
[ -e /run/.containerenv ] || { echo "rehearse-a.sh: not in a container; refusing" >&2; exit 2; }
o=/w/out; mkdir -p $o/files
step() { echo "== $1 $(date -u +%H:%M:%SZ)"; }
run=$(awk '/^RUN curl -fsSLo \/tmp\/stm32f4xx-dfp.pack/{f=1} f{print; if ($0 !~ /\\$/) exit}' /repo/container/Dockerfile | sed 's/\\$//' | tr '\n' ' ' | sed 's/^RUN //')
printf '%s\n' "$run" > $o/run.txt; sha256sum $o/run.txt
step "the RUN, as written"; sh -c "$run"; echo rc=$?
ls -la /opt/renode/platforms/cpus/STM32F405.svd*; sha256sum /opt/renode/platforms/cpus/STM32F405.svd*; ls /tmp/stm32f4xx-dfp.pack /tmp/dfp 2>&1 | head -2
cp -p /opt/renode/platforms/cpus/STM32F405.svd /opt/renode/platforms/cpus/STM32F405.svd.LICENSE-Apache-2.0 $o/files/
for plant in 345231106fe697df24bbe9133aeeec1b0383d7891c4adf4f47bbb8b478e9f2f0 6e23cd354ca99a617a4e743566c93b130b42326474dc520aec939decf0a97716; do
  bad=0${plant:1}; step "planted: $plant -> $bad"
  sh -c "${run//$plant/$bad}" > $o/plant-${plant:0:8}.log 2>&1; echo rc=$?; grep -i 'FAILED\|WARNING' $o/plant-${plant:0:8}.log
  rm -rf /tmp/stm32f4xx-dfp.pack /tmp/dfp
done
step "the manifest, written as the build writes it"; sh /repo/container/tool-manifest.sh write $o/TOOLS-MANIFEST-new; grep '^set ' $o/TOOLS-MANIFEST-new
grep -c '^file renode ' $o/TOOLS-MANIFEST-new; grep '^file renode .*STM32F405' $o/TOOLS-MANIFEST-new
step "checked against the new container/TOOLS"; sh /repo/container/tool-manifest.sh check $o/TOOLS-MANIFEST-new /repo/container/TOOLS; echo rc=$?
step "the CLI, plain"; cd /repo && cargo build --locked --offline -p aethelgard-cli 2>&1 | tail -2; ls -la /t/debug/aethelgard; sha256sum /t/debug/aethelgard
step end
