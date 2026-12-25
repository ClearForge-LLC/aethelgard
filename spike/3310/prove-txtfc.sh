#!/usr/bin/env bash
# AET-WO-3310 F19: inside the pinned image, after build-txtfc.sh. Proves the generated SPI transfer harness on the TXTF
# fix's crate, then once on each of two mutants of the driver's closing IFCR word (EOTC alone, 0x08, as main had it;
# and EOTC|TXTFC|UDRC, 0x38). The fix must prove and both mutants must fail. Bash and sed only (RUL-12).
set -uo pipefail
cd /repo
A=$CARGO_TARGET_DIR/debug/aethelgard
H=spi1_transfer_is_bounded_and_ordered
good='r.write(TOKEN, Block::Spi1, 0x18, 0x00000018);'
prove() { # prove NAME CRATE
  "$A" prove --crate "$2" --harness "$H" > "/work/txtfc/prove-$1.json" 2> "/work/txtfc/prove-$1.err"
  echo "$1 exit $? $(grep -o '"verdict": *"[^"]*"\|"status": *"[^"]*"' "/work/txtfc/prove-$1.json" | head -2 | tr '\n' ' ')"
}
[ "$(grep -cF "$good" /work/txtfc/gen/board/src/board.rs)" = 1 ] || { echo "the fix's word is not in board.rs once" >&2; exit 1; }
prove fix /work/txtfc/gen/board
for w in 0x00000008 0x00000038; do
  m=/work/txtfc/mut-$w; rm -rf "$m"; cp -r /work/txtfc/gen/board "$m"
  sed -i "s/Block::Spi1, 0x18, 0x00000018);/Block::Spi1, 0x18, $w);/" "$m/src/board.rs"
  diff /work/txtfc/gen/board/src/board.rs "$m/src/board.rs" | grep -c '^[<>]' | xargs echo "mutant $w lines changed:"
  prove "mut-$w" "$m"
done
