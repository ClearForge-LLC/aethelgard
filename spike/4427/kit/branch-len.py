# AET-WO-4427 (1), kit only: the sense branch's length, as the GND F.Cu track inside the `sense U32.1` keep-out
# (both ends inside its polygon). Text parse of the board; no pcbnew. Usage: python3 -I branch-len.py BOARD
import re, sys
t = open(sys.argv[1]).read()
z = re.search(r'\(zone\b(?:(?!\(zone\b).)*?\(name "sense U32\.1"\).*?\(polygon\s*\(pts(.*?)\)\s*\)', t, re.S)
P = [tuple(map(float, p)) for p in re.findall(r'\(xy ([\d.\-]+) ([\d.\-]+)\)', z.group(1))]
def inside(x, y):
    c = False
    for i in range(len(P)):
        (x1, y1), (x2, y2) = P[i], P[i - 1]
        if (y1 > y) != (y2 > y) and x < x1 + (y - y1) * (x2 - x1) / (y2 - y1): c = not c
    return c
L = n = 0
for m in re.finditer(r'\(segment\s*\(start ([\d.\-]+) ([\d.\-]+)\)\s*\(end ([\d.\-]+) ([\d.\-]+)\)\s*\(width [\d.]+\)\s*\(layer "F\.Cu"\)\s*\(net "GND"\)', t):
    a, b, c, d = map(float, m.groups())
    if inside(a, b) and inside(c, d): L += ((a - c) ** 2 + (b - d) ** 2) ** 0.5; n += 1
print("%s branch %.2f mm in %d segments" % (sys.argv[1].split('/')[-3], L, n))
