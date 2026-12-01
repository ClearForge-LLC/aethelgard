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
