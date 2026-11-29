import sys,math,heapq,collections,json
sys.path.insert(0,__import__('os').path.dirname(__file__) or '.')
import an
K=lambda pt,l:(round(pt[0],4),round(pt[1],4),l)
def graph(net,segs,vias,pads):
    g=collections.defaultdict(list)
    for s in segs:
        if s['net']!=net: continue
        a,b=K(s['a'],s['l']),K(s['b'],s['l']);L=math.dist(s['a'],s['b'])
        g[a].append((b,L,s));g[b].append((a,L,s))
    for v in vias:
        if v['net']!=net: continue
        a,b=K(v['p'],'F.Cu'),K(v['p'],'B.Cu');g[a].append((b,0,v));g[b].append((a,0,v))
    for (ref,pn),pd in pads.items():
        if pd[2]!=net: continue
        for lay in ('F.Cu','B.Cu'):
            if not any(l in(lay,'*.Cu') for l in pd[4]): continue
            ks=[k for k in list(g) if k[2]==lay and abs(k[0]-pd[0])<=pd[5]/2+0.01 and abs(k[1]-pd[1])<=pd[6]/2+0.01]
            node=('pad',ref,pn)
            for k in ks: g[node].append((k,0,{'pad':ref+'.'+pn}));g[k].append((node,0,{'pad':ref+'.'+pn}))
    return g
def dijk(g,src,pred):
    dist={src:0};prev={};pq=[(0,0,src)];c=0
    while pq:
        d,_,u=heapq.heappop(pq)
        if d>dist[u]:continue
        if pred(u): return u,d,prev
        for v,L,o in g[u]:
            nd=d+L
            if nd<dist.get(v,1e9): dist[v]=nd;prev[v]=(u,o);c+=1;heapq.heappush(pq,(nd,c,v))
    return None,None,prev
def trace(prev,u):
    out=[]
    while u in prev: p,o=prev[u];out.append(o);u=p
    return out[::-1]
pcb=sys.argv[1]; ext=json.load(open(sys.argv[2]))
r,fps,pads,segs,vias,zones,nn=an.run(pcb,'x')
bd={}
for gsup in ext['supplies']:
    if gsup['domain']!='VDD_3V3': continue
    for p in gsup['pins']: bd[('VDD_3V3',p['pin'])]=p['r_bound_microohms']
    for p in gsup['returns']: bd[('GND',p['pin'])]=p['r_bound_microohms']
for net in ('VDD_3V3','GND'):
    g=graph(net,segs,vias,pads); vset={K(v['p'],'F.Cu') for v in vias if v['net']==net}
    rows=[]
    for (ref,pn),pd in pads.items():
        if ref!='U1' or pd[2]!=net: continue
        u,d,prev=dijk(g,('pad','U1',pn),lambda k:k in vset)
        if u is None: rows.append((pn,None));continue
        path=trace(prev,u);tl=collections.Counter()
        for o in path:
            if 'a' in o: tl[o['w']]+=math.dist(o['a'],o['b'])
        pp=[o['pad'] for o in path if 'pad' in o and o['pad']!='U1.'+pn]
        rows.append((pn,round(d,3),dict((w,round(l,2)) for w,l in tl.items()),sorted(set(pp)),u[:2],round(math.dist(pd[:2],u[:2]),2),bd.get((net,pn))))
    rows.sort(key=lambda x:-(x[-1] or 0) if len(x)>2 else 0)
    print('==',net)
    for x in rows: print(' ',x)
# the source side: L2.2 / U11 out to its nearest VDD_3V3 via
g=graph('VDD_3V3',segs,vias,pads); vset={K(v['p'],'F.Cu') for v in vias if v['net']=='VDD_3V3'}
u,d,prev=dijk(g,('pad','L2','2'),lambda k:k in vset)
path=trace(prev,u);print('source L2.2 -> via',u,round(d,3),collections.Counter({o['w']:0 for o in path if 'a' in o}), [o['pad'] for o in path if 'pad' in o])
print('n VDD_3V3 vias',len(vset))
