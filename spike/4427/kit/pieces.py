# Kit only (A3b re-measurement 1 and 2): the area of the removing fill's piece holding each gated pad's centre.
import sys, pcbnew
PADS = [("U10", "9"), ("U11", "9"), ("U13", "9"), ("U30", "9")]
LAYERS = ["F.Cu", "B.Cu", "In1.Cu"]
for path in sys.argv[1:]:
    b = pcbnew.LoadBoard(path)
    for ref, num in PADS:
        fp = b.FindFootprintByReference(ref)
        pad = [p for p in fp.Pads() if p.GetNumber() == num][0]
        c = pad.GetPosition()
        net = pad.GetNetname()
        for ln in LAYERS:
            lid = b.GetLayerID(ln)
            area = 0.0
            hits = 0
            for z in b.Zones():
                if z.GetIsRuleArea() or z.GetNetname() != net or not z.IsOnLayer(lid):
                    continue
                ps = z.GetFilledPolysList(lid)
                for i in range(ps.OutlineCount()):
                    one = pcbnew.SHAPE_POLY_SET()
                    one.AddOutline(ps.Outline(i))
                    for h in range(ps.HoleCount(i)):
                        one.AddHole(ps.Hole(i, h))
                    if one.Contains(pcbnew.VECTOR2I(c.x, c.y)):
                        area += one.Area() / 1e12
                        hits += 1
            print(f"{path.split('/')[-3]}\t{ref}.{num}\t{net}\t{ln}\t{area:.1f}\t{hits}")
