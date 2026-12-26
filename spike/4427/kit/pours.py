import json,sys
for p in sys.argv[1:]:
    d=json.load(open(p)); c=d.get('capacitance_ladder') or {}
    print(p.split('/')[-2], ' '.join(f"{b['buck']}/{b['layer'][:2]} {b['square_millimetres']}" for b in c.get('buck_copper',[])), '| rung', c.get('rung'), {k:v for k,v in c.items() if k not in ('buck_copper',)} if c else d.get('error'))
