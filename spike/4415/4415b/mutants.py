"""AET-WO-4415b mutants, one per new guard: apply, run the router's unit tests, then (if they miss) the CLI fixture
test; restore (cp + touch), record. Each source is compared with its kept copy at the end."""
import filecmp, os, shutil, subprocess, sys, time
root = "/home/forge/aethelgard-4415"
R, S, P, E = (f"crates/aethelgard-eda/src/{f}.rs" for f in ("route", "supply", "pcb", "schematic"))
UNIT = ["cargo", "test", "-p", "aethelgard-eda", "--lib", "route::tests"]
CLI = ["cargo", "test", "-p", "aethelgard-cli", "--test", "fanout_tier1"]
M = [
 ("near-held-pins", R, "(self.fixed[other] && free) || held", "self.fixed[other] && free"),
 ("near-held-rippable", R, "                    !self.fixed[other] && free\n", "                    !self.fixed[other] && (free || held)\n"),
 ("via-held-pins", R, "                self.fixed[other] || held\n", "                self.fixed[other]\n"),
 ("unlay-drops-held-edges", R, ".filter(|&(a, b)| self.held_e.contains(&(l, a, b)))", ".filter(|&(a, b)| self.held_e.contains(&(l, a, b)) && false)"),
 ("unlay-drops-held-vias", R, ".retain(|v, n| *n != net || self.held_v.contains(v));", ".retain(|_, n| *n != net);"),
 ("take-up-spares-held-edge", R, "if !self.held_e.contains(&(la.index(), e.0, e.1))\n", "if true\n"),
 ("history-not-restored", R, "                    self.history.clone_from(&history);\n", ""),
 ("score-tie-last", R, "if best.as_ref().is_none_or(|b| score < b.0) {", "if best.as_ref().is_none_or(|b| score <= b.0) {"),
 ("run-max-plus-one", R, "Some(run) if run.len() < RUN_MAX && next", "Some(run) if run.len() <= RUN_MAX && next"),
 ("run-pitch-wide", R, "<= 2.0 * aw as f64", "<= f64::MAX"),
 ("deep-ignored", R, "&& (!deep || {", "&& (true || {"),
 ("ground-no-prefill", R, "if self.held_v.iter().any(|v| self.vias.get(v) == Some(&net)) {", "if false {"),
 ("order-ignored-search-per-rung", R, "let order = if fan.order.is_empty() {", "let order = if true {"),
 ("emit-judge-off", P, "            return Err(EmitError::Fanout(r));\n", "            let _ = r;\n"),
 ("emit-cap-ignored", E, ".all(|v| v.fanout_max_um.is_none())", ".all(|v| v.fanout_max_um.is_none() || true)"),
 ("covered-no-source", S, "        pins.push((source.0, source.1, d));\n", ""),
]
only = sys.argv[1:]
os.chdir(root)
env = dict(os.environ, CARGO_BUILD_JOBS="6", RUST_TEST_THREADS="6")
keep = {f: os.path.expanduser(f"~/.cache/aet-4415/b/mut/{os.path.basename(f)}.keep") for f in (R, S, P, E)}
for f, k in keep.items(): shutil.copy2(f, k)
def run(cmd):
    r = subprocess.run(["nice", "-n", "10", *cmd], env=env, capture_output=True, text=True)
    out = r.stdout + r.stderr
    if "error[E" in out or "could not compile" in out: return "BUILD-FAIL", out
    return ("KILLED" if r.returncode else "SURVIVED"), out
for name, f, a, b in M:
    if only and name not in only: continue
    src = open(f).read(); assert src.count(a) == 1, name
    t = time.time()
    try:
        open(f, "w").write(src.replace(a, b))
        v, out = run(UNIT); by = "unit"
        if v == "SURVIVED":
            v, out = run(CLI); by = "cli"
        fails = sorted({l.split()[1] for l in out.splitlines() if l.startswith("test ") and l.endswith("FAILED")})
        print(f"{name}\t{v}\t{by}\t{time.time()-t:.0f}s\t{','.join(fails)[:240]}", flush=True)
        open(os.path.expanduser(f"~/.cache/aet-4415/b/mut/{name}.log"), "w").write(out)
    finally:
        shutil.copy2(keep[f], f); os.utime(f, None)
for f, k in keep.items(): assert filecmp.cmp(f, k, shallow=False), f
print("restored", flush=True)
