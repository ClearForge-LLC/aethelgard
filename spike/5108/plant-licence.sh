#!/usr/bin/env bash
# AET-WO-5108 review (2026-12-29T01:35Z): the third plant, as rehearse-a.sh plants the pack's and the SVD's hashes.
# The pinned image (8fa6db49) with the network runs the Dockerfile's new RUN, read from /repo/container/Dockerfile,
# with the licence's hash wrong. It must fail naming the licence's path, and install neither file.
set -uo pipefail
[ -e /run/.containerenv ] || { echo "plant-licence.sh: not in a container; refusing" >&2; exit 2; }
o=/w/out; mkdir -p $o
run=$(awk '/^RUN curl -fsSLo \/tmp\/stm32f4xx-dfp.pack/{f=1} f{print; if ($0 !~ /\\$/) exit}' /repo/container/Dockerfile | sed 's/\\$//' | tr '\n' ' ' | sed 's/^RUN //')
printf '%s\n' "$run" > $o/run.txt; sha256sum $o/run.txt
plant=c71d239df91726fc519c6eb72d318ec65820627232b2f796219e87dcf35d0ab4; bad=0${plant:1}
echo "== planted: $plant -> $bad $(date -u +%H:%M:%SZ)"
sh -c "${run//$plant/$bad}" > $o/plant-${plant:0:8}.log 2>&1; echo rc=$?; grep -i 'OK\|FAILED\|WARNING' $o/plant-${plant:0:8}.log
ls /opt/renode/platforms/cpus/STM32F405.svd* 2>&1
echo "== end $(date -u +%H:%M:%SZ)"
