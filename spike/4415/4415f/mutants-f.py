"""AET-WO-4415f mutants, one per new guard: apply, run the suite it lives in, restore (cp + touch), record.

Each runs the eda unit tests of the module its guard lives in.
Usage: python3 mutants-f.py [name ...]
"""
import os, shutil, subprocess, sys, time

root = os.environ.get("AET_ROOT", "/home/forge/aethelgard-4415")
R = "crates/aethelgard-eda/src/route.rs"
S = "crates/aethelgard-eda/src/supply.rs"
P = "crates/aethelgard-eda/src/pour.rs"
E = "crates/aethelgard-eda/src/pcb.rs"
READ = "crates/aethelgard-eda/src/route/read.rs"
def lib(module):
    return ["cargo", "test", "-p", "aethelgard-eda", "--lib", "--", f"{module}::tests"]


ROUTE, SUPPLY, POUR, PCB = lib("route"), lib("supply"), lib("pour"), lib("pcb")
ESCAPE = ["cargo", "test", "-p", "aethelgard-cli", "--test", "escape_tier1", "rectilinear"]
M = [
    ("covers-fast", R, ROUTE, "return r.x0 <= b.x0", "return r.x0 < b.x0"),
    ("covers-zero-width", R, ROUTE, "vec![2 * v[0]]", "Vec::new()"),
    ("covers-midpoint", R, ROUTE, ".any(|r| 2 * r.x0 <= x2 && x2 <= 2 * r.x1", ".any(|r| 2 * r.x0 <= x2 && x2 < 2 * r.x1"),
    ("region-of", R, ROUTE, ".find(|z| z.net == net && z.layer == layer)", ".find(|_| false)"),
    ("judge-region", R, ROUTE, "            &z.region,\n", "            &[board.outline],\n"),
    ("keepout-outer", R, ROUTE, "                        && z.region.iter().any(|r| k.rect.overlaps(*r))", "                        && true"),
    ("keepout-inner", R, ROUTE, ".any(|z| z.layer == k.layer && z.region.iter().any(|r| k.rect.overlaps(*r)))", ".any(|z| z.layer == k.layer)"),
    ("zones-repeat", R, ROUTE, "if zones.len() != keys.len() || zones", "if false || zones"),
    ("plane-region", S, SUPPLY, "let region = routed.region_of(plane_net, name, o);", "let region = vec![o];"),
    ("plane-inset", S, SUPPLY, "if inside(x0, y0, x0 + h, y0 + h, m.edge_nm) && !out.contains(&(i, j)) {", "if crate::route::covers(&[o], crate::pcb::Rect { x0: x0 - m.edge_nm, y0: y0 - m.edge_nm, x1: x0 + h + m.edge_nm, y1: y0 + h + m.edge_nm }) && !out.contains(&(i, j)) {"),
    ("witness-region", S, SUPPLY, "let inner = |c: (i64, i64)| inside(c.0, c.1, c.0, c.1, raw_edge + wit);", "let inner = |c: (i64, i64)| { let d = raw_edge + wit; crate::route::covers(&[o], crate::pcb::Rect { x0: c.0 - d, y0: c.1 - d, x1: c.0 + d, y1: c.1 + d }) };"),
    ("pour-region", P, POUR, "let region = routed.region_of(fill_net, layer, o);", "let region = vec![o];"),
    ("emitter-refusal", E, PCB, "if z.region != [o] {", "if false {"),
    # f2: the reader's admission (route/read.rs), against the CLI's escape test
    ("reader-inside", READ, ESCAPE, "if n > MAX_ZONE_POINTS || !p.iter().all(inside) || !(0..n).all(axis) {", "if n > MAX_ZONE_POINTS || !(0..n).all(axis) {"),
    ("reader-axis", READ, ESCAPE, "if n > MAX_ZONE_POINTS || !p.iter().all(inside) || !(0..n).all(axis) {", "if n > MAX_ZONE_POINTS || !p.iter().all(inside) {"),
    ("reader-cap", READ, ESCAPE, "if n > MAX_ZONE_POINTS || !p.iter().all(inside)", "if !p.iter().all(inside)"),
    ("reader-twice", READ, ESCAPE, "if w != 0 && (w.abs() != 1 || (sense != 0 && w != sense)) {", "if w != 0 && (sense != 0 && w != sense) {"),
    ("reader-sense", READ, ESCAPE, "if w != 0 && (w.abs() != 1 || (sense != 0 && w != sense)) {", "if w != 0 && w.abs() != 1 {"),
    ("reader-merge", READ, ESCAPE, "r.x0 == x0 && r.x1 == x1 && r.y1 == y0", "false"),
    ("reader-sign", READ, ESCAPE, ".map(|(a, b)| if b.1 > a.1 { 1 } else { -1 })", ".map(|_| 1)"),
]
only = sys.argv[1:]
os.chdir(root)
env = dict(os.environ, CARGO_BUILD_JOBS="6", RUST_TEST_THREADS="6")
mut = os.path.expanduser("~/.cache/aet-4415/f/mut")
os.makedirs(mut, exist_ok=True)
keep = {f: f"{mut}/{os.path.basename(f)}.keep" for f in (R, S, P, E, READ)}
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
        r = subprocess.run(["nice", "-n", "10", *suite], env=env, capture_output=True, text=True)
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
