"""AET-WO-4415c Q2: planted DRC cases on the gate's own prepared Sentinel-03 board (scratch). Usage: cases.py PREPARED OUT"""
import os, re, shutil, sys
src, out = sys.argv[1], sys.argv[2]
board = open(os.path.join(src, "input.kicad_pcb")).read()
dru = open(os.path.join(src, "input.kicad_dru")).read()
NECK = """(rule "neck_U31"
\t(condition "A.NetName == 'VDD_3V3_RF' && A.intersectsCourtyard('U31')")
\t(constraint track_width (min 0.2mm) (max 0.2mm)))
"""
A = ("83.625 88.125", "83.625 88.25")   # inside U31's courtyard, at pad 14
B = ("83.625 87.625", "83.625 88.125")  # crosses the courtyard's edge
C = ("83.625 87.625", "83.875 87.625")  # outside, its half-width reaching in
def far(t):  # a VDD_3V3_RF segment well away from U31
    for m in re.finditer(r'\t\(segment\n\t\t\(start ([-\d.]+) ([-\d.]+)\)\n\t\t\(end ([-\d.]+) ([-\d.]+)\)\n\t\t\(width 0.5\)\n\t\t\(layer "F.Cu"\)\n\t\t\(net "VDD_3V3_RF"\)', t):
        x, y = float(m.group(1)), float(m.group(2))
        if abs(x - 80.3) > 20 or abs(y - 90.25) > 20:
            return (f"{m.group(1)} {m.group(2)}", f"{m.group(3)} {m.group(4)}")
FAR = far(board)
def narrow(t, seg):
    a = f"\t(segment\n\t\t(start {seg[0]})\n\t\t(end {seg[1]})\n\t\t(width 0.5)\n\t\t(layer \"F.Cu\")\n\t\t(net \"VDD_3V3_RF\")"
    assert t.count(a) == 1, seg
    return t.replace(a, a.replace("(width 0.5)", "(width 0.2)"))
def dru_with(where):
    if where is None: return dru
    if where == "after": return dru + NECK
    i = dru.index('(rule "class_POWER_track_width"')
    return dru[:i] + NECK + dru[i:]
cases = {
  "0-baseline": ([], None),
  "1-A-narrow-no-rule": ([A], None),
  "2-A-narrow-rule-after": ([A], "after"),
  "3-ABC-narrow-rule-after": ([A, B, C], "after"),
  "4-ABC-narrow-rule-before": ([A, B, C], "before"),
  "5-ABC-and-far-narrow-rule-after": ([A, B, C, FAR], "after"),
}
for name, (segs, where) in cases.items():
    d = os.path.join(out, name)
    shutil.copytree(src, d)
    t = board
    for s in segs: t = narrow(t, s)
    open(os.path.join(d, "input.kicad_pcb"), "w").write(t)
    open(os.path.join(d, "input.kicad_dru"), "w").write(dru_with(where))
print("far segment:", FAR)
