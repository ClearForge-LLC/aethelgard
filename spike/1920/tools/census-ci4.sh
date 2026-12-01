#!/usr/bin/env bash
# AET-WO-1920 (1): the census, CI-shaped (census-ci4.sh): as census.sh, each binary pinned to four CPUs by affinity (CPUSET,
# default 16-19; available_parallelism then reads 4, as on a 4-vCPU runner) at RUST_TEST_THREADS=THREADS (4).
# The census. Every test binary of the workspace and the bridge, one at a time, each in its own
# capped container (the pinned tools image, nice -n 10, swap 0 read back by capped-run), under the heavy-run lock
# (flock -o), sampled from the host by sample.py. Tests run as CI's shards run them: root in the image,
# --features aethelgard-cli/with-tools, --offline, CARGO_HOME and CARGO_TARGET_DIR as ci.yml's RUN sets them.
#
#   census.sh build                 the shared build (network on), as ci/shard.sh build_all
#   census.sh rows OUT              the rows, heaviest by the committed CI weights first: kind<TAB>name
#   census.sh run ROWS THREADS TAG  each row not yet done under K/TAG/<name>/ (resumable; a done row has result)
#
# TREE is a clean detached checkout; TGT the image's target directory. Neither is the builder's worktree.
set -euo pipefail
TREE=${TREE:-/scratch/forge/aet-1920-census}
TGT=${TGT:-/scratch/forge/target-1920-img}
K=${K:-$HOME/.cache/aet-1920/census}
LOCK=$HOME/.cache/aet-architect/full-suite.lock
HERE=$(cd "$(dirname "$0")" && pwd)
export XDG_RUNTIME_DIR=/run/user/$(id -u)
IMAGE=$(tr -d '[:space:]' <"$TREE/container/IMAGE")
mkdir -p "$K" "$TGT"

# Wait (never skip) until the host has the cap plus Furnace's 12 GiB floor free.
room() {
  local mem=$1 need avail
  need=$(( (12 + ${mem%G}) * 1024 * 1024 ))
  while :; do
    avail=$(awk '/MemAvailable/{print $2}' /proc/meminfo)
    [ "$avail" -lt "$need" ] || return 0
    echo "census: MemAvailable ${avail} kB < ${need} kB; waiting 60 s" >&2
    sleep 60
  done
}

# ctr DIR MEM NET THREADS CMD...: one measured container; DIR gets log, cap.log, samples.jsonl, meta.
# NOLOCK=1 (the build only: a compile, not a heavy test run) skips the heavy-run lock.
ctr() {
  local dir=$1 mem=$2 net=$3 threads=$4; shift 4
  mkdir -p "$dir"
  room "$mem"
  {
    echo "image=$IMAGE tree=$(git -C "$TREE" rev-parse HEAD) mem=$mem net=$net threads=$threads"
    echo "cmd: $*"
    echo "load_start=$(cut -d' ' -f1-3 /proc/loadavg)"
  } >"$dir/meta"
  local t0 t1 rc=0
  # flock -o: the lock's descriptor is not inherited by the container (CLAUDE.md, the two traps).
  local lk=(flock -o "$LOCK"); [ -z "${NOLOCK:-}" ] || lk=()
  "${lk[@]}" bash -c '
    dir=$1; shift; echo "lock_at=$(date -u +%FT%TZ)" >>"$dir/meta"; t0=$EPOCHREALTIME
    nice -n 10 "$HOME/bin/capped-run" --mem "$1" --tasks 8192 -- --rm --network "$2" \
      -v "$3":/repo -v "$4":/repo/target -w /repo \
      -e CARGO_HOME=/repo/target/cargo-home -e CARGO_TARGET_DIR=/repo/target \
      -e CARGO_BUILD_JOBS=6 -e RUST_TEST_THREADS="$5" "$6" taskset -c "${CPUSET:-16-19}" "${@:7}" >"$dir/log" 2>"$dir/cap.log" &
    cr=$!
    python3 -I "$HERE/sample.py" "$dir/cap.log" "$dir/samples.jsonl" &
    sp=$!
    wait $cr; rc=$?
    wait $sp
    echo "wall=$(echo "$EPOCHREALTIME - $t0" | bc)" >>"$dir/meta"
    exit $rc' _ "$dir" "$mem" "$net" "$TREE" "$TGT" "$threads" "$IMAGE" "$@" || rc=$?
  { echo "exit=$rc"; echo "load_end=$(cut -d' ' -f1-3 /proc/loadavg)"; echo "end=$(date -u +%FT%TZ)"; } >>"$dir/meta"
  return $rc
}
export HERE

build() {
  NOLOCK=1 ctr "$K/build" 16G pasta 6 bash -c '
    set -e
    cargo test --workspace --locked --features aethelgard-cli/with-tools --no-run
    cargo build --manifest-path bridge/Cargo.toml --locked
    cargo test --manifest-path bridge/Cargo.toml --locked --no-run'
}

rows() {
  local out=$1 meta
  meta=$(mktemp -p "$K"); trap 'rm -f "$meta"' RETURN
  (cd "$TREE" && cargo metadata --no-deps --format-version 1 --locked --offline) >"$meta"
  # Every test target by name, weighted by the committed CI weights (heaviest first), then units, doc, bridge.
  jq -r '.packages[] | .targets[] | select(.kind == ["test"]) | .name' "$meta" | sort -u >"$out.names"
  awk -F'\t' '
    FILENAME == ARGV[1] { if ($0 !~ /^#/ && NF == 3) { b = $1; sub(/^tests\//, "", b); sub(/[.]rs$/, "", b); w[b] += $3 } next }
    FILENAME == ARGV[2] { if ($0 !~ /^#/ && NF == 2) { b = $1; sub(/^tests\//, "", b); sub(/[.]rs$/, "", b); w[b] += $2 } next }
    { printf "%.1f\ttest\t%s\n", (($1 in w) ? w[$1] : 0), $1 }' \
    "$TREE/ci/test-weights.tsv" "$TREE/ci/colocate.tsv" "$out.names" | sort -t$'\t' -k1,1nr -k3,3 | cut -f2- >"$out"
  printf 'units\tunits\ndoc\tdoc\nbridge\tbridge\n' >>"$out"
  rm -f "$out.names"
  wc -l <"$out"
}

cmd_for() {
  local kind=$1 name=$2 F=(--locked --offline --features aethelgard-cli/with-tools)
  case $kind in
    test) echo cargo test --workspace "${F[@]}" --test "$name" ;;
    units) echo cargo test --workspace "${F[@]}" --lib --bins ;;
    doc) echo cargo test --workspace --locked --offline --doc ;;
    bridge) echo cargo test --manifest-path bridge/Cargo.toml --locked --offline ;;
  esac
}

run() {
  local rows=$1 threads=$2 tag=$3 kind name dir mem
  while IFS=$'\t' read -r kind name; do
    dir="$K/$tag/$name"
    [ ! -e "$dir/result" ] || continue
    rm -rf "$dir"
    mem=${MEM:-16G}
    case $name in supply_tier1 | supply_four_layer_tier1) mem=${MEM_SUPPLY:-28G} ;; esac
    echo "census: $(date -u +%T) $tag $name ($mem, $threads threads)" >&2
    # shellcheck disable=SC2046
    if ctr "$dir" "$mem" none "$threads" $(cmd_for "$kind" "$name"); then echo ok >"$dir/result"; else echo "fail $?" >"$dir/result"; fi
    zstd -q --rm -19 "$dir/log" 2>/dev/null || true
  done <"$rows"
}

c=${1:?usage: census.sh build | rows OUT | run ROWS THREADS TAG}; shift
case $c in build) build ;; rows) rows "$@" ;; run) run "$@" ;; *) exit 2 ;; esac
