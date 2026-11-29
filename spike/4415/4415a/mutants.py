"""AET-WO-4415a mutants, one per guard: apply, run its suite, restore (cp + touch), record."""
import os, shutil, subprocess, sys, time
root = "/home/forge/aethelgard-4415a"
IR, EDA = "crates/aethelgard-ir/src/lib.rs", "crates/aethelgard-eda/src/supply.rs"
T_IR = ["cargo", "test", "-p", "aethelgard-ir", "--test", "fanout_4415a"]
T_EDA = ["cargo", "test", "-p", "aethelgard-eda", "--lib", "supply::tests"]
T_CLI = ["cargo", "test", "-p", "aethelgard-cli", "--test", "supply_tier1", "a_fanout_cap_names_each_pin"]
SER = 'default,\n        deserialize_with = "board::present",\n        skip_serializing_if = "Option::is_none"\n    )]\n    pub fanout_max_um'
M = [
 ("ir-zero", IR, "if domain.fanout_max_um == Some(0) {", "if false {", T_IR),
 ("ir-unjudged", IR, "if !judged {", "if false {", T_IR),
 ("ir-noplane", IR, "if !plane(&d.id) {", "if false {", T_IR),
 ("ir-present", IR, SER, SER.replace('deserialize_with = "board::present",\n        ', ''), T_IR),
 ("ir-skip", IR, SER, SER.replace('\n        skip_serializing_if = "Option::is_none"', ''), T_IR),
 ("gate-le", EDA, "Some(nm) if nm <= cap_nm => None,", "Some(nm) if nm < cap_nm => None,", T_EDA),
 ("gate-ceil", EDA, "return Some(dist[u].ceil() as i64);", "return Some(dist[u].floor() as i64);", T_EDA),
 ("gate-arrays", EDA, ".filter(|a| a.net == net)\n                    .flat_map(|a| a.at.iter().copied()),", ".filter(|_| false)\n                    .flat_map(|a: &crate::route::Array| a.at.iter().copied()),", T_EDA),
 ("gate-hook", EDA, "if !unmet.is_empty() {", "if false {", T_CLI),
 ("gate-terminals", EDA, "            covered.push((source.0.as_str(), source_pad, d.as_str()));\n            covered.push((ret.0.as_str(), ret_pad, gnd));\n", "", T_CLI),
]
only = sys.argv[1:]
os.chdir(root)
env = dict(os.environ, CARGO_BUILD_JOBS="6", RUST_TEST_THREADS="6")
for name, f, a, b, cmd in M:
    if only and name not in only: continue
    src = open(f).read(); assert src.count(a) == 1, name
    bak = os.path.expanduser(f"~/.cache/aet-4415/a/mut/{os.path.basename(f)}.orig"); shutil.copy2(f, bak)
    try:
        open(f, "w").write(src.replace(a, b))
        t = time.time()
        r = subprocess.run(["nice", "-n", "10", *cmd], env=env, capture_output=True, text=True)
        out = r.stdout + r.stderr
        verdict = "KILLED" if r.returncode != 0 else "SURVIVED"
        if "error[E" in out or "could not compile" in out: verdict = "BUILD-FAIL"
        fails = [l.strip() for l in out.splitlines() if l.startswith("    ") and "::" not in l and l.strip() and " " not in l.strip()]
        print(f"{name}\t{verdict}\t{time.time()-t:.0f}s\t{','.join(sorted(set(fails)))[:300]}", flush=True)
        open(os.path.expanduser(f"~/.cache/aet-4415/a/mut/{name}.log"), "w").write(out)
    finally:
        shutil.copy2(bak, f); os.utime(f, None)
import filecmp
assert filecmp.cmp(IR, os.path.expanduser("~/.cache/aet-4415/a/mut/lib.rs.keep"), shallow=False)
assert filecmp.cmp(EDA, os.path.expanduser("~/.cache/aet-4415/a/mut/supply.rs.keep"), shallow=False)
print("restored", flush=True)
