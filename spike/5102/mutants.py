"""AET-WO-5102: one mutant per guard this work order adds or changes, each run against the suite it lives
in; a mutant is killed when that suite fails. Restores every file and touches it (mutant-restore-touch)."""
import os, subprocess, sys, time
IR, CLI = "crates/aethelgard-ir", "crates/aethelgard-cli"
M = [
 ("M1 family maps a sibling part", f"{IR}/src/family.rs", '"STM32H753ZITx" => Some(Family::H7),', '"STM32H753ZITx" | "STM32H743ZITx" => Some(Family::H7),', "-p aethelgard-ir --test family"),
 ("M2 family maps nothing", f"{IR}/src/family.rs", '"STM32H753ZITx" => Some(Family::H7),', '"STM32H753ZITx" => None,', "-p aethelgard-ir --test family"),
 ("M3 cli validate admits every part", f"{CLI}/src/main.rs", "aethelgard_ir::family::of(&spec.mcu.part).ok_or_else(|| {", "Some(aethelgard_ir::family::Family::H7).ok_or_else(|| {", "-p aethelgard-cli --test validate_cli"),
 ("M4 cli validate refuses in other words", f"{CLI}/src/main.rs", "Refusal::new(err.kind(), Some(&spec.mcu.part), err.to_string())\n    })", "Refusal::new(err.kind(), Some(&spec.mcu.part), format!(\"{err}.\"))\n    })", "-p aethelgard-cli --test validate_cli"),
 ("M5 pin_table builds for any part", "crates/aethelgard-svd-hal/src/lib.rs", "None => Err(PinTableError::UnknownPart { part: part.into() }),", "None => build(MCU_BYTES, GPIO_BYTES),", "-p aethelgard-svd-hal --lib"),
 ("M6 pin_table refuses as another kind", "crates/aethelgard-svd-hal/src/lib.rs", "None => Err(PinTableError::UnknownPart { part: part.into() }),", "None => malformed(part),", "-p aethelgard-svd-hal --lib"),
 ("M7 hwdef reads the row of any part", "crates/aethelgard-hwdef/src/lib.rs", "        None => {\n            return Err(Refusal::UnknownMcu {\n                part: t.mcu.clone(),\n            });\n        }\n    };", "        None => mcu_row(&t.mcu)?,\n    };", "-p aethelgard-hwdef --test generate"),
 ("M8 hwdef refuses as another kind", "crates/aethelgard-hwdef/src/lib.rs", "            return Err(Refusal::UnknownMcu {\n                part: t.mcu.clone(),\n            });", "            return Err(Refusal::UnsupportedSeries {\n                part: t.mcu.clone(),\n                series: String::new(),\n            });", "-p aethelgard-hwdef --test generate"),
 ("M9 pincheck admits any table", "crates/aethelgard-pincheck/src/lib.rs", "        None => {\n            return Err(Refusal::UnsupportedPart {\n                part: package.part.clone(),\n            });\n        }", "        None => {}", "-p aethelgard-pincheck --test check"),
 ("M10 pincheck refuses as another kind", "crates/aethelgard-pincheck/src/lib.rs", "            return Err(Refusal::UnsupportedPart {\n                part: package.part.clone(),\n            });", "            return Err(Refusal::PartMismatch {\n                topology: topology.mcu.clone(),\n                table: package.part.clone(),\n            });", "-p aethelgard-pincheck --test check"),
 ("M11 eda draws any part", "crates/aethelgard-eda/src/schematic.rs", "    if !drawn || table.part != spec.mcu.part {", "    if table.part != spec.mcu.part {", "-p aethelgard-cli --test parts_arms_tier1"),
 ("M12 eda drops the table check", "crates/aethelgard-eda/src/schematic.rs", "    if !drawn || table.part != spec.mcu.part {", "    if !drawn {", "-p aethelgard-cli --test parts_arms_tier1"),
 ("M13 reserved_pins drops the HSE pins", f"{IR}/src/solve.rs", 'Some(crate::clock::Hse::Crystal(_)) => pins.extend(["PH0", "PH1"]),', "Some(crate::clock::Hse::Crystal(_)) => {}", "-p aethelgard-ir --test solve"),
 ("M14 ratchet ignores a new key", f"{IR}/tests/rul23/mod.rs", 'None => rose.push(format!("{}\\t{}\\tnew, {n} token lines", k.0, k.1)),', "None => {}", "-p aethelgard-ir --test rul23_ratchet"),
 ("M15 ratchet ignores a rise", f"{IR}/tests/rul23/mod.rs", 'Some(b) if n > b => rose.push(format!("{}\\t{}\\t{b} -> {n}", k.0, k.1)),', "Some(b) if n > b => {}", "-p aethelgard-ir --test rul23_ratchet"),
 ("M16 ratchet counts cfg(test) modules", f"{IR}/tests/rul23/mod.rs", "Some((k, _)) if its[k].test || ancestors_test(&its, k) => continue,", "Some((k, _)) if false && ancestors_test(&its, k) => continue,", "-p aethelgard-ir --test rul23_ratchet"),
 ("M17 ratchet's .repl rule dropped", f"{IR}/tests/rul23/mod.rs", 'if lower[end..].chars().next().is_none_or(|c| !word(c)) {', "if false {", "-p aethelgard-ir --test rul23_ratchet"),
 ("M18 ratchet skips the family place by name only for ir", f"{IR}/tests/rul23/mod.rs", "    out.retain(|p| !FAMILY_PLACES.contains(&p.as_str()));\n", "", "-p aethelgard-ir --test rul23_ratchet"),
 ("M38 guard admits a table row in another document", f"{IR}/tests/pages.rs", "Some(_) => r.id.split('|').nth(2) == Some(r.document.as_str()),", "Some(_) => true,", "-p aethelgard-ir --test pages"),
 ("M39 guard admits an item row in another document", f"{IR}/tests/pages.rs", "named.iter().all(|d| ds.contains(d))", "true", "-p aethelgard-ir --test pages"),
 ("M40 guard admits an item row naming no document", f"{IR}/tests/pages.rs", "!named.is_empty() && ", "", "-p aethelgard-ir --test pages"),
 ("M36 ratchet passes a fall", f"{IR}/tests/rul23_ratchet.rs", "    if !fell.is_empty() {", "    if false {", "-p aethelgard-ir --test rul23_ratchet"),
 ("M37 ratchet ignores a vanished key", f"{IR}/tests/rul23/mod.rs", "        if !now.contains_key(k) {", "        if false {", "-p aethelgard-ir --test rul23_ratchet"),
 ("M19 guard skips page-less rows", f"{IR}/tests/pages.rs", "if !paged && !by_id.contains_key(id.as_str()) {", "if false && !paged && !by_id.contains_key(id.as_str()) {", "-p aethelgard-ir --test pages"),
 ("M20 guard skips source items", f"{IR}/tests/pages.rs", "if !it.documents.is_empty() && !it.paged && !by_id.contains_key(it.id.as_str()) {", "if false {", "-p aethelgard-ir --test pages"),
 ("M21 guard skips vanished ids", f"{IR}/tests/pages.rs", "        if !exists {\n", "        if false && !exists {\n", "-p aethelgard-ir --test pages"),
 ("M22 guard admits an empty page", f"{IR}/tests/pages.rs", "        if r.page.trim().is_empty() {", "        if false {", "-p aethelgard-ir --test pages"),
 ("M23 guard lets the ? rows rise", f"{IR}/tests/pages.rs", "    if unresolved > UNRESOLVED {", "    if unresolved > UNRESOLVED + 1 {", "-p aethelgard-ir --test pages"),
 ("M24 guard admits two sha256s for a document", f"{IR}/tests/pages.rs", "Some(s) if s != r.sha256 => fail.push(", "Some(s) if false && s != r.sha256 => fail.push(", "-p aethelgard-ir --test pages"),
 ("M25 guard admits another document's bytes", f"{IR}/tests/pages.rs", "if r.document == doc && r.sha256 != *own {", "if false {", "-p aethelgard-ir --test pages"),
 ("M26 guard's page pattern takes any p.", f"{IR}/tests/pages.rs", "let start = i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');", "let start = true;", "-p aethelgard-ir --test pages"),
 # after the adversarial pass and the 08:40Z ruling
 ("M27 the H7 default refused into no pins", f"{IR}/src/solve.rs", "    let mut pins = reserved_pins(family, spec.mcu.hse.as_ref());", "    let mut pins = if crate::family::of(&spec.mcu.part).is_some() { reserved_pins(family, spec.mcu.hse.as_ref()) } else { vec![] };", "-p aethelgard-ir --test solve"),
 ("M28 guard skips a non-string document", f"{IR}/tests/pages.rs", '.filter(|d| !d.is_string())', '.filter(|d| false && !d.is_string())', "-p aethelgard-ir --test pages"),
 ("M29 guard reads nested citations as its own text", f"{IR}/tests/pages.rs", ".filter(|x| !x.is_object() && !x.is_array())", ".filter(|_| true)", "-p aethelgard-ir --test pages"),
 ("M30 guard lets one id hold two texts", f"{IR}/tests/pages.rs", ".is_some_and(|t| t != text)", ".is_some_and(|t| false && t != text)", "-p aethelgard-ir --test pages"),
 ("M31 guard skips a kept row's page", f"{IR}/tests/pages.rs", ".is_some_and(|t| !t.contains(&r.page))", ".is_some_and(|t| false && !t.contains(&r.page))", "-p aethelgard-ir --test pages"),
 ("M32 guard admits any page text", f"{IR}/tests/pages.rs", '} else if !(r.page == "?" || r.page == NOT_HELD || has_page(&r.page)) {', "} else if false {", "-p aethelgard-ir --test pages"),
 ("M33 guard drops static mut", f"{IR}/tests/pages.rs", '        .or_else(|| t.strip_prefix("static mut "))\n', "", "-p aethelgard-ir --test pages"),
 ("M34 guard reads only /// blocks", f"{IR}/tests/pages.rs", '(t.starts_with("//") && !t.starts_with("//!"))', 't.starts_with("///")', "-p aethelgard-ir --test pages"),
 ("M35 guard ends a const only at a bare ;", f"{IR}/tests/pages.rs", '.split(" //")', '.split(" //NEVER")', "-p aethelgard-ir --test pages"),
]
only = sys.argv[1:]
env = dict(os.environ, CARGO_BUILD_JOBS="6", RUST_TEST_THREADS="6")
killed = 0
for name, path, old, new, test in M:
    if only and name.split()[0] not in only:
        continue
    src = open(path).read()
    assert src.count(old) == 1, (name, old)
    open(path, "w").write(src.replace(old, new)); os.utime(path)
    try:
        r = subprocess.run(["cargo", "test", "-q", "--offline"] + test.split(), capture_output=True, text=True, env=env)
        built = "error[E" not in r.stderr
        k = r.returncode != 0
        out = r.stdout + r.stderr
        failed = sorted({l.split()[0] for l in out.split("failures:")[-1].splitlines() if l.startswith("    ")} if "failures:" in out else set())
    finally:
        open(path, "w").write(src); t = time.time() + 1; os.utime(path, (t, t))
    killed += k
    print("%s\t%s\t%s\t%s" % (name, "KILLED" if k else "SURVIVED", "" if built else "(compile error)", " ".join(failed)), flush=True)
print("killed %d of %d" % (killed, len(M)))
