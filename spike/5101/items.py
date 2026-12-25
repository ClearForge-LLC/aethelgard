"""AET-WO-5101 step 3: every item of the five files, with its span, so that
"read in full, item by item" is a count and not a claim.

An item is a `fn`, `struct`, `enum`, `union`, `trait`, `type`, `const`,
`static`, `macro_rules!`, `impl` or `mod` at file level, plus every `fn`,
`const` or `type` directly inside an `impl` or `trait` block, and the items
of an inline `mod` (recursively). An item inside a fn body is part of its fn
(5100's leaf rule). `#[cfg(test)]` modules are listed with kind `test-mod`
and not entered.

Usage: items.py <repo> <path> [<path> ...] > items.tsv
Columns: path, line, end, kind, name, lines, in5100 (the 5100 places.tsv ids
whose path, kind and name match, else "-").
"""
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


def main():
    repo = pathlib.Path(sys.argv[1])
    places = list(csv.reader(open(repo / "spike/5100/places.tsv"), delimiter="\t", quoting=csv.QUOTE_NONE))
    hdr = places[0]
    P = [dict(zip(hdr, r)) for r in places[1:]]
    w = sys.stdout
    w.write("path\tline\tend\tkind\tname\tlines\tin5100\n")
    for rel in sys.argv[2:]:
        text = (repo / rel).read_text()
        clean = strip(text)
        for a, b, kind, name in items(clean, 0, len(clean), False):
            ids = [p["id"] for p in P if p["path:line"].rsplit(":", 1)[0] == rel and p["kind"] == kind and p["name"].rstrip(":") == name]
            w.write("%s\t%d\t%d\t%s\t%s\t%d\t%s\n" % (rel, a, b, kind, name, b - a + 1, ",".join(ids) or "-"))


main()
