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

## A2: each bound monitor beside its part (deferred, ruled 2026-12-16T18:20Z, Q1 (b))

**F25. A2 is parked, not merged.** It stopped on its own gate: the planted board failed `check drc` with U32 anchored. A2 was deferred behind A4, because `tap.rs` credits a tap at any length (`monitor_tap_tier1`'s 83 mm Kelvin tap). So placement decides only what the router needs, and A4 measures that. The WIP is kept at `/scratch/forge/aet-4423-cache/m/a2-wip.patch` (+123/−24 source lines, no tests). Its local branch was never pushed and is deleted.
- **What it did:** `schematic_power::bind_monitors`, after every part is drawn, anchored each bound monitor's `VDD` pin to its part's supply pin, read from `supervisor::bindings`. The bypass stayed anchored to the monitor.
- **No unbound board moved:** every committed example's 15 files were byte-identical against `a0a88872`, and `check drc` passed on each.

**The planted board, measured** (`ci/plant-s03-bound.py` on `a0a88872`, hashes from the CLI's refusal, as CI does):

| | base | WIP, first cut | WIP with the reserve fixes (2 variants, identical) |
|---|---|---|---|
| emit | 0, seed 0 | `BuckPourShort`, U10 B.Cu 1,499 / 1,500 | 0, seed 1 (seed 0 missed the bound) |
| outline (mm) | 95.90 × 98.90 | — | 95.75 × 97.25 |
| U10 pour F / B / In1 (mm²) | 1,549 / 1,689 / 1,853 | ≤ 1,499 on B | 1,547 / 1,510 / 1,790 |
| check drc | pass | — | fail, 3 loop rules |

**The three loop rules that failed:**
- **U32 to U30.1:** 7.546 mm, against the 2.0 mm the WIP chose for the tap (an engine choice, set from no measurement).
- **U33 to U31.14:** 4.500 mm, against the same 2.0 mm.
- **C95, U32's bypass, to U32.3:** 3.563 mm, over its existing 2.0 mm `MONITOR_BYPASS_RULE`, which base meets: a regression of a cited rule. U32 turned 90° to face U30.1 from the crowded corner, and C95 had no room by U32.3. C96, U33's bypass, passed.

**F26. The placer assumes one level of anchoring, in five places (harmless today: no board chains anchors).** A monitor anchored to a part, with its bypass anchored to the monitor, is the first chain. Each of these read only the first level, and the WIP made each follow the chain:
- the anchor grouping;
- `radio_group`;
- compaction's held set;
- `reserve`: an anchored IC took its own reserve (its bypass's long side plus 1 mm) against the IC it was anchored to, and the device counted the monitor in its own reserve. This is what spread the first cut into `BuckPourShort`.
- `radio_band_at`, and the radio sort key with it.

**F27. U10's B.Cu margin, with A2's WIP: 10 mm².** With the reserve fixes, U10's B.Cu pour was 1,510 mm² against the 1,500 needed. That is the same fragility as F18's unbounded refusal (F.Cu 1,477 / 1,500). Any stage that moves parts near U10 can tip it into `BuckPourShort`.

**A2 is not moot (corrected 2026-12-16T19:25Z).** A2 cannot help the rail tap at U30.1 (F29): the blocker there is the pad's one entry face, not U32's distance. But A4b's ground branch is 69 mm on F.Cu, and A3's keep-out would have to follow it on both outer layers. A shorter ground branch is what A2 could give A3's keep-out and U10's pour. A2 is decided after A3 measures what the keep-out costs along the branch (ruled 2026-12-16T20:25Z).

## A4b: the ground tap branch in the router (ruled 2026-12-16T18:20Z and 20:25Z)

**F28. What the router does.** STOP.md's split runs in reverse (ruled): the ground side lands first, and the rail side waits for A4a.
- **The rule's source.** `Stack::senses` holds each bound monitor's ground side, taken from `supervisor::bindings`: the monitor's `GND` pin, its bypass and the part's ground pins. It is empty with no `monitor_bound`.
- **The rail side is not a branch yet.** It is a stage scope, not a switch. `Stack::senses` yields no rail side, so the rail is laid as today and `tap.rs` still refuses it by name. `a_bound_monitor_s_ground_side_is_a_sense_and_its_rail_side_is_not_yet` pins this and names A4a.
- **How a net with a sense is laid:**
  - First the rest of the net, fenced off the monitor's pin and the bypass's pad.
  - Then the branch, a tree of those two pads and the first of the part's ground pads on the net, fenced off every other piece of the net's copper.
  - The two meet only inside the part's pad.
- **The fence.** It is a per-net node mask, read by `hard_open`, `via_open` and `hard_via_open`, beside `yard` and `junction`. A track or via is fenced where it would come within `EPS_NM` of the fenced copper.
- **No vias on a filled net.** A branch of a filled net lays no via, because a `GND` via meets the In1 plane, and `tap.rs` counts that as a join.
- **What is unchanged:** `tap.rs`, the placer and the pours.

**On the planted board** (`ci/plant-s03-bound.py` on this branch, hashes from the CLI's refusal), run as `bench-package-s03-bound` runs it:
- **`verify --fab-out package` (1,067 s on the final source):**
  - It exits 1 with exactly `monitor_untapped` × 2, for U30 and U31.B.
  - Every other gate passes, and nothing is written.
  - `ci/s03-expect.py … bound` exits 0.
  - Both ground sides stay refused, because of `GND`'s fills on F.Cu, B.Cu and In1.Cu. They are credited only after A3 and A5.
- **`emit` (56 s; the same planted board took 59 s on base), then `check drc`:** DRC passes. The outline is 95.90 × 98.90 mm, the same as base.
- **The branch:** U32.1 to C95.2 to U30.9, 69.25 mm on F.Cu, with no via of its own. U33's branch ends at U31.7, the translator row's one `GND` pin.
- **With the zones cleared,** `tap::judge` credits the ground side at U30.9 and at U31.7. That was measured with a probe on the board that the committed rule now emits byte-identically (sha `2177274d…`). So A3 and A5 alone should complete the ground side.
- **U10's pour on F.Cu / B.Cu / In1.Cu:** 1,532 / 1,707 / 1,848 mm², against 1,549 / 1,689 / 1,853 on base and the 1,500 needed. **F.Cu's margin is 32 mm², the fragility F18 names.** The branch alone takes 17 mm² of it. Nothing was tuned to widen it (ruled).
- **The one failed lay in 229** (19:25Z addendum) cannot be observed without the deleted probe. The emit as a whole passes.

**F29. The rail side at U30.1: a single 0.9 mm entry face (for A4a).**
- **The pad:** U30.1 is 1.5 × 0.9 mm and SMD, with no via in the pad. The board edge is 0.65 mm above it (outline y 32.2, pad top 32.85). Pad 2 is 0.6 mm below, and the pad's inner end lies inside the module's pad field. So the pad's only F.Cu entry is its 0.9 mm outer face.
- **Why both orders fail:** `SUPPLY_RF` lays 1 mm, so one rail track covers that face.
  - Branch first: the rest is refused, "cannot reach C91 pad 1".
  - Rest first: the branch is refused, "cannot reach U30 pad 1".
- **On the bare board** the branch draws: 80.1 mm on F.Cu, with no via.
- **Placement is not the blocker** (so A2 cannot help the rail).
- **Ruled in principle for A4a:** a sense branch narrower than its net's class.
  - By `EDGE_NM`, a 0.2 mm track may centre from y 32.81, beside the pad's top edge, while the 1 mm rail enters lower on the same face. This is not yet routed.
  - A4a measures it first. If it does not enter, the tap at U30.1 is ruled infeasible as placed.

**F30. U33's rail side cannot be a branch while U31.14's only terminal is the `SUPPLY_RF` neck's escape end. That is A7's problem.**
- **Why:** U31.14 is a necked pin, and a necked pin is escaped. An escaped pad is joined at its escape's end, off the pad. The rest of the rail must share that end, so no branch can join it only inside the pad.
- **What A4b does:** A4b lays no rail side at all, so this is not reached here.
- **What was cut:** the guard the stop's WIP had for it (an escaped pad is never a branch's end) was removed in the reduction pass. No ground candidate on any board is escaped, so A4a or A7 should bring it back with a test.

**F31. `Stack::of`'s new refusal is unreachable past `validate`.** `Stack::senses` calls `supervisor::bindings` and maps its error to a fixed message. `validate` runs the same `bindings(spec)?` (`supervisor::check` → `check_rail_monitors`, `supervisor.rs` L1122). Each caller of `Stack::of` validates first:
- `emit` solves, which validates (`solve_admitting` → `validate_admitting`).
- `extract` solves at its start (`solve_spec`), before `Stack::of` (L345) and before its own typed refusal for a `bindings` error (L649).
- `verify --fab-out` exports (`fab::derive`, L174) after verify's gates have solved.

This was traced in the source, not run.

**F32. A bound monitor whose branch cannot be drawn now refuses the emit, by name.** Before A4b such a board emitted, and `extract` refused the tap. Now `route_net` returns `Unroutable` naming the pad, as for any unreachable pad. That is a refusal, never a substitute (INV-06). It is the outcome the stop measured for U30.1's rail side, and the reason A4b lays no rail side.

**Hash list (the A0b rule), `a0a88872` against A4b's final source:**
- Every committed example's 15 output files are byte-identical. The emit and `check drc` reports are identical too, once the output directory in them is normalised.
- `check drc` passes on every example, Sentinel-03 included. `invalid-zero-domain` and `sentinel-02-bench-hse8` are refused, as on main.
- No committed example sets `monitor_bound`, so `Stack::senses` is empty on each and the router lays each net as before.
- The planted board's sha (`2177274d…`) is the same before and after the reduction pass.

**Tests:**
- **`monitor_tap_tier1`:**
  - `a_bound_monitor_s_ground_side_is_a_sense_and_its_rail_side_is_not_yet`.
  - `the_router_lays_a_ground_sense_that_joins_the_net_only_at_the_part_s_pad` routes a spaced copy of the synthetic board. `board()`'s pad fields overlap, which the router's field rule closes to F.Cu. The test checks `route::check`, `route::connectivity` and `tap::judge` on the routed board:
    - the ground side is credited at U30.9;
    - without the sense, it is refused;
    - with U30.9 on another net, the branch ends in U30.19.
- **`route.rs`:**
  - `a_fence_holds_a_branch_eps_clear_of_the_copper_it_fences`: the boundary of "joins only at the device's pad". It shows a node open at exactly `EPS_NM` clear and fenced one nanometre nearer, for tracks and vias.
  - `a_fence_closes_its_nodes_to_its_own_net_alone`.
  - `the_rest_of_a_net_routes_fenced_off_its_branch_s_own_pads`.
  - `a_branch_with_no_via_does_not_cross_to_b_cu`.

**Mutants (one per guard A4b adds; an unmutated control passes first).** All 14 fail `monitor_tap_tier1` or the four `route.rs` tests, by a failing test, not a compile error:
- the fence ignored, and each of `hard_open`, `via_open` and `hard_via_open` unfenced;
- vias allowed on a filled net's branch;
- the branch's own pads routed with the rest;
- the rest unfenced from the branch's pads, and the branch unfenced from the rest;
- the fence's edge at `<=`;
- `EPS_NM` dropped from the track reach, and from the via reach;
- the branch's end taken on any net;
- no branches laid;
- the rail side taken as the sense.

The first run left five survivors: the three via guards, the rest's fence, and the escape guard. The three unit tests above were added for the first four, and the escape guard was cut (F30).

**Tier 2, in the image.** The targets were selected by grepping the `cfg(feature = "with-tools")` test files for `emit`, `generate`, `verify`, `fab-out` and `route::route` (F23). That finds 10 targets that reach the router; `models_tier2`, `twin_tier2` and `campaign_tier2` do not. All 10 ran with the bridge built:

| target | passed |
|---|---|
| `board_tier2` | 30/30 (3,058 s) |
| `attribute_seeded` | 11/11 |
| `with_tools` | 34/34 |
| `doctor_tier1` | 17/17 |
| `adversarial_1301_tools` | 6/6 |
| `against_fab_tier2` | 4/4 |
| `adversarial_1302_tools` | 2/2 |
| `four_layer_fab_tier2` | 2/2 |
| `verify_2k2_tier2` | 2/2 |
| `verify_47k_tier2` | 2/2 |
| `aethelgard-eda` lib | 279/279 |

These ran before the escape guard's cut and the reduction pass. Neither changed an unbound board: the 15 files and the reports are identical after both, and so is the planted board. The `aethelgard-eda` lib count predates the three router tests added for the mutants; the pre-push runs them.

**Adversarial pass (A4b):**
- **Rip-ups.** A branch that is blocked mid-lay returns `Stuck::By`. The loop unlays the whole net, the partial branch included, and lays it again, rest first.
- **Two monitors on one net.** U30's and U31.B's ground sides are both on `GND`. The rest is fenced off all four of their pads. Each branch is fenced off every other piece of `GND`, the other branch included. On the planted board both are laid and DRC passes.
- **Dangling-end pruning** keeps a branch, because both its ends lie in pads.
- **Cost.** Each fence is three grid-sized masks, built once for the rest and once per branch, on each lay and rip-up. No cost was measurable: the planted emit took 56 s, against 59 s on base. An unbound board builds none.
- **An escaped end pad** is not guarded (F30). Traced in the source, not run:
  - The rest joins such a pad at its escape's end (`terminals`).
  - The branch's fence then covers that end, so the branch has no terminal there.
  - The emit is refused by name (F32), which is a refusal, never a false credit.

**Reduction pass (diff, by a fresh subagent):** −6 net (the code diff went from +436/−9 to +446/−25) · 1 duplicate removed · 1 dead path removed · 0 protected kept · 1 finding below.
- **Duplicate removed:** the sense loop's pad lookup was a copy of the fan-out's. Both now share one `pad` closure in `route_run`.
- **Dead path removed:** `copper`'s edge and via filters were only ever passed constants, so they are now one `laid` flag. The escape guard is cut separately (F30).
- **Finding (out of scope):** `copper` and `zone_core` each build a track's and a via's `Shape` from a grid edge. One helper could serve both, but `zone_core` is outside this diff.
- **Mutants after the pass:** all 14 still fail, the control passes, and the hash list and the planted board are unchanged.

**The disk rule.** Nothing was pruned:
- `target/img` (7.6 GiB) and `target/prepush` (28 GiB) are read by the pre-push and the image runs.
- The only file over 1 MiB in the stopped A4 runs is a 56 MB probe log, which is text evidence of the stop.
- /scratch is 10 % used.

## A3: a sense branch kept clear of its own net and of the fill (ruled 2026-12-17T02:05Z, 02:55Z, 04:30Z and 05:55Z)

**F33. The defect A3 fixes: a fenced branch stood 15–40 µm from its own net.** A4b's fence kept a branch only `EPS_NM` (10 µm) off the rest of its net. That is a gap etch can close, and a close would join the sense point upstream of the part's pad, so a tap credit would be false. Measured as the smallest gap from branch copper to the rest of `GND`'s copper (tracks, vias and pads; fill not counted):

| board | U30 branch | U31.B branch |
|---|---|---|
| merged A4b (`2177274d`) | 0.165 mm, to the `GND` via at (115.25, 61.625) | **0.040 mm**, to the `GND` via at (76.875, 93.125) |
| with the margin | 0.290 mm | 0.290 mm |

It was moot only while `GND`'s fill reached the branch, and A3 is the stage that cuts that fill back. So:
- **The fence** (`route.rs` `fence_of`) now keeps the board's `clearance_um` to its own net, as to another net, for tracks and vias.
- **`tap.rs` refuses by name (INV-06)** a side whose piece comes nearer the net's other copper than the clearance. The refusal names the copper and the gap, for example "comes 0.200 mm from the net's other copper (the track (21.000, 4.399)-(22.000, 4.399) mm on F.Cu, within the board's 0.200 mm clearance)".
- **One exemption, at P.** Copper that meets P, and comes that near only within P's box grown by the clearance, is not refused, because an etch that joins it there joins it at P. Without the exemption, every trace entering P beside the sense trace is refused: the supply trace and the sense trace meet at U30.1's corner, outside its 0.6 mm sure copper, and seven `monitor_tap_tier1` cases failed. With it they pass, and the boundary is pinned: a track exactly the clearance away is credited, one nanometre nearer is refused.
- **Both branches still lay** with the margin, by the same routes but for a one-column shift: U30's 68.5 mm and U31.B's 10.75 mm, F.Cu only, no via. The margin moves eight other nets (`/CRSF_RX`, `/U31_B1Y`, `/U31_B4`, `/U33_RESET`, `/WIFI_RX`, `/WIFI_TX`, `GND`, `VBAT`).

**F34. What A3 builds.** `route/sense.rs` (new) reads each sense branch back from the board: the copper of its net reached from the monitor's pin and the bypass's pad, through track ends outside any other pad and through vias.
- **The keep-out:** a KiCad rule area forbidding copper pour and nothing else, named `sense U32.1` for its monitor pin. It covers the branch's tracks, vias and its two own pads, grown by `clearance_um`, and stops the same clearance short of the part's pad, so the fill always reaches the pad where the tap is. It stands only on the layers the branch has copper on; a via adds both.
- **The writer** (`pcb.rs`) writes it; **the reader** (`route/read.rs`) accepts that exact form only and holds the board's keep-outs, names and shapes, to the ones the branches derive. One moved, missing, doubled, misnamed, widened or unnamed is refused by name, as is one on a board with no sense branch.
- **The pour estimate** (`pour.rs`) counts it as no copper.
- **A seeding fix found while testing:** a branch now seeds only from track ends in an own pad on the track's layer. Before, a B.Cu track ending under an F.Cu-only pad would have joined the branch and drawn a B.Cu keep-out.

**F35. The fill given up for an honest tap: 10 islands, 131.121 mm² of `GND` F.Cu (ruled 2026-12-17T04:30Z (b), narrowed).** KiCad blocks fill at the keep-out as it would at another net's track, and fill that reached its pads only across the branch's path is now an island, which KiCad removes. Islands KiCad drops (removal always against never), from `ci/expect/s03-bound-fill.tsv`:

| board | islands | mm² |
|---|---|---|
| base (`2177274d`, the engine at `0f43995c`) | 93 | 308.520 |
| margin alone (a probe, `829372e7`) | 93 (2 new, 2 gone) | 310.508 |
| A3 | 103 (12 new, 2 gone) | 441.629 |

The keep-outs alone add 10 (A3 against the margin), all `GND` F.Cu beside the two branches; the largest is 95.167 mm² at (112.0, 63.4), west of U30's. The margin's own two (3.205 mm² F.Cu and 1.176 mm² B.Cu near U33; 0.72 and 1.673 mm² gone) are accepted under the same conditions (04:30Z (4)).

They are accepted because all four of the ruled conditions hold, and a CI gate holds them:
1. `check drc` with zones refilled passes: no unconnected item, so each sense pin is joined through its branch.
2. Every fill zone removes islands: 7 on the board, each `(island_removal_mode 0)` as written and as KiCad loads it. My 04:25Z note said 15; the other 8 are footprint rule areas.
3. Every pad the base's fill touched is still touched, except exactly the sense pins the board names (ruled 05:55Z (i), derived): U32.1 and U33.1 on `GND` F.Cu. The other 57 are unchanged and none is gained. The names come from the board's keep-outs, which the reader holds to `route::sense::areas`; no list of pins is written anywhere in the gate.
4. Every pour piece the engine gates, as KiCad fills it, is far above its need (below).

**The gate.** `bench-package-s03-bound` gains a step. In one run on the planted board it emits, runs `check drc`, runs `extract`, measures KiCad's fill (`ci/s03-fill.py measure`, pcbnew in the image) and judges it against `ci/expect/s03-bound-fill.tsv` (`ci/s03-fill.py judge`). The file holds the measured rows of three boards: `base` and `margin` are historical and gate only through `base`; `a3` is this board, and the run must reproduce its modes, sense names, pad contacts and island count per net and layer. Island areas are reported, not gated. `ci/test-s03-fill.sh` (the `tools` job) plants each drift the judge exists to catch.

**F36. The engine's pour estimate is optimistic on F.Cu (backlog; ruled 04:30Z (5): a finding, not fixed in A3).** As KiCad fills the A3 board (base in brackets):

| pad, layer | engine | KiCad's whole piece | need |
|---|---|---|---|
| U10.9 F / B / In1 (`GND_PWR`) | 1,532 / 1,707 / 1,848 (same) | 2,069.3 / 2,236.2 / 2,414.5 (same) | 1,500 |
| U11.9 F | 1,649 (2,002) | 1,608.5 (1,731.5) | 700 |
| U11.9 B / In1 | 3,234 / 3,429 (same) | 5,365.6 / 6,079.8 | 700 |
| U13.9 F | 1,185 (same) | 1,172.6 (same) | 700 |
| U13.9 B / In1 | 1,550 / 1,670 (same) | 5,365.6 / 6,079.8 | 700 |
| U30.9 F (not a buck: no need) | — | 219.2 (225.5) | — |

- **F.Cu is optimistic for U11 and U13:** the engine's estimate is above KiCad's whole piece (U11 by 40.5 mm² on A3 and 270.5 on base; U13 by 12.4). For a minimum-area gate that errs the wrong way. My 03:08Z "errs low by design" was wrong and is withdrawn. U10's F.Cu goes the other way (1,532 against 2,069.3).
- **B.Cu and In1 are not like for like:** the engine splits shared copper to the nearer pad, and KiCad's piece is the whole of it.
- **No gate is near:** the smallest ratio is U10's F.Cu, 2,069.3 / 1,500 = 1.38. The needs are the θJA figure's smallest clearing area, as `junction_need_cm2` finds it.
- The needs and pieces were measured on the A3 board before the keep-outs were named; naming changes only the zone's text.

**F37. Backlog, one recommendation (ruled 04:30Z (3)): win the 10 islands back.** (a) Stitch each cut-off F.Cu piece to the `GND` plane on In1 with vias, or (c) give the router a fill-aware cost so a branch is not laid where the fill reaches its pads only across it. Either adds copper or routing to be measured first. For AET-WO-4424's row or a new one.

**F38. A2 is likely dropped (ruled 02:55Z: the architect rules at the close).** A2's lever was U10's pour margin, and A3 shows it does not move: U10's pad is on `GND_PWR` and the branches are `GND`, so a `GND` keep-out cannot cut it (1,532 / 1,707 / 1,848 in every run). The A2-era 17 mm² loss on U10 is an inference, not a measurement: I said at 02:32Z it was a routing effect, and flagged that at 02:34Z as untraced. A `GND` branch is foreign copper to a `GND_PWR` fill, so it may cut U10's pour directly where it crosses that region.

**F39. Limits A3 leaves, named (none gives a false credit).**
- **`tap.rs` reads no keep-out** ("an outer zone floods every item of the net on its layer"). So both ground sides stay refused, "reaches `GND`'s fill on … F.Cu", whatever A3 writes, and the 02:05Z expectation that U30's ground side "should now be creditable" does not happen in A3. That is A5's change. The two `monitor_untapped` findings on the planted board are word for word as before.
- **The exemption at P is a box:** copper that meets P, near the branch only inside P's box grown by the clearance. At P's corners that reaches about 1.41 × the clearance. Copper of the net that does not meet P is never exempt (tightened in the adversarial pass, below).
- **The fence is checked at grid nodes** (A4b's design). A track between two open nodes can pass a round item nearer than the clearance. Then `tap.rs`'s F33 check refuses the side: a refusal, not a false credit. It is not seen on the planted board (0.290 mm on both branches).
- **Two drilled own pads with no track between them on a layer** would make two keep-out polygons there, and the emit is refused by name ("not one polygon"). No monitor pin or bypass pad is drilled today.

**Adversarial pass (A3, a fresh agent; seven findings, each checked against the code):**
- **Fixed: repeated pad names collapsed in the gate.** Eight pads repeat a name on one layer (the MP pads of J1–J3 and J5–J8, and SW1.2). The judge keyed contacts by name, so a second J5.MP losing its fill could hide behind the first. The measure now numbers repeats in file order (`J5.MP#2`), the judge refuses a key measured twice, and the artifact was re-measured.
- **Fixed: the gate would refuse a correct board whose branch has a via.** A sense keep-out on B.Cu names a pin that has no B.Cu contact to lose. The judge now expects exactly the named pins on the layers where the base's fill touched them, and reports any named pin that was never touched.
- **Fixed: a drilled own pad got no keep-out on a layer with no branch track.** It now does (F39 names the one limit).
- **Fixed: the exemption at P did not require the copper to meet P**, so a neighbouring pad of the net near the branch inside P's clearance was exempt. Now only copper meeting P is, and a test pins both the requirement and the box's edge.
- **Fixed: two weak self-tests.** A run touching a pad the file states untouched, and a pad measured twice, are now planted.
- **Kept, named in F39:** `tap.rs` reading no keep-out (A5's), and the fence at grid nodes.

**F40. Caught by the pre-push: a board not laid for its binding read as unreadable.** `supply_tier1`'s planted case (d) (`AET-WO-4416`) reads the committed Sentinel-03 board, emitted unbound, against the spec with U30 bound. The reader derived a "branch" from U32.1's own copper there, a stub to its via, apart from C95.2. That is two pieces, not one polygon, so the board was refused as `BoardUnreadable` instead of `extract` refusing the binding by name (`monitor_untapped`), which the case pins.
- **The fix:** copper from the sense pin that reaches none of the part's pads is no branch, so it gets no keep-out, and `tap.rs` refuses the binding by name as before A3. An emitted board always has its branch end at the part (or the emit is refused, F32), so the planted board and its keep-outs are unchanged.
- **The proof:** a test (`copper_that_never_reaches_the_part_is_no_branch_and_has_no_keep_out`) and a mutant (every walk taken as a branch), killed.
- **The lesson for me:** I ran `supply_tier1` only in the pre-push. Every test target that reads a board against a bound spec should have been in the build's own runs.
- **The same pre-push run also caught** a new module with no role in `strict_fence`'s table. `route/sense.rs` reads no KiCad file, so it is `Other`, as `route/region.rs` is.

**Hash list (the A0b rule), `0f43995c` against A3's final source:** every committed example's 15 output files are byte-identical, and `check drc` passes on each (`invalid-zero-domain` and `sentinel-02-bench-hse8` are refused, as on main). No committed example sets `monitor_bound`, so none has a sense branch. The fence's new margin acts only on a branch, and no keep-out is written. The planted board is `733db744…`, the same before and after the adversarial and reduction passes.

**`verify` on the bound package** (the planted board, `ci/plant-s03-bound.py`): exit 1, and `extract` refuses by exactly two `monitor_untapped` findings (U30, U31.B), word for word as on `0f43995c`. `s03-expect.py bound` passes. U10 is 1,532 / 1,707 / 1,848 mm², as stated up front. U11 is 1,649 by the engine and 1,608.5 as KiCad fills it (reported, F36).

**Tests:**
- **`monitor_tap_tier1`:**
  - the F33 refusal at the clearance and one nanometre nearer;
  - the exemption at P, both its requirement (copper meeting P) and its box's edge, to the nanometre;
  - keep-out layers from the branch's copper, a via adding both;
  - a drilled own pad on both layers;
  - a track under a sense pin on another layer being no part of the branch;
  - copper that never reaches the part being no branch (F40);
  - the keep-out stopping the clearance short of the tap pad, and reaching that line;
  - the laid branch's one F.Cu area named `sense U32.1`.
- **`readiness_tier1`** (a second emitted board, Sentinel-03 with U30 bound):
  - the keep-out written as stated (form, layer, name) and read back;
  - moved, missing, doubled, misnamed, widened, unnamed, and on a board with no branch, each refused by name;
  - every fill zone's `island_removal_mode 0`, read from the parsed board.
- **`pour.rs`:** a sense branch's keep-out is not counted as joined copper.
- **`route.rs`:** the fence's test now holds the board's clearance (renamed `a_fence_holds_a_branch_the_board_s_clearance_clear_of_the_copper_it_fences`).
- **`ci/test-s03-fill.sh`:** 13 planted cases of the fill judge.

The new board costs `readiness_tier1` time. It went from 49.57 s to 67.81 s in the image, so its `ci/colocate.tsv` weight goes from 282 to 385, an estimate until a run measures it.

**Mutants (one per guard A3 adds or changes; 27, all killed by a failing test or self-test case, none by a compile error):**

| guard | mutant | killed by |
|---|---|---|
| the fence's margin (`route.rs`) | back to `EPS_NM` | `a_fence_holds_a_branch_the_board_s_clearance_…` |
| F33 refusal (`tap.rs`) | `<=` for `<` at the clearance; no refusal | the refusal test, at `c` and `c − 1` |
| the exemption | at P's sure copper, not P grown by `c`; any copper, not copper meeting P; `overlaps` for `contains` | the exemption tests (`overlaps` survived the first round, and `f33_exempts_copper_at_p_only_up_to_the_edge_of_p_s_clearance` was added for it) |
| `sense.rs` | every layer, not the branch's; no clearance at the tap cut; seeding on any layer; no layer for a drilled own pad; the keep-out forbidding tracks; any walk a branch (F40) | the layer, tap-cut, seeding, drilled and no-branch tests; the read-back test, which pins the written kinds |
| `read.rs` | no comparison; name unjudged; form unjudged; name optional | the moved/missing/doubled/misnamed/widened/unnamed test |
| island removal | `island_removal_mode 1` in the writer alone, and in the writer and the reader together | `every_fill_zone_the_emitter_writes_removes_its_islands` |
| `pour.rs` | the keep-out not subtracted | `a_sense_branch_s_keep_out_is_not_counted_as_joined_copper` |
| the judge (`ci/s03-fill.py`) | lost ⊇ named; lost ⊆ named; the names unrestricted by layer (the exemption equality); a mode not checked; touch drift; base pads; extract errors; a pad measured twice | the matching `ci/test-s03-fill.sh` case |

**Tier 2, with tools** (Furnace, the pinned image, the bridge built; every target that emits, generates, verifies, writes a fab package or routes):
- **all pass:** the eda lib 283; `adversarial_1301_tools` 6; `adversarial_1302_tools` 2; `against_fab_tier2` 4; `doctor_tier1` 17; `four_layer_fab_tier2` 2; `verify_2k2_tier2` 2; `verify_47k_tier2` 2; `with_tools` 34; `attribute_seeded` 11; `board_tier2` 30 (2,861 s);
- **and in the bench gate's order on the planted board:** `check drc` 0, `extract` 1 (the two findings), `verify` 1 (1,028 s), `s03-expect.py bound` 0, the fill judge 0. The fill rows are byte-identical to the artifact's `a3` rows.

**Reduction pass (diff): −21 net in `pour.rs`, `pcb.rs` and `route/read.rs`, about even in `route/sense.rs` · 5 duplicates removed · 0 dead paths removed · 0 protected kept · 4 findings below.**
- **Removed:**
  - `pour.rs`'s own `grow`, a copy of `Rect::grow`;
  - `sense.rs`'s pad lookup, a copy of `tap.rs`'s `pads_of`, now `pub(crate)`;
  - the keep-out's five kinds, stated in both the writer and the reader, now one `route::sense::FORBIDS` (and pinned as text by a test, since a change to the constant moves both together);
  - the polygon writer, in both the zone and keep-out emitters, now one `polygon`;
  - the reader's error, which formatted its two lists twice.
- **Findings, not applied:**
  1. box intersection is written out five times (`sense.rs` and `tap.rs`, both new, and `tap.rs`, `route/region.rs` and `route.rs` before A3), so a `Rect::intersect` would hold it once;
  2. a segment's bounding box is built twice (`sense.rs`, `tap.rs`);
  3. `sense::rects` returns a cloned branch that `pour.rs` discards, and `rects`/`areas` could be one function, but that changes `pour`'s input from boxes to strips;
  4. outside the diff: the two `gap2`s and the footprint keep-out parser that `read.rs` could share with `sense_keepout`.

  All are left for a gate-sized pass.

**The disk rule.** /scratch is 13 % used (60 of 469 GiB).
- The mutants' working copy (`aet-4423-cache/mut-repo`, 8.1 GiB, no `.git`) is mine and is removed once this PR merges, in case a CI finding needs a mutant rerun.
- `target/img` (8.1 GiB) and `target/prepush` (32 GiB) are read by the image runs and the pre-push.
- The kit under `aet-4423-cache/m` (177 MiB) is the evidence above. Three files in it are over 1 MiB, all logs: the stopped A4 probe's 56 MB emit log and two `twin_tier2` outputs (1.7 MB each).

## A3b: the fill gate in Rust (ordered 2026-12-17T15:30Z; STOP 15:44Z ruled 17:31Z (a))

**RUL-12.** `ci/s03-fill.py` and `ci/test-s03-fill.sh` are deleted, and their steps are gone from `ci.yml`. The gate is now `aethelgard check fill`, in Rust: no Python and no pcbnew. RUL-12's text still admits the script "until A3b". That line is owed to the architect's next docs PR; A3b touches no steering doc.

**F41. What A3b builds.** `check fill --board --spec [--expect FILE] [--rows OUT]` stands beside `check drc` and runs through the same runner and sandbox.
- **The board is prepared once, as `check drc --spec` prepares it:** the specification's setup, its `.kicad_dru` and its libraries. That is the copy `fab` plots.
- **`kicad-cli pcb drc --refill-zones --save-board` then runs twice,** each in its own directory with its own project files:
  - **always:** the board as emitted. This run is the DRC witness and is judged as `check drc` judges.
  - **never:** each top-level fill zone keeping its islands. The never run's `isolated_copper` warnings are the islands kept on purpose. Its report and exit code are still checked; its findings are not judged (ruled 17:31Z).
- **`aethelgard_eda::saved`** (new `strict_fence` role `Saved`) reads each re-save. It reads only the top-level zones' net, layer and filled polygons, exactly, and skips KiCad's other output by name; anything else is refused. A re-save whose zone count or net-and-layer set differs from the emitted board's is refused (`SavedBoardUnmatched`).
- **`aethelgard_eda::fill`** holds:
  - **the never copy:** exactly one `(island_removal_mode 0)` changed per top-level fill zone, footprint keep-outs untouched, and the count checked against the zones read;
  - **islands by overlap:** a never piece no always piece holds an interior point of, computed with shoelace area in i128 nm;
  - **exact pad contact:** an edge entering the pad's open copper, or the pad's centre strictly inside the piece. Rect, roundrect (exact quarter-circle corners) and circle are modelled. An oval pad on a filled net is refused by name, and `route::part` already refuses every other shape and any angle;
  - **the expectation file's parser, and the judge,** ported rule for rule from `s03-fill.py`.
- **With `--expect`,** the board is first read as `extract` reads it, before any tool runs, so a board whose keep-outs are not the ones its branches derive exits 3. `--rows` writes the measured rows; it is how the expectation file is written, and it never overwrites.
- **CI:** `bench-package-s03-bound`'s fill step is now `emit`, then `check fill --expect`. That one call is the DRC witness, the `extract` read and the judge.

**The second witness: KiCad's island mark.** The never re-save marks each kept island `(filled_polygon (layer ..) (island yes) ..)`. The reader reads the mark, and `islands` refuses any piece where the overlap rule and the mark disagree, naming it. On base, margin, a3 and the default-fill a3 they agree piece for piece: 133, 134, 142 and 102.

**The sandbox (posted 17:42Z, not a STOP).** As root, `run::hand_over` seals the CLI's files 0444 and root's, so `--save-board` exits 4.
- **The fix:** each run's directory is made add-only (`run::add_only`, as `prove` uses).
- **The board copy:** it is opened `O_NOFOLLOW` before the hand-over and given to the tool uid after it by descriptor (`fchown` 65534:65533, `fchmod` 0600). Root never acts there by path.
- **The re-saves** are read as `check drc`'s report is: `O_NOFOLLOW | O_NONBLOCK`, regular file only, size-bounded (`kicad::tool_file`, now shared).
- No change to `run.rs`. The offer to move this into `Invocation` stands.

**The expectation file** (`ci/expect/s03-bound-fill.tsv`) is regenerated by `check fill --rows` on base (`2177274d`), margin (`829372e7`) and a3 (`733db744`). Its header states:
- the exact totals from integer nm²: 133 / 475.431, 134 / 482.051 and 142 / 685.059;
- the row sums at three decimals: 475.428, 482.046 and 685.053.

Counts per net and layer are gated; areas are reported (ruled 17:31Z). `check fill --expect` on a3 passes: contact is lost at exactly U32.1 and U33.1, and none is gained.

**F35, corrected.** Every total in F35's table counts one piece that is not an island: `GND` F.Cu 11.354 mm² at (73.3, 117.4). It grows by 1.037 mm² into the space a removed `GND_PWR` island frees, and A3's area-and-centre match read that as an island. The default fill's true totals are 92 / 297.163, 92 / 299.151 and 102 / 430.271 (exact). A3's 10 / 131.121 against margin stands as the default fill's figure, measured by A3's pcbnew script.

**A3's cost, restated under the board's rules** (the fill DRC judges and `fab` plots):
- **Against margin:** 8 islands and 203.007 mm², all `GND` F.Cu.
- **Against base:** 9 islands and 209.625 mm².
- **16 pads touch the fill under the rules but not under the defaults,** on base and a3 alike (`GND` F.Cu): U1.16, .31, .38, .51, .61, .83, .94, .107, .120 and .130; U3.2; U5.6 and U5.9; U7.3, U7.7 and U7.9.
- **So the four near-misses** (U7.9, U5.6, U7.7, U7.3) exist only in the default fill. The near-miss tests are synthetic, at 0.499, 3.9 and 26.7 µm (ruled 17:31Z).

**Re-measurement 1, condition 4 (04:30Z): clear, no STOP.** This is the piece of the rules fill holding each gated pad (pcbnew in the image on the always re-save, `m/a3b/f36/pieces.py`). The probe reproduces A3's F36 default-fill column to 0.1 mm², with one exception: base B.Cu reads 5,366.2 where A3 printed "same" (5,365.6).

| pad, layer | engine | rules fill, a3 (base) | default fill, a3 | need | rules / need |
|---|---|---|---|---|---|
| U10.9 F / B / In1 (`GND_PWR`) | 1,532 / 1,707 / 1,848 | 2,229.3 / 2,358.5 / 2,500.3 (same) | 2,069.3 / 2,236.2 / 2,414.5 | 1,500 | 1.49 / 1.57 / 1.67 |
| U11.9 F | 1,649 (2,002) | 1,746.7 (2,242.3) | 1,608.5 | 700 | 2.50 |
| U11.9 B / In1 | 3,234 / 3,429 | 5,828.5 / 6,418.4 (5,828.9 / 6,418.4) | 5,365.6 / 6,079.8 | 700 | 8.3 / 9.2 |
| U13.9 F | 1,185 | 1,288.0 (same) | 1,172.6 | 700 | 1.84 |
| U13.9 B / In1 | 1,550 / 1,670 | as U11's piece | as U11's piece | 700 | — |

The smallest ratio is U10's F.Cu at 1.49 (it was 1.38 on the default fill). Every gated pour grew under the rules.

**Re-measurement 2, F36: "optimistic on F.Cu" no longer holds.** Under the rules, the engine's estimate is below KiCad's piece on every gated pour:
- U11 F.Cu by 97.7 mm² on a3 and 240.3 on base;
- U13 by 103.0;
- U10 by 697 / 652 / 652.

The F.Cu overshoot F36 measured was the default fill's 0.5 mm clearance (below). B.Cu and In1 are still not like for like: the engine splits shared copper to the nearer pad.

**F42. Finding, measured, not fixed: the plotted fill stands 0.2 mm off other-net copper, not the zones' 0.5 mm.** This is the fill's gap to other-net copper on a3, by bisection on pcbnew's `SHAPE::Collide` to 1 nm (`m/a3b/f36/gap.py`):

| | the board's rules (DRC, `fab`) | KiCad's defaults |
|---|---|---|
| smallest | 0.200495 mm, `GND` F.Cu at R20.1 | 0.500497 mm, `GND` F.Cu at U3.1 |
| a track | 0.200498 mm, `GND_PWR` F.Cu to `VDD_5V` (88.750, 124.000)–(89.000, 124.000) | 0.500498 mm, `GND` F.Cu to `VDD_5V` (121.750, 118.500)–(121.750, 126.875) |
| a via | 0.200498 mm, `GND` F.Cu to the `VBAT` via at (71.250, 86.750) | 0.500499 mm |

Over 2,000 pad and track gaps sit between 0.200 and 0.202 mm.
- The zones carry `(clearance 0.5)` (`GND`, `GND_PWR`, `VDD_3V3`). The prepared `.kicad_dru`'s unconditioned `specification_clearance` (min 0.2 mm) is what KiCad fills to, so in the plotted copper the emitter's 0.5 mm is dead. **Corrected in §B (F48):** the emitter writes no zone clearance (the 0.5 mm is KiCad's default, written on re-save), and it is not dead: it governs 66.4 mm² of F.Cu fill.
- **What the engine assumes:** `pour.rs` keeps each counted cell `max(stack.clearance_nm, supply::FILL_CLEARANCE_NM)` = max(0.2, 0.2025) mm off foreign copper. `supply.rs`'s plane model states the same 0.2025 mm, "measured on the gate-prepared board". So the engine models the rules fill, not the zones' 0.5 mm.
- The 2 µm between the engine's 0.2025 and today's 0.2005 errs low (the engine assumes the larger gap). I have not traced it; `AET-WO-1303` P4.7 measured it another way.
- **Which clearance is intended is the architect's ruling (17:31Z).** `check drc`'s rules are unchanged.

**RUL-03's note stands:** saved fills are stable but not byte-identical. Four runs each way gave identical islands and areas, and different file hashes every time. The gate reads geometry, never a hash.

**Cost:**
- **Lines** (production / tests):

  | file | production | tests |
  |---|---|---|
  | `aethelgard-eda/src/fill.rs` | 758 | 575 |
  | `saved.rs` | 183 | 120 |
  | `aethelgard-cli/src/fill.rs` | 286 | — |
  | `kicad.rs` | +20 net | — |
  | `verdict.rs`, `main.rs`, `doctor.rs` | 58 | — |
  | `readiness_tier1`, `doctor_tier1`, `mcp_tier1`, `strict_fence` | — | about 80 |
  | Python and shell deleted | −217 | — |

  That is about 1,300 production lines against my 15:44Z estimate of 450–550 plus about 120 for the judge. The overrun:
  - the judge and the expectation file's parser, about 250 lines with their named refusals;
  - the sandbox hand-off;
  - the island-mark cross-check;
  - the CLI's record.
- **Time:** one `check fill` is about 4.9 s in the image (two refills of 2.1–2.4 s each, plus preparation).
- **CI:** `bench-package-s03-bound` took 44:28 on #498 (run 50052715267), its fill step 9:30 (13:02:56–13:12:26Z), and the deleted self-test in `tools` 1 s. After, on #500 (run 50168078139): 41:48, its fill step 3:16 (22:40:08–22:43:24Z), which is `emit` and `check fill --expect`. The step is 6:14 shorter; the job less so, since `verify` dominates it.

**The writable hand-over, in `run.rs` (ruled 18:33Z).** `Invocation` gains `writable: Vec<&Writable>`.
- **`run::Writable::open(workdir, rel)`** opens a file the CLI made, while the workdir is still the CLI's own (its user's, 0700, no tool run yet). It refuses by name:
  - a name that is not a regular file;
  - a file with more than one link, or not the CLI user's;
  - a path reached through `..`, a symlink at any component, or a magic link (`openat2` with `RESOLVE_BENEATH | NO_SYMLINKS | NO_MAGICLINKS`);
  - a directory already handed over.
- **After `hand_over`, as root only,** `run.rs` gives each listed file to the tool uid by its descriptor (`fchown` 65534:65533, `fchmod` 0600), never by path.
- **`check fill` lists one board copy per run,** each only for its own run. Every other `Invocation` (`check drc`, `check erc`, `check support`, `prove`, `build`, `simulate`, `campaign`, `fab` and the bridge) passes an empty list, so their behaviour is unchanged. `hand_over`'s seal is untouched: it runs first, then the gift.
- **`only_a_listed_file_the_cli_made_is_given_to_the_tool_uid`** (root):
  - the listed file becomes 65534:65533 0600;
  - an unlisted file beside it stays 0444 and root's;
  - a directory already handed over is refused;
  - each of these is refused by name: a symlink planted in place of the listed name, one on the way to it, `..`, a directory, and a second hard link.
- **Measured end to end:** `check fill --expect` on the planted board passes as root in the image (5.1 s) and as an unprivileged uid.

**Adversarial pass.** Two fresh agents, each given the code and not my conclusions. Each finding was checked against the code before it was acted on.
- **Security change review** (the `clearforge-security-audit` change review, read-only `security-reviewer`): **0 findings, 0 hardening, 3 threat-model updates.**
  - The three updates: `check fill`'s re-saves are tool-controlled data; the judged board is the pre-tool strict tree, and the re-saves supply only fill polygons; and there is still no `docs/threat-model.md`.
  - One step it could not verify: `meets_disk` subtracted pad coordinates in i64 before widening. **Fixed:** they are widened first, and `contacts` now refuses a pad beyond the saved fill's 1e9 nm bound by name. Without `--expect` only `route::part` reads pads, and `extract`'s `MAX_COORD_NM` does not apply.
  - Change review: 0 findings (0 blocking), 0 hardening, 3 threat-model updates.
- **Correctness review of the exact geometry and the judge** (Opus, for judgement over proofs): nothing lets a wrong board pass on the CI path. Eight items:
  - **D1, fixed: a correct board could fail.** `side()` reads a probe point on a removing piece's fracture slit as on an edge, hence not held, and the island-mark cross-check then refused the board. `interior()` now yields probes lazily, on rows at the midpoint, quarters and eighths of the widest row gap. `islands` takes the first probe on no removing edge, and a piece with none is still refused. A test pins the reviewer's counterexample.
  - **D3, fixed:** a mode or sense row stated twice in the file was accepted. It is now refused, as a touch row already was.
  - **D4 and D5, fixed:** `never()` edited text and nothing read the result back. It now re-reads its output strictly and requires every fill zone to have been mode 0 and to be mode 1 now, with nothing else changed. A decoy the text matches beside a setting written otherwise is refused (test). On the CI path, `route::read` already blocked both.
  - **D8, fixed:** the removing fill's `(island yes)` marks were read and unused. A marked piece there is now refused (test).
  - **D2, kept (fails closed):** a piece whose widest row gap holds no lattice point inside it (a sub-nm spike) is refused as having no interior point. KiCad's `min_thickness` does not draw one.
  - **D6, kept (fails closed):** a pad numbered literally `1#2` beside a repeated `1` gives two equal keys, refused as "stated twice".
  - **D7, finding:** an odd-nm circle pad becomes a stadium 1 nm wide in `route::part`'s rect. `route::part` floors a roundrect's radius where KiCad may round. Both are at most 1 nm, are in `route/read.rs` (outside the diff), and every pad on this board is even.

**Tests:**
- **`aethelgard-eda`: `fill::` and `saved::` (11), and `tests/fill_judge.rs` (3, the judge; moved there by F44):**
  - **contact:** near-misses at 0.499, 3.9 and 26.7 µm and 0 nm, against 1 nm in; a pad wholly inside the fill, and a fill wholly inside a pad; the corner arc, exactly on and 1 nm in, with an exact slanted tangent (3-4-5) and 7/5 nm in; a circle's tangents;
  - **the fracture slit;**
  - **islands:** the grown neighbour; the mark disagreeing both ways; a sliver; a probe on a removing piece's slit; a removing fill marked as an island;
  - **rounding:** areas and centres, half up;
  - **the never copy:** footprint rule areas untouched, counts both ways, a rule area holding the setting, the decoy, a zone not at mode 0;
  - **re-saves:** one that is not the emitted board's;
  - **contacts:** the oval and out-of-bound refusals;
  - **the reader:** a re-save read, and its planted refusal table;
  - **the judge:** the file's own board passes with its areas reported; a keep-out on a layer its pin is not on passes; 15 drift cases, each failing by name (the 13 from `ci/test-s03-fill.sh`, plus a fill zone the file does not state, a keep-out the file does not state, and a mode stated twice).
- **`run.rs`:** the writable hand-over test above, and `hand_over`'s own test (root).
- **`readiness_tier1`:** `check fill --expect` refuses, exit 3 and before any tool runs, a board whose keep-out is gone (`ci/test-s03-fill.sh`'s "extract refused" case) and a file stating no `a3` board.
- **`doctor_tier1`, `mcp_tier1`, `mcp_snapshot_tier1`:** `check fill` blocked as `check drc` is, and served as `check_fill` (the snapshot re-blessed; its diff is the one new tool).

**Mutants: 46, one per guard A3b adds or changes, each against the suite it lives in. All 46 killed on the final source by a failing test, none by a compile error.** The 12 whose code the reduction pass touched were run again after it, and all 12 were killed. Three survived the first round and gained tests:
- `disk-closed`: the slanted tangent;
- `judge-modes` and `judge-senses`: the two drift cases only those equalities see.

| guard | mutants | killed by |
|---|---|---|
| the overlap test | held by `Out`; a vertex for the interior point; the mark unchecked; a probe on a slit taken (D1); a removing fill's marks ignored (D8) | the islands and slit tests |
| contact | box closed; box dropped; disk closed; disk dropped; disk endpoint closed; centre dropped; corners square; the pad bound; the oval refusal | the near-miss, arc, slit and `contacts` tests |
| the reader | any top-level item; any zone child; two nets; another layer; unbounded points; two points; a netless fill; any mark | the reader's refusal table |
| the never copy | more zones; a rule area holding the setting; no read-back (D4); any mode taken (D5) | the never-copy test |
| matched | the count only | the matched test |
| the judge and the file | lost ⊇ named; lost ⊆ named; names unrestricted by layer; modes; a mode off; senses; touches; islands; base pads; a touch twice; a mode or sense twice (D3) | the drift cases |
| the CLI | no `extract` read; `a3` optional | `readiness_tier1` |
| `run.rs` | not given; over-broad (every file in the directory given by path); links followed (no `NO_SYMLINKS`); any file type; any link count; a handed-over directory | the writable test |

**Hash list (the A0b rule), A3's final source against A3b's:** every committed example's 15 output files are byte-identical, and `check drc` passes on each. `invalid-zero-domain` and `sentinel-02-bench-hse8` are refused as before.

**`verify` on the bound package** (the planted board, `ci/plant-s03-bound.py`; board `733db744`, as A3):
- `emit` 0 (54 s), then `check drc` 0;
- `extract` 1, with exactly two `monitor_untapped` findings, word for word as A3's;
- `verify` 1 (1,034 s);
- `s03-expect.py bound` 0;
- `check fill --expect` 0 (5 s): 142 islands, contact lost at exactly U32.1 and U33.1.

**F43. Caught by the pre-push: two `mcp.rs` unit tests pin the tool list.** `the_tools_come_from_the_tree` and `a_throwaway_subcommand_appears_in_the_list`, both in the binary's own tests, list every tool and count them. I updated `mcp_tier1` and the snapshot, but not these. Both now name `check_fill` and count 23, and the binary's 303 tests pass.
- **The lesson,** as F40's: a new subcommand is pinned in four places (`doctor`, `mcp_tier1`, the snapshot, and `mcp.rs`'s own tests). The build's own runs should have included `--bins`.

**F44. Caught by CI, not the pre-push: a published crate included a CI file.** On #500 (run 50168078139, job 154708671323), `gates`' packaging step refused `aethelgard-eda`: `include target ../../../ci/expect/s03-bound-fill.tsv (from src/fill.rs) is missing from the package`. Every other job passed.
- **The cause.** The judge's unit tests in `src/fill.rs` held the committed expectation file by `include_str!`. That file is the repository's and outside the crate. A published crate carries no CI file, which is also the cold-start rule (ruled 22:46Z).
- **The fix,** in three new commits after READY:
  - `ae3d3319`: the judge's tests read the file at run time;
  - `548c3d36`: they move out of `src/` into `crates/aethelgard-eda/tests/fill_judge.rs`. The reader, island and contact tests stay in `src/`;
  - `62295646`: the eda manifest excludes `tests/fill_judge.rs`, since `tests/` ships in a package. Cargo then drops the target from the packaged manifest ("ignoring test `fill_judge`"), and the package has 44 files, not 45.
- **Checked the same way:** no `include_str!` or `include_bytes!` that A3b added, in either crate, reaches outside its crate.
- **The packaging step, run as CI runs it:** the step's script, taken verbatim from `ci.yml`, on Furnace's host, as `gates` runs on a plain runner (the pinned toolchain, jq, the network); the image lacks jq. One change: `target/package` points to a scratch target directory. Every crate is `ok`, and the CLI built offline from the unpacked packages validates `sentinel-01-minimal`.
- **The mutants:** all 46 rerun after the move, and all 46 killed (`m/a3b-mut-moved.log`). The judge's 11 (its equality, modes, senses, touches, islands, base pads, and the two "stated twice" refusals) now run against `--test fill_judge` alone, and each is killed there.
- **Why the pre-push did not catch it.** `ci/prepush.sh` runs `ci/gates.sh run`, which is the `gates` job's test targets. The packaging step is inline YAML in `ci.yml`, with nothing on Furnace that runs it, and it needs jq, the network and the runner's toolchain. One line cannot close that, so `ci/prepush.sh` is unchanged. **Backlog:** move the step into a script (`ci/package.sh`) that both `ci.yml` and the pre-push's host step run.
- **For your ruling:** cli tests read repository files at run time, and cli's `tests/` ships in its package. `fab_tier1` reads `ci/s03-expect.py`; it is the pattern your note names. Four others read `ci/` (`image_workflow_paths`, `tier2_re`, `via_ring_tier1`, and A3b's new `readiness_tier1` case, which reads `ci/expect/s03-bound-fill.tsv`). `readiness_tier1` also reads `examples/`. I left the cli's package as it is. If the rule is "no test that needs a CI file in any package", the cli needs the same exclusion for those targets.
- **Reduction pass (diff, F44):** nothing to remove. The move is the same lines in a new file, with one comment fewer.

**Tier 2, with tools,** on `49cf69cb` (Furnace, the pinned image, the bridge built; A3's list of every target that emits, generates, verifies, writes a fab package or routes), all passing:

| target | passed | time |
|---|---|---|
| the eda lib | 297 | |
| `adversarial_1301_tools` | 6 | |
| `adversarial_1302_tools` | 2 | |
| `against_fab_tier2` | 4 | |
| `doctor_tier1` | 17 | |
| `four_layer_fab_tier2` | 2 | |
| `verify_2k2_tier2` | 2 | |
| `verify_47k_tier2` | 2 | |
| `with_tools` | 34 | |
| `attribute_seeded` | 11 | |
| `board_tier2` | 30 | 2,873 s |

**Reduction pass (diff): −24 net · 5 duplicates removed · 3 dead paths removed · 0 protected kept · 3 findings below.** It was run by a fresh agent; I checked each proposal against the code, and every mutant the cuts touched was rerun and killed.
- **Removed:**
  - three `Stop` literals that were `Stop::refused`;
  - the judge's two identical map-to-set closures, now one `pairs`;
  - the reader's shape refusal, written twice, now once;
  - `Judged.zones` and `Judged.islands`, which only a test read;
  - a single-use closure in `kicad::prepare`;
  - `read_report`'s stale doc on `tool_file`.
- **Findings, not applied:**
  1. `Judged.untouched` is read only by tests. It is kept, because its test shows that the "keep-out on a layer its pin is not on" case was exercised.
  2. `touches`'s bounding-box prefilter is performance only and unlabelled. Reported, not removed.
  3. Outside the diff: `main.rs`'s read-UTF-8-text idiom is `fill.rs`'s `text()`. Also, the README's sandbox paragraph and `run.rs`'s doc both state the `Writable` rule.

**The disk rule.** /scratch is 16 % used (72 of 469 GiB).
- **Pruned nothing a gate reads.** That covers `m/a3-p-base`, `a3-p-margin` and `a3-p-final`, `target/img` (20 GiB) and `target/prepush` (32 GiB).
- **Kept:** the kit (`m`, 322 MiB) is the evidence above. That includes `m/a3b/spike3`'s twelve saved fills and `f36/`'s probes.
- **Removed:** `m/a3b/measure-user/home`, which an unprivileged container run left, owned by the image's uid 1000 (host 166535). The rest of `measure-user` is that uid's too, and comes out through the image, not by `forge`.
- **`mut-repo` (8.6 GiB, no `.git`)** is mine and is removed at merge, in case a CI finding needs a mutant rerun.


## B: the keep-outs read, the supervisor window, the port budget (ordered 2026-12-18T05:27Z; B0 ruled 2026-12-20T05:39Z, A9 07:11Z)

**For a reader new to this work order.** Stage B is the regrouped remainder of `AET-WO-4423` (the WO's own note 3, 2026-12-17; `docs/roadmap.md`, "Running from 2026-12-17: `4423` stage B"): A5, A8, A9, the `check fill --expect` surface fix, and F42 measured. It opened with a measure-first stop, B0: predictions committed before any measurement (`spike/4423/PREDICTIONS-3.md`, `47146ac1`), then measured. The architect's rulings on B0 reached the builder on a private channel. Every one this section relies on is quoted here in full, so that the repository holds them:

> 1. **A5: as measured.** Both ground sides are credited, and both rails stay refused. `verify --fab-out` gives exactly `monitor_untapped` × 2, rail only. Rebase `supply_tier1`'s pin.
> 2. **A8 stays in B.** Build the rail half as measured. **The ground half:** bound G(U32.1) from `GND`'s extracted copper by the same maximum-principle argument. Every domain's return counts as injection. Where the extracted copper cannot bound it (the committed board, with no tap), **A8 refuses that half by name.** It never assumes G = 0. **No stop for this.** State the argument in FEEDBACK and the doc comment, with a test on each side (bounded on the planted board, refused on the committed one). Stop only if the bound needs a quantity `extract` does not produce.
> 3. **A9: a new key, not a split.** A split of values would be a guess at peripheral draw, which R3 refused. The 1,000 mA contact rating lives in the GH parts row, citing eGH p. 1. Add a shared connector budget: an optional key that names connectors and a total in mA, with its source. **Absent, nothing new is judged and nothing relaxes** (RUL-14's 2026-11-17 terms), so it is additive under the epoch's rules. Bump as the repo does for an additive key. Sentinel-03 states J6–J8 ≤ 1,000 each, with 2,000 total from `VDD_5V`, sourced to R3's default. Copy eGH into `aet-held`, as R3 asked.
> 4. **`check fill --expect`: (i), hidden.**
> 5. **F42: (c).** Leave it, and correct FEEDBACK as you wrote it: the 0.5 is KiCad's default and governs 66.4 mm² of F.Cu fill the engine doesn't model, which errs safe. Record (a) and (b) with their measurements, and (a)'s refusal of `VDD_3V3` as the reason it's rejected.
>
> — architect, 2026-12-20T05:39Z

> **(b).** This is what "bump as the repo does for an additive key" meant. The repo's practice is the precedent you cite: optional, conservative keys added with no bump (the README's version-16 record), under RUL-14's 2026-11-17 terms. Cite that precedent, and the README line, in FEEDBACK §B. Add one line on the cost: an engine older than this PR refuses a document that uses the key, by name, as an unknown key. `fab/` stays as it is. **A5's solid-join cut and A8's monitor current at its declared 1 mA are both accepted.** Each is conservative and argued. State both in FEEDBACK as you wrote them here.
>
> — architect, 2026-12-20T07:11Z

The rulings they rest on are in the repository: R3, the port values (`docs/roadmap.md`, the A9 line under stage B, and the backlog row "Per-port current limiting on Sentinel-03's GH ports", "`4423` R3, Scotty 2026-12-15; #492"); `RUL-14` as amended 2026-11-17 (`docs/architecture.md`); F33 and the A3 keep-outs (§A3 above); the planted bound board (`ci/plant-s03-bound.py`, §A3).

**Evidence paths.** A path written `m/…` is under `/scratch/forge/aet-4423-cache/m/` on Furnace: the builder's kit of scripts, logs and boards. It is scratch disk and not backed up, so the numbers each log holds are quoted here.

**Commits, one per item:** `47146ac1` B0's predictions · `e4a11e87` A5 · `03e6b53f` A8 · `cc0612f8` the surface · `21282ad8` A9 · `4e4596bf` the adversarial and reduction passes · `23aea842` the test renamers carry the budget (F51) · this FEEDBACK, the READY commit.

### B0: what the predictions got wrong

`spike/4423/PREDICTIONS-3.md` holds the predictions as committed. Two failed, and both changed the build:
- **A8's rail half.** B0 predicted the window's rail drop as "no lower than the load pin's". That held only if every sink on the rail was among the gate's `pins`; U31.14 and U33.3 are not. The rail half is now built from the copper (F46).
- **F42 (b).** Predicted: zones at the specification's 0.2 mm change nothing. Measured: unchanged where it is judged, but F.Cu gains 66.4 mm² (F48).

### F45. A5: `tap.rs` reads the pour keep-outs

**What it does.** An outer-layer fill does not flood an item when the item's copper bounding box, grown by the clearance c (0.2 mm), is wholly inside that layer's pour keep-outs (`sense::areas`, the A3 keep-outs), after one more cut: the tap pad P's own rectangle grown by c, on P's layers only. The module doc (`crates/aethelgard-eda/src/tap.rs`, "The pour keep-outs") states the argument; `route::sense::minus` is now `pub(crate)` for it.

**Why the cut at P is safe, for each way P joins the fill** (as accepted 07:11Z):
- **relieved:** the reader enforces the 0.5 mm relief gap (`read.rs`), which exceeds the 0.2 mm clearance, so any fill within c of P is P's own spokes;
- **solid:** the fill runs into P, so it is copper that meets P, which is F33's case (§A3) and refused there.

The cut is made only on P's own layer: a keep-out on F.Cu says nothing about B.Cu. U30.9 is a solid join (`zone_connect 2`) on the planted board; a first build that cut P only for a relieved join refused it, which is not what was ruled, and was corrected before commit.

**Measured** (the planted board, `ci/plant-s03-bound.py`): both ground sides are credited, at U30.9 and U31.7, and both rails stay refused; `extract` exits 1 with exactly two `monitor_untapped` findings, rail only. CI pins "rail only": `ci/expect/sentinel-03.json`'s `planted_binding` gains `untapped_sides: ["rail"]`, checked by `ci/s03-expect.py` and a new case in `ci/test-s03-expect.sh`.

**`supply_tier1`'s pin, "rebased": a no-op.** That board is emitted unbound and has no keep-out, so its ground clause stands under A5; a doc comment on the test says so.

**Tests** (`monitor_tap_tier1`, 4 new; 32 pass): a ground tap under a whole-board `GND` fill credited inside its keep-out; the cut at P made only on P's layer (a via hop, a B.Cu fill credited, then refused when a B.Cu track enters it); a keep-out shields only its own layer; an item whose clearance leaves the keep-out is flooded.

### F46. A8: the supervisor window at a bound monitor's own pins

**What it judges.** For each `rail_monitors` binding (a monitor, U32 or U33, holding a device in reset while its rail is low), the lowest voltage the monitor's own pins can see must stay strictly above its release. A device can only run when the rail is above the monitor's release; the question is whether the rail at the device can then be lower than at the monitor:

`bottom = solved minimum − rail half − ground half`, passing iff `bottom > release`; release = the falling threshold's maximum plus typical hysteresis (TPS3839G33: 3,126 + 31 = 3,157 mV).

**The argument: the maximum principle, as the supply gate bounds its load** (stated in `Window`'s doc, `crates/aethelgard-eda/src/supply.rs`). A current entering the copper at `k` raises (or drops) a point `x` by at most that current times the lesser of the bounds from the terminal to `k` and to `x`. So:
- **Rail half:** the load's own current (the load rows naming the gated device, plus a radio module's `supply_current_min_ma` when the device is that module) at min(its pins' bound, the monitor's bound); the rest of the domain's load at the monitor's own bound (`run(domain, source pad, [monitor VDD pad])`).
- **Ground half:** every domain's return counts as injection into `GND`. The load's own current at min(the branch bound, the bound to P), the rest at the bound to P (`run(GND, return pad, [P])`), the monitor's own current over the credited branch (`run(GND, P, [monitor GND pad])`), and every other domain's charge at P.
- **Where the copper cannot bound it, A8 refuses that half by name**, never assuming 0: no tap credited at the monitor's ground (`… is not tapped at …'s ground: …`), or no `GND` plane.

**The monitor's own current is its declared load, 1 mA** (as accepted 07:11Z). U32's row in `examples/sentinel-03.json` reads: "TI SBVS193D p. 7, 7.5: IDD at most 500 nA, output not connected; its RESET drives U30's EN and U31's OE, two inputs; 1 mA rounded up (U32, AET-WO-4413)". 1 mA covers the 500 nA, plus U30's EN at 100 × its 50 nA (held at 25 °C only, so taken with that margin), plus TXU0304's OE at its 2 µA maximum (SCES935A p. 8, §7.5, −40 to 125 °C): 7.5 µA in all. No new parts field was needed.

**Measured on the planted board** (`m/b/a8/planted.json`):

| Monitor | Rail half | Ground half | Bounds (µΩ): rail · tap · branch | Bottom | Margin over 3,157 mV |
|---|---|---|---|---|---|
| U32 | 46,733 µV | 44,106 µV | 131,853 · 27,374 · 521,704 | 3,212,346 µV | 55.3 mV |
| U33 | 47,182 µV | 45,472 µV | 206,829 · 29,021 · 71,757 | 3,210,531 µV | 53.5 mV |

The gate's load is U30 at 506 mA. U32's branch bound, 521.704 mΩ, is large but carries only the monitor's 1 mA (0.52 mV). The planted findings are unchanged.

**On the committed board with the binding** (`supply_tier1`): the rail half is bounded, and the ground half is refused by name, so `extract` reports exactly one `supervisor_window_unbounded`, starting "U30 binds U32 on `VDD_3V3_RF`: the window at U32's own pins has no bound on its ground side: U32 is not tapped".

**Output.** `extract`'s supply JSON gains a `windows` array, only when a gate has one: each half's bound or refusal, the bounds, the bottom and the verdict. Findings `supervisor_window_unbounded` and `supervisor_window_under_release`.

**Cost.** The planted `extract` takes 926 s against under 600 s before, from the extra `GND` solves; CI's `bench-package-s03-bound` has a 90-minute limit and ran 44.6 min on #429. `supply_tier1` ran 639 s (595 before).

### F47. The surface: `check fill --expect` is CI's, hidden

Ruled (i). The file it reads is Sentinel-03's expectation, with no general format, so it is hidden as `simulate --wall-bound-ms` is: `--help` and the MCP tool list no longer offer it, and the MCP server refuses it as an unknown argument (`mcp.rs` drops hidden arguments from the schema). The committed tool snapshot loses the property, and the CLI README's usage line drops it. `readiness_tier1` pins that the flag still works and `--help` omits it; `mcp_tier1` pins the refusal.

### F48. F42 corrected: the 0.5 mm is KiCad's default, and it is not dead

**§A3b's F42 was wrong in two places.** It said the zones "carry `(clearance 0.5)`" and that "in the plotted copper the emitter's 0.5 mm is dead".
- **The emitter writes no zone clearance.** The 0.5 mm is KiCad's default, written into the board when KiCad re-saves it.
- **It is not dead.** Under the board's rules it still governs 66.4 mm² of F.Cu fill in 295 patches, the largest about 1.0–1.4 mm² at pads (`m/b0/zz2.log`). Which ones the engine models is not traced; the engine's pour estimate stays below KiCad's actual fill on every gated pour (U10 F.Cu: 1,532 mm² against 2,229.3), so for the pour and drop gates it errs safe. The island and contact sets are judged on KiCad's actual fill by `check fill`.

**Ruled (c): leave it.** The two alternatives, as measured in B0 on the A3b planted board:
- **(a) make the engine's fill clearance 0.5 mm, consistent with the zones.** With the rules plus a zone rule at 0.5 mm, the fill polygons are identical to the no-rules fill (gap 0.500498 mm; pours U10 F/B/In1 2,069.3 / 2,236.2 / 2,414.5, U11 F 1,608.5, U13 F 1,172.6 mm²). With the engine at 0.5 mm, `emit` succeeds but the board's bytes move, and **`extract` refuses `VDD_3V3`: "no copper the gate reads joins U1.31 to U11.1"**, and the same for U1.38. **That refusal is why (a) is rejected.**
- **(b) zones carry the specification's 0.2 mm.** The fill is the same with or without the rules, and against today's rules fill F.Cu gains the 66.4 mm² above (U10 F 2,237.0 against 2,229.3; U11 F 1,753.6 against 1,746.7; U13 F 1,293.5 against 1,288.0; B.Cu and In1 unchanged). Islands 134 / 674.621 mm² against 142 / 685.053. Every touch and mode row is identical. Its cost: `board.rs`'s refusal of a zone clearance is relaxed, and every emitted board's zone bytes change (`INV-08`).

Condition 4's smallest gated ratio (U10 F.Cu): (c) 1.486, (a) 1.380, (b) 1.491.

### F49. A9: the GH contact rating, `power.port_budgets`, Sentinel-03's share

**What it adds.**
- **`connectors::Part::contact`**: a cited rating. JST GH: 1,000 mA, eGH p. 1, "Current rating: 1.0 A AC/DC (AWG #26)", the catalogue whose sha256 is `JST_GH_SHA256`. The SH row holds none. The catalogue is held at `~/.cache/aet-held/jst-eGH.pdf` on Furnace (with `jst-eGH.txt`, decoded, since the PDF's fonts are offset by one character, and `jst-eGH.NOTE`).
- **`power.port_budgets`**: ports sharing one domain's current, each capped. `{domain, connectors, port_milliamps, milliamps, source}`.
- **Step 16d of `validate`** judges each budget by name. The domain is regulated (`PortBudgetDomain`); both caps are above 0 (`PowerValueInvalid`); the total is at most the domain's load, at which its regulator is judged (`PortBudgetOverLoad`); the connectors are named, once each, and declared (`PortBudgetConnector`); each part holds a rating (`PortBudgetUnrated`); and each port's cap is at most the rating times its contacts on the domain, and times its contacts on `GND` or the power ground. A mounting pad is no signal pin and carries nothing (`PortBudgetOverContact`).
- **Sentinel-03** states J6–J8 at 1,000 mA each and 2,000 mA together from `VDD_5V`, sourced to R3. Each port has one contact on `VDD_5V` and one on `GND_PWR`, so each cap is exactly one contact's rating, and the total is exactly the domain's 2,000 mA load.

**Why no bump (ruled (b), 07:11Z).** The key is optional and its absence is the conservative case: absent or empty, nothing is judged and nothing relaxes, and it is not written back. That is `RUL-14` as amended 2026-11-17 (`docs/architecture.md`): "a key may be optional only when its absence is the conservative case … The schema epoch's additive fields after the P4 baseline take the same shape." The precedent is the IR README's version history (`crates/aethelgard-ir/README.md`), which records eight keys added "at version 16 with no bump"; the same line now records `power.port_budgets`. Bumping would also move `fab/sentinel-01-bench/package/`'s manifest, which this WO leaves as it is.
- **The cost:** an engine older than this PR refuses a specification that uses the key, by name, as an unknown key.

**What moved.** Sentinel-03's specification bytes, so its sha256 is now `b33b8dfa…`; the three `aethelgard-hwdef` fixtures that pin it follow. Its emitted board does not: the specification's sha is in no board file, and the hash list below is identical. `readiness_4300k`'s "one milliamp is a load" case now meets the budget first (`PortBudgetOverLoad`); the test asserts that and then drops the budget.

**Tests** (`crates/aethelgard-ir/tests/port_budget_a9.rs`, 7): Sentinel-03 clean and round-tripped; absent or empty judges nothing and is not written back, and `null` is refused; a cap over one contact; the return judged as the supply is (on the unsplit board, so that a moved return crosses no tie), with `GND` counted as a ground; two contacts on each side carry twice one; the total held to the load; every other refusal by name.

**A9's reports, from B0** (`docs/roadmap.md` asks A9 for them):
- **U10's headroom (F18):** the engine's U10 F/B/In1 pour estimate is 1,532 / 1,707 / 1,848 mm² against 1,500 needed on the planted board, a margin of 32 mm² on F.Cu. F18's unbounded outline is 23 mm² short (1,477). It is the same fragility: U10's F.Cu is the binding pour in both. A9 moves no copper.
- **A `VDD_5V` drop limit is refused at U10:** `GroundSplitGateReturn: U10: sources VDD_5V, which a drop limit judges at its return pin: that pin cannot leave GND`. Unchanged by A9; Sentinel-03 states `drop_not_judged:VDD_5V`.
- **Per-port current limiting** stays the roadmap's backlog row for Scotty: the board still has no per-port limit, and F1 (7 A) at the battery is the only fuse.

### F50. The adversarial pass

Two independent reviews, each by a fresh agent that did not write the code: a read-only security change review (`clearforge-security-audit`) and an adversarial correctness review. Fixed in `4e4596bf`:
1. **A bound monitor on a rail no drop limit names had no window** (change review, medium; adversarial 4). `supplies` builds windows only inside a domain's gate, and a rail with no limit has no gate, so the binding was judged nowhere. `extract` now refuses each such binding by name (`supervisor_window_unbounded`: "… is not judged: no drop limit names `…`, so the supply gate reads no copper for it"), and refuses if the bindings cannot be read. Sentinel-03's planted bindings are both on `VDD_3V3_RF`, which has a limit, so nothing it reports moves.
2. **The cut at P assumed a clearance below the 0.5 mm relief gap** (adversarial 1). The board's clearance is bounded only to 0.2–10 mm. `tap.rs` now cuts at P only while the clearance is below `THERMAL_GAP_NM`; at a wider one nothing is cut, which can only refuse more. **Its mutant survives:** every fixture's keep-outs are drawn at 0.2 mm, and at any wider clearance the side is refused for other reasons first, with or without the guard. A fixture routed at 0.5 mm was out of proportion for a guard that only refuses. **Backlog:** F33's exemption (`tap.rs`, "unless that copper meets P") rests on the same assumption. One refusal at the specification, a clearance at or above the relief gap, would close both.
3. **A window did not state the conditions its charges rest on** (adversarial 2). The ground half charges every other domain's return at P through `others_at`, and a power-ground credit (`Other::condition`, "no off-board path joins `GND_PWR` to `GND`") can lower a charge. The window now carries them (`Window::conditions`, and `conditions` in the JSON), as the gate states its own. On the planted board each window now states two: U10's input current at PGND and `VDD_5V`'s load at J6–J8's ground pads, both entering on `GND_PWR`, the gate's own two. **Not pinned by a test:** `verify`'s JSON does not carry the windows, so CI cannot see them without widening that output; the planted `extract` (`m/b-p-final/x.json`) shows them. Its mutant is not counted below. **Backlog.**
4. **Budgets were checked one at a time** (adversarial 3): two budgets on one domain could each pass while together exceeding its load. A domain named by two budgets, or a connector in two, is now refused by name. Tested.
5. **Hardening** (change review; adversarial 6): `half_microvolts` and the window's charged sum saturate, so a half too large to hold fails the window and never wraps. Unit-tested at `u64::MAX`.

**Recorded, not changed:**
- **Ground injections the gate does not count** (adversarial 5). The `VBAT` sense divider R50/R51 (at most about 0.16 mA), the D1/R60 gate bias (about 0.12 mA) and Q1's gate return to `GND` but are no regulator's current. A battery-fed regulator whose row names no ground pin is skipped (`continue`). This code predates B and A8 reuses it. About 10 µV on Sentinel-03's windows against margins of 53 mV, but it falls short of "every domain's return counts". **Backlog.**
- **A credit within c of P is slightly adverse** (adversarial 7). Fill that meets the branch within c of P, but not at P, puts the monitor's ground between P and the zone, so it reads slightly *more* than the part. This is F33's ruled approximation, extended to fills by A5.
- **The GH rating is "1.0 A AC/DC (AWG #26)"** (adversarial 8). The wire gauge is the catalogue's condition and is carried in the cited section, not judged.
- **A mounting pad cannot be declared** (`connectors.rs` admits pins 1 to N only), so "a mounting pad carries none" holds by construction. The test that claimed to exercise it is renamed.

**Change review: 1 finding (0 blocking), 1 hardening, 4 threat-model updates.** The finding was medium and is fixed; nothing was critical or high, so no second check ran. Threat-model updates: the new optional key and its step 16d; the window's output and findings; `--expect` CLI-only and refused over MCP; `tap.rs` trusting the keep-outs, with the reader's exact match as the control.

### F51. What tier 2 caught: the test renamers did not carry the budget

`board_tier2`'s `each_size_sample_passes_every_gate_or_is_refused_by_name` failed: `validate` refused size sample 2 with `PortBudgetConnector: J6 is no declared connector`. The samples come from `common::rename::sized`, which prefixes every connector's reference and carries the new name into `power.loads` and the MCU's supply source. It did not carry it into `power.port_budgets`, which A9 added. The engine was right to refuse; the helper was wrong. The same gap was in `outline_tier1`'s `removing_one_declared_part_never_stops_a_bounded_board_fitting`, which takes each connector out with its load rows but left it in the budget, so `validate` would have refused the J6–J8 removals and the test's placement count would have fallen. That is read from the code, not measured: the fix landed before that test ran.

**Fixed in `23aea842`:** `carry_loads` in `common/rename.rs` also renames each budget's connectors, and the removal test drops a removed connector from any budget that names it. The host `gates` run (`ci/gates.sh run`, every target but the tools-only ones, `m/b-gates/run.log`) then passed all 184 targets. `outline_tier1` is a tools-only row, so the prepush ran it in the image: 13 passed, the removal test, the order-only renamings and the size samples among them. The prepush does not run `board_tier2` (it is a tools-job target, not one of the prepush's tools-only rows), so the failed test was rerun alone in the pinned image: passed in 1,296 s (`m/b-t2/board_tier2-size-rerun.out`). Its answers are the earlier stage's to the digit (`m/a1b-t2/size.out`): sizes 1-forward and 2-forward pass at 97.20 × 99.65 and 98.65 × 99.55 mm (least extract slack 10.3 and 7.9 pF), and sizes 2, 6 and 8 are refused `OutlineUnreachable`. The other 29 `board_tier2` tests passed in the tier-2 run, and the fix touches only the renamer, which no other test in that target calls.

**Why it got this far:** after A9 I ran only the suites I expected the key to touch (`port_budget_a9`, `readiness_4300k`, the IR suites, `hwdef_tier1`, `mcp_*`), not every tier-1 target. The lesson for the next builder: a new key on Sentinel-03 reaches every helper that renames or removes the references it names, so run the whole `gates` set before the long tier-2 run, not after it. The with-tools targets were then enumerated, not chosen: `grep -rlE 'feature *= *"with-tools"' crates` names 14 files (the bridge has none). Tier 2 above ran 12; the other two, `tier2_re` (3 passed) and `models_tier2` (15 passed), were run after it in the image (`m/b-t2-rest.log`). Neither reads a specification. So every with-tools target has run since A9.

### §B's findings, in `docs/process.md` §6's terms

`docs/process.md` reached `main` (#502) while this stage was building. Each finding above, in its terms:

| F | finding | where | type | recommendation | decision, and whose |
|---|---|---|---|---|---|
| F45 | A5: an outer fill does not flood an item the layer's keep-outs hold clear; both ground sides credited, both rails refused | `crates/aethelgard-eda/src/tap.rs` | built (ruled) | — | none: ruled 05:39Z, the solid-join cut accepted 07:11Z |
| F46 | A8: the supervisor window, both halves bounded from the copper or refused by name; the monitor's current at its declared 1 mA | `supply.rs`, `extract.rs` | built (ruled) | — | none: ruled 05:39Z, the 1 mA accepted 07:11Z |
| F47 | `check fill --expect` offered as a general flag | `main.rs`, `mcp.rs` | defect, fixed | — | none: ruled (i) |
| F48 | §A3b's F42 wrong twice: the 0.5 mm is KiCad's default, and it governs 66.4 mm² of F.Cu fill | §A3b, `board.rs`'s zones | correction of the builder's record | leave it (it errs safe) | none: ruled (c) |
| F49 | A9: the GH contact rating and `power.port_budgets`, no bump | `connectors.rs`, `port_budget.rs`, `power.rs`, `examples/sentinel-03.json` | built (ruled) | — | none: ruled 05:39Z and (b) 07:11Z |
| F49 | per-port current limiting: still no limit on the board | roadmap §7.1, the GH ports row | backlog | load switches per port, or the risk accepted, with A9's numbers in hand | **the owner (Scotty), now due** |
| F50 1, 3–5 | an unjudged window; unstated conditions; budgets checked one at a time; a half that could wrap | `extract.rs`, `supply.rs`, `port_budget.rs` | defects, fixed | — | none |
| F50 2 | the cut at P assumes a clearance below the 0.5 mm relief gap; guarded, its mutant survives; F33's exemption shares the assumption | `tap.rs` | limit | one refusal at the specification, a clearance at or above the relief gap, closing both | the architect: whether to order it |
| F50 3 | the window's conditions are not pinned by a test (`verify`'s JSON does not carry windows) | `supply.rs` | backlog | carry the windows into `verify`'s JSON, or pin them in an `extract` test | the architect |
| F50, recorded | ground injections the gate does not count (about 10 µV here) | `supply.rs`, predating B | limit, backlog | count the battery-side returns | the architect |
| F50, recorded | a credit within c of P is slightly adverse | `tap.rs` (F33's approximation) | limit | — | none: F33 ruled |
| F51 | the test renamers did not carry the budget; tier 2 caught it | `tests/common/rename.rs`, `outline_tier1.rs` | defect, fixed; process | run every `gates` target before tier 2 when a key reaches Sentinel-03 | none |
| reduction 5 | `tap.rs`'s `unwrap_or_default` on `sense::areas` is unreachable, unlabelled | `tap.rs` | dead path, reported | label it or remove it | the architect |

**What the stage cost.**
- **Lines:** +1,544/−119 over 30 files, of which +1,268/−118 is outside this FEEDBACK and the spike. That is under the 2,500-line ceiling, so A9 stayed in this PR.
- **Local time** (Furnace, under the suite lock):
  - the prepush ran 66 min;
  - tier 2 with tools, 4,123 s in all (`board_tier2` 1,712 s);
  - the failed size test's rerun, 1,296 s;
  - the planted `verify`, 1,097 s.
  - CI's own times are the PR's checks.
- **Disk:** below.

### Close-out

**Mutants: one per guard B adds or changes, each against the suite it lives in. 33 of 35 killed, each by a failing test and none by a compile error; 2 survive, both recorded.**

| item | mutants | killed by | survived |
|---|---|---|---|
| A5 (`tap.rs`) | no shield; no cut at P; the cut on every layer; no clearance grow; a keep-out on any layer | `monitor_tap_tier1` | — |
| A8 (`supply.rs`, `extract.rs`) | the minimum dropped; the extra term dropped; the other charges dropped; `holds` at ≥; no unbounded finding; no under-release finding; an untapped ground taken as 0; the whole load at the pins' bound; the rest at the pins' bound; the no-plane guard | the A8 unit tests, `supply_tier1` | **the no-plane guard:** every board with a binding has a `GND` plane, and the committed board is refused for no tap first |
| A9 (`port_budget.rs`, `connectors.rs`, `power.rs`, `lib.rs`) | zero caps; the total over the load; no connectors; a connector twice; an undeclared one; an SH part rated; the domain side dropped; the ground side dropped; `GND` not a ground; the cap at the rating (≥); no source; any domain; no step 16d; written back when empty | `port_budget_a9`, `readiness_4300k` | — |
| the surface | `--expect` shown | `mcp_snapshot_tier1` | — |
| the adversarial fixes | an unjudged window passed; two budgets on a domain; a connector in two budgets; a half that wraps; the cut at P at a clearance ≥ the relief gap | the A8 and A9 tests | **the clearance guard** (F50 2) |

Logs: `m/b/mut/` (A5), `m/b/mut8/run.log` (A8), `m/b/mut9/run.log` and `run2.log` (A9, the surface, the fixes).

**Hash list (the A0b rule), A3b's final source (`m/a3b-h-final`) against B's (`4e4596bf`):** every committed example's 15 output files are byte-identical, Sentinel-03's included, and `check drc` passes on each (`m/b-h-final.log`). `invalid-zero-domain` and `sentinel-02-bench-hse8` are refused as before. `INV-08` holds.

**`verify` on the bound package** (the planted board, `ci/plant-s03-bound.py`, from Sentinel-03 as committed here; `m/b-p-final`):
- `emit` 0 (55 s), then `check drc` 0;
- `extract` 1, with exactly two `monitor_untapped` findings, rail only: each is A3b's message with its ground clause gone; both windows pass (above);
- `verify` 1 (1,097 s, against A3b's 1,034 s), finding kinds `identity_not_witnessable` and `monitor_untapped`, as A3b's;
- `s03-expect.py bound` 0, as CI runs it;
- `check fill --expect` 0 (5 s).

**The `gates` packaging step, run as CI runs it** (F44's lesson): `m/a3b/pkg/step.sh`, the step taken verbatim from `ci.yml` with its one recorded change, on Furnace's host. Every crate is `ok`; `aethelgard-ir`'s 88 files include `src/port_budget.rs`, and the CLI built offline from the unpacked packages validates `sentinel-01-minimal` (`m/b/pkg.log`).

**Tier 2 with tools** (`m/b-t2.sh`, in the pinned image under the suite lock, on `4e4596bf`; per-target output in `m/b-t2/`): every with-tools target that reaches the router, in full, plus `aethelgard-eda`'s library tests.

| target | result | s |
|---|---|---|
| `aethelgard-eda` lib | 296 passed | 75 |
| `adversarial_1301_tools` | 6 passed | 40 |
| `adversarial_1302_tools` | 2 passed | 2 |
| `against_fab_tier2` | 4 passed | 361 |
| `doctor_tier1` | 17 passed | 122 |
| `four_layer_fab_tier2` | 2 passed | 324 |
| `verify_2k2_tier2` | 2 passed | 274 |
| `verify_47k_tier2` | 2 passed | 117 |
| `with_tools` | 34 passed | 97 |
| `attribute_seeded` | 11 passed | 259 |
| `twin_tier2` | 97 passed | 630 |
| `campaign_tier2` | 12 passed | 110 |
| `board_tier2` | **29 passed, 1 failed** (F51) | 1,712 |

**Prepush** (`bash ci/prepush.sh`, which takes the suite lock with `flock -o` itself; `m/b-prepush.log`): every step passed at `23aea842` (base `ce2cef21`): the host fixture tests, fmt, clippy `-D warnings` with and without `with-tools`, the shard plan, the 15 tools-only rows the change touches (`battery_sag_tier1`, `emit_tier1`, `escape_tier1`, `fanout_tier1`, `hot_plug_tier1`, `neck_tier1`, `outline_tier1`, `pin_device_refusals`, `pour_ladder_tier1`, `power_board_tier1`, `radio_tier1`, `readiness_tier1`, `supply_four_layer_tier1`, `supply_tier1`, `via_ring_tier1`), then `ci/gates.sh run`. **Route guard:** `ci/route.sh check ci/docs-tests.tsv` ok (10 rows) and `ci/test-route.sh` all passed. `cargo fmt --check` clean.

**Reduction pass (diff): −11 net · 4 duplicates removed · 0 dead paths removed · 0 protected kept · 6 findings below.** A fresh agent proposed it, read-only. I checked each proposal against the code and applied two, and the suites they touch pass.
- **Removed:** `monitor_tap_tier1`'s four whole-board fill pushes (one predating B) are one `fill` helper; `port_budget.rs`'s module doc no longer repeats the no-bump note that `lib.rs` and the README hold.
- **Findings, not applied:**
  1. Both A8 unit tests assert the 46,184 / 46,185 µV boundary, once on `holds` and once through `window_findings`. Marginal; kept.
  2. `port_budget.rs`'s ground predicate is `power.rs`'s (`GND` or the power ground). A shared helper would save nothing.
  3. The release (VIT− maximum plus typical hysteresis) is computed three times: `supply.rs` and `supervisor.rs` twice. A helper is net zero.
  4. A8's radio sum filters `radio::table()` by reference, `radio::load_ma` by domain; not one mechanism.
  5. `tap.rs`'s `unwrap_or_default` on `sense::areas` is a branch the reader makes unreachable. Unlabelled, so reported, not removed.
  6. Outside the diff: the "load rows of this domain naming this reference" idiom appears five times (`power.rs` twice, `supply.rs` three times). A helper would save about 8 lines in code B does not own.

**The disk rule.** /scratch is 21 % used (96 of 469 GiB) at the READY commit.
- **Pruned nothing a gate reads:** `m/a3-p-*`, `m/a3b-p-final`, `m/a3b-h-final`, `m/b-p-final` and `m/b-h-final` stay.
- **Removed after the PR:** my host build directories (`host-target`, 7.0 GiB; `host-target-mut9`, 3.5 GiB) and `mut9-repo`.
- **`mut-repo` (3.2 GiB)** is removed at merge, in case a CI finding needs a mutant rerun.
