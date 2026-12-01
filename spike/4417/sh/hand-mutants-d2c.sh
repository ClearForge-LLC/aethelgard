#!/bin/bash
# AET-WO-4417d2c: the verdict's tool rows (main.rs), which only a guarded campaign reaches, mutated in the hand worktree and
# judged by the hand campaign's replay: killed unless the run still replays ok.
set -u
export CARGO_TARGET_DIR=/cache/target-hand
f=crates/aethelgard-cli/src/main.rs; cp "$f" /cache/kit/hmut.orig
python3 -I -c 'import sys; p,o,w=sys.argv[1:4]; s=open(p).read(); assert s.count(o)==1, o; open(p,"w").write(s.replace(o,w))' "$f" '    if let Some(t) = &v.tviburi {
        use aethelgard_chaos' '    if let Some(t) = v.tviburi.as_ref().filter(|_| false) {
        use aethelgard_chaos' || { echo "SITE NOT FOUND"; exit 3; }
cargo build --locked -q -p aethelgard-cli --bin aethelgard 2>/cache/kit/hmut.build || echo "does not build"
A=/cache/target-hand/debug/aethelgard; out=/cache/hand/camp-mutant; rm -rf "$out"; mkdir -p "$out"
"$A" campaign --scenarios spike/4417/hand/nominal.json --firmware /cache/hand/s02b.elf --archive "$out/runs" > "$out/campaign.jsonl" 2> "$out/campaign.err"; rc=$?
run=$(ls -d "$out"/runs/*/ 2>/dev/null | head -1)
[ -n "$run" ] && "$A" replay --archive "$run" > "$out/replay.json" 2> "$out/replay.err"; rr=$?
echo "H1 tool-rows: campaign rc=$rc replay rc=$rr $(head -c 300 "$out/replay.json" 2>/dev/null) $(head -c 300 "$out/campaign.err")"
cp /cache/kit/hmut.orig "$f"; touch "$f"; cargo build --locked -q -p aethelgard-cli --bin aethelgard && echo "restored"
