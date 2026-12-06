"""AET-WO-4415h (h1) mutants, one per new guard: apply, run the suite it lives in, restore (cp + touch), record.

Host suites: the reader on the routed split board (through_hole_tier1), the refusals before placement and the planted
cases on the committed fixture (supply_four_layer_tier1, by name). The case runs ERC, DRC and `check support`, so its
mutants run in the pinned image (ci-img.sh, which caps itself).
Usage: python3 mutants-h1.py [name ...]
"""
import os, shutil, subprocess, sys, time

root = os.environ.get("AET_ROOT", "/home/forge/aethelgard-4415")
S = "crates/aethelgard-eda/src/stack.rs"
PCB = "crates/aethelgard-eda/src/pcb.rs"
READ = "crates/aethelgard-eda/src/route/read.rs"
SUPPORT = "crates/aethelgard-eda/src/support.rs"
SCH = "crates/aethelgard-eda/src/schematic.rs"
PWR = "crates/aethelgard-eda/src/schematic_power.rs"
SUP = "crates/aethelgard-eda/src/supply.rs"
IRP = "crates/aethelgard-ir/src/power.rs"
FILES = (S, PCB, READ, SUPPORT, SCH, PWR, SUP, IRP)


def four(name):
    return ["cargo", "test", "-p", "aethelgard-cli", "--test", "supply_four_layer_tier1", "--", name]


PLANTS = four("a_member_left_on_gnd")
REFUSED = four("a_hot_plug_bulk_across")
MEMBERS = four("the_members_ground")
PLAIN = four("the_four_layer_board_bounds")
TH = ["cargo", "test", "-p", "aethelgard-cli", "--test", "through_hole_tier1", "--", "a_declared_power_ground"]
CASE = ["IMAGE", "cargo", "test", "--locked", "-p", "aethelgard-cli", "--test", "supply_four_layer_tier1", "--", "a_planted_power_ground"]
M = [
    ("pours-declared", S, PLANTS, "        self.pending(&self.pours)\n", "        self.pours.clone()\n"),
    ("pours-split", S, PLANTS, "        self.pours = beside_gnd(&self.pours, net);\n", ""),
    ("pours-regions", S, PLANTS, "for layer in layers.into_iter().chain(poured) {", "for layer in layers.into_iter().chain(Vec::<String>::new()) {"),
    ("pour-region-written", PCB, CASE, "let region = stack.region(&n, &l, o);", "let region = vec![o];"),
    ("join-own-net", PCB, CASE, ".is_some_and(|net| stack.pours.iter().any(|(_, n)| n == net));", ".is_some_and(|net| net == aethelgard_ir::GND);"),
    ("read-off-split", READ, TH, "|| (want.is_none() && !stack.regions.is_empty() && ground)", "|| false"),
    ("read-off-split-gnd", READ, TH, "let ground = name == GROUND || stack.power_ground", "let ground = stack.power_ground"),
    ("support-rail", SUPPORT, CASE, "d if aethelgard_ir::ground_split::net(spec) == Some(d) => Some(d.to_owned()),", "d if false => Some(d.to_owned()),"),
    ("strap-validate", IRP, REFUSED, ".chain(crate::ground_split::net(ctx.spec).map(str::to_lowercase))", ".chain(None::<String>)"),
    ("hot-plug-same", PWR, REFUSED, "member(&r.reference) == member(&p.input.reference);", "true;"),
    ("hot-plug-refused", PWR, REFUSED, "    if fed.is_none()\n        && !p.input.hot_plug.is_empty()", "    if false\n        && !p.input.hot_plug.is_empty()"),
    ("region-kind", SCH, MEMBERS, ".map_err(|why| EmitError::GroundSplitRegionRefused { net, why })?;", ".map_err(EmitError::Internal)?;"),
    ("note-split", SUP, CASE, "        !read.board.stack.regions.is_empty(),\n", "        false,\n"),
    ("note-plain", SUP, PLAIN, "        !read.board.stack.regions.is_empty(),\n", "        true,\n"),
]
only = sys.argv[1:]
os.chdir(root)
env = dict(os.environ, CARGO_BUILD_JOBS="6", RUST_TEST_THREADS="6", XDG_RUNTIME_DIR=f"/run/user/{os.getuid()}", MEM="16G")
mut = os.path.expanduser("~/.cache/aet-4415/h1/mut")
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
