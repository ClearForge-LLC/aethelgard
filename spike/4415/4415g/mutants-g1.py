"""AET-WO-4415g (g1) mutants, one per new guard: apply, run the suite it lives in, restore (cp + touch), record.

The region and stack guards run the eda unit tests of their module; the router's run the CLI's routed split board.
Usage: python3 mutants-g1.py [name ...]
"""
import os, shutil, subprocess, sys, time

root = os.environ.get("AET_ROOT", "/home/forge/aethelgard-4415")
G = "crates/aethelgard-eda/src/route/region.rs"
S = "crates/aethelgard-eda/src/stack.rs"
R = "crates/aethelgard-eda/src/route.rs"
E = "crates/aethelgard-eda/src/pcb.rs"
F = "crates/aethelgard-eda/src/fab.rs"
def lib(module):
    return ["cargo", "test", "-p", "aethelgard-eda", "--lib", "--", module]


REGION, STACK, PCB, FAB = lib("region::tests"), lib("stack::split_tests"), lib("pcb::tests"), lib("fab::tests")
SPLIT = ["cargo", "test", "-p", "aethelgard-cli", "--test", "through_hole_tier1"]
M = [
    ("boundary-pinch", G, REGION, "if here { edge(a, b)? } else { edge(b, a)? }\n            }\n            if here != left", "if here { edge(a, b); } else { edge(b, a); }\n            }\n            if here != left"),
    ("boundary-one-cycle", G, REGION, "if walk.len() != next.len() {", "if false {"),
    ("boundary-corners", G, REGION, "(a.0 == b.0) != (b.0 == c.0)", "true"),
    ("split-area", G, REGION, "if own.x0 >= own.x1 || own.y0 >= own.y1 {", "if false {"),
    ("split-clip", G, REGION, "let own = clip(region);", "let own = region;"),
    ("split-grown-clip", G, REGION, "let grown = clip(own.grow(clearance));", "let grown = own.grow(clearance);"),
    ("split-gap", G, REGION, "let grown = clip(own.grow(clearance));", "let grown = clip(own.grow(0));"),
    ("stack-gnd", S, STACK, "if net == gnd || self.plane_of(net).is_some() || !self.regions.is_empty() {", "if self.plane_of(net).is_some() || !self.regions.is_empty() {"),
    ("stack-plane", S, STACK, "if net == gnd || self.plane_of(net).is_some() || !self.regions.is_empty() {", "if net == gnd || !self.regions.is_empty() {"),
    ("stack-second", S, STACK, "if net == gnd || self.plane_of(net).is_some() || !self.regions.is_empty() {", "if net == gnd || self.plane_of(net).is_some() {"),
    ("stack-no-gnd", S, STACK, "if at.is_empty() {", "if false {"),
    ("stack-beside", S, STACK, "self.planes.insert(i + 1, (layer.clone(), net.to_owned()));", "self.planes.push((layer.clone(), net.to_owned()));"),
    ("stack-region-layer", S, STACK, ".find(|z| z.net == net && z.layer == layer)", ".find(|z| z.net == net)"),
    ("router-core", R, SPLIT, ".map_or_else(|| vec![o], |l| stack.region(net, l, o));", ".map_or_else(|| vec![o], |_| vec![o]);"),
    ("router-zones", R, SPLIT, "region: board.stack.region(n, l, board.outline),", "region: vec![board.outline],"),
    ("router-fill", R, SPLIT, "let fill = board.stack.plane_of_layer(l).contains(&net.as_str())", "let fill = board.stack.plane_of_layer(l).first() == Some(&net.as_str())"),
    ("emitter-boundary", E, PCB, "let corners = route::region::boundary(region).ok_or_else(|| {", "let corners = route::region::boundary(&[o]).ok_or_else(|| {"),
    ("fab-both", F, FAB, "[net] => out.push_str(", "[net, ..] => out.push_str("),
]
only = sys.argv[1:]
os.chdir(root)
env = dict(os.environ, CARGO_BUILD_JOBS="6", RUST_TEST_THREADS="6", XDG_RUNTIME_DIR=f"/run/user/{os.getuid()}")
mut = os.path.expanduser("~/.cache/aet-4415/g/mut")
os.makedirs(mut, exist_ok=True)
keep = {f: f"{mut}/{os.path.basename(f)}.keep" for f in (G, S, R, E, F)}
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
        # each suite in its own capped scope: a mutant that runs away is killed there, and this script restores
        cap = ["systemd-run", "--user", "--scope", "-q", "-p", "MemoryMax=12G", "-p", "MemorySwapMax=0", "--expand-environment=no", "--"]
        r = subprocess.run([*cap, "nice", "-n", "10", *suite], env=env, capture_output=True, text=True)
        out = r.stdout + r.stderr
        v = "BUILD-FAIL" if ("error[E" in out or "could not compile" in out) else ("KILLED" if r.returncode else "SURVIVED")
        fails = sorted({l.split()[1] for l in out.splitlines() if l.startswith("test ") and l.endswith("FAILED")})
        fails += sorted({l.split()[0] for l in out.splitlines() if l.endswith("--- FAILED")})
        print(f"{name}\t{v}\t{time.time()-t:.0f}s\t{','.join(x.split('::')[-1] for x in fails)[:200]}", flush=True)
        open(f"{mut}/{name}.log", "w").write(out)
        shutil.copy2(keep[f], f)
        os.utime(f, None)
finally:
    for f, k in keep.items():
        shutil.copy2(k, f)
        os.utime(f, None)
