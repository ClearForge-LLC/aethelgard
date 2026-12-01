#!/usr/bin/env bash
# AET-WO-1920 (2): CLAUDE.md's tiered gate before a push, as one script, on Furnace. Bash, jq, git and awk (RUL-12).
#
#   prepush.sh [BASE]                  the gate, from the repository root. BASE (default: the merge base of HEAD and
#                                      origin/main) is what the change is measured against: a touched file is one the
#                                      working tree changes from BASE, committed or not, or an untracked one
#   prepush.sh touched META LIST BASE  the ci/tools-only.tsv rows (LIST) the change runs, `package<TAB>target` sorted:
#                                      every row of a package that owns a touched file, by `cargo metadata` (META)
#   prepush.sh locked BASE             the gate's body; only `prepush.sh [BASE]` runs it, under the lock
#
# The gate holds the heavy-run lock (PREPUSH_LOCK, default ~/.cache/aet-architect/full-suite.lock) with `flock -o`, so
# the lock's descriptor is not inherited: plain flock hands it to the tests, and adversarial_1300 then refuses
# SandboxUnavailable (AET-WO-1920's grounds). `locked` refuses unless the lock is held and its descriptor is not open.
# Steps, in order; the first that fails stops the gate:
#   host   the routing and every ci/ fixture test (route.sh check, test-route.sh, test-shard.sh, test-ceiling.sh,
#          test-prepush.sh): they need jq and zstd, which the tools image lacks
#   image  the shared build, network on (ci/shard.sh build), then with the network off: fmt and clippy for the
#          workspace and the bridge, clippy again with tier 2 (`with-tools`, as CI's shard 0), ci/shard.sh plan, and
#          `cargo test --locked --offline -p PKG --test TARGET` for each touched tools-only row
#   host   ci/gates.sh run: every test target but ci/tools-only.tsv's, as CI's `gates` job runs it
# A host step runs in a systemd user scope (MemoryMax PREPUSH_MEM, swap 0, both read back before it runs); an image step
# in the pinned image (container/IMAGE) through ~/bin/capped-run, which reads its own cap back. Both run under nice -n 10
# with CARGO_BUILD_JOBS=6 and RUST_TEST_THREADS=6, in their own target directories under target/prepush/ (the host's
# and the image's builds never share one). TMPDIR is unset for every step (AET-WO-1920 F4): the CLI's scratch then goes
# to its own private default for the uid it runs as, and no test depends on the caller's TMPDIR.
set -euo pipefail
export LC_ALL=C
# F4: nothing here, the steps included, reads the caller's TMPDIR.
unset TMPDIR
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
LOCK=${PREPUSH_LOCK:-$HOME/.cache/aet-architect/full-suite.lock}
MEM=${PREPUSH_MEM:-24G}

die() { echo "prepush: $*" >&2; exit 1; }

# The paths the working tree changes from BASE (both sides of a rename), and the untracked ones, one per line.
changed() {
  git -C "$root" diff --name-only --no-renames "$1" --
  git -C "$root" ls-files --others --exclude-standard
}

# touched META LIST BASE. A path belongs to the package whose directory holds it as `dir/`, the deepest one; a
# workspace-wide build input (the root Cargo.toml, Cargo.lock, rust-toolchain.toml, .cargo/) touches every package.
touched() {
  local meta=$1 list=$2 base=$3 pkgs paths
  [ -r "$meta" ] || die "cannot read $meta"
  [ -r "$list" ] || die "cannot read $list"
  pkgs=$(jq -r '.workspace_root as $w | .packages[] | "\(.name)\t\(.manifest_path | ltrimstr($w + "/") | rtrimstr("Cargo.toml"))"' "$meta") \
    || die "$meta is not cargo metadata"
  [ -n "$pkgs" ] || die "$meta lists no packages"
  paths=$(mktemp); trap 'rm -f "$paths"' RETURN
  changed "$base" >"$paths" || die "git cannot diff against $base"
  awk -F'\t' -v pkgs="$pkgs" -v pf="$paths" '
    BEGIN { n = split(pkgs, l, "\n"); for (i = 1; i <= n; i++) { split(l[i], f, "\t"); if (f[2] != "") dir[f[1]] = f[2] } }
    FILENAME == pf {
      if ($0 == "Cargo.toml" || $0 == "Cargo.lock" || $0 ~ /^rust-toolchain(\.toml)?$/ || $0 ~ /^\.cargo\//) { for (p in dir) hit[p] = 1; next }
      best = ""; len = 0
      for (p in dir) if (index($0, dir[p]) == 1 && length(dir[p]) > len) { best = p; len = length(dir[p]) }
      if (best != "") hit[best] = 1
      next }
    /^#/ || NF == 0 { next }
    NF != 2 { print "prepush: " FILENAME ": want package<TAB>target, line " FNR > "/dev/stderr"; failed = 1; exit 1 }
    !($1 in dir) { print "prepush: " FILENAME ": no workspace package " $1 ", line " FNR > "/dev/stderr"; failed = 1; exit 1 }
    $1 in hit { print $1 "\t" $2 }
    END { if (failed) exit 1 }' "$paths" "$list" | sort
}

# host CMD...: one host step in a capped user scope (TMPDIR is unset above).
host() {
  echo "prepush: host: $*" >&2
  env CARGO_TARGET_DIR="$root/target/prepush/host" CARGO_BUILD_JOBS=6 RUST_TEST_THREADS=6 \
    nice -n 10 systemd-run --user --scope -q -p MemoryMax="$MEM" -p MemorySwapMax=0 -- bash -c '
      d=/sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup)
      [ "$(cat "$d/memory.max")" != max ] && [ "$(cat "$d/memory.swap.max")" = 0 ] \
        || { echo "prepush: the host scope is not capped: memory.max $(cat "$d/memory.max"), swap $(cat "$d/memory.swap.max")" >&2; exit 97; }
      cd "$0" && exec "$@"' "$root" "$@"
}

# img NETWORK CMD...: one step in the pinned image, the checkout at /repo as CI's RUN mounts it, TMPDIR unset.
img() {
  local net=$1; shift
  echo "prepush: image ($net): $*" >&2
  nice -n 10 "$HOME/bin/capped-run" --mem "$MEM" --tasks 8192 -- --rm --network "$net" -v "$root":/repo -w /repo \
    -e CARGO_HOME=/repo/target/prepush/cargo-home -e CARGO_TARGET_DIR=/repo/target/prepush/image \
    -e CARGO_BUILD_JOBS=6 -e RUST_TEST_THREADS=6 "$image" env -u TMPDIR "$@"
}

locked() {
  local base=$1 fd meta rows pkg target
  # Held: a second, non-blocking lock on it is refused.
  if flock -n -o "$LOCK" true; then die "the lock $LOCK is not held: run ci/prepush.sh, which takes it"; fi
  # Not inherited: no descriptor of this process is the lock (plain flock would hand it on).
  for fd in /proc/$$/fd/*; do
    [ "$(readlink -f "$fd" 2>/dev/null)" != "$(readlink -f "$LOCK")" ] \
      || die "descriptor ${fd##*/} is the lock $LOCK: take it with flock -o, which does not hand it to the tests"
  done
  # Close every other descriptor above 2 (as CI's gates step does: the CLI refuses a tool call that inherits one).
  for fd in /proc/$$/fd/*; do fd=${fd##*/}; if [ "$fd" -gt 2 ]; then eval "exec $fd>&-"; fi; done
  image=$(tr -d '[:space:]' <"$root/container/IMAGE")
  [ -n "$image" ] || die "container/IMAGE is empty"
  meta=$(mktemp); trap 'rm -f "$meta"' RETURN
  (cd "$root" && cargo metadata --no-deps --format-version 1 --locked --offline) >"$meta" || die "cargo metadata failed"
  rows=$(touched "$meta" "$root/ci/tools-only.tsv" "$base")
  echo "prepush: base $(git -C "$root" rev-parse --short=8 "$base"), head $(git -C "$root" rev-parse --short=8 HEAD); tools-only rows the change runs: $(grep -c . <<<"$rows" || true)" >&2

  host bash ci/route.sh check ci/docs-tests.tsv
  for t in route shard ceiling prepush; do host bash "ci/test-$t.sh"; done
  img pasta bash ci/shard.sh build
  img none cargo fmt --all -- --check
  img none cargo fmt --manifest-path bridge/Cargo.toml -- --check
  img none cargo clippy --workspace --all-targets --locked --offline -- -D warnings
  img none cargo clippy --workspace --all-targets --locked --offline --features aethelgard-cli/with-tools -- -D warnings
  img none cargo clippy --manifest-path bridge/Cargo.toml --all-targets --locked --offline -- -D warnings
  img none bash ci/shard.sh plan target/prepush/plan
  while IFS=$'\t' read -r pkg target; do
    [ -z "$pkg" ] || img none cargo test --locked --offline -p "$pkg" --test "$target"
  done <<<"$rows"
  host bash ci/gates.sh run
  echo "prepush: every step passed" >&2
}

case ${1:-} in
  touched) shift; touched "$@" ;;
  locked) shift; locked "${1:?usage: prepush.sh locked BASE}" ;;
  -* ) echo "usage: prepush.sh [BASE] | touched META LIST BASE" >&2; exit 2 ;;
  *)
    base=${1:-$(git -C "$root" merge-base HEAD origin/main)} || die "no merge base with origin/main: fetch it, or name BASE"
    git -C "$root" rev-parse --verify -q "$base^{commit}" >/dev/null || die "BASE $base is not a commit"
    mkdir -p "$(dirname "$LOCK")"
    exec flock -o "$LOCK" bash "$0" locked "$base" ;;
esac
