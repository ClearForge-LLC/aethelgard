"""AET-WO-4424 stage 2 probe A6: Sentinel-03 as committed, U32 tied by R92
and U30 bound, nothing else. Two passes, as ci/plant-s03-bound.py: the first
writes placeholder hashes, the second takes the CLI's named ones from its
refusal. Usage: python3 -I spike/4424/s2/a6.py OUT_DIR [REFUSAL.json]
"""
import json, os, re, sys

out = sys.argv[1]
expected = None
if len(sys.argv) > 2:
    err = json.loads(open(sys.argv[2]).read().strip().splitlines()[-1])["error"]
    assert err["kind"] == "ConditionAcknowledgementDrifted", err
    expected = dict(re.findall(r"`([^`]+)` expects condition_sha256 ([0-9a-f]{64})", err["message"]))
spec = json.load(open("examples/sentinel-03.json"))
u32 = spec["power"]["rail_monitors"][0]
assert u32["reference"] == "U32" and "tie" not in u32
u32["tie"] = {"reference": "R92", "part": "CRCW0402_Z_0"}
spec["radio_modules"][0]["enable"]["monitor_bound"] = True
acks = spec["acknowledge_conditions"]
added = [{"id": "monitor_tap_judged:U30", "reason": "the tap is extract's to judge on the routed board (AET-WO-4424 stage 2 probe)"}]
if expected is not None:
    print("expected:", sorted(expected))
    for a in acks:
        if a["id"] in expected:
            a["condition_sha256"] = expected[a["id"]]
for a in added:
    a["condition_sha256"] = "0" * 64 if expected is None else expected[a["id"]]
    acks.append(a)
os.makedirs(os.path.join(out, "scenarios", "sentinel-03"), exist_ok=True)
json.dump(spec, open(os.path.join(out, "s03.json"), "w"), indent=2)
src = "scenarios/sentinel-03"
for name in sorted(os.listdir(src)):
    s = json.load(open(os.path.join(src, name)))
    s["base"] = "../../s03.json"
    json.dump(s, open(os.path.join(out, "scenarios", "sentinel-03", name), "w"), indent=2)
print(os.path.join(out, "s03.json"))
