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

By index, the slowest shard was 18 on 7 of the 15 code runs, 1 on 3, 3 on 2, and 2, 4, 8 and 11 on one each. Shard 18 holds `each_size_sample` (its 33.4 s row).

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

The larger pool is the docs merges. Five of the 10 were docs-only, and each ran a full main run: 55.2, 98.0, 82.8, 68.7, and one still queued. The first parent's main run had finished green before the docs merge's run was created in 1 of the 5 (1960a66f). For the other four, the parent was still running, or had been cancelled while pending. A docs-class main run is safe only if the parent's code is certain to get its own run. Under today's concurrency group (`ci-${{ github.ref }}`), a pending main run is replaced by the next push, so that certainty does not hold.

**(ii), offered, not built:**
- Give each main push its own concurrency group (`ci-${{ github.sha }}` on main). No main run is then lost while pending; today the sample lost 2 of 10.
- Let `route` classify a push to main against its first parent with the existing docs-only classifier.

A docs-only squash would then run `gates`' docs path. Its code would be proven by its parent's main run, which (ii)'s first half guarantees exists. In this sample, that is 5 of 10 full main runs saved, and the 2 lost runs restored.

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
