#!/usr/bin/env python3
"""AET-WO-5105: one mutant per call of `family::modelled`, each dropping that call, run against the plants that
must kill it (`crates/aethelgard-cli/tests/enumeration/gates.rs`, in the `validate_cli` target).

    python3 -I spike/5105/mutants.py LOGDIR [ID...]    from the repository root, CARGO_TARGET_DIR set; IDs (M1…) to run some

Each mutant's source is restored byte for byte and touched after its run. Writes LOGDIR/<id>.log and prints
id, verdict (killed: the run failed; SURVIVED otherwise) and the first failing assertion's line, to be read.
"""
import os
import subprocess
import sys
import time
from pathlib import Path

MUTANTS = [
    ("M1 validate", "crates/aethelgard-ir/src/lib.rs",
     "        let family = family::modelled(&self.mcu.part, family::Gate::Validate)\n            .map_err(IrValidationError::PartNotModelled)?;",
     "        let family = family::Family::H7;"),
    ("M2 solve", "crates/aethelgard-ir/src/solve.rs",
     "    let family = crate::family::modelled(&spec.mcu.part, crate::family::Gate::Solve)\n        .map_err(|e| SolveError::InvalidSpecification(IrValidationError::PartNotModelled(e)))?;",
     "    let family = crate::family::Family::H7;"),
    ("M3 emit place", "crates/aethelgard-eda/src/schematic.rs",
     "    // `validate` included.\n    modelled(spec)?;\n",
     "    // `validate` included.\n"),
    ("M4 emit design", "crates/aethelgard-eda/src/schematic.rs",
     "    // without `place`, so the design asks too.\n    modelled(spec)?;\n",
     "    // without `place`, so the design asks too.\n"),
    ("M5 board crate", "crates/aethelgard-svd-hal/src/board.rs",
     "        aethelgard_ir::family::modelled(&solved.mcu, aethelgard_ir::family::Gate::Generate)\n            .map_err(BoardError::PartNotModelled)?;\n",
     ""),
    ("M6 hwdef", "crates/aethelgard-hwdef/src/lib.rs",
     "    let mcu = aethelgard_ir::family::modelled(&t.mcu, aethelgard_ir::family::Gate::GenerateHwdef)\n        .map_err(Refusal::PartNotModelled)?;",
     "    let mcu = aethelgard_ir::family::Family::H7;"),
    ("M7 pinout table", "crates/aethelgard-pincheck/src/lib.rs",
     "    for part in [&package.part, &topology.mcu] {", "    for part in [&topology.mcu] {"),
    ("M8 pinout topology", "crates/aethelgard-pincheck/src/lib.rs",
     "    for part in [&package.part, &topology.mcu] {", "    for part in [&package.part] {"),
    ("M9 twin platform", "crates/aethelgard-twin/src/platform.rs",
     "    aethelgard_ir::family::modelled(&topology.mcu, aethelgard_ir::family::Gate::Platform)\n        .map_err(TwinError::PartNotModelled)?;\n",
     ""),
    ("M10 predicate defaults", "crates/aethelgard-ir/src/family.rs",
     "        _ => Err(NotModelled {\n            part: part.to_owned(),\n            gate,\n        }),",
     "        _ => Ok(Family::H7),"),
    # after the adversarial pass (F8): check pinout's own call before the topology's validate, and check_silicon's
    ("M11 pinout before validate", "crates/aethelgard-cli/src/pinout.rs",
     "    aethelgard_ir::family::modelled(&topology.mcu, aethelgard_ir::family::Gate::CheckPinout)\n        .map_err(|e| Stop {\n            code: EXIT_INVALID_SPEC,\n            ..refused(CheckRefusal::PartNotModelled(e))\n        })?;\n",
     ""),
    ("M12 check_silicon", "crates/aethelgard-svd-hal/src/board.rs",
     "    aethelgard_ir::family::modelled(&solved.mcu, aethelgard_ir::family::Gate::Generate)\n        .map_err(BoardError::PartNotModelled)?;\n    // Every enabled",
     "    // Every enabled"),
    # after the merge with #557 (AET-WO-4429): check pinout's exit split. M13's killer is the bin's
    # every_exit_70_refusal_keeps_the_contract (cargo test -p aethelgard-cli --bin aethelgard every_exit_70)
    ("M13 admit's part at 70", "crates/aethelgard-cli/src/pinout.rs",
     "        CheckRefusal::PartNotModelled(_) => EXIT_INTERNAL,",
     "        CheckRefusal::PartNotModelled(_) => EXIT_INVALID_SPEC,"),
    ("M14 topology's part at 2", "crates/aethelgard-cli/src/pinout.rs",
     "        .map_err(|e| Stop {\n            code: EXIT_INVALID_SPEC,\n            ..refused(CheckRefusal::PartNotModelled(e))\n        })?;",
     "        .map_err(|e| refused(CheckRefusal::PartNotModelled(e)))?;"),
]


def main():
    logs = Path(sys.argv[1])
    logs.mkdir(parents=True, exist_ok=True)
    only = sys.argv[2:]  # mutant ids to run, all if none
    for name, file, old, new in MUTANTS:
        if only and name.split()[0] not in only:
            continue
        path = Path(file)
        source = path.read_bytes()
        text = source.decode()
        if text.count(old) != 1:
            sys.exit(f"{name}: the guard is not found exactly once in {file}")
        path.write_text(text.replace(old, new))
        try:
            run = subprocess.run(
                ["cargo", "test", "-q", "-p", "aethelgard-cli", "--test", "validate_cli", "gates", "--", "--test-threads=6"],
                capture_output=True, text=True)
        finally:
            path.write_bytes(source)
            now = time.time()
            os.utime(path, (now, now))
        log = logs / (name.split()[0] + ".log")
        log.write_text(run.stdout + run.stderr)
        first = next((l for l in (run.stdout + run.stderr).splitlines() if "assertion" in l or "panicked" in l
                      or l.startswith("error")), "-")
        print(f"{name}\t{'killed' if run.returncode else 'SURVIVED'}\t{first}", flush=True)


main()
