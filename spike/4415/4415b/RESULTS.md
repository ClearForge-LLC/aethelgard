# AET-WO-4415b: L-V1 in the router — results against the predictions

2026-11-29, on branch `wo/aet-4415b-router-cap` from `main` `294e1071`. The predictions are `PREDICTIONS.md` (commit `10685167`), and the records are in `out/`.

## 0. Answer first

- **The router meets a 1.5 mm cap on every pin the gate reads, terminals included,** on Sentinel-03 with `fanout_max_um: 1500` declared on `VDD_3V3`.
  - The capped `dev` board is **byte-identical to probe P3's**: board hash `6e625d36…`, as in `spike/4415/out/p-time.tsv`.
  - Every one of the 28 pins is at P3's length; the worst is 1.25 mm (U1.30, U1.16).
- **It costs no emit time. It saves some:** the capped `dev` emit takes 49.2–51.2 s, against `main`'s uncapped 67.3–68.7 s in the same interleaved rounds. The search runs once, before the ladder. The likely reason for the saving, not measured, is that the held fan-outs leave the rungs less to rip up.
- **Uncapped, nothing moved:**
  - all 195 committed files with a `schema_version` give the same 225 emit and extract rows from `main`'s binary and this branch's;
  - `route_measured`'s pinned work counts hold (271/271 eda tests);
  - Sentinel-03's `dev` emit is 67.5–70.6 s against `main`'s 67.3–68.7 s in the same rounds.
- **At 1.0 mm, the emit refuses `FanoutUnmet`** and names exactly FEEDBACK F4's 10 pins.
- **Two defects, found by planted tests and fixed or bounded** (FEEDBACK F8, F9):
  - the probe's trials biased one another through the router's history;
  - a held fan-out can strand a neighbouring pad. That case is refused by name.
- **The size is over the line, and that is the stop** (§3): about 1,040 lines inserted and 175 deleted.

## 1. The predictions, scored

| | Predicted | Measured | Score |
|---|---|---|---|
| **B1** | P3's winners identical in every route call (70 %) | 15 runs × 16 calls: each run's winner identical in all 16 (`out/mb1-calls-runs.txt`) | **hit** |
| **B2** | 8 × k calls, k = 2 (band 1–5) | 16 calls: 8 rungs × pour steps 0 and 1 | **hit** |
| **B3** | about 40 / k s per step | 24.1–26.0 s per call (release, 8 threads contending), about 20 s per step | **hit** |
| **B4** | 1.5 mm met at P3's lengths; `extract` passes the cap; `VDD_3V3` 173.5 mV | 28/28 at P3's lengths (`out/capped1500-perpin.txt`); `extract` raises no `FanoutUnmet`; `VDD_3V3` 173,536 µV and `VDD_3V3_RF` 220,369 µV, both P3's to the µV (`out/capped1500-extract-summary.json`) | **hit** |
| **B5** | 1.0 mm refused, F4's 10 pins | `FanoutUnmet`, `VDD_3V3`, the 10 pins in the gate's order: `fanout_tier1` at the head; `out/capped1000-emit.json` is the same refusal from the build before F8's fix | **hit** |
| **B6** | capped `dev` emit 80 s, band 70–100; line ≤ 105 | 49.2 / 51.2 / 49.2 s (`out/time.tsv`) | **miss, low**: under the band and the line |
| **B7** | uncapped byte-identical (all specs); work counts unchanged; `dev` 66 ± 3 s | 225/225 rows identical (`out/hashlist-*.tsv`); the work-count tests pass; 67.5–70.6 s against `main`'s 67.3–68.7 at load 4.6–10 | **hit** |
| **B8** | 550–750 lines | about 1,040 inserted, 175 deleted (§3) | **miss, high** |

**Why B6 missed low (likely, not measured):** I priced the held fan-outs as extra work. The likely cause is that the rungs route with the covered pins already settled, so they rip up less; I did not read the rip-up counts. The board is P3's, so the copper is unchanged.

**Provenance:**
- **`out/capped1500-*`** came from the release build before F8's history fix. That build's board is byte-identical to the board after the fix (`cmp`), and both hash to `6e625d36…`, as the `dev` runs and P3 do.
- **The hash list** ran at `cacf27a0`'s code. The only later source change is a lint-only rewrite of one map insert in `route.rs`.
- **The capped gate hook,** rebuilt on `fanout` and `fanout_unmet`: with a 1 µm cap, `extract` from `main`'s binary and from this branch's gives byte-identical stdout on Sentinel-03 (28 pins named) and on `sentinel-03-radio.json` (30, its module's pads among them, the only path through the shared-module branch). `s024l`'s cap test (`supply_tier1`) runs in the full suite.

## 2. What was built (one branch, local, unpushed)

- **The covered set** is `supply::fanout`: one list shared by the gate's cap and the router. It is factored from the gate's own selection (the load, the regulator's terminals, a shared module's pads), and computed only when a cap is declared.
  - The gate's 4415a hook now reads it through `supply::fanout_unmet`, the same function the emit judges by.
- **The per-pad hold:**
  - `near` treats held copper as pinning, as a pair's fixed copper does, with today's loop unchanged when nothing is held;
  - `unlay` lays held copper again;
  - `route_ground` starts from the net's laid copper.
- **The pre-pass** (`Router::assign`): P3's search over each run of neighbouring covered pads.
  - **Runs come from geometry,** consecutive in the footprint and one fine pitch apart, not from parsing pad numbers.
  - **The objective is P3's:** the shortest worst exit, then the shortest total.
  - **`RUN_MAX` = 4 is its bound:** 384 layings a run.
  - **`SECOND_ROW_NM` = 1.6 mm is named with its measured derivation.** It can't make a run worse than first-row only, since that choice is always among the trials.
  - **Each trial reads its nets' zones once per run.** Per trial, they cost 917M units of work, against the board's 350M bound.
- **Once, not per rung:** `route::assign` runs the search on a fresh router at `Rung::TODAY`, under the board's own `WORK` bound, never lifted. The emit stores the order on the stack (`Stack::fanout`), and every rung lays it.
- **The judge:** `write_placed_at` reads each routed rung's own text back and applies `fanout_unmet`. A rung that misses fails with `EmitError::Fanout` (kind `FanoutUnmet`), and the ladder treats it as not routed.

## 3. Size, measured against `294e1071` (stop)

| File | + | − | What |
|---|---|---|---|
| `eda/src/route.rs` | 559 | 11 | about 435 code (67 of them comments) and 125 tests |
| `eda/src/supply.rs` | 265 | 160 | about 85 lines moved unchanged (the terminals and the pad helpers); new: `Covered`, `fanout`, `fanout_unmet`, `load_of`, `load_pads` |
| `eda/src/pcb.rs`, `schematic.rs`, `stack.rs` | 88 | 4 | the judge, `placed_board`, `fanned`, `EmitError::Fanout`, the stack field |
| `cli/tests/fanout_tier1.rs` | 123 | 0 | the fixture proof (1.5 mm met, 1.0 mm refused) |
| two `Stack` literals in tests, `ci/test-weights.tsv` | 5 | 0 | |

**The split I propose,** each part byte-identical uncapped:

- **b1, about 420 lines:** the shared covered set and the emit's judge. With a cap declared, the emit meets it or refuses `FanoutUnmet` by name. No router change: as `main` routes, Sentinel-03 is refused at 1.5 mm (M3: 4–5 pins over).
- **b2, about 620 lines:** the hold, the run search, `assign` once, and `fanout_tier1`'s proof that 1.5 mm is met.
