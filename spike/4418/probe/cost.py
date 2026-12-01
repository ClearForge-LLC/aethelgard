"""AET-WO-4418 (1): each proposed specification rule's arithmetic, as a stand-in, over every committed specification.

    python3 -I spike/4418/probe/cost.py SPEC...     from the repository root

The rules do not exist yet; this restates each proposal so its cost on the committed boards is known before any is
built. One `ANSWER 4418 cost <rule> <spec>: ...` line per (rule, spec) the rule would refuse or that is near its bound,
then one summary line per rule. Integer arithmetic only, as the IR's rules are.
"""
import json
import sys

PARTS = json.load(open("crates/aethelgard-ir/data/power-parts.json"))["parts"]
CRYSTAL_CL = {}
for p in PARTS:
    k = p.get("kind", {})
    if isinstance(k, dict) and "crystal" in k:
        CRYSTAL_CL[p["part"]] = k["crystal"]["load_femtofarads"]["value"]

refused = {}


def say(rule, spec, text, refuse):
    print(f"ANSWER 4418 cost {rule} {spec}: {'REFUSED ' if refuse else ''}{text}")
    if refuse:
        refused.setdefault(rule, []).append(spec)


def i1(spec, d):
    """0.8473 R C <= t_rise, C the larger declared max_capacitance of SDA and SCL, t_rise the smaller declared bound.
    In integers: 8473 R C_fF <= t_ns 10^10 (0.8473 = 8473/10^4; R C_fF is in 1e-15 s; t_ns in 1e-9 s)."""
    nets = {c["net_name"]: c for c in d.get("net_constraints", [])}
    for b in d.get("i2c_buses", []):
        cs = [nets[n["net"]] for n in (b["sda"], b["scl"]) if n["net"] in nets]
        if not cs:
            say("I1", spec, f"bus {b['id']}: no constraint on SDA/SCL (validate refuses this today?)", False)
            continue
        c = max(x["max_capacitance_femtofarads"] for x in cs)
        t = min(x["max_rise_time_nanoseconds"] for x in cs)
        r = b["pull_up_ohms"]
        rise_ps = 8473 * r * c // 10_000_000  # 0.8473 R C, in ps
        margin = t * 1000 - rise_ps
        rmax = t * 10**10 // (8473 * c)
        say("I1", spec, f"bus {b['id']}: R {r} ohm, C_max {c} fF, bound {t} ns: 0.8473RC = {rise_ps / 1000:.1f} ns, "
            f"R ceiling {rmax} ohm, margin {margin / 1000:.1f} ns", 8473 * r * c > t * 10**10)


def i3(spec, d):
    """CL - S_max <= C1 C2 / (C1 + C2) <= CL, for S_max in 0, 3, 5, 7 pF (stray held nowhere: the rule's open input)."""
    h = (d.get("mcu") or {}).get("hse") or {}
    x = h.get("crystal")
    if not x:
        return
    c1, c2 = x["load_caps_femtofarads"]
    cl = CRYSTAL_CL.get(x["part"])
    series = c1 * c2 // (c1 + c2)
    for s in (0, 3000, 5000, 7000):
        say(f"I3@S{s // 1000}pF", spec, f"{x['part']} CL {cl} fF, caps {c1}/{c2} fF, series {series} fF, "
            f"floor CL-S {cl - s} fF", cl is None or series < cl - s)


def i2(spec, d):
    """Every I2C or SPI device whose supply a regulator outputs has a load naming it (the screen
    supply_current_not_counted, made a refusal)."""
    p = d.get("power")
    if not p:
        return
    regulated = {r.get("output") for r in p.get("regulators", [])}
    loaded = {l.get("reference") for l in p.get("loads", [])}
    missing = [dev["reference"] for key in ("i2c_devices", "spi_devices") for dev in d.get(key, [])
               if dev.get("supply") in regulated and dev["reference"] not in loaded]
    say("I2", spec, f"devices on a regulated domain with no load: {missing or 'none'}", bool(missing))


def i4(spec, d):
    """Each acknowledgement binds its condition's text by hash: every acknowledged file moves once (a new field)."""
    n = len(d.get("acknowledge_conditions", []))
    if n:
        say("I4", spec, f"{n} acknowledgement(s) take a hash", False)


def v1(spec, d):
    """A DShot-declared board: a foreign run with PWM or no frame fails."""
    prot = sorted({m.get("protocol") for m in d.get("motor_outputs", [])} - {None})
    if any(p.startswith("dshot") for p in prot):
        say("V1", spec, f"declares {prot}", False)


def f2(spec, d):
    """generate hwdef refuses an external HSE (bypass) or a core supply in bypass."""
    mcu = d.get("mcu") or {}
    ext = "external" in (mcu.get("hse") or {})
    byp = (mcu.get("core_supply") or {}).get("mode") == "bypass"
    if ext or byp:
        say("F2", spec, f"hse external {ext}, core bypass {byp}", True)


for path in sys.argv[1:]:
    d = json.load(open(path))
    if d.get("schema_version") != 35:
        continue
    for rule in (i1, i2, i3, i4, v1, f2):
        rule(path, d)
for rule, specs in sorted(refused.items()):
    print(f"ANSWER 4418 cost-summary {rule}: refuses {len(specs)}: {' '.join(specs)}")


# AET-WO-4418 (1), after the review: the bump's other rules, each over the same files.
def i10(spec, d):
    """An MCU part with no pin table is refused in validate on every path; the one table is STM32H753ZITx."""
    part = (d.get("mcu") or {}).get("part")
    say("I10", spec, f"mcu.part {part}", part != "STM32H753ZITx")


def i8(spec, d):
    """A net constraint naming a voltage domain, not a net, is refused (nothing judges it)."""
    domains = {v.get("id") or v.get("name") for v in d.get("voltage_domains", [])}
    hits = [c["net_name"] for c in d.get("net_constraints", []) if c["net_name"] in domains]
    if hits:
        say("I8", spec, f"constraints on domains: {hits}", True)


def i5(spec, d):
    """Radio types refuse positional arrays: any committed radio module, enable or capacitor given as an array."""
    arrays = []
    for i, m in enumerate(d.get("radio_modules", [])):
        if isinstance(m, list):
            arrays.append(f"radio_modules[{i}]")
            continue
        for k, v in m.items():
            if isinstance(v, list) and v and not isinstance(v[0], dict) and k == "enable":
                arrays.append(f"radio_modules[{i}].{k}")
    if d.get("radio_modules"):
        say("I5", spec, f"{len(d['radio_modules'])} radio module(s); positional: {arrays or 'none'}", bool(arrays))


refused.clear()
for path in sys.argv[1:]:
    d = json.load(open(path))
    if d.get("schema_version") != 35:
        continue
    for rule in (i10, i8, i5):
        rule(path, d)
for rule, specs in sorted(refused.items()):
    print(f"ANSWER 4418 cost-summary {rule}: refuses {len(specs)}: {' '.join(specs)}")
print("ANSWER 4418 cost-summary I5/I8/I10: done")
