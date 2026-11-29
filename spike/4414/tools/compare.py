#!/usr/bin/env python3
"""compare.py <before> <after> [<before-counts> <after-counts>]: the hash list's verdict.

Reads ~/.cache/aet-4414/hl/<label>.tsv (tools/hashlist.sh) and, with counts
labels, each board's counts.tsv (tools/apply-counts.py). It prints a markdown
table and exits non-zero if any board's exit code, emitted file, stdout or
stderr hash, or any router's (rung, work, rip-ups) differs, or if a file
is present on one side only.

With AET4414_HL=spike/4414/hashes it reads the committed copies instead:
<label>.tsv, and counts/<board>.<label>.tsv for the counts labels.
"""
import os
import pathlib
import sys

COMMITTED = "AET4414_HL" in os.environ
HL = pathlib.Path(os.environ["AET4414_HL"]) if COMMITTED else pathlib.Path.home() / ".cache/aet-4414/hl"


def rows(label):
    out = {}
    for line in (HL / f"{label}.tsv").read_text().splitlines():
        _, board, code, f, sha = line.split("\t")
        out[(board, f)] = (code, sha)
    return out


def counts(label, board):
    p = HL / "counts" / f"{board}.{label}.tsv" if COMMITTED else HL / label / board / "counts.tsv"
    return p.read_text().splitlines() if p.exists() else []


a, b = sys.argv[1], sys.argv[2]
ra, rb = rows(a), rows(b)
bad = 0
print(f"| board | file | exit | {a} sha256 | {b} sha256 | same |")
print("|---|---|---|---|---|---|")
for key in sorted(set(ra) | set(rb)):
    x, y = ra.get(key), rb.get(key)
    same = x == y
    bad += not same
    code = x[0] if x else y[0]
    print(f"| {key[0]} | {key[1]} | {code} | `{x[1][:16] if x else '—'}` | "
          f"`{y[1][:16] if y else '—'}` | {'yes' if same else '**NO**'} |")
if len(sys.argv) > 4:
    ca, cb = sys.argv[3], sys.argv[4]
    print()
    print(f"| board | routers | work, sum | rip-ups, sum | every (rung, work, rip-ups) the same |")
    print("|---|---|---|---|---|")
    for board in sorted({k[0] for k in ra}):
        x, y = counts(ca, board), counts(cb, board)
        same = x == y
        bad += not same
        work = sum(int(l.split("\t")[1].split("=")[1]) for l in x)
        rips = sum(int(l.split("\t")[2].split("=")[1]) for l in x)
        print(f"| {board} | {len(x)} | {work:,} | {rips:,} | "
              f"{'yes' if same else '**NO** (' + str(len(y)) + ' after)'} |")
print()
print("VERDICT:", "identical" if bad == 0 else f"{bad} DIFFERENCES")
sys.exit(1 if bad else 0)
