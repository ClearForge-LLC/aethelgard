# AET-WO-4421 (2): the live measurement's traces (m8.sh's, lost at the CLI's exit; m8t.sh's, hard-linked into
# ROOT/NAME). For each m8-trace-K or m8t-K run: its projection class (from m8.out's
# PROJ lines), D1 and D2 per stream (as summ.py counts them), and every EN transition between 8.590 and 8.610 s of
# virtual time (the outlier's first divergence, 8.599 s). A "fall" or "rise" is the value written, so D1 and D2 also
# count rewrites (EN 0 written at 0, 1 at 1): an over-count, never an under-count. Usage: python3 -I m8summ.py OUT ROOT
import collections, glob, sys
out, root = sys.argv[1], sys.argv[2]
cls = {}
for l in open(out):
    f = l.split()
    if f and f[0] == "PROJ":
        cls[f[1]] = f[2]
for name in sorted((n for n in cls if n.startswith(("m8-trace-", "m8t-"))), key=lambda n: int(n.rsplit("-", 1)[1])):
    paths = glob.glob(f"{root}/{name}/aethelgard-*/tool/aet4421-trace.txt") + glob.glob(f"{root}/{name}/aet4421-trace.txt")
    if not paths:
        print(f"{name} {cls[name]}: no trace"); continue
    per = collections.defaultdict(collections.Counter); near = []
    for l in open(paths[0]):
        f = l.split(); kv = dict(zip(f[6::2], f[7::2])); k = (f[1], f[2], f[4])
        per[k][f[5]] += 1
        if f[5] == "fall" and kv["paced"] == "False" and int(kv["ndt"]) > 0: per[k]["D1"] += 1
        if f[5] == "rise" and int(kv["off"]) != 0: per[k]["D2"] += 1
        if 8_590_000_000 <= int(f[0]) <= 8_610_000_000: near.append(l.rstrip())
    d1 = sum(c["D1"] for c in per.values()); d2 = sum(c["D2"] for c in per.values())
    print(f"{name} {cls[name]}: D1 {d1} D2 {d2} transitions {sum(c['rise'] + c['fall'] for c in per.values())} near_8.599s {len(near)}")
    for k in sorted(per):
        c = per[k]
        if c["D1"] or c["D2"]: print(f"   {k[0]} {k[1]} req {k[2]}: D1 {c['D1']} D2 {c['D2']}")
    if cls[name] != "normal":
        for l in near: print("   near", l)
