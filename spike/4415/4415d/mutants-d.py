"""AET-WO-4415d mutants, one per new guard: apply, run the supply unit tests, restore (cp + touch), record."""
import os, shutil, subprocess, sys, time
root = "/home/forge/aethelgard-4415"
S = "crates/aethelgard-eda/src/supply.rs"
EDA = ["cargo", "test", "-p", "aethelgard-eda", "--lib", "--", "supply::tests"]
M = [
 ("joins-min", "split.joins += zero.len().min(one);", "split.joins += 1;"),
 ("joins-both", "if !zero.is_empty() && one > 0 {", "if !zero.is_empty() || one > 0 {"),
 ("joins-pads-gnd", '.filter(|p| p.net.as_deref() == Some("GND"))\n            .collect();\n        let one',
  '.filter(|p| p.net.as_deref() != Some("GND"))\n            .collect();\n        let one'),
 ("unjoined", "    if split.joins == 0 {\n", "    if false {\n"),
 ("load-pin", "    for r in guarded {\n", "    for r in guarded.iter().take(0) {\n"),
 ("ends-n1", "(n1.is_some() && p.net.as_deref() == n1)", "false"),
 ("ends-pin", ".filter(move |p| pin.is_none_or(|n| p.number == n))", ".filter(move |_| pin.is_some() || true)"),
 ("no-entry", "    if entry.is_empty() {\n        unread.push(\"no ground pad on the board\".to_owned());\n    } else",
  "    if false {\n        unread.push(\"no ground pad on the board\".to_owned());\n    } else"),
 ("no-exit", "} else if !beyond.is_empty() && exit.is_empty() {", "} else if false {"),
 ("floor", "        split.joins / 2\n", "        split.joins.div_ceil(2)\n"),
 ("ceil", "        split.joins.div_ceil(2)\n", "        split.joins / 2\n"),
 ("exit-all", "if exit.iter().all(|p| p.net.as_deref() == n1) {", "if exit.iter().any(|p| p.net.as_deref() == n1) {"),
 ("crossings-zero", "if unread.is_empty() && !beyond.is_empty() && crossings > 0 {", "if unread.is_empty() && !beyond.is_empty() {"),
 ("join-times", "Some(m) => bound = u64::try_from(crossings as u128 * u128::from(m))", "Some(m) => bound = u64::try_from(u128::from(m))"),
 ("mixed-max", "Some(e) => bound = bound.max(e),", "Some(e) => bound = e,"),
 ("condition-beyond", "let condition = (!beyond.is_empty() && entry_bound", "let condition = (true && entry_bound"),
 ("condition-below", "entry_bound.is_some_and(|e| r11.is_some_and(|r| e < r)))", "entry_bound.is_some())"),
 ("min-r11", "let ohms = entry.map_or(r, |e| e.min(r));", "let ohms = entry.map_or(r, |e| e);"),
 ("joins-max", "split.joins += zero.len().min(one);", "split.joins += zero.len().max(one);"),
 ("grounds-none", "(n1.is_some() && p.net.as_deref() == n1)", "p.net.as_deref() == n1"),
 ("near-skipped", "if unread.is_empty() && !near.is_empty() {", "if unread.is_empty() && !near.is_empty() && beyond.is_empty() {"),
 ("crossings-beyond", "if unread.is_empty() && !beyond.is_empty() && crossings > 0 {", "if unread.is_empty() && crossings > 0 {"),
 ("no-exit-beyond", "} else if !beyond.is_empty() && exit.is_empty() {", "} else if exit.is_empty() {"),
 ("condition-strict", "r11.is_some_and(|r| e < r)", "r11.is_some_and(|r| e <= r)"),
]
only = sys.argv[1:]
os.chdir(root)
env = dict(os.environ, CARGO_BUILD_JOBS="6", RUST_TEST_THREADS="6")
mut = os.path.expanduser("~/.cache/aet-4415/d/mut")
keep = f"{mut}/supply.rs.keep"
shutil.copy2(S, keep)
try:
    for name, a, b in M:
        if only and name not in only: continue
        src = open(keep).read(); assert src.count(a) == 1, (name, src.count(a))
        t = time.time()
        open(S, "w").write(src.replace(a, b))
        r = subprocess.run(["nice", "-n", "10", *EDA], env=env, capture_output=True, text=True)
        out = r.stdout + r.stderr
        v = "BUILD-FAIL" if ("error[E" in out or "could not compile" in out) else ("KILLED" if r.returncode else "SURVIVED")
        fails = sorted({l.split()[1] for l in out.splitlines() if l.startswith("test ") and l.endswith("FAILED")})
        print(f"{name}\t{v}\t{time.time()-t:.0f}s\t{','.join(f.split('::')[-1] for f in fails)[:200]}", flush=True)
        open(f"{mut}/{name}.log", "w").write(out)
        shutil.copy2(keep, S); os.utime(S, None)
finally:
    shutil.copy2(keep, S); os.utime(S, None)
