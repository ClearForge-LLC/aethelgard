# AET-WO-4424 (1), read-only: U30.1's faces on a board. Usage: geo1.py BOARD
import sys
# The S-expression reader, copied from AET-WO-4423 A4a's geo.py (scratch kit), so this file stands alone.
def parse(t):
    st=[[]]; i=0; n=len(t)
    while i<n:
        c=t[i]
        if c=='(': st.append([]); i+=1
        elif c==')': x=st.pop(); st[-1].append(x); i+=1
        elif c.isspace(): i+=1
        elif c=='"':
            j=i+1; b=[]
            while t[j]!='"':
                if t[j]=='\\': j+=1
                b.append(t[j]); j+=1
            st[-1].append(''.join(b)); i=j+1
        else:
            j=i
            while j<n and not t[j].isspace() and t[j] not in '()': j+=1
            st[-1].append(t[i:j]); i=j
    return st[0][0]
def kids(x,h): return [c for c in x if isinstance(c,list) and c and c[0]==h]
def one(x,h):
    k=kids(x,h); return k[0] if k else None

root = parse(open(sys.argv[1]).read())
for fp in kids(root, 'footprint'):
    ref = [p[2] for p in kids(fp, 'property') if p[1] == 'Reference'][0]
    at = one(fp, 'at'); X, Y = float(at[1]), float(at[2]); rot = float(at[3]) if len(at) > 3 else 0
    if ref not in ('U30', 'C95', 'U32', 'R92') and not ref.startswith('C9'): continue
    for pd in kids(fp, 'pad'):
        num = pd[1]
        if ref == 'U30' and num not in ('1', '2', '3', '19', '9'): continue
        pa = one(pd, 'at'); sz = one(pd, 'size'); net = one(pd, 'net')
        # KiCad: a pad's `at` is in the footprint's frame; y down, rotation counter-clockwise on screen.
        import math
        t = math.radians(rot); dx, dy = float(pa[1]), float(pa[2])
        px, py = X + dx * math.cos(t) + dy * math.sin(t), Y - dx * math.sin(t) + dy * math.cos(t)
        w, h = float(sz[1]), float(sz[2])
        if rot in (90, 270, -90): w, h = h, w
        print(f"{ref}.{num} {pd[2]} {pd[3]} x {px-w/2:.3f}-{px+w/2:.3f} y {py-h/2:.3f}-{py+h/2:.3f} net {net[-1] if net else None} rot {rot}")
for s in kids(root, 'segment'):
    net = one(s, "net"); n = net[-1]
    st, en, w, ly = one(s, 'start'), one(s, 'end'), float(one(s, 'width')[1]), one(s, 'layer')[1]
    x0, y0, x1, y1 = float(st[1]), float(st[2]), float(en[1]), float(en[2])
    if min(x0, x1) < 123 and max(x0, x1) > 116 and min(y0, y1) < 36 and max(y0, y1) > 31:
        print(f"seg {ly} net {n} w {w} ({x0},{y0})-({x1},{y1})")
