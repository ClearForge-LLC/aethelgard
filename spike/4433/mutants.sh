#!/usr/bin/env bash
# AET-WO-4433 mutants: one per guard this WO adds, each against the tests that hold it; restored by checkout + touch.
set -u
cd /scratch/forge/aet-4433-mut
export PATH=$HOME/.cargo/bin:$PATH CARGO_BUILD_JOBS=6 RUST_TEST_THREADS=6 CARGO_TARGET_DIR=/scratch/forge/aet-4433-mut-target
M=/scratch/forge/aet-4433-runs/mut
mut() { # id file old new
  local id=$1 f=$2 old=$3 new=$4
  python3 -I - "$f" "$old" "$new" <<'PY' || { echo "$id: anchor not found" > $M/$id.log; return; }
import sys
f,a,b=sys.argv[1:]; s=open(f).read(); assert s.count(a)==1; open(f,'w').write(s.replace(a,b))
PY
  nice -n 10 cargo test --locked --offline -p aethelgard-eda --lib -- pour::tests route::tests::reading_refuses > $M/$id.log 2>&1
  echo "$id rc=$? $(grep -E '^test .*FAILED$' $M/$id.log | tr '\n' ' ')"
  git checkout -q -- "$f"; touch "$f"
}
nice -n 10 cargo test --locked --offline -p aethelgard-eda --lib -- pour::tests route::tests::reading_refuses > $M/M0c.log 2>&1; echo "M0c (unmutated, head) rc=$?"
#mut M1 crates/aethelgard-eda/src/route/read.rs 'None => Some(crate::stack::Join::Relief),' 'None => None,'
#mut M2 crates/aethelgard-eda/src/pour.rs 'p.drill_nm.is_some() || p.join.is_some()' 'p.drill_nm.is_some() || p.join == Some(crate::stack::Join::Solid)'
#mut M3 crates/aethelgard-eda/src/pour.rs 'for net in f_cu_pours(stack) {' 'for net in f_cu_pours(stack).take(1) {'
#mut M4b crates/aethelgard-eda/src/route/judge.rs 'if !pours.contains(&v.net.as_str()) {' 'if !pours[..1].contains(&v.net.as_str()) {'
#mut M5b crates/aethelgard-eda/src/pour.rs 'earlier.iter().cloned().chain(mine).collect()' 'mine'
#mut M6b crates/aethelgard-eda/src/pour.rs '        seen.vias.extend(all.vias.iter().cloned());
' ''
mut M7 crates/aethelgard-eda/src/route/judge.rs 'if !pours.contains(&v.net.as_str()) {' 'if false {'
