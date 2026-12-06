"""AET-WO-4415g (g2) mutants, one per new guard: apply, run the suite it lives in, restore (cp + touch), record.

Host suites: the IR's members, the eda unit tests, the reader on the routed split board (through_hole_tier1), the
members placed on Sentinel-03 and emit's refusal (supply_four_layer_tier1, by name). The planted case runs ERC and
DRC, so its mutants run in the pinned image (ci-img.sh, which caps itself).
Usage: python3 mutants-g2.py [name ...]
"""
import os, shutil, subprocess, sys, time

root = os.environ.get("AET_ROOT", "/home/forge/aethelgard-4415")
IRG = "crates/aethelgard-ir/src/ground_split.rs"
SCH = "crates/aethelgard-eda/src/schematic.rs"
PWR = "crates/aethelgard-eda/src/schematic_power.rs"
S = "crates/aethelgard-eda/src/stack.rs"
READ = "crates/aethelgard-eda/src/route/read.rs"
LOOPS = "crates/aethelgard-eda/src/loops.rs"
SUP = "crates/aethelgard-eda/src/supply.rs"
FILES = (IRG, SCH, PWR, S, READ, LOOPS, SUP)


def four(name):
    return ["cargo", "test", "-p", "aethelgard-cli", "--test", "supply_four_layer_tier1", "--", name]


IR = ["cargo", "test", "-p", "aethelgard-ir", "--test", "ground_split_4415e"]
MEMBERS = four("the_members_ground")
UNPLACED = four("a_declared_power_ground_validates")
TH = ["cargo", "test", "-p", "aethelgard-cli", "--test", "through_hole_tier1"]
STACK = ["cargo", "test", "-p", "aethelgard-eda", "--lib", "--", "stack::"]
ENDS = ["cargo", "test", "-p", "aethelgard-eda", "--lib", "--", "a_childs_ground_pin"]
CASE = ["IMAGE", "cargo", "test", "--locked", "-p", "aethelgard-cli", "--test", "supply_four_layer_tier1", "--", "a_planted_power_ground"]
TWO = ["IMAGE", "cargo", "test", "--locked", "-p", "aethelgard-cli", "--test", "supply_four_layer_tier1", "--", "a_port_on_both_grounds"]
M = [
    ("ir-member-input", IRG, IR, "let on = (g.members.input && p.input.reference == reference)", "let on = (p.input.reference == reference)"),
    ("ir-member-reg", IRG, IR, "|| g.members.regulators.iter().any(|r| r == reference);", "|| false;"),
    ("ground-of", SCH, MEMBERS, "Some(net) => self.rail(net),", "Some(_) => self.ground(),"),
    ("site-gate", PWR, MEMBERS, "let g = b.ground_of(&p.input.reference);\n            resistor(b, &x.gate_resistor", "let g = b.ground();\n            resistor(b, &x.gate_resistor"),
    ("site-minus", PWR, MEMBERS, "    let minus = b.ground_of(&p.input.reference);\n    b.parts.push(Part {\n        lib_id: POWER_IN_SYMBOL,", "    let minus = b.ground();\n    b.parts.push(Part {\n        lib_id: POWER_IN_SYMBOL,"),
    ("site-bulk", PWR, MEMBERS, "let plus = b.rail(BATTERY_NET);\n        let minus = b.ground_of(&p.input.reference);", "let plus = b.rail(BATTERY_NET);\n        let minus = b.ground();"),
    ("site-regulator", PWR, MEMBERS, "let g = b.ground_of(&reg.reference);", "let g = b.ground();"),
    ("drawn-rail", S, MEMBERS, "|| aethelgard_ir::ground_split::net(spec) == Some(net)", "|| false"),
    ("stray-region", SCH, MEMBERS, "(None, Some(_)) => {", "(None, Some(_)) if false => {"),
    ("unplaced", SCH, UNPLACED, "(Some(net), None) => {", "(Some(net), None) if false => {"),
    ("place-split", SCH, MEMBERS, "if let (Some(net), Some(region)) = (stack.power_ground.clone(), region) {", "if let (Some(net), Some(region)) = (None::<String>, region) {"),
    ("tie", SCH, MEMBERS, "    ground_tie(&mut b)?;\n", ""),
    ("stack-power-ground", S, MEMBERS, "power_ground: aethelgard_ir::ground_split::net(spec).map(|n| board_net(spec, n)),", "power_ground: None,"),
    ("declared-planes", S, TH, "Some(net) if self.regions.is_empty() => beside_gnd(&self.planes, net),", "Some(_) if false => self.planes.clone(),"),
    ("declared-planes-split", S, CASE, "Some(net) if self.regions.is_empty() => beside_gnd(&self.planes, net),", "Some(net) => beside_gnd(&self.planes, net),"),
    ("beside", S, STACK, "            out.push((l.clone(), net.to_owned()));\n", ""),
    ("read-split-already", READ, CASE, ".filter(|_| stack.regions.is_empty())", ".filter(|_| true)"),
    ("read-no-zone", READ, TH, "if one(&z, \"net\")?.and_then(|n| n.arg(1)) == Some(n1) {", "if false {"),
    ("read-one-rect", READ, TH, "Some([r]) => *r,", "Some([r, ..]) => *r,"),
    ("read-owned", READ, TH, "Ok(std::borrow::Cow::Owned(split))", "Ok(std::borrow::Cow::Borrowed(stack))"),
    ("read-call", READ, TH, "let split = split_read(&board, stack, outline)?;", "let split = std::borrow::Cow::Borrowed(stack);"),
    ("k5-member", LOOPS, CASE, "let ground = aethelgard_ir::ground_split::member(spec, &d.regulator).map_or_else(", "let ground = None::<&str>.map_or_else("),
    ("mount", SCH, CASE, "Some(n1) if names(n1) && !names(GND) => b.rail(n1),", "Some(n1) if false => b.rail(n1),"),
    ("mount-gnd", SCH, TWO, "Some(n1) if names(n1) && !names(GND) => b.rail(n1),", "Some(n1) if names(n1) => b.rail(n1),"),
    ("symbol", SCH, CASE, "let lib = if rail == GND || self.power_ground == Some(rail) {", "let lib = if rail == GND {"),
    ("ends-exit", SUP, ENDS, "let Some((_, pin)) = ground_pin(pp, &r.part) else {", "let Some((_, pin)) = ground_pin(pp, &r.part).or(Some((\"\", \"\"))) else {"),
]
only = sys.argv[1:]
os.chdir(root)
env = dict(os.environ, CARGO_BUILD_JOBS="6", RUST_TEST_THREADS="6", XDG_RUNTIME_DIR=f"/run/user/{os.getuid()}", MEM="16G")
mut = os.path.expanduser("~/.cache/aet-4415/g2/mut")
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
        fails += sorted({l.split()[0] for l in out.splitlines() if l.endswith("--- FAILED")})
        print(f"{name}\t{v}\t{time.time()-t:.0f}s\t{','.join(x.split('::')[-1] for x in fails)[:200]}", flush=True)
        open(f"{mut}/{name}.log", "w").write(out)
        shutil.copy2(keep[f], f)
        os.utime(f, None)
finally:
    for f, k in keep.items():
        shutil.copy2(k, f)
        os.utime(f, None)
