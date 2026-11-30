"""AET-WO-4415c c2 mutants, one per new guard: apply, run the cheapest suites that can kill it in order, restore
(cp + touch), record. Each source is compared with its kept copy at the end."""
import filecmp, os, shutil, subprocess, sys, time
root = "/home/forge/aethelgard-4415"
R, P, SC = ("crates/aethelgard-eda/src/route.rs", "crates/aethelgard-eda/src/pcb.rs",
    "crates/aethelgard-eda/src/schematic.rs")
EDA = ["cargo", "test", "-p", "aethelgard-eda", "--lib", "--", "the_router_necks", "a_neck_the_board", "a_track_between_two"]
CLI = ["cargo", "test", "-p", "aethelgard-cli", "--test", "neck_tier1", "--", "--skip", "sentinel_03_draws"]
S03 = ["cargo", "test", "-p", "aethelgard-cli", "--test", "neck_tier1", "--", "sentinel_03_draws"]
NECKS = """    necks(board, &routed).map_err(|(kind, class, why)| Unroutable {
        net: String::new(),
        why,
        exhausted: None,
        work_bound: None,
        neck: Some(Box::new((kind, class))),
    })?;
"""
M = [
 ("yard-hard-open", R, "        ) && !self.yarded(net, node)\n", "        )\n", [EDA, CLI, S03]),
 ("yard-margin", R, "track_meets(yard, a, b, half + PITCH_NM / 2)", "track_meets(yard, a, b, half)", [EDA, CLI, S03]),
 ("yard-nodes", R, "near_yard[node] |= in_yard(&part.courtyard, p, p, half);", "near_yard[node] |= in_yard(&part.courtyard, p, p, half) && false;", [EDA, CLI, S03]),
 ("escape-handover", R, "            if in_yard(yard, bend, at, half) {\n", "            if false {\n", [EDA, CLI, S03]),
 ("escape-neck-width", R, "            widths[0] = width;\n", "            let _ = width;\n", [EDA, CLI, S03]),
 ("necked-always-escapes", R, "if !reached.is_empty() && neck.is_none() {", "if !reached.is_empty() {", [EDA, CLI, S03]),
 ("neck-side", R, "Some((_, yard)) => neck_side(pad, yard, kinds[kind[net]].width_nm / 2),", "Some(_) => side_of(field, pad),", [EDA, CLI, S03]),
 ("neck-side-shortest", R, "        .min()\n        .map(|(_, side)| side)", "        .max()\n        .map(|(_, side)| side)", [EDA, CLI, S03]),
 ("legs-width", R, "        r: width / 2,\n", "        r: e.widths[e.widths.len() - 1] / 2 + 0 * width,\n", [EDA, CLI, S03]),
 ("segments-width", R, "for (w, &width_nm) in e.path.windows(2).zip(&e.widths) {", "for (w, &width_nm) in e.path.windows(2).zip(std::iter::repeat(&self.rule(e.net).width_nm)) {", [EDA, CLI, S03]),
 ("undeclared", R, "if !neck.parts.contains(&part.reference) && r.ends(pad, net).is_empty() {", "if false {", [EDA, CLI, S03]),
 ("route-necks", R, NECKS, "    let _ = necks(board, &routed);\n", [EDA, CLI, S03]),
 ("no-courtyard", R, "            if part.courtyard.is_empty() {\n", "            if false {\n", [EDA, CLI, S03]),
 ("pcb-neck-kind", P, "if let Some((kind, id)) = e.neck.map(|n| *n) {", "if let Some((kind, id)) = e.neck.filter(|_| false).map(|n| *n) {", [CLI, S03]),
 ("emit-precheck", SC, "if stack.classes.iter().all(|c| c.neck.is_none()) {", "if true {", [CLI, S03]),
]
only = sys.argv[1:]
os.chdir(root)
env = dict(os.environ, CARGO_BUILD_JOBS="6", RUST_TEST_THREADS="6")
mut = os.path.expanduser("~/.cache/aet-4415/c2/mut")
keep = {f: f"{mut}/{os.path.basename(f)}.keep" for f in (R, P, SC)}
for f, k in keep.items(): shutil.copy2(f, k)
def run(cmd):
    r = subprocess.run(["nice", "-n", "10", *cmd], env=env, capture_output=True, text=True)
    out = r.stdout + r.stderr
    if "error[E" in out or "could not compile" in out: return "BUILD-FAIL", out
    return ("KILLED" if r.returncode else "SURVIVED"), out
for name, f, a, b, suites in M:
    if only and name not in only: continue
    src = open(f).read(); assert src.count(a) == 1, (name, src.count(a))
    t = time.time()
    try:
        open(f, "w").write(src.replace(a, b))
        v, by, out = "SURVIVED", "-", ""
        for s in suites:
            v, out = run(s); by = "eda-lib" if s is EDA else ("cli-fast" if s is CLI else "cli-s03")
            if v != "SURVIVED": break
        fails = sorted({l.split()[1] for l in out.splitlines() if l.startswith("test ") and l.endswith("FAILED")})
        print(f"{name}\t{v}\t{by}\t{time.time()-t:.0f}s\t{','.join(fails)[:200]}", flush=True)
        open(f"{mut}/{name}.log", "w").write(out)
    finally:
        shutil.copy2(keep[f], f); os.utime(f, None)
for f, k in keep.items(): assert filecmp.cmp(f, k, shallow=False), f
print("restored", flush=True)
