import sys,math
sys.path.insert(0,'.'); sys.argv=[sys.argv[0]]
exec(open('perpin.py').read().split("pcb=sys.argv[1]")[0])
import an
for tag,p in (('BEFORE','/home/forge/.cache/aet-4413/probe/rail3-out/sentinel-03.kicad_pcb'),('AFTER','/home/forge/.cache/aet-4413/probe/s03b/out/sentinel-03.kicad_pcb')):
    r,fps,pads,segs,vias,zones,nn=an.run(p,tag)
    for net,ref,pn in (('GND','U11','1'),('VDD_3V3','L2','2')):
        g=graph(net,segs,vias,pads); vset={K(v['p'],'F.Cu') for v in vias if v['net']==net}
        u,d,prev=dijk(g,('pad',ref,pn),lambda k:k in vset)
        near=sorted(round(math.dist(v['p'],pads[(ref,pn)][:2]),2) for v in vias if v['net']==net and math.dist(v['p'],pads[(ref,pn)][:2])<3)
        print(tag,net,ref+'.'+pn,'routed',d,'via',u and u[:2],'vias within 3 mm',near)
