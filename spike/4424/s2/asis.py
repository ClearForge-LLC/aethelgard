"""AET-WO-4424 stage 2: examples/sentinel-03.json as committed, with its
scenarios rebased onto the copy, for the measurement runner. A second
argument (a refusal) is ignored: the committed board carries its hashes.
Usage: python3 -I spike/4424/s2/asis.py OUT_DIR [IGNORED]"""
import json, os, shutil, sys

out = sys.argv[1]
os.makedirs(os.path.join(out, "scenarios", "sentinel-03"), exist_ok=True)
shutil.copyfile("examples/sentinel-03.json", os.path.join(out, "s03.json"))
src = "scenarios/sentinel-03"
for name in sorted(os.listdir(src)):
    s = json.load(open(os.path.join(src, name)))
    s["base"] = "../../s03.json"
    json.dump(s, open(os.path.join(out, "scenarios", "sentinel-03", name), "w"), indent=2)
print(os.path.join(out, "s03.json"))
