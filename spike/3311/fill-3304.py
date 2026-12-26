# AET-WO-3311 (E): 3310's silicon results into AET-WO-3304.bench.md's B2 result cells, by the line each row of
# bench/aet/rows.tsv names. Only a line's trailing empty result cells are written; anything else is refused.
#   python3 -I spike/3311/fill-3304.py RESULTS.md   (run from the repository root; rewrites the sheet in place)
import re, sys
SHEET = "docs/work-orders/AET-WO-3304.bench.md"
res = {}
for l in open(sys.argv[1]):
    c = [x.strip() for x in l.split("|")]
    if len(c) == 11 and re.match(r"^3304-", c[1]):
        res[c[1]] = dict(raw=c[6].strip("`"), masked=c[7], v=c[8], note=c[9])
rows = {}
for l in open("bench/aet/rows.tsv").read().splitlines()[1:]:
    f = l.split("\t")
    if f[0].startswith("3304-B2-") and f[2].startswith(SHEET + ":"):  # B1 is prose: filled by hand
        rows.setdefault(int(f[2].split(":")[1]), []).append(f[0])
lines = open(SHEET).read().split("\n")
def verdict(r):
    return "**disagree** (" + r["note"] + ")" if r["v"] == "disagree" else r["v"]
# OTYPER and TIMINGR are prose rows (:151, :154); their result cells are the "| Bench | | |" line of the table after.
ot = [i for i in ("3304-B2-OT", "3304-B2-TI") if rows.pop(int(next(
    l.split("\t")[2].split(":")[1] for l in open("bench/aet/rows.tsv") if l.startswith(i + "\t"))))]
assert len(ot) == 2
b = lines.index("| Bench | | |")
assert lines[b - 2] == "| | GPIOB.OTYPER | I2C1.TIMINGR |", lines[b - 2]
lines[b] = "| Bench | %s |" % " | ".join("`%s` & mask `%s`: %s" % (res[i]["raw"], res[i]["masked"].strip("`"), verdict(res[i])) for i in ot)
n = 2
for ln, ids in sorted(rows.items()):
    l = lines[ln - 1]
    if len(ids) == 1 and ids[0].startswith("3304-B2-") and ids[0][8:].isdigit():
        r = res[ids[0]]
        assert l.endswith("| | | |"), (ln, l)
        lines[ln - 1] = l[: -len("| | | |")] + "| `%s` | %s | %s |" % (r["raw"], r["masked"], verdict(r))
    else:  # a record row: Bench status, Bench value
        assert l.endswith("| | |"), (ln, l)
        st = [i for i in ids if i.endswith(".S")]
        va = [i for i in ids if not i.endswith(".S")]
        cell = lambda xs, f: ", ".join(f(res[i]) for i in xs) or "-"
        lines[ln - 1] = l[: -len("| | |")] + "| %s | %s |" % (
            cell(st, lambda r: "`%s` %s" % (r["raw"], verdict(r))),
            cell(va, lambda r: "`%s` (%s)" % (r["raw"], r["v"])))
    n += len(ids)
open(SHEET, "w").write("\n".join(lines))
print("filled", n, "rows on", len(rows), "lines")
