#!/bin/bash
# AET-WO-2315: main's Sentinel-03 as CI builds it (.github/workflows/ardupilot-image.yml, the sentinel-03 row).
#   board.sh gen     (tools image)  solve + generate hwdef, held to the committed fixtures; generate the platform
#   board.sh build   (ardupilot image, ROOT=1)  CI's own container/ardupilot-build.sh boards sentinel-03
set -eu
B=/cache/boards/s03; A=target/debug/aethelgard; spec=examples/sentinel-03.json
mkdir -p $B/boards $B/out
case $1 in
  gen)
    $A solve --file $spec > $B/boards/sentinel-03.topology.json
    $A generate hwdef --topology $B/boards/sentinel-03.topology.json --out $B/boards/sentinel-03.hwdef.dat
    for x in hwdef.dat defaults.parm; do
      cmp $B/boards/sentinel-03.$x crates/aethelgard-hwdef/tests/fixtures/sentinel-03.$x && echo "held: $x"
    done
    rm -rf $B/gen; $A generate --spec $spec --out $B/gen > $B/generate.json
    sha256sum $spec $B/boards/* $B/gen/board/*.repl ;;
  build)
    ln -sfn $B/boards /boards; ln -sfn $B/out /out
    cd /opt/ardupilot && taskset -c 0-5 bash /repo/container/ardupilot-build.sh boards sentinel-03
    cp $B/out/sentinel-03/arducopter.elf $B/arducopter.elf
    sha256sum $B/arducopter.elf $B/out/sentinel-03/hwdef.h ;;
esac
