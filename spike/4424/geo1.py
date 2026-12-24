# AET-WO-4424 (1), read-only: U30.1's faces on a board. Usage: geo1.py BOARD
import sys, runpy
g = runpy.run_path('/scratch/forge/aet-4423-cache/m/a4a/geo.py', run_name='lib') if False else None
src = open('/scratch/forge/aet-4423-cache/m/a4a/geo.py').read().split('root=parse')[0]
ns = {}; exec(src, ns); parse, kids, one = ns['parse'], ns['kids'], ns['one']
root = parse(open(sys.argv[1]).read())
for fp in kids(root, 'footprint'):
    ref = [p[2] for p in kids(fp, 'property') if p[1] == 'Reference'][0]
    at = one(fp, 'at'); X, Y = float(at[1]), float(at[2]); rot = float(at[3]) if len(at) > 3 else 0
    if ref not in ('U30', 'C95', 'U32', 'R92') and not ref.startswith('C9'): continue
    for pd in kids(fp, 'pad'):
        num = pd[1]
        if ref == 'U30' and num not in ('1', '2', '3', '19', '9'): continue
        pa = one(pd, 'at'); sz = one(pd, 'size'); net = one(pd, 'net')
        px, py = X + float(pa[1]), Y + float(pa[2])
        w, h = float(sz[1]), float(sz[2])
        if rot in (90, 270, -90): w, h = h, w
        print(f"{ref}.{num} {pd[2]} {pd[3]} x {px-w/2:.3f}-{px+w/2:.3f} y {py-h/2:.3f}-{py+h/2:.3f} net {net[-1] if net else None} rot {rot}")
for s in kids(root, 'segment'):
    net = one(s, "net"); n = net[-1]
    st, en, w, ly = one(s, 'start'), one(s, 'end'), float(one(s, 'width')[1]), one(s, 'layer')[1]
    x0, y0, x1, y1 = float(st[1]), float(st[2]), float(en[1]), float(en[2])
    if min(x0, x1) < 123 and max(x0, x1) > 116 and min(y0, y1) < 36 and max(y0, y1) > 31:
        print(f"seg {ly} net {n} w {w} ({x0},{y0})-({x1},{y1})")
