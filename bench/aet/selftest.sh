#!/usr/bin/env bash
# AET-WO-3310 (4): every path of run.sh and bor.sh against the twin, with no silicon, inside the pinned image
# (Renode 1.17.0), through twin/probe-rs. It prints `ok`/`FAIL` per check and exits non-zero on any FAIL.
#
#   selftest.sh ELF_DIR HELD_REPL REF_REPL FIX_REPL OUT PKG_REPL
# ELF_DIR holds sentinel-02-bench.elf (the held one), sentinel-01-minimal.elf, sentinel-02-bench-txtfc.elf (the TXTF
# fix's, and main's sentinel-02-bench), sentinel-02-bench-main.elf (its control) and sentinel-01-minimal-main.elf
# (main's minimal, AET-WO-3311; on REF_REPL); HELD_REPL is 3304's platform (051883e2…, with the repository's
# models/renode/*.cs), REF_REPL main's sentinel-01.repl and FIX_REPL the platform generated beside the fix's ELF
# (spike/3310/build-txtfc.sh), byte-identical to the control's. PKG_REPL is the package ELF's platform
# (boards/sentinel-01-bench/sentinel-01-bench.repl); the package ELF and its MANIFEST.json come from the repository's
# fab/sentinel-01-bench/package/, as delivery copies them (AET-WO-3311). OUT receives every run's
# output, the journals and the twin's logs (the evidence FEEDBACK cites). Bash and coreutils (RUL-12).
# No pipefail: each check is `... | grep -q`, whose own status must decide (see run.sh on SIGPIPE).
set -u
export LC_ALL=C
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
ELFS=${1:?usage: selftest.sh ELF_DIR HELD_REPL REF_REPL FIX_REPL OUT PKG_REPL}; HELD=${2:?}; REFP=${3:?}; FIXP=${4:?}; OUT=${5:?}
PKGP=${6:?}; PKG=$root/fab/sentinel-01-bench/package
mkdir -p "$OUT"
pass=0 failed=0 skip=0 K=$OUT/none S=$OUT/none
# ONLY="NAME ..." runs just the cases fresh names so (the adversarial pass runs one mutant against the case that
# targets it); every case runs without it.
check() { [ $skip = 1 ] && return 0; if eval "$2"; then echo "ok   $1"; pass=$((pass + 1)); else echo "FAIL $1"; failed=$((failed + 1)); fi; }

# fresh NAME: a kit and a twin of their own; sets K (the kit), S (the twin's state), and the shim as PROBE_RS.
fresh() {
  skip=0; [ -z "${ONLY:-}" ] || [[ " $ONLY " == *" $1 "* ]] || { skip=1; return 0; }
  K=$OUT/$1/kit S=$OUT/$1/twin
  rm -rf "$OUT/$1"; mkdir -p "$K/elf" "$S/home"
  cp "$here"/run.sh "$here"/bor.sh "$here"/probe.sh "$here"/manifest.sh "$here"/rows.tsv "$here"/rank.tsv \
    "$here"/SHA256SUMS "$PKG/MANIFEST.json" "$K/"
  cp "$PKG/sentinel-01-bench.elf" "$K/elf/"
  cp "$ELFS/sentinel-02-bench.elf" "$ELFS/sentinel-01-minimal.elf" "$ELFS/sentinel-02-bench-txtfc.elf" \
    "$ELFS/sentinel-02-bench-main.elf" "$ELFS/sentinel-01-minimal-main.elf" "$K/elf/"
  local models="$root/models/renode/BMP581.cs $root/models/renode/ICM42688P.cs"
  printf 'sentinel-02-bench.elf\t%s\t%s\nsentinel-01-minimal.elf\t%s\n' "$HELD" "$models" "$REFP" > "$S/map"
  printf 'sentinel-02-bench-%s.elf\t%s\t%s\n' txtfc "$FIXP" "$models" main "$FIXP" "$models" >> "$S/map"
  printf 'sentinel-01-bench.elf\t%s\nsentinel-01-minimal-main.elf\t%s\n' "$PKGP" "$REFP" >> "$S/map"
  { tail -n +2 "$here/rows.tsv" | cut -f5; printf '0x%08x\n' 0x5c001000 0x52002018 0x5200201c 0x52002020 \
      0x52002028 0x5200202c 0x52002030 0x52002034 0x52002038 0x5200203c 0x52002040 0x52002044 \
      0x52002128 0x5200212c 0x52002130 0x5200213c 0x52002134 0x52002138; } | sort -u > "$S/addrs"
  : > "$S/journal"
  export TWIN_STATE=$S PROBE_RS=$here/twin/probe-rs BENCH_SETTLE=0
}
# run NAME ARGS...: run.sh in the current kit, no tty; output in $OUT/NAME.md, status in rc.
run() { [ $skip = 1 ] && return 0; local n=$1; shift; "$K/run.sh" "$@" </dev/null > "$OUT/$n.md" 2>&1; rc=$?; }
bor() { [ $skip = 1 ] && return 0; local n=$1; shift; "$K/bor.sh" "$@" </dev/null > "$OUT/$n.log" 2>&1; rc=$?; }
line() { grep -F "| $2 |" "$OUT/$1.md"; }
verdict() { line "$1" "$2" | awk -F'|' '{ gsub(/ /, "", $9); print $9 }'; }
writes() { grep -c '^W ' "$S/journal"; }
[ -t 0 ] && echo "note: stdin is a tty here; every run below is given /dev/null"

# --- run.sh ----------------------------------------------------------------------------------------------------------
fresh all
check "list prints every row" '[ "$("$K/run.sh" --list | wc -l)" -eq "$(($(wc -l < "$here/rows.tsv") - 1))" ]'
run usage0; check "no argument is a usage error" '[ $rc -eq 2 ]'
run usage1 NO-SUCH-ROW; check "an unknown row is refused" '[ $rc -eq 2 ] && grep -q "no row NO-SUCH-ROW" "$OUT/usage1.md"'
run usage2 --all-unattended extra; check "--all-unattended takes nothing else" '[ $rc -eq 2 ]'
run all --all-unattended
check "the full run exits 1 (the twin cannot tell every row)" '[ $rc -eq 1 ]'
check "every row printed exactly once" \
  '[ -z "$(tail -n +2 "$here/rows.tsv" | cut -f1 | while read -r i; do [ "$(grep -cF "| $i |" "$OUT/all.md")" -eq 1 ] || echo "$i"; done)" ]'
check "the header names download --verify" 'grep -q "flash: download --verify" "$OUT/all.md"'
# AET-WO-3311 (C), ruled 11:10Z: each ELF once, ordered by its highest-ranked row (rows.tsv's order breaks a tie).
check "each ELF flashed once, the ELFs by their highest-ranked row" \
  '[ "$(grep "^E " "$S/journal" | sed "s#.*/##" | tr "\n" " ")" = "$(printf "%s " sentinel-01-bench.elf sentinel-01-minimal-main.elf sentinel-02-bench-txtfc.elf sentinel-02-bench.elf sentinel-01-minimal.elf sentinel-02-bench-main.elf)" ]'
check "the TXTF fix's rows are judged on its own ELF" \
  '[ "$(verdict all 3310-T-U5C2.S)" = agree ] && [ "$(verdict all 3310-T-SR)" = agree ] && [ "$(verdict all 3310-T-U5I.V)" = record ]'
check "the control's rows are judged on its own ELF (RXP and TXTF the twin cannot show)" \
  '[ "$(verdict all 3310-C-U5I.S)" = agree ] && [ "$(verdict all 3310-C-U5C2.S)" = disagree ] && [ "$(verdict all 3310-C-SR)" = disagree ]'
check "the boot word agrees in the twin" '[ "$(verdict all 3304-B2-01)" = agree ]'
check "the brown-out word is judged before bor.sh" '[ "$(verdict all 3304-B2-02)" = agree ]'
ref_bor=$(awk -F'\t' '$1 ~ /^REF-/ && $4 ~ /^FLASH\.OPTSR_CUR/ { print $1 }' "$here/rows.tsv")
check "the reference's BOR_LEV row waits for bor.sh" '[ "$(verdict all "$ref_bor")" = unclear ] && line all "$ref_bor" | grep -q "needs BOR_LEV programmed"'
check "record rows are never judged" \
  '[ -z "$(awk -F"\t" "\$8 == \"record\" { print \$1 }" "$here/rows.tsv" | while read -r i; do [ "$(verdict all "$i")" = record ] || echo "$i"; done)" ]'
# Re-judge every printed row from its own raw word, mask and expected value: agree exactly when they match.
check "every verdict follows from its raw word" '[ -z "$(awk -F"|" "NR > 0 && \$2 ~ /^ (3304|REF|3310|PKG|MIN|S02)-/ {
    v = \$9; gsub(/ /, \"\", v); if (v != \"agree\" && v != \"disagree\") next
    for (i = 4; i <= 7; i++) { x[i] = \$i; gsub(/[ \`]/, \"\", x[i]) }
    print x[7], x[5], x[6], v }" "$OUT/all.md" | while read -r raw mask ex v; do
      [ $((raw & mask)) -eq $((ex)) ] && w=agree || w=disagree; [ "$w" = "$v" ] || echo "$raw $mask $ex $v"; done)" ]'
[ $skip = 1 ] || grep -E '^\| (3304|REF|3310)-' "$OUT/all.md" | awk -F'|' '{ v = $9; gsub(/ /, "", v); print v }' | sort | uniq -c > "$OUT/all.counts"

# --- AET-WO-3311: the rank order, the package ELF, the BI-r reset gate, a live stdin ----------------------------------
# ranked RANK: how many rows rank.tsv gives it. printed: each result line's id, ELF (from rows.tsv) and Rank cell.
ranked() { awk -F'\t' -v k="$1" '$2 == k' "$here/rank.tsv" | wc -l; }
printed() { awk -F'|' 'FILENAME != ARGV[2] { split($0, f, "\t"); elf[f[1]] = f[2]; next }
  /^\| [A-Z0-9]+-/ { i = $2; r = $11; gsub(/ /, "", i); gsub(/ /, "", r); print i, elf[i], r }' "$here/rows.tsv" "$OUT/$1.md"; }
check "each ELF's rows are read R1, R2, R3, then unranked" \
  '[ -z "$(printed all | awk "{ k = (\$3 == \"-\") ? 4 : substr(\$3, 2) + 0; if (k < m[\$2]) print \$1; m[\$2] = k }")" ]'
check "the header counts the rows per rank" \
  'grep -qx -- "- rows by rank: R1 $(ranked R1), R2 $(ranked R2), R3 $(ranked R3), unranked $(($(wc -l < "$here/rows.tsv") - $(wc -l < "$here/rank.tsv")))" "$OUT/all.md"'
check "each result line carries rank.tsv's rank" \
  '[ -z "$(printed all | while read -r i e r; do w=$(awk -F"\t" -v i="$i" "\$1 == i { r = \$2 } END { print (r == \"\" ? \"-\" : r) }" "$here/rank.tsv"); [ "$r" = "$w" ] || echo "$i"; done)" ]'
check "the package ELF's rows are judged behind its boot word (BOOT names it)" \
  '[ "$(verdict all PKG-W0)" = agree ] && [ "$(verdict all PKG-B2-01)" = agree ]'
check "every ELF of the kit has its boot word (BOOT names each)" '! grep -q "no boot word known" "$OUT/all.md"'
check "each download is followed by the boot word written 0, then the reset" \
  '[ "$(awk "/^E /{ e = 1; next } e { printf \"%s;\", \$0; e = 0 }" "$S/journal")" = "$(for i in 1 2 3 4 5 6; do printf "W 0x20000000 0x00000000;"; done)" ] && [ "$(grep -A1 "^W 0x20000000 0x00000000" "$S/journal" | grep -c "^R$")" -eq 6 ]'
check "every bor-programmed row waits for bor.sh" \
  '[ -z "$(awk -F"\t" "\$9 == \"bor-programmed\" { print \$1 }" "$here/rows.tsv" | while read -r i; do line all "$i" | grep -q "needs BOR_LEV programmed" || echo "$i"; done)" ]'
[ $skip = 1 ] || grep -E '^\| PKG-' "$OUT/all.md" | awk -F'|' '{ v = $9; gsub(/ /, "", v); print v }' | sort | uniq -c > "$OUT/all.pkg-counts"

fresh pkgsha; [ $skip = 1 ] || printf x >> "$K/elf/sentinel-01-bench.elf"; run pkgsha PKG-W0
check "a package ELF off MANIFEST.json's sha is refused, never flashed" \
  '[ "$(verdict pkgsha PKG-W0)" = unclear ] && line pkgsha PKG-W0 | grep -q "is not MANIFEST.json" && ! grep -q "^E " "$S/journal"'
fresh pkgman
[ $skip = 1 ] || { e=$(sha256sum "$K/elf/sentinel-01-bench.elf" | cut -d" " -f1); f=${e%?}$([ "${e: -1}" = 0 ] && echo 1 || echo 0); sed -i "s/$e/$f/" "$K/MANIFEST.json"; }
run pkgman PKG-W0
check "a MANIFEST.json one character off refuses the package ELF" \
  '! grep -q "$e" "$K/MANIFEST.json" && [ "$(verdict pkgman PKG-W0)" = unclear ] && line pkgman PKG-W0 | grep -q refused && ! grep -q "^E " "$S/journal"'
fresh pkgdup
[ $skip = 1 ] || sed -i 's/^\(    "sentinel-01-bench.elf": "[0-9a-f]*"\)\(,\?\)$/\1,\n    "sentinel-01-bench.elf": "'"$(printf '%064d' 0)"'"\2/' "$K/MANIFEST.json"
run pkgdup PKG-W0
check "a MANIFEST.json naming the package ELF twice refuses it" \
  '[ "$(grep -c "\"sentinel-01-bench.elf\": " "$K/MANIFEST.json")" -eq 2 ] && [ "$(verdict pkgdup PKG-W0)" = unclear ] && line pkgdup PKG-W0 | grep -q "no sha256 for sentinel-01-bench.elf in MANIFEST.json"'
fresh pkgnoman; [ $skip = 1 ] || rm "$K/MANIFEST.json"; run pkgnoman PKG-W0
check "no MANIFEST.json: the package ELF is never flashed" \
  '[ "$(verdict pkgnoman PKG-W0)" = unclear ] && line pkgnoman PKG-W0 | grep -q "no sha256 for sentinel-01-bench.elf in MANIFEST.json" && ! grep -q "^E " "$S/journal"'
fresh pkgsums
[ $skip = 1 ] || { cp "$K/elf/sentinel-01-bench.elf" "$K/elf/x" && printf x >> "$K/elf/x" && mv "$K/elf/x" "$K/elf/sentinel-01-bench.elf"
  printf '%s  sentinel-01-bench.elf\n' "$(sha256sum "$K/elf/sentinel-01-bench.elf" | cut -d" " -f1)" >> "$K/SHA256SUMS"; }
run pkgsums PKG-W0
check "SHA256SUMS never vouches for the package ELF" '[ "$(verdict pkgsums PKG-W0)" = unclear ] && line pkgsums PKG-W0 | grep -q "is not MANIFEST.json"'
for m in nope twice r4; do
  fresh "rank-$m"
  # r4 plants an unranked row, so that only the rank's own check can refuse it (adversarial pass).
  [ $skip = 1 ] || case $m in nope) printf 'NO-SUCH-ROW\tR1\n' ;; twice) printf 'PKG-W0\tR1\n' ;; r4) printf '3304-B2-01\tR4\n' ;; esac >> "$K/rank.tsv"
  why=$(case $m in nope) echo "which rows.tsv has not" ;; twice) echo "twice" ;; r4) echo "not R1, R2 or R3" ;; esac)
  run "rank-$m" PKG-W0
  check "rank.tsv with $m is refused before any probe-rs call" '[ $rc -eq 2 ] && grep -q "^run.sh: rank.tsv ranks .*$why" "$OUT/rank-$m.md" && [ ! -s "$S/log" ]'
done
fresh rank-nonl; last=$(tail -n 1 "$here/rank.tsv" | cut -f1)
[ $skip = 1 ] || { head -c -1 "$here/rank.tsv" > "$K/rank.tsv"; [ "$(tail -c 1 "$K/rank.tsv" | od -An -c | tr -d ' ')" != '\n' ]; }
run rank-nonl "$last"
check "rank.tsv's last line counts without its newline" '[ "$(line rank-nonl "$last" | awk -F"|" "{ gsub(/ /, \"\", \$11); print \$11 }")" = "$(tail -n 1 "$here/rank.tsv" | cut -f2)" ]'
fresh rows-twice; [ $skip = 1 ] || tail -n 1 "$here/rows.tsv" >> "$K/rows.tsv"; run rows-twice PKG-W0
check "a row id twice in rows.tsv is refused" '[ $rc -eq 2 ] && grep -q "^run.sh: rows.tsv has .* twice" "$OUT/rows-twice.md" && [ ! -s "$S/log" ]'
# The boot word is cleared after each download and before its reset (adversarial pass: SRAM outlives a system reset).
fresh bootclr-fail; TWIN_FAIL_WRITE=0x20000000 run bootclr-fail PKG-W0 PKG-B2-44
check "a failed clear of the boot word leaves the ELF's rows unclear" \
  '[ "$(verdict bootclr-fail PKG-B2-44)" = unclear ] && line bootclr-fail PKG-B2-44 | grep -q "write of 0 to the boot word failed"'

fresh norank; [ $skip = 1 ] || rm "$K/rank.tsv"; run norank PKG-W0
check "no rank.tsv is refused" '[ $rc -eq 2 ] && grep -q "^run.sh: no .*/rank.tsv" "$OUT/norank.md"'
# The BI-r gate (ruled 2026-12-25T10:00Z), with the boot word forced to the magic so that only the reset decides.
fresh bir-reset; TWIN_FAIL=reset TWIN_WORD=0x20000000:0x2100b007:1 run bir-reset PKG-W0 PKG-B2-44
check "a failed reset leaves a BI-r row unclear, never judged" \
  '[ "$(verdict bir-reset PKG-B2-44)" = unclear ] && line bir-reset PKG-B2-44 | grep -q "probe-rs reset failed"'
fresh bir-plant; TWIN_WORD=0x58024410:0x00000018:1 run bir-plant PKG-B2-44 PKG-W0
check "a BI-r row fed a non-reset value disagrees" '[ "$(verdict bir-plant PKG-W0)" = agree ] && [ "$(verdict bir-plant PKG-B2-44)" = disagree ]'
# P06 (AET-WO-3310's survivor): run.sh given a live stdin; the twin records each probe-rs call's fd 0.
fresh stdin
[ $skip = 1 ] || { yes | "$K/run.sh" REF-001 > "$OUT/stdin.md" 2>&1; rc=${PIPESTATUS[1]}; }
check "a live stdin reaches no probe-rs call" '[ -s "$S/stdin" ] && [ "$(sort -u "$S/stdin")" = /dev/null ] && [ -n "$(verdict stdin REF-001)" ]'

fresh one; run one REF-001
check "one row runs alone, on its own ELF" \
  '[ "$(grep -cE "^\| (3304|REF|3310)-" "$OUT/one.md")" -eq 1 ] && [ "$(grep -c "^E " "$S/journal")" -eq 1 ] && grep -q "sentinel-01-minimal.elf" "$S/journal"'
check "every probe-rs call ran non-interactive" '[ "$(sort -u "$S/env")" = true ]'
fresh dry; PROBE_RS_DRY_RUN=1 run dry 3304-B2-01
check "PROBE_RS_DRY_RUN set: refused, no probe-rs call" '[ $rc -eq 2 ] && grep -q "PROBE_RS_DRY_RUN" "$OUT/dry.md" && [ ! -s "$S/log" ]'
fresh noflag; TWIN_VERIFY_FLAG=0 run noflag 3304-B2-01
check "no --verify flag: download, then verify" 'grep -q "flash: download, then verify" "$OUT/noflag.md" && grep -q "^verify " "$S/log"'
fresh noverify; TWIN_VERIFY_FLAG=0 TWIN_VERIFY_CMD=0 run noverify 3304-B2-01
check "no verify at all is said, not hidden" 'grep -q "offers no verify" "$OUT/noverify.md"'
fresh badsha; [ $skip = 1 ] || printf x >> "$K/elf/sentinel-02-bench.elf"; run badsha 3304-B2-03
check "an ELF off its sha is refused, never flashed" '[ "$(verdict badsha 3304-B2-03)" = unclear ] && line badsha 3304-B2-03 | grep -q refused && ! grep -q "^E " "$S/journal"'
for m in garbage wrong-address two-lines; do
  fresh "read-$m"; TWIN_READ_AT=0x58020000 TWIN_READ=$m run "read-$m" 3304-B2-03
  check "a read printing $m is unclear, and the note quotes it" '[ $rc -eq 1 ] && [ "$(verdict "read-$m" 3304-B2-03)" = unclear ] && line "read-$m" 3304-B2-03 | grep -q "no word read (read printed \""'
done
fresh dlfail; TWIN_FAIL=download run dlfail 3304-B2-03
check "a failed download is unclear" '[ "$(verdict dlfail 3304-B2-03)" = unclear ] && line dlfail 3304-B2-03 | grep -q "download --verify failed"'
fresh gate; TWIN_RUNFOR=0.000001 run gate 3304-B2-01 3304-B2-03
check "no boot word: the boot row disagrees and the rest are not judged" \
  '[ "$(verdict gate 3304-B2-01)" = disagree ] && [ "$(verdict gate 3304-B2-03)" = unclear ] && line gate 3304-B2-03 | grep -q "not judged: boot word"'
fresh gate-ref; TWIN_RUNFOR=0.000001 run gate-ref REF-001
check "the reference's rows are gated on its own boot word, which no row names" \
  '[ "$(verdict gate-ref REF-001)" = unclear ] && line gate-ref REF-001 | grep -q "not judged: boot word"'
fresh noboot; [ $skip = 1 ] || sed -i 's/\[sentinel-01-minimal.elf\]="[^"]*"//' "$K/run.sh"; run noboot REF-001
check "an ELF with no boot word known is never judged" \
  '! grep -q "sentinel-01-minimal.elf\]=" "$K/run.sh" && [ "$(verdict noboot REF-001)" = unclear ] && line noboot REF-001 | grep -q "no boot word known"'

# --- bor.sh: the dry run (spike/3310/BOR-PREDICTIONS.md), on 3304's platform with no ELF loaded -----------------------
fresh bor
bor bor1; check "T1-T8: bor.sh programs BOR_LEV and exits 0" '[ $rc -eq 0 ] && grep -q "OPTSR_CUR before 0x0406aaf0, after 0x0406aafc" "$OUT/bor1.log" && [ -f "$K/bor.done" ]'
check "T5: OPTSR_PRG got the word as read, with bits 3:2 set" 'grep -q "write 0x52002020 <- 0x0406aafc" "$OUT/bor1.log"'
check "T7: OPTCR reads locked after OPTLOCK" '! grep -q "not locked" "$OUT/bor1.log" && grep -q "read  0x52002018 = 0x00000001$" "$OUT/bor1.log"'
n=$(writes); bor bor2; check "G1: a second run is refused" '[ $rc -eq 2 ] && grep -q "ran already" "$OUT/bor2.log" && [ "$(writes)" -eq "$n" ]'
bor bor3 --again; check "G2: --again at 11 writes nothing" '[ $rc -eq 0 ] && grep -q "already reads 11" "$OUT/bor3.log" && [ "$(writes)" -eq "$n" ]'
run borrow "$ref_bor" 3304-B2-02
check "after bor.sh the reference's BOR_LEV row is judged" '[ "$(verdict borrow "$ref_bor")" = agree ]'
check "after bor.sh the as-delivered row is not" '[ "$(verdict borrow 3304-B2-02)" = unclear ]'
twin() { [ $skip = 1 ] && return 0; "$here/twin/probe-rs" "$@"; }
unlock() { twin write --chip X b32 0x52002008 0x08192A3B && twin write --chip X b32 0x52002008 0x4C5D6E7F; }
fresh g3; unlock; twin write --chip X b32 0x52002020 0x0406BBF0; twin write --chip X b32 0x52002018 2; twin write --chip X b32 0x52002018 1
n=$(writes); bor g3; check "G3: RDP 0xBB is refused, nothing written" '[ $rc -eq 2 ] && grep -q "RDP reads 0xbb" "$OUT/g3.log" && [ "$(writes)" -eq "$n" ]'
fresh g4; unlock; n=$(writes); bor g4
check "G4: OPTCR unlocked at the start is refused" '[ $rc -eq 2 ] && grep -q "not locked as after reset" "$OUT/g4.log" && [ "$(writes)" -eq "$n" ]'
fresh g5; unlock; twin write --chip X b32 0x5200203C 0xFE; twin write --chip X b32 0x52002008 0; n=$(writes); bor g5
check "G5: a _PRG off its _CUR is refused" '[ $rc -eq 2 ] && grep -q "OPTSTART would program it too" "$OUT/g5.log" && [ "$(writes)" -eq "$n" ]'
fresh g6; TWIN_READ=garbage bor g6; check "G6: an unreadable OPTSR_CUR is refused" '[ $rc -eq 2 ] && [ "$(writes)" -eq 0 ]'
fresh g7; TWIN_FAIL=write bor g7; check "a failed key write stops before OPTSTART" '[ $rc -eq 2 ] && ! grep -q "0x52002018 <- 0x00000002" "$OUT/g7.log" && ! grep -q "after the keys" "$OUT/g7.log"'
fresh g9; TWIN_NO_RESET=1 bor g9
check "keys the part holds locked until reset: refused before any option write" '[ $rc -eq 2 ] && grep -q "still locked" "$OUT/g9.log" && ! grep -qE "0x52002020 <-|0x52002018 <- 0x00000002" "$OUT/g9.log"'
fresh g10; TWIN_FAIL_WRITE=0x52002018 bor g10; bor g10b
check "a failed OPTSTART write still leaves bor.done, and a rerun is refused" '[ $rc -eq 2 ] && grep -q "OPTSTART issued" "$K/bor.done" && grep -q "ran already" "$OUT/g10b.log"'
# Each remaining guard, made to fire by one read's word (TWIN_WORD=address:word:n, from the n-th read there on).
fresh h1; TWIN_WORD=0x5200201C:0x0406aaf1:1 bor h1
check "OPT_BUSY at the start is refused, nothing written" '[ $rc -eq 2 ] && grep -q "refused" "$OUT/h1.log" && [ "$(writes)" -eq 0 ]'
fresh h2; TWIN_WORD=0x5200201C:0x4406aaf0:1 bor h2
check "OPTCHANGEERR at the start is refused, nothing written" '[ $rc -eq 2 ] && grep -q "refused" "$OUT/h2.log" && [ "$(writes)" -eq 0 ]'
fresh h3; TWIN_WORD=0x5200203C:0xfe:2 bor h3
check "a _PRG off its _CUR after the keys: refused, relocked, OPTSR_PRG untouched" '[ $rc -eq 2 ] && grep -q "0x52002018 <- 0x00000001" "$OUT/h3.log" && ! grep -q "0x52002020 <-" "$OUT/h3.log"'
fresh h4; TWIN_WORD=0x52002020:0x0406aaf0:1 bor h4
check "OPTSR_PRG reading back otherwise: refused, relocked, no OPTSTART" '[ $rc -eq 2 ] && grep -q "0x52002018 <- 0x00000001" "$OUT/h4.log" && ! grep -q "0x52002018 <- 0x00000002" "$OUT/h4.log"'
fresh h5; TWIN_WORD=0x5200201C:0x0406aafd:2 bor h5
check "OPT_BUSY that never clears: exit 1, relocked, bor.done kept" '[ $rc -eq 1 ] && grep -q "did not clear" "$OUT/h5.log" && grep -q "0x52002018 <- 0x00000001" "$OUT/h5.log" && [ -f "$K/bor.done" ]'
fresh h6; TWIN_WORD=0x5200201C:0x0416aafc:2 bor h6
check "a bit other than BOR_LEV moved: exit 1" '[ $rc -eq 1 ] && grep -q "read-back is wrong" "$OUT/h6.log"'
fresh h7; TWIN_WORD=0x52002018:0x0:3 bor h7
check "OPTCR unlocked after OPTLOCK: exit 3" '[ $rc -eq 3 ] && grep -q "not locked" "$OUT/h7.log"'
fresh h8; TWIN_WORD=0x5200201C:0x0406aaf4:1:1 bor h8
check "BOR_LEV 01 at the start is programmed to 11 (only bits 3:2 change)" '[ $rc -eq 0 ] && grep -q "write 0x52002020 <- 0x0406aafc" "$OUT/h8.log"'
fresh h9; TWIN_WORD=0x5200201C:0x0406aaf0:2 bor h9
check "BOR_LEV not 11 after the change: exit 1" '[ $rc -eq 1 ] && grep -q "read-back is wrong: BOR_LEV 0" "$OUT/h9.log"'
# A failed read mid-wait, and an abort mid-wait (#519 review, 2026-12-25T06:05Z): OPTLOCK is set again after OPTSTART,
# once. relocks counts the OPTLOCK writes the twin took after OPTSTART.
relocks() { awk '$0 == "W 0x52002018 0x00000002" { s = 1; next } s && $0 == "W 0x52002018 0x00000001" { n++ } END { print n + 0 }' "$S/journal"; }
fresh p1; TWIN_WORD=0x5200201C:0x0406aafd:2 TWIN_FAIL_READ=0x5200201C:21 bor p1
check "the last OPT_BUSY poll failing: exit 1, refused, relocked once, no arithmetic on a failed read" \
  '[ $rc -eq 1 ] && grep -q "did not clear" "$OUT/p1.log" && [ "$(relocks)" -eq 1 ] && ! grep -q "syntax error" "$OUT/p1.log"'
fresh p2
if [ $skip = 0 ]; then  # bor.sh in a session of its own; the whole group is hung up once OPTSTART is written
  TWIN_WORD=0x5200201C:0x0406aafd:2 setsid bash -c 'echo $$ > "$1"; exec "$2"' _ "$OUT/p2.pgid" "$K/bor.sh" </dev/null > "$OUT/p2.log" 2>&1 &
  bp=$!
  # Each twin read replays through Renode, seconds apiece: wait on the journal, not a clock, while bor.sh runs.
  while kill -0 "$bp" 2>/dev/null && ! grep -qx "W 0x52002018 0x00000002" "$S/journal"; do sleep 0.2; done
  pg=$(cat "$OUT/p2.pgid"); sleep 1; kill -HUP -- "-$pg"; wait "$bp"; rc=$?
  # The top level dies at once; the EXIT trap's relock runs on in main's subshell: wait for the whole group.
  while kill -0 -- "-$pg" 2>/dev/null; do sleep 0.2; done
fi
check "a hang-up mid-wait (the link or the terminal lost): relocked once by the EXIT trap" '[ $rc -ne 0 ] && [ "$(relocks)" -eq 1 ]'
bor g8 extra; check "bor.sh refuses an unknown argument" '[ $rc -eq 2 ]'

echo "selftest: $pass ok, $failed FAIL"
[ $failed -eq 0 ]
