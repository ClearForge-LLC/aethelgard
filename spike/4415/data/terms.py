import json,sys
d=json.load(open(sys.argv[1]))
print('spec sha', d.get('specification_sha256'), 'engine', d.get('engine_version'))
for g in d['supplies']:
    print('==', g['domain'], 'limit', g['limit_millivolts'], 'load', g['load_milliamps'], 'drop uV', g['drop_bound_microvolts'], 'src', g.get('source'), 'ret', g.get('return', g.get('ret_pin')))
    def worst(v):
        b=[(p.get('r_bound_microohms'),p.get('pin')) for p in v]
        return max(b, key=lambda x: x[0] or 0) if b else None
    print('  supply worst', worst(g['pins']), ' return worst (R11)', worst(g['returns']))
    print('  shared', g.get('shared'))
    for o in g['others']:
        print('  other: %5d mA entry %s charge %s | %s' % (o['milliamps'], o['entry_bound_microohms'], o['charge_microvolts'], o['what'][:110]))
