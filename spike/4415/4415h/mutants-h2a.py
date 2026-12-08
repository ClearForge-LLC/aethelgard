"""AET-WO-4415h (h2a) mutants, one per guard h2a adds or changes: apply, run the suite it lives in, restore (cp + touch), record.

Host suites: the region's unit cases (eda lib), the group's (eda lib), the reader on a split board (through_hole_tier1),
and Sentinel-03's placement with the split (supply_four_layer_tier1, by name; no tool runs). The case emits s024l
through public `emit` and runs ERC, DRC and `check support`, so its mutants run in the pinned image (ci-img.sh, which
caps itself).
Usage: python3 mutants-h2a.py [name ...]
"""
import os, shutil, subprocess, sys, time

root = os.environ.get("AET_ROOT", "/scratch/forge/aethelgard-4415h")
PCB = "crates/aethelgard-eda/src/pcb.rs"
REG = "crates/aethelgard-eda/src/route/region.rs"
READ = "crates/aethelgard-eda/src/route/read.rs"
FILES = (PCB, REG, READ)


def four(name, image=False):
    return [*(["IMAGE"] if image else []), "cargo", "test", "--locked", "-p", "aethelgard-cli", "--test", "supply_four_layer_tier1", "--", name]


REGION = ["cargo", "test", "-p", "aethelgard-eda", "--lib", "region::"]
GROUP = ["cargo", "test", "-p", "aethelgard-eda", "--lib", "a_power_grounds_group"]
TH = ["cargo", "test", "-p", "aethelgard-cli", "--test", "through_hole_tier1", "--", "a_declared_power_ground"]
MEMBERS = four("the_members_ground")
CASE = four("a_placed_power_ground", True)
BOTH = four("a_port_on_both", True)
M = [
    ("region-clipped-narrow", REG, REGION, "if clipped.is_empty() || clipped.iter().any(narrow) {", "if clipped.is_empty() {"),
    ("region-neck", REG, REGION, "    if own.iter().any(narrow) {\n", "    if false {\n"),
    ("region-rest-covered", REG, REGION, ".filter(|c| !grown.iter().any(|g| g.contains(*c)))", ".filter(|_| true)"),
    ("read-union", READ, TH, "    let region = zone_region(&z, outline)?.ok_or_else(|| {", "    let region = zone_region(&z, outline)?.map(|r| r[..1].to_vec()).ok_or_else(|| {"),
    ("group-off-gnd", PCB, GROUP, ".filter(|&i| on(i, net) && !on(i, aethelgard_ir::GND))", ".filter(|&i| on(i, net))"),
    ("owned-not-tie", PCB, GROUP, ".filter(|i| !group.contains(i) && !ties.contains(i))", ".filter(|i| !group.contains(i))"),
    ("tie-not-port", PCB, BOTH, "        .filter(|&i| on(i, net) && on(i, aethelgard_ir::GND))\n        .filter(|&i| !schematic::is_connector(items[i].part))", "        .filter(|&i| on(i, net) && on(i, aethelgard_ir::GND))"),
    ("order-ic-first", PCB, CASE, ".partition(|&i| is_ic(items[i].part) || anchored(i).is_some());", ".partition(|&i| is_ic(items[i].part));"),
    ("anchor-to-group", PCB, CASE, "let to_group = power_ic.filter(", "let to_group = None::<usize>.filter("),
    ("placed-apart", PCB, CASE, "            Some(POWER_APART)\n", "            None\n"),
    ("band", PCB, CASE, ".filter(|&p| p != i && power.contains(&i))", ".filter(|_| false)"),
    ("band-height", PCB, CASE, "const POWER_BAND_NM: i64 = 22_000_000;", "const POWER_BAND_NM: i64 = 18_000_000;"),
    ("turn-direction", PCB, MEMBERS, "        -1 => 270,\n", "        -1 => 90,\n"),
    ("turn-grid", PCB, MEMBERS, "    let c = (c.0.div_euclid(SNAP) * SNAP, c.1.div_euclid(SNAP) * SNAP);\n", ""),
    ("half-turn", PCB, CASE, "block.iter().filter(|_| ic.rotation >= 180)", "block.iter().filter(|_| false)"),
    ("half-turn-not-first", PCB, CASE, "is_ic(items[k].part) && Some(k) != first)", "is_ic(items[k].part))"),
    ("input-above", PCB, MEMBERS, "        let dy = if above {\n", "        let dy = if !above {\n"),
    ("connectors-skip", PCB, CASE, "    sides.retain(|(i, _)| !skip.contains(i));\n", ""),
    ("others-east", PCB, MEMBERS, "    let plan = if !power.is_empty() {\n        EdgePlan::East\n", "    let plan = if !power.is_empty() {\n        BOUNDED_PLAN\n"),
    ("strip-west", PCB, CASE, "        outline.x0 = s.west;\n", ""),
    ("region-east", PCB, CASE, "            x1: s.east,\n", "            x1: outline.x1,\n"),
    ("tie-gap", PCB, CASE, "    let gap = 2 * IC_GAP_NM + tie_w;\n", "    let gap = tie_w;\n"),
]
only = sys.argv[1:]
os.chdir(root)
env = dict(os.environ, CARGO_BUILD_JOBS="6", RUST_TEST_THREADS="6", XDG_RUNTIME_DIR=f"/run/user/{os.getuid()}", MEM="16G",
           REPO=root)
mut = os.path.expanduser("~/.cache/aet-4415/h2a/mut")
os.makedirs(mut, exist_ok=True)
keep = {f: f"{mut}/{os.path.basename(f)}.keep" for f in FILES}
for f, k in keep.items():
    shutil.copy2(f, k)
try:
    for name, f, suite, a, b in M:
        if only and name not in only:
            continue
        src = open(keep[f]).read()
        assert src.count(a) == 1, (name, src.count(a))
        t = time.time()
        open(f, "w").write(src.replace(a, b))
        if suite[0] == "IMAGE":
            cmd = [os.path.expanduser("~/.cache/aet-4415/sh/ci-img.sh"), *suite[1:]]
        else:
            # each host suite in its own capped scope: a runaway mutant is killed there, and this script restores
            cap = ["systemd-run", "--user", "--scope", "-q", "-p", "MemoryMax=12G", "-p", "MemorySwapMax=0", "--expand-environment=no", "--"]
            cmd = [*cap, "nice", "-n", "10", *suite]
        r = subprocess.run(cmd, env=env, capture_output=True, text=True)
        out = r.stdout + r.stderr
        v = "BUILD-FAIL" if ("error[E" in out or "could not compile" in out) else ("KILLED" if r.returncode else "SURVIVED")
        fails = sorted({l.split()[1] for l in out.splitlines() if l.startswith("test ") and l.endswith("FAILED")})
        print(f"{name}\t{v}\t{time.time()-t:.0f}s\t{','.join(fails)[:200]}", flush=True)
        open(f"{mut}/{name}.log", "w").write(out)
        shutil.copy2(keep[f], f)
        os.utime(f, None)
finally:
    for f, k in keep.items():
        shutil.copy2(k, f)
        os.utime(f, None)
