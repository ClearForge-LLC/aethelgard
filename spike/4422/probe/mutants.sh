#!/usr/bin/env bash
# AET-WO-4422 (2): one mutant per guard the WO adds, each against the suite it lives in.
# A model mutant also moves its pin, so the behaviour test kills it, not the pin check.
set -u
cd /scratch/forge/aethelgard-4418
export PATH=$HOME/.cargo/bin:$PATH XDG_RUNTIME_DIR=/run/user/$(id -u)
image=$(tr -d '[:space:]' < container/IMAGE)
log=~/.cache/aet-4422/mutants
mkdir -p $log
restore() { git checkout -- "$@"; touch "$@"; }
host() { # name, cargo test args...
  local n=$1; shift
  CARGO_TARGET_DIR=$HOME/.cache/aet-4422/target-host CARGO_BUILD_JOBS=6 RUST_TEST_THREADS=6 nice -n 10 cargo test --locked "$@" > $log/$n.log 2>&1
}
img() { # name, shell command
  local n=$1; shift
  nice -n 10 ~/bin/capped-run --mem 24G --tasks 8192 -- --rm --network none -v "$PWD":/repo -w /repo -e CARGO_HOME=/repo/target/prepush/cargo-home -e CARGO_TARGET_DIR=/repo/target/prepush/image -e CARGO_BUILD_JOBS=6 -e RUST_TEST_THREADS=6 "$image" env -u TMPDIR bash -c "$*" > $log/$n.log 2>&1
}
verdict() { if [ "$2" -ne 0 ]; then echo "MUTANT $1: killed (rc=$2) $(grep -E '^test .* FAILED$' $log/$1.log | head -3 | tr '\n' ' ')"; else echo "MUTANT $1: SURVIVED"; fi; }
pin() { # file, sha256 placeholder pattern
  local f=$1 new; new=$(sha256sum models/renode/$f | cut -d' ' -f1)
  python3 -I - "$f" "$new" <<'EOF'
import re, sys
f, new = sys.argv[1], sys.argv[2]
p = 'crates/aethelgard-twin/src/model.rs'; s = open(p).read()
i = s.index('"%s",' % f); j = s.index('"', s.index('\n', i) + 1)
k = s.index('"', j + 1)
s = s[:j + 1] + new + s[k:]
open(p, 'w').write(s)
EOF
}
TIER2='cargo test --locked --offline --features with-tools -p aethelgard-cli --test models_tier2 -- an_access_before_power_up_warns && cargo test --locked --offline --features with-tools -p aethelgard-cli --test twin_tier2 -- without_the_power_up_wait'

# M1: the BMP581 has no power-on dead time.
sed -i 's/powerUntil = machine.LocalTimeSource.ElapsedVirtualTime.Ticks + PowerUpNs;/powerUntil = 0;/' models/renode/BMP581.cs; pin BMP581.cs
img m1-bmp-no-dead-time "$TIER2"; verdict m1-bmp-no-dead-time $?
restore models/renode/BMP581.cs crates/aethelgard-twin/src/model.rs

# M2: the ICM-42688-P has no power-up dead time.
sed -i 's/powerUntil = machine.LocalTimeSource.ElapsedVirtualTime.Ticks + PowerUpNs;/powerUntil = 0;/' models/renode/ICM42688P.cs; pin ICM42688P.cs
img m2-icm-no-dead-time "$TIER2"; verdict m2-icm-no-dead-time $?
restore models/renode/ICM42688P.cs crates/aethelgard-twin/src/model.rs

# M3: the BMP581's dead time only at creation, not after a machine Reset (Q3).
python3 -I - <<'EOF'
p='models/renode/BMP581.cs'; s=open(p).read()
a='            powerUntil = machine.LocalTimeSource.ElapsedVirtualTime.Ticks + PowerUpNs;\n'
assert s.count(a)==1
s=s.replace(a,'            if(!powered) { powered = true; powerUntil = machine.LocalTimeSource.ElapsedVirtualTime.Ticks + PowerUpNs; }\n')
s=s.replace('        private ulong powerUntil;\n','        private ulong powerUntil;\n        private bool powered;\n')
open(p,'w').write(s)
EOF
pin BMP581.cs
img m3-bmp-once "$TIER2"; verdict m3-bmp-once $?
restore models/renode/BMP581.cs crates/aethelgard-twin/src/model.rs

F=crates/aethelgard-svd-hal/src/board/firmware.rs
T1='-p aethelgard-cli --test own_models_tier1'
# M4: the generator emits no power-up wait.
sed -i 's/    if power_up > 0 {/    if power_up > u32::MAX - 1 {/' $F
host m4-no-wait $T1; verdict m4-no-wait $?
restore $F
# M5: the smallest power-up time, not the largest.
sed -i 's/    let power_up = reads.iter().map(|r| r.power_up_us).max().unwrap_or(0);/    let power_up = reads.iter().map(|r| r.power_up_us).filter(|\&u| u > 0).min().unwrap_or(0);/' $F
grep -q 'filter(|&u| u > 0).min()' $F || echo "M5 not applied"
host m5-smallest $T1; verdict m5-smallest $?
restore $F
# M6: the wait after the first access, not before it.
python3 -I - <<'EOF'
p='crates/aethelgard-svd-hal/src/board/firmware.rs'; s=open(p).read()
a='''    if power_up > 0 {
        let _ = writeln!(
            s,'''
assert s.count(a)==1
s=s.replace(a,'''    let power_up_line = |s: &mut String| if power_up > 0 {
        let _ = writeln!(
            s,''')
a2='''            spins = settle_spins(plan, power_up),
        );
    }'''
assert s.count(a2)==1
s=s.replace(a2,'''            spins = settle_spins(plan, power_up),
        );
    };''')
a3='''    for (k, read) in reads.iter().enumerate() {
        if k == wait_at {'''
assert s.count(a3)==1
s=s.replace(a3,'''    for (k, read) in reads.iter().enumerate() {
        if k == 1 {
            power_up_line(&mut s);
        }
        if k == wait_at {''')
open(p,'w').write(s)
EOF
host m6-after-first $T1; verdict m6-after-first $?
restore $F
# M7: the ledger names a power-up wait where there is none, and none where there is.
sed -i 's/    let first = if power_up > 0 {/    let first = if power_up == 0 {/' crates/aethelgard-cli/src/ledger.rs
host m7-ledger -p aethelgard-cli --test ledger_tier1; verdict m7-ledger $?
restore crates/aethelgard-cli/src/ledger.rs
git status --short
