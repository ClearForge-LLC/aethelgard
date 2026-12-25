"""AET-WO-4424 stage 2: a copy of an emitted board with every sense keep-out zone (`(name "sense ...")`) removed and
nothing else changed, so `check fill --rows` measures the same copper's fill without them (the fill file's `base`).
Usage: python3 -I strip-sense.py IN OUT"""
import sys
lines = open(sys.argv[1]).read().split("\n")
out, i, cut = [], 0, []
while i < len(lines):
    if lines[i] == "\t(zone" and any('(name "sense ' in l for l in lines[i:i + 6]):
        j = i + 1
        while lines[j] != "\t)":
            j += 1
        cut.append(next(l.strip() for l in lines[i:j] if '(name "sense ' in l))
        i = j + 1
        continue
    out.append(lines[i]); i += 1
assert cut, "no sense keep-out"
open(sys.argv[2], "w").write("\n".join(out))
print("removed", cut, "lines", len(lines) - len(out))
