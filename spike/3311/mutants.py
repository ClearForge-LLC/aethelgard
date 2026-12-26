#!/usr/bin/env python3
"""AET-WO-3311 adversarial pass: one mutant per kit guard this WO adds or changes, each against the self-test cases
that target it. spike/3310/mutants.py's form, with the package's MANIFEST.json and ELF beside each copy.

    python3 -I spike/3311/mutants.py BENCH_DIR MODELS_DIR PKG_DIR OUT_DIR

Writes OUT_DIR/<id>/bench/aet (the kit with one mutation), OUT_DIR/<id>/models/renode and
OUT_DIR/<id>/fab/sentinel-01-bench/package (MANIFEST.json and the ELF), plus OUT_DIR/mutants.tsv (id, file, cases,
guard). Refuses unless each `old` text occurs exactly once in its file. spike/3311/mutants.sh runs them.
"""
import os
import shutil
import sys

M = [
    # id, file, old, new, cases (selftest ONLY), the guard
    ("R01", "run.sh", 'ORDER=("${R1[@]}" "${R2[@]}" "${R3[@]}" "${R0[@]}")', 'ORDER=("${R0[@]}" "${R3[@]}" "${R2[@]}" "${R1[@]}")',
     "all", "the rank order (C), ruled 11:10Z"),
    ("R02", "run.sh", 'src=MANIFEST.json; want=$(manifest_sha "$MANIFEST" "$elf" 2>/dev/null)',
     "src=MANIFEST.json; want=$(sha256sum \"$path\" | cut -d' ' -f1)", "pkgsha pkgman pkgnoman pkgdup",
     "the package ELF's sha is MANIFEST.json's"),
    ("R03", "run.sh", 'if [ "$elf" = "$PACKAGE" ]; then src=MANIFEST.json;', "if false; then src=MANIFEST.json;",
     "all pkgsums", "the package ELF is never checked against SHA256SUMS"),
    ("R04", "run.sh", '[sentinel-01-bench.elf]="0x20000000 0x2100b007" [sentinel-01-minimal-main',
     "[sentinel-01-minimal-main", "all", "the package ELF's BOOT entry"),
    ("R04b", "run.sh", ' [sentinel-01-minimal-main.elf]="0x20000000 0x2100b007")', ")", "all",
     "main's minimal's BOOT entry"),
    ("R05", "run.sh", '{ probe 30 reset >/dev/null || note="probe-rs reset failed: $(err)"; }',
     "{ probe 30 reset >/dev/null || true; }", "bir-reset", "the BI-r reset gate (ruled 10:00Z)"),
    ("R06", "run.sh", 'elif [ "$pre" = bor-programmed ] && [ "$BOR" != programmed ]; then', "elif false; then", "all",
     "every bor-programmed row waits for bor.sh"),
    ("R07", "run.sh", '[ -n "${KNOWN[$id]+x}" ] || die "rank.tsv ranks $id, which', 'true || die "rank.tsv ranks $id, which',
     "rank-nope", "a rank naming no row is refused"),
    ("R08", "run.sh", "[[ $k =~ ^R[123]$ ]] || die", "true || die", "rank-r4", "a rank other than R1-R3 is refused"),
    ("R09", "run.sh", '[ -z "${RANK[$id]+x}" ] || die', "true || die", "rank-twice", "a row ranked twice is refused"),
    ("R10", "run.sh", '[ -r "$RANKS" ] || die "no $RANKS"', ":", "norank", "no rank.tsv is refused"),
    ("R11", "run.sh", '{ write_word "$baddr" 0x00000000 || note=', '{ true || note=', "all",
     "the boot word cleared before each reset (adversarial pass)"),
    ("R12", "run.sh", 'write_word "$baddr" 0x00000000 || note="probe-rs write of 0 to the boot word failed: $(err)"; }',
     'write_word "$baddr" 0x00000000 || true; }', "bootclr-fail", "a failed clear leaves the rows unclear"),
    ("R13", "run.sh", '[ -z "${KNOWN[$id]+x}" ] || die "rows.tsv has $id twice"', ":", "rows-twice",
     "a row id twice in rows.tsv is refused"),
    ("R14", "run.sh", 'read -r id k || [ -n "$id" ]; do', "read -r id k; do", "rank-nonl",
     "rank.tsv's last line without a newline"),
    ("M01", "manifest.sh", "END { if (c != 1) exit 1;", "END { if (c < 1) exit 1;", "pkgdup",
     "exactly one MANIFEST.json entry"),
    ("P06", "probe.sh", '"$c" --chip "$CHIP" "$@" </dev/null 2>', '"$c" --chip "$CHIP" "$@" 2>', "stdin",
     "stdin /dev/null (3310's survivor)"),
]

bench, models, pkg, out = sys.argv[1:5]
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
    p = os.path.join(d, "fab", "sentinel-01-bench", "package")
    os.makedirs(p)
    for x in ("MANIFEST.json", "sentinel-01-bench.elf"):
        shutil.copy(os.path.join(pkg, x), p)
    with open(os.path.join(d, "bench", "aet", f), "w") as h:
        h.write(src.replace(old, new))
    rows.append(f"{mid}\t{f}\t{cases}\t{guard}")
with open(os.path.join(out, "mutants.tsv"), "w") as h:
    h.write("\n".join(rows) + "\n")
print(len(rows), "mutants")
