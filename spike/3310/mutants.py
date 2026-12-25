#!/usr/bin/env python3
"""AET-WO-3310 adversarial pass: one mutant per guard the kit adds, each against the self-test case that targets it.

    python3 -I spike/3310/mutants.py BENCH_DIR MODELS_DIR OUT_DIR

Writes OUT_DIR/<id>/bench/aet (the kit with one mutation) and OUT_DIR/<id>/models/renode, plus OUT_DIR/mutants.tsv
(id, file, cases, guard). Refuses unless each `old` text occurs exactly once in its file. mutants.sh runs them.
"""
import os
import shutil
import sys

M = [
    # id, file, old, new, cases (selftest ONLY), the guard
    ("B01", "bor.sh", 'if [ -f "$DONE" ] && [ $again = 0 ]; then', "if false; then", "bor", "a second run is refused (G1)"),
    ("B02", "bor.sh", "[ $(((cur >> 8) & 0xff)) -eq $((0xaa)) ] ||", "true ||", "g3", "RDP 0xAA (G3)"),
    ("B03", "bor.sh", '[ $((cur & 0x1)) -eq 0 ] || refuse "OPT_BUSY', 'true || refuse "OPT_BUSY', "h1", "OPT_BUSY 0 at the start"),
    ("B04", "bor.sh", "[ $((cur & 0x40000000)) -eq 0 ] ||", "true ||", "h2", "OPTCHANGEERR 0 at the start"),
    ("B05", "bor.sh", "if [ $(((cur >> 2) & 3)) -eq 3 ]; then", "if false; then", "bor", "BOR_LEV 11 already: nothing written (G2)"),
    ("B06", "bor.sh", "[ $((optcr & 0x7fffffff)) -eq 1 ] ||", "true ||", "g4", "OPTCR locked at the start (G4)"),
    ("B07", "bor.sh", '[ "$c" = "$p" ] || refuse "_PRG', 'true || refuse "_PRG', "g5", "every _PRG equals its _CUR (G5)"),
    ("B08", "bor.sh", "wr $OPTKEYR 0x08192A3B && wr $OPTKEYR 0x4C5D6E7F || { relock; return 2; }",
     "wr $OPTKEYR 0x08192A3B; wr $OPTKEYR 0x4C5D6E7F;", "g7", "a failed key write stops"),
    ("B09", "bor.sh", '[ $((optcr & 1)) -eq 0 ] || { relock; refuse "FLASH_OPTCR reads $optcr after the keys',
     'true || { relock; refuse "FLASH_OPTCR reads $optcr after the keys', "g9", "OPTCR unlocked after the keys"),
    ("B10", "bor.sh", 'p=$(rd "${pair##*:}") && [ "$c" = "$p" ] || { relock;', 'p=$(rd "${pair##*:}") && true || { relock;',
     "h3", "the pairs again after the keys"),
    ("B11", "bor.sh", '[ "$prg" = "$want" ] ||', "true ||", "h4", "OPTSR_PRG reads back the word written"),
    ("B12", "bor.sh", """printf '%s OPTSTART issued, before %s, no read-back yet\\n' "$(date -u +%Y-%m-%dT%H:%MZ)" "$cur" > "$DONE\"""",
     ":", "g10", "bor.done before OPTSTART"),
    ("B13", "bor.sh", '[ -n "${busy:-}" ] && [ $((busy & 1)) -eq 0 ] ||', "true ||", "h5", "OPT_BUSY clears within 10 s"),
    ("B14", "bor.sh", "if [ $(((after >> 2) & 3)) -ne 3 ] ||", "if false ||", "h9", "BOR_LEV reads 11 after"),
    ("B15", "bor.sh", "[ $((after & ~0xd)) -ne $((cur & ~0xd)) ]; then", "false; then", "h6", "no other bit moved"),
    ("B16", "bor.sh", '[ "$optcr2" != unread ] && [ $((optcr2 & 1)) -eq 1 ] ||', "true ||", "h7", "OPTCR locked after OPTLOCK (exit 3)"),
    ("B17", "bor.sh", "$(((cur & ~0xc) | 0xc))", "$((cur | 0x8))", "bor", "the word as read with bits 3:2 set"),
    ("B18", "bor.sh", "relock() { trap - EXIT; wr $OPTCR 0x00000001 || true; }", "relock() { trap - EXIT; }", "h3 p1",
     "a refusal after the keys relocks"),
    # #519 review (2026-12-25T06:05Z): a failed read's message stays out of the captured value, and an EXIT trap
    # relocks on any way out from the keys on.
    ("B19", "bor.sh", 'say "read $1 failed: $(err)" >&2; return 1; }', 'say "read $1 failed: $(err)"; return 1; }', "p1",
     "a failed read's message is not taken as its value"),
    ("B20", "bor.sh", "  trap relock EXIT\n", "", "p2", "an abort after the keys relocks (the EXIT trap)"),
    ("R01", "run.sh", '[ "$have" != "$want" ]; then note="refused', 'false; then note="refused', "badsha", "the ELF's sha256"),
    ("R02", "run.sh", "[[ $ex =~ ^0x[0-9a-f]{8}$ ]] && [ $((ex)) -eq $((magic)) ] || gate=", "true || gate=", "gate gate-ref",
     "the boot word gates its group, each ELF its own"),
    ("R03", "run.sh", 'elif [ "$gate" != agree ] && [ "$addr" != "$baddr" ]; then', "elif false; then", "gate",
     "an ungated row is not judged"),
    ("R04", "run.sh", "elif [ $((raw & mask)) -eq $((ex)) ]; then v=agree", "elif true; then v=agree", "all",
     "agree only when (raw & mask) == expected"),
    ("R05", "run.sh", "elif ! [[ $raw =~ ^0x[0-9a-f]{8}$ ]]; then v=unclear", "elif false; then v=unclear", "read-garbage",
     "no word: unclear"),
    ("R06", "run.sh", 'elif [ "$pre" = bor-programmed ] && [ "$BOR" != programmed ]; then', "elif false; then", "all",
     "the BOR_LEV row waits for bor.sh"),
    ("R07", "run.sh", 'elif [ "$pre" = bor-unprogrammed ] && [ "$BOR" = programmed ]; then', "elif false; then", "bor",
     "the as-delivered row is not judged after bor.sh"),
    ("R08", "run.sh", 'if [ "$kind" = record ]; then v=record', 'if false; then v=record', "all", "record rows are never judged"),
    ("R09", "run.sh", """if grep -qE -- '(^|[[:space:]])--verify([[:space:],]|$)' <<< "$help"; then""", "if true; then", "noflag",
     "--verify only if the help offers it"),
    ("R10", "run.sh", 'elif "$PROBE" verify --help </dev/null >/dev/null 2>&1; then', "elif true; then", "noverify",
     "verify only if the command exists"),
    ("R11", "run.sh", 'probe 180 download --verify --disable-progressbars "$path" >/dev/null || note=',
     'probe 180 download --verify --disable-progressbars "$path" >/dev/null; true || note=', "dlfail", "a failed download"),
    ("R12", "run.sh", '[ "$v" = agree ] || [ "$v" = record ] || bad=1', "true || bad=1", "all", "exit 0 only if every judged row agrees"),
    ("R13", "run.sh", '[ -n "${KNOWN[$id]+x}" ] || die "no row', 'true || die "no row', "all", "an unknown row is refused"),
    ("R14", "run.sh", '[ -n "${PICKED[${f[0]}]+x}" ] && rows+=("$r")', 'rows+=("$r")', "one", "only the rows asked for"),
    ("R15", "run.sh", '[ -n "$baddr" ] && gate=agree || gate="no boot word known for $elf"', "gate=agree", "noboot",
     "an ELF with no boot word known is never judged"),
    # The two BOOT entries the F19 ELFs added (named B01, B02 in FEEDBACK before the review; renamed, as bor.sh has those).
    ("R16", "run.sh", '[sentinel-02-bench-txtfc.elf]="0x20000000 0x2100b007" ', "", "all", "the TXTF fix's ELF has its boot word"),
    ("R17", "run.sh", ' [sentinel-02-bench-main.elf]="0x20000000 0x2100b007")', ")", "all", "the control's ELF has its boot word"),
    ("P01", "probe.sh", '|| { bad "no word"; return 1; }', '|| { bad "no word"; }', "read-garbage", "a read with no word"),
    ("P02", "probe.sh", """[ "$(printf '%s\\n' "$line" | wc -l)" -eq 1 ] ||""", "true ||", "read-two-lines", "exactly one word"),
    ("P03", "probe.sh", "[ $((16#$a)) -eq $(($1)) ] ||", "true ||", "read-wrong-address", "the address asked for"),
    ("P04", "probe.sh", "export PROBE_RS_NON_INTERACTIVE=${PROBE_RS_NON_INTERACTIVE:-true}", ":", "one", "never a probe prompt"),
    ("P05", "probe.sh", '*) echo "refused: PROBE_RS_DRY_RUN is set ($PROBE_RS_DRY_RUN)" >&2; exit 2 ;;', "*) ;;", "dry",
     "no verdict from a dry run"),
    ("P06", "probe.sh", '"$c" --chip "$CHIP" "$@" </dev/null 2>', '"$c" --chip "$CHIP" "$@" 2>', "one", "stdin /dev/null"),
]

bench, models, out = sys.argv[1:4]
rows = []
for mid, f, old, new, cases, guard in M:
    src = open(os.path.join(bench, f)).read()
    n = src.count(old)
    if n != 1:
        sys.exit(f"{mid}: {old!r} occurs {n} times in {f}")
    d = os.path.join(out, mid)
    shutil.rmtree(d, ignore_errors=True)
    shutil.copytree(bench, os.path.join(d, "bench", "aet"), symlinks=True)
    shutil.copytree(models, os.path.join(d, "models", "renode"))
    with open(os.path.join(d, "bench", "aet", f), "w") as h:
        h.write(src.replace(old, new))
    rows.append(f"{mid}\t{f}\t{cases}\t{guard}")
with open(os.path.join(out, "mutants.tsv"), "w") as h:
    h.write("\n".join(rows) + "\n")
print(len(rows), "mutants")
