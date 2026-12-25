#!/usr/bin/env bash
# AET-WO-3310 F25: one mutant per guard the firmware re-bind adds (crates/aethelgard-cli/src/rebind.rs), each against
# the cli's rebind unit tests (`cargo test -p aethelgard-cli --bin aethelgard rebind`). A mutant is killed when the
# tests fail. The source is restored, and touched, after each (a restored file keeps an old mtime otherwise, and
# cargo would reuse the mutant's binary).
#
#   spike/3310/rebind-mutants.sh            (from the repository root; cargo on PATH, CARGO_TARGET_DIR as you like)
# Prints one line per mutant and the counts; exits 1 if any survived or did not apply.
set -u
export LC_ALL=C
F=crates/aethelgard-cli/src/rebind.rs
keep=$(mktemp)
cp "$F" "$keep"
trap 'cp "$keep" "$F"; touch "$F"; rm -f "$keep"' EXIT
killed=0 bad=0
mut() { # ID GUARD OLD NEW
  python3 -I -c '
import sys
p, a, b = sys.argv[1:4]
s = open(p).read()
if s.count(a) != 1:
    sys.exit(f"occurs {s.count(a)} times")
open(p, "w").write(s.replace(a, b))' "$F" "$3" "$4" || { echo "$1 NOT APPLIED ($2)"; bad=$((bad + 1)); return; }
  if cargo test -q --locked -p aethelgard-cli --bin aethelgard rebind > /dev/null 2>&1; then
    echo "$1 SURVIVED ($2)"; bad=$((bad + 1))
  else
    echo "$1 killed ($2)"; killed=$((killed + 1))
  fi
  cp "$keep" "$F"; touch "$F"
}
mut F1 "no finding" 'f.findings == 0
            && derived' 'true
            && derived'
mut F2 "the derived ELF is the judged one" '.is_some_and(|b| tree::sha256(b) == f.judged_sha256)' '.is_some()'
mut F3 "the ELF line moves only to the judged sha" 'x.1 == name && *b == format!' 'x.1 == name || *b == format!'
mut F4 "the walk compares the committed ELF only when admitted" '        expected.insert(f.name.to_owned(), held);' '        let _ = held;'
mut F5 "the manifest is given the judged sha" '            MANIFEST => manifest_bound_alike(h, d, elf_line),' '            MANIFEST => manifest_bound_alike(h, d, elf.map(|f| (f.name, "x"))),'
echo "killed $killed, survived or not applied $bad"
[ $bad -eq 0 ]
