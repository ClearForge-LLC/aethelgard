"""AET-WO-4415h (h2b) mutants, one per guard h2b adds or changes: apply, run the suite it lives in, restore (cp + touch), record.

Host suites: the lift's and the region's unit cases (eda lib), and Sentinel-03's placement with the split at its
100 x 100 bound (supply_four_layer_tier1, by name; no tool runs). The case emits s024l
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
LIFT = ["cargo", "test", "-p", "aethelgard-eda", "--lib", "the_lift_moves"]
M = [
    ("lift-fixed", PCB, LIFT, "        !fixed.contains(&i)\n            && !is_ic(part)", "        true\n            && !is_ic(part)"),
    ("lift-ic", PCB, LIFT, "            && !is_ic(part)\n            && !schematic::is_connector(part)", "            && !schematic::is_connector(part)"),
    ("lift-anchor", PCB, LIFT, "            && part.owner.as_ref().is_none_or(|o| o.anchor.is_none())\n", ""),
    ("lift-span", PCB, LIFT, "            && p.keep.x1 > x0\n            && p.keep.x0 < x1\n", "            && x0 < x1\n"),
    ("lift-depth", PCB, LIFT, "const LIFT_DEPTH_NM: i64 = IC_GAP_NM;", "const LIFT_DEPTH_NM: i64 = 3 * IC_GAP_NM;"),
    ("lift-above", PCB, LIFT, "            .chain(std::iter::once((above, 0)))\n", ""),
    ("lift-called", PCB, MEMBERS, "        lift(items, placed, span, &fixed)?;\n", ""),
    ("lift-fixed-group", PCB, CASE, "let fixed: Vec<usize> = power.iter().chain(ties).chain(&radio).copied().collect();", "let fixed: Vec<usize> = Vec::new();"),
    ("region-clipped-narrow", REG, REGION, "if clipped.is_empty() || clipped.iter().any(narrow) {", "if clipped.is_empty() {"),
    ("region-neck", REG, REGION, "    if own.iter().any(narrow) {\n", "    if false {\n"),
    ("read-union", READ, CASE, "    let region = zone_region(&z, outline)?.ok_or_else(|| {", "    let region = zone_region(&z, outline)?.map(|r| r[..1].to_vec()).ok_or_else(|| {"),
    ("row-lowered", PCB, CASE, "while let Some(d) = above(placed).filter(|&d| d > 0) {", "while let Some(d) = above(placed).filter(|_| false) {"),
    ("row-from-west", PCB, CASE, "let x = (west + MARGIN_NM - row.x0).div_euclid(SNAP) * SNAP;", "let x = (east + MARGIN_NM - row.x0).div_euclid(SNAP) * SNAP;"),
    ("row-region", PCB, CASE, "        region.extend(s.south);\n", ""),
    ("row-outline", PCB, CASE, "            outline.y1 = row.y1;\n", ""),
    ("ports-not-shifted", PCB, MEMBERS, "for &i in power.iter().filter(|i| !ports.contains(i)) {", "for &i in power.iter() {"),
    ("input-above", PCB, MEMBERS, "let dy = (b.y0 - IC_GAP_NM - col.y1).div_euclid(SNAP) * SNAP;", "let dy = (b.y1 + IC_GAP_NM - col.y0).div_euclid(SNAP) * SNAP;"),
]
only = sys.argv[1:]
os.chdir(root)
env = dict(os.environ, CARGO_BUILD_JOBS="6", RUST_TEST_THREADS="6", XDG_RUNTIME_DIR=f"/run/user/{os.getuid()}", MEM="16G",
           REPO=root)
mut = os.path.expanduser("~/.cache/aet-4415/h2b/mut")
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
