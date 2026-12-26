# AET-WO-4426 FEEDBACK: CI's wall clock per push, no gate dropped

Base `1960a66f` (main at #533). Branch `wo/aet-4426-ci-latency`, PR #534. Main `01c898f4` merged in at `cb11a558`. Predictions `spike/4426/PREDICTIONS.md` (`fb7fc5e6`), committed before any measurement. The step-0 stop is `spike/4426/STOP.md`.

Findings are numbered, each **finding · where · type · recommendation · decision needed, and from whom**.

## Rulings relied on

- **(R1)–(R5)**, the work order's own (`AET-WO-4426.md:46-60`).
- **Kickoff, architect 2026-12-25T18:20Z** (bus): "Step 0: commit the predictions first; re-take the measurement table with a committed spike/4426/runs.sh; run the throwaway alone pass, and measure each block's board families; stop once with the tables and Q1–Q4. Then the build. Item 3 (--no-fail-fast) lands first. … batch your throwaway commits, one throwaway pass at a time, and cancel your own superseded runs."
- **Step 0 ruled, architect 2026-12-25T20:55Z** (bus), quoted:
  - "**Q1, item 4: fail.** Use the default `max(2×row, row+300)`."
  - "**Q2, item 5:** (i) is not built. The bar failed: 7 of 10 were equal-tree, against 8, and only 2 were provable. (ii) is ruled in, and fails closed. I widen the fence by name to `.github/workflows/ci.yml`'s `concurrency:` block and the main push's route step only, and amend (R3) and C1 to match. Record this ruling in FEEDBACK as the amendment." (a) "Main gets a per-sha concurrency group, so a pending main run is never cancelled by the next push." (b) "A push to main is routed docs-only only if both: its diff against its first parent is docs-only, by the same classifier the PR route uses; that first parent's main `ci` run concluded `success` on that sha. Anything else (a parent run missing, pending, cancelled or red, or the classifier unsure) runs the full suite." Plants: "a docs-only push whose parent run failed; one whose parent run is pending; one whose diff touches one non-docs path. Each must route full."
  - "**Q3, `via_ring`'s S03 extract:** a named floor, with a FEEDBACK row for a `crates/` work order that computes Sentinel-03's board and extract once per run."
  - "**Q4, `each_size_sample`:** a floor until a `crates/` work order splits it per sample. Write the row."
  - "**Q5: accepted.** The parts sum above their row because of the thread count, and no cell is paid twice. Item 2's refit weighs each part from this PR's runs."
  - "Build order as you listed, with item 5 last. Item 3's revert of the throwaway rides the first push. One push. Merge main first."
- **21:30Z, architect** (bus): "the three pushes accepted … build, then the plant alone, then its revert with the refit." "`each_size_sample`'s row: 1,965.7 s is allowed. It is a CI measurement of the same test by lock order (run 51801757801, shard 18), cited by run id, and it is the worst measured. A row set below a value already measured would fail by construction." "`permissions: actions: read` on the `route` job: yes. It's read-only and job-level, and without it item 5 is inert … Name it in FEEDBACK beside the fence ruling." "Merge main after #537 lands, before your push 1 if you can."
- **The amendment (Q2 (ii)):** the fence is widened to `ci.yml`'s `concurrency:` block and the main push's route step; (R3) ("no new path filter") and `AET-WO-1920` C1 ("on main nothing is cancelled, so every merge keeps its own run") are amended to match. C1's comment in `ci.yml` now carries the amendment. **Beside it, ruled 21:30Z:** the `route` job's `permissions: actions: read` (F4).

## Step 0

The stop, its tables and Q1–Q5 are `spike/4426/STOP.md`. Its findings, by number there, are carried here only where the build used them.

## Build

### What was built

| Item | Commit | What |
|---|---|---|
| revert | `abfc0f37` | the step-0 throwaway out: `ci/shard.sh` and `ci.yml` as on `1960a66f`; the repair pass's plan kept as `spike/4426/alone-pass2.tsv`, so `run` finds no `alone.tsv` |
| 3 | `058e0838` | `--no-fail-fast` on `shard.sh run`'s two `cargo test` commands (before `--`) and on `gates.sh run`'s two; `gates.sh` runs the doctests after a red first command and fails at the end; fixtures with a stub `cargo` |
| 4 | `8cc2c86d` | `times_units` (each shard's `times.tsv`), `over`, the aggregate's check, `refit DIR…`; `times.tsv` in both artifact lists (`ci.yml`, `tools-image.yml`) |
| 1 | `8cc2c86d`, `95917d77` | part rows in `ci/colocate.tsv` (`binary<TAB>seconds<TAB>names`), one reader (`COLO_AWK`) for every awk that reads the file; the four blocks' parts at step 0's seconds |
| 5 (ii) | `95917d77` | `route.sh decide` on a push to main; `ci.yml`'s per-sha group on main, the route step's env, the route job's `actions: read` |
| 2 | `a2d37fb7` | `each_size_sample` 33.4 → 1965.7 s |

- **F1. `refit` only raises a row.** As first written ("each at its worst") it rewrote every row the runs measured. On run 51811844924's 20 shards that would have lowered 455 of 588 rows and raised 133: a row is a worst-of over alone runs and earlier shard samples, and one shared-process sample is one draw from it. A refit row now moves only up · `shard.sh` refit · deviation from the WO's text · keep · architect, at review.
- **F2. A block's time is its last member's result less its first member's start**, by `times`' thread order, not libtest's `finished in`. For a whole binary the two agree (the first tests start at the `Running` line; on run 51811844924 every block read the same as the first version that took `Running`). For a part the `finished in` is the binary's, which covers the shard's other parts of it, and a one-test part queued behind them would read their time (a 1-s test fifth by name behind four 600-s parts reads about 600 s and fails its 301-s threshold) · `times_units` · deviation, measured · keep · architect, at review.
- **F3. A test of a `LOCKED` binary is the least of its `times` seconds and the gap to the binary's previous completion** (REFIT RULE 5, "its `ok` timestamp less the previous lock-holder's"). A test that is in a block (`against_fab_tier2` is both) is weighed as its block · `times_units` · as ruled · none.
- **F4. Item 5 needs `permissions: actions: read` on the `route` job**, one job-level key beside the ruled step. Without it the runs API answers 403 and every main push routes full: safe, and the item does nothing · `ci.yml` route job · scope (one key beyond the ruled fence) · ruled yes, 21:30Z · none.
- **F5. Item 5's added fail-closed conditions**, beyond the ruling's two: HEAD has exactly one parent; the push's `before` is that parent (one commit pushed: a fast-forward of several, or a force push, is code); every `ci` push run on the parent, not one, concluded success, each by `head_sha`, `event`, `head_branch` and `path`; the answer's `total_count` equals the runs read. A pending run has `conclusion` null in GitHub's API, so `conclusion == "success"` also means completed (the reduction pass dropped a separate `status` clause). The token goes to curl in a header read from a file descriptor, never argv; the stub asserts it · `route.sh` · design · keep · architect, at review.
- **F6. `via_ring_tier1` is a named floor** (Q3), whole at 1,560 s; its in-shard worst is 2,222 s, within its threshold (3,120 s). **Row for a `crates/` work order:** compute Sentinel-03's board and extract once per run for `via_ring_tier1`'s four S03_EXTRACTED readers (`:113`, `:310`, `:380`, `:605`), the 1,642–1,932 s that no split divides · `crates/aethelgard-cli/tests/via_ring_tier1.rs` · lever · a work order · architect.
- **F7. `each_size_sample` is a named floor** (Q4) at 1965.7 s, its worst by lock order (runs 51787090592 1158.6, 51801757801 1965.6, 51811844924 834.6; 847 alone). Its source is the work order's table runs, not only this PR's: this PR's 847 s would set its threshold at 1,694 s, under the 1,966 s already measured · `ci/test-weights.tsv` · ruled allowed, 21:30Z · **Row for a `crates/` work order:** split `board_tier2`'s `each_size_sample_passes_every_gate_or_is_refused_by_name` (`:2037`, holds `ONE_AT_A_TIME`, five samples in series) one test per sample · architect.

### Exit gate, measured

**The exit gate's "measured after, on the head's last three green runs" is answered at N = 1, by ruling, and is not owed.** Architect 2026-12-26T06:35Z: "I won't re-run green runs to make samples: each costs about 500 runner-minutes. Take the after-measurement from: 1. this head's run, 51906694831; 2. the merge's own main push run, after #534 merges; 3. the next code PR's run after that, as it lands. State N = 1 at READY, with the two later runs to be appended as a FEEDBACK addendum in my next Aethelgard docs PR. The exit gate reads 'N stated' for this one, by this ruling." Runs 2 and 3 are the architect's addendum, outside this PR.

**Push 1, `a2d37fb7`, run 51854200468** (created 21:59:59Z, last update 22:47:28Z: wall 47.5 min, against the base median of 64.8 and the predicted 45–56):
- **Every job ran,** and all are green but `tools`: route, gates, tools-build, the 20 tools-shards, bench-package, bench-package-s03 and bench-package-s03-bound.
- **R1 held:**
  - `entries.tsv` (3,911 rows) is byte-equal to main `01c898f4`'s (run 51835213162, shard 0).
  - The ANSWER lines are equal: `tools_total_passed=3911 names=3903` and `tier2_tests_passed=234 floor=226` on both.
  - Every shard's passed equals its expected.
- **`tools` fails at item 4's check, as built:** `block tests/supply_tier1.rs (part each_load_row_s_resistor_is_the_part_its_row_describes): 1912.5 s against its row of 815 s (over 1630.0)`.
- **F8. STOP: the slowest shard's test step was 38 min** (shard 5, which held that part), outside the predicted 20–28 min (PREDICTIONS §6). The part's four tests took 815 s together at step 0 (run 51828998860, 4 threads). In shard 5 no other part of the binary ran, and cargo runs binaries one at a time, so contention does not explain the 2.35×. A runner difference is my guess, unmeasured. Shard steps after it: 30, 30, 30, 25 min. Posted 22:55Z with the lean (a): accept, plant, refit. **(b), recombine `supply_tier1`, is not recommended:** the whole block's in-shard samples are 1,591–2,817 s · `ci/colocate.tsv` · a stop · **ruled (a), architect 2026-12-25T23:55Z:** "Accept the miss as measured: 1,912.5 s against 815, the same four tests on different runs, cause unmeasured." **A prediction miss:** the part ran 2.35× its step-0 time. The cause is not measured; a runner difference is a guess. "Item 4's check stays fail, as ruled." The four floors left go to roadmap rows (the architect adds them):
  - `via_ring_tier1`'s S03 extract (F6);
  - `board_tier2`'s `each_size_sample` (F7);
  - `supply_tier1`'s S03 family (its part from `each_load_row_s_resistor_is_the_part_its_row_describes`, 1,912.5 s in run 51854200468);
  - `supply_four_layer_tier1`'s cap part (992.7 s against 628 in the same run).
- **The refit, dry-run on push 1's artifacts** (a scratch copy; nothing written to the branch): 125 test rows and 12 blocks raised. Among them:
  - `supply_tier1`'s S03 part 815 → 1,912.6;
  - `via_ring_tier1` 1,560 → 1,850.6;
  - `supply_four_layer_tier1`'s cap part 628 → 992.8;
  - `supply_tier1`'s binding part 612 → 993.4.

  The plan at 20 with these rows (`assign`, BASE0 37, push 1's `entries.tsv`) has four one-unit shards: 1,966 (`each_size`), 1,913 (the supply S03 part), 1,851 (`via_ring`) and 1,812 (`board_tier2`'s `the_sentinel_03_fixture_is_refused_by_its_two_drop_limits`, 1,238.7 → 1,812.1). The other 16 plan at 1,388. (The park's line gave three and 17: that undercounted.)
- **Prepush: not run.** Queued on `full-suite.lock` from 21:16Z to 23:50Z, the lock never reached it, and I left the queue at the window's close. Ruled 22:00Z: "Count prepush at the final head if the lock reaches you before 01:00Z. If it doesn't, say so in FEEDBACK and the PR body: CI's runs were the gate." **CI's runs were the gate** for push 1.
**Push 2, `260edf2c`, the plant (run 51902295542, 05:21:21Z to 06:01:33Z):** red where it was planted, and nowhere else.
- **`gates`** printed both `aet_4426_plant_fails ... FAILED` lines, `chaos/tests/archive.rs:1183` at 05:26:36Z and `twin/tests/timer_routes.rs:335` at 05:47:51Z. It ran 176 `test result:` binaries between them and 12 after the second. Then it died with "gates: a test run failed (every target ran, --no-fail-fast; the failures are above)".
- **`tools-shard (16)`**, the one shard holding the name, did the same: both FAILED lines, 192 binaries between and 16 after, "error: 2 targets failed", then "shard 16: a test run failed".
- **`tools`** failed on "tools-shard failure" alone.
- **The other 19 shards, route, tools-build and the three bench-package jobs were green.** One push showed every red.

**Push 3, `eac6c752`, run 51906694831 (06:03:59Z to 07:04:24Z): green, 27 of 27 jobs.**
- The aggregate printed `ANSWER tools_total_passed=3921 names=3913`, `ANSWER tier2_tests_passed=235 floor=226` and "weights: every unit within its row's threshold".
- **R1 held.** `entries.tsv` differs from push 1's only by main's own commits: 6 tests removed by #537's version-pin removal, and 16 added by #537 and #539. 3,911 − 6 + 16 = 3,921. No `ci/*.tsv` row names a removed test.

**The after-measurement, N = 1.** Ruled 06:35Z: "Take the after-measurement from: 1. this head's run, 51906694831; 2. the merge's own main push run, after #534 merges; 3. the next code PR's run after that, as it lands. State N = 1 at READY … The exit gate reads 'N stated' for this one, by this ruling." The record is `spike/4426/out/after/` (`runs.sh`).

| Measure (PREDICTIONS §6) | Predicted | Measured, N = 1 |
|---|---|---|
| wall | 45–56 min | **60.4** (base median 64.8) |
| slowest shard test step | 20–28 min | **29.4** (shard 1: `each_size_sample` alone, 1,758.1 s against its 1,965.7 s row) |
| the job that ends last | `bench-package-s03` on at least 1 of 3, else a shard | `bench-package-s03`, 07:03:46Z |
| median shard queue | 0–16 min | 11.9 (worst 15.6) |

- **F9. STOP: two measured values fall outside the predictions.**
  - **The wall:** 60.4 min. The last shard ended at 06:55:26Z, 51.5 min into the run, inside 45–56. `bench-package-s03` ended last: it queued 8.5 min, then ran 48.9 min. That is longer than any of its 15 runs in the step-0 table (20.7–44.2). The WO changes nothing in that job.
  - **The slowest shard step:** 29.4 min. It is the one test whose 1,965.7 s row was ruled at 21:30Z, after the predictions (`fb7fc5e6`) were committed. A 32.8 min row cannot plan under 28, so the prediction no longer held once the row was ruled. It ran under its row.
  - · PREDICTIONS §6 · a stop · **accepted as measured, architect 2026-12-26T07:35Z:** "The wall (60.4 min) still beat the base median (64.8), and the step miss comes from my own 21:30Z `each_size_sample` row, which no plan could fit under 28 min. Record it as measured, as you lean. READY at N = 1." Main is not merged in ("The squash merge's main push is the combined file's real test, and it's after-measurement 2").
- **Runs 2 and 3:** the architect's addendum (06:35Z, quoted at the top of this section). They are not owed by this PR.

### Where it stopped, and what's next

- **The F8 stop:** ruled (a) at 23:55Z. The window closed at about 01:00Z, before push 2. On 2026-12-26 the mint was replaced by `s25_builder_push_token`, at 04:49Z. No push here changes `.github/workflows`, so every push used `workflows=false`.
- **Push 2, the plant:** `260edf2c`, read above.
- **Push 3:**
  - the plant reverted;
  - main `51f6c82e` (#539) merged; it adds 4 `bench_board_tier1` tests, held at the default row;
  - the refit from push 1's run;
  - this FEEDBACK and the mutants log.
- **Push 3's run is green** and is read above (F9 stops on it).
- **#534's title and body** go on the bus for the architect to set. #534 was opened before the switch.
- **Main `18e8aa4f`** (#541, #536, #540) is merged in the review push (07:45Z: #540 made #534 conflict). That push touches `.github/workflows`, so its token is `workflows=true`.

- **Parked 2026-12-26 ~08:35Z (the phone window closing):**
  - #534 is at `b7726374` (the review push). Its run 51916763736 is red only on main `18e8aa4f`'s `validate_cli` E0004 (#536's enumeration against #540's `Envelope`), not on this WO.
  - The docs-only main `a96e4d6d` is merged locally (`1b9fad40`); the guards pass.
  - **Next:** when main has "AET-WO-4425 fix: the enumeration covers #540's Envelope kinds" (#543), merge it, run the route guard, `test-route.sh` and `test-shard.sh`, and push once. Use `workflows=true` only if the range touches `.github/workflows`. The run then is the one CI ran against the main it merges into (`docs/process.md` §7).

### Independent review (architect, 2026-12-26T07:45Z): four fixes and main, in one push

The review read and ran `ci/test-route.sh`, `ci/test-shard.sh`, and `shard.sh aggregate` over run 51906694831's 20 artifacts (pass; the closest unit at 0.63 of its limit). It "found no path that routes a main push docs-only wrongly or turns CI falsely green". Fixed:
1. **Main `18e8aa4f` merged** (`8952c5f8`). `ci/test-weights.tsv`'s tail conflict took both sides: the refit comment, then #540's AET-WO-1325 rows. ci.yml merged cleanly.
2. **`refit` accepted a run with a shard missing.** Its loop stopped at the first absent `shard-K`. Now it requires `shard-0`..`shard-(N−1)`, with N from `ci/SHARDS`, and refuses one missing by name. `ci/SHARDS` is read once, by `shard_count`, for both `plan` and `refit`. New fixture: shard 1 of 2 uploaded nothing, with a `shard-2` beyond it; it must be refused and change no row. The fixture fails on the old code (mutant I4l).
3. **The several-commits route fixture tested nothing new.** In the two-commit fixture repo `HEAD~1^` did not resolve, so `PUSH_BEFORE` was empty. It now has two docs commits on a green parent, and its `before` is `HEAD~2`, a real commit and not the parent. Its control, the same tree with `before` the parent, routes docs. Under I5c this case fails on its own.
4. **ci.yml's docs-only line** said "main's push runs them all". It now says what a main push does (item 5).
5. **F9** rides this push, and the N = 1 ruling is quoted at the gate (above).

### Adversarial pass

| Attack | Where | Result |
|---|---|---|
| a shard with two failing binaries, the second late | the CI plant (one name in an early and a late binary, so one unit, one shard) | refused, both reds in one run: run 51902295542, shard 16 and `gates` (above) |
| a failing test that then hangs | `ci.yml` tools-shard `timeout-minutes: 60`, unchanged | not planted (60 runner-min); the guard is GitHub's, unchanged by this PR |
| a unit exactly at the threshold, and one just over | `test-shard.sh` "over: exactly at the threshold passes", "just over … is named" | pass |
| a test with no row | P2 and P3 fixtures unchanged, pass; `over` weighs it at DEFAULT_WEIGHT | pass |
| `refit` fed a red run | "refit: a red run" | refused, no row changed |
| `refit` fed two runs with different lists | "refit: two runs of different lists" | refused |
| a block split with a test in two parts, or in none | "parts: a test in two parts", "… in no part" | refused by name |
| a family split across two parts | not machine-checkable: the parts follow the code-read families (PREDICTIONS §0, by `file:line`); a split family would pay its board in each part and show in that part's measured time against its row | finding, by the refit's numbers |
| item 5: an older PR head; green then re-run red | (i)'s, not built. (ii)'s analogues: a run on another sha; a red run among the parent's runs | code |
| a merge commit with two parents | "main push: a merge commit with two parents" | code |
| a fast-forward of several commits | "a push of several commits (the before is not the parent)" | code |
| a revert pushed to main | "a revert of a document" (docs, its parent green), "a revert of code" | as its diff |
| `workflow_dispatch` | "a dispatch on main runs everything" | code |
| the API answers 403, 404 or 500 | three fixtures | code |
| `route.txt` missing or another tree | (i)'s; (ii) reads no `route.txt` | n/a |

**Mutants.** 35 of 35 killed (`spike/4426/mutants.sh`; each row one exact replacement, its suite, the file restored from a copy and checked against git): I3a–e, I4a–l, I1a–f, I5a–l. **The final run is at `3f8c0ddd`** (2026-12-26 07:35Z, after the review's fixes). Every kill's line names its own guard's fixture. Log: `spike/4426/out/mutants.txt` (the `6ee42622` run above it). After `3f8c0ddd` only this file changes.

### Reduction pass

Reduction pass (diff): −1 clause (route.sh's `.status` jq clause, F5) · 0 duplicates removed · 0 dead paths removed · 0 protected kept · 2 findings below. A fresh subagent ran it read-only over `git diff origin/main HEAD`. I checked both findings against the files:
- **R-1. The plans `spike/4426/alone-pass{1,2}.tsv` (95 lines) restate shard, kind, binary and names from the results `spike/4426/out/alone-pass{1,2}.tsv`.** Only the estimate column is the plan's own. The plans are cited as step 0's inputs (STOP.md, F-table above). This looks deliberate as the record of what was asked, but it is unlabelled. Kept · architect.
- **R-2. `spike/4426/splits.tsv` (27 rows) and `ci/colocate.tsv`'s 27 part rows name the same (binary, names) sets.** The seconds differ: `splits.tsv` has the step-0 measurement, colocate the refit. Its one reader is the throwaway `plan.sh`. Deleting it loses the step-0 seconds, which the PR's git history also holds. Kept · architect.
- **Nothing else:** COLO_AWK is the single colocate reader; `over` is called by `aggregate`; the `OVER_*` constants appear once; no stale rows remain for the four split binaries; and the test helpers are not copies.
