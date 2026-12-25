import csv
import pathlib
import re
import sys

ITEM = re.compile(
    r"^[ \t]*(?:#\[[^\]]*\][ \t]*)*(?:pub(?:\([^)]*\))?\s+)?(?:(?:const|async|unsafe|extern\s+\"[^\"]*\")\s+)*"
    r"(fn|struct|enum|union|trait|type|const|static|macro_rules!|impl|mod)\b\s*(?:<[^{;]*?>\s*)?([A-Za-z_][A-Za-z0-9_]*)?",
    re.M,
)


def strip(text):
    """Blank comments and string/char literals, keeping every newline."""
    out, i, n = [], 0, len(text)
    while i < n:
        c = text[i]
        if text.startswith("//", i):
            j = text.find("\n", i)
            j = n if j < 0 else j
            out.append(" " * (j - i)); i = j
        elif text.startswith("/*", i):
            depth, j = 0, i
            while j < n:
                if text.startswith("/*", j):
                    depth += 1; j += 2
                elif text.startswith("*/", j):
                    depth -= 1; j += 2
                    if depth == 0:
                        break
                else:
                    j += 1
            out.append(re.sub(r"[^\n]", " ", text[i:j])); i = j
        elif re.match(r'r(#*)"', text[i:i + 10]) and (i == 0 or not (text[i - 1].isalnum() or text[i - 1] == "_")):
            m = re.match(r'r(#*)"', text[i:])
            close = '"' + m.group(1)
            j = text.index(close, i + len(m.group(0))) + len(close)
            out.append(re.sub(r"[^\n]", " ", text[i:j])); i = j
        elif c == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            out.append(re.sub(r"[^\n]", " ", text[i:j + 1])); i = j + 1
        elif c == "'" and re.match(r"'(\\.|[^\\'\n])'", text[i:i + 4]) or (c == "'" and re.match(r"'\\(x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]+\})'", text[i:i + 12])):
            m = re.match(r"'(\\x[0-9a-fA-F]{2}|\\u\{[0-9a-fA-F]+\}|\\.|[^\\'\n])'", text[i:])
            out.append(" " * len(m.group(0))); i += len(m.group(0))
        else:
            out.append(c); i += 1
    return "".join(out)


def end_of(clean, start):
    """The offset just past the item starting at `start`: its `{ … }` block,
    or its `;` when a `;` comes before any `{` at depth 0."""
    depth, j, n = 0, start, len(clean)
    while j < n:
        c = clean[j]
        if c in "([":
            depth += 1
        elif c in ")]":
            depth -= 1
        elif c == ";" and depth == 0:
            return j + 1, None
        elif c == "{" and depth == 0:
            d, k = 0, j
            while k < n:
                if clean[k] == "{":
                    d += 1
                elif clean[k] == "}":
                    d -= 1
                    if d == 0:
                        return k + 1, (j + 1, k)
                k += 1
            raise ValueError("unbalanced at %d" % j)
        j += 1
    raise ValueError("no end at %d" % start)


def line(clean, i):
    return clean.count("\n", 0, i) + 1


def items(clean, lo, hi, inner):
    """Items between offsets lo and hi. `inner`: inside an impl or trait,
    where only fn, const and type are items."""
    out, j = [], lo
    while True:
        m = ITEM.search(clean, j, hi)
        if not m:
            return out
        kind, name = m.group(1), m.group(2) or ""
        start = m.start(1)
        # the item's own first line: back up over attribute lines above it
        if inner and kind not in ("fn", "const", "type"):
            j = m.end()
            continue
        if kind == "impl":
            hdr_end = clean.index("{", m.end()) if "{" in clean[m.end():hi] else m.end()
            name = " ".join(clean[m.start(1) + 4:hdr_end].split())
        try:
            e, body = end_of(clean, m.end())
        except ValueError:
            j = m.end()
            continue
        # A module under #[cfg(test)]: the attribute just above the item,
        # with only whitespace or other attributes between.
        above = clean[max(0, start - 300):start]
        is_test = kind == "mod" and re.search(r"#\[cfg\(test\)\](\s*#\[[^\]]*\])*\s*(pub(\([^)]*\))?\s+)?$", above) is not None
        k = "test-mod" if is_test else kind
        out.append((line(clean, start), line(clean, e - 1), k, name))
        if body and not is_test and kind in ("impl", "trait"):
            out += items(clean, body[0], body[1], True)
        elif body and not is_test and kind == "mod":
            out += items(clean, body[0], body[1], False)
        j = e
    return out


import os, subprocess
TOK = re.compile(subprocess.check_output(["bash", "spike/5100/places.sh", "tokens"], text=True).strip(), re.I)
ATTR = re.compile(r"^\s*(//|#!?\[)")
def count(rel):
    text = pathlib.Path(rel).read_text()
    clean = strip(text)
    raw = text.split("\n")
    its = items(clean, 0, len(clean), False)
    # spans with leading comment/attribute lines credited (amendment 2)
    spans = []
    for a, b, k, n in its:
        s = a
        while s - 1 >= 1 and ATTR.match(raw[s - 2]):
            s -= 1
        spans.append((s, b, k, n, a))
    res = {}
    for ln, t in enumerate(raw, 1):
        if not TOK.search(t):
            continue
        inner = None
        for s, b, k, n, a in spans:
            if s <= ln <= b and (inner is None or (b - s) < (inner[1] - inner[0])):
                inner = (s, b, k, n, a)
        if inner and inner[2] == "test-mod":
            continue
        key = (inner[2], inner[3], inner[4]) if inner else ("file", "<file>", 0)
        res[key] = res.get(key, 0) + 1
    return res
tot_items = tot_lines = 0
per = {}
files = sorted(p for p in subprocess.check_output(["rg", "--files", "-g", "*.rs"] + __import__("glob").glob("crates/*/src"), text=True).split() if not re.search(r"(^|/)tests?\.rs$|/tests/", p))
for f in files:
    r = count(f)
    c = f.split("/")[1]
    per.setdefault(c, [0, 0, 0])
    per[c][0] += len(r); per[c][1] += sum(r.values()); per[c][2] += sum(1 for k in r if k[0] == "file")
    for k, v in sorted(r.items(), key=lambda x: x[0][2]):
        print("%s\t%s\t%s\t%d\t%d" % (f, k[0], k[1], k[2], v), file=sys.stderr)
for c, (i, l, fl) in sorted(per.items()):
    print("%s\t%d items\t%d lines\t%d file-level" % (c, i, l, fl)); tot_items += i; tot_lines += l
print("TOTAL\t%d items\t%d token lines\t%d files" % (tot_items, tot_lines, len(files)))
