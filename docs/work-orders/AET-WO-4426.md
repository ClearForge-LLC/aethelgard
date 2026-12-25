# AET-WO-4426: CI's wall clock per push, cut without weakening a gate. Every red in one push, the floors measured and split where a split pays, the weights held to what the runs measure, and a merge's main run not repeating a proof its pull request already made

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** `main` at the merge of the docs PR that adds this file. Pin its sha in the FEEDBACK's first line.
**Branch:** `wo/aet-4426-ci-latency`.
**Author:** Claude (architect) · **Builder:** `aet5100`. Strong tier, with a full adversarial pass and a reduction pass.
**Phase:** P4, CI. **Written 2026-12-25.**
**Cadence:** step 0 commits its predictions, measures, and **stops once** with its tables and the four questions below. Then one stage, ending in **one PR**.

## The owner's direction

Scotty, 2026-12-25: keep the builders running long and hard without compromising quality, and "keep attempting to reduce the CI latency of chronic small WO slices having to wait out the wall clock of per WO CI running where reasonably possible."

So this work order cuts minutes per push and drops no gate. Every test that runs today still runs, on every push that runs it today, against the same assignment guard, the same `TIER2_MIN` floor and the same P2/P3 refusals. Where a candidate could only save time by running less, it is rejected below, with its measurement.

## Session, bus and the builders beside you

- **Your session is `aet5100`.** Your bus file is `~/.cache/aet-bus/aet5100.md`. Notes for the architect go to `~/.cache/aet-bus/architect.md`, one dated block each, and every stop is a note there. A ruling that comes back on the bus is quoted into your FEEDBACK (`docs/process.md` §3).
- **Beside you, whose files you never write:**
  - `aet4419` (`AET-WO-4420`, PR #532: `container/TOOLS`, `container/tool-manifest.sh`). `4420`'s fence names `ci/` and the workflows. Its open PR touches neither.
  - `aet4415` (`AET-WO-3310b`, PR #527): one comment in `ci.yml`'s `bench-package` write step (`ci.yml:637-641` on main).
- **Shared, pre-ruled (architect, 2026-12-25):** this work order owns `ci/shard.sh`, `ci/gates.sh`, `ci/test-shard.sh`, `ci/test-weights.tsv`, `ci/colocate.tsv`, and `ci.yml`'s `route`, `tools-build`, `tools-shard` and `tools` jobs. It does not touch the `bench-package` jobs, or `tools-image.yml`'s `image` and `publish` jobs. If `4420` needs one of this work order's files before this PR merges, the architect sequences the two; you rebase.
- **Furnace:** every heavy command runs under `capped-run` at `nice -n 10`. One container of yours at a time, under the suite lock (`flock -o ~/.cache/aet-architect/full-suite.lock`, never plain `flock`). Start no container while the host has less than 16 GiB available. Scratch goes in `~/.cache/aet-4426/`.
- **CI is the heavy instrument here.** Each throwaway pass costs a full run, about 500 runner-minutes and 27 jobs against a ceiling the other builders share. Batch your throwaway commits. Run at most one throwaway pass at a time, and cancel your own superseded run before you push the next.

## The architect's measurements (2026-12-25, the grounds)

Taken with `gh api` REST from 17 completed `ci` runs and 5 `tools-image` runs, 2026-12-24T19:28Z to 2026-12-25T16:06Z. Everything was read from `actions/runs/{id}/jobs` (job and step `started_at` and `completed_at`) and, for runs 51787090592, 51801757801 and 51811844924, from every shard's log (`ci/shard.sh times` over its stamped lines; board_tier2's tests are timed by lock order, under REFIT RULE 5). Step 0 re-takes this table on its own base, with a committed script.

| | Measured |
|---|---|
| **Wall, `ci` on a code push** | 41.1–75.7 min, median 62.2, mean 60.8. Docs-only runs take 2–7 min (`route.sh` already routes them). |
| **What ends last** | The slowest tools shard, on 15 of 17 runs. The other two (51652918278 and 51654994478, 2026-12-24) ended on `bench-package-s03-bound`, which has since been cut to 19–35 min. |
| **The slowest shard's test step** | 31.6–50.0 min. The median shard's is 12.5–15.7. The ratio is 2.2–3.6. |
| **Which unit sets the slowest shard** | On the three runs whose logs were read, the plan is the same: shards 1–6 hold the indivisible units (planned 1,857, 1,821, 1,560, 1,239, 1,133 and 1,125 s), every other shard is planned at 965 s. By index, the last to end was shard 1 on 7 runs, shard 18 on 4, shard 3 on 3 and shard 2 on 1. |
| **Shard 18: a stale row** | It holds `board_tier2`'s `each_size_sample_passes_every_gate_or_is_refused_by_name`, weighed at **33.4 s** (`ci/test-weights.tsv:124`). By lock order it took **835, 1,159 and 1,966 s**. So a shard planned at 965 s ran 1,478–2,889 s. |
| **Shards 1–3: the floors** | `supply_tier1` (row 1,857 s) measured 1,591, 2,313 and 2,817 s. `via_ring_tier1` (row 1,560 s) measured 1,346, 2,221 and 2,076 s. `outline_tier1` (row 1,821 s) measured 1,450, 2,029 and 1,960 s. Each is one block in `ci/colocate.tsv`, kept whole because its tests share an in-process `OnceLock` board (`colocate.tsv:40-43`). Their heaviest tests take 1,948, 2,168 and 2,029 s in the block, and that time includes the wait on the shared board. |
| **Other rows over by more than 2× and 60 s** | `emit_tier1` `every_motor_net_carries_…` (row 81.8, worst 308). `hot_plug_tier1` `the_declared_bulk_capacitor_…` (123.9, 342). `twin_tier2` `m1_a_core_that_slept_…` (9.8, 108) and `the_serial_dshot_9600_board_…` (4.7, 48). `radio_planted_boards_are_refused_by_name` (66.4, 142). Over by less: `twin_tier2` `battery_sag::sentinel_03_s_campaign_…` (414.5, 614) and `readiness_tier1`'s block (385, 563). |
| **The REFIT RULE** | Its 20-minute clause (`ci/shard.sh:48`) fired on all 17 runs. No refit followed. |
| **Queue** | The median shard's wait (`started_at` − `created_at`) was 0.1–15.4 min per run, median 2.5, mean 5.4, worst single shard 29.3. The waits are longest when runs overlap: #530's two pushes ran `ci` and `tools-image` together, 40 shards at once (shard queue medians 13.7 and 14.7 in `ci`, 12.8 and 6.8 in `tools-image`). At most 45 jobs were running at once across the sampled runs; the sample leaves out Tviburi and Farfield. |
| **The serial prefix** | `tools-build` takes 5.3–7.4 min before any shard starts. Of run 51801757801's 5.3-min build, dependencies took 13 s; the workspace's own crates took the rest. Each shard spends 2–3.5 min before its tests begin: checkout, pull, artifact download (1–3.8 min) and unpack (the existing `1916` D5 row, `roadmap.md:1488`). |
| **The next floor** | `bench-package-s03`'s one `verify --fab-out` step takes 30.5–42.4 min, and the job ends at a median of 42.3 min. Once the shards are fixed, it ends last. Its lever is Sentinel-03's emit and extract, in `crates/`, outside this fence. |
| **A red hides reds** | `ci/shard.sh run` (`:490`, `:496`) and `ci/gates.sh run` (`:64-65`) run `cargo test` without `--no-fail-fast`. On #527's run 51800044708, shard 10 stopped after 24 of the 194 binaries every shard runs, and shard 11 after 181. What lay behind each red was unknown until the builder ran them locally (`AET-WO-3310b` F9 on #527's head; the `4418` row at `roadmap.md:1568`). In the 24 h to 2026-12-25T17:00Z, 5 of 37 completed PR runs were red. |
| **Main runs re-prove** | In the same 24 h, `ci` ran 12 green and 5 cancelled main-push runs, at about 500 runner-minutes and 27 jobs each. For #530 and #531, the squash commit's tree equals `git merge-tree` of the PR's final head on the base its last green PR run tested: `5c87e131…` and `5bb4d5cb…`, identical. So run 51811844924 (62 min) and run 51798984983 (51 min) re-proved bytes a PR run had already proved, on the same workflow and the same pinned image, since both are in the tree. |
| **`AET-WO-1920` C1's premise** | C1 holds that "on main nothing is cancelled, so every merge keeps its own run" (`ci.yml:19-23`). GitHub's concurrency group replaces a *pending* run, whatever `cancel-in-progress` says: runs 51759452844 (`51cd4078`, AET-WO-3310) and 51764595438 (`dac6d4d8`, #528) were cancelled while waiting, and neither merge has a main run of its own. |

## Rulings (architect, 2026-12-25)

- **(R1) No gate is dropped or weakened.** That means:
  - the test list (`entries.tsv`);
  - the assignment guard (`shard.sh guard`, re-run in `aggregate`);
  - passes equal to the assignment;
  - `TIER2_MIN`;
  - P2 and P3;
  - every job a code push runs today, on that push. The one exception is (R5), if ruled.

  A change that saves time only by running less is out.
- **(R2) Double sharding stays.** On a PR that changes `container/`, `ci.yml`'s shards prove the code in the image main pins (`container/IMAGE`'s digest). `tools-image.yml`'s shards prove it in the image the PR proposes: the image job's own build, whose ID every shard checks (`tools-image.yml:98-108`, `:168-176`). These are two images by construction. No run proves the other's, so neither run is redundant. The cost is measured (above) and recorded. It is not cut here.
- **(R3) No new path filter, and no cargo cache.** Docs-only routing already exists (`AET-WO-1911` §1.1), and no other class of change is provably unable to move a gate. A cache keyed on the lockfile and image digest would keep 13 s of a 5.3-min build. The rest is the workspace's own crates, which every code push changes. A higher `opt-level` is not the lever either: `spike/1919/results.md:113-114` measured it, and `aethelgard-eda` already builds at opt-level 2 (`Cargo.toml:71-72`).
- **(R4) `ci/SHARDS` stays 20,** unless step 0 measures otherwise by REFIT RULE 4's own method (a new measurement of the same kind).
- **(R5) Item 5 is built only if Q2 is ruled yes at the stop.** It re-rules `AET-WO-1920` C1 in part. The owner is told before it merges.

## What this is

Five items, ranked by the minutes they save per push. Each states the measurement it rests on, the minutes it is expected to save, the plant that proves no gate weakened, and its mutant. Step 0 replaces each expectation with a prediction and then a measurement.

1. **Split the floors where the split pays** (`ci/colocate.tsv`, and `ci/shard.sh assign` if the block format must change).
   - **Rests on:** shards 1–3, above. A block's tests share one `OnceLock` board, so a split along its board families pays that board once per family. A split helps only where a family's board, alone, is well under the block. There is a precedent: `supply_tier1` was split from `supply_four_layer_tier1` along their two families (ruled (b) 2026-11-30T02:17Z, `colocate.tsv:58`).
   - **Expected:** with this item and item 2, if no unit passes 25 min in a shard, the 17 runs' mean wall falls by about 10 min (median 62.2 to 52.5). At 20 min it falls by about 12, and at 15 min by about 14. Each figure is modelled by capping each shard's test step in the measured job timings, with queue, prefix and every other job left as they were. Below about 42 min, `bench-package-s03` ends last.
   - **The model's risk:** a family's board may itself be the floor. `via_ring_tier1`'s two heaviest tests both read Sentinel-03's extract. Step 0 measures each family's board alone. A family whose board alone passes 25 min stays whole, and is named as a floor (Q3).
   - **Plant:** a fixture plan in which one block splits into two families. The guard holds: every test is assigned once, and each part is weighed with its board. A test of the block left out of every part is refused by name.
   - **Mutant:** weigh a part without its board. The fixture's planned seconds must then differ from the expectation, and the test fails.
2. **Refit the stale rows by the REFIT RULE** (`ci/test-weights.tsv`, `ci/colocate.tsv`; rules 1, 2 and 5, from this PR's own throwaway pass and normal runs, never from Furnace).
   - **Rests on:** `each_size_sample` at 25–59× its row, and the rows above.
   - **Expected:** shard 18 ended last on 4 of the 17 runs, ahead of the next job by 2.5, 7.9, 12.7 and 13.7 min. That is a mean of about 2.2 min per push, and up to 13.7. The saving is bounded by `each_size_sample`'s own time, alone in a shard: 14–33 min measured in the lock order, and measured again at step 0.
   - **Plant:** none beyond the existing guard. The rows are data. The guard and P2/P3 still run over the refit plan, and `test-shard.sh` still passes.
   - **Mutant:** not applicable. The rows are measured values, cited by run in their comment line, as every refit row is.
3. **Every red in one push:** `--no-fail-fast` on both `cargo test` commands in `ci/shard.sh run`, and in `ci/gates.sh run`, whose doc tests then run even when an earlier target failed. The step still fails at the end.
   - **Rests on:** #527 (shard 10 ran 24 of 194 binaries) and the `4418` row (`roadmap.md:1568`).
   - **Expected:** one whole cycle saved (the median code run is 62 min) each time a second red would otherwise hide behind a first. On a red run the wall does not grow: a failed shard running to its end takes at most its green time, 9–25 min on those runs, and the run's critical path is set elsewhere (51800044708: shards 10 and 11 stopped at 3.2 min, and the run took 74.7). The cost is runner-minutes on red runs only.
   - **Plant:**
     - `test-shard.sh` (fixtures, no cargo): `run`'s two cargo argument lists carry `--no-fail-fast` before `--`.
     - With a stub `cargo` that fails, `run` still runs the bridge suite, exits nonzero, and never reaches `result`.
     - The same holds for `gates.sh`: its doc tests run after a failed first command, and the step exits nonzero.
     - **Once in CI:** a throwaway commit plants a failing test in an early binary of one shard. The log shows a later binary's `test result:` line, and the job is red. The commit is reverted, and the run is cited in FEEDBACK.
   - **Mutant:** drop the flag from either command, or let `gates.sh` stop before its doc tests. A fixture fails.
4. **Weights held to what the runs measure** (`ci/shard.sh`, `ci.yml`'s artifact list).
   - Each shard writes its per-test seconds (`times`, and lock order for `LOCKED`'s binaries, by rule 5) and each block's `finished in` into `times.tsv`, and keeps it with `result.txt`.
   - `shard.sh refit DIR…` writes the rows a refit would change, from the artifacts of one or more green runs, each at its worst, rounded up to 0.1 s, citing the runs. A refit becomes one command and a reviewed diff.
   - `aggregate` checks every weighed unit against its row. Past a threshold, the default `measured > max(2 × row, row + 300 s)`, it fails by name, naming the unit, its row, its time and the command that refits it, or reports it (Q1). The noise floor: runner speed moves a shard by about 0.155 in ln (`shard.sh:49-54`, `AET-WO-1916` D1), and 2× is ln 0.69 above a row that is already a worst-of.
   - **Rests on:** the REFIT RULE fired 17 times and nothing followed. Shard 18's 33.4-s row ran 1,966 s.
   - **Expected:** no minutes of its own. It keeps items 1 and 2 from decaying.
   - **Plant:** fixtures in which a unit at 3× its row is refused by name, one at 1.5× passes, a block over its row is refused, and a shard missing its `times.tsv` is refused, never skipped. `refit` over two fixture runs gives each row its worst.
   - **Mutant:** invert the compare, drop the factor, or skip a missing `times.tsv`. A fixture fails.
5. **A merge's main run does not repeat its PR run's proof** (`ci.yml` `route`, and an `if:` on the heavy jobs). **Only if ruled (Q2).**
   - On a push to main, `route` decides `proven` only when all of these hold:
     - the pushed commit has one parent;
     - it is the squash of exactly one merged PR (`commits/{sha}/pulls`);
     - that PR's last `ci` run is on its final head, and green;
     - that run's route job recorded the tree of the merge commit it tested (a new `tree=` line in its kept `route.txt`), and that tree equals `HEAD^{tree}`.

     A `proven` run records `ANSWER proven_by=<run id> tree=<sha>` and skips `tools-build`, the shards and the bench jobs. Anything else, an API error included, runs every job. The decision fails closed to the full run, never to a skip.
   - **Permissions:** `actions: read` and `pull-requests: read`, on the `route` job alone.
   - **Rests on:** 12 green main runs a day at about 500 runner-minutes each, against the shared job ceiling. The two trees checked were equal. Pending main runs are already lost (C1's premise, above).
   - **Expected:** about 500 runner-minutes and 27 jobs freed per merge. That shortens the queue on everyone's runs: shard waits are a median 2.5, a mean 5.4 and up to 29.3 min. Predicted at step 0, measured after the merge.
   - **Plant:** fixtures for `route.sh decide` on push events, with canned API answers, where any one of these runs every job: trees that differ; a PR run on an older head; a red PR run; two parents; two PRs; none; an API error. Only the all-equal case is `proven`. `test-route.sh` holds them.
   - **Mutant:** drop the tree compare, or the head check. A fixture fails.

**It is NOT:**
- a change to any test's code, or to `crates/**`;
- a change to `container/**` or `tools-image.yml`'s image and publish jobs;
- a change to `bench-package*`;
- fewer tests, fewer jobs on a PR, or a skip on a PR;
- a change to `TIER2_MIN`, P2 or P3, or the guard's meaning.

Splitting `each_size_sample` into one test per sample is test code. If step 0 shows it is the floor, it is Q4's, not yours.

## Step 0: measure first, then stop

Commit `spike/4426/PREDICTIONS.md` **before** any measurement: one line for each figure below, each with its expected value and the reason. Then:

1. **The architect's table, re-taken on your base,** with the script committed as `spike/4426/runs.sh` (bash and jq over `gh api` REST; `RUL-12`). For each of the last 10 completed `ci` runs on PRs and on main, and each `tools-image` run among them, record:
   - the wall;
   - each job's queue and run time;
   - which job ends last;
   - the slowest shard's test step, and the median's;
   - how many jobs were waiting at once.
2. **The throwaway alone pass** (REFIT RULE 1): every test of `supply_tier1`, `via_ring_tier1`, `outline_tier1`, `pour_ladder_tier1`, `supply_four_layer_tier1` and `readiness_tier1`; `each_size_sample`; and every row the table shows more than 2× and 60 s over. Each name runs in its own invocation, so each test's time includes its board.
3. **Each block's board families,** by `file:line`: which tests read which `OnceLock`, and each family's time in one process on one shard (one throwaway shard per family). Then the split each block's numbers support, and the units that stay floors.
4. **The plan:** `shard.sh assign` on the measured weights at 20 shards, and at 16 and 24 for information. Record the predicted slowest shard and the modelled wall, against the cap model above.
5. **Item 5's design** (Q2): the decision's exact steps, and the permissions it needs. Count, over the last 10 merges, how many squash trees equal their PR's last green run's merge tree, and how many main runs were cancelled while pending.
6. **Stop.** Post the tables, the build plan and the four questions on the bus.

**The questions for the stop:**
- **Q1:** does item 4's check fail the run, or report? The recommendation is to fail. P2 and P3 already refuse a mis-weighed heavy test, and the remedy is one command.
- **Q2:** is item 5 built? The recommendation is yes, if at least 8 of the 10 merges are equal-tree, with its permissions on `route` alone.
- **Q3:** a family whose board alone passes 25 min. The recommendation: it stays a named floor, with a FEEDBACK row for a `crates/` work order that computes Sentinel-03's board once per run.
- **Q4:** `each_size_sample`, if it is the floor. Split it into one test per sample in a `crates/` work order, or accept it as a floor.

## The build, after the ruling: each item one commit, one PR

1. Item 3 (`--no-fail-fast`), with its fixtures. It needs no measurement, and it lands first.
2. Item 4: `times.tsv`, `refit` and the check, with their fixtures.
3. Item 2: the refit rows, written by item 4's `refit` from this PR's runs.
4. Item 1: the splits, as ruled.
5. Item 5, if ruled.
6. Then the CI plant for item 3, and the after-measurement: the PR head's last three green runs, by step 0's script, against the predictions.

**The ceiling:** about 2,500 changed lines. Code and tests count (`docs/process.md` §3.4). The weight and colocate rows, the plant fixtures that a test regenerates, and the spike's records do not count, and are reported beside it. If you pass the ceiling, say so on the bus before you go on.

## Exit gate

- **The test list is unchanged.** `entries.tsv` on the PR's head equals a main run's on the same merge base, byte for byte. `ANSWER tools_total_passed` and `tier2_tests_passed` are equal too.
- **Every job a code PR ran before still runs,** by the job list of a run before and after. On main, only a `proven` run skips, and only if (R5) is ruled.
- **Each plant above refuses what it names, and each mutant is killed.** Report the count, and name any survivor.
- **Measured after,** on the head's last three green runs:
  - the slowest shard's test step;
  - the wall;
  - the job that ends last;
  - the queue.

  Each is set against its prediction. A failed prediction is reported plainly.
- **`bash ci/prepush.sh` passes on Furnace, and full CI is green** on the PR's head.

## Fences

- **Fence:**
  - `ci/shard.sh`, `ci/gates.sh` and `ci/route.sh` (item 5's push decision only);
  - `ci/test-shard.sh`, `ci/test-route.sh` and new `ci/test-*.sh` files;
  - `ci/test-weights.tsv` and `ci/colocate.tsv`, and their fixtures under `ci/fixtures/`;
  - in `.github/workflows/ci.yml`: the `route`, `tools-build`, `tools-shard` and `tools` jobs, and an `if:` on each heavy job for item 5;
  - in `.github/workflows/tools-image.yml`: the shard's artifact list only (`times.tsv`);
  - `spike/4426/`, and `docs/work-orders/AET-WO-4426*`.
- **Not the fence:**
  - `crates/**`, every test's code included;
  - `container/**`;
  - `ci.yml`'s `bench-package`, `bench-package-s03` and `bench-package-s03-bound` jobs (#527 edits a comment at `:637-641`);
  - `tools-image.yml`'s `image`, `publish`, `source` and `source-rehearsal` jobs;
  - `ci/SHARDS`, unless (R4)'s measurement moves it;
  - the steering documents, `README.md`, the licences and `docs/inputs/**`. A finding about one goes in FEEDBACK.
- **Read anything,** other builders' remote branches included. Never write them.

## Adversarial pass, full

Attack your own change before the PR:
- a shard with two failing binaries, the second late in the order: both reds show, and the job is red;
- a failing test that then hangs: the 60-min guard still ends the job;
- a unit exactly at item 4's threshold, and one just over it;
- a test with no row: P2 and P3 still refuse it;
- `refit` fed a red run's artifacts: refused;
- `refit` fed two runs with different `entries.tsv`: refused;
- a block split so that a test is in two parts, or in none;
- a family split across two parts, which would weigh its board once while paying it twice;
- item 5:
  - the trees are equal but the PR run is on an older head;
  - the PR run was green, then re-run red;
  - a merge commit with two parents;
  - a fast-forward of several commits;
  - a revert pushed to main directly;
  - `workflow_dispatch`;
  - the API answers 403, 404 or 500;
  - the run's `route.txt` is missing or names another tree.

  Each of these must run every job.

Each attack is a test that passes, or a finding in FEEDBACK.

**Mutants.** For each guard this work order adds, a deliberate mutation of that guard must make a test fail. Report the count killed, and name any survivor: a surviving mutant is a missing test.

## Reduction pass

After the adversarial pass, remove what the change does not need:
- rows no test names (P1 refuses them already);
- comment lines in `test-weights.tsv` and `colocate.tsv` that a refit supersedes, keeping each kept row's citation;
- helpers that `refit` duplicates.

A reduction must not weaken a gate. Report what was removed, and what was considered and kept.

## Stop conditions

- **A measured value the predictions did not cover.**
- **A test that runs in a shard on the base but not on the head,** or the reverse.
- **A split whose parts sum to more runner-minutes than the block by more than its board's cost.** Stop with the numbers.
- **A gate that fails for a reason not understood.**
- **Item 5 finding a case** where the trees are equal but the outcome could differ.

## Push rules

- `git` and `gh` on Furnace are read-only. Write only through `~/bin/gh-write`, on your own branch.
- For each push: mint a token, put it in a file with mode 0600, push with `~/bin/gh-write`, then revoke the token. No token is ever written in an argument, an environment variable, a log or the repository.
- **One PR, left unmerged.** Write its title and body to `~/.cache/aet-4426/pr-title-body.md`. **Builders never merge.**
- Merge `main` before the PR, and run `bash ci/prepush.sh` on Furnace after the merge.
