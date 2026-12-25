"""AET-WO-5101: new, changed and gone entries against 1219's inventory.

New: an id absent from spike/1219/out/inventory.json. Changed: the same id
with a different `json`, a different value set (each variant's JSON name and
Rust name), or a different `rust_type`. A moved `at` line is neither, and
neither is a variant's moved `at` or its `used` list (which grows with every
committed specification): AMENDMENTS.md A4. Gone: in 1219's and not here.

Writes out/delta.json and, per unit, out/lens-in/<unit>.jsonl (the entries
to class, in inventory order), and prints the counts.
"""
import json
import pathlib

here = pathlib.Path(__file__).parent
UNITS = [("K", "K"), ("R", "R"), ("Hs", "H"), ("Hc", "H_columns"), ("T", "T")]


def ents(inv):
    out = {}
    for u, key in UNITS:
        for e in inv[key]:
            if u == "Hs" and e["id"].count(":") != 2:
                u2 = "Ht"  # a table-level H row: computed from its columns (RULES §3)
            else:
                u2 = u
            out[e["id"]] = (u2, e)
    return out


def sig(e):
    v = e.get("variants") or {}
    return (
        json.dumps(e.get("json"), sort_keys=True),
        json.dumps({k: i.get("rust") for k, i in v.items()}, sort_keys=True),
        json.dumps(e.get("rust_type"), sort_keys=True),
    )


new_inv = json.loads((here / "out" / "inventory.json").read_text())
old_inv = json.loads((here / ".." / "1219" / "out" / "inventory.json").read_text())
N, O = ents(new_inv), ents(old_inv)
shared = set(new_inv["T_shared_with_K"])
delta = {"new": [], "changed": [], "gone": []}
for i, (u, e) in N.items():
    if u == "T" and i in shared:
        continue
    if i not in O:
        delta["new"].append({"id": i, "unit": u})
    elif sig(e) != sig(O[i][1]):
        a, b = sig(O[i][1]), sig(e)
        delta["changed"].append({"id": i, "unit": u, "what": [n for n, x, y in zip(("json", "variants", "rust_type"), a, b) if x != y]})
for i, (u, e) in O.items():
    if i not in N:
        delta["gone"].append({"id": i, "unit": u, "at": e.get("at")})
(here / "out" / "delta.json").write_text(json.dumps(delta, indent=1) + "\n")
lens = here / "out" / "lens-in"
lens.mkdir(exist_ok=True)
todo = {d["id"]: d for d in delta["new"] + delta["changed"]}
for u in ("K", "R", "Hs", "Hc", "T", "Ht"):
    rows = []
    for i, (uu, e) in N.items():
        if uu == u and i in todo:
            x = {k: e.get(k) for k in ("id", "at", "type_name", "member", "json", "rust_type", "paths", "variants", "value", "cites", "table") if k in e}
            if x.get("variants"):
                x["variants"] = {k: {"rust": v.get("rust"), "at": v.get("at"), "used": len(v.get("used") or [])} for k, v in x["variants"].items()}
            if i in O and todo[i] in delta["changed"]:
                x["changed"] = todo[i]["what"]
            rows.append(json.dumps(x))
    (lens / (u + ".jsonl")).write_text("".join(r + "\n" for r in rows))
    print("%s: %d to class" % (u, len(rows)))
print("new %d, changed %d, gone %d" % (len(delta["new"]), len(delta["changed"]), len(delta["gone"])))
