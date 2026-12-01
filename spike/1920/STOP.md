# AET-WO-1920 stage (1): the stop

2026-12-01, on `main` `e4b32485`, with `4463cf3c` merged in. Predictions came first (`PREDICTIONS.md`, `49db987b`). Nothing in this stage changes a test, the engine or CI. The reaper flake turned out to be a test bug; it shipped on its own as PR #450 (20:06Z ruling).

**The answer first.**

1. **The `gates` job sets CI's wall time** (3,078–3,846 s, the last job to finish in each of main's last three runs).
   - Every binary `gates` runs is run again by the tools shards. They take the whole list with `with-tools`, and no `src/` reads that feature.
   - Naming the five heaviest tier-1 CLI binaries tools-only (O1) cuts `gates` by about 1,680 s. Each test still runs once in CI.
   - The wall then falls to the next floor, the shards' aggregate or `bench-package-s03`, which is 342–961 s less per run. Moving only `fanout` and `neck` gets the same saving today.
2. **The heaviest single input is Sentinel-03's `extract`**, not its emit.
   - It's about 1,230 s alone on 4 Furnace E-cores, against 136 s for the emit.
   - `supply_tier1` runs it (or the same model) three times, and `via_ring` and `board_tier2` once each, on the same input.
   - Measured: before its per-limit copper model, the extract costs under 0.1 s, `bound::read` and `bound::bound` included. The whole ~1,230 s is one limit's `copper()` model.
   - `supply_tier1`'s `SupplyTerminalMissing` test pays a full model run only because its bad limit is listed after a good one (O3).
3. **Memory.** `supply_tier1` peaks at 17.3 GiB at 4 threads: three concurrent extracts of 5.8 GiB each.
   - CI's runner has 15 GiB of RAM (`free -g`) and 2 GiB of swap. Shard 2's probe reads a host peak of 16,305,712–16,327,148 KiB used in all three runs: at the RAM's edge.
   - Swap use isn't read by the probe, so whether it swaps is inferred, not shown. It would fit its 1,120–1,861 s spread. No other binary passes 8 GiB.

## 1. The census

The census ran in the pinned tools image on Furnace, one binary at a time, each under `flock -o`, capped by `capped-run`.

- **Tools:** `spike/1920/tools/`.
- **Tables:** `spike/1920/census/` (`t6.tsv`, `ci4.tsv`, `steps.tsv`, `split.tsv`).
- **CI data:** `spike/1920/ci/`.

What the columns mean:

- **t6:** 6 test threads, unpinned on 20 cores (8 P-cores at 5.5 GHz, 12 E-cores at 4.6 GHz). The time is libtest's `finished in`, so it excludes compiling.
- **ci4:** 4 test threads pinned to cores 16–19, which are E-cores.
  - They are slower per core than CI's EPYC vCPUs: `supply_tier1` took 1,912 s here against CI's worst of 1,856.
  - For thread-parallel binaries they're faster than CI: outline took 752 s against CI's 1,086–1,753. CI's 4 vCPUs are likely 2 cores with SMT.
  - So ci4 gives a binary's shape at 4 threads and its memory, not CI's time. **CI's own times are the refit's input**, as the REFIT RULE asks.
  - The pass finished at 02:47Z on 2026-12-01, after the stop was posted; no lean moved. Every ci4 row is under CI's worst, except `supply_tier1`.
- **GiB:** the scope's peak anon+shmem, sampled every 0.5 s. `memory.peak` counts page cache, which hit the 16 G cap during the build with 2.8 GiB anon.
- **CI:** the tools shards' worst and mean per run over the three runs, summed across shards when a binary is split.
- **weight:** the committed `ci/colocate.tsv` or `ci/test-weights.tsv`.

| binary | t6 s | t6 GiB | ci4 s | ci4 GiB | CI worst | CI mean | weight |
|---|---|---|---|---|---|---|---|
| board_tier2 | 1,727 † | 5.87 | 2,378 | 5.99 | 2,448 | 2,344 | per test |
| supply_tier1 | 1,083 | **17.38** | 1,912 | **17.31** | 1,856 | 1,556 | 1,193 |
| via_ring_tier1 | 957 | 5.85 | 1,538 | 5.79 | 1,559 | 1,349 | 367 |
| twin_tier2 | 659 † | 4.48 | 876 | 4.19 | 1,877 | 1,690 | per test |
| against_fab_tier2 | 377 | 7.03 | 482 | 7.23 | 860 | 792 | 1,715 |
| four_layer_fab_tier2 | 336 | 3.55 | 428 | 3.57 | 715 | 607 | 931 |
| supply_four_layer_tier1 | 310 | 1.52 | | | 472 | 368 | 305 |
| attribute_seeded | 281 | 3.51 | 336 | 3.53 | 546 | 508 | 552 |
| verify_2k2_tier2 | 278 | 6.54 | 356 | 7.00 | 656 | 616 | 376 + 529 |
| outline_tier1 | 229 | 3.14 | 752 | 3.08 | 1,753 | 1,468 | 564 |
| pour_ladder_tier1 | 204 | 1.79 | 485 | 1.81 | 1,124 | 834 | 576 |
| boot_tier1 | 193 | 2.60 | | | 409 | 409 | per test |
| fanout_tier1 | 125 | 1.83 | 274 | 1.77 | 630 | 578 | 155 + 315 |
| hot_plug_tier1 | 83 | 0.95 | | | 315 | 258 | per test |
| readiness_tier1 | 75 | | 138 | 0.93 | 1,281 | 1,238 | 348 |

† These rows overlapped the reaper repro's load on cores 16–19, so ci4 re-measures them.

All 166 rows passed, and the total was 8,414 s at t6.

**The Furnace/CI ratio** is largest for the thread-parallel binaries. outline took 229 s at t6, against 1,086–1,753 s on CI.

**An observation, for FEEDBACK.** Rows started by recompiling workspace crates, though the tree was clean and nothing was newer than the build: `aethelgard-ir` 37 times, `svd-hal` 15, and others. The likely cause, not confirmed, is tests that run `cargo` on generated crates in the shared `CARGO_TARGET_DIR` with other per-package profiles. The ranking uses `finished in`, so this doesn't touch it.

## 2. CI's shape (main's last three runs)

| | 46417873412 | 46439109392 | 46439125591 |
|---|---|---|---|
| wall (route start → last job end) | 3,695 | 3,097 | 3,864 |
| **gates** (last to finish, every run) | **3,676** | **3,078** | **3,846** |
| of which `cargo test` | 3,392 | 2,846 | 3,555 |
| of which fmt + clippy (host) | 50 | 40 | 53 |
| bench-package-s03 | 1,983 | 2,706 | 2,680 |
| bench-package-s03-bound | 2,485 | 2,551 | 2,419 |
| `tools` aggregate ends (from route start) | 2,927 | 2,755 | 2,903 |
| shard setup (job start → test step) | 142–382 | 154–459 | 142–371 |
| of which unpack (shard 0) | 100 | 158 | 110 |

**Shards over 20 minutes.**

- In all three runs: shards 2, 5, 6, 7 and 14.
  - Shard 2 runs `supply_tier1` alone.
  - Shard 5 holds `pour_ladder`.
  - Shard 6 holds `outline`.
  - Shard 14 holds `via_ring` and part of `fanout`.
- In some runs: shards 0, 10, 12, 18 and 19.

**The committed weights are stale.**

| binary | weight | CI mean |
|---|---|---|
| outline | 564 | 1,468 |
| via_ring | 367 | 1,349 |
| pour_ladder | 576 | 834 |
| readiness | 348 | 1,238 |
| against_fab | 1,715 | 792 |

Shard 1's 1,715 s plan is that stale `against_fab` block.

**`gates` runs all 151 of its binaries a second time in the shards**, for 2,927 s mean of `gates`. The heaviest (gates s / shards s):

| binary | gates s | shards s |
|---|---|---|
| fanout_tier1 | 573 | 578 |
| neck_tier1 | 314 | 324 |
| emit_tier1 | 270 | 292 |
| battery_sag_tier1 | 261 | 221 |
| radio_tier1 | 261 | 210 |
| boot_tier1 | 216 | 409 |
| eda unit tests | 146 | 250 |
| campaign_tier1 | 137 | 167 |
| doctor_tier1 | 122 | 124 |

## 3. Where the cost goes

**Each CLI step timed on its own** (`tools/cli_steps.py`): in the image, alone, on cores 16–19, on the exact input a test builds. cpu_s is the call's user+system time, so cpu_s divided by s is its parallelism.

| step (test) | s | exit | kind | max RSS GiB | cpu_s |
|---|---|---|---|---|---|
| emit S03 (every S03 test's board) | 136 | 0 | ok | 0.9 | |
| extract S03 board, `gated(S03,110)` (supply_tier1:211) | **1,230** | 1 | verdict fail | 5.8 | |
| …without `outer_copper_min_um` (supply_tier1:137) | 0.1 | 2 | SupplyInputUndeclared | | |
| …plus a `VDD_5V` limit, pushed last (supply_tier1:193) | **1,234** | 2 | SupplyTerminalMissing | 5.8 | |
| …the same limit inserted **first** | **0.1** | 2 | SupplyTerminalMissing | | 0.1 |
| S03 with `drop_limits = []` (supply_tier1:128) | 0.0 | 2 | DropLimitUndeclared | | |
| S03 with `drop_limits` absent | 0.0 | 2 | SchemaViolation (the key is required; nothing timed) | | |
| emit S03, IMU 12,000 fF (via_ring:245) | 337 | 2 | CapacitanceOverBound | 0.9 | |
| emit S03, fanout 1,000 µm (fanout:121) | 208 | 2 | FanoutUnmet | 0.9 | |

**Per binary.** Read-only maps of the test code were done by two subagents. I spot-checked them, and the step timer overturned their claim that `SupplyInputUndeclared` comes late. Below, *inferred* means read from the code, not timed.

- **supply_tier1** (11 tests): 6 CLI emits and 17 extracts.
  - Full model runs on the shared S03 board are at :193 (timed above), :211 (timed) and :517 (`monitor_bound`; inferred full).
  - At 4 threads those three run together: 1,912 s and 17.3 GiB.
  - CI's own times for the binary alone in shard 2 are 1,120–1,856 s. Runner speed (9V45 against 9V74) and memory pressure are both candidate causes of that spread.
- **via_ring_tier1**:
  - the shared S03 emit;
  - `extract` S03 against its own spec (:156; inferred full, since it reports both drop limits failed);
  - the `CapacitanceOverBound` emit (337 s; the full ladder of 5 steps × 8 rungs);
  - four emits refused before placement, which are cheap.
- **board_tier2**:
  - `the_sentinel_03_fixture_is_refused_by_its_two_drop_limits` (:1946) runs emit and `extract` on **the same input as via_ring :156** (inferred full);
  - 16 Kani proofs, serialised by `ONE_AT_A_TIME`;
  - builds, verifies and KiCad checks.
- **outline_tier1**:
  - 11 library emits of *distinct* S03 variants and about 240 placements on `min(cpus, 8)` threads, hence its CI/Furnace ratio;
  - the `right` turn equals the fixture by value, so its 33 removal placements run twice (:660);
  - `with_bound(68,68)` is refused three times, cheaply, in placement.
  - The audit's "repeats Sentinel-03's emit" holds only loosely: these are S03 variants, not the same bytes.
- **pour_ladder_tier1**: a success emit, `BuckPourShort` after the full ladder, and two Sentinel-01 emits.
- **fanout_tier1**: a 1,500 µm success emit, and `FanoutUnmet` at 1,000 µm after the full ladder (208 s). These are two distinct inputs.
- **hot_plug_tier1**: one full S03 library emit and one power-tree emit (:335); the rest is placement only.
  - Nothing is computed twice within the binary. Its S03 emit is the library path, not the CLI one, so a CLI memo wouldn't serve it.
  - Already tools-only; nothing cheaper.
- **boot_tier1** (95 tests, stub tools):
  - Its time is the memory-hog stubs (`HOLD_PAST_CAP`, a 60 s hold) and the foreign scaled guards (130 s and 188 s). These are waits the tests exist to time out on, and they are bounded.
  - Nothing cheaper without loosening a guard, so it's named and left.
- **readiness_tier1**: in-process except `board03()`, which is the S03 CLI emit in 5 tests, and `board01()`. Split across up to 12 shards, so up to 5 of them each emit S03.
- **against_fab / four_layer_fab / verify_2k2 / verify_47k**:
  - full-gate verifies (prove, campaign, KiCad), already `Shared`, bounded by their locks and lanes;
  - verify_2k2's paired verifies are the determinism check, by design.
- **twin_tier2**:
  - builds and boots;
  - `motor_board` regenerates one fixture under different labels: `motors-pwm` ×3, `motors-dshot600` ×3, `serial-four` ×3;
  - the firmware builds differ, so only the generation is repeated, and it's the cheap part.

## 4. The predictions, checked

| # | prediction | result |
|---|---|---|
| P1 | 8,000–12,000 s at t6 | **held**: 8,414 |
| P2 | at least 5 binaries over 5 %, top ten over 55 % | **partly**. The top ten hold 74 %, but only 4 binaries are over 5 %. The "spread thin" stop doesn't fire. |
| P3 | at least 8 of the top ten from the list | **held at exactly 8**: via_ring and supply_four_layer are the misses |
| P4 | supply 10–20 GiB; Kani/verify 5–9; at least 75 % under 2 GiB; at least 25 % less at 4 threads | 17.38 **held**; 7.03 / 6.54 / 5.87 **held**; 92 % **held**. 4 threads gave 17.31: **falsified**, because 4 threads still run three extracts. |
| P5 | memory.peak above RSS (page cache) | **held** |
| P6 | the S03 emit is the largest repeated input | **falsified**: the S03 *extract* is (1,230 s against 136 s) |
| P7 | verify blocks spend at least 80 % outside emit | consistent; not timed per gate |
| P8 | board_tier2 is lock queue time and shares no input | **partly**: it shares the S03 extract with via_ring |
| P9 | emit memo saves 1,500–3,000 CI s | **revised down**: O7 |
| P10 | a OnceLock cuts outline by at least 40 % | **falsified**: its emits are distinct variants |
| P11 | refusing SupplyTerminalMissing earlier saves about 2,000 CI s, with the same finding | **held in mechanism**. The refusal needs no model run: with the limit first, it takes 0.1 s instead of 1,234. The size is one S03 model run (1,234 s on 4 E-cores) plus 5.8 GiB of the binary's peak, not 2,000 CI s. |
| P12 | line-tables-only: target down 50–75 %, setup down at least ⅓ | **held**: target 27→13 GB, archive −61 %, unpack 11.8→4.4 s |
| P13 | splitting against_fab brings shards under 1,006 s | **moot**: its weight is stale, not its size |
| P14 | no tools shard over 20 min after the savings | **not for supply_tier1's and via_ring's** (§6) |
| P15 | ANSWER lines on another channel stop the refusals | stands; F1 |
| P16 | replay can count its work | **revised**: `event_count()` equals n by construction; F2 |
| P17 | the reaper waits on the event | **moot**: a substring match in the test (PR #450) |

## 5. The options

Figures are seconds per run. "Machine" is summed runner time. "Wall" is route start to the last job's end. The audit's labels are kept where they map; my own are O1–O8.

### Cost

**O1 — `gates` refit via `ci/tools-only.tsv`.** Add `fanout_tier1`, `neck_tier1`, `emit_tier1`, `battery_sag_tier1` and `radio_tier1`.

- **Saves:**
  - `gates` falls to 1,934 / 1,657 / 1,974 s per run (these five took 1,742 / 1,421 / 1,872 of it);
  - wall falls to the next floor, the `tools` aggregate at 2,927 / 2,755 / 2,903 s. That's **768 / 342 / 961 s per run**;
  - about 1,680 machine-s.
- **Keeps:**
  - every test runs once in CI, in the image;
  - not a move out of CI, since the shards already run them;
  - only the duplicate host run goes.
- **Costs:** under CLAUDE.md's tiered gate, a change to `aethelgard-cli` then runs these five in the image before the push. That's about 7 minutes more at Furnace's t6 speed (their t6 sum), and `ci/prepush.sh` does it.
- **Smaller alternative:** `fanout` and `neck` only.
  - `gates` comes to 2,769 / 2,332 / 2,838 s, still under `tools` in all three runs, so it gets **the same wall saving today**.
  - Once O2 and O5 shorten the shard path, `gates` is the floor again. Then all five buy about another 800 s.

**O2 — refit `ci/test-weights.tsv` and `ci/colocate.tsv` from CI's three runs, by the REFIT RULE.**

- **What moves:** outline, via_ring, pour_ladder, readiness and supply rise; `against_fab` falls. Shard 1's plan falls from 1,715 to about 800.
- **Colocate readiness:** it's one process instead of up to 12, so S03 is emitted once instead of up to 5 times. That saves at most 4 emits, about 550 machine-s at Furnace speed, more at CI's.
- **Effect:** shards 5, 6, 7 and 14 come toward the mean. The shard path's floor is §6.

**O3 — `SupplyTerminalMissing` before the supply model.**

- **What I found.** `supplies()` (`aethelgard-eda/src/supply.rs:1785`) loops over `power.drop_limits`. Each iteration runs its checks (the terminal on the load, uncounted sinks, the sourcing regulator) and then that limit's copper model.
  - supply_tier1:193 pushes its `VDD_5V` limit after `VDD_3V3`. So `VDD_3V3` is fully modelled (1,234 s, 5.8 GiB) before `VDD_5V`'s check refuses.
  - Inserted first, the same spec refuses in 0.1 s with the same kind (`census/split.tsv`).
- **Option (a), in the fence:** the test inserts its limit first instead of pushing it. Its assertions stay as they are (exit 2, `SupplyTerminalMissing`).
  - **What it loses:** today's input also shows the check fires after another limit has been modelled. A mutant that checks only the first limit would survive (a), and today it would not. I'd name that, or add a planted unit test in eda (outside the fence).
- **Option (b), the engine:** a pre-pass runs every limit's checks before any model. This is the WO's "refuse before the bound", and the test stays byte for byte.
  - **What changes:** for a spec with two defects, say a model-stage refusal on limit 1 and a terminal one on limit 2, the terminal refusal is now named first. Single-defect inputs report the same finding.
  - **What it needs:** the fence widened to `aethelgard-eda/src/supply.rs`'s `supplies()`, which is 4415's parked file. A user's misdeclared limit would then refuse in 0.1 s, not 20 minutes.
- **What either option saves:** one S03 model run in supply_tier1. That takes its peak from 17.3 to about 11.6 GiB, under CI's 15 GiB runner's RAM (O4 is then moot). Its wall at 4 threads falls by a share of 1,912 s that the stage's CI will measure, predicted 300–700 s.
- **Lean: (b)** if the fence can widen; otherwise (a), with the mutant gap named.

**O4 — memory placement for `supply_tier1`.**

- **The problem:** its three concurrent S03 extracts need 17.3 GiB, against a 15 GiB runner.
- **Option (a):** a test-side lock so at most two S03 model runs overlap.
  - It's like `board_tier2`'s `ONE_AT_A_TIME`, so not a weakening.
  - Peak about 12 GiB.
  - Time up by at most one extract, unless O3 removes one, in which case the lock is free.
- **Option (b):** leave it, since it passes today at the RAM's edge.
- **Lean: (a)**, only if O3 is not ruled in.

**O5 — `debug = "line-tables-only"`** in the root `[profile.dev]` and `[profile.test]` (`line-tables.md`).

- **Measured on Furnace:** target 27 → 13 GB; pack archive 4.01 → 1.55 GB; clean build 1m51 → 1m21; unpack 11.8 → 4.4 s.
- **Saves:** on CI, unpack is 100–158 s per shard, so predicted 60–90 s off every shard's setup (1,200–1,800 machine-s). It also cuts tools-build's pack and upload.
- **Keeps:** panics still give file:line. No test changes.
- **Proof:** the stage's CI, with the same test counts.

**C1 (the audit's) — concurrency group.** `group: ci-${{ github.ref }}`, with `cancel-in-progress: ${{ github.ref != 'refs/heads/main' }}`.

- **What it does:** a re-push to a PR cancels the superseded run, about 25,000 machine-s each.
- **On main nothing is cancelled**, so every merge keeps its own result, which is the audit's own wording ("on pull requests").
- **Check names:** none change.

**O6 — fmt and clippy once.** `gates` runs host fmt (3–4 s) and clippy (37–49 s). Shard 0 runs both in the image with `with-tools`, a superset of targets.

- **Change:** drop the host pair.
- **Saves:** 40–53 s of wall.
- **The bridge's fmt and clippy** (2–3 s) aren't in shard 0's `--workspace`, so they stay in `gates`.
- **Check names:** none change.

**O7 — emit memo, or a once-per-run S03 artifact bound by hash.**

- **What it would serve:** 4–6 identical CLI S03 emits per run (supply, via_ring, pour_ladder, readiness, board), each 136 s at Furnace speed. After O2 that's about 600–1,000 machine-s.
- **Wall:** none, unless it lands on a floor shard.
- **Risk:** a misbound memo passes a test on bytes it didn't emit.
- **Lean: not in this WO.**

**O8 — merged CLI test binaries.**

- **Lean: defer to its own WO.** It's well over 600 lines, it touches every test file's `mod common`, and O5 already cuts the link output.

**Small dedupe (named):**

- outline :660 drops the `right` turn from its removal loop, adding `assert_eq!(turned(fixture, "right"), fixture)`, so the dedupe can't go stale. That saves about ⅐ of that test.
- twin's `motor_board` regeneration: skip it.

### Flakes

**F1 — ANSWER lines** (`spike/1920/answer/`).

- **The cause:** libtest's pretty formatter flushes `test NAME ... `, then `ok`, then `\n`, as three separate writes. A test's `/dev/stderr` ANSWER line can land in either gap.
  - In the second gap: `... okANSWER 3200: …` (run 46351692270, shard 8). `ci/shard.sh times()` refuses that one.
  - In the first gap, `times()` already copes: a name followed by other text waits for the next bare result line (`shard.sh:296-300`).
- **The writers:** 10 direct opens of `/dev/stderr`, in `attribute_seeded`, `common/verify.rs`, `common/ready.rs`, `board_tier2`, `twin_tier2` and `campaign_tier2`.
- **Option (a), the WO's words, "a channel the parser can't confuse":**
  - one helper `common::answer(line)` appends to a file the harness names (`AET_ANSWERS`, set by `gates.sh run` and `shard.sh run`). The harness prints that file after the run, so the record stays in the CI log;
  - unset, it writes to `/dev/stderr` as today;
  - no assertion moves.
- **Option (b):** `times()` accepts `(ok|FAILED|ignored)ANSWER <id>:` as that result, and nothing else. Fixtures in `ci/test-shard.sh`.
- **Lean: (a)**, plus one `test-shard.sh` fixture showing the old interleave is still refused, so the parser stays fail-closed.

**F2 — `replay_is_linear_in_events`** (`aethelgard-chaos/tests/bounds.rs`, admitted 17:41Z).

- **Option (a):** time on-CPU nanoseconds from `/proc/thread-self/schedstat` instead of wall time, at the same 15× bound. Run-queue waits are out. It's not a count.
- **Option (b):** a work counter in chaos `src` (records folded), asserted exactly linear. That's deterministic, but outside the fence and in 4417's crate.
- **Lean: (a)** now, (b) to FEEDBACK. If "count the work" means nothing less than a count, rule (b) and widen.

**F3 — the reaper:** done, PR #450, CI green.

**F4 — ScratchUnsafe under `TMPDIR=/tmp/…`.**

- **The cause:** the CLI's `scratch_base()` uses `TMPDIR` when it is set. It refuses (exit 4) when any ancestor is group- or other-writable or isn't owned by root or the caller, and `/tmp` is 1777. Tests inherit the caller's `TMPDIR`.
- **The fix:** the harness pins it. `ci/prepush.sh`, `ci/gates.sh run` and `ci/shard.sh run` export a private 0700 `TMPDIR` under the target directory before any `cargo test`. No assertion moves.
- **Verification:** I'll reproduce the 11 failures before and after, and list them.

### Named, not cheaper

- **`bench-package-s03-bound`** (2,419–2,551 s) asserts every other gate passes, so it can't stop early.
- **The ladder refusals** (`CapacitanceOverBound`, `BuckPourShort`, `FanoutUnmet`) need routed copper. Whether one is certain after the first full step is an engine question, for FEEDBACK.

## 6. Shards over 20 minutes after the savings

- **`supply_tier1`'s shard.** CI's own run step for the binary alone is 1,120–1,861 s, plus setup of 198–251 s, so its best run is already 1,370 s of job.
  - Its floor is one S03 model run plus the S03 emit, wherever its tests land. O3 and O5 lower it, but not under 1,200 s on these runners.
  - **Named:** the floor is the extract's supply model, which is an engine WO, out of this fence.
- **`via_ring_tier1`'s shard.** It has the same floor (:156), and its worst run is 1,559 s.
- **Every other shard** should come to 20 minutes or under after O1, O2 and O5. I'll measure that per shard on the stage's CI, against these three runs.

## 7. Staging

Each stage is its own PR from main, under about 600 lines, and none is merged by me.

1. **`ci/prepush.sh`, the TMPDIR pin, and F1.**
   - `ci/test-*.sh` fixtures prove the script:
     - picks a touched crate's tools-only targets and no others;
     - refuses without the lock and uses `flock -o`;
     - runs host steps on the host and image steps in the image;
     - pins `TMPDIR`.
   - CLAUDE.md's gate line then names it.
2. **O1, O2, O5, C1, O6.** Shown with:
   - both target lists (every target either in `gates` or tools-only);
   - the stage's CI against main's three runs, per shard and per job.
3. **F2**, posted on 4417's bus first. **The outline dedupe.** **O3 or O4**, as ruled.

FEEDBACK is written at the close. It carries:

- the extract's cost as an engine WO;
- the ladder's early-refusal question;
- the mid-census recompiles;
- O7, O8 and F2(b);
- the 4419 S1x seam.

## 8. Asked of the architect

1. **O1:** all five binaries, or `fanout` and `neck` only. The cost is about 7 more minutes of pre-push for a CLI change (2 minutes for the smaller pair).
2. **O3:** (b) the engine pre-pass, which needs the fence widened to `aethelgard-eda/src/supply.rs` `supplies()` (4415's parked file). Or (a) the test lists its bad limit first, with the mutant gap named. Or leave it late.
3. **O4:** the overlap lock, if O3 is not ruled in.
4. **F1:** (a) the file channel, or (b) the parser rule.
5. **F2:** (a) schedstat inside the fence, or (b) a work counter in chaos `src`.
6. **C1:** no cancellation on `main`, as proposed.
7. **O7 and O8:** confirm both stay out of this WO.
