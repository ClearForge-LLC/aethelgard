# AET-WO-4424: U30's rail side, tapped by its own sense net. Then Sentinel-03 binds U30 (4423's A6) and U31.B's drop-bounded credit (4423's A7)

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** `main` after `AET-WO-4423` stage B merges, named in the kickoff.
**Branch:** `wo/aet-4424-sense-net` (a stage's PR may use `wo/aet-4424<x>-…`).
**Author:** Claude (architect) · **Builder:** strong tier, with a full adversarial pass and a reduction pass.
**Phase:** P4. Written 2026-12-20; reserved 2026-12-17 when `4423` A4a was found infeasible as placed (roadmap §7.1, the row for this work order).
**Gate:** `OQ-09` answered (b) on 2026-12-24 (`docs/architecture.md` §8): no per-port limit, so nothing comes before this work order. Ordered 2026-12-24.
**Cadence:** one measure-first stop, then the build in at most two larger stages (Scotty, 2026-12-17; `docs/process.md` §3).

**Why now.** `AET-WO-4423` gave a bound monitor's ground side its own branch, kept off the fill and credited from the copper (A4b, A3, A5). Its rail side at U30.1 is still refused:
- `verify --fab-out` on the bound Sentinel-03 refuses with `monitor_untapped`, rail side only, for U30 and for U31.B (`4423` FEEDBACK §B).
- **A4a measured why:** U30.1's only entry is its 0.9 mm outer face, under the 1 mm `SUPPLY_RF` track. A branch narrower than its class enters only 25 µm from its own rail, and the class-width rule refuses it. With `clearance_um` to its own net (F33), no grid row enters. So the tap is infeasible as placed (ruled 2026-12-17, roadmap §5).
- **The sense connection is a separate sense net,** joined to `VDD_3V3_RF` by one tie whose leg to U30.1 is bounded from the copper, and nowhere else. Its copper can then be routed and fenced like the ground side's. (Amended 2026-12-24 at the stop: U30.1 has one face, so no separate net can be Kelvin there. The join is "at U30.1" by charge, not topology: the only current between the tie and U30.1 is the domain's load over a leg bounded from the copper. The credit is drop-bounded, and the verdict says so. Ruled (b), a 0 Ω tie, R1–R7, quoted in the FEEDBACK.)

Until this lands, Sentinel-03 cannot bind U30 (4423's A6), U31.B's credit cannot hang off the tap at U30.1 (4423's A7), and `--fab-out` stays refused by name. That refusal is correct, not a defect.

**Grounds.**
- **Read in full first:**
  - `AET-WO-4423.md`;
  - its FEEDBACK §A4b, §A4a (F28, F29), §A3, §A3b and §B;
  - `spike/4423/STOP.md`'s staging table (A6 and A7);
  - `spike/4423/PREDICTIONS-3.md`.
- **Code:**
  - `crates/aethelgard-eda/src/board.rs`: `BoardWaiver` refuses `net_tie_pad_groups`, because the adversarial pass of `AET-WO-1300` measured that the token turns two clearance violations, a short and two mask findings into passes (`tests/adversarial_1300.rs`).
  - `route/sense.rs`, `tap.rs`, `route.rs`'s fence.
- **Invariants and rulings:** `INV-01`, `INV-03`, `INV-06`, `INV-07` (the credit comes from the copper) and `INV-08` (every board but Sentinel-03 byte-identical); `RUL-14` (any new specification key, with the 2026-11-17 terms on optional keys); `RUL-20`; `RUL-22` (one source for the expectations, a checker deriving them independently).

> **What this is.**
> - **(1) Measure and design first.** Commit predictions in `spike/4424/PREDICTIONS.md` before any measurement, then measure on current `main`. Compare at least these ways to join a sense net to `VDD_3V3_RF` at U30.1, each with its cost:
>   - **(a) A net-tie footprint.** It must work *without* KiCad's `net_tie_pad_groups` waiver, which the engine refuses for a reason that still stands. Say how the join is declared, emitted and judged, and how DRC still sees every clearance.
>   - **(b) A 0 Ω part** at U30.1 as the join: a real BOM line, a footprint, its pad on the rail. Say what that does to the drop at U30.1 and the bound A8 computes.
>   - **(c) A placement change** that gives the rail side a second entry face, with no new net. Say which parts move and what moves with them.
>   - **For each:** whether the sense branch then enters and is credited from the copper; what `extract` and `verify --fab-out` say; the specification keys it needs, under `RUL-14`; the schematic and BOM change; and Sentinel-03's emit time.
>   - **A6:** Sentinel-03 binds U30, so U30 is credited, and readiness still names U31.B.
>   - **A7:** U31.B's drop-bounded credit, which hangs off U30.1's tap. Then readiness passes, and `bench-package-s03`'s steps merge into one (STOP.md's row for A7).
>   - **Stop** with one table (option, change, predicted and measured result, cost), a recommendation, and a staging proposal of at most two stages.
> - **(2) Build to the ruling,** stage by stage.
>
> It is NOT:
> - a waiver, a widened clearance, a relaxed class-width rule, or a credit from anything but the copper;
> - a change to any board but Sentinel-03 (the hash list proves it);
> - per-port current limiting on the GH ports (the owner's decision, roadmap §7.1);
> - winning back the fill the sense keep-outs give up (its own §7.1 row).

## 1. Build

1. **(1).** Stop with the table, the recommendation and the staging proposal.
2. **(2),** in the ruled stages. Each closes with the adversarial pass and the reduction pass, and the last stage also closes with FEEDBACK.
3. **Carried from `4423` stage B** (ruled in #503's merge, 2026-12-20; FEEDBACK §B, F50 and the reduction findings). Build them in the first stage that touches `tap.rs`:
   - **A clearance at or above the relief gap is refused, by name** (F50 2). The specification's board clearance must stay below `THERMAL_GAP_NM` (0.5 mm), or `validate` refuses it under `RUL-14`. That one refusal closes both assumptions that rest on it: A5's cut at P (whose guard's mutant survived) and F33's exemption in `tap.rs` ("unless that copper meets P"). A mutant on the new refusal must die.
   - **Each supervisor window is pinned** (F50 3). This work order moves U30's rail side, so the windows move. An `extract` test pins each window on the bound board: both halves, the bounds, the bottom, the verdict and its `conditions`. `verify`'s JSON is not widened for it.
   - **`tap.rs`'s `unwrap_or_default` on `sense::areas`** (reduction finding 5) is labelled as unreachable or removed, in this work order's reduction pass.

## 2. Acceptance (whole work order)

- **On the bound Sentinel-03, `verify --fab-out` writes the fabrication package,** with no `monitor_untapped` finding. Every credit comes from extracted copper.
- **CI's expectations move only through `ci/expect/` deliberately,** each change named in the PR (`RUL-22`).
- **Every other committed board is byte-identical,** by the hash list, with `check drc` on each.
- **`check fill --expect` passes** on the new board. Its expectation file is regenerated by `check fill --rows`, and the change in islands and contacts is reported against `4423`'s.
- **Readiness passes,** and the package carries U30 and U31.B's credits by name.
- **§1 item 3's three carried items are done,** each with its test.

## 3. Fences

- `aethelgard-ir` alone holds any new specification type (`RUL-01`, `RUL-16`).
- No `include_str!` or `include_bytes!` of a repository file from a crate's `src/` (`4423` F44).
- Changes to the steering documents go in FEEDBACK, not in the branch.

## 5. Adversarial pass, full

- Plant a sense net joined at two points.
- Plant a join whose leg to U30.1 carries a second source or load, or whose bounded drop reaches the margin (amended 2026-12-24).
- Plant a sense branch that reaches the rail upstream of the pad.
- Plant a sense net with no join.
- Plant a 0 Ω part removed from the BOM but left on the board.
- Plant a net-tie footprint that tries KiCad's waiver token.

Each must be refused by name. Mutants go on every guard this work order adds.

## 7. Flag-and-stop conditions

- **A measured value the predictions did not state.**
- **An option that needs a waiver,** or a check relaxed for one board.
- **A specification key whose absence would relax a check** (`RUL-14`, 2026-11-17).
- **Any board but Sentinel-03 moving a byte.**
- **The stage passing about 2,500 changed lines.**
