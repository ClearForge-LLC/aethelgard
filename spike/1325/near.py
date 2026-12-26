#!/usr/bin/env python3
"""AET-WO-1325: near.py BOARD X_UM Y_UM -- every courtyard within 1 mm of the keep-out square (3.5 mm) of a hole at (X, Y)
on the outline, with its gap (negative: inside). Used on the hole mutant's boards (FEEDBACK, the placer mutant)."""
import sys, math
def parse(s):
    st=[[]]; i=0; n=len(s)
    while i<n:
        c=s[i]
        if c=='(': st.append([]); i+=1
        elif c==')': t=st.pop(); st[-1].append(t); i+=1
        elif c.isspace(): i+=1
        elif c=='"':
            j=i+1
            while s[j]!='"':
                j+= 2 if s[j]=='\\' else 1
            st[-1].append(s[i+1:j]); i=j+1
        else:
            j=i
            while j<n and s[j] not in '() \t\n"': j+=1
            st[-1].append(s[i:j]); i=j
    return st[0][0]
def kids(n,h): return [c for c in n if isinstance(c,list) and c and c[0]==h]
t=parse(open(sys.argv[1]).read()); hx_um,hy_um=int(sys.argv[2]),int(sys.argv[3])
r=kids(t,'gr_rect')[0]; ox,oy=float(kids(r,'start')[0][1]),float(kids(r,'start')[0][2])
hx,hy=ox+hx_um/1000,oy+hy_um/1000; k=3.5
for fp in kids(t,'footprint'):
    if fp[1].startswith('MountingHole'): continue
    at=kids(fp,'at')[0]; fx,fy=float(at[1]),float(at[2]); rot=math.radians(float(at[3]) if len(at)>3 else 0)
    ref=[p[2] for p in kids(fp,'property') if p[1]=='Reference'][0]
    pts=[]
    for g in fp:
        if isinstance(g,list) and g and g[0].startswith('fp_') and any(isinstance(c,list) and c[:2]==['layer','F.CrtYd'] for c in g):
            for c in g:
                if isinstance(c,list) and c and c[0] in ('start','end','center','xy'): pts.append((float(c[1]),float(c[2])))
                if isinstance(c,list) and c and c[0]=='pts': pts += [(float(q[1]),float(q[2])) for q in c[1:]]
    if not pts: continue
    # KiCad rotation: board y down, angle counter-clockwise on screen
    ws=[(fx+px*math.cos(rot)+py*math.sin(rot), fy-px*math.sin(rot)+py*math.cos(rot)) for px,py in pts]
    x0,x1=min(p[0] for p in ws),max(p[0] for p in ws); y0,y1=min(p[1] for p in ws),max(p[1] for p in ws)
    gx=max(hx-k-x1, x0-(hx+k)); gy=max(hy-k-y1, y0-(hy+k)); gap=max(gx,gy)
    if gap<1.0: print(f"  {ref}: courtyard {'INSIDE' if gap<0 else 'clear'} of H5's area by {gap:.3f} mm")
