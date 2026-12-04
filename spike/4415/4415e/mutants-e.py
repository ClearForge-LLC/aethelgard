"""AET-WO-4415e mutants, one per new guard: apply, run the suite it lives in, restore (cp + touch), record.

The supply glue's (F18, F21) run against `supply.rs`'s unit tests; the three glue lines in `supplies()` itself
against the CLI's planted board (`a_planted_power_ground_is_read_from_the_copper_and_written`); the block's and the
tie's rating (DESIGN §1) against `ground_split_4415e`; and emit's refusal against its CLI case.
Usage: python3 mutants-e.py [name ...]
"""
import os, shutil, subprocess, sys, time

root = os.environ.get("AET_ROOT", "/home/forge/aethelgard-4415")
S = "crates/aethelgard-eda/src/supply.rs"
G = "crates/aethelgard-ir/src/ground_split.rs"
E = "crates/aethelgard-eda/src/schematic.rs"
EDA = ["cargo", "test", "-p", "aethelgard-eda", "--lib", "--", "supply::tests"]
IR = ["cargo", "test", "-p", "aethelgard-ir", "--test", "ground_split_4415e"]
CLI = ["cargo", "test", "-p", "aethelgard-cli", "--test", "supply_four_layer_tier1", "a_planted_power_ground"]
UNDRAWN = ["cargo", "test", "-p", "aethelgard-cli", "--test", "supply_four_layer_tier1", "a_declared_power_ground_validates"]
M = [
    # F18: the glue
    ("net-none", G, IR, "Some(spec.power.as_ref()?.ground_split.as_ref()?.net.as_str())", "None"),
    ("guard-load", S, EDA, "std::iter::once(load).chain(module)", "std::iter::empty().chain(module)"),
    ("guard-module", S, EDA, "std::iter::once(load).chain(module)", "std::iter::once(load).chain(None)"),
    ("children-dropped", S, EDA, "                    entry.extend(pads);\n                    continue;",
     "                    drop(pads);\n                    continue;"),
    ("judged-back", S, EDA, ".filter(|q| &q.input == k && q.reference != judged)", ".filter(|q| &q.input == k)"),
    ("exit-empty", S, EDA, ".map(|(_, pin)| ends(board, n1, &[(&r.reference, Some(pin))]))", ".map(|_| Vec::new())"),
    ("battery-entry-gnd", S, EDA, "            ends(board, n1, &[(q, Some(pin))]),\n",
     "            pad(board, \"GND\", q, pin).into_iter().collect(),\n"),
    ("battery-exit-empty", S, EDA, "            ends(board, n1, &[(input, None)]),\n", "            Vec::new(),\n"),
    ("n1-spelling", S, CLI, ".map(|n| crate::stack::board_net(spec, n));", ".map(|n| n.to_owned());"),
    ("n1-none", S, CLI, "let n1 = split.as_ref().map(|(s, _)| s.net.as_str());", "let n1: Option<&str> = None;"),
    ("split-none", S, CLI, "split: split.map(|(s, _)| s),", "split: None,"),
    ("dispatch", S, EDA, "Some((s, j)) => split_charge(what, ma, entry, exit, ret, r11, (s, j), solve),",
     "Some(_) => charge(what, ma, entry, ret, r11, solve),"),
    # F21: refused, never dropped
    ("f21-no-pin", S, EDA, "None => format!(\"`{}`'s row holds no ground pin\", q.part),", "None => continue,"),
    ("f21-neither", S, EDA, "                if !pads.is_empty() {\n                    names.push", "                if true {\n                    names.push"),
    # DESIGN §1.2: the block
    ("net-name", G, IR, "if g.net.eq_ignore_ascii_case(crate::GND) {", "if false {"),
    ("two-layers", G, IR, "if spec.board.copper_layers < 4 {", "if false {"),
    ("plane-net", G, IR, ".find(|l| l.net.as_deref() == Some(g.net.as_str()))", ".find(|_| false)"),
    ("no-members", G, IR, "if !g.members.input && g.members.regulators.is_empty() {", "if false {"),
    ("member-twice", G, IR, "if g.members.regulators[..i].contains(r) {", "if false {"),
    ("member-unknown", G, IR, "power.regulators.iter().find(|q| &q.reference == r)",
     "power.regulators.iter().find(|q| &q.reference == r).or(power.regulators.first())"),
    ("gate-return", G, IR, "if power.drop_limits.iter().any(|l| l.domain == reg.output) {", "if false {"),
    ("tie-unheld", G, IR, "table.get(&g.tie.part).map(|row| &row.kind)", "table.get(\"CRCW0402_Z_0\").map(|row| &row.kind)"),
    ("tie-over", G, IR, "if i128::from(crossing) > i128::from(tie.max_milliamps.value) {", "if false {"),
    ("cross-sinks", G, IR, ".filter(|s| member(&s.reference) != g.members.input)", ".filter(|_| true)"),
    ("cross-load", G, IR, "let crosses = if source_n1 { gnd || !n1 } else { n1 };", "let crosses = false;"),
    ("cross-both", G, IR, "let crosses = if source_n1 { gnd || !n1 } else { n1 };", "let crosses = if source_n1 { !n1 } else { n1 };"),
    ("cross-referenced", G, IR, ".map_or((true, false), returns),", ".map_or((true, false), |_| (true, false)),"),
    ("cross-anonymous", G, IR, "None => carriers.iter().fold((false, false), |(a, b), c| {", "None => carriers.iter().take(0).fold((true, false), |(a, b), c| {"),
    ("cross-child", G, IR, "&c.input == k && member(&c.reference) != source_n1", "false"),
    ("cross-both-nonmember", G, IR, "let crosses = if source_n1 { gnd || !n1 } else { n1 };",
     "let crosses = if source_n1 { gnd || !n1 } else { n1 && !gnd };"),
    ("cross-no-ground", G, IR, "(false, false) => (true, true),", "(false, false) => (false, false),"),
    ("child-ignd", G, IR, "crossing += load + ignd;", "crossing += load;"),
    ("undrawn-input", G, IR, "let input = g.members.input.then(|| p.input.reference.clone());", "let input: Option<String> = None;"),
    ("undrawn-tie", G, IR, "std::iter::once(g.tie.reference.clone())", "std::iter::empty()"),
    # Q-e1: emit's word for what it cannot draw
    ("undrawn-emit", E, UNDRAWN, "    if !undrawn.is_empty() {\n        return Err(EmitError::GroundSplitUndrawn", "    if false {\n        return Err(EmitError::GroundSplitUndrawn"),
]
only = sys.argv[1:]
os.chdir(root)
env = dict(os.environ, CARGO_BUILD_JOBS="6", RUST_TEST_THREADS="6")
mut = os.path.expanduser("~/.cache/aet-4415/e/mut")
os.makedirs(mut, exist_ok=True)
keep = {f: f"{mut}/{os.path.basename(f)}.keep" for f in (S, G, E)}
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
