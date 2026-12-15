# AET-WO-4423 FEEDBACK: the Sentinel-03 board follow-up

Builder: the 4423 builder. Part (1) stopped at `2a10fcdd` (#487, squash-merged as `cf68de7f`) and was ruled 2026-12-14T23:00Z (R1–R6). This file is opened at A0, and each stage adds its section.

## From (1), handed here by the ruling (R4)

**F1. F9 does not occur on the adopted board, so no lever is built.**
- Measured on the probe tree (`spike/4423/RESULTS.md` M4): no rung refuses at `/EXT_SDA`.
- At each pour step, rungs 0–3 (not bounded-first) refuse at `/FLASH_CS`: "only held fan-outs of VDD_3V3 stand in the way".
- Rungs 4–7 route, and rung 7 is chosen at step 1.
- The four dead rungs per step cost threads, not wall time, since rungs route in parallel.

**F2. F39 (1): `BuckPourShort` after routing is enough, and a pre-route estimate is not built.**
- The optimistic pre-route estimate for s024l's U10 (zone area less other nets' pads) is F.Cu 1,915, In1.Cu 2,043 and B.Cu 2,043 mm², all over the 1,500 mm² need.
- The routed untrimmed board is refused at 1,218 / 1,288 / 1,407 (E1, M5). Routing took 37–41 % of the estimate on F.Cu.
- A pre-route gate would need a routing discount. That discount is a fitted number, the WO's "bound re-derived toward the answer".
- The refusal's "nearest" figures differ from F39's (1,124 / 1,298 / 1,185). Where F39's came from is not measured.

**F3. A protected document carries today's figures.** `docs/reviews/2026-12-14-cx.md` L118 quotes the job that pins 286.657 / 220.845 mV. It goes stale at A1 and is left for the architect, since the review is protected.

## A0: one source for Sentinel-03's expected results (`RUL-22`)

**What landed:**
- **`ci/expect/sentinel-03.json`**, written by hand. It states:
  - extract's verdict, outline, supplies and findings;
  - `verify`'s verdict and failing gates;
  - the `--fab-out` refusal;
  - the planted binding's kinds.
- **`ci/s03-expect.py`**, which both s03 CI jobs call in place of their inline literals. Its fixture test, `ci/test-s03-expect.sh`, runs in the tools job.
- **Two tests in `via_ring_tier1`**:
  - one holds the file to extract on the emitted board;
  - one, reading no board, holds it to the specification's drop limits, ground split and outline bound.
- **Sentinel-03 in `hwdef_tier1`'s `BOARDS`.**

**F4. `ci/docs-tests.tsv` cannot route the file, and need not.**
- The ruling (R2) named routing via `ci/docs-tests.tsv`, as `STOP.md` §3 proposed. That table inventories only literals naming docs-only paths, and `route.sh check` refuses a row the inventory does not find.
- `ci/expect/sentinel-03.json` is code-class: `route.sh classify` gives `class=code`, because only `docs/`, `fab/*.md` and root `*.md` are docs.
- So any pull request that touches the file already runs every job, the tier-1 test and both s03 jobs included. The intent (an edit runs the test) holds without a row.
- `STOP.md` §3 was wrong about the mechanism.

**F5. The hwdef fixture gap is closed.**
- Sentinel-03's three committed hwdef fixtures named the example's sha256 (`bb01baaf…`), but no test compared them with `examples/sentinel-03.json`.
- With Sentinel-03 in `BOARDS`, `each_ci_board_generates_its_committed_file` solves the example and fails on a stale topology, as it does for the other six boards. The whole target ran in 0.46 s with it.
- A1 regenerates the fixtures with the adopted specification.

**F6. The board-equality test costs no extra `extract`.**
- `via_ring_tier1`'s acceptance test already ran `extract` on Sentinel-03 with its own specification.
- That run now sits in a `OnceLock` (`s03_extracted`) that both tests read, so the target's CI weight (`ci/colocate.tsv`) is unchanged.
- The acceptance test's pinned `["supply_drop_over_limit"; 2]` is gone: the expectation states the findings.
- Locally the target took 928 s, almost all of it that S03 emit and `extract`.

**F7. What the file cannot catch (common mode, named in the file, the test's doc comment and the PR).**
- The tier-1 test and CI's jobs run the same engine and the same KiCad, so a fault that moves both alike passes the equality.
- The specification check does not share that mode: it can refuse a stated verdict, but it cannot know the right microvolts.
- A pull request that changes the board and the file together passes CI by design, because the edit is visible in its diff.

**F8. Two `fab_tier1` tests pinned the jobs' inline literals, and A0 repointed them.**
- `ci_asserts_sentinel_03_s_refusal_in_its_own_job_on_its_one_path` and `ci_asserts_a_bound_monitor_the_copper_does_not_tap_refuses_its_package` read `ci.yml` and asserted each figure and assertion as text in the job. With the literals moved, both failed in the pre-push gate.
- They now assert three things:
  - each job runs `ci/s03-expect.py` on `ci/expect/sentinel-03.json` in its mode;
  - the checker keeps every assertion the old text pinned (`"error" not in v`, the failing gates, the `monitor_bound` phrase, `assert not others`, `not_written`, "a package was written");
  - no job line but a comment names a finding kind, `FabricationNotReady`, "drop bound" or a bound part.
- The figures they pinned (the two drop messages, `["monitor_untapped"] * 2 + …`, "U30 binds U32") are no longer pinned a second time. They are in the file, held there by `via_ring_tier1` and, against the real run, by both jobs. That is `RUL-22`'s one source, not a weaker check.

**Adversarial pass (A0):**
- **Can the file be re-blessed?** No tool writes it. The tests' failures print `serde_json::Value`'s `Debug` form (`Object {"domain": String(…)}`), which is not JSON, so it cannot be pasted back as a block.
- **Did the CI checker get softer than the literals it replaced?**
  - `verify` now compares (kind, message) pairs and the set of failing gates. Before, it compared messages and asserted every other gate passed. That is the same strength or stricter.
  - `fab` and `bound` keep every assertion they had.
  - `fab` refuses an expectation whose status is not `refused`, so A7 must change the checker deliberately.
- **A file that states a pass the limits do not give** fails the agreement test (mutant 1 below).
- **Another board moving a byte:** A0 changes no source the engine reads.

**Mutants (one per guard A0 adds; each killed, each file restored):**
1. **The agreement test:** `VDD_3V3`'s verdict flipped to `pass` in the file. `sentinel_03_s_expectation_agrees_with_its_specification` fails (left `pass`, right `fail`).
2. **The board equality:** `VDD_3V3`'s drop set to 286,658 µV in the file. `sentinel_03_s_extract_is_what_its_expectation_states` fails ("the supplies moved"), and the agreement test still passes.
3. **The hwdef row:** one pin in `sentinel-03.topology.json` changed (`PB11` to `PB12`). `each_ci_board_generates_its_committed_file` fails: "sentinel-03: the committed topology is stale".
4. **The outline bound:** the file's outline set to `100.01 x 99.75`. The agreement test fails, since 100.01 mm is over `max_outline_um`'s 100,000 µm.
5. **The CI checker:** `ci/test-s03-expect.sh`'s planted drifts:
   - a moved message, a finding gone, another gate failing, a wrong exit code, an expectation edited away from the run;
   - a refusal naming fewer parts, a written package, a planted tap gone, an unknown mode.

   It passes 12 of 12. Run on M7's real `verify` and `--fab-out` reports, against a scratch copy of the file stating the adopted board's results, it passes, and the committed file fails that run.
6. **The no-figure guard (F8):** a job line `grep -q supply_drop_over_limit …` planted in `bench-package-s03`. `ci_asserts_sentinel_03_s_refusal_in_its_own_job_on_its_one_path` fails ("the job holds supply_drop_over_limit").
7. **The checker-holds guard (F8):** `assert not others` removed from `ci/s03-expect.py`. `ci_asserts_a_bound_monitor_the_copper_does_not_tap_refuses_its_package` fails ("ci/s03-expect.py lost assert not others").

**Reduction pass (A0):**
- Three inline Python blocks in `ci.yml` (57 lines) are replaced by one script that both jobs share.
- The acceptance test's own pinned kinds are deleted.
- Nothing else was found to remove: the checker's three modes are each used by a CI step.

**Furnace ledger (at the ruling, before A0):**
- Pruned:
  - `/scratch/forge/aet-4423-probe` 3.0 G;
  - `/scratch/forge/aet-4423-t1` 5.7 G;
  - `/scratch/forge/aet-4415-cache` from 2.3 G to 82 M. Kept: what `main` cites, namely `sh/ci-img.sh`, `h2b/seeds.log`, `h2-c3/`, and `h2-m/e/` and `h2-m/f/` (the committed `one.sh` scripts' working directories).
- Held:
  - `/scratch/forge/aethelgard-4423` (the worktree and its target);
  - `/scratch/forge/aet-4423-cache` (the image kit, the cargo home, (1)'s boards and logs).

## A0b: the port row by footprint (ruled 2026-12-15T04:55Z)

**F9. T1 was wrong about two of `outline_tier1`'s ten failures, and R1 was ruled on that description.**
- (1)'s T1 (`spike/4423/RESULTS.md` L18) gave all ten as "the fixture's outline and placements moved".
- At A1, `order_only_renamings_place_the_fixture_the_same_way` and `a_reseeded_placement_is_deterministic_and_name_free` failed for another reason: the adopted board's port row (J5–J8 on `GND_PWR`) was ordered by reference. A power ground's group is ranked apart by reference (`rank_apart`), so an order-only renaming swapped the 4-pin J8 with a 6-pin port. The unsplit board has no port row, so these tests never reached it before.
- So two of the ten were this defect, not a moved figure. A1 stopped; the ruling put this stage before it. `RESULTS.md` is (1)'s dated record and is left as written.

**What landed:** `port_rank` in `pcb.rs`, used by the port row's one call in `power_strip` (the `EdgePlan::Bottom` call to `alone`).
- The order is widest courtyard first, then the taller courtyard, then more pads (the footprint's own, counted), each larger first. Only then does the rank decide, or the reference with no rank, as before.
- Courtyard, not the keep box the probe used, because the keep box holds the reference text as the part writes it: a name, inside a fix for name dependence. On the adopted board both give `b650df4d`.
- Nothing else in the engine changed: the input's column (`EdgePlan::West`), `connector_edges`, `place_connectors` and `rank_apart` are as they were.
- The unit test `the_port_row_is_by_footprint_so_a_renaming_places_it_the_same`: three ports of 4, 10 and 6 circuits on a power ground go in the row widest first, west to east. Each footprint lands at the same coordinates under an order-only renaming:
  - with a bound, every reference class reversed;
  - with none, only J5 and J7 swapped, since without a bound reference order still places the other parts (`AET-WO-1313c`), and reversing them all moved C40 and the resistors (measured), which is outside this fence.

**F10. The residual limit.** Two geometrically identical footprints (the same courtyard and pad count) still fall back to the rank or reference, so a renaming can swap them, as on the side edges today. The board is then the same but for which name each carries. On the adopted board this is J5, J6 and J7 (each SM06B-GHS-TB): the renaming tests compare placements by footprint, so they pass. It is named in `port_rank`'s doc comment. It is not a defect for this WO (ruling).

**F11. Nothing on main moves.**
- No example on main declares a ground split, so the port row never runs there.
- Every example was emitted, and `check drc` run on each, by `main`'s `04f207e9` and by A0b, in the pinned image. All 15 output files (board, schematic, BOM of the five boards that emit) are byte-identical, and the emit and drc reports are identical once their output paths are set aside. The two refusals (`invalid-zero-domain`, `sentinel-02-bench-hse8`'s `DrawsNoBoard`) are unchanged.
- The plants with a split, `supply_four_layer_tier1`:
  - `s024l_split`'s ports J9–J11 are all SM04B, alike in all three keys, so they keep their order;
  - the members test's J6, J7 and J8 (6, 6 and 4 circuits) were already widest first in reference order.
- Measured: the whole target passes with A0b, 9 of 9 in 732 s, so no pinned figure moves and none is edited.

**F12. The adopted board on A1's WIP with this stage under it** (`c6c68028` plus this `pcb.rs`, not a commit): it emits in 47 s as `b650df4d…`, `check drc` passes, and both renaming tests pass. `outline_tier1`'s other eight failures are A1's to classify, as ruled.

**Adversarial pass (A0b):**
- **Does a name still reach the row?** The keys are courtyard extents and the footprint's pad count. The rank under a bound is the group's reference order, and it decides only ties, which F10 names. Without a bound, reference order decides ties too.
- **Does `alone` read the new rank anywhere but the row?** `place_connectors` uses the rank only through `connector_edges`, which sorts the connectors by it, and `alone` skips every part outside the ports. Non-ports get `usize::MAX`.
- **Is the unit test empty?** No: see the mutant below.

**Mutant (one, the guard this stage adds):** the row's call given `rank` back, as on main. The unit test fails on the row order, with the bound (`SM04B, SM10B, SM06B` against `SM10B, SM06B, SM04B`) and, run first, with none. The file was restored and touched, and the test passes.

**Reduction pass (A0b):** the probe's 18 lines became a named function, so the order and its limit are stated once, beside it. Nothing else was found to remove.

## A0c: a bounded attempt judged on its true extent (ruled 2026-12-15T09:30Z)

**F13. The defect A1's second stop found.** On the adopted board, size sample 6 (every reference prefixed `Qxxxxx_`) got an internal `EmitterError` ("Qxxxxx_TP22: a keep-out box outside the outline") from `emit`, where the board should be placed or refused by name.
- **The cause:** the keep-out guard ran before the bound check. Its comment said every box is inside the outline by construction, but that holds only for an attempt that fits the bound.
- **What happened on size 6:** over the bound, the core is not held inside the side connector row's edge (`edges.right`). TP22's box, widened to 14.97 mm by its reference text (the courtyard is 2.05 mm), ended 1.48–3.73 mm east of that edge.
- **The seeds:** 1, 2, 4 and 5 tripped the guard. `layout_of` returns any refusal other than `OutlineUnreachable` at once, so seed 1 ended the loop.
- **Nothing that fits was lost:** every tripping seed was over the bound in width, even on its understated outline (106.85–107.35 mm).
- **Never reached on main:** there, size 6 is refused by name.

**What landed:** `judge_bound` in `pcb.rs`, the bounded branch's one call.
- **The true extent:** the attempt is judged on the outline joined with every keep-out box as it lands. Over the bound is `OutlineUnreachable` at that extent, so a refusal never understates what the board would need, and the reseed loop goes on.
- **The guard stays:** an attempt that fits the bound with a box outside its outline is still an internal error, a construction defect kept loud. It is still labelled `belt-and-suspenders:`, with its comment corrected.
- **The unit test** `a_bounded_attempt_is_judged_on_its_true_extent_before_the_guard`:
  - over the bound only by a box past the east edge: refused at 105.000 × 99.000 mm, over by 5.000 × 0;
  - within the bound with a box outside: `EmitterError`, naming the part;
  - every box inside: the outline's own figure, refused or not.

**F14. Nothing on main moves.**
- **Every example:** emitted, and `check drc` run on each, in the pinned image, by A0b's head (its tree is `007d6b43`'s) and by A0c. All 15 output files are byte-identical, and the emit and drc reports are identical once their output paths are set aside. The two refusals are unchanged.
- **Every bounded refusal figure on main** (a probe, removed): the 68, 69 and 70 mm bounds, size samples 1, 2, 6 and 8, the four turns with and without `keep_off_adc1`, and the forward turn with U2. Main and A0c give the same result and the same figure for each, line for line.
- **The targets that pin those figures:** `outline_tier1` passes 13 of 13, `supply_four_layer_tier1` 9 of 9, and `board_tier2`'s size samples refuse 2, 6 and 8 by name, as before.

**F15. On the adopted board with this stage under it** (A1's WIP specification, not part of this stage):
- **Size 6:** now `OutlineUnreachable` at 106.000 × 104.550 mm, the least-over of the nine seeds (seed 6), as A1's stop predicted. The tripping seeds' true extents are not smaller.
- **69 × 69:** `OutlineUnreachable` at 95.900 × 98.900 mm, the rebase A1's ruling gave the two 68 × 68 tests.

**Adversarial pass (A0c):**
- **Could the true extent move a board that fits?** Only if a box were outside the outline, and that attempt is refused either way: by the bound, or by the guard as before. On a board with every box inside, the extent is the outline, which F14 measures.
- **Could the reseed loop now return a different board?** Only a seed that used to stop the loop at the guard now goes on. That never happens on main (F14), and on size 6 no seed fits.
- **The radio module's box** is judged as it lands (`on_board`), the same box the guard used.

**Mutant (one, the order this stage changes):** the guard moved back before the bound. The unit test fails at its first case, which returns `EmitterError` where `OutlineUnreachable` is wanted. The file was restored and touched, and the test passes.

**Reduction pass (A0c):** the bounded branch's two judgements moved into one function, so the call site is five lines. Nothing else was found to remove.
