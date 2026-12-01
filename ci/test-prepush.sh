#!/usr/bin/env bash
# AET-WO-1920 (2): ci/prepush.sh picks a touched crate's tools-only targets and no others, refuses to run without the
# lock or with its descriptor inherited, runs the host steps on the host and the image steps in the image, and unsets
# TMPDIR for every step. Scratch git repositories and stub runners only; no cargo, no image, no real lock.
set -uo pipefail
export LC_ALL=C
here=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { echo "PASS $1"; }
bad() { echo "FAIL $1"; fail=1; }
git_() { git -c user.name=t -c user.email=t@t -c init.defaultBranch=main -c commit.gpgsign=false "$@"; }

# A workspace of three packages: one whose name prefixes another's directory (the tb-3/tb-39 trap), and a nested one.
r=$tmp/repo
mkdir -p "$r/ci" "$r/container" "$r/crates/cli/tests" "$r/crates/cli-x/src" "$r/crates/cli-notes" "$r/crates/eda/src" "$r/crates/eda/sub/src" \
  "$r/crates/z/src" "$r/crates/z/a/src" "$r/docs"
cp "$here/prepush.sh" "$r/ci/"
# The fixture tests the gate runs, by name (their bodies never run here).
for t in route shard ceiling prepush; do : >"$r/ci/test-$t.sh"; done
echo "example.invalid/tools@sha256:0" >"$r/container/IMAGE"
for f in crates/cli/tests/a.rs crates/cli-x/src/lib.rs crates/cli-notes/n.txt crates/eda/src/lib.rs crates/eda/sub/src/lib.rs \
  crates/z/src/lib.rs crates/z/a/src/lib.rs "crates/cli-x/src/naïve.rs" docs/notes.md Cargo.lock; do
  echo 1 >"$r/$f"
done
printf 'cli\talpha_tier1\ncli\tbeta_tier1\n# a comment\n\ncli-x\tgamma\neda\tepsilon\neda-sub\tdelta\ninner\teta\nz\ttheta\n' >"$r/ci/tools-only.tsv"
# cli depends on eda (and on a path crate outside the workspace, which is no package here); eda on z; z on inner:
# a chain four long, so one pass in any order of the packages cannot reach its end. The two nested pairs are listed
# in an order, and named so, that gawk and mawk each iterate one pair parent first and the other child first: "the
# deepest" is then no accident of either awk's order.
jq -n --arg w "$r" '{workspace_root: $w, packages: [
  {name: "cli", manifest_path: "\($w)/crates/cli/Cargo.toml",
   dependencies: [{name: "eda", path: "\($w)/crates/eda"}, {name: "serde", path: null}, {name: "outside", path: "/elsewhere"}]},
  {name: "cli-x", manifest_path: "\($w)/crates/cli-x/Cargo.toml", dependencies: []},
  {name: "eda", manifest_path: "\($w)/crates/eda/Cargo.toml", dependencies: [{name: "z", path: "\($w)/crates/z"}]},
  {name: "eda-sub", manifest_path: "\($w)/crates/eda/sub/Cargo.toml", dependencies: []},
  {name: "inner", manifest_path: "\($w)/crates/z/a/Cargo.toml", dependencies: []},
  {name: "z", manifest_path: "\($w)/crates/z/Cargo.toml", dependencies: [{name: "inner", path: "\($w)/crates/z/a"}]}]}' >"$tmp/meta.json"
git_ -C "$r" init -q && git_ -C "$r" add -A && git_ -C "$r" commit -qm base
base=$(git -C "$r" rev-parse HEAD)

# rows FILE...: append to each, then the rows touched picks, `;`-joined; the tree is reset after.
rows() {
  local f
  for f in "$@"; do echo 2 >>"$r/$f"; done
  bash "$r/ci/prepush.sh" touched "$tmp/meta.json" "$r/ci/tools-only.tsv" "$base" 2>&1 | tr '\t\n' ' ;'
  git -C "$r" checkout -q -- . && git -C "$r" clean -qfd
}
want() { local name=$1 expect=$2; shift 2; local got; got=$(rows "$@"); [ "$got" = "$expect" ] && ok "$name" || bad "$name: got '$got', want '$expect'"; }

echo "== which tools-only targets a change runs"
want "a file in cli runs cli's rows alone" "cli alpha_tier1;cli beta_tier1;" crates/cli/tests/a.rs
want "an untracked path git would quote (a byte outside ASCII) is still its package's" "cli alpha_tier1;cli beta_tier1;" "crates/cli/tests/café x.rs"
want "a changed path git would quote is still its package's" "cli-x gamma;" "crates/cli-x/src/naïve.rs"
want "a file in cli-x is not cli's (a directory matches only as dir/)" "cli-x gamma;" crates/cli-x/src/lib.rs
want "a file under no package's dir/ runs none (crates/cli-notes is not crates/cli/)" "" crates/cli-notes/n.txt
want "a file in a nested package is the nested one's, not its parent's" "eda-sub delta;" crates/eda/sub/src/lib.rs
want "the same, the other way round by name (and its dependents', to the chain's end)" "cli alpha_tier1;cli beta_tier1;eda epsilon;inner eta;z theta;" crates/z/a/src/lib.rs
want "a dependency's file runs its own rows and its dependents' (cli depends on eda)" "cli alpha_tier1;cli beta_tier1;eda epsilon;" crates/eda/src/lib.rs
want "and its dependents' dependents (cli on eda on z)" "cli alpha_tier1;cli beta_tier1;eda epsilon;z theta;" crates/z/src/lib.rs
want "a document runs none" "" docs/notes.md
want "Cargo.lock touches every package" "cli alpha_tier1;cli beta_tier1;cli-x gamma;eda epsilon;eda-sub delta;inner eta;z theta;" Cargo.lock
want "no change runs none" ""
# Committed since BASE, and untracked, both count.
echo 2 >>"$r/crates/cli-x/src/lib.rs"; git_ -C "$r" commit -qam later
echo new >"$r/crates/eda/sub/src/new.rs"
got=$(bash "$r/ci/prepush.sh" touched "$tmp/meta.json" "$r/ci/tools-only.tsv" "$base" | tr '\t\n' ' ;')
[ "$got" = "cli-x gamma;eda-sub delta;" ] && ok "a committed change and an untracked file both count" || bad "committed and untracked: '$got'"
rm -f "$r/crates/eda/sub/src/new.rs"; git -C "$r" reset -q --hard "$base"
# Fail closed on the list.
printf 'cli\talpha_tier1\nnone\tzeta\n' >"$tmp/bad.tsv"
if bash "$r/ci/prepush.sh" touched "$tmp/meta.json" "$tmp/bad.tsv" "$base" >"$tmp/out" 2>&1; then bad "a row naming no package: accepted"
elif grep -q 'no workspace package none' "$tmp/out"; then ok "a row naming no package is refused by name"; else bad "a row naming no package: $(head -1 "$tmp/out")"; fi
printf 'cli alpha_tier1\n' >"$tmp/bad.tsv"
if bash "$r/ci/prepush.sh" touched "$tmp/meta.json" "$tmp/bad.tsv" "$base" >"$tmp/out" 2>&1; then bad "a malformed row: accepted"
elif grep -q 'want package<TAB>target, line 1' "$tmp/out"; then ok "a malformed row is refused by line"; else bad "a malformed row: $(head -1 "$tmp/out")"; fi

echo "== the lock"
export PREPUSH_LOCK=$tmp/lock
if bash "$r/ci/prepush.sh" locked "$base" >"$tmp/out" 2>&1; then bad "locked with no lock: accepted"
elif grep -q 'is not held' "$tmp/out"; then ok "the gate's body refuses to run without the lock"; else bad "no lock: $(head -1 "$tmp/out")"; fi
# Another process holds it: a subshell that takes it and becomes `sleep`, so killing that one pid frees it.
( flock 9 && exec sleep 60 ) 9>"$PREPUSH_LOCK" </dev/null >/dev/null 2>&1 &
holder=$!
for _ in $(seq 50); do flock -n -o "$PREPUSH_LOCK" true || break; sleep 0.1; done
if bash "$r/ci/prepush.sh" locked "$base" >"$tmp/out" 2>&1; then bad "locked while another process holds the lock: accepted"
elif grep -q 'is not held by this run' "$tmp/out"; then ok "the lock held by another process is not this run's"; else bad "another holder: $(head -1 "$tmp/out")"; fi
kill "$holder"; wait "$holder" 2>/dev/null
if flock "$PREPUSH_LOCK" bash "$r/ci/prepush.sh" locked "$base" >"$tmp/out" 2>&1; then bad "plain flock: accepted"
elif grep -q 'take it with flock -o' "$tmp/out"; then ok "the lock's descriptor inherited (plain flock) is refused"; else bad "plain flock: $(head -1 "$tmp/out")"; fi

echo "== the steps"
# Stubs: systemd-run (host) and ~/bin/capped-run (image) log their argv, the environment and descriptors they see,
# and run nothing; cargo answers `metadata` alone.
s=$tmp/stub; mkdir -p "$s/bin" "$s/home/bin"
cat >"$s/bin/systemd-run" <<'EOS'
#!/usr/bin/env bash
# Its own descriptors above 2 but bash's script descriptor (255): an inherited lock would be one.
fds=$(for f in /proc/$BASHPID/fd/*; do n=${f##*/}; [ "$n" -le 2 ] || [ "$n" = 255 ] || readlink "$f"; done | tr '\n' ' ')
args="$*"
printf 'HOST XDG=%s TMPDIR=%s TGT=%s JOBS=%s FDS=[%s] %s\n' "${XDG_RUNTIME_DIR-unset}" "${TMPDIR-unset}" "$CARGO_TARGET_DIR" "$CARGO_BUILD_JOBS" "$fds" "${args//$'\n'/ }" >>"$STEPLOG"
EOS
cat >"$s/home/bin/capped-run" <<'EOS'
#!/usr/bin/env bash
printf 'IMAGE %s\n' "$*" >>"$STEPLOG"
EOS
cat >"$s/bin/cargo" <<'EOS'
#!/usr/bin/env bash
[ "$1" = metadata ] && exec cat "$META"
echo "cargo $* ran on the host" >>"$STEPLOG"; exit 1
EOS
chmod +x "$s/bin/systemd-run" "$s/home/bin/capped-run" "$s/bin/cargo"
export STEPLOG=$tmp/steps.log META=$tmp/meta.json
: >"$STEPLOG"
echo 2 >>"$r/crates/cli/tests/a.rs"
# The caller has a TMPDIR of its own and holds a descriptor open (7): neither reaches a step.
mkdir -p "$tmp/callers-tmp"
if env -u XDG_RUNTIME_DIR HOME="$s/home" PATH="$s/bin:$PATH" TMPDIR="$tmp/callers-tmp" bash "$r/ci/prepush.sh" "$base" >"$tmp/out" 2>&1 7>"$tmp/held"; then
  ok "the gate runs to its end with every step passing"
else bad "the gate: $(tail -1 "$tmp/out")"; fi
git -C "$r" checkout -q -- .
L=$STEPLOG
[ "$(grep -c '^HOST ' "$L")" -eq 6 ] && ok "six host steps" || bad "host steps: $(grep -c '^HOST ' "$L")"
grep '^HOST ' "$L" | grep -v "XDG=/run/user/$(id -u) " | grep -q . && bad "a host step without the user's runtime directory (systemd-run --user needs it)" \
  || ok "every host step has the user's runtime directory, though the caller had none"
grep '^HOST ' "$L" | grep -v 'TMPDIR=unset' | grep -q . && bad "a host step saw the caller's TMPDIR" || ok "no host step sees the caller's TMPDIR"
grep '^HOST ' "$L" | grep -v 'FDS=\[ *\]' | grep -q . && bad "a host step inherited a descriptor: $(grep -v 'FDS=\[ *\]' "$L" | grep -m1 '^HOST')" \
  || ok "no host step inherits a descriptor above 2 (the lock's included)"
grep '^HOST ' "$L" | grep -v -- "-p MemoryMax=24G -p MemorySwapMax=0 " | grep -q . && bad "a host step without the scope's cap" || ok "every host step runs in a capped scope"
grep -q "^HOST .*TGT=$r/target/prepush/host JOBS=6 .* bash ci/gates.sh run\$" "$L" && ok "gates.sh run is a host step, in the host's target" || bad "gates.sh run: not a host step"
for t in route shard ceiling prepush; do grep -q "^HOST .* bash ci/test-$t.sh\$" "$L" || bad "test-$t.sh is not a host step"; done
grep -q "^HOST .* bash ci/route.sh check ci/docs-tests.tsv\$" "$L" && ok "the route guard and the fixture tests are host steps" || bad "route.sh check is not a host step"
grep '^IMAGE ' "$L" | grep -v " example.invalid/tools@sha256:0 env -u TMPDIR " | grep -q . && bad "an image step not in the pinned image with TMPDIR unset" \
  || ok "every image step runs in container/IMAGE with TMPDIR unset"
grep '^IMAGE ' "$L" | grep -v -- "-e CARGO_TARGET_DIR=/repo/target/prepush/image " | grep -q . && bad "an image step outside the image's target" || ok "every image step builds in the image's own target"
grep -q '^IMAGE .*--network pasta .* bash ci/shard.sh build$' "$L" && ok "the shared build is an image step with the network" || bad "shard.sh build"
off=0
for c in "cargo fmt --all -- --check" "cargo clippy --workspace --all-targets --locked --offline -- -D warnings" \
         "cargo clippy --workspace --all-targets --locked --offline --features aethelgard-cli/with-tools -- -D warnings" \
         "cargo fmt --manifest-path bridge/Cargo.toml -- --check" \
         "cargo clippy --manifest-path bridge/Cargo.toml --all-targets --locked --offline -- -D warnings" \
         "bash ci/shard.sh plan target/prepush/plan"; do
  grep -F -- " $c" "$L" | grep -q -- '^IMAGE .*--network none ' || { bad "not an offline image step: $c"; off=1; }
done
[ "$off" -eq 1 ] || ok "fmt, clippy (workspace, tier 2, bridge) and the plan are offline image steps"
tests=$(grep -o 'cargo test --locked --offline -p [^ ]* --test [^ ]*$' "$L" | tr '\n' ';')
[ "$tests" = "cargo test --locked --offline -p cli --test alpha_tier1;cargo test --locked --offline -p cli --test beta_tier1;" ] \
  && ok "the image tests cli's two tools-only targets and no others" || bad "tools-only tests: '$tests'"
grep -q 'ran on the host' "$L" && bad "cargo ran on the host outside a step: $(grep -m1 'ran on the host' "$L")" || ok "no cargo build or test runs on the host outside a step"
[ "$(tail -1 "$L" | cut -c1-5)" = "HOST " ] && grep -q 'gates.sh run$' <(tail -1 "$L") && ok "gates.sh run is the last step" || bad "last step: $(tail -1 "$L")"
# A failing step stops the gate.
cat >"$s/home/bin/capped-run" <<'EOS'
#!/usr/bin/env bash
printf 'IMAGE %s\n' "$*" >>"$STEPLOG"
case "$*" in *"cargo fmt --all"*) exit 1 ;; esac
EOS
: >"$STEPLOG"
if env HOME="$s/home" PATH="$s/bin:$PATH" bash "$r/ci/prepush.sh" "$base" >"$tmp/out" 2>&1; then bad "a failing step: the gate passed"
elif grep -q 'gates.sh run' "$STEPLOG" || grep -q 'clippy' "$STEPLOG"; then bad "a failing step: later steps still ran"
else ok "the first failing step stops the gate"; fi

[ "$fail" -eq 0 ] && echo "all prepush checks passed" || { echo "prepush checks FAILED"; exit 1; }
