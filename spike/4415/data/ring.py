"""U1's pad ring: per side, each power pin's net, and the inside of the ring (under the body)."""
import sys,math,collections
sys.path.insert(0,__import__('os').path.dirname(__file__) or '.'); import an
r,fps,pads,segs,vias,zones,nn=an.run(sys.argv[1],'x')
u1={pn:pd for (ref,pn),pd in pads.items() if ref=='U1'}
p1=u1['1'];print('pad size',p1[5],p1[6],'pin1',p1[:2])
xs=[pd[0] for pd in u1.values()];ys=[pd[1] for pd in u1.values()]
print('ring x',min(xs),max(xs),'y',min(ys),max(ys))
for pn in map(str,range(26,38)): print(' ',pn,u1[pn][2],u1[pn][:2])
# inside the ring: the body square inset from the pads' inner ends
x0,x1,y0,y1=min(xs)+1.0,max(xs)-1.0,min(ys)+1.0,max(ys)-1.0
ins=[s for s in segs if all(x0<p[0]<x1 and y0<p[1]<y1 for p in (s['a'],s['b']))]
inv=[v for v in vias if x0<v['p'][0]<x1 and y0<v['p'][1]<y1]
print('inside ring box',(x0,x1,y0,y1),'segments',len(ins),collections.Counter(s['net'] for s in ins).most_common(8))
print(' vias',len(inv),collections.Counter(v['net'] for v in inv).most_common(8))
pw=[pn for pn,pd in u1.items() if pd[2] in ('VDD_3V3','GND')]
print('power pins',len(pw),sorted(pw,key=int))
# adjacency: runs of consecutive power pins (by number) with alternating nets
pwn=sorted(map(int,pw)); runs=[];cur=[pwn[0]]
for a,b in zip(pwn,pwn[1:]):
    if b==a+1: cur.append(b)
    else: runs.append(cur);cur=[b]
runs.append(cur);print('runs of adjacent power pins',[[ (p,u1[str(p)][2][0]) for p in run] for run in runs if len(run)>1])
