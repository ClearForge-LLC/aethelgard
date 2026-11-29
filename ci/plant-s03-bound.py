"""AET-WO-4416 (2), ruled 2026-11-29T12:52Z: Sentinel-03 planted with both
parts on VDD_3V3_RF bound to a rail monitor, so readiness credits each,
conditionally, and `verify --fab-out` reaches `extract`, which refuses both
taps by name (`monitor_untapped`): the copper does not tap them, and nothing
is written. Run as `python3 -I ci/plant-s03-bound.py OUT_DIR` from the
repository root: writes OUT_DIR/s03-bound.json and its scenarios under
OUT_DIR/scenarios/sentinel-03/, each rebased onto it.

The plant, from examples/sentinel-03.json as committed:
- U30 binds U32 (`monitor_bound`);
- a second monitor, U33 (U32's part and bypass part, bypass C96), drives
  U31's OE in place of U32 and is bound there;
- U33's load row (U32's, for one input) and U13's loss current 1 mA up, so
  the power tree still accounts for every part;
- the three conditions the plant adds, acknowledged.
"""

import json
import os
import sys

out = sys.argv[1]
spec = json.load(open("examples/sentinel-03.json"))
power = spec["power"]
u32 = power["rail_monitors"][0]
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
acks.append(dict(hyst[0], id="supervisor_hysteresis_typical:U33"))
for device in ["U30", "U31.B"]:
    acks.append(
        {
            "id": "monitor_tap_judged:" + device,
            "reason": "the tap is extract's to judge on the routed board (AET-WO-4416 plant)",
        }
    )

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
