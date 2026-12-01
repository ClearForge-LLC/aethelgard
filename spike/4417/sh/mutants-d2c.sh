#!/bin/bash
# AET-WO-4417d2c: one mutant per guard d2c adds, each against the tests it lives beside (REPO = the d2c worktree); restored by cp + touch.
set -u
n=0; killed=0
chaos() { cargo test --locked -q -p aethelgard-chaos --test campaign --test archive --test golden >/dev/null 2>&1; }
bin() { cargo test --locked -q -p aethelgard-cli --bins 2>&1 | grep -qE 'test result: ok. [0-9]+ passed; 0 failed'; }
mut() { # mut NAME FILE SUITE OLD NEW
  n=$((n + 1)); local f=crates/$2; cp "$f" /cache/kit/mut.orig
  python3 -I -c 'import sys; p,o,w=sys.argv[1:4]; s=open(p).read(); assert s.count(o)==1, o; open(p,"w").write(s.replace(o,w))' "$f" "$4" "$5" || { echo "M$n $1: SITE NOT FOUND"; cp /cache/kit/mut.orig "$f"; touch "$f"; return; }
  if $3; then echo "M$n $1: SURVIVED"; else echo "M$n $1: killed"; killed=$((killed + 1)); fi
  cp /cache/kit/mut.orig "$f"; touch "$f"
}
C=aethelgard-chaos/src
mut tools-of-named $C/campaign.rs chaos '    if any(|r| matches!(r, Record::TviburiGuarded { .. })) {' '    if false {'
mut tools-of-always $C/campaign.rs chaos '    if any(|r| matches!(r, Record::TviburiGuarded { .. })) {' '    if true {'
mut hashed-tviburi $C/campaign.rs chaos '                || n == TVIBURI
' ''
mut hashed-ledger $C/campaign.rs chaos '                || n == TVIBURI_LEDGER
' ''
mut bytes-held $C/campaign.rs chaos '    if let Some((release, ledger)) = guarded
        && (' '    if let Some((release, ledger)) = guarded.filter(|_| false)
        && ('
mut ledger-held $C/campaign.rs chaos '            || header.sha256_of(TVIBURI_LEDGER) != Some(ledger))' '            || false)'
mut once $C/campaign.rs chaos '        .count()
        > 1' '        .count()
        > 2'
mut rank $C/campaign.rs chaos '            | Record::PinAdcDeclared { .. }
            | Record::TviburiGuarded { .. } => 3,' '            | Record::PinAdcDeclared { .. } => 3,
            Record::TviburiGuarded { .. } => 17,'
mut k41-empty $C/record.rs chaos '                if guarded.is_empty() {' '                if false {'
mut k41-sorted $C/record.rs chaos '                } else if !guarded.windows(2).all(|w| w[0].0 < w[1].0) {' '                } else if false {'
mut k41-typed $C/record.rs chaos '.all(|(i, ty)| name_ok(i) && name_ok(ty) && guard(ty))' '.all(|(i, ty)| name_ok(i) && name_ok(ty))'
mut last-kind $C/record.rs chaos 'pub const LAST_KIND: u64 = 41;' 'pub const LAST_KIND: u64 = 40;'
mut k41-before-boot $C/record.rs chaos '                | Self::Stimuli { .. }
                | Self::TviburiGuarded { .. }
        )' '                | Self::Stimuli { .. }
        )'
L=aethelgard-cli/src
mut record-written $L/campaign.rs bin '    let Some(t) = &verdict.tviburi else {' '    let Some(t) = verdict.tviburi.as_ref().filter(|_| false) else {'
mut header-hashed $L/campaign.rs bin '        if n == rules::TVIBURI || n == rules::TVIBURI_LEDGER {' '        if false {'
echo "killed $killed of $n"
chaos && bin && echo "clean: the tests pass again"
