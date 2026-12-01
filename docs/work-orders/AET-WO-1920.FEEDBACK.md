# AET-WO-1920 — FEEDBACK: CI's heaviest tests made cheaper; the weights refit; the pre-push gate scripted

**Branches:**
- `wo/aet-1920-cheaper-tests`: the measurement and the stop, a pushed record with no PR, as ruled;
- `wo/aet-1920-reaper-match`: #450, merged `14357f4a`;
- `wo/aet-1920-s1-prepush`: #451, merged `ef6febf8`;
- `wo/aet-1920-s2-refit`: stage 2, #454;
- `wo/aet-1920-s3-early`: stage 3, this file's PR.

**Builder:** Claude (Opus 5.5) as project manager.
- Subagents mapped the test code during the census. I spot-checked their maps, and the step timer overturned one of their claims (STOP §3).
- One subagent ran stage 3's adversarial pass, read-only (§5).
- Every heavy run went under `flock -o` on the full-suite lock, one at a time.

## 0. How it was made

**Measure, stop, build.**
- Predictions were committed first (`spike/1920/PREDICTIONS.md`).
- Every test binary was measured in the pinned image, one at a time (t6, then ci4: 4 threads on E-cores 16–19).
- Main's last three green runs were read job by job.
- The stop was posted on 2026-12-01 at about 00:55Z, and ruled at 04:29Z and 05:16Z.

**The reaper flake shipped first, on its own** (#450, ruled 20:06Z). It was a test bug: a string-prefix match of `tb-3` inside `tb-39`. It was not the `verify.rs` race I had suspected (§3).

**Built in three stages, one PR each, all from main.**
1. `ci/prepush.sh`, F1 and F4 (#451).
2. The refit: O1, O2, O5, C1 and O6.
3. F2 and O3.

The outline dedupe was measured in stage 3 and dropped, which the architect accepted at 08:17Z (§4).

## 1. What each ruled item came to

| item | ruling | result |
|---|---|---|
| `ci/prepush.sh` | built | #451. Its own test (`ci/test-prepush.sh`, stubs) runs in CI's `tools` job. 14/14 guard mutants killed under gawk and mawk. Cost on its own gate: 77 min with the cli touched, 53 of them the tools-only targets. |
| F1, the ANSWER lines | (a) `AET_ANSWERS` | #451. 11 writers in 7 files go through `common::answer`. CI prints the file. The `okANSWER` interleave stays refused, as a fixture. |
| F4, `ScratchUnsafe` under `TMPDIR` | `unset TMPDIR` | #451. The 11 failures were reproduced before the change and pass after it. |
| reaper flake | fix the test's matcher | #450 |
| O1, five binaries tools-only | all five | stage 2. `gates` goes from 153 targets to 148; the census of test names is unchanged (3,715 / 3,723). |
| O2, refit | REFIT RULE 3 and 5 | stage 2. Every block is at its worst in-shard `finished in` over main's three runs. `readiness_tier1` becomes a block (an estimate). **#454 as first pushed missed rule 5's per-test rows (§3).** They are refit on #454 after its merge of main (accepted 12:07Z). |
| O5, `line-tables-only` | built | stage 2. On Furnace: target 27 → 13 GB, archive 4.01 → 1.55 GB. |
| C1, concurrency | PR refs only | stage 2 |
| O6, fmt and clippy once | built | stage 2. Shard 0's image clippy with `with-tools` covers the same targets. |
| F2, `replay_is_linear_in_events` | (b) a work counter | stage 3. Counted bytes go 820,953 → 8,649,881 (10.54×) under a 15× bound. Quadratic and stopped-counter mutants are killed. |
| O3, the supply pre-pass | (b), the engine | stage 3. `supply_tier1` at 4 threads: 1,912 s and 17.31 GiB → 1,656 s and 11.56 GiB. Sentinel-03's extract is byte-identical (§2). |
| O4, a test-side lock | only if over about 13 GiB after O3 | **not needed** (06:58Z): 11.56 GiB |
| outline dedupe | in stage 3 | **dropped:** 14.24 → 12.25 s measured (§4) |
| O7, O8 | backlog | §6 |

**CI against main's last three runs (stage 2).** #454's first run (46622019035) is red, so its figures are partial, not a savings claim. The comparison of its run with O3 is posted on the bus for #454's body (11:23Z ruling).
- **Measured on the red run:**
  - `gates`: 1,534 s, against 3,078–3,846 s (test step 1,350 against 2,846–3,555);
  - `tools-build`: 407 s, against 474–619 s;
  - each shard's download and unpack: means of 42 and 31 s, against 89–107 and 83–101 s (O5).
- **`tools-shard (1)`, `supply_tier1` alone, was killed at 1,443 s** (exit 137, "runner has received a shutdown signal").
  - Its runner reported `Swap: 0`. Main's supply runners reported 2 GiB.
  - Swap-0 runners come from the pool regardless of the change: 7 of #454's 40 probe lines, and 4 of 46439109392's on main.
  - **This is why the 17.31 GiB block passed on main only sometimes** (12:07Z). Its three concurrent Sentinel-03 extracts fit 15 GiB plus 2 GiB of swap, and not 15 GiB alone. Each main run passed because its supply shard drew a `Swap: 2` runner, and a `Swap: 0` runner kills it. O3 (11.56 GiB) removes the dependence: #455's shard ran the block green in 17 minutes.
  - Ruled at 11:23Z: no re-run; stage 3 lands first.

## 2. O3's proof that no verdict moved

**The only committed specification with more than one drop limit is `examples/sentinel-03.json`** (`VDD_3V3`, `VDD_3V3_RF`). `sentinel-03-radio.json` (cli fixture) and `sentinel-02-power.json` (ir fixture) declare one limit each.
- Main's CLI (stage 1's image build, no `src/` change since `14357f4a`) and stage 3's each ran `extract` on one emitted Sentinel-03 board.
- The outputs are byte-identical: sha256 `f760b041…f89f3c`, 22,326 bytes, verdict `fail`, exit 1. Main took 875 s and stage 3 832 s.
- With one limit, the pre-pass is the same `check` the loop runs first, and the closure only reads. So a one-limit specification refuses with the same error or goes on exactly as before.

**No emitted byte can move.** eda's `supply::supplies` has one caller, the cli's `extract.rs:399`, and `emit` doesn't reach it. `bench_board_tier1` (`ORDERED.sha256`, 10 of 10) runs in `gates.sh run` and passed in stage 3's gate.

**The one changed behaviour is ruled:** with two defects, a later limit's check refusal is named before an earlier limit's model refusal.
- `supply_four_layer_tier1::a_later_limits_terminal_refusal_is_named_before_an_earlier_limits_copper` holds it on s024l: FanoutUnmet alone, SupplyTerminalMissing alone, both together SupplyTerminalMissing.
- Without the pre-pass the test fails, naming FanoutUnmet (the mutant).

## 3. Mistakes and corrections, owned

- **I suspected a product race at first** (`verify.rs` `stop_lanes`). Reproduction showed a test matcher bug. The architect's 18:26Z widening into `verify.rs` went unused.
- **STOP §6 named two shards over 20 minutes** (supply, via_ring). The refit's plan has four single-block floors: outline and pour_ladder's main weights (564 and 576) were stale. All four are named in stage 2's PR with their causes. The refit's per-test miss, below, adds a fifth.
- **The outline dedupe was overclaimed** in the stop, at "about ⅐ of that test". Measured, it saved 1.99 s of a 14.24 s test, under 0.3 % of the block's 763 s, so I dropped it. The patch is kept at `~/.cache/aet-1920/0001-AET-WO-1920-2-stage-3-outline_tier1-s-removal-sweep-.patch`.
- **The stage 2 PR draft had eight wrong "before" weights,** written from memory. I caught and corrected them from main's `ci/colocate.tsv` before the push.
- **Stage 2's refit missed REFIT RULE 5's per-test rows.** The stop's O2 was "refit `ci/test-weights.tsv` and `ci/colocate.tsv` by the REFIT RULE", and I refit only the blocks.
  - `board_tier2`'s `the_sentinel_03_fixture_is_refused_by_its_two_drop_limits` weighs 554 s. Measured, it is 859–1,091 s on main and 1,239 s on #454, each from its `ok` minus the previous lock-holder's. That made shard 8 a 1,637 s job.
  - It is a fifth block alone over the 1,006 s budget: one S03 extract with both limits modelled, which O3 doesn't shorten. #454's body says four.
  - Stale rows hid in the totals because others are stale the other way: `each_size_sample` weighs 583 s and measures 7–33.
  - Others under their weights: `battery_sag` (71 against 174–276), `neck` (244 against 259–369) and `pin_device_refusals`' power-sense test (70 against 171–215).
  - I also first measured the two-drop test from the previous `ok` of a test that holds no lock, which under-read it (764 s). The lock-aware figure is above.
  - Refit on #454 after its merge of main, accepted 12:07Z. The plan now has five single-unit floors, every other shard at 923 s.
- **#451's first `gates` run went red** on F2's wall-clock flake (0.681 s against 15 × 0.0446 s). It was re-run once, as ruled, and went green. Stage 3's F2 removes the clock.

## 4. Measured and left

- **The outline dedupe:** 14.24 → 12.25 s. Not worth a test edit (§3).
- **twin's `motor_board` regeneration:** the repeated part is the cheap one; the firmware builds differ (STOP §3).
- **boot_tier1:** its time is waits the tests exist to time out on, and they are bounded.

## 5. The adversarial pass (stage 3)

One read-only subagent reviewed stage 3's diff against the ruled properties. Its findings, each checked at source:

- **O3 holds (confirmed by reading).**
  - `check` reads `spec`, `board`, `parts`, `power` and the MCU, and mutates nothing.
  - Zero limits runs neither loop. A duplicate domain is checked twice, with the same result.
  - A one-defect specification refuses at the same `?` as before.
  - The new test separates pre-pass from no pre-pass: its two-defect case fails without the pre-pass (§2's mutant).
- **The five-only case assumes nothing before `supplies()` refuses a `VDD_5V` limit first** (plausible, not read). It is settled by running: the test passed in stage 3's measurement and its gate.
- **F2's floor met by the hash term alone (confirmed): fixed** (`9f417ff2`). The floor was 32 bytes an event. A count that dropped the delta's bytes measured exactly 640,000 and passed both the floor and the ratio.
  - It is now `20_000 * (32 + 4)`. A register write's delta is a three-item array of at least four bytes.
  - Mutants, killed at the floor: the delta term dropped (640,000 B), the hash term dropped (180,953 B). The baseline is 820,953 B.
- **`hashed_bytes`' comment said "previous hash"** (same count, wrong hash): fixed in the same commit.
- **F2(b)'s blind spot (confirmed):** see §6 item 5. It is the ruled design's limit, so it is named, not changed.
- **No assertion was weakened.** The one changed assertion is the ratio: before `large <= small * 15.0` on seconds, now `large <= small * 15` on counted bytes. Two further changes:
  - the best-of-three for the small run was removed, since a count has no noise to filter;
  - the floor was added.

## 6. Backlog, each with its measured saving

1. **The Sentinel-03 extract's cost, an engine work order.**
   - About 1,230 s on 4 Furnace E-cores and 5.8 GiB, all of it in `supplies()`'s per-limit copper model. Everything before it takes under 0.1 s (STOP §3).
   - It is the floor of supply_tier1's and via_ring_tier1's shards, 1,857 and 1,560 s on CI, and runs in board_tier2.
   - A cheaper model, or one run shared by hash across the binaries, is the only way those shards go under 20 minutes.
2. **The ladder's early refusals.** `CapacitanceOverBound` (337 s), `FanoutUnmet` (208 s) and `BuckPourShort` refuse only after the full ladder (5 steps × 8 rungs). Whether one is certain after the first full step is an engine question, not asked here.
3. **O7, the emit memo** (a once-per-run Sentinel-03 artifact, bound by hash). It would serve 4–6 identical CLI emits per run (supply, via_ring, pour_ladder, readiness, board), 136 s each on Furnace: about 600–1,000 machine-s per run after O2. It saves no wall unless it lands on a floor shard. Its risk is a misbound memo passing a test on bytes it didn't emit.
4. **O8, merged CLI test binaries.**
   - Not measured as a saving. The link output it targets is what O5 already cut (`target/debug/deps` 20 → 7.4 GB).
   - Well over 600 lines, and it touches every test file's `mod common`.
   - Measure link time per binary after O5 first.
5. **F2(b)'s blind spot.** The counter counts the bytes the hash chain reads. A regression that made the fold superlinear outside that chain, in state it builds but doesn't hash, would pass the bound. The fold's state today is a set of maps and a capped `records` vector (`MAX_RECORDS`). The old wall-clock bound caught such work and flaked on loaded runners. The count doesn't flake, but a regression of this kind would need the fold's own test, or a second counter on the state it builds. Neither is measured here.
6. **outline_tier1 and pour_ladder_tier1 as floors** (1,753 and 1,125 s on CI).
   - Outline's 13 tests share one process (AET-WO-1910 D2): 753 s at 4 threads on Furnace, 2.3× that on CI.
   - Splitting it back into per-test rows would cost repeated setup that only a measurement can weigh.
   - pour_ladder's floor is its three Sentinel-03 emits.
7. **readiness_tier1's weight (330) is an estimate.** #454's first run measured the block at 281 s. It is refit with #454's fix.
8. **The mid-census recompiles.** Census rows started by recompiling workspace crates on a clean tree (`aethelgard-ir` 37 times, `svd-hal` 15). The likely cause, unconfirmed, is tests running `cargo` on generated crates in the shared `CARGO_TARGET_DIR` with other profiles. It doesn't touch the ranking, which reads `finished in`, but every Furnace run pays it.
9. **The 4419 seam.** `verify.rs` is untouched here: the reaper flake was the test's matcher (#450). The audit's S1x depth bound on `descendants()` stays in AET-WO-4419. If it changes which processes `stop_lanes` sees, `common::names`' whole-name match (#450) is the test-side point where the two meet.
10. **`source-rehearsal`** (`tools-image.yml`) fails on an external `curl` 618, and has been red on main since `6b065f47` (06:58Z). It is not this work order's.
11. **The pre-push gate's cost.** 77 min with the cli touched, 53 of them its tools-only targets. After O1 those are 15 targets. On stage 2's gate they summed 4,335 s, with via_ring alone 955–1,751 s under host load. Item 1 is the lever.
12. **The per-test rows the CI logs can't split.** In a shared process, `ok` minus `Running` is only an upper bound, and rule 2 forbids weighing from it.
    - `board_tier2`'s 16 tests that take no `ONE_AT_A_TIME` read up to 316 s against rows of 9–83 s. The Kani harnesses, `the_imu_fixture_s_transfers` and `the_own_parts_fixture_s_transfers`, are queue time on 4 threads.
    - So do the multi-test rows of `hot_plug`, `emit` and `twin_tier2`: each binary's in-shard wall exceeds its rows' sum by 140–300 s.
    - Each needs REFIT RULE 1's throwaway pass, with every test alone.

## 7. Gates and the reduction pass

**Reduction pass (diff), stages 2 and 3, by a fresh read-only subagent:** −5 net lines · 2 duplicates removed · 1 dead path removed · 0 protected kept · 2 findings below.

- **Taken:**
  - `gnd` was declared twice in `supplies()` (`54cac547`). It is a `&'static str` binding, hoisted after §2's byte comparison; no value it names changed.
  - F2's test measured seconds it no longer bounds (`54cac547`). Re-run after the change: baseline 820,953 B passes, and the two count mutants are still killed.
  - Stage 2's test-weights comment stated the readiness rows' removal twice.
- **Declined (findings):**
  - **Collect `check`'s tuples once instead of calling it twice per limit.** Two lines. It would change the engine's control flow after §2's byte comparison and the O3 mutant were run against it. The second call costs about 0.1 s against a 1,230 s model.
  - **The O2 comment's 13 raw `finished in` figures**, also in `spike/1920/ci/binaries.tsv`. Kept: inline figures are `ci/colocate.tsv`'s convention for a refit's provenance.

**Stage 3's gate:** `bash ci/prepush.sh` at `54cac547` against base `ef6febf8`: `prepush: every step passed`.
- It ran the route guard and every `ci/test-*.sh`, the shared build, fmt ×2, clippy ×3 and `shard.sh plan`.
- It ran the 10 tools-only targets an `eda` change reaches, with these `finished in` times on Furnace under host load:
  - `supply_tier1` 1,028 s, 11 passed;
  - `supply_four_layer_tier1` 303 s, 4 passed;
  - `via_ring_tier1` 934 s.
- `gates.sh run` passed, including `bounds.rs` (11 passed) and `bench_board_tier1` (`ORDERED.sha256`).
- `board_tier2` is gated by `with-tools` and is not in `tools-only.tsv`, so only CI's shards run it. Its Sentinel-03 `extract` assertion reads the output §2 proves byte-identical.
