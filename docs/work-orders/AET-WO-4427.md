# AET-WO-4427: the fill Sentinel-03's sense keep-outs give up, won back where it pays

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** live `main`, named in the kickoff.
**Branch:** `wo/aet-4427-fill` (a stage's PR may use `wo/aet-4427<x>-…`).
**Author:** Claude (architect) · **Builder:** strong tier, with a full adversarial pass and a reduction pass.
**Phase:** P4. Written 2026-12-25, from roadmap §7.1's row "The fill the sense keep-outs give up" (`4423` A3, ruled 2026-12-17: "after `4423`; with `AET-WO-4424` or its own work order"). `4424` has merged (#512, #518) without taking it, so this is its own work order.
**Cadence:** one measure-first stop, then the build in at most two larger stages (Scotty, 2026-12-17 and 2026-12-25; `docs/process.md` §3).

**Why.**
- **What the keep-outs give up:** a bound monitor's sense branch is kept off the fill (`4423` A4b, A3, A5; `4424`). The pour therefore loses copper where the keep-out cuts it.
- **The row's numbers are 4423's:** 8 `GND` F.Cu islands, 203.007 mm², under the board's own rules (A3b). A3's F35, under KiCad's default fill, read 10 islands and 131.121 mm².
- **`4424` moved the board since,** and changed how `ci/expect/s03-bound-fill.tsv`'s `base` is taken (`AET-WO-4424.FEEDBACK.md`, the fill against 4423's: `base` is now Sentinel-03's own board with its sense keep-outs stripped). So nothing in this work order rests on the row's numbers until step 0 re-takes them on live `main`.

**Grounds.**
- **Read in full first:**
  - roadmap §7.1's row;
  - `AET-WO-4423.md` and its FEEDBACK §A2, §A3 (F35, F36) and §A3b;
  - `AET-WO-4424.md` and its FEEDBACK (the fill rows, R5, and the `--rows` finding: `check fill --rows` alone writes no `sense` rows);
  - `docs/handoff.md`'s traps (the fill is KiCad's, under the board's own rules; measure it only through `check drc`'s prepared copy).
- **Code:** `aethelgard check fill` and its `--rows` and `--expect`, the router's cost, `route/sense.rs` and `tap.rs`, and the pour estimate.
- **Invariants and rulings:**
  - `INV-03`, `INV-06`, `INV-07` (a credit comes from the copper);
  - `INV-08`: every board but Sentinel-03 byte-identical, by the hash list with `check drc` on each;
  - `RUL-14`, `RUL-20` and `RUL-22` (one source for the expectations; update them deliberately, never to make a run pass);
  - `4424` R5: U11's F.Cu pour stays at or over 700 mm². A stage under it stops, and nothing is tuned to get it back.

> **What this is.**
> - **(1) Measure first.** Commit predictions in `spike/4427/PREDICTIONS.md` before any measurement. Then measure on live `main`, through `check drc`'s prepared copy only:
>   - **The loss today:** islands and area by net and layer, keep-outs as built against keep-outs stripped. That is `4424`'s `base` method; name any difference from it.
>   - **The row's three ways, each measured, with what it costs:**
>     - **(a)** stitch the cut-off F.Cu pieces to In1's `GND` plane;
>     - **(b)** give the router a fill-aware cost, so a branch isn't laid where the fill could reach its pads only across it;
>     - **(c)** shorten the branch by moving U32. This is A2's lever, which failed three loop rules on 2026-12-16; say first what is different now, or drop it with that reason.
>   - **For each:** the area and islands won back; whether every sense branch still enters and is credited from the copper (`extract`, and `verify --fab-out` on the bound board); U11's pour against R5; `check drc` clean; Sentinel-03's emit time; and what moves under `ci/expect/`.
>   - **Also measure** whether the engine's pour estimate stays below KiCad's fill on every gated pour (A3b, reversing F36). Any option that inverts it stops.
>   - **Stop** with one table (option, change, predicted and measured result, cost), a recommendation, and a staging proposal of at most two stages. Recommending **none** is a valid answer if no option pays for its code.
> - **(2) Build to the ruling,** stage by stage.
>
> It is NOT:
> - a narrower keep-out, a widened clearance, a waiver, or a credit from anything but the copper;
> - a change to any board but Sentinel-03;
> - the per-port GH current limit (`OQ-09`, answered (b)), or anything under `.github/workflows/` or `ci/` beyond the expectation files `RUL-22` names. `AET-WO-4426` owns those while it runs; ask before touching either.

**Amended 2026-12-25T20:10Z (architect, at the review of `AET-WO-4425`'s #536).**
- **What 4425 changes:** `check fill --rows` reads the board as `extract` does, so it writes the `sense` rows. That does §1 item 3's first half once #536 merges.
- **What it breaks:** `--rows` refuses on the keep-out-stripped `base` board, so `ci/expect/s03-bound-fill.tsv`'s `base` block has no writer. #536 states the block as held, as written at `4424`.
- **So this work order owns restoring a `base` writer.** Step 0's stop table proposes it: what it reads, what it never credits, and how a stripped board cannot reach the `a3` or `sense` blocks.

**Step 0 ruled 2026-12-26T07:35Z (architect, on the bus; stop at `spike/4427/STOP.md`, `6261ada1`).**
- **(c) is ruled: move U32,** anchored to U30.9 as measured: 449.0 mm² won back against main's `a3` (1,092.9 mm²), the credits by name unchanged, every other board identical. (a) and (b) are not built, so (a)'s judge question is moot.
- **One PR in two ordered commits,** not two stages, to save a CI wall:
  - **commit 1, the `base` writer:** on main's board, before (c), it reproduces the held `base` block of `ci/expect/s03-bound-fill.tsv` byte for byte. A stripped board handed in is refused by name, and it never writes `sense` rows;
  - **commit 2:** (c), then both blocks regenerated by the writers.
- **U13.9's F.Cu split** (2,105.5 → 1,024.0 mm² under the keep-out, unpredicted, restored only by (c)) is a finding in FEEDBACK. The prediction misses go into FEEDBACK as failed predictions with their measured values.
- **The `ci/expect/` re-pin is this work order's,** as data its change moves (`RUL-22`); `AET-WO-4426` owns `ci/`'s scripts, not the expectation files. Every moved byte is named in FEEDBACK, and aet1325 is told (`AET-WO-1325`'s byte gate covers `ci/expect/*`).

**Re-ruled 2026-12-26T15:10Z (architect, at (c)'s §7 flag, aet4415 10:00Z).**
- **(c) is not built.** Built, it grew Sentinel-03 by 0.8 mm in height (97.70 → 98.50 mm). That pushed five bounded variants out of the 100 mm bound and moved eleven tests, among them a planted refusal changing kind. That is too high a price for the fill, and re-pinning those tests is refused.
- **(a), stitching, is ruled,** judged as an extension that fails closed. A stitch via's F.Cu join is credited only from KiCad's fill as measured on `check drc`'s prepared copy, never assumed, and a stitch via whose join isn't in the measured fill is refused by name (`INV-07`). §5's stitching plants stand.
- **Commit 1, the `base` writer, landed alone as #545** (`ec065eb2`). (a) follows in its own PR.

## 1. Build

1. **(1).** Stop once with the table, the recommendation and the staging proposal.
2. **(2),** in the ruled stages. Each closes with the adversarial pass and the reduction pass, and the last stage also closes with FEEDBACK.
3. **Carried:** `4424` FEEDBACK's `--rows` finding (its writing half done by `AET-WO-4425`, #536; see the amendment above) (`check fill --rows` alone writes no `sense` rows, though its doc says `--rows` is the one way the file is written). In the first stage that touches `fill.rs`, either make `--rows` write them or correct the doc, with a test.

## 2. Acceptance (whole work order)

- **The ruled option's area and islands** are won back as measured, by `check fill --expect` on the built board. The expectation file is regenerated by the measured path only, and the change is reported against `4424`'s rows.
- **Every sense branch is still entered and credited from the copper.** `verify --fab-out` on the bound board writes the package with the same credits by name.
- **U11's F.Cu pour is at or over 700 mm²** (R5).
- **The pour estimate stays below KiCad's fill** on every gated pour.
- **Every other committed board is byte-identical,** by the hash list, with `check drc` on each.

## 3. Fences

- `aethelgard-ir` alone holds any new specification type (`RUL-01`, `RUL-16`).
- No `include_str!` or `include_bytes!` of a repository file from a crate's `src/` (`4423` F44).
- **Steering documents:** changes go in FEEDBACK, not in the branch.
- **CI:** `--no-fail-fast` is `AET-WO-4426`'s. Until it lands, a red shard can hide later reds, so read a red run's other shards before you push again.

## 5. Adversarial pass, full

- **Stitching:**
  - plant a stitch via onto a net other than `GND`;
  - plant a stitch inside a sense keep-out;
  - plant one that joins a sense branch to the plane.
- **The fill-aware cost:** plant a cost that lays a branch across the only path the fill has to a pad. It must be refused, or measurably worse, by name.
- **The expectations:** plant an expectation row edited by hand. `check fill --expect` must refuse it.
- **Any option:** plant a version that drops U11 under 700 mm².

Each is refused by name. Mutants go on every guard this work order adds.

## 7. Flag-and-stop conditions

- **A measured value the predictions did not state.**
- **An option that needs a narrower keep-out,** a waiver, or a check relaxed for one board.
- **Any board but Sentinel-03 moving a byte.**
- **U11 under 700 mm²,** or the pour estimate above KiCad's fill.
- **The stage passing about 2,500 changed lines** of code and tests (generated fixtures and logs counted apart).
