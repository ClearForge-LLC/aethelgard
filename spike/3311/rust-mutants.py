#!/usr/bin/env python3
"""AET-WO-3311 adversarial pass, the binding test's own guards: each mutant edits the kit_binding module of
crates/aethelgard-cli/tests/bench_board_tier1.rs once, runs `cargo test --test bench_board_tier1 kit_binding`, and
restores the file (with a fresh mtime, so cargo rebuilds). A mutant may name another file (the kit's run.sh). Killed when the run fails and its log names the plant
test that targets the guard.

    python3 -I spike/3311/rust-mutants.py LOG_DIR [ID...]   (from the repository root; no ID: every mutant)
"""
import os
import subprocess
import sys
import time

F = "crates/aethelgard-cli/tests/bench_board_tier1.rs"
M = [
    # id, old, new, the test whose failure kills it, the guard
    ("T01", "if have.iter().zip(w).any(|(h, w)| *h != w) {", "if false {",
     "a_kit_row_dropped_added_changed_or_moved_is_named", "the row compare"),
    ("T02", "let Some(r) = set.get(i) else {",
     "let Some(r) = set.iter().copied().find(|r| [&r.register, &r.address, &r.mask, &r.expected].iter().zip(w).all(|(h, w)| *h == w)).or(set.get(i).copied()) else {",
     "a_kit_row_dropped_added_changed_or_moved_is_named", "the order compare"),
    ("T03", "if !out.status.success() || have.trim_end() != want {", "if !out.status.success() {",
     "the_kit_reads_the_package_elf_s_sha_only_from_manifest_json", "the sha compare"),
    ("T04", "if r.elf != elf {", "if false {", "a_kit_row_dropped_added_changed_or_moved_is_named",
     "a set's rows on its own ELF"),
    ("T05", "if let Some(r) = set.get(want.len()) {", "if let Some(r) = None::<&&Row> {",
     "a_kit_row_dropped_added_changed_or_moved_is_named", "no row past the ledger's"),
    ("T06", "if !ok {", "if false {", "the_kit_s_bench_md_rows_are_the_lines_they_name", "a sheet row's line"),
    ("T07", '.any(|l| l.ends_with(&format!("  {PACKAGE_ELF}")))', ".any(|_| false)",
     "the_kit_reads_the_package_elf_s_sha_only_from_manifest_json", "no second binding in SHA256SUMS"),
    ("T08", "if r.kind != kind || r.pre != pre {", "if false {",
     "a_kit_row_dropped_added_changed_or_moved_is_named", "a ledger row's kind and precondition (ruled 10:00Z)"),
    ("T09", '"PKG-D3CR" => judged("0xffffffff", cell(3)),', '"PKG-D3CR" => true,',
     "the_kit_s_bench_md_rows_are_the_lines_they_name", "a supply row's mask and expected (adversarial pass)"),
    ("T10", "Ok(m) if m != 0 => {}", "Ok(_) => {}", "a_kit_row_dropped_added_changed_or_moved_is_named",
     "no judged row under a zero mask"),
    ("T11", "if ranked != new {", "if false {", "a_kit_row_dropped_added_changed_or_moved_is_named",
     "rank.tsv ranks exactly the new rows"),
    # On the kit, not the test: the name run.sh reads the package ELF by.
    ("T12", "\nPACKAGE=sentinel-01-bench.elf\n", "\nPACKAGE=sentinel-01-bench2.elf\n",
     "the_kit_reads_the_package_elf_s_sha_only_from_manifest_json", "run.sh's package name is package_elf()'s",
     "bench/aet/run.sh"),
]
logs, only = sys.argv[1], sys.argv[2:]
M = [m for m in M if not only or m[0] in only]
os.makedirs(logs, exist_ok=True)
res = []
for mid, old, new, test, guard, *f in M:
    f = f[0] if f else F
    orig = open(f).read()
    n = orig.count(old)
    if n != 1:
        sys.exit(f"{mid}: {old!r} occurs {n} times in {f}")
    try:
        open(f, "w").write(orig.replace(old, new))
        r = subprocess.run(["cargo", "test", "--locked", "-p", "aethelgard-cli", "--test", "bench_board_tier1",
                            "kit_binding"], capture_output=True, text=True)
        log = r.stdout + r.stderr
        open(os.path.join(logs, mid + ".log"), "w").write(log)
        killed = r.returncode != 0 and f"kit_binding::{test} ... FAILED" in log
        compiled = "error[E" not in log
        res.append(f"{mid} {'killed' if killed and compiled else 'SURVIVED' if compiled else 'NO-BUILD'} {guard}")
        print(res[-1], flush=True)
    finally:
        open(f, "w").write(orig)
        t = time.time()
        os.utime(f, (t, t))
print("killed", sum(" killed " in x for x in res), "of", len(res))
