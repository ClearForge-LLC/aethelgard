#!/bin/bash
# The 23:55Z throttled starts, as ruled at 01:00Z: E-cores only, two levels of 4 starts; level 2 only if level 1 never
# reaches cd94775a (branch.sh runs the first such start to 25 s and stops). Affinity read back inside each container.
I=/scratch/forge/aethelgard-2316/spike/2316/sh/img.sh O=~/.cache/aet-2316/kit
TAG=e12-B1 CPUS=8-19 bash $I tools 'grep Cpus_allowed_list /proc/self/status; bash /w/sh/branch.sh e12 r01 r02 r03 r04' > $O/e12.out 2>&1
grep -q 'rc=' $O/e12.out && exit 0
TAG=e2-B1 CPUS=8-9 bash $I tools 'grep Cpus_allowed_list /proc/self/status; bash /w/sh/branch.sh e2 r01 r02 r03 r04' > $O/e2.out 2>&1
