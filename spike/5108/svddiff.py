"""Diff two CMSIS-SVD files by absolute register address: size, access and reset value.

usage: python3 -I svddiff.py OLD.svd[.gz] NEW.svd ADDR... -> a report on stdout.
Peripherals' derivedFrom, register dim arrays and clusters are expanded; the reset value and size
default from register, then cluster, then peripheral, then device, as the CMSIS-SVD schema says.
"""
import gzip
import sys
import xml.etree.ElementTree as ET


def num(s):
    s = s.strip().lower()
    if s.startswith("0x"):
        return int(s, 16)
    if s.startswith("0b"):
        return int(s[2:], 2)
    return int(s, 10)  # as Renode's SmartParser: no 0x or 0b prefix is decimal


def txt(e, tag):
    c = e.find(tag)
    return None if c is None or c.text is None else c.text.strip()


def props(e, inherited):
    p = dict(inherited)
    for k in ("size", "resetValue", "access"):
        v = txt(e, k)
        if v is not None:
            p[k] = v
    return p


def dims(e):
    d = txt(e, "dim")
    if d is None:
        return [("", 0)]
    n, inc = num(d), num(txt(e, "dimIncrement"))
    idx = txt(e, "dimIndex")
    names = idx.split(",") if idx and "," in idx else [str(i) for i in range(n)]
    return [(names[i], i * inc) for i in range(n)]


def walk(container, base, prefix, inherited, out):
    for r in container.findall("register"):
        p = props(r, inherited)
        for ix, off in dims(r):
            name = prefix + txt(r, "name").replace("%s", ix).replace("[%s]", ix)
            a = base + num(txt(r, "addressOffset")) + off
            out.setdefault(a, []).append((name, num(p.get("size", "32")), p.get("access"), num(p.get("resetValue", "0"))))
    for c in container.findall("cluster"):
        p = props(c, inherited)
        for ix, off in dims(c):
            cname = txt(c, "name").replace("%s", ix).replace("[%s]", ix)
            walk(c, base + num(txt(c, "addressOffset")) + off, prefix + cname + ".", p, out)


def load(path):
    raw = open(path, "rb").read()
    if raw[:2] == b"\x1f\x8b":
        raw = gzip.decompress(raw)
    dev = ET.fromstring(raw)
    top = props(dev, {})
    periphs = {txt(p, "name"): p for p in dev.find("peripherals").findall("peripheral")}
    out = {}
    for name, p in periphs.items():
        src = periphs.get(p.get("derivedFrom"), p) if p.get("derivedFrom") else p
        regs_from = p if p.find("registers") is not None else src
        inh = props(p, props(src, top))
        base = num(txt(p, "baseAddress"))
        if regs_from.find("registers") is not None:
            walk(regs_from.find("registers"), base, name + ".", inh, out)
    return txt(dev, "name"), txt(dev, "version"), out


def show(v):
    return "absent" if v is None else "; ".join(f"{n} size {s} {a} reset 0x{r:08x}" for n, s, a, r in v)


def main():
    old_p, new_p, *addrs = sys.argv[1:]
    on, ov, old = load(old_p)
    nn, nv, new = load(new_p)
    print(f"old: {on} v{ov}, {len(old)} register addresses")
    print(f"new: {nn} v{nv}, {len(new)} register addresses")
    print("\n## the registers the hello touches")
    for a in addrs:
        a = num(a)
        o, n = old.get(a), new.get(a)
        same = o is not None and n is not None and {x[1:] for x in o} == {x[1:] for x in n}
        print(f"0x{a:08x}  {'SAME' if same else 'DIFFERS'}\n  old: {show(o)}\n  new: {show(n)}")
    only_old = sorted(set(old) - set(new))
    only_new = sorted(set(new) - set(old))
    both = sorted(set(old) & set(new))
    reset = [a for a in both if {x[3] for x in old[a]} != {x[3] for x in new[a]}]
    size = [a for a in both if {x[1] for x in old[a]} != {x[1] for x in new[a]}]
    print("\n## the whole files, by absolute address")
    print(f"in both: {len(both)}; only in old: {len(only_old)}; only in new: {len(only_new)}")
    print(f"reset value differs: {len(reset)}; size differs: {len(size)}")
    for a in reset:
        print(f"  reset 0x{a:08x}  old {show(old[a])}  |  new {show(new[a])}")
    for a in only_old:
        print(f"  only-old 0x{a:08x}  {show(old[a])}")
    for a in only_new:
        print(f"  only-new 0x{a:08x}  {show(new[a])}")


main()
