"""AET-WO-4416 (2), ruled 2026-11-29T12:52Z: Sentinel-03 planted with both
parts on VDD_3V3_RF bound to a rail monitor, so readiness credits each,
conditionally, and `verify --fab-out` reaches `extract`, which refuses both
taps by name (`monitor_untapped`): the copper does not tap them, and nothing
is written. Run as `python3 -I ci/plant-s03-bound.py OUT_DIR` from the
repository root: writes OUT_DIR/s03-bound.json and its scenarios under
OUT_DIR/scenarios/sentinel-03/, each rebased onto it.

`AET-WO-4418` I4: an acknowledgement binds its condition's text by
`condition_sha256`, which only the CLI computes (`readiness::condition_sha256`
over the text `readiness::conditions` gives). So the plant runs twice:
first with every acknowledgement it adds at a placeholder hash (64 zeros),
which `aethelgard validate` refuses as `ConditionAcknowledgementDrifted`,
naming each one's expected hash; then as
`python3 -I ci/plant-s03-bound.py OUT_DIR REFUSAL.json`, which reads that
refusal and gives each acknowledgement the plant added the hash the CLI
named for its own condition. The plant's added current also moves one
committed condition's text, Q1's `input_path_resistance_at_25c` (it quotes
the input current and the drop), so that acknowledgement is bound again at
its new text the same way (`REBOUND`). No hash is copied or written here,
and a refusal that names any other acknowledgement, or misses one, is an
error.

The plant, from examples/sentinel-03.json as committed:
- U30 binds U32 (`monitor_bound`), and U32 senses through its tie R92
  (`CRCW0402_Z_0`, R70's held jumper row) beside U30.1 (`AET-WO-4424`,
  ruled 2026-12-24T09:53Z R1), so U30's rail side is credited drop-bounded;
- a second monitor, U33 (U32's part and bypass part, bypass C96), drives
  U31's OE in place of U32 and is bound there;
- U33's load row (U32's, for one input) and U13's loss current 1 mA up, so
  the power tree still accounts for every part;
- the three conditions the plant adds, acknowledged.
"""

import json
import os
import re
import sys

out = sys.argv[1]
PLACEHOLDER = "0" * 64
# Committed acknowledgements whose condition text the plant moves.
REBOUND = ["input_path_resistance_at_25c:Q1"]
expected = None
if len(sys.argv) > 2:
    # The CLI's refusal, its last line: `aethelgard validate`'s JSON.
    refusal = json.loads(open(sys.argv[2]).read().strip().splitlines()[-1])
    error = refusal["error"]
    assert error["kind"] == "ConditionAcknowledgementDrifted", error
    expected = dict(
        re.findall(r"`([^`]+)` expects condition_sha256 ([0-9a-f]{64})", error["message"])
    )
spec = json.load(open("examples/sentinel-03.json"))
power = spec["power"]
u32 = power["rail_monitors"][0]
assert u32["reference"] == "U32" and "tie" not in u32, u32
u32["tie"] = {"reference": "R92", "part": "CRCW0402_Z_0"}
power["rail_monitors"].append(
    {
        "reference": "U33",
        "part": u32["part"],
        "rail": u32["rail"],
        "bypass": {"reference": "C96", "part": u32["bypass"]["part"]},
    }
)
spec["radio_modules"][0]["enable"]["monitor_bound"] = True
oe = [c for c in power["uart_crossings"][0]["controls"] if c["pin"] == "OE"]
assert len(oe) == 1 and oe[0]["monitor"] == "U32", oe
oe[0]["monitor"] = "U33"
oe[0]["monitor_bound"] = True
load = [l for l in power["loads"] if l.get("reference") == "U32"]
assert len(load) == 1, load
u33 = dict(load[0])
u33["reference"] = "U33"
u33["source"] = (
    "TI SBVS193D p. 7, 7.5: IDD at most 500 nA, output not connected; its RESET drives "
    "U31's OE, one input; 1 mA rounded up (U33, the AET-WO-4416 plant)"
)
power["loads"].append(u33)
u13 = [r for r in power["regulators"] if r["reference"] == "U13"]
assert len(u13) == 1
u13[0]["junction"]["loss_at_milliamps"] += 1
acks = spec["acknowledge_conditions"]
hyst = [a for a in acks if a["id"] == "supervisor_hysteresis_typical:U32"]
assert len(hyst) == 1, hyst
planted = [
    {
        "id": "supervisor_hysteresis_typical:U33",
        "reason": hyst[0]["reason"],
    }
] + [
    {
        "id": "monitor_tap_judged:" + device,
        "reason": "the tap is extract's to judge on the routed board (AET-WO-4416 plant)",
    }
    for device in ["U30", "U31.B"]
]
if expected is not None:
    ids = sorted([a["id"] for a in planted] + REBOUND)
    assert sorted(expected) == ids, (sorted(expected), ids)
    for a in acks:
        if a["id"] in REBOUND:
            a["condition_sha256"] = expected[a["id"]]
for a in planted:
    a["condition_sha256"] = PLACEHOLDER if expected is None else expected[a["id"]]
    acks.append(a)

os.makedirs(os.path.join(out, "scenarios", "sentinel-03"), exist_ok=True)
with open(os.path.join(out, "s03-bound.json"), "w") as f:
    json.dump(spec, f, indent=2)
    f.write("\n")
src = "scenarios/sentinel-03"
for name in sorted(os.listdir(src)):
    s = json.load(open(os.path.join(src, name)))
    assert s["base"] == "../../examples/sentinel-03.json", (name, s["base"])
    s["base"] = "../../s03-bound.json"
    with open(os.path.join(out, "scenarios", "sentinel-03", name), "w") as f:
        json.dump(s, f, indent=2)
        f.write("\n")
print(os.path.join(out, "s03-bound.json"))
