"""AET-WO-4418 (1), E1: two mutations of an emitted schematic's embedded `lib_symbols`, nothing else touched.

    python3 -I e1.py EMITTED.kicad_sch OUTDIR

Writes OUTDIR/e1-control.kicad_sch (the emitted bytes), e1-retyped.kicad_sch (the first `bidirectional` pin inside
`lib_symbols` retyped `passive`: a symbol that is no longer the pinned library's) and e1-conflict.kicad_sch (every
pin inside `lib_symbols` retyped `output`, so pins on one net conflict: the control that KiCad judges the embedded
types). Prints each mutation's count of changed pins.
"""
import re
import sys

src, out = sys.argv[1:]
text = open(src).read()
start = text.index("(lib_symbols")
depth, end = 0, None
for i in range(start, len(text)):
    if text[i] == "(":
        depth += 1
    elif text[i] == ")":
        depth -= 1
        if depth == 0:
            end = i + 1
            break
block = text[start:end]
pin = re.compile(r"\(pin (\w+) ")


def write(name, body, n):
    open(f"{out}/e1-{name}.kicad_sch", "w").write(text[:start] + body + text[end:])
    print(f"ANSWER 4418 e1-{name}-built: {n} pin type(s) changed in lib_symbols")


write("control", block, 0)
write("retyped", block.replace("(pin bidirectional ", "(pin passive ", 1), int("(pin bidirectional " in block))
conflict, n = pin.subn(lambda m: "(pin output ", block)
write("conflict", conflict, sum(1 for m in pin.finditer(block) if m.group(1) != "output"))
