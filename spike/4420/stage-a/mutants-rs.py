#!/usr/bin/env python3
"""AET-WO-4420 stage A: one mutant per Rust guard the stage adds or changes, each run against the suite it lives in.
Each mutant replaces one exact, unique text; the source is restored and touched after each run (a restored file keeps an
old mtime, so cargo would reuse the mutant's binary). Run from the repo root on the host, CARGO_BUILD_JOBS=6."""
import os, subprocess, sys, time
TW = "crates/aethelgard-twin/src/tviburi.rs"
GD = "crates/aethelgard-twin/src/guard.rs"
RC = "crates/aethelgard-cli/src/records.rs"
RN = "crates/aethelgard-cli/src/renode.rs"
TWIN = ["-p", "aethelgard-twin", "--lib"]
MAP = ["-p", "aethelgard-cli", "--test", "tviburi_class_map_tier1"]
REC = ["-p", "aethelgard-cli", "--lib", "records"]
BIN = ["-p", "aethelgard-cli", "--bin", "aethelgard", "--", "guard", "undisturbed", "record", "stop_names"]
M = [
    ("format line", TW, "if manifest.lines().next() != Some(FORMAT) {", "if false {", [TWIN]),
    ("schema 3", TW, '\\"schema\\":3}}\\n");\n    let rows', '\\"schema\\":2}}\\n");\n    let rows', [TWIN]),
    ("restates by file lines", TW, '&& f[0] == "file"\n', '&& f[0] == "source"\n', [TWIN, MAP]),
    ("order from the file lines", GD, '.filter_map(|(f, _)| f.strip_prefix("stm32h7-")?.strip_suffix("-restate.repl"))\n        .collect();',
     '.filter_map(|(f, _)| f.strip_prefix("stm32h7-")?.strip_suffix("-restate.repl"))\n        .rev()\n        .collect();', [MAP]),
    ("acknowledged is info", RN, "aethelgard_cli::records::ACKNOWLEDGED => Finding::info(f.kind, f.message),",
     "aethelgard_cli::records::ACKNOWLEDGED => Finding::plain(f.kind, f.message),", [BIN]),
    ("acknowledged class held", RC, 'Some(class @ ("stock-wrong" | "acknowledged"))', "Some(class)", [REC]),
    ("acknowledged release held", RC, '                if text(&record, "model_version") != Some(release) {\n                    fail(\n                        RELEASE_MISMATCH,\n                        format!(\n                            "{source}: an acknowledged',
     '                if false {\n                    fail(\n                        RELEASE_MISMATCH,\n                        format!(\n                            "{source}: an acknowledged', [REC]),
    ("acknowledged counted", RC, "Some(a) => a.1 += 1,", "Some(_) => {}", [REC]),
    ("a stop's message keeps infos out", RN, 'let guards: Vec<_> = guards\n                .into_iter()\n                .filter(|f| f.severity != "info")',
     'let guards: Vec<_> = guards\n                .into_iter()\n                .filter(|_| true)', [BIN]),
]
killed = 0
for name, path, old, new, suites in M:
    src = open(path).read()
    if src.count(old) != 1:
        print(f"SITE NOT UNIQUE ({src.count(old)}): {name}"); sys.exit(2)
    open(path, "w").write(src.replace(old, new))
    t0 = time.time(); dead = False; why = ""
    try:
        for s in suites:
            r = subprocess.run(["cargo", "test", "-q", "--locked"] + s, capture_output=True, text=True)
            if r.returncode != 0:
                dead = True
                why = next((l for l in (r.stdout + r.stderr).splitlines() if l.startswith("    ") and "::" in l), "build or test failed")
                break
    finally:
        open(path, "w").write(src); os.utime(path, None)
    killed += dead
    print(f"{'killed  ' if dead else 'SURVIVED'} {name} ({path}) {why.strip()} [{time.time() - t0:.0f} s]", flush=True)
print(f"MUTANTS: {killed} of {len(M)} killed")
