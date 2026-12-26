#!/usr/bin/env bash
# AET-WO-1325 step 0, row 1237: does `test_points`' document order move a committed board, and its margins?
# For each specification with test points: the declared order, the reversed order and 8 seeded shuffles
# (GNU shuf with a fixed random source per seed: `yes <seed>`). Each is emitted with BIN; `extract` runs on
# the declared order and on every order whose board differs from it, so the margins are compared too. Prints one line per order:
#   <spec> <order> <emit exit> <board sha256> <same as declared?> <extract exit> <each judged line: net=fF bound/fF declared>
#   reorder.sh BIN ROOT   (ROOT: an absent directory under /scratch/forge)
set -euo pipefail
bin=$1 root=$2
[ ! -e "$root" ] || { echo "reorder.sh: $root exists; refusing" >&2; exit 2; }
mkdir -p "$root"
repo=$(git rev-parse --show-toplevel)
for spec in examples/sentinel-01.json examples/sentinel-01-ext-bmp581.json \
  crates/aethelgard-cli/tests/fixtures/sentinel-01-bench.json examples/sentinel-03.json \
  crates/aethelgard-cli/tests/fixtures/sentinel-03-radio.json crates/aethelgard-cli/tests/fixtures/sentinel-03-unsplit.json; do
  name=$(basename "$spec" .json)
  n=$(jq '.test_points | length' "$repo/$spec")
  declared=
  for order in declared reversed 1 2 3 4 5 6 7 8; do
    case $order in
      declared) perm=$(seq 0 $((n - 1)) | paste -sd,) ;;
      reversed) perm=$(seq $((n - 1)) -1 0 | paste -sd,) ;;
      *) perm=$(seq 0 $((n - 1)) | shuf --random-source=<(yes "$order") | paste -sd,) ;;
    esac
    dir=$root/$name/$order
    mkdir -p "$dir"
    # the specification with its test_points permuted; nothing else touched (jq keeps every other key)
    jq --argjson p "[$perm]" '.test_points = [ .test_points as $t | $p[] | $t[.] ]' "$repo/$spec" >"$dir/spec.json"
    set +e
    "$bin" emit --file "$dir/spec.json" --out "$dir/out" >"$dir/emit.json" 2>/dev/null
    rc=$?
    set -e
    pcb=$(ls "$dir"/out/*.kicad_pcb 2>/dev/null || true)
    sha=-; same=-; xrc=-; lines=-
    if [ -n "$pcb" ]; then
      sha=$(sha256sum <"$pcb" | cut -c1-16)
      [ "$order" = declared ] && declared=$sha
      [ "$sha" = "$declared" ] && same=yes || same=no
      if [ "$order" = declared ] || [ "$same" = no ]; then
      set +e
      "$bin" extract --board "$pcb" --spec "$dir/spec.json" >"$dir/extract.json" 2>/dev/null
      xrc=$?
      set -e
      lines=$(jq -r '[.lines[]? | "\(.net)=\(.c_bound_femtofarads)/\(.declared_femtofarads)"] | join(" ")' "$dir/extract.json" 2>/dev/null || echo unreadable)
      fi
    fi
    printf '%s %s %s %s %s %s %s\n' "$name" "$order" "$rc" "$sha" "$same" "$xrc" "$lines"
  done
done
