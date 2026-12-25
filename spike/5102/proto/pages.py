import json, pathlib, re, csv, sys
DOC = r"(?:DS|RM|AN|ES|UM|DB)-?\d{3,5}|DS-009|SNVS\w+|SBVS\w+|SLVS\w+|SCES\w+|SLLS\w+|IPC-\d+\w*|JESD\w+"
PAGE = re.compile(r"\b(?:pp?\.)\s*\d+(?:\s*[–-]\s*\d+)?")
side = {}
for f in ["spike/5101/citations.tsv"]:
    for r in list(csv.reader(open(f), delimiter="\t", quoting=csv.QUOTE_NONE))[1:]:
        side[r[0]] = r
rows = set(); allrows = 0
for data in ["parts.json", "power-parts.json", "output-speeds.json", "radio-parts.json"]:
    def walk(v):
        global allrows
        if isinstance(v, dict):
            if isinstance(v.get("document"), str):
                allrows += 1
                if not PAGE.search(json.dumps(v)):
                    rows.add("row|%s|%s|%s" % (data, v["document"], v.get("section", "")[:60].replace("\t", " ")))
            for x in v.values(): walk(x)
        elif isinstance(v, list):
            for x in v: walk(x)
    walk(json.loads(pathlib.Path("crates/aethelgard-ir/data/" + data).read_text()))
print("row citation objects", allrows, "page-less distinct", len(rows), "in sidecar", len(rows & set(side)), "missing", len(rows - set(side)))
for r in sorted(rows - set(side)): print("  MISSING ROW", r)
srows = [k for k in side if k.startswith("row|")]
print("sidecar row ids", len(srows), "stale (no such row now)", len(set(srows) - rows))
for r in sorted(set(srows) - rows): print("  STALE ROW", r)
# source items: IR consts/statics with a doc block naming a document and no page
hits = []
ITEM = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(const|static)\s+([A-Z_][A-Z0-9_]*)\s*:")
for p in sorted(pathlib.Path("crates/aethelgard-ir/src").rglob("*.rs")):
    if re.search(r"(^|/)tests?\.rs$", str(p)): continue
    lines = p.read_text().split("\n"); mod = p.stem if p.stem not in ("lib", "mod") else ("lib" if p.stem == "lib" else p.parent.name)
    for i, l in enumerate(lines):
        m = ITEM.match(l)
        if not m: continue
        j = i - 1; block = []
        while j >= 0 and lines[j].strip().startswith(("///", "#[")):
            block.insert(0, lines[j]); j -= 1
        k = i
        while k < len(lines) and not lines[k].rstrip().endswith(";"): k += 1
        blob = " ".join(block + lines[i:k + 1])
        docs = re.findall(DOC, blob)
        hid = "H:%s:%s" % (mod, m.group(2))
        if docs and not PAGE.search(blob):
            hits.append((hid, str(p), i + 1, ",".join(dict.fromkeys(docs))))
print("IR const/static items naming a document with no page", len(hits))
H = [k for k in side if k.startswith("H:")]
print("sidecar H ids", len(H), "finder hits in sidecar", sum(1 for h in hits if h[0] in side), "hits missing", sum(1 for h in hits if h[0] not in side))
for h in hits:
    if h[0] not in side: print("  MISSING H", *h)
for h in H:
    if h not in {x[0] for x in hits}: print("  SIDECAR H not a finder hit", h)
