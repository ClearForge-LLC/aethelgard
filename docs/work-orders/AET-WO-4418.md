# AET-WO-4418 — the false passes the 2026-11-30 audit found, each refused or failed by name, measured first

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** `main`, named in the kickoff.
**Branch:** `wo/aet-4418-false-passes`.
**Author:** Claude (architect) · **Builder:** strong tier, with a full adversarial pass and a reduction pass.
**Phase:** P4, ahead of `AET-WO-4500`. Written 2026-11-30, ruled by Scotty the same day. **Cadence:** a measurement and a stop, then stages, one PR each.

**Why now.**
- The 2026-11-30 audit (`docs/reviews/2026-11-30-fable-audit.md`, its response beside it) found verdicts that say `pass` where the code doesn't establish it.
- **V1 bears on Sentinel-02 directly.** It is a DShot board, and today the foreign judge passes it with PWM firmware, or with firmware that sends no DShot frame at all.
- A corrected release (0.3.1 or 0.4.0) follows this work order. `RELEASE-0.3.0.md` carries the known-issue notice until then (D1).

**Grounds.** `INV-03`, `INV-06`, `INV-07`; northstar §6 (a firmware is judged by what it does, not by what it says about itself). Each finding's evidence is in the audit's row, cited by its id.

**The findings, by area.** The high finding first in each row; the mediums with the same cause go with it.

| Area | Findings | The false pass |
|---|---|---|
| The verdict's word | **V5**, V4 | Plain `verify` prints `pass` with no campaign (`verify.rs:1286`). `INV-03` reserves `pass` for all three gates. |
| The foreign judge | **V1**, **V2** | DShot unmet or silent is `info` (`foreign.rs:587`, `:1662`). Arming rests on the firmware's own MAVLink heartbeat, and the decoded throttle is never judged. |
| Firmware checks | **F1**, **F2**, F3–F6 | `check pinout` passes a 605-byte ELF with no code. `generate hwdef` drops HSE bypass and core-supply bypass with no refusal. |
| The specification | **I1**, **I2**, **I3**, **I4**, I5–I9 | No I²C pull-up ceiling (4 GΩ validates). Loads can be deleted or shrunk. Crystal caps of 1 fF pass. An acknowledgement survives any change to the value it acknowledged (Sentinel-03's 550 mW against its declared 570). |
| The twin's models | **T1**, **T2**, T4–T7 | Sensors answer at t = 0 after power-on. `OTYPER`, `TIMINGR` and `BDTR.MOE` are never judged, yet `pass` stays true. |
| ERC | **E1**, E2–E6 | `check erc` judges pins by the types the schematic declares for itself. |
| Claimed fixed | D9, T6, D3, E4, F6, I6, D6, T9, T5, C3, I10, V4 | Twelve findings earlier reviews recorded as fixed are still present. Each gets its fix here or a backlog row, with the test that fails without the fix. |

> **What this is.**
> - **(1) Measure first.** Commit predictions in `spike/4418/PREDICTIONS.md` before any measurement.
>   - **Reproduce each high finding** on `main` with the audit's input, or show it no longer reproduces.
>   - **For each one, propose its rule:** the input that must fail, the named refusal or finding, and where it sits (`validate`, `solve`, a judge, a check).
>   - **The cost on the committed boards:** which of the 40-odd specifications, examples and fixtures each rule would refuse today. A rule that refuses a committed board is a stop, not a silent fixture edit.
>   - **The specification version:** which rules need a field or a bump. The whole work order takes at most one bump.
>   - **V2 and T2 may be larger than a rule.** Say what a model-side arming witness and a judged `OTYPER`/`TIMINGR` cost, and whether either belongs in its own work order.
>   - **Stop** with the table, the staging (each stage green alone, under about 600 lines) and your leans.
> - **(2) Build to the ruling, stage by stage.** Each rule comes with its planted input, and each test with a mutant it kills.
>
> It is NOT:
> - the sandbox (`AET-WO-4419`) or tool binding (`AET-WO-4420`);
> - a softer rule to keep a committed board passing. A board the new rule refuses is reported, not excused.

## 1. Build

1. **(1).** Stop with the table.
2. **(2), one stage per PR,** in the ruled order. Each stage closes with the adversarial and reduction passes and its FEEDBACK section.

## 2. Acceptance

- **Every high finding:** its input fails by name, and the audit's evidence command now exits nonzero, or its verdict is no longer `pass`.
- **`verify` without a campaign** doesn't print `pass` (V5).
- **A DShot board** with PWM firmware, or with no DShot frame, fails `verify` (V1).
- **Every committed board** that still passes is byte-identical, by a hash list; any that moves is listed with its reason. `ORDERED.sha256` holds 10 of 10.
- **The twelve "fixed" findings:** each row says fixed with its commit and test, or names its backlog row.
- **CI is green.**

## 3. Fences

- **Fence:** `aethelgard-ir` (with the bump named), the judges in `aethelgard-cli`, `aethelgard-pincheck`, `aethelgard-hwdef`, the ERC check in `aethelgard-eda`, the twin's models, fixtures and their tests, `spike/4418/`, `docs/work-orders/AET-WO-4418*`.
- **Not:** the router (`AET-WO-4415`'s), the twin path `AET-WO-4417` is building (coordinate: merge `main` before touching `renode/foreign.rs`), the steering documents.
- No `unsafe`. No new dependency without a stop.

## 5. Adversarial pass, full

- **A rule that passes the audit's exact input and fails a neighbour of it:** try the input one unit inside and one unit outside each bound.
- **A refusal swallowed by a blanket rule** (`info` again by another name).
- **A committed board kept passing** by editing its fixture instead of fixing the board.

## 7. Flag-and-stop conditions

- **After (1),** with the table.
- **A rule refuses a committed board.** Stop with the board and the reason.
- **A rule needs a datasheet value held nowhere.** Name it with a bench row.
- **A stage exceeds about 600 lines.** Propose a finer split.
