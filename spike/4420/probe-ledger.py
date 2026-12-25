#!/usr/bin/env python3
"""AET-WO-4420 Amendment 1, measured before stage B builds: every schema-3 ledger row, with the member or group it
falls to.

usage: python3 -I spike/4420/probe-ledger.py RELEASE.tar STOCK_DIR OUT.tsv

RELEASE.tar is Tviburi's release tarball (container/TVIBURI's). STOCK_DIR holds Renode's stm32h7.repl, stm32h743.repl
and stm32h753.repl, each checked against the MANIFEST's `stock` line. The table goes to OUT.tsv; the summary goes to
stdout. Exit 1 if any row falls to no member and no group, or to more than one member (the amendment's stop).

How a row falls (Amendment 1, with what v0.3.0 holds):
- `field` and `bench` rows name a guard class in `peripheral`. The row falls to the restate member that declares an
  instance of that class (`name: Tviburi.Class @`). A class that no member declares, but that a MANIFEST `class` line
  pairs with a `retype` line, is one the consumer's own platform retypes; its row falls to no member (flagged).
- `model` rows name a stock class and its instances. With `guarded_by`, the row falls as the guard's class does, and
  its instances must be the ones that member cancels (`name: @none`). Without it, it falls to the H7 group.
- `tag` and `canned` rows name stock registrations; they fall to the H7 group.
- The H7 group holds only rows whose instance, tag or registration is in the three stock files, never "anything
  left over".
- Checked too: each restate member declares exactly one guard class (else exit 2); an instance the consumer retypes
  is in the stock files, and an unguarded `model` row's instance or a `canned` registration is not one a member
  cancels (else a stop).
"""
import collections
import hashlib
import io
import json
import re
import sys
import tarfile

DECL = re.compile(r"^([A-Za-z_][A-Za-z0-9_]*):\s*([A-Za-z][A-Za-z0-9_.]*)\s*@")
CANCEL = re.compile(r"^([A-Za-z_][A-Za-z0-9_]*):\s*@none\s*$")
TAG = re.compile(r'Tag <(0x[0-9A-Fa-f]+), (0x[0-9A-Fa-f]+)> "([^"]+)"')


def die(msg):
    print(f"probe-ledger: {msg}", file=sys.stderr)
    sys.exit(2)


def main(tar_path, stock_dir, out_path):
    with tarfile.open(tar_path) as t:
        members = {m.name: t.extractfile(m).read() for m in t.getmembers() if m.isfile()}
    manifest = members["MANIFEST"].decode().splitlines()
    files = [l.split()[2] for l in manifest if l.startswith("file ") and l.split()[2].endswith(".repl")]
    for l in manifest:
        if l.startswith("file "):
            _, sha, name = l.split()
            if hashlib.sha256(members[name]).hexdigest() != sha:
                die(f"{name}: not its `file` line")
    stock = {}
    for l in manifest:
        if l.startswith("stock "):
            _, sha, path = l.split()
            name = path.rsplit("/", 1)[1]
            data = open(f"{stock_dir}/{name}", "rb").read()
            if hashlib.sha256(data).hexdigest() != sha:
                die(f"{name}: not its `stock` line")
            stock[name] = data.decode()
    if sorted(stock) != ["stm32h7.repl", "stm32h743.repl", "stm32h753.repl"]:
        die(f"stock files: {sorted(stock)}")

    # What each restate member declares: guard classes, and the stock instances it cancels.
    declares, cancels = collections.defaultdict(set), collections.defaultdict(set)
    for f in files:
        for l in members[f].decode().splitlines():
            m = DECL.match(l)
            if m and m.group(2).startswith("Tviburi."):
                declares[m.group(2)].add(f)
            m = CANCEL.match(l)
            if m:
                cancels[f].add(m.group(1))
    per_file = collections.Counter(f for fs in declares.values() for f in fs)
    for f in files:
        if per_file[f] != 1:
            die(f"{f} declares {per_file[f]} guard classes, not one")
    cancelled = {i: f for f, insts in cancels.items() for i in insts}
    retyped = {}  # guard class -> the instances the consumer retypes to it
    pair = {l.split()[1]: l.split()[2] for l in manifest if l.startswith("class ")}
    for l in manifest:
        if l.startswith("retype "):
            _, cls, inst = l.split()
            retyped.setdefault(pair[cls], set()).add(inst)

    # The H7 platform's own registrations, from the three stock files.
    instances, tags = {}, set()
    for name, text in stock.items():
        for l in text.splitlines():
            m = DECL.match(l)
            if m:
                instances[m.group(1)] = m.group(2)
            for a, b, n in TAG.findall(l):
                tags.add((n, int(a, 16), int(b, 16)))

    lines = members["LEDGER.jsonl"].decode().splitlines()
    head = json.loads(lines[0])
    if head.get("schema") != 3:
        die(f"ledger schema {head.get('schema')}")
    table, stops = [], []
    for n, line in enumerate(lines[1:], start=2):
        r = json.loads(line)
        kind, per = r["row"], r["peripheral"]
        key = f"{r.get('register', '')}.{r.get('field', '')}".strip(".")
        to, why = None, ""
        if kind in ("field", "bench"):
            owners = declares.get(per, set())
            if len(owners) == 1:
                to, why = next(iter(owners)), f"declares {per}"
            elif len(owners) > 1:
                stops.append(n)
                to, why = "+".join(sorted(owners)), f"{per} declared by {len(owners)} members"
            elif per in retyped:
                absent = sorted(i for i in retyped[per] if i not in instances)
                to, why = "-", f"{per}: no member; the consumer retypes {','.join(sorted(retyped[per]))}"
                if absent:
                    stops.append(n)
                    why += f"; not in the stock files: {','.join(absent)}"
            else:
                stops.append(n)
                to, why = "-", f"{per}: no member, not retyped"
        elif kind == "model":
            insts = r["instances"]
            missing = [i for i in insts if i not in instances]
            g = r.get("guarded_by")
            if missing:
                stops.append(n)
                to, why = "-", f"instances not in the stock files: {missing}"
            elif g:
                owners = declares.get(g, set())
                if len(owners) == 1:
                    f = next(iter(owners))
                    if set(insts) - cancels[f]:
                        stops.append(n)
                        why = f"{f} does not cancel {sorted(set(insts) - cancels[f])}"
                    else:
                        why = f"guarded by {g}; cancels {','.join(insts)}"
                    to = f
                elif g in retyped:
                    to, why = "-", f"guarded by {g}: no member; the consumer retypes {','.join(sorted(retyped[g]))}"
                else:
                    stops.append(n)
                    to, why = "-", f"guarded by {g}: {len(owners)} members"
            elif any(i in cancelled for i in insts):
                stops.append(n)
                to, why = "-", f"{per}: {[i for i in insts if i in cancelled]} cancelled by a member"
            else:
                to, why = "H7", f"{per} at {','.join(insts)}"
        elif kind == "tag":
            a, b = (int(x, 16) for x in r["range"].split("-"))
            if (r["register"], a, b) in tags:
                to, why = "H7", f"stock tag {r['register']} {r['range']}"
            else:
                stops.append(n)
                to, why = "-", f"tag {r['register']} {r['range']} not in the stock files"
        elif kind == "canned":
            if r["register"] in cancelled:
                stops.append(n)
                to, why = "-", f"canned {r['register']} is cancelled by {cancelled[r['register']]}"
            elif r["register"] in instances:
                to, why = "H7", f"stock {instances[r['register']]} {r['register']}"
            else:
                stops.append(n)
                to, why = "-", f"canned {r['register']} not in the stock files"
        else:
            stops.append(n)
            to, why = "-", f"row kind {kind}"
        table.append((n, kind, r.get("state", "-"), per, key, to, why))

    with open(out_path, "w") as o:
        o.write("line\trow\tstate\tperipheral\tregister.field\tfalls_to\twhy\n")
        for t in table:
            o.write("\t".join(str(x) for x in t) + "\n")

    print(f"release {head['release']}, ledger schema 3, {len(table)} rows")
    print(f"members ({len(files)} restate files, load order): {' '.join(files)}")
    by = collections.Counter(t[5] for t in table)
    for f in files + ["H7", "-"]:
        print(f"  {f}: {by.get(f, 0)}")
    other = set(by) - set(files) - {"H7", "-"}
    for f in sorted(other):
        print(f"  {f}: {by[f]}  (more than one member)")
    nomember = collections.Counter((t[3], t[6].split(": ", 1)[1]) for t in table if t[5] == "-" and "retypes" in t[6])
    states = collections.Counter((t[2], "member" if t[5] in files else t[5]) for t in table)
    print("state by destination:")
    for (st, to), c in sorted(states.items()):
        print(f"  {st} -> {to}: {c}")
    for (per, why), c in sorted(nomember.items()):
        print(f"  no member, retyped by the consumer: {per}: {c} rows ({why})")
    print(f"stops (no member and no group, or more than one member): {len(stops)}"
          + (f", lines {stops[:20]}" if stops else ""))
    return 1 if stops else 0


if __name__ == "__main__":
    if len(sys.argv) != 4:
        die("usage: probe-ledger.py RELEASE.tar STOCK_DIR OUT.tsv")
    sys.exit(main(*sys.argv[1:]))
