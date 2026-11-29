"""F7: each covered pin's walk (perpin.py's graph) and the pads it crosses, each charged its larger side
(an upper bound on the length the zero-cost crossing leaves out). Usage: padspan.py DATA_DIR PCB"""
import sys, math, collections
sys.path.insert(0, sys.argv[1])
import an, perpin_graph as pg
r, fps, pads, segs, vias, zones, nn = an.run(sys.argv[2], 'x')
rows = []
for net in ('VDD_3V3', 'GND'):
    g = pg.graph(net, segs, vias, pads); vset = {pg.K(v['p'], 'F.Cu') for v in vias if v['net'] == net}
    for (ref, pn), pd in pads.items():
        if pd[2] != net or not (ref == 'U1' or (ref, pn) in {('L2', '2'), ('U11', '1')}): continue
        u, d, prev = pg.dijk(g, ('pad', ref, pn), lambda k: k in vset)
        if u is None: continue
        crossed = sorted({o['pad'] for o in pg.trace(prev, u) if 'pad' in o and o['pad'] != f'{ref}.{pn}'})
        extra = sum(max(pads[tuple(c.split('.'))][5], pads[tuple(c.split('.'))][6]) for c in crossed)
        rows.append((f'{ref}.{pn}', net, round(d, 3), crossed, round(extra, 3), round(d + extra, 3)))
rows.sort(key=lambda x: -x[5])
for x in rows: print('\t'.join(map(str, x)))
print('pins crossing a pad:', sum(1 for x in rows if x[3]), 'of', len(rows), '; worst charged', max(x[5] for x in rows))
