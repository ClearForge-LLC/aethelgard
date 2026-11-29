# AET-WO-4415b: L-V1 in the router — results against the predictions

2026-11-29, on branch `wo/aet-4415b-router-cap` from `main` `294e1071`. The predictions are `PREDICTIONS.md` (commit `10685167`), and the records are in `out/`.

## 0. Answer first

- **The router meets a 1.5 mm cap on every pin the gate reads, terminals included,** on Sentinel-03 with `fanout_max_um: 1500` declared on `VDD_3V3`.
  - The capped `dev` board is **byte-identical to probe P3's**: board hash `6e625d36…`, as in `spike/4415/out/p-time.tsv`.
  - Every one of the 28 pins is at P3's length; the worst is 1.25 mm (U1.30, U1.16).
- **It costs no emit time. It saves some:** the capped `dev` emit takes 49.2–51.2 s, against `main`'s uncapped 67.3–68.7 s in the same interleaved rounds. The search runs once, before the ladder.
  - **The saving is measured, and it is not fewer rip-ups.** 7 of the 16 capped rungs stop early: every bounded-first rung but one refuses at `/EXT_SDA` (F9 on Sentinel-03 itself). The rungs that route rip up as much as uncapped: 204 against 205 a rung (`out/ripups.txt`).
- **Uncapped, nothing moved:**
  - all 195 committed files with a `schema_version` give the same 225 emit and extract rows from `main`'s binary and this branch's. The committed list is against `main` `e31be4f9` (4416 merged, specification 34) and this branch with it merged (`5f8a41f2`); the earlier run against `294e1071` was identical too;
  - `route_measured`'s pinned work counts hold (271/271 eda tests);
  - Sentinel-03's `dev` emit is 67.5–70.6 s against `main`'s 67.3–68.7 s in the same rounds.
- **At 1.0 mm, the emit refuses `FanoutUnmet`** and names exactly FEEDBACK F4's 10 pins.
- **Two defects, found by planted tests and fixed or bounded** (FEEDBACK F8, F9):
  - the probe's trials biased one another through the router's history (fixed);
  - a held fan-out can strand a neighbouring pad, refused by name. It happens on Sentinel-03 too, on 7 of its 16 rungs. The ladder emits from the 9 that route, and its board is P3's.
- **Size, accepted whole after the reduction pass** (the 15:33Z ruling; §3): about 650 new code lines (about 110 of them comments), 136 moved unchanged, and 372 test lines (up from 250 after the mutant pass's tests). The diff is +1,158 / −193.

## 1. The predictions, scored

| | Predicted | Measured | Score |
|---|---|---|---|
| **B1** | P3's winners identical in every route call (70 %) | 15 runs × 16 calls: each run's winner identical in all 16 (`out/mb1-calls-runs.txt`) | **hit** |
| **B2** | 8 × k calls, k = 2 (band 1–5) | 16 calls: 8 rungs × pour steps 0 and 1 | **hit** |
| **B3** | about 40 / k s per step | 24.1–26.0 s per call (release, 8 threads contending), about 20 s per step | **hit** |
| **B4** | 1.5 mm met at P3's lengths; `extract` passes the cap; `VDD_3V3` 173.5 mV | 28/28 at P3's lengths (`out/capped1500-perpin.txt`); `extract` raises no `FanoutUnmet`; `VDD_3V3` 173,536 µV and `VDD_3V3_RF` 220,369 µV, both P3's to the µV (`out/capped1500-extract-summary.json`) | **hit** |
| **B5** | 1.0 mm refused, F4's 10 pins | `FanoutUnmet`, `VDD_3V3`, the 10 pins in the gate's order: `fanout_tier1` at the head; `out/capped1000-emit.json` is the same refusal from the build before F8's fix | **hit** |
| **B6** | capped `dev` emit 80 s, band 70–100; line ≤ 105 | 49.2 / 51.2 / 49.2 s (`out/time.tsv`) | **miss, low**: under the band and the line; the cause is measured (below) |
| **B7** | uncapped byte-identical (all specs); work counts unchanged; `dev` 66 ± 3 s | 225/225 rows identical (`out/hashlist-*.tsv`); the work-count tests pass; 67.5–70.6 s against `main`'s 67.3–68.7 at load 4.6–10 | **hit** |
| **B8** | 550–750 lines | about 1,036 inserted, 193 deleted after the reduction pass (§3) | **miss, high** |

**Why B6 missed low (measured, `out/ripups.txt`):**
- I priced the held fan-outs as extra work. In fact they leave fewer rungs to run to the end.
- **Uncapped,** 15 of the 16 route calls route, at a mean of 205 rip-ups and 168M work.
- **Capped,** 9 route, at 204 rip-ups and 179M. The other 7 (bounded-first, steps 0 and 1, all but via cost 320 at step 1) stop at `/EXT_SDA`, which cannot reach U1 pad 70 past `VDD_3V3`'s held fan-outs (F9).
- **So the saving is the work of seven rungs that end early, not cheaper routing.** The ladder emits from the 9 that route, and its choice is P3's board.

**Provenance:**
- **`out/capped1500-*`** came from the release build before F8's history fix. That build's board is byte-identical to the board after the fix (`cmp`), and both hash to `6e625d36…`, as the `dev` runs and P3 do.
- **The hash list** (`out/hashlist-*.tsv`) ran at the merged head's router: `main` `e31be4f9` against `5f8a41f2`, both release builds. Every non-test change since was made earlier, and none since.
- **The capped gate hook,** rebuilt on `fanout` and `fanout_unmet`: with a 1 µm cap, `extract` from `main`'s binary and from this branch's gives byte-identical stdout on Sentinel-03 (28 pins named) and on `sentinel-03-radio.json` (30, its module's pads among them, the only path through the shared-module branch). `s024l`'s cap test (`supply_tier1`) runs in the full suite.

## 2. What was built (one branch, local, unpushed)

- **The covered set** is `supply::fanout`: one list shared by the gate's cap and the router. It is factored from the gate's own selection (the load, the regulator's terminals, a shared module's pads), and computed only when a cap is declared.
  - The gate's 4415a hook now reads it through `supply::fanout_unmet`, the same function the emit judges by.
- **The per-pad hold:**
  - `near` treats held copper as pinning, as a pair's fixed copper does, with today's loop unchanged when nothing is held;
  - `unlay` keeps held copper in place (`take_up` spares it as well);
  - `route_ground` starts from the net's laid copper.
- **The pre-pass** (`Router::assign`): P3's search over each run of neighbouring covered pads.
  - **Runs come from geometry,** consecutive in the footprint and one fine pitch apart, not from parsing pad numbers.
  - **The objective is P3's:** the shortest worst exit, then the shortest total.
  - **`RUN_MAX` = 4 is its bound:** 384 layings a run.
  - **`SECOND_ROW_NM` = 1.6 mm is named with its measured derivation.** It can't make a run worse than first-row only, since that choice is always among the trials.
  - **Each trial reads its nets' zones as they stood when the run began.** Recomputed for every trial, the zones made the whole search cost 917M units of work, against the board's 350M bound.
- **Once, not per rung:** `route::assign` runs the search on a fresh router at `Rung::TODAY`, under the board's own `WORK` bound, never lifted. The emit stores the order on the stack (`Stack::fanout`), and every rung lays it.
- **The judge:** `write_placed_at` reads each routed rung's own text back and applies `fanout_unmet`. A rung that misses fails with `EmitError::Fanout` (kind `FanoutUnmet`), and the ladder treats it as not routed.

## 3. Size, measured against `294e1071`, after the reduction pass

The 15:33Z ruling accepted it whole, after the reduction pass, as one PR. The `supply.rs` moved count is by `git diff --color-moved --color-moved-ws=allow-indentation-change`.

| File | Code added (comments) | Moved unchanged | Tests | Deleted |
|---|---|---|---|---|
| `eda/src/route.rs` | 430 (66) | — | 234 | 17 |
| `eda/src/supply.rs` | 136 (about 25) | 136 | — | 173 |
| `eda/src/pcb.rs`, `schematic.rs`, `stack.rs` | 86 (13) | — | — | 7 |
| `cli/tests/fanout_tier1.rs`, two `Stack` literals | — | — | 138 | — |
| `ci/test-weights.tsv` | 3 | — | — | — |

**The reduction pass** (diff-sized, proposals from a fresh agent that had no stake in the code; measured −22 net):
- **Taken:**
  - `unlay` keeps held copper in place (`retain` on the held edges and vias), so held paths are no longer stored and replayed;
  - one `shared_module` rule for the gate and the covered list (it was stated twice);
  - `route_ground` reads `main_zone`;
  - `mcu_pads` inlined;
  - a test helper that rebuilt its own board;
  - three restating doc comments.
- **Found while taking them, and fixed:** `take_up` spared held vias but not held edges, so a trial run over a held track of its own net would have deleted that edge. It now spares both. On Sentinel-03 nothing moved: capped `6e625d36…`, uncapped `43068383…`, and both capped A/Bs are identical to `main`.
- **Kept:**
  - `near`'s fast path: today's loop with nothing held, unchanged in cost (B7);
  - a proposed merge of `take_up` into `unlay`: unproven.

## 6. The ladder's choice set under the cap (the 17:46Z ruling)

Rung indices are `RUNGS`' order: 0–3 not bounded-first, at via cost 24, 48, 96 and 320; 4–7 the same costs bounded-first. Each runs at pour steps 0 and 1. The rung comes from each board's own ladder record (`ladder rung R pour_step S`); the routed and refused calls from `out/ripups.txt`.

| | Routed calls | Refused calls | Chosen |
|---|---|---|---|
| **Uncapped** (`main`'s Sentinel-03) | 15: every rung at both steps, but rung 3 at step 1 | rung 3 at step 1 (its error not logged in that run) | **rung 7, step 1** |
| **Capped 1.5 mm** | 9: rungs 0–3 at steps 0 and 1, and rung 7 at step 1 | 7, each at `/EXT_SDA` ("cannot reach U1 pad 70: only held fan-outs of `VDD_3V3` stand in the way"): rungs 4, 5 and 6 at steps 0 and 1, and rung 7 at step 0 | **rung 7, step 1** |
| **Probe P3** (`spike/4415/p` board) | — | — | **rung 7, step 1**; the capped board is byte-identical to P3's |

- **The cap takes away 7 of the 16 calls, every bounded-first one but the one the ladder chooses.**
- **So the choice does not move,** but it hangs on one rung: rung 7 at step 1 is the only bounded-first call that still routes. If a later change strands `/EXT_SDA` there too, the capped ladder chooses from rungs 0–3 alone, or refuses.
- **For the board follow-up:** F9's lever (scoring a run's uncovered neighbours) would give the bounded-first rungs back.

## 4. The adversarial pass

Each attack aims at a false pass: a cap reported met, or an uncapped board moved.

| Attack | Result |
|---|---|
| **The emit passes a cap that `extract` refuses** | Held. The emit judges each rung's own written text with `fanout_unmet`, the function `extract`'s hook calls, after reading it back with `extract::read`. The capped board passes `extract` (B4). |
| **The ladder emits a rung that misses the cap** | Held. A missing rung fails in `write_placed_at` with `EmitError::Fanout`, and the ladder records it as not routed. Mutant `emit-judge-off` is killed. |
| **The emit and `extract` cover different pins** | Held. Both call `supply::fanout`: the emit on the placed board, `extract` on the read board, with the same netlist. The 1 µm A/B against `main` is identical on Sentinel-03 and the radio fixture, and `fanout_tier1` asserts 28 pins, both terminals among them. |
| **The search runs per rung** | Held. It runs once (B1), and every rung lays its order. Searching per rung would still fit under `WORK`, so mutant `order-ignored-search-per-rung` first survived. It is killed by the planted test's check that laying costs less work than searching. |
| **An order chosen at `Rung::TODAY` does not fit another rung** | Held. That rung's judge refuses it, and on Sentinel-03 all 9 routed rungs meet the cap. |
| **Held copper is ripped silently, or a pad is stranded silently** | Held. Held copper pins and is never taken up (`near-held-*`, `via-held-pins`). A stranded pad is refused by name (F9). |
| **The search's trials leave the router changed** | It did: history (F8), and a held edge `take_up` could delete (§3). Both are fixed. `the_search_chooses_the_laying_that_scores_best_from_where_it_began` checks that the choice is the true best of 384 trials, each laid fresh; without the per-trial restore it chose a 1.5 mm worst against 1.375. |
| **The uncapped path moves** | Held. 225/225 rows; work counts unchanged; `dev` time unchanged; `near`'s loop unchanged with nothing held. |
| **A covered pin that is no pad of a routed net** | Held. It is refused by name: `"{ref}.{pad}, a covered pin, is no pad of a routed net"`. |

## 5. Mutants: 16 of 16 killed, one per new guard (`mutants.tsv`, `mutants.py`)

- **The first run killed 9.** The 7 that survived each named a missing test, and each now has one:
  - **`near-held-pins`, `via-held-pins`, `take-up-spares-held-edge`:** a held track and a held via each pin on their own, and neither `unlay` nor a trial's `take_up` removes them (`held_copper_pins_and_neither_unlay_nor_a_trial_takes_it_up`). Before, either kind alone named the blocking net, so removing one went unseen.
  - **`history-not-restored`:** the search-optimality test above.
  - **`order-ignored-search-per-rung`:** the work check.
  - **`ground-no-prefill`:** it moved Sentinel-03's copper (`cc575f05…`) while every pin still met the cap. `fanout_tier1` now pins the capped board's routed copper by digest (segments and vias only, so no specification hash and nothing a version bump moves).
  - **`run-pitch-wide`:** the mutant was too weak. Widened 10×, it still left the side jump apart. With the distance check removed, it is killed.
