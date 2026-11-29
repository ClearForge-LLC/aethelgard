import sys,math
sys.path.insert(0,__import__('os').path.dirname(__file__) or '.'); import an
for tag,p in (('BEFORE','/home/forge/.cache/aet-4413/probe/rail3-out/sentinel-03.kicad_pcb'),('AFTER','/home/forge/.cache/aet-4413/probe/s03b/out/sentinel-03.kicad_pcb')):
    r,fps,pads,segs,vias,zones,nn=an.run(p,tag); print('==',tag)
    print(' parts',{k:fps[k][:2] for k in ('J4','U10','J5','J6','J7','J8','U11','U13','U30','U31','U32','C95','C3','C16','C19','L2') if k in fps})
    for site,lab in (((98.25,90.625),'pin130 old via'),((90.625,105.75),'pin33 old via')):
        def dseg(s,q):
            (ax,ay),(bx,by)=s['a'],s['b'];dx,dy=bx-ax,by-ay;L=dx*dx+dy*dy
            t=0 if L==0 else max(0,min(1,((q[0]-ax)*dx+(q[1]-ay)*dy)/L));return math.dist(q,(ax+t*dx,ay+t*dy))
        hs=[(s['net'],s['l'],round(dseg(s,site),3)) for s in segs if dseg(s,site)<0.75]
        hv=[(v['net'],round(math.dist(v['p'],site),3)) for v in vias if math.dist(v['p'],site)<1.0]
        print(' ',lab,site,'segs',sorted(set(hs)),'vias',hv)
