# geo.py <board> <refs...>: absolute pad centres and courtyard bbox per footprint (KiCad rotates CCW visually, y down)
import re, sys, math
t = open(sys.argv[1]).read()
want = set(sys.argv[2:])
def rot(x, y, a):
    r = math.radians(a)
    return (x*math.cos(r) + y*math.sin(r), -x*math.sin(r) + y*math.cos(r))
i = 0
for m in re.finditer(r'\n\t\(footprint "([^"]+)"', t):
    s = m.start(); depth = 0; j = t.index('(', s)
    for k in range(j, len(t)):
        if t[k] == '(': depth += 1
        elif t[k] == ')':
            depth -= 1
            if depth == 0: break
    body = t[j:k+1]
    ref = re.search(r'\(property "Reference" "([^"]+)"', body).group(1)
    if want and ref not in want: continue
    at = re.search(r'^\(footprint "[^"]+"\s*.*?\(at ([-\d.]+) ([-\d.]+)(?: ([-\d.]+))?\)', body, re.S)
    ox, oy, a = float(at.group(1)), float(at.group(2)), float(at.group(3) or 0)
    xs = []; ys = []
    for c in re.finditer(r'\(fp_(?:line|rect)\s+\(start ([-\d.]+) ([-\d.]+)\)\s+\(end ([-\d.]+) ([-\d.]+)\).*?\(layer "F.CrtYd"\)', body, re.S):
        for (x, y) in ((c.group(1), c.group(2)), (c.group(3), c.group(4))):
            rx, ry = rot(float(x), float(y), a); xs.append(ox+rx); ys.append(oy+ry)
    pads = []
    for p in re.finditer(r'\(pad "([^"]*)" \w+ \w+\s+\(at ([-\d.]+) ([-\d.]+)', body):
        rx, ry = rot(float(p.group(2)), float(p.group(3)), a)
        pads.append(f'{p.group(1)}@({ox+rx:.2f},{oy+ry:.2f})')
    cy = f'crtyd x {min(xs):.2f}..{max(xs):.2f} y {min(ys):.2f}..{max(ys):.2f}' if xs else 'crtyd ?'
    print(ref, m.group(1).split(':')[1], f'at ({ox},{oy}) rot {a:g}', cy, ' '.join(p for p in pads if not p.startswith('@')))
