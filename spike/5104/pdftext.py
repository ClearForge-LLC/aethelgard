# AET-WO-5104: a minimal PDF text extractor (no PDF tools are installed on Furnace), enough to find and cite pages
# of the relayed RP2350 documents. Plain objects only (no object streams), Flate streams, fonts' ToUnicode maps.
# Usage: python3 -I pdftext.py <in.pdf> <out dir>   -> <out dir>/p<NNNN>.txt, one per page, PDF page order.
import re, sys, zlib, os

data = open(sys.argv[1], 'rb').read()
out = sys.argv[2]
os.makedirs(out, exist_ok=True)

objs = {}
for m in re.finditer(rb'(\d+) 0 obj\b', data):
    n = int(m.group(1)); s = m.end()
    e = data.find(b'endobj', s)
    objs[n] = data[s:e]

def ref(b, key):
    m = re.search(rb'/' + key + rb'\s+(\d+) 0 R', b)
    return int(m.group(1)) if m else None

def stream(n):
    b = objs[n]; i = b.find(b'stream')
    if i < 0:
        return b''
    j = i + 6
    if b[j:j+2] == b'\r\n': j += 2
    elif b[j:j+1] in b'\r\n': j += 1
    k = b.rfind(b'endstream')
    raw = b[j:k]
    if b'/FlateDecode' in b[:i]:
        try:
            return zlib.decompress(raw)
        except zlib.error:
            return zlib.decompressobj().decompress(raw)
    return raw

cmaps = {}
def cmap(n):
    if n in cmaps:
        return cmaps[n]
    s = stream(n).decode('latin-1'); m = {}; width = 1
    cs = re.search(r'begincodespacerange\s*<([0-9A-Fa-f]+)>', s)
    if cs: width = len(cs.group(1)) // 2
    for blk in re.findall(r'beginbfchar(.*?)endbfchar', s, re.S):
        for a, u in re.findall(r'<([0-9A-Fa-f]+)>\s*<([0-9A-Fa-f]+)>', blk):
            m[int(a, 16)] = bytes.fromhex(u).decode('utf-16-be', 'replace')
    for blk in re.findall(r'beginbfrange(.*?)endbfrange', s, re.S):
        for a, b, u in re.findall(r'<([0-9A-Fa-f]+)>\s*<([0-9A-Fa-f]+)>\s*<([0-9A-Fa-f]+)>', blk):
            a, b, base = int(a, 16), int(b, 16), int(u, 16)
            for c in range(a, b + 1):
                m[c] = chr(base + c - a)
    cmaps[n] = (m, width)
    return cmaps[n]

def fonts_of(page):
    b = objs[page]
    r = ref(b, rb'Resources')
    res = objs[r] if r is not None else b
    fm = re.search(rb'/Font\s*(\d+) 0 R', res)
    fd = objs[int(fm.group(1))] if fm else res
    fd = fd[fd.find(b'/Font'):] if fm is None else fd
    out = {}
    for name, n in re.findall(rb'/([A-Za-z0-9_.+-]+)\s+(\d+) 0 R', fd):
        n = int(n)
        if n in objs and b'/Type /Font' in objs[n] or (n in objs and b'/Type/Font' in objs[n]):
            tu = ref(objs[n], rb'ToUnicode')
            out[name.decode()] = cmap(tu) if tu else ({}, 1)
    return out

def lit(s, i):
    depth, o = 1, bytearray(); i += 1
    while i < len(s) and depth:
        c = s[i]
        if c == 0x5c:
            i += 1; c2 = s[i:i+1]
            esc = {b'n': 10, b'r': 13, b't': 9, b'b': 8, b'f': 12}
            if c2 in esc: o.append(esc[c2])
            elif c2.isdigit():
                d = re.match(rb'[0-7]{1,3}', s[i:i+3]).group(0); o.append(int(d, 8) & 255); i += len(d) - 1
            elif c2 in b'\r\n': pass
            else: o += c2
        elif c == 0x28: depth += 1; o.append(c)
        elif c == 0x29:
            depth -= 1
            if depth: o.append(c)
        else: o.append(c)
        i += 1
    return bytes(o), i

def decode(bs, font):
    m, w = font
    if w == 2:
        return ''.join(m.get(int.from_bytes(bs[k:k+2], 'big'), '?') for k in range(0, len(bs) - 1, 2))
    return ''.join(m.get(c, chr(c)) for c in bs)

def text(content, fonts):
    out, font, i, toks = [], ({}, 1), 0, []
    s = content
    while i < len(s):
        c = s[i:i+1]
        if c == b'(':
            v, i = lit(s, i); toks.append(('s', v)); continue
        if c == b'<' and s[i:i+2] != b'<<':
            j = s.find(b'>', i); h = re.sub(rb'\s', b'', s[i+1:j])
            if re.fullmatch(rb'[0-9A-Fa-f]*', h):
                toks.append(('s', bytes.fromhex((h + b'0' * (len(h) % 2)).decode())))
            i = j + 1; continue
        if c == b'[':
            toks.append(('[', None)); i += 1; continue
        if c == b']':
            arr = []
            while toks and toks[-1][0] != '[':
                arr.append(toks.pop())
            if toks: toks.pop()
            toks.append(('a', list(reversed(arr)))); i += 1; continue
        m = re.match(rb'/[^\s/\[\]()<>]+|[-+]?[0-9.]+|[A-Za-z\'"*]+', s[i:])
        if not m:
            i += 1; continue
        t = m.group(0); i += len(t)
        if t[:1] == b'/' or re.match(rb'[-+]?[0-9.]+$', t):
            toks.append(('v', t)); continue
        op = t.decode('latin-1')
        if op == 'Tf' and len(toks) >= 2:
            font = fonts.get(toks[-2][1][1:].decode('latin-1'), ({}, 1))
        elif op in ('Tj', "'", '"') and toks and toks[-1][0] == 's':
            if op != 'Tj': out.append('\n')
            out.append(decode(toks[-1][1], font))
        elif op == 'TJ' and toks and toks[-1][0] == 'a':
            for k, v in toks[-1][1]:
                if k == 's': out.append(decode(v, font))
                elif k == 'v' and float(v) < -200: out.append(' ')
        elif op in ('Td', 'TD', 'T*', 'Tm', 'ET'):
            if op in ('Td', 'TD') and len(toks) >= 2 and abs(float(toks[-1][1])) < 0.01:
                out.append(' ')
            else:
                out.append('\n')
        toks = []
    return ''.join(out)

def pages(n):
    b = objs[n]
    if re.search(rb'/Type\s*/Pages', b):
        kids = re.search(rb'/Kids\s*\[([^\]]*)\]', b).group(1)
        for k in re.findall(rb'(\d+) 0 R', kids):
            yield from pages(int(k))
    else:
        yield n

root = int(re.search(rb'/Root (\d+) 0 R', data[data.rfind(b'trailer'):]).group(1))
pn = 0
for p in pages(ref(objs[root], rb'Pages')):
    pn += 1
    b = objs[p]; fonts = fonts_of(p)
    cm = re.search(rb'/Contents\s*(\[[^\]]*\]|\d+ 0 R)', b)
    content = b''
    if cm:
        for c in re.findall(rb'(\d+) 0 R', cm.group(1)):
            content += stream(int(c)) + b'\n'
    open(f'{out}/p{pn:04d}.txt', 'w').write(text(content, fonts))
print(pn, 'pages')
