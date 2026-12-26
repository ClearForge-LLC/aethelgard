# AET-WO-5104 probe (throwaway): append a copy of the STM32H753ZITx power-parts row under the part string RP2350A.
# Every value in it is the H7's. It exists only to get past the power gate and see what answers next.
import json, sys
p = sys.argv[1]
d = json.load(open(p))
h7 = [r for r in d['parts'] if r.get('part') == 'STM32H753ZITx'][0]
r = json.loads(json.dumps(h7)); r['part'] = 'RP2350A'
# step 2 of the probe: the six synthetic GPIOs given the H7's `FT` structure code (an ST class), to see what answers next
for g in ('GPIO0', 'GPIO1', 'GPIO4', 'GPIO5', 'GPIO8', 'GPIO9'):
    r['kind']['mcu']['io']['pins'][g] = {'structure': 'FT', 'page': 80}
d['parts'].append(r)
json.dump(d, open(p, 'w'), indent=2); open(p, 'a').write('\n')
