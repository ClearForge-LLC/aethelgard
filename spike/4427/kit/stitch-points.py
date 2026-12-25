# AET-WO-4427 (1), kit only: for each GND F.Cu piece the sense keep-outs strand (a never-fill piece marked an island
# on the board as emitted whose centre no base island has), the point inside it farthest from its edge, kept only
# when a 0.72 mm via fits there: its disk inside the piece (so >= the fill's clearance from F.Cu copper and outside
# the keep-out), >= 0.2 mm from every non-GND item on B.Cu, inside In1's GND zone and >= 0.2 mm from its GND_PWR zone,
# and >= 0.2 mm (hole to hole 0.25) from every other via. pcbnew in the image.
# Usage: python3 stitch-points.py A3_NEVER BASE_NEVER  -> one line per stranded piece, then STITCH=x,y;...
import sys, pcbnew
VIA_R = 360000; CLR = 200000; MARGIN = 10000  # 10 um past every bound: the router's check is exact
a3 = pcbnew.LoadBoard(sys.argv[1]); base = pcbnew.LoadBoard(sys.argv[2])
F = a3.GetLayerID("F.Cu"); Bl = a3.GetLayerID("B.Cu"); I1 = a3.GetLayerID("In1.Cu")
def stranded(b):
    """The GND F.Cu pieces KiCad marks islands on a never re-save (each zone keeping its islands)."""
    out = []
    for z in b.Zones():
        if z.GetIsRuleArea() or z.GetNetname() != "GND" or not z.IsOnLayer(F): continue
        ps = z.GetFilledPolysList(F)
        for i in range(ps.OutlineCount()):
            if not z.IsIsland(F, i): continue
            one = pcbnew.SHAPE_POLY_SET(); one.AddOutline(ps.Outline(i))
            for h in range(ps.HoleCount(i)): one.AddHole(ps.Hole(i, h))
            out.append(one)
    return out
A = stranded(a3); Bs = stranded(base)
def key(p):
    c = p.BBox().Centre(); return (round(c.x / 1e5), round(c.y / 1e5), round(p.Area() / 1e10))
bk = {key(p) for p in Bs}
new = [p for p in A if key(p) not in bk]
others = []  # non-GND B.Cu items, In1 GND_PWR, vias
for t in a3.GetTracks():
    if t.Type() == pcbnew.PCB_VIA_T:
        others.append(("via", t.GetPosition(), VIA_R))
bcu = []
segs = []  # non-GND B.Cu tracks: (ax, ay, bx, by, half width), judged by exact segment distance
for t in a3.GetTracks():
    if t.Type() == pcbnew.PCB_TRACE_T and t.GetNetname() != "GND" and t.GetLayer() == Bl:
        a, e = t.GetStart(), t.GetEnd(); segs.append((a.x, a.y, e.x, e.y, t.GetWidth() / 2))
def segd(x, y, ax, ay, bx, by):
    dx, dy = bx - ax, by - ay; L = dx * dx + dy * dy
    u = 0 if L == 0 else max(0, min(1, ((x - ax) * dx + (y - ay) * dy) / L))
    return ((x - ax - u * dx) ** 2 + (y - ay - u * dy) ** 2) ** 0.5
for fp in a3.GetFootprints():
    for p in fp.Pads():
        if p.GetNetname() != "GND" and p.IsOnLayer(Bl): bcu.append(p.GetEffectivePolygon(Bl, pcbnew.ERROR_INSIDE))
yards = []  # the router lays no via in a courtyard
for fp in a3.GetFootprints():
    for lay in (pcbnew.F_CrtYd, pcbnew.B_CrtYd):
        c = fp.GetCourtyard(lay)
        if c.OutlineCount(): yards.append(c)
gz = [z for z in a3.Zones() if not z.GetIsRuleArea() and z.GetNetname() == "GND" and z.IsOnLayer(I1)]
pz = [z for z in a3.Zones() if not z.GetIsRuleArea() and z.GetNetname() == "GND_PWR" and z.IsOnLayer(I1)]
def disk(x, y, r):
    s = pcbnew.SHAPE_POLY_SET(); s.NewOutline()
    import math
    for k in range(32):
        a = 2 * math.pi * k / 32; s.Append(int(x + r * math.cos(a)), int(y + r * math.sin(a)))
    return s
def ok(x, y, piece):
    d = disk(x, y, VIA_R + MARGIN)
    inside = pcbnew.SHAPE_POLY_SET(d); inside.BooleanSubtract(piece)
    if inside.Area() > 0: return False
    g = disk(x, y, VIA_R + CLR + MARGIN)
    for c in yards:
        q = pcbnew.SHAPE_POLY_SET(d); q.BooleanIntersection(c)
        if q.OutlineCount(): return False
    if any(segd(x, y, *sg[:4]) - sg[4] < VIA_R + CLR + 1000 for sg in segs): return False
    for s in bcu:
        q = pcbnew.SHAPE_POLY_SET(g); q.BooleanIntersection(s)
        if q.OutlineCount(): return False
    v = pcbnew.VECTOR2I(x, y)
    if not any(z.Outline().Contains(v) for z in gz): return False
    for z in pz:
        q = pcbnew.SHAPE_POLY_SET(g); q.BooleanIntersection(z.Outline())
        if q.OutlineCount(): return False
    for _, pos, r in others:
        if (pos.x - x) ** 2 + (pos.y - y) ** 2 < (VIA_R + r + CLR) ** 2: return False
    return True
pts = []
for p in sorted(new, key=lambda p: -p.Area()):
    bb = p.BBox(); best = None
    step = 125000  # the router's grid (route::PITCH_NM, absolute): a via off it does not read back
    up = lambda v: -(-v // step) * step
    for x in range(up(bb.GetLeft()), bb.GetRight(), step):
        for y in range(up(bb.GetTop()), bb.GetBottom(), step):
            if p.Contains(pcbnew.VECTOR2I(x, y)) and ok(x, y, p):
                best = (x, y); break
        if best: break
    c = bb.Centre()
    print(f"piece {p.Area()/1e12:.3f} mm2 centre ({c.x/1e6:.1f}, {c.y/1e6:.1f}) via {'(%.3f, %.3f)' % (best[0]/1e6, best[1]/1e6) if best else 'none fits'}")
    if best: pts.append(f"{best[0]/1e6:.3f},{best[1]/1e6:.3f}")
print("stranded", len(new), "STITCH=" + ";".join(pts))
