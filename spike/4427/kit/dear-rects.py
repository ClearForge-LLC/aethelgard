# AET-WO-4427 (1), kit only: PROBE-4427-B's input: each GND F.Cu piece the keep-out strands (as stitch-points.py
# finds them), its bounding box grown by GROW mm, as AET_PROBE_DEAR (x0,y0,x1,y1;... mm). pcbnew in the image.
import sys, pcbnew
GROW = float(sys.argv[3]) if len(sys.argv) > 3 else 0.6
a3 = pcbnew.LoadBoard(sys.argv[1]); base = pcbnew.LoadBoard(sys.argv[2]); F = a3.GetLayerID("F.Cu")
def stranded(b):
    out = []
    for z in b.Zones():
        if z.GetIsRuleArea() or z.GetNetname() != "GND" or not z.IsOnLayer(F): continue
        ps = z.GetFilledPolysList(F)
        for i in range(ps.OutlineCount()):
            if z.IsIsland(F, i):
                one = pcbnew.SHAPE_POLY_SET(); one.AddOutline(ps.Outline(i)); out.append(one)
    return out
key = lambda p: (round(p.BBox().Centre().x / 1e5), round(p.BBox().Centre().y / 1e5), round(p.Area() / 1e10))
bk = {key(p) for p in stranded(base)}
rs = []
for p in stranded(a3):
    if key(p) in bk: continue
    bb = p.BBox(); g = GROW * 1e6
    rs.append("%.3f,%.3f,%.3f,%.3f" % ((bb.GetLeft() - g) / 1e6, (bb.GetTop() - g) / 1e6, (bb.GetRight() + g) / 1e6, (bb.GetBottom() + g) / 1e6))
    print("piece %.3f mm2 box %s" % (p.Area() / 1e12, rs[-1]))
print("DEAR=" + ";".join(rs))
