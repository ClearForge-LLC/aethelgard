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

## A1: Sentinel-03 adopts its ground split (ruled 2026-12-15T04:55Z, 09:30Z and 23:58Z)

**F16. Headroom: a fragility, cause not traced (backlog).** The adopted board is 98.40 × 99.55 mm inside its 100 × 100 mm bound: 1.60 mm of headroom in width and **0.45 mm in height**. Main's 85.90 × 99.75 mm had 14.10 × 0.25. In its default orientation the board has no growth room: no size sample of it places. Each size below was measured on `e28b5518` with the adopted specification, on all nine seeds, and refused by name:

| size | best outline (mm) | over by (mm) |
|---|---|---|
| 1 | 97.700 × 100.300 | 0.000 × 0.300 |
| 2 | 99.000 × 100.700 | 0.000 × 0.700 |
| 3 | 100.300 × 100.300 | 0.300 × 0.300 |
| 4 | 102.900 × 100.900 | 2.900 × 0.900 |
| 5 | 105.200 × 100.500 | 5.200 × 0.500 |
| 6 | 106.000 × 104.550 (the true extent, A0c) | 6.000 × 4.550 |
| 7 | 110.550 × 101.500 | 10.550 × 1.500 |
| 8 | 112.250 × 107.050 | 12.250 × 7.050 |
| 9 | 115.100 × 108.050 | 15.100 × 8.050 |
| 10 | 116.650 × 108.050 | 16.650 × 8.050 |
| 11 | 120.200 × 106.800 | 20.200 × 6.800 |
| 12 | 124.850 × 109.050 | 24.850 × 9.050 |

- **The same height overrun elsewhere:** the turned IMU's right and left turns (with the sense off ADC1) are refused at 95.750 × 100.300 mm. Removing one part no longer leaves size 1 to sweep (it does not place whole).
- **Why it is not traced here:** the losses are 0.3–0.7 mm, all in height, while the width headroom fell from 14.10 to 1.60 mm. Tracing it was ruled out of A1. A placer work order takes the row.
- **`outline_tier1` keeps sizes 1, 2, 6 and 8** as refused-by-name evidence, at the figures above.
- **The carrier (ruled, Q1):** the size tests' pass branch is carried by **size 2 of the forward turn with the sense off ADC1**.
  - In `outline_tier1` it places at 98.65 × 99.55 mm with every gap and loop rule kept.
  - In `board_tier2` it passes every gate, DRC included, and `extract` passes with no finding.
  - The forward and aft turns of that variant have 2.8 mm of height headroom (98.40 × 97.20 mm). Size 1 of them places, but fails DRC on F17's defect, so it is not coverage.

**F17. A reference over its own silkscreen: a defect on main, for stage A1b (ruled, Q2).**
- **The finding:** size 1 of the fixture puts Q_U4's reference text over Q_U4's own silkscreen polygon at (97.5, 82.05). `check drc` reports a `silk_overlap` warning there, so DRC fails.
- **Already on main:** main's own pre-split fixture at size 1 fails in the same way, at the same coordinates. It was measured on `sentinel-03-unsplit.json`.
- **Why nothing caught it:** `outline_tier1` has called size 1 "placed" since `AET-WO-1315` without running DRC. `board_tier2`'s samples are 2, 6 and 8, so size 1 never ran the tier-2 gates.
- **A1 fixes nothing here.** A1b, after A1 and before A2, root-causes it in the emitter and adds size 1 to `board_tier2`'s samples. It stops with a measured cost if the fix needs a silk-placement redesign, and keeps every shipped board byte-identical.

**F18. Removing the bound turns an emitting specification into a refusal (owner: A9).**
- **What happens:** with `max_outline_um` removed, the adopted specification is placed by the power ground's plan too, at 92.50 × 102.65 mm. J1–J4 sit on a side edge at 90°, and the port row J5–J8 is on the bottom edge at 0°. `emit` then refuses by name with `BuckPourShort`: U10 has 1,477 mm² on F.Cu, under its 1,500 mm², a 23 mm² shortfall.
- **This is correct under INV-06:** it refuses and never substitutes. But removing the bound is the step a user takes first.
- **What changed in `outline_tier1`:** the unbounded half no longer claims "every connector on the bottom edge". It judges `placement` and holds `emit`'s refusal by name with its figure.
- **For A9:** it already reports U10's headroom, and states whether U10's pour margin is the same fragility.

**F19. What adoption moved, classified (rulings at 09:30Z and 23:58Z).** No figure moved to the unsplit board, apart from the tests the 03:14Z stop listed. The renaming tests pass on the adopted board (A0b).
- **`outline_tier1`:**
  - **Side edges:** every connector but the port row is on a side edge; the unbounded half is as in F18.
  - **The two 68 × 68 cases:** now 69 × 69, since the keep-out boxes take 4,102 mm².
  - **The fixture's outline:** 98.40 × 99.55 mm, with placement digest `6a589e04…`.
  - **The turned IMU:** right and left refused, as in F16.
  - **The removal sweep:** without size 1, 5 × 28 + 29 removals place and none stops fitting.
  - **The size samples:** as in F16.
  - **The forward turn's ladder:** rung 6, EXT_SCL at 70,092 fF, pour step 1. Rungs 0–3 leave a net unrouted, as on the fixture since the split ((1), F9).
- **`via_ring_tier1`:**
  - **The ladder's nearest net:** EXT_SCL at 70,368 fF, with the rung, cost and step unchanged.
  - **The new test** `sentinel_03_s_ports_ground_on_the_power_ground_and_only_its_tie_joins_it` (R5 (1), `spike/4413/survey-ground.md` L282):
    - J5–J7's pin 6 and J8's pin 4 are on `GND_PWR`, with their MP pads, and none is on `GND`;
    - R70 is the only part on both nets;
    - U31 has no pad on `GND_PWR`.
- **`ci/expect/sentinel-03.json`, hand-edited:**
  - extract passes: `VDD_3V3` 70,400 µV, `VDD_3V3_RF` 88,089 µV, each with its ground split at R70, and no finding;
  - `verify` passes with no failing gate;
  - `verify --fab-out` is still refused by readiness (U30, unsensed U30 and U31);
  - the planted binding gives two `monitor_untapped`.

**F20. `ci/test-s03-expect.sh` assumed the file states a finding.** A0's checker test planted its finding-drift cases by editing `findings[0]` of the committed file. The adopted file states none, so two cases crashed while planting and passed nothing ("exit 0, want 1"), and a third passed for the wrong reason.
- **The fix:** the drift cases (a message moved, a finding gone) now run on a planted expectation that states one finding, with a baseline case that must pass. The committed file gets "a finding the file does not state fails", and "edited away from the run" now adds a finding the run lacks.
- **A plant that fails now fails the script.**
- **Measured:** 14 of 14 pass on A1's file and on main's, and each failing case fails on the checker's own assertion.

**F21. The HSE census counts the unsplit copy.** `hse_eda_tier1`'s `no_committed_specification_without_a_crystal_draws_one` counts the committed specifications that declare a crystal. `fixtures/sentinel-03-unsplit.json` is S03 before its split and keeps the crystal, so the count goes from 5 to 6. The comment and message name it. The pre-push caught it. The other tests that walk `examples/` and `fixtures/` pass on A1: `silicon_rules`, `ardupilot_clock_tier1`, `boot_tier1`, `hwdef_tier1`, `board_names`, `ledger_tier1`, `versions` and `silicon_words`.

**F22. Three IR tests read Sentinel-03 as the board without the split, the neck or the cap.** They were missing from the 03:14Z stop's inventory, which listed the CLI's targets. The pre-push on `a359a5da` caught the first (it stops at the first failing target), and a sweep of every other crate with `--no-fail-fast` found the rest:
- **`fanout_4415a`, the absent cap:** it now removes `VDD_3V3`'s cap first, and asserts that the adopted board declares it (1,500 µm).
- **`ground_split_4415e`, 7 of its 11 tests:** they plant the split on Sentinel-03 themselves, so they now read the board before it, through `sentinel_03_unsplit()` in `tests/common/power_table.rs`. That is the CLI's `sentinel-03-unsplit.json`, main `e28b5518`'s example byte for byte, as the first stop ruled for the CLI's tests.
- **`neck_4415c`, the absent neck:** it reads the same board.
- **Measured:** all 96 test targets outside `aethelgard-cli` pass, and `cargo fmt` is clean.

**F23. The twin read the ground split's pins as consumers of `VDD_5V` (ruled 2026-12-16T08:45Z: a twin defect A1 exposes).** #492's CI (run 49748551496, tools-shard 13) failed `twin_tier2`'s `battery_sag::sentinel_03_s_campaign_meets_every_expectation_replays_and_repeats`. `vdd5v-out-of-band`'s condition added "`GND_PWR` on J6 is not rendered", and the same for J7 and J8.
- **Root cause:** the twin builds a rail's consumer list in `aethelgard_ir::power::rail_consumers`, which `campaign::rendered` turns into that text. It skipped `GND` by name and listed every other net on a connector carrying the rail as an unrendered consumer. J6–J8's ground pins moved to the power ground at A1, so they became "consumers".
- **The fix:** `rail_consumers` now also skips the declared split's net, read from the specification through `ground_split::net` (`power.ground_split`), never matched by name. It is a net classification only. The code is in `aethelgard-ir`, where the twin's list is built. `verify.rs`, its one other caller, reads no `other_nets`. The expected string is main's, unedited.
- **Boundary assertions:**
  - `ground_split_4415e`'s `the_split_s_net_is_no_consumer_of_a_rail` (tier 1): on the adopted board, J6–J8 are the connectors carrying both `VDD_5V` and the split's net, and `VDD_5V`'s `other_nets` is empty.
  - The S03 twin test (tier 2): no run's condition names `` `GND_PWR` ``. It is checked before the exact `VDD_5V` string, so a regression fails here first.
- **Mutant (the fix reverted):** the tier-1 test fails (11 of 12), and the twin test fails on the new assertion at L5173 with exactly CI's text (163 s).
- **Measured with the fix:** `twin_tier2` 97 of 97 (618 s), `campaign_tier2` 12 of 12, `battery_sag_tier1` 3 of 3, `ground_split_4415e` 12 of 12. No other twin or campaign expectation moved.
- **Why the pre-push did not catch it:** `twin_tier2` is tier 2 (`#![cfg(feature = "with-tools")]`), not a `ci/tools-only.tsv` row. The pre-push runs each touched package's tools-only rows (tier 1) in the image, and `gates.sh` on the host. Without the feature, the host compiles `twin_tier2` to 0 tests (the pre-push log shows `running 0 tests`). The image only builds it under clippy. No tier-2 target runs in the pre-push, by its design. Tier 2 is the CI tools shards' job.
- **The PR body's claim was wrong:** it said the "campaign's and twin's S03 tests" pass. That rested on `m/a1m-tests` (2026-12-15, A1's WIP on `007d6b43`), which filtered `twin_tier2 -- the_power_fixture_s_campaign`. That is sentinel-02-power's campaign, not Sentinel-03's. `campaign_tier2 -- a_battery_sag_s_deck` was Sentinel-03's only test in that target, and it passed. `twin_tier2`'s only Sentinel-03 test, this one, did not run on A1 until CI ran it. My filter was chosen by name and not checked against the board each test reads.

**Adversarial pass (A1):**
- **Does anything but S03 move?** The every-board hash list (main `e28b5518` against A1) shows the 12 output files of the other four boards byte-identical. The emit and drc reports differ only for Sentinel-03, and the two refusals are unchanged.
  - Sentinel-03 moves to the adopted board: `.kicad_pcb` `b650df4d…`, `.kicad_sch` `c663cc73…`, `.bom.csv` `3f3bcd9a…`. Its drc passes, and the re-emit on `e28b5518` gave the same bytes as on `007d6b43`.
- **Is the expectation file a re-blessing?** Its verdicts follow the specification's own drop limits and tie, checked independently by `via_ring_tier1`. Main's file fails both CI checks against the adopted board: verify `(0, 'pass')`, and bound `['monitor_untapped', 'monitor_untapped']`.
- **Did a pass branch go hollow?** No: the size tests carry the forward turn's size 2 (F16). The IMU-turn test still emits and judges two turns, and the removal sweep sweeps five variants.
- **Is the carrier a weaker board than the fixture?** It is the fixture with U5 turned and the sense off ADC1, `outline_tier1`'s own variant since `AET-WO-4400d` and `4410`. It passes every gate the fixture passes, DRC included (Q1).

**Mutants (one per guard A1 adds):**
- **The port-pad test** (`via_ring_tier1`). Every attempt to make the pads wrong is refused before the test's own assertions:
  - J8's pin 4 back on `GND`: `emit` refuses with `GroundSplitTieOverRated`, 2,613 mA through R70.
  - The mounting pin always on `GND`: `emit` refuses with `OutlineUnreachable`, over by 1.7 mm in height.
  - One pad's net rewritten in the emitted board, J8's MP to `GND` or U31's pad 3 to `GND_PWR`: the board reader refuses it as `NetLabelsDisagree`.
  - Each turns the test red, but upstream. So the assertions were run on a board that truly lacks the split (main's pre-split specification, with the net taken as `GND_PWR`), and they fail at J5 (`[]` against `["6", "MP", "MP"]`).
- **The expectation file:** main's file against the adopted board fails `ci/s03-expect.py`'s verify and bound modes. The edited file passes all three modes: verify in 1,070 s, fab-out refused, bound in 1,069 s.
- **The carrier:** size 3 in place of size 2 fails the size test, refused at 101.250 × 100.400 mm.
- **After each mutant:** the file was restored and touched.

**Reduction pass (A1):**
- **The repoints:** the tests moved to the unsplit board share one fixture and one `common::supply::unsplit()`, with no copies.
- **The kept duplicate:** `board_tier2` builds the carrier with a nine-line copy of `outline_tier1`'s `turned`. Moving it to `common` would touch six call sites for nine lines, so it was kept.
- Nothing else was found to remove.

## A1b: a reference over its own silkscreen (ruled 2026-12-16T10:50Z, Q2)

**F24. F17's root cause: the emitter wrote the library's reference where the name's descenders reach the part's own pin-1 mark.** Measured in the image with KiCad 10.0.7's pcbnew, on size 1 of the forward turn (with the sense off ADC1), the aft turn and the unsplit fixture at `36f9de0b`:
- **The part.** `Q_U4` is the TMP117, `Package_SON:WSON-6-1EP_2x2mm_P0.65mm_EP1x1.6mm`, at (97.5, 84), rotation 0. Size 1's renaming reorders the references, so this U4 is not the flash. The library puts the Reference at (0, −1.95) in 1 mm text with a 0.15 mm stroke. The pin-1 triangle on F.SilkS spans local x −1.19 to −0.79 and y −1.370 to −1.060, stroke included.
- **The touch.** Capital letters' feet reach y −1.420, 0.05 mm clear of the triangle. `Q`'s tail and `_` reach 0.095 mm lower (−1.325), into the triangle wherever they sit over its x span. KiCad measures `Q_U4`, `QxU4`, `A_U4`, `Q_C1` and `Q_TP1` as touching (0.000), and `QU4`, `Qx_U4`, `U4` and `REF**` as clear (0.051, 0.051, 0.162 and 0.051 mm). The board's silkscreen clearance is 0, so `check drc` reports a `silk_overlap`.
- **Why the emitter did not see it.** The emitter only judges a reference against *other* parts' boxes (the keep-out box). It never judged a reference against its own footprint's silkscreen: the library's position is right for `REF**` and fails only for names with descenders.
- **The cause is the emitter's.** The library, the placer and the board are as they should be. Q_U4 does not move, and no part is special-cased.

**The fix (`aethelgard-eda`, `pcb.rs`).**
- `descends_onto_own_silk` judges the band from the cap foot (0.530·h below the text centre) down to the deepest glyph's descent, at the emitter's `text_box` width, against the footprint's own F.SilkS lines, rectangles, polygons, arcs and circles. It judges the band on both sides of the centre, because KiCad flips upright text.
- The descents per glyph, measured with pcbnew as a fraction of the font height, are: `Q _` 0.095; `, ; $ @` 0.143; `# \` 0.19; `/` 0.238; `[ ] | g j p q y` 0.333; `( ) { }` 0.381.
- When the band touches, the writer puts that Reference on F.Fab, as `reference_on_fab` already does for anchored parts. This happens after placement, so the keep-out box and the positions are unchanged.
- **Sizing against pcbnew:**
  - On the committed examples (Sentinel-03's `Q1` included) the rule fires on none.
  - On the size-1 boards it fires on exactly `Q_U4`, the one reference KiCad finds touching.
- **Unit test:** `a_reference_that_descends_onto_its_own_silk_is_found`.

**For the architect's ruling: the fix removes the designator from the silkscreen; it does not reposition it.**
- **The precedent:** the Reference goes on F.Fab, as `reference_on_fab` already does for anchored parts. `Q_U4` then has no silkscreen designator.
- **Why not reposition:** moving the text after placement would not be judged against neighbours. Moving it before placement changes the keep-out box. Either needs a model of where a reference may go, the silk-placement redesign the 10:50Z note lists as a stop.
- **The wide rule's cost:** it also takes `Qx_U3` and `Qx_U5` off the silkscreen on size 2 of the forward turn, though KiCad finds both clear (limits, below).
- **What is unaffected:** no committed example.

**The carrier (ruled: the forward turn if size 1 places there).** Size 1 of the forward turn with the sense off ADC1 places, at 97.20 × 99.65 mm. At `36f9de0b` it failed `check drc` on F17's `silk_overlap` alone, so it is the carrier, and main's unsplit fixture is not needed.
- `board_tier2`'s `each_size_sample_passes_every_gate_or_is_refused_by_name` now samples `1-forward` first.
- With the fix, 1-forward passes every gate, DRC included, and `extract` passes with 10.3 pF of least slack. Size 2-forward still passes, at 98.65 × 99.55 mm with 7.9 pF of slack. Sizes 2, 6 and 8 are still refused as `OutlineUnreachable`.

**The boundary assertion.** `bounded_gates` names any `silk_overlap` whose two items are one part's reference field and that part's own silkscreen (`over_its_own_silk`). It does this before the DRC verdict, so a regression reads as this defect and not as a bare `drc` failure.

**Hash list (the A0b rule), `36f9de0b` against A1b:**
- Every committed example's 15 output files are byte-identical, and so are the emit and `check drc` reports.
- Every example's `check drc` passes, Sentinel-03 included. `invalid-zero-domain` and `sentinel-02-bench-hse8` are refused, as on main.

**The disk rule (housekeeping).** A1's build output on /scratch/forge was pruned, in my own directories only: every file over 1 MiB that is not text evidence.
- **Removed:**
  - the four copies of the `aethelgard` binary under `m/a0b-*/`;
  - `target/{debug,img,prepush}`.
- **Freed:** 52,845 MiB (about 51.6 GiB), measured as `df`'s used space on /scratch before and after.
- **A cost of it:** removing `target/img` also removed the image's `aethelgard-bridge`. My first tier-2 run built only the CLI, so 3 `board_tier2` tests and 5 `attribute_seeded` tests were refused with `BridgeUnavailable`. That came from the environment, not the change. They were rerun after `cargo build --manifest-path bridge/Cargo.toml`, as `ci.yml` does (below).
- **Kept:** the cargo home and the text logs.

**Limits (backlog, not fixed here):**
- **False positives.** The rule is wider than KiCad in x, because it treats every glyph as `m`-wide.
  - On size 2 of the forward turn it moves `Qx_U3` and `Qx_U5` to F.Fab, though KiCad finds both clear.
  - `QU4` is judged touching, though KiCad clears it by 0.051 mm.
  - The cost is a reference missing from the silkscreen on parts that did not need it. No committed example is affected.
- **Not judged.** The rule does not judge tall glyphs' tops or text crossing silkscreen at cap height. The descent table was measured at 1 mm/0.15 mm and is scaled by height.
- **The keep-out model.** The keep-out box's half-height (h/2 + stroke, 0.65 mm here) covers `Q` and `_`. It under-covers the deep descenders and the tall glyphs' tops (0.668 mm). That is a latent gap in the keep model between parts. It is unchanged here.

**Measured with the fix (tier 2, in the image).** The pre-push runs no tier 2 (F23). So every tier-2 target ran, found by grepping `cfg(feature = "with-tools")` over `crates/*/tests`, not chosen by name. There are 13, all in `aethelgard-cli`:
- `board_tier2`: 30 of 30. The size test alone took 1,281 s. The three bridge tests were rerun after the bridge was rebuilt.
- `attribute_seeded`: 11 of 11, on the rerun.
- `adversarial_1301_tools`: 6 of 6.
- `models_tier2`: 15 of 15.
- `with_tools`: 34 of 34.
- **The other eight**, on the READY commit:
  - `twin_tier2` 97 of 97;
  - `campaign_tier2` 12 of 12;
  - `doctor_tier1` 17 of 17;
  - `against_fab_tier2` 4 of 4;
  - `four_layer_fab_tier2`, `verify_2k2_tier2`, `verify_47k_tier2` and `adversarial_1302_tools`, 2 of 2 each.
- `aethelgard-eda`'s lib tests: 278 of 278.

**Adversarial pass (A1b):**
- **Does any committed board move?** No. The 15 files and the reports are byte-identical, and the rule fires on no committed example.
- **Does moving a reference to F.Fab break a reader?** No.
  - The board readers (`strict`, `parity`, `extract`) find the Reference by field name on any layer.
  - `reference_on_fab` already writes anchored parts' references on F.Fab in committed boards.
  - On size 1 and size 2 of the forward turn, the boards with moved references pass every gate and `extract`.
- **Is the judgment right for a turned part?** It is made in the footprint's own frame, where the text and its silkscreen turn together. KiCad's upright flip turns the text 180°, so both sides of the centre are judged.
- **Back-side parts:** none. The writer places no footprint on B.Cu, so only F.SilkS is judged.
- **Justified text:** the rule takes the text as centred, as the keep model does. Neither reads `justify`. The vendored WSON's Reference is centred. A library footprint with a justified Reference would be misjudged by both, so this is a backlog item, not new here.
- **Could the assertion pass hollow?** It is a filter on the DRC findings, so it is empty when DRC is clean. Mutant 1 shows it names exactly F17's finding when the fix is off. It reads KiCad's own text, "Reference field of X" and "… of X on F.Silkscreen", so it does not rely on the emitter's model.

**Mutants (one per guard A1b adds):**
- **The writer's move** (`let fab = …? && false`): `board_tier2`'s size test fails on 1-forward at the new assertion. It names `silk_overlap` "Reference field of Q_U4" at (97.5, 82.05) against "Polygon of Q_U4 on F.Silkscreen" (134 s).
- **The descent table** (the row for `Q` and `_` set to 0): `a_reference_that_descends_onto_its_own_silk_is_found` fails at `Q_U4` (left false, right true).
- **After each mutant:** the file was restored and touched, and the test passed again.

**Reduction pass (A1b):**
- **Shared code:** `reference_on_fab` and the new move share one `on_fab`, with no second layer rewrite.
- **Cut:** the unit test's `U3` case repeated `U4`'s (no descender, false), so it was removed.
- **Kept out of the repo:** the probe test and the pcbnew oracle scripts stay on /scratch.
- Nothing else was found to remove.
