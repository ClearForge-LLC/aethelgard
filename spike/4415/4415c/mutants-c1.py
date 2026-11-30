"""AET-WO-4415c c1 mutants, one per new guard: apply, run the cheapest suites that can kill it in order, restore
(cp + touch), record. Each source is compared with its kept copy at the end."""
import filecmp, os, shutil, subprocess, sys, time
root = "/home/forge/aethelgard-4415"
C, R, RD, RU, SC, X = ("crates/aethelgard-ir/src/classes.rs", "crates/aethelgard-eda/src/route.rs",
    "crates/aethelgard-eda/src/route/read.rs", "crates/aethelgard-eda/src/rules.rs",
    "crates/aethelgard-eda/src/schematic.rs", "crates/aethelgard-eda/src/extract.rs")
IR = ["cargo", "test", "-p", "aethelgard-ir", "--test", "neck_4415c"]
EDA = ["cargo", "test", "-p", "aethelgard-eda", "--lib", "--", "route::tests::a_", "route::tests::extract_reads", "rules::"]
CLI = ["cargo", "test", "-p", "aethelgard-cli", "--test", "neck_tier1"]
PRESENT = '''        default,
        deserialize_with = "crate::board::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub neck: Option<Neck>,'''
M = [
 ("ir-not-narrower", C, "if n.width_um >= c.track_width_um {", "if false {", [IR]),
 ("ir-length-zero", C, "if n.max_length_um == 0 {", "if false {", [IR]),
 ("ir-no-parts", C, "if n.parts.is_empty() {", "if false {", [IR]),
 ("ir-part-twice", C, ".find(|p| !seen.insert(p.as_str()))", ".find(|p| { seen.insert(p.as_str()); false })", [IR]),
 ("ir-width-minimum", C, '            width(n.width_um, format!("{at}.neck.width_um"))?;\n', "", [IR]),
 ("ir-null-refused", C, PRESENT, PRESENT.replace('deserialize_with = "crate::board::present",\n        ', ''), [IR]),
 ("ir-not-written-back", C, PRESENT, PRESENT.replace('\n        skip_serializing_if = "Option::is_none"', ''), [IR]),
 ("reader-neck-width", RD, "let want = neck.as_ref().map_or(rule.width_nm, |&(_, w)| w);", "let want = rule.width_nm;", [EDA]),
 ("meets-half-width", R, "        || near(edges, a, r)\n        || near(edges, b, r)\n", "", [EDA]),
 ("meets-crossing", R, "|| crosses((a, b), (p, q))", "|| false", [EDA]),
 ("necks-off-class", R, "                    &p.reference == r\n                        && p.pads", "                    &p.reference == r\n                        || p.pads", [EDA, CLI]),
 ("necks-too-long", R, "if length > n.max_length_nm as f64 {", "if false {", [EDA]),
 ("rule-courtyard", RU, "({nets}) && A.intersectsCourtyard('{part}')", "({nets}) && A.intersectsCourtyard('{part}_')", [EDA]),
 ("emit-undrawn", SC, "let Some(c) = stack.classes.iter().find(|c| c.neck.is_some()) else {", "let Some(c) = stack.classes.iter().find(|_| false) else {", [CLI]),
 ("extract-judges-necks", X, "    route::necks(&board, &routed).map_err(|(kind, class, message)| Refused {\n        kind,\n        id: Some(class),\n        message,\n    })?;\n", "    let _ = route::necks(&board, &routed);\n", [EDA, CLI]),
]
only = sys.argv[1:]
os.chdir(root)
env = dict(os.environ, CARGO_BUILD_JOBS="6", RUST_TEST_THREADS="6")
keep = {f: os.path.expanduser(f"~/.cache/aet-4415/c/mut/{os.path.basename(f)}.keep") for f in (C, R, RD, RU, SC, X)}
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
            v, out = run(s); by = s[s.index("--test") + 1] if "--test" in s else "eda-lib"
            if v != "SURVIVED": break
        fails = sorted({l.split()[1] for l in out.splitlines() if l.startswith("test ") and l.endswith("FAILED")})
        print(f"{name}\t{v}\t{by}\t{time.time()-t:.0f}s\t{','.join(fails)[:200]}", flush=True)
        open(os.path.expanduser(f"~/.cache/aet-4415/c/mut/{name}.log"), "w").write(out)
    finally:
        shutil.copy2(keep[f], f); os.utime(f, None)
for f, k in keep.items(): assert filecmp.cmp(f, k, shallow=False), f
print("restored", flush=True)
