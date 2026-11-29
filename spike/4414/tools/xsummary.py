#!/usr/bin/env python3
"""xsummary.py <label>...: R2's cross-check table, from ~/.cache/aet-4414/hl/<label>/<board>/xcheck.tsv.

Per board: refreshes checked in the net queue and in the zone loop, how many
matched the full rebuild, how many did not, and the first failing event in
the first failing router (lowest event number), named by rung, event and
the nets taken up in it.
"""
import pathlib
import sys

HL = pathlib.Path.home() / ".cache/aet-4414/hl"
for label in sys.argv[1:]:
    print(f"\n### `{label}`\n")
    print("| board | queue events | zone events | match | mismatch | first mismatch: rung, event, nets taken up, first map |")
    print("|---|---|---|---|---|---|")
    for d in sorted(p for p in (HL / label).iterdir() if p.is_dir()):
        f = d / "xcheck.tsv"
        if not f.exists():
            print(f"| {d.name} | 0 | 0 | 0 | 0 | no refresh ran (no board routed) |")
            continue
        rows = [l.split("\t") for l in f.read_text().splitlines()]
        q = sum(r[1] == "queue" for r in rows)
        z = sum(r[1] == "zone" for r in rows)
        ok = sum(r[4] == "ok" for r in rows)
        bad = [r for r in rows if r[4] != "ok"]
        first = ""
        if bad:
            r = min(bad, key=lambda r: (r[0], int(r[2])))
            rung = r[0].replace("Rung { ", "").replace(" }", "")
            first = f"{rung}; {r[1]} event {r[2]}; {r[3]}; `{r[4].split()[1]}`"
        print(f"| {d.name} | {q} | {z} | {ok} | {len(bad)} | {first} |")
