# AET-WO-4418 FEEDBACK

## Stage (1), 2026-12-01: measured, stopped

The table, the cost on the committed boards, the staging and the questions are in `spike/4418/RESULTS.md` (predictions first, `spike/4418/PREDICTIONS.md`, 26aa9687). This file holds what belongs to the architect.

**F1. Protected files (findings, never edited here).**
- D9: `docs/architecture.md:495-508` still draws parasitics flowing into a lock-stepped twin (`RUL-19`, `RUL-05` say otherwise).
- D3: `README.md:33` pins the quickstart's specification at commit 10806528.
- T6: `RUL-06` and `RUL-12` say no Python is generated; `aethelgard-twin/src/platform.rs:884-967` emits the PWR as a `Python.PythonPeripheral` script, and four `.py` files are tracked outside `spike/` (`ci/probe.py`, `ci/plant-s03-bound.py`, `container/debian-src.py`, `container/debian-gpl2.py`). Amend the rulings, or port the PWR stub to a pinned C# model (every platform golden moves).

**F2. This stage's own Python.** `spike/4418/probe/` holds three small Python probes (the decoy ELF, the ERC mutation, the rule-cost stand-in). They sit in `spike/`, as the audit's count of tracked Python excludes, and nothing outside `spike/` runs them.

**F3. A reader's claim, corrected by a full grep.** One of my read-only readers reported two `spike/` read sites for D6; a full grep finds the audit's six. Recorded so the D6 row is not read as half-fixed.

**F4. `verify`'s verdict carries no device times.** T1 had to be bracketed by sweeping `simulate --for` (a step witnessed in a run of window T happened before T). A stamp beside each witnessed step would make the next such question one run.

## Stage 2, 2026-12-01: the firmware checks (F1, F2)

Branch `wo/aet-4418-2-firmware` from `main` ad7053b3. Stage 1's sections are on #460; this one follows them once that merges.

**Built.**
- **F1.** `check pinout` is never `ok` without `hwdef.h`: the identity judge cannot run, so the judgement carries `identity_not_judged` (under `check` `identity`) and exits 1 (`Judgement::without_identity`; the CLI calls it when no `--hwdef-h` is given). An ELF with no executable (`PF_X`) `PT_LOAD` whose file bytes hold `e_entry` is refused `ElfHasNoCode`, exit 3, before its table is read.
- **F2.** `generate hwdef` refuses an HSE declared `external` (`HseBypassNotGenerated`) and a core supply declared `bypass` (`CoreSupplyNotGenerated`) by name, after `OscillatorNotCited`. Readiness calls the generator, so neither can be packaged either.
- The pincheck tests' synthetic ELF's one segment is now read and execute (flags 5), as a firmware's text is; `no_code` and `entry` plant the two decoys. It is a generated test input, not a committed board.

**What moved.** Nothing committed: every committed specification's `generate` output, every `generate hwdef` file and every refusal's kind are byte-identical (hash lists from ad7053b3's binary and this head's). The two committed external-HSE boards (`sentinel-02-bench-hse8`, `hse-external-8`) keep `OscillatorNotCited`. CI's pinout step already passes `hwdef.h`.

**Mutants** (each killed): `PF_X` ignored; the entry point ignored (an executable segment that misses it); the code check skipped; `without_identity` leaving `ok` true; the CLI never calling it; either F2 refusal dropped.

**Adversarial pass.**
- **A1: the code check bounds the decoy, not the firmware.** A file with two executable bytes at its entry passes `ElfHasNoCode`. It still fails without `hwdef.h`, and with a real one the identity judge reads the ELF's serial and parameter tables, which a decoy must then forge too. What remains is the firmware's own word (F3, northstar §6): the foreign judge in the twin is what witnesses it.
- **A2: a `PT_LOAD` over the parameter-storage sectors** (the audit's third remedy) is not refused: it needs the storage pages `hwdef.dat` places, which pincheck does not read. **Backlog row, pincheck.**
- **A3: an external HSE at an uncited frequency** is refused `OscillatorNotCited`, not `HseBypassNotGenerated`: either names a declaration the file cannot state, and the first is kept so no committed board's kind moves.

**Reduction.** Nothing to remove: `loaded_offset`'s own program-header checks serve the other symbol reads (the identity judge's tables), which do not pass through `executes`.

**Held nowhere.** Whether ArduPilot and ChibiOS honour `STM32_HSE_BYPASS` and a bypassed core supply on this board is unverified on silicon (audit, "Unverified"); emitting them instead of refusing would need that, by bench row.
