# AET-WO-4421 (1): a foreign verdict's stable projection and its sha256. The noise is every field that differed between
# two identical runs of main's CLI (M2): /boot/log_kept_bytes, /memory/*, /boot/instructions and /boot/summarised/*/count
# and last_ns (s03-dshot). /input/sha256 is the platform's sha256, whose header names the DMA model's pin, so it is
# printed beside the hash rather than in it. Usage: python3 -I proj.py VERDICT.json...
import hashlib, json, re, sys
NOISE = re.compile(r"^/(boot/log_kept_bytes|memory/.*|boot/instructions|boot/summarised/\d+/(count|last_ns)|input/sha256)$")
def flat(o, p=""):
    if isinstance(o, dict):
        for k, x in o.items():
            yield from flat(x, f"{p}/{k}")
    elif isinstance(o, list):
        for i, x in enumerate(o):
            yield from flat(x, f"{p}/{i}")
    else:
        yield p, o
for f in sys.argv[1:]:
    v = json.load(open(f))
    kept = [(k, x) for k, x in flat(v) if not NOISE.match(k)]
    h = hashlib.sha256(json.dumps(kept, separators=(",", ":")).encode()).hexdigest()
    print(f"{h}  input={v['input']['sha256'][:16]}  fields={len(kept)}  {f.split('/')[-1]}")
