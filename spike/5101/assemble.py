"""AET-WO-5101: places-recall.tsv (step 3's new places, and the second lens
on 5100's 55 single-lens recall rows) and the clock table's final classes.

Inputs:
  lens1/read-r*.tsv       the four readers (Sonnet), one row per item
  lens2/places-key.tsv    the blind second lens's opaque ids (Q001…) and what
                          each stands for: a new place, a 5100 L2R row, or a
                          salted neutral item
  lens2/places-r*.tsv     the blind second lens (Opus)
  lens1/clock-table.tsv, lens2/clock.tsv   step 2, both lenses
  overrides.tsv           the builder's rulings: `place:<path:line or L2R id>`
                          and the clock table's columns
  ../5100/places.tsv      5100's places, for the leaf check

A new place's final row takes lens 2's span, seam, job, what and inv08 (it
read the whole body); its class is the lenses' when they agree, else the
ruling. A row ruled V that was a salted neutral item is not a place. The leaf
check is 5100's count.awk rule (a fn is never a container; a row inside a fn
is part of it), run on 5100's rows in these five files and the new ones,
with 5100's renode.rs rows moved to their item's line at the base by name
(renode.rs changed since 5100's base; the other four did not).
"""
import csv
import pathlib
import re
import sys

here = pathlib.Path(__file__).parent
TSV = dict(delimiter="\t", quoting=csv.QUOTE_NONE)


def rows(p):
    return list(csv.reader(open(p), **TSV))


over = {r[0]: r for r in rows(here / "overrides.tsv")[1:] if r}
key = {r[0]: r for r in rows(here / "lens2" / "places-key.tsv")}
l2 = {}
for p in sorted((here / "lens2").glob("places-r*.tsv")):
    for r in rows(p)[1:]:
        l2[r[0]] = r
assert set(l2) == set(key), "lens 2 ids differ from the key"
l1 = {}
for p in sorted((here / "lens1").glob("read-r?.tsv")):
    for r in rows(p)[1:]:
        if r and r[0] != "TOTAL":
            l1[r[0]] = r
items = {}
for p in sorted((here / "lens1").glob("read-r?-in.tsv")):
    for r in csv.DictReader(open(p), **TSV):
        items[r["path"] + ":" + r["line"]] = r
P = list(csv.DictReader(open(here / ".." / "5100" / "places.tsv"), **TSV))
P5 = {p["id"]: p for p in P}

HDR = ["id", "origin", "path:line", "span", "kind", "name", "class", "flag", "bug", "seam", "job", "what", "inv08", "inv08_why",
       "lens1", "lens2", "settled", "lines", "count"]
out = []
for q in sorted(key):
    k, r2 = key[q], l2[q]
    typ = k[1]
    c2 = r2[2] + (" " + r2[3] if r2[3] else "")
    if typ == "l2r":
        p5 = P5[k[2]]
        c1 = p5["class"] + (" ?" if p5["flag"].startswith("?") else "")
        ref = "place:" + k[2]
        rid, origin, pl = k[2], "5100 L2R, second lens", k[3]
    else:
        pl = k[3]
        r1 = l1[pl]
        c1 = (r1[5] + (" ?" if r1[6].startswith("?") else "")) if typ == "new" else "neutral"
        ref = "place:" + pl
        rid, origin = None, "5101 step 3" if typ == "new" else "5101 step 3, lens 2 find"
    # Agreement is on class; a flag either lens raised is kept (lens 2's
    # doubt text where it has one, else lens 1's).
    same = c1.split()[0] == c2.split()[0] or (c1 == "neutral" and c2.split()[0] == "V")
    if same and "?" in c1 and "?" not in c2:
        c2 = c2 + " ?"
    if ref in over:
        final, settled = over[ref][2], "ruled: " + over[ref][3]
    elif same:
        final, settled = c2, "agree"
    else:
        sys.exit("an unruled disagreement: %s %s (%s / %s)" % (q, pl, c1, c2))
    if typ == "salt" and final.split()[0] == "V":
        continue  # a neutral item both lenses (or the ruling) leave neutral: not a place
    cls, _, flag = final.partition(" ")
    if flag:
        flag = r2[3] if r2[3].startswith("?") else (l1[pl][6] if typ == "new" and l1[pl][6].startswith("?") else "?")
    m = re.match(r"L(\d+)-L(\d+)", r2[1])
    lines = int(m.group(2)) - int(m.group(1)) + 1 if m else ""
    kind = k[5]
    seam = r2[5]
    if cls in ("S", "A") and seam in ("text", "-", "") and typ == "l2r":
        seam = P5[k[2]]["seam"]  # lens 2 classed it N/V (seam `text`); the ruling made it S/A: 5100's seam
    out.append([rid, origin, pl, r2[1], kind, k[6], cls, flag, r2[4], seam, r2[6], r2[7], r2[8], r2[9], c1, c2, settled, str(lines)])

# ids for the new places, in path:line order
new = sorted((o for o in out if o[0] is None), key=lambda o: (o[2].rsplit(":", 1)[0], int(o[2].rsplit(":", 1)[1])))
for n, o in enumerate(new, 1):
    o[0] = "R5101-%02d" % n

# The leaf check, against 5100's rows in the five files.
FILES = {pl.rsplit(":", 1)[0] for pl in items}
base_items = {}
for pl, it in items.items():
    base_items.setdefault((pl.rsplit(":", 1)[0], it["kind"], it["name"]), []).append((int(it["line"]), int(it["end"])))
spans = []
unmoved = []
for p in P:
    if ":" not in p["path:line"] or p["count"] != "yes":
        continue
    f, l = p["path:line"].rsplit(":", 1)
    if f not in FILES:
        continue
    m = re.match(r"L?(\d+)-L?(\d+)", p["span"])
    a, b = int(m.group(1)), int(m.group(2))
    if f.endswith("renode.rs"):
        hit = base_items.get((f, p["kind"], p["name"].rstrip(":")))
        if not hit or len(hit) != 1:
            unmoved.append((p["id"], hit or []))  # a name two items share: checked below against every span
            continue
        a, b = hit[0]
    spans.append((f, a, b, p["kind"], p["id"]))
for o in out:
    if not o[1].startswith("5101 step 3"):
        o.append("5100's")
        continue
    f, l = o[2].rsplit(":", 1)
    m = re.match(r"L(\d+)-L(\d+)", o[3])
    a, b = (int(m.group(1)), int(m.group(2))) if m else (int(l), int(l))
    c = "yes"
    for g, x, y, kind, pid in spans:
        if g != f:
            continue
        if x == a:
            c = "dup:" + pid
            break
        if x <= a and b <= y and kind == "fn":
            c = "in-fn:" + pid
            break
    o.append(c)

# The rest of 5100's leaf rule (AMENDMENTS.md A9): a new place contains no
# 5100 leaf and nests in no other new place, and no 5100 row that could not
# be moved by name has a span holding a new place.
newspan = []
for o in out:
    if o[1].startswith("5101 step 3"):
        m = re.match(r"L(\d+)-L(\d+)", o[3])
        newspan.append((o[0] or o[2], o[2].rsplit(":", 1)[0], int(m.group(1)), int(m.group(2))))
for i, f, a, b in newspan:
    for g, x, y, kind, pid in spans:
        if g == f and a <= x and y <= b:
            sys.exit("a new place contains a 5100 leaf: %s %s" % (i, pid))
    for j, g, x, y in newspan:
        if j != i and g == f and x <= a and b <= y:
            sys.exit("a new place nests in another: %s in %s" % (i, j))
    for pid, hits in unmoved:
        if any(x <= a and b <= y for x, y in hits):
            sys.exit("a new place sits in an unmoved 5100 row: %s %s" % (i, pid))
print("leaf check: %d new places clean; 5100 rows not moved by name: %s" % (len(newspan), ", ".join(p for p, _ in unmoved) or "none"))

with open(here / "places-recall.tsv", "w") as fh:
    fh.write("\t".join(HDR) + "\n")
    for o in new + [o for o in out if o[1] == "5100 L2R, second lens"]:
        fh.write("\t".join(o) + "\n")

# Step 2: the clock table, by both lenses and the rulings.
c1 = {r[0]: r for r in rows(here / "lens1" / "clock-table.tsv")[1:]}
c2 = {r[0]: r for r in rows(here / "lens2" / "clock.tsv")[1:]}
final = {}
for i, r in c1.items():
    if i == "H:ardupilot-h7-clock.tsv":
        continue
    if i in over:
        cls, _, flag = over[i][2].partition(" ")
        final[i] = [i, cls, flag, r[3], r[4], "Ruling: " + over[i][3]]
    elif (r[1], r[2]) == (c2[i][1], c2[i][2]):
        final[i] = c2[i]
    else:
        sys.exit("an unruled clock-table disagreement: " + i)
s_cols = [i.split("|", 1)[1] for i, r in final.items() if r[1] == "S"]
t = "H:ardupilot-h7-clock.tsv"
if t in over:  # the architect's Q2 ruling (AMENDMENTS.md A10): rows are data, rule 1
    final[t] = [t, over[t][2], "", "", "-", "Ruling: " + over[t][3] + ("; S columns " + ", ".join(s_cols) if s_cols else "")]
else:
    final[t] = [t, "S" if s_cols else "D", "", "", "-", ("RULES §3: S columns " + ", ".join(s_cols)) if s_cols else
                "RULES §3: every column V or N; a second oscillator adds a row"]
with open(here / "clock-classes.tsv", "w") as fh:
    fh.write("\t".join(["id", "class", "flag", "tags", "value_at", "reason"]) + "\n")
    for i in [t] + sorted(x for x in final if x != t):
        fh.write("\t".join(final[i]) + "\n")
print("places-recall.tsv: %d new places, %d second-lens rows; clock table %s" % (len(new), len(out) - len(new), final[t][1]))
