"""AET-WO-5102: build crates/aethelgard-ir/data/pages.tsv from spike/5101/citations.tsv (the resolved pages),
the held tables' own sha256s, ~/.cache/aet-1211/ds/SHA256SUMS, and the page guard's finder hits at the base
(spike/5102/out/pages-proto.txt), as `?`. One-off; the guard (tests/pages.rs) is the check."""
import csv, json, pathlib, re, sys
R = pathlib.Path(".")
SUMS = {"DS12117 Rev 10": "607b9eadaef1c54f93e02d7cea58c862a1552bda47c848d96f2de5c0ee84c032",
        "RM0433 Rev 9": "672a9433d6602da224e5215f571beed2be0e683cb025526f4afe9db61c26b6a0"}
held = {l.split()[1]: l.split()[0] for l in open(pathlib.Path.home() / ".cache/aet-1211/ds/SHA256SUMS")}
assert held["ds12117-rev10.pdf"] == SUMS["DS12117 Rev 10"] and held["rm0433-rev9.pdf"] == SUMS["RM0433 Rev 9"]
rows = list(csv.reader(open("spike/5101/citations.tsv"), delimiter="\t", quoting=csv.QUOTE_NONE))[1:]
docs = {}
for f in ["power-parts.json", "radio-parts.json"]:
    for k, v in json.load(open(R / "crates/aethelgard-ir/data" / f))["documents"].items():
        docs[(f, k)] = v["sha256"]
cites = {}
def walk(f, v):
    if isinstance(v, dict):
        if isinstance(v.get("document"), str) and "sha256" in v:
            cites[(f, v["document"])] = v["sha256"]
        for x in v.values(): walk(f, x)
    elif isinstance(v, list):
        for x in v: walk(f, x)
for f in ["parts.json", "output-speeds.json"]:
    walk(f, json.load(open(R / "crates/aethelgard-ir/data" / f)))
out = []
for rid, doc, page, method in rows:
    sha = "?"
    for name, s in SUMS.items():
        if name in doc:
            sha = s
    clean = re.sub(r" \(sha256 [0-9a-f]+…, [^)]*\)", "", doc)
    if rid.startswith("row|") and sha == "?":
        _, f, d, _sec = rid.split("|", 3)
        if clean == d:
            sha = docs.get((f, d)) or cites.get((f, d)) or "?"
    if rid == "row|parts.json|Winbond W25Q64JV|9.2 (VCC 2.7 to 3.6 V)":
        # stale: the table row now carries its page (parts.json:925); the id follows the row (ruled 08:05Z)
        sec = [v for v in json.load(open(R / "crates/aethelgard-ir/data/parts.json"))["parts"] if v["part"] == "W25Q64JVxIQ"]
        rid = "row|parts.json|Winbond W25Q64JV|" + "9.2 p. 59 (VCC 2.7 to 3.6 V: 2.7 to 3.0 V at FR 104 MHz, 3.0 to 3.6 V at FR 133 MHz, fR 50 MHz; held as supply_by_read_clock)"[:60]
        page, method = "p. 59", "the table row's own page (parts.json, section 9.2 p. 59), since AET-WO-5101; id updated by AET-WO-5102"
    out.append([rid, clean, sha, page, method])
for l in open("spike/5102/out/pages-proto.txt"):
    if l.startswith("  MISSING H "):
        _, _, hid, path, line, doc = l.split()
        if hid in ("H:bench:VDD", "H:solve:BOARD"):
            continue  # consts of a #[cfg(test)] module (bench.rs:199, solve.rs:2948): test data, not held data
        out.append([hid, doc + " (named by the item's own citation)", "?", "?", "AET-WO-5102 finder hit at %s:%s; no held page resolved, and none answered from memory" % (path, line)])
with open("crates/aethelgard-ir/data/pages.tsv", "w") as w:
    w.write("id\tdocument\tsha256\tpage\tmethod\n")
    for r in out:
        assert all("\t" not in x and "\n" not in x for x in r), r
        w.write("\t".join(r) + "\n")
print(len(out), "rows;", sum(r[3] == "?" for r in out), "?;", sum(r[2] == "?" for r in out), "sha ?")
