# AET-WO-5104 item 4: every peripheral address hello_uart takes from a literal pool, by function, named from
# RP2350.svd (base + offset). Usage: python3 -I static.py <objdump -d output> <RP2350.svd>
import re, sys, xml.etree.ElementTree as ET
dis = open(sys.argv[1]).read().splitlines()
per = sorted((int(p.findtext('baseAddress'), 16), p.findtext('name'))
             for p in ET.parse(sys.argv[2]).getroot().iter('peripheral') if p.findtext('baseAddress'))
def name(a):
    best = None
    for b, n in per:
        if b <= a < b + 0x10000:
            best = (n, a - b)
    return best
fn, hits = None, {}
for l in dis:
    m = re.match(r'^[0-9a-f]+ <(.+)>:', l)
    if m:
        fn = m.group(1); continue
    m = re.match(r'^\s*[0-9a-f]+:\s+(?:[0-9a-f]{4} [0-9a-f]{4}|[0-9a-f]{8})\s+\.word\s+0x([0-9a-f]+)', l)
    if m:
        a = int(m.group(1), 16)
        if 0x40000000 <= a < 0x60000000 or 0xd0000000 <= a < 0xd0040000 or 0xe0000000 <= a < 0xe0100000:
            n = name(a)
            hits.setdefault(fn, set()).add(f"{n[0]}+0x{n[1]:x}" if n else hex(a))
for f, s in hits.items():
    print(f"{f:45s} {' '.join(sorted(s))}")
