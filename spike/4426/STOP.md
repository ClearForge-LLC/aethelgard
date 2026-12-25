# AET-WO-4426 step 0: the stop

Base: `main` 1960a66f. Branch `wo/aet-4426-ci-latency`, PR #534. Predictions: `spike/4426/PREDICTIONS.md` (fb7fc5e6), committed before any measurement. Each figure below is set against its prediction, and a miss is marked **missed**.

## 1. The table, re-taken (`spike/4426/runs.sh`, `spike/4426/out/table/`)

The sample is 24 runs:
- `ci`: the last 10 completed pull-request runs (7 code, 3 docs) and the last 10 completed main-push runs (8 code, 2 with no job started);
- `tools-image`: the 4 runs among them (3 code).

| Figure | Measured | Predicted | |
|---|---|---|---|
| Wall, green code `ci` run (10 runs) | 43–98 min, median 64.8, mean 66.4 | 45–76, median 57–65 | range **missed** (98 and 82.8). Median held. |
| What ends last, the aggregating `tools` job aside | a shard on 9 of 10, `bench-package-s03` on 1 | a shard on at least 8 of 10 | held |
| The slowest shard's test step | 26.3–48.2 min | 30–50 | **missed** low (26.3, on run 51749921396) |
| The median shard's test step | 13.9–15.4 min | 12–16 | held |
| Their ratio | 1.76–3.33 | 2.0–3.6 | **missed** low (1.76, the same run) |
| `tools-build` | 5.0–7.4 min | 5–7.5 | held |
| The median shard's queue in a run | 0.1–14.7 min, median of runs 3.8, mean 5.3 | 0–16, median 1–4 | held, its median just inside |
| The worst single shard's queue | 21.6 min (`ci`, green); 29.3 on the red run 51778407994 | 10–30 | held |
| Most jobs waiting at once (this repository) | 40, at 2026-12-25T12:58:57Z | 20–45 | held |
| Most jobs running at once | 45, at 15:11:49Z | 30–50 | held |
| Docs-only runs | 3 of 20 `ci` runs | 0–3 | held |
| `tools-image` green code runs | wall 57.8–75 min. Slowest shard step 29.8–45.4, median 14–14.7. Shard queue median 12.8 | not predicted separately | the same shards in the proposed image (R2) |

Why the range missed:
- **Run 51749921396** (main 1d0a6d39, a docs-only merge) took 98 min. Its slowest shard's step was only 26.3 min. Its `tools-build` queued 10.1 min, and shard 18 queued 16.4 min and ended at 97.1 min.
- **Run 51742924786** (82.8 min) had a shard queue median of 13.3 min, and shard 18's step took 48.0 min.

So on these runs the queue, not the plan, set the wall. The queue is what item 5 and the docs-merge finding below act on.

By index, the slowest shard of the 15 code `ci` runs was 18 on 7, 1 on 4, 3 on 2, and 2 and 11 on one each. The 15 include the 2 red and the 3 cancelled code runs. On the 10 green ones it was 18 on 6, 1 on 3 and 3 on 1. Shard 18 holds `each_size_sample` (its 33.4-s row).

## 2. The throwaway alone pass (REFIT RULE 1)

- **The pass:** run 51828998860, head 75cd7649. Each shard ran only its rows of `spike/4426/alone-pass1.tsv`: 85 invocations with `run`'s own cargo arguments. Times are each binary's libtest `finished in` (`spike/4426/alone-times.sh`, `spike/4426/out/alone-pass1.tsv`).
- **The cost:** the 20 shards took 406 runner-minutes; the slowest job took 51 min. Predicted 400–750, every shard under 50: **missed** by one minute, on shard 17, which held `via_ring_tier1`'s extract alone.
- **Five invocations lost:** my throwaway leaked file descriptor 63 into cargo. It read the plan through a process substitution, and the CLI refuses a tool call that inherits a descriptor (B2: `SandboxUnavailable`, `descriptors`). The five are `each_size_sample`, three `twin_tier2` tests and `supply_four_layer_tier1` `a_placed_power_ground_…`. They are not read as times.
  - `SandboxUnavailable` appears only in the five failed tests' logs. Every passing test asserts its outcome by name, so a refusal would have failed it. I checked the two fastest against their predictions: `radio_planted…` asserts kind and `id` `U30` per case, and `a_declared_pair…` asserts exit 0 and each verdict. Their times stand.
  - The repair pass (e18b1b50, run 51836948171) re-runs the five, with the plan read before the loop. It also takes a second sample of `via_ring_tier1`'s extract, alone and as its family.
  - **The repair pass:** all seven passed. Its log lists the shell's descriptors 0–2 alone. Its shards took 126 runner-minutes, the slowest 34 min (`spike/4426/out/alone-pass2.tsv`).

| Block (row today; in-shard worst in the WO's table) | Alone, the heaviest | Family in one process | Tests under 1 s |
|---|---|---|---|
| `supply_tier1` (1,857; 2,817) | `sentinel_03_on_rule_sized_vias_bounds_every_return` 771; `a_binding_the_copper_does_not_tap…` 612; `a_via_pad_the_worst_hole…` 587; `a_limit_on_a_domain…` 290; `each_input_the_gate_reads…` 273 | S03_BOARD's four: **815** | 2 |
| `via_ring_tier1` (1,560; 2,221) | `sentinel_03_s_extract_is_what_its_expectation_states` **1,932**; `…_judged_by_extract_alone` 1,674; `a_board_no_rung_fits…` 505 | S03_EMITTED and S03_EXTRACTED's four: **1,642** | 4 |
| `outline_tier1` (1,821; 2,029) | `a_turned_imu_is_compacted_whole…` 711; `the_forward_turn…` 453; `the_fixture_fits…` 431; `each_size_sample_places…` 203 | EMITTED's four: **764** | 5 |
| `pour_ladder_tier1` (1,125) | `a_need_no_step_clears…` 674; `sentinel_03_needs_a_later_step…` 237; `a_board_with_no_buck…` 20 | none (no cell) | 0 |
| `supply_four_layer_tier1` (1,133) | `a_member_left_on_gnd…` 627; `a_port_on_both_grounds…` 483; `a_fanout_cap…` 457; `a_placed_power_ground…` 497 (repair pass) | S024L's four: **348** | 2 |
| `readiness_tier1` (385; 563) | `the_bound_board_carries…` 391; `every_fill_zone…` 357; 9 more emit tests at 170–317 | the emit group's 11: **600**; the spec-only 13: 0.05 | 14 |
| `board_tier2` `each_size_sample` (33.4; lock order 835–1,966) | **847** (repair pass, EPYC 9V45; the first pass reached 385.6 s before the refusal) | — | |
| `emit_tier1` `every_motor_net…` (81.8; 308) | 279 | | |
| `hot_plug_tier1` `the_declared_bulk_capacitor…` (123.9; 342) | 326 | | |
| `board_tier2` `radio_planted_boards…` (66.4; 142) | 41 | | |
| `twin_tier2` `battery_sag::sentinel_03_s_campaign…` (414.5; 614) | 626 (repair pass) | | |
| `twin_tier2` `m1_a_core_that_slept_without…` (9.8; 108), `the_serial_dshot_9600…` (4.7; 48) | 11.7, 7.6 (repair pass) | | |

Against the predictions, `spike/4426/PREDICTIONS.md` §2 and §3:
- **Missed**, the heaviest test of each block:
  - `supply_tier1`: predicted `each_input_the_gate_reads…` at 700–1,600 s. It took 273, and the heaviest was the via test, at 771.
  - `outline_tier1`: predicted `each_size_sample_places…` at 600–1,500. It took 203, and the heaviest was `a_turned_imu…`, at 711.
  - `via_ring_tier1`: predicted `each_input_the_ring_rule_needs…` at 400–1,200. It took 0.13, because it refuses before any emit.
- **Missed**, the class ranges:
  - The private-emit tests of `supply_tier1` (35–612 against 150–600) and `via_ring_tier1` (0.06–505 against 150–500): several refusal tests stop before their emit.
  - `readiness_tier1`'s emit group: 170–391 against 60–250.
  - `outline_tier1`'s EMITTED readers: 279–431, inside 150–500. Held.
  - `pour_ladder_tier1`: 20–674 against 250–700. `a_board_with_no_buck…` takes 20 s.
- **Missed**, the families:
  - `via_ring_tier1` 1,642 against 300–1,000.
  - `readiness_tier1`'s emit group 600 against 200–600, at its edge.
  - `outline_tier1` 764 against 200–700: **missed** high.
  - Held: `supply_tier1` 815 (600–1,500), `supply_four_layer_tier1` 348 (300–1,100), the spec-only group (under 60).
- The over-rows, alone:
  - Held: `each_size_sample` 847 (800–2,000), `battery_sag` 626 (400–650), `m1_…` 11.7 (10–110), `dshot` 7.6 (5–50), `emit_tier1` 279 (80–320), `hot_plug_tier1` 326 (120–350).
  - **Missed:** `radio_planted…` 41 (66–150), and `supply_four_layer_tier1` `a_placed_power_ground…` 497 (100–400).
- **Missed, the main one: a family past 25 min.** Predicted none. `via_ring_tier1`'s S03 extract family took 1,642 s in one process, its first test alone 1,932, and the block in-shard up to 2,221. **This family's board is the floor** (Q3). Its cost is one `extract` of Sentinel-03's emitted board, which no split can divide.

## 3. The split each block's numbers support (`spike/4426/splits.tsv`)

The parts below come from the families (§0 of PREDICTIONS, by `file:line`). Each part pays only its own cells: no cell is read by two parts.

| Block | Split | Largest part | Kept whole because |
|---|---|---|---|
| `supply_tier1` | S03_BOARD's 4 as one part; the other 7 tests each on their own row | 815 s | — |
| `outline_tier1` | EMITTED's 4 as one part; the other 9 on their own rows | 764 s | — |
| `pour_ladder_tier1` | each of its 3 tests on its own row (it has no cell) | 674 s | — |
| `supply_four_layer_tier1` | S024L's 4 as one part; the other 5 on their own rows | 628 s | — |
| `via_ring_tier1` | **whole** | 1,642–2,221 s | its S03 extract family is the block (Q3). Splitting off 6 tests saves at most 505 s, and the family alone passes 25 min. |
| `readiness_tier1` | **whole** | 385–601 s | not a floor. Its emit group is the block, and its spec-only group costs 0.05 s. |

**A stop condition, on these numbers.** The parts sum to more seconds than the block's row:

| Block | Parts summed | The block's row (in-shard worst) | Excess over the row | The board's cost alone |
|---|---|---|---|---|
| `supply_tier1` | 2,399 | 1,857 (2,817) | 542 | 171, `each_load_row…` (reads S03_BOARD, no other work) |
| `outline_tier1` | 2,151 | 1,821 (2,029) | 330 | 279, `the_fixture_places…` (reads EMITTED only) |
| `supply_four_layer_tier1` | 1,956 | 1,133 | 823 | 172, `a_drop_over_its_limit…` |
| `pour_ladder_tier1` | 932 | 1,125 | −193 | none |

So "parts sum to more than the block by more than its board's cost" holds for three of the four blocks. It is not a cell paid twice: no part reads another part's cell. It is the thread count.
- A single test was timed alone on one libtest thread.
- The block's row is its tests running four at a time in one process.

So the excess is the overlap the block got and the parts, timed one by one, did not. In a normal shard a part runs beside its shard's other tests, so its in-shard time is unmeasured until the build's runs refit it (item 2, rule 5).

Against the block's in-shard worst, the parts sum is lower for `supply_tier1` (2,399 against 2,817) and close for `outline_tier1` (2,151 against 2,029). Each extra part also costs nothing in jobs: the shard count stays 20 (R4). **I stopped here as the condition says, and ask whether this excess is accepted** (Q5, below).

## 4. The plan (`spike/4426/plan.sh`, `spike/4426/cap.sh`)

Entries are run 51811844924's (main 1b6ac846; 1960a66f changed no test). Planned seconds, BASE0 37, `LOCKED` as `shard.sh`:

| Weights | N | Slowest shard (unit) | Mean shard |
|---|---|---|---|
| today's rows, no split | 16 / 20 / 24 | 1,857 (`supply_tier1`) at each | 1,390 / 1,112 / 927 |
| the split, other rows today's | 16 / 20 / 24 | 1,560 (`via_ring_tier1`) at each | 1,484 / 1,188 / 989 |
| today's rows, stale rows at their measured worst (`spike/4426/rows-worst.tsv`: `supply_tier1` 2,817, `outline_tier1` 2,029, `via_ring_tier1` 2,222, …) | 16 / 20 / 24 | 2,817 (`supply_tier1`), then 2,222, 2,029, 1,966 | 1,693 / 1,355 / 1,129 |
| the split, and stale rows at their worst | 16 / 20 / 24 | 2,222 (`via_ring_tier1`), then 1,966 (`each_size_sample`) | 1,714 / 1,371 / 1,143 |

At their worst, the split takes the slowest shard from 2,817 s to 2,222 s (47 to 37 min) for 16 s more on the mean shard (1,355 to 1,371). The floors are then `via_ring_tier1` (Q3) and `each_size_sample` (Q4) at every count, so the count does not move the wall. (R4) holds, `ci/SHARDS` staying 20, **while those two floors stand**.

At 20 shards, with the split and the worst rows, every other shard plans at 1,291 s (21.5 min). That is the worst-of every row, not a run; today's 965-s plan runs a median shard of 13.9–15.4 min.

**The cap model** (the work order's, over the 10 green code runs in `spike/4426/out/table/`): each tools shard's test step capped, the queue, prefix and every other job kept.

| Cap | Mean wall | Median |
|---|---|---|
| none (measured) | 66.1 min | 64.7 |
| 37 min (the floors at their worst, 2,222 s) | 62.2 | 62.3 |
| 33 min (`each_size_sample`'s worst) | 60.5 | 60.4 |
| 30 | 58.7 | 57.4 |
| 25 | 55.5 | 52.4 |
| 20 | 53.3 | 49.9 |
| 15 | 50.9 | 47.4 |

**Missed:** the modelled wall at 20 was predicted at 49–55 min. With the two floors left, items 1 and 2 model at 60.5–62.2: **about 4–6 min a push.** The WO's 10–14 min needs Q3 and Q4's `crates/` work, which brings the floors under 25 or 20 min.

## 5. Item 5 (Q2): `spike/4426/merges.sh`, `spike/4426/out/merges.tsv`

Over the last 10 merges to main (de3c4adb … 1960a66f):

| Figure | Measured | Predicted | |
|---|---|---|---|
| Squash tree equal to the tree the PR's last green run tested | 7 of 10 | 8–10 | **missed** |
| … of those, after a full code run (tools-build and every shard ran) | 2: #530 ea1cbb7e and #531 1b6ac846 | not predicted | **not covered**: the predictions did not separate docs-only PR runs |
| … after a docs-only PR run (no shard ran) | 5: #533, #529, #528, #525, #524 | — | |
| Main runs cancelled while pending (no main run of their own) | 2: 51cd4078 (#519) and dac6d4d8 (#528) | 1–3 | held |
| `git merge-tree` of the tested base and the PR head, against GitHub's own merge commit's tree | equal on all 10 | not predicted | the model the decision would use reproduces GitHub's merge |

The three unequal merges (#526, #519, #523) were each merged after main moved past the base their last run tested. Item 5 runs every job for them, as designed.

A docs-only PR run proves only `ci/docs-tests.tsv`'s tests. It cannot stand in for main's full run: if it did, the code it carries would rest on its base's main run, and that run may itself have been cancelled while pending (#519's was). So under (R1), **item 5 as written would have proven 2 of the 10 merges**, about 1,000 runner-minutes and 54 jobs in 10 merges, against the work order's expected 500 runner-minutes and 27 jobs per merge.

The larger pool is the docs merges. **Six of the 10 merges were docs-only PRs**: #533, #529, #528, #526, #525 and #524. Five of them are equal-tree; #526 is not.
- Five ran a full main run: 57.7, 55.2, 68.7, 98.0 and 82.8 min.
- #528's was cancelled while pending.
- In 1 of the 6 (1960a66f, #533), the first parent's main run had finished green before the docs merge's run was created. For the other five, the parent was still running, or had been cancelled while pending. A docs-class main run is safe only if the parent's code is certain to get its own run. Under today's concurrency group (`ci-${{ github.ref }}`), a pending main run is replaced by the next push, so that certainty does not hold.

**(ii), offered, not built:**
- Give each main push its own concurrency group (`ci-${{ github.sha }}` on main). No main run is then lost while pending; today the sample lost 2 of 10.
- Let `route` classify a push to main against its first parent with the existing docs-only classifier.

A docs-only squash would then run `gates`' docs path. Its code would be proven by its parent's main run, which (ii)'s first half guarantees exists. In this sample, today's 10 merges ran 8 full main runs. Under (ii) they would run 4, one for each code merge (#531, #530, #519, #523), plus 6 docs runs: the 2 lost runs come back, and 5 full runs become docs runs. Under (i) they would run 6.

Two of (ii)'s changes are outside this work order's fence:
- The `concurrency` block is not one of the four jobs.
- (R3) says "no new path filter". This would be the existing filter on a new event.

So (ii) is for the architect.

**The design, if (i) is ruled** (on `push` to `main` only; every other event and every failure is `code`):
1. `HEAD` has exactly one parent.
2. `commits/{HEAD}/pulls` returns exactly one pull request with `merged_at` set and `merge_commit_sha == HEAD`. Call its `head.sha` H.
3. `actions/workflows/ci.yml/runs?event=pull_request&head_sha=H`: the newest run by `created_at` is `completed` with conclusion `success`. The run object carries its latest attempt, so a green run re-run red reads red.
4. That run's `route` artifact holds `route.txt`. This is new: the `route` job keeps it, with new lines `head=`, `base=`, `merge=` and `tree=` written by `route.sh decide` on `pull_request`. It must say `class=code`, `head=H` and `tree=` equal to `HEAD^{tree}`.
5. Then `class=proven`, and the step prints `ANSWER proven_by=<run id> tree=<sha>`.
   - `tools-build`, `tools-shard` and the three bench jobs keep `if: …class == 'code'`, so they skip.
   - `gates` runs as on `code`.
   - `tools` reports the proof and passes without aggregating.

Any HTTP status but 200, a missing artifact, or an unparsable line is `code`. Permissions are `actions: read` (runs, jobs, artifacts) and `pull-requests: read` (`commits/{sha}/pulls`), on `route` alone.

## 6. The questions

- **Q1, item 4's check: fail or report?**
  - **Recommendation: fail.**
  - The default threshold is `measured > max(2 × row, row + 300 s)`, and the remedy is one command (`shard.sh refit`).
  - On the WO's table, it would have failed only `each_size_sample`: 33.4 against 835–1,966, past its 333.4-s threshold.
  - It would have passed every other over-row, because the `row + 300 s` term sets the threshold for a small row:
    - `emit_tier1` `every_motor_net…`: 81.8 against 308, threshold 381.8;
    - `hot_plug_tier1`: 123.9 against 342, threshold 423.9;
    - `twin_tier2` `m1_…`: 9.8 against 108, threshold 309.8;
    - `readiness_tier1`: 385 against 563, threshold 770;
    - `battery_sag`: 414.5 against 614, threshold 829.
  - **The `+ 300 s` term is what keeps a fast test's noise from failing a run.** It also lets an 11× miss on a 10-s row through. Those rows still plan within 300 s of their time, so the plan's floor does not move.
- **Q2, item 5: is it built?**
  - **Measured:** 7 of the last 10 merges (de3c4adb … 1960a66f) are equal-tree, but **only 2** of them were proven by a full code run. The other five were docs-only PRs, whose runs ran no shard.
  - The recommendation's own bar ("at least 8 of the 10 equal-tree") is **not met**.
  - **Recommendation: do not build (i) in this PR.** It saves about 2 main runs in 10.
  - (ii), §5, is the larger lever: 8 full main runs in 10 merges become 4, with the 2 runs lost while pending restored. It needs the `concurrency` block and the push routing, which are outside this fence and against (R3) as written. If you rule (ii) in, widen the fence by name; I would build it as item 5, with (i)'s fixtures and the same fail-closed rule.
- **Q3, a family past 25 min: `via_ring_tier1`'s S03 extract.**
  - Two samples each. In one process it took 1,642 s (Xeon 8573C) and 1,002 s (EPYC 9V74). Its first test alone took 1,932 and 1,910 (both 8573C). The block ran 1,346–2,221 s in-shard.
  - So the family passes 25 min on the 8573C, in one sample, and not on the 9V74, in one sample. The runner it lands on, not the split, decides which.
  - **Recommendation: a named floor, and a FEEDBACK row for a `crates/` work order** that computes Sentinel-03's board, and its extract, once per run. `supply_tier1`, `via_ring_tier1`, `readiness_tier1`, `pour_ladder_tier1` and `board_tier2` each emit Sentinel-03 in their own processes today.
  - With both floors under 25 min, the cap model gives a mean wall of 55.5 min. That is an upper bound on the gain: the model holds every other shard at today's times, and the split and refit plan them at up to 1,291 s (21.5 min). So the 20- and 15-min rows are out of reach at 20 shards.
- **Q4, `each_size_sample`: split, or a floor?**
  - Alone it took **847 s** (the repair pass, EPYC 9V45). In-shard, by lock order, it took 835–1,966 s, its own time while it held `ONE_AT_A_TIME`, beside the shard's other tests on four cores.
  - It runs its five samples one after another. Alone it is under 25 min; in-shard on a slow runner it is not.
  - **Recommendation: split it into one test per sample, in a `crates/` work order** (five samples, about a fifth each). It keeps a named floor until then.
- **Q5 (new, from the stop condition in §3): is the split accepted on these numbers?**
  - The parts sum above the block's row by more than the board's cost in three blocks.
  - The reason is the thread count, not a cell paid twice: no part reads another part's cell.
  - **Recommendation: accept.** The jobs stay 20, and item 2's refit then weighs each part at its worst in-shard time from this PR's runs (rule 5). If a part's in-shard time makes the plan worse than the block's, the plant fixture and the refit show it before READY.

## 7. The build, after the ruling

Each item is one commit, in the work order's order.

1. **Item 3** (`--no-fail-fast`), first.
   - Both `cargo test` commands in `shard.sh run`.
   - `gates.sh run`'s two, the doc tests running after a failed first command.
   - Fixtures in `test-shard.sh`, and a stub-cargo test for `gates.sh`.
   - Then its CI plant: one throwaway commit with a failing early test, reverted, its run cited.
2. **Item 4.**
   - `run` writes `times.tsv`: per test by `times`, lock order for `LOCKED`, and each block's `finished in`. It is kept as an artifact in both workflows.
   - `shard.sh refit DIR…` writes each row at its worst, rounded up to 0.1 s, refusing a red run or a different `entries.tsv`.
   - `aggregate` checks every weighed unit against its row, by Q1's ruling.
   - With its fixtures and three mutants.
3. **Item 2:** the refit rows, written by `refit` from this PR's runs.
4. **Item 1:** `colocate.tsv` gains part rows. Each is `binary<TAB>seconds<TAB>names`, with one test in exactly one part, a test of a split binary in no part and with no row refused by name, and each part weighed with its board. `assign`, the guard and the fixtures change with it; the four blocks are split as §3.
5. **Item 5,** only as Q2 rules.

**Ceiling:** I estimate 1,100–1,500 counted lines without item 5, and 1,500–1,900 with (ii).

## 8. Since the base

Main moved while step 0 ran: #527 (b861026c), #532 (17bf970f) and #535 (01c898f4). `merges.sh` over those three is in `spike/4426/out/merges-01c898f4.tsv`.
- Two are code merges made after main moved past their tested base, so they are unequal.
- One is a docs merge (#535), equal-tree.
- #527's main run was cancelled while pending.

The stop's sample stays de3c4adb … 1960a66f. Main is merged into this branch at the build, before the PR's measurements.
