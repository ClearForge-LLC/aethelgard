# AET-WO-4414 FEEDBACK: Sentinel-03's emit, profiled and made cheaper, with no byte moved

Builder: the 4414 builder, 2026-11-29. Branch `wo/aet-4414-emit-cost` from `main` `c7b975bd`. PR #425.

**The one-paragraph status.**
- **Part (1)** located the 40 s that `4413` added:
  - It is the router's net queue (S7) on each pour step's slowest rung, not an extra ladder step.
  - **55 % of the extra CPU was `Router::remap`,** a full rebuild of the routed maps on every `rip`, which the router's work count does not see.
  - 39 % was new search work.
- **Part (2), built to the 01:46Z ruling:**
  - **R1:** one rebuild per rip-up event.
  - **R2:** the rebuild made incremental, exact because `claim` is a join.
  - Both are in `crates/aethelgard-eda/src/route.rs` alone.
- **Nothing moved:** every `examples/*.json` emits identical bytes, and every router's work and rip-ups are identical (`spike/4414/HASHLIST.md`). The full-against-incremental cross-check matches after every refresh on every example, and three planted mutants fail it (`XCHECK.md`).
- **Part (3):** Sentinel-03's emit on Furnace goes 124.5 → 66.1 s (−46.9 %), and on 4 cores 166.3 → 84.6 s (−49 %), three runs each, alternated (`BUILD.md`).
- **CI:** see §3.

## 1. What was built (part (2))

| | commit | change | measured saving (Sentinel-03, Furnace) |
|---|---|---|---|
| R1 | `c6df6532` | `Router::rip` = `unlay` + rebuild. The net queue's rip-up event unlays the net and each blocker, then rebuilds once. | 124.0 → 86.5 s wall, 500 → 347 s CPU |
| R2 | `9d143b42` | `unlay` marks the nodes its claims reached as dirty, and resets the net's junction to its fixed nodes. `refresh` restores only the dirty nodes and re-claims, clipped to them, the remaining claims whose box meets a dirty tile. | 86.5 → 66.1 s wall, 347 → 261 s CPU |

- Why no byte can move is argued in `spike/4414/BUILD.md`, and checked by `HASHLIST.md` and `XCHECK.md`.
- **No `RUNGS`, ladder selection, `WORK`, rule, refusal or `gates` test list changed.** No dependency was added and there is no `unsafe`.
- **R2 also changes the zone loop.** `Router::rip`, which only the zone loop calls, now refreshes incrementally. `STOP.md` had left the zone loop out of R1. Its 30 zone events (on the three two-layer boards) are cross-checked.
- **Not built, by the ruling:**
  - **O1, the per-thread judging:** measured at 9.3 s of Furnace wall (7.6 %), about 2 % of CPU and about 0 on 4 cores. Declined: it adds threads to the judging path for a gain CI's runners never see.
  - **R1b:** measured at 0.
  - **O4, the speculative step 1:** about −34 s on Furnace with R1, about 0 on 4 cores, at twice the RSS.
  - **O3, the search loop:** unmeasured below function level.
  - **The hoisting:** 1.1 s of CPU, 0.2 %.

## 2. The passes

**Adversarial (§5):**
- **A cache keyed on less than its result.**
  - R2's dirty set is the only state that can be stale. It is keyed by each taken-up claim's whole box, at the largest reach over every rule kind and both maps.
  - The cross-check compares every map and every junction after every refresh on every committed board, and found no difference.
  - Shortening the box by one pitch (`edge-short`), or dropping the via's copper reach (`via-reach`), fails the cross-check on all five routed boards.
  - Leaving the junction stale (`near-kept`) fails it on Sentinel-03, the only board with a junction rule.
- **Reordered iteration.**
  - `refresh` walks the edges in `BTreeSet` order and the vias in `BTreeMap` order, with no hash map and no threads.
  - Its result does not depend on the order anyway: `claim` is a join.
- **A shortcut on a refusal path.**
  - Nothing is skipped. The two refused examples keep their exit code and stdout (`HASHLIST.md`).
  - Step 1 rung 3's refusal at the work bound has the same work, 354,553,579 against 350,000,000.
  - Every planted refusal in the suite fires, by name: `cargo test --workspace` passes (§3).
- **A gain on a warm cache or another runner.**
  - Before and after were alternated on one host, back to back, three each, plus a 4-core pin.
  - The `gates` figure is this PR's own CI run, normalized to `86a1f280` the way `4310a` did (§3).
  - **A first set of part (3) runs was void:** its "before" binary was stale (`BUILD.md`). The table is the re-run.

**Reduction (§6):**
- **R1's batching under R2** is worth 1.3 % of CPU and 1.0–1.5 % of wall. That is over the 1 % floor, by a little, so it stays.
- R2's tile filter is R2's mechanism, not a separate change.
- The spike's instrumentation (`proto/`, `tools/apply-*.py`) never reached the branch's crates.

## 3. Gates and CI

- **Local, at `9d143b42` (Furnace, `CARGO_BUILD_JOBS=6`, `RUST_TEST_THREADS=6`):**
  - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` pass.
  - `cargo test --workspace --no-fail-fast`: 187 binaries, 3,374 passed, 0 failed (03:17–04:17Z).
  - A first run failed one test, `cli_backlog_tier1::a_verify_that_stops_early_leaves_no_lane_gate_and_no_late_file` ("left running after verify exited": a reaper and `cargo kani`, wall-clock on a loaded host). It does not route anything, it passed 3 of 3 alone, and it passed in the full re-run.
  - `emit_tier1` with `--test-threads 1` and `2`: 20 of 20 each.
- **`ci/shard.sh plan`** in the tools image: the second run's guard is ok (3,613 test names, 20 shards). The first compiled, and its guard refused that. The plan is line for line the one part (1) took on `main`'s crates (no weight or test changes). Shards 1–3 plan at 1,715, 1,350 and 931 s, and the other 17 at 777 s each: the heavy blocks `ci/colocate.tsv` keeps whole, as on `main`.
- **The route guard:** `ci/route.sh check ci/docs-tests.tsv` (10 rows) and `ci/test-route.sh` pass.
- **CI on this PR, normalized to `86a1f280`'s runner as `4310a` did:** pending; it follows on the bus.

## 4. Rows

| id | finding | owner |
|---|---|---|
| F1 | **Step 1 rung 3 is refused at the work bound by 1.3 %** (354,553,579 against `WORK` 350,000,000, after the final check's `judge_work` charge of 6.22 M). It is the slowest rung of its step and its board is thrown away. Any change to the work count, or to the board, can flip it between routed and refused, and so change which rung the ladder records. This work order holds the count fixed, now a checked fact (Q4). The next engine work order that touches routing should state this rung's margin in its acceptance. | architect (engine WO) |
| F2 | **After R2, `search` is about 80 % of the emit's CPU** (213 s of 265, inferred: its work is unchanged, and part (1) measured it at 213 s). The next lever is the search loop (O3: `goal`'s `BTreeSet` per pop, the `dyn` heuristic). Measuring it needs a sampling profiler, which `forge` cannot run (`perf_event_paranoid` 4; no gdb or valgrind). | architect / Scotty (Furnace) |
| F3 | **O1 was measured and declined** (ruled): serial judging is 9.3 s of Furnace wall, about 2 % of CPU, and about 0 on 4 cores. | record |
| F4 | **A stale binary, nearly reported as the "before":** two `git archive` trees (commit-time mtimes) shared one `CARGO_TARGET_DIR`, and the second linked the first's eda crate. It was caught by its timing and its md5. The trees were then built with touched sources, and every binary's md5 was checked against the others. | builder's practice |
| F5 | **`ci/shard.sh plan` cannot run on the host** (the bridge needs `libngspice`), and in a fresh target its first run compiles, which its guard refuses. Run it twice, in the tools image. | record |
| F6 | **Weights are not refit:** the REFIT RULE fires on a tools shard over 20 minutes or a persistently heavy one, and faster emits can do neither. The tools shards' Sentinel-03 tests (for example `board_tier2`'s refusal fixture at 554 s, and `twin_tier2`'s campaign at 415 s) are weighed at their old cost, so their shards will run under plan. The next refit picks that up. The three `gates` binaries carry no weight rows. | record |
