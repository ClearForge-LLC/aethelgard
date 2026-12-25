"""AET-WO-4427 (1), kit only: two `check fill --rows` outputs compared: islands per net and layer (count, mm2), the
islands only one has (by centre within 0.15 mm and area within 0.05 mm2), and touch rows that differ.
Usage: python3 -I cmp.py BEFORE AFTER"""
import sys
def rd(p):
    rows=[l.rstrip('\n').split('\t') for l in open(p)]
    isl=[(r[1],r[2],float(r[3]),float(r[4]),float(r[5])) for r in rows if r[0]=='island']
    tch={(r[1],r[2],r[3]):r[4] for r in rows if r[0]=='touch'}
    return isl,tch
(a,ta),(b,tb)=rd(sys.argv[1]),rd(sys.argv[2])
def tot(L):
    d={}
    for n,l,ar,_,_ in L: c,s=d.get((n,l),(0,0)); d[(n,l)]=(c+1,s+ar)
    return d
da,db=tot(a),tot(b)
for k in sorted(set(da)|set(db)):
    x,y=da.get(k,(0,0)),db.get(k,(0,0))
    print(f"{k[0]:8} {k[1]:7} {x[0]:4} {x[1]:9.3f} -> {y[0]:4} {y[1]:9.3f}  ({y[0]-x[0]:+d}, {y[1]-x[1]:+.3f})")
print(f"total    {len(a):4} {sum(i[2] for i in a):9.3f} -> {len(b):4} {sum(i[2] for i in b):9.3f}")
m=lambda i,L: any(i[0]==j[0] and i[1]==j[1] and abs(i[3]-j[3])<0.15 and abs(i[4]-j[4])<0.15 and abs(i[2]-j[2])<0.05 for j in L)
for i in a:
    if not m(i,b): print("  only before", i)
for i in b:
    if not m(i,a): print("  only after ", i)
for k in sorted(set(ta)|set(tb)):
    if ta.get(k)!=tb.get(k): print("  touch", k, ta.get(k), "->", tb.get(k))
