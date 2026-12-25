#!/usr/bin/env bash
# AET-WO-5102 INV-08: run one binary over every committed example spec and the solve fixtures (solve, emit, generate,
# generate hwdef, check speeds), and print each output file's sha256 against its exit code. The same list is taken
# with the base binary and with the new one; the two must be byte-identical. Committed boards/*, fab/* and verdict
# files are listed too, by their git blob sha.
set -uo pipefail
B=${1:?binary}; W=${2:?work dir}; R=$(git rev-parse --show-toplevel)
rm -rf "$W"; mkdir -p "$W"
specs=$(cd "$R" && git ls-files 'examples/*.json' 'crates/aethelgard-cli/tests/fixtures/solve/*.json' | sort)
for s in $specs; do
  n=$(echo "$s" | tr / _); d="$W/$n"; mkdir -p "$d"
  "$B" solve --file "$R/$s" > "$d/topology.json" 2>/dev/null; echo "$s solve exit $?"
  "$B" emit --file "$R/$s" --out "$d/emit" > /dev/null 2>&1; echo "$s emit exit $?"
  "$B" generate --spec "$R/$s" --out "$d/gen" > /dev/null 2>&1; echo "$s generate exit $?"
  "$B" check speeds --spec "$R/$s" > "$d/speeds.out" 2>/dev/null; echo "$s speeds exit $?"
  "$B" generate hwdef --topology "$d/topology.json" --out "$d/hwdef.dat" > /dev/null 2>&1; echo "$s hwdef exit $?"
done
(cd "$W" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum)
(cd "$R" && git ls-files -s boards fab | awk '{print $2, $4}'; git ls-files -s | grep -i verdict | awk '{print $2, $4}')
