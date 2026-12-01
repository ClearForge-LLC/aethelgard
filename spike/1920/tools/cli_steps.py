#!/usr/bin/env python3
"""AET-WO-1920 (1): the CLI steps the heaviest tests repeat, each timed as its own process.

Run in the pinned tools image from the repository root, the CLI at argv[1], scratch at argv[2]. Each step is
one `aethelgard` call on the exact input a test builds (the test and line are named); it prints
`step<TAB>seconds<TAB>exit<TAB>kind<TAB>maxrss_kib<TAB>cpu_s`, maxrss being the largest process's and cpu_s the
user+system seconds of the call and its children (both from wait4's rusage); cpu_s over seconds is its parallelism.
Stdlib only; run with python3 -I.
"""
import copy
import json
import os
import resource
import subprocess
import sys
import time

CLI, SCRATCH = sys.argv[1], sys.argv[2]
ONLY = sys.argv[3] if len(sys.argv) > 3 else "all"  # "split": only the extract with the supply gate off
S03 = json.load(open("examples/sentinel-03.json"))
os.makedirs(SCRATCH, exist_ok=True)


def write(label, v):
    d = os.path.join(SCRATCH, label)
    os.makedirs(d, exist_ok=True)
    p = os.path.join(d, "spec.json")
    with open(p, "w") as f:
        json.dump(v, f, indent=2)
    return p


def run(step, args):
    t0 = time.monotonic()
    p = subprocess.Popen([CLI] + args, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, stdin=subprocess.DEVNULL)
    out = p.stdout.read()
    _, raw, ru = os.wait4(p.pid, 0)
    p.returncode = status = os.waitstatus_to_exitcode(raw)
    dt = time.monotonic() - t0
    kind = ""
    try:
        v = json.loads(out.decode().strip().splitlines()[-1])
        kind = (v.get("error") or {}).get("kind", "ok" if v.get("ok") else "")
    except Exception:  # noqa: BLE001
        kind = "unparsed"
    print(f"{step}\t{dt:.1f}\t{status}\t{kind}\t{ru.ru_maxrss}\t{ru.ru_utime + ru.ru_stime:.1f}", flush=True)
    return v if kind != "unparsed" else None


def board_of(label):
    d = os.path.join(SCRATCH, label, "out")
    return next(os.path.join(d, f) for f in os.listdir(d) if f.endswith(".kicad_pcb"))


def gated(v, limit_mv=110):  # crates/aethelgard-cli/tests/common/supply.rs gated()
    v = copy.deepcopy(v)
    st = v["board"]["stackup"]
    for key, value, source in [("outer_copper_min_um", 30, "test: 1 oz foil plus plating, at least"),
                               ("plane_copper_min_um", 15, "test: 1/2 oz foil, at least"),
                               ("plating_min_um", 18, "test: the fabricator's average hole plating"),
                               ("copper_temperature_max_c", 125, "test: the load's junction maximum")]:
        cites = (st.get(key) or {}).get("cites") if isinstance(st.get(key), dict) else None
        st[key] = {"value": value, "source": source}
        if cites is not None:
            st[key]["cites"] = cites
    limits = [{"domain": "VDD_3V3", "max_millivolts": limit_mv, "source": "test: the limit"}]
    limits += [l for l in v.get("power", {}).get("drop_limits", []) if l["domain"] != "VDD_3V3"]
    v["power"]["drop_limits"] = limits
    return v


if ONLY == "split":
    # Where an S03 extract's time goes: the same extract with `power.drop_limits` absent (the supply gate
    # off, as supply_tier1:100 runs S01), against the gated run above; reuses step 1's board.
    B = board_of("s03")
    v = copy.deepcopy(S03)
    v.get("power", {}).pop("drop_limits", None)
    run("extract s03, supply gate off (ok)", ["extract", "--board", B, "--spec", write("off", v)])
    # supply_tier1:193's refusal with the VDD_5V limit first instead of last: is the refusal reached only after
    # the earlier limits are modelled (the per-limit loop, eda/src/supply.rs ~1785)?
    v = gated(S03)
    v["power"]["drop_limits"].insert(0, {"domain": "VDD_5V", "max_millivolts": 250, "source": "test: the limit"})
    run("extract VDD_5V limit first (SupplyTerminalMissing?)", ["extract", "--board", B, "--spec", write("five-first", v)])
    sys.exit(0)

# 1. Sentinel-03's emit, as every S03 test runs it (supply_tier1 s03_board, via_ring s03_emitted, ...).
s03 = write("s03", S03)
run("emit s03 (ok)", ["emit", "--file", s03, "--out", os.path.join(SCRATCH, "s03", "out")])
B = board_of("s03")

# 2. Extracts on that board (supply_tier1).
run("extract gated(s03,110) (ok, supply_tier1:211)", ["extract", "--board", B, "--spec", write("g110", gated(S03))])
v = gated(S03)
del v["board"]["stackup"]["outer_copper_min_um"]
run("extract no outer_copper_min_um (SupplyInputUndeclared, supply_tier1:137)",
    ["extract", "--board", B, "--spec", write("noouter", v)])
v = gated(S03)
v["power"]["drop_limits"].append({"domain": "VDD_5V", "max_millivolts": 250, "source": "test: the limit"})
run("extract VDD_5V limit (SupplyTerminalMissing, supply_tier1:193)",
    ["extract", "--board", B, "--spec", write("five", v)])
v = copy.deepcopy(S03)
v["power"]["drop_limits"] = []
run("extract no drop limits (DropLimitUndeclared, supply_tier1:100)",
    ["extract", "--board", B, "--spec", write("nolimits", v)])

# 3. Refused emits (via_ring:245, fanout:121).
v = copy.deepcopy(S03)
for c in v["net_constraints"]:
    if c["net_name"] in ("IMU_SCK", "IMU_MOSI"):
        c["max_capacitance_femtofarads"] = 12000
run("emit IMU 12000 fF (CapacitanceOverBound, via_ring:245)",
    ["emit", "--file", write("over", v), "--out", os.path.join(SCRATCH, "over", "out")])
v = copy.deepcopy(S03)
next(d for d in v["voltage_domains"] if d["id"] == "VDD_3V3")["fanout_max_um"] = 1000
run("emit fanout 1000 um (FanoutUnmet, fanout:121)",
    ["emit", "--file", write("fan1000", v), "--out", os.path.join(SCRATCH, "fan1000", "out")])
