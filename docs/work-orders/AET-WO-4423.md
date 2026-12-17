# AET-WO-4423: the Sentinel-03 board follow-up. The board adopts the split, the bound monitor's copper and the owed rows, measured first

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** `main` at `bc322c16` or later, named in the kickoff.
**Branch:** `wo/aet-4423-s03-board` (a stage's PR may use `wo/aet-4423<x>-…`).
**Author:** Claude (architect) · **Builder:** strong tier, with a full adversarial pass and a reduction pass.
**Phase:** P4. Written 2026-12-14; Scotty queued it on 2026-12-09 ("A next") and gave the go on 2026-12-14.
**Cadence:** a measure-and-design stop, then the build in the stages the ruling names. Each stage is its own PR.
**Pace:** one builder at a time (Scotty, 2026-12-07), so this is the only build running.

**Why now.** `AET-WO-4415` closed (#478–#483) with the engine able to split a ground, but `examples/sentinel-03.json` is untouched by design (4415 §(2)). The checked-in board still refuses: CI's `bench-package-s03` pins two `supply_drop_over_limit` refusals, `VDD_3V3` 286.657 mV against 110 and `VDD_3V3_RF` 220.845 mV against 145 (the 2026-12-14 audit, `docs/reviews/2026-12-14-cx.md`). `spike/4415/4415h/BOUNDS-S03.md` measured the same board with the split at 70.400 and 88.089 mV, inside 100 × 100 mm on 8 of 9 seeds. Several roadmap §7.1 rows wait on this one board change.

**Grounds.**
- **Read in full first:** `spike/4415/4415h/BOUNDS-S03.md` (its specification `bounds/s03-bounds.json`), and FEEDBACK `AET-WO-4415` F9, F20, F24, F37 and F39.
- **Roadmap §7.1 rows owned by the board follow-up:**
  - the bound monitor's copper (`4416` F2, Q5);
  - U31.B's drop-bounded credit (`4416` F5, Q6);
  - the supervisor window read at U32's pin (`4416` F4, F6, Q7);
  - U30's 3.6 V absolute maximum (`4413` G1);
  - a split port's ground pins and mounting pads (`4415` F20, F24);
  - the capped ladder's `/EXT_SDA` rung hang (`4415b`, F9; roadmap §5, the `4415b` entry).
- **F39's three findings:**
  - the power strip is sized by its parts, not by its member buck's pour;
  - the s024l fixture's trim stays named;
  - the JST GH ports' 1.0 A per contact against a 2,000 mA `VDD_5V` budget shared over J6–J8 with no per-port share.
- **The TXU0304 wording** that 4415 §(2) handed here. Find its source and quote it at the stop. If it is held nowhere, that is a stop item.
- `INV-03`, `INV-06`, `INV-07` (the credit comes from the copper), `INV-08` (every board but Sentinel-03 byte-identical); `RUL-20`; **`RUL-22`** (a decision is stated from one source; a checker derives it independently; the two are tested at their boundary).

> **What this is.**
> - **(1) Measure and design first.** Commit predictions in `spike/4423/PREDICTIONS.md` before any measurement, then measure on current `main`.
>   - **The board:** `examples/sentinel-03.json` with BOUNDS-S03's specification as the start (the split, R70 the tie, J5–J8 on `GND_PWR`, L-V1, L-RF2, R91 the 0603). For each change against it, list the version bump it needs, if any.
>   - **The split ports' grounds (F20, F24):** every ground pin and mounting pad of a split port on one net, or a footprint without mounting pads. State which, per connector, with the footprint's citation.
>   - **The bound monitor's copper (`4416` F2):** U32's pour keep-out, its bypass, the ground tap on every outer layer the pours fill, the router's two tap branches, and U32 placed so it routes. Then U31.B's credit (F5), the supervisor window at U32's pin with the tap's residual (F4, F6), and U30's window at both ends (G1). For each: is it a board change, an engine change, or both? What does `extract` credit afterwards?
>   - **The GH ports:** a per-port share of `VDD_5V` that each contact's 1.0 A rating bounds, declared in the specification and judged, or a refusal by name. Cite eGH by page.
>   - **The strip's sizing (F39):** a pour estimate before routing, so a short member buck is refused or the strip widened before the router runs. Or show why `BuckPourShort` after routing is enough. Measure on s024l untrimmed.
>   - **F9 under the board's cap:** count the rungs that refuse at `/EXT_SDA` on the adopted board. If the ladder still hangs on one rung, propose the lever.
>   - **One source for the board's expected results (`RUL-22`):** CI's s03 jobs pin numbers today (`ci.yml` L748–777, `ci/plant-s03-bound.py`). Propose where those numbers come from once the board changes, and how a test catches the pinned copy drifting from the board.
>   - **The cost:** lines per stage; Sentinel-03's emit time; `bench-package-s03`'s and `bench-package-s03-bound`'s CI time.
>   - **Stop** with a table: item, change, predicted result, stage. Add a **staging proposal**. Each stage is green alone, and each moves Sentinel-03's bytes only as it says, every other board's not at all.
> - **(2) Build stage by stage to the ruling.**
>
> It is NOT:
> - a softer drop limit, a bound re-derived toward the answer, or a seed picked to fit;
> - a new readiness rule for Sentinel-01 or its package. `fab/` stays as it is;
> - the certified lower bound;
> - arbitrary polygon regions (`1325`'s successor);
> - the sandbox (`4419`) or tool binding (`4420`).

## 1. Build

1. **(1).** Stop with the table and the staging proposal.
2. **(2), one stage per PR,** in the ruled order. Each stage closes with the adversarial and reduction passes and its FEEDBACK section.
3. **Regrouped 2026-12-17 (Scotty: fewer, larger stages; roadmap §5).** After A3b, the remaining stages run as **stage B**: A5, A8 and A9, the `check fill --expect` surface fix, and F42 measured. It is one PR, opened by a measure-first stop that fires only on a failed prediction, and closed by one adversarial pass, one reduction pass and one FEEDBACK section. **A6 and A7 move to `AET-WO-4424`**, because both hang off U30's rail side.

## 2. Acceptance (whole work order)

- **`examples/sentinel-03.json` adopts the split** and emits inside 100 × 100 mm. `check drc` passes with every loop rule. `extract` shows `VDD_3V3` ≤ 110 mV and `VDD_3V3_RF` ≤ 145 mV, with the read board's joins at 1.
- **CI's s03 jobs** expect the new results, drawn from the source the ruling names (`RUL-22`). A test fails when the pinned copy and the board disagree.
- **Each owed §7.1 row** is done, refused by name, or handed on with its reason in FEEDBACK.
- **Every other board is byte-identical,** by a hash list (`INV-08`), and `ORDERED.sha256` holds 10 of 10.
- **CI is green** on each stage. `bash ci/prepush.sh` passes before every push, and every probe and gate includes `check drc`.

## 3. Fences

- **Fence:**
  - `examples/sentinel-03.json` and its committed outputs;
  - `aethelgard-ir` (any field the ruling adds, its validation and the version bump);
  - `aethelgard-eda` (placer, router, pour, emitter, readers, `supply.rs`, `extract`);
  - the s03 CI jobs and `ci/plant-s03-bound.py`; `ci/` weights, by the REFIT RULE;
  - fixture boards and their tests; `spike/4423/`; `docs/work-orders/AET-WO-4423*`.
- **Not:**
  - `fab/` (Sentinel-01's package);
  - any other committed board's bytes;
  - the drop limits; `4310`'s readiness rules beyond what a §7.1 row above names;
  - the steering documents.
- No `unsafe`. A new dependency is a stop.
- **Disk:** build output on `/scratch/forge`. When a stage merges, prune files over 1 MiB that are not text evidence, and record what was freed in FEEDBACK.

## 5. Adversarial pass, full

- **A pass bought by the seed:** the adopted board passes on `emit`'s own seed, not a hand-picked one.
- **A credit taken from the declaration,** not the copper: the monitor credited without a tap on the read board, or a port's share trusted without the contact's rating.
- **A pinned expectation that moves with the board** and so can never fail (`RUL-22`, the audit's A1 pattern).
- **A split port that still joins** through a mounting pad or a second ground pin.
- **Another board moving a byte,** by a default where a key is absent.

## 7. Flag-and-stop conditions

- **After (1),** with the table and the staging proposal.
- **Sentinel-03 cannot pass both drop limits inside 100 × 100** with the owed changes, or `check drc` refuses it.
- **Any other board moves a byte.**
- **A figure the work needs is held nowhere** (the GH contact rating's page, the TXU0304 wording, a footprint's mounting pads).
- **A stage exceeds about 600 lines.** Stop and propose a finer split.
