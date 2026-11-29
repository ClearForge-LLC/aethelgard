"""What occupies the nearest via sites, inward and outward, of each missed U1 power pin (M3)."""
import sys,math,collections
sys.path.insert(0,__import__('os').path.dirname(__file__) or '.'); import an
pcb=sys.argv[1]; pins=sys.argv[2].split(',')
r,fps,pads,segs,vias,zones,nn=an.run(pcb,'x')
def dseg(s,q):
    (ax,ay),(bx,by)=s['a'],s['b'];dx,dy=bx-ax,by-ay;L=dx*dx+dy*dy
    t=0 if L==0 else max(0,min(1,((q[0]-ax)*dx+(q[1]-ay)*dy)/L));return math.dist(q,(ax+t*dx,ay+t*dy))
for pn in pins:
    X,Y,net,_,_,w,h=pads[('U1',pn)]
    # inward unit vector toward the body centre, along the pad's long axis
    if w>h: u=(1 if X<100 else -1,0)
    else: u=(0,1 if Y<100 else -1)
    for lab,d in (('in',1.40),('out',-1.40)):
        q=(X+u[0]*d,Y+u[1]*d)
        hs=sorted({(s['net'],s['l'],round(dseg(s,q),2)) for s in segs if dseg(s,q)<0.7},key=lambda x:x[2])
        hv=sorted([(v['net'],round(math.dist(v['p'],q),2)) for v in vias if math.dist(v['p'],q)<0.9],key=lambda x:x[1])
        hp=sorted([(k[0]+'.'+k[1],p[2],round(math.dist(p[:2],q),2)) for k,p in pads.items() if k!=('U1',pn) and math.dist(p[:2],q)<0.9],key=lambda x:x[2])[:3]
        print(f"U1.{pn} {net} {lab} site {tuple(round(c,3) for c in q)}: segs {hs[:4]} vias {hv[:3]} pads {hp}")
