# AET-WO-4421 (1): a foreign verdict's stable projection and its sha256. The noise is every field that differed between
# two identical runs of main's CLI (M2): /boot/log_kept_bytes, /memory/*, /boot/instructions and /boot/summarised/*/count
# and last_ns (s03-dshot). /input/sha256 is the platform's sha256, whose header names the DMA model's pin, so it is
# printed beside the hash rather than in it. AET-WO-4421 (2): --no-path also leaves out /input/path, the directory the
# kit generated the platform into (M2's /cache/gen, (2)'s /cache/gen6), a choice of the kit, not of the CLI or the model.
# Usage: python3 -I proj.py [--no-path] VERDICT.json...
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
args = sys.argv[1:]
if args[:1] == ["--no-path"]:
    args = args[1:]
    NOISE = re.compile(NOISE.pattern[:-2] + "|input/path)$")
for f in args:
    v = json.load(open(f))
    kept = [(k, x) for k, x in flat(v) if not NOISE.match(k)]
    h = hashlib.sha256(json.dumps(kept, separators=(",", ":")).encode()).hexdigest()
    print(f"{h}  input={v['input']['sha256'][:16]}  fields={len(kept)}  {f.split('/')[-1]}")
