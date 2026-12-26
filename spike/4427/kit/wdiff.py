# AET-WO-4427 (1), kit only: extract's windows and credits against ci/expect/sentinel-03.json, leaf by leaf.
import json, sys
exp = json.load(open(sys.argv[1])); x = json.loads(open(sys.argv[2]).read().strip().splitlines()[-1])
got = [dict(w, domain=s["domain"]) for s in x["supplies"] for w in s.get("windows", [])]
def leaves(o, p=""):
    if isinstance(o, dict):
        for k, v in o.items(): yield from leaves(v, f"{p}.{k}")
    elif isinstance(o, list):
        for i, v in enumerate(o): yield from leaves(v, f"{p}[{i}]")
    else: yield p, o
a, b = dict(leaves(exp["windows"])), dict(leaves(got))
print("verdict", x["verdict"], "| windows", len(exp["windows"]), "->", len(got))
for k in sorted(set(a) | set(b)):
    if a.get(k) != b.get(k): print(f"  {k}: {a.get(k)} -> {b.get(k)}")
for c in exp["fab_out"]["credits"]:
    print("  credit", "IN" if c in x["conditions"] else "MISSING", c[:110])
