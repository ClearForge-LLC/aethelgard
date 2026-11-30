# AET-WO-1920 — CI's heaviest tests made cheaper, with no test weakened; the weights refit; the pre-push gate scripted

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** `main`, named in the kickoff.
**Branch:** `wo/aet-1920-test-cost`.
**Author:** Claude (architect) · **Builder:** strong tier, with a full adversarial pass and a reduction pass.
**Phase:** P4, CI headroom (after `1919`). Written 2026-11-30. **Cadence:** a measurement and a stop, then the build.

**Why (Scotty, 2026-11-30):** "if you see a clear path to reducing memory and time spent on the tests then I'm all for it", with "I don't want to regress or make the tests weaker". Every PR pays the heaviest tests' cost, in CI and on Furnace.

**Grounds, measured this week.**
- **Refusals that arrive after the expensive work:**
  - `bench-package-s03-bound` takes 44.6 min, 42.2 of them in the one `verify --fab-out` step that refuses at `monitor_untapped` (#429 CI);
  - `supply_tier1`'s `a_limit_on_a_domain_the_load_does_not_use_is_refused` spends a full Sentinel-03 extract (about 2,190 s on CI) to reach `SupplyTerminalMissing` (`4415` FEEDBACK F14).
- **Shards over the REFIT RULE's 20 minutes:**
  - shard 14 (`via_ring_tier1`, 38–49 min);
  - shards 7 and 15 (34.6 and 32.2 min on #437's run);
  - the `supply_tier1` block before `4415c1`'s split. Its rows were refit from one run (1193 and 305 s).
- **Memory:** a whole-workspace `cargo test` in one container on Furnace needs about 24 GiB at 6 test threads. Two runs at 16 GiB were OOM-killed in `supply_tier1` (`4417b` F15). No one has measured memory per test binary.
- **Flakes with known causes:**
  - `attribute_seeded.rs`'s `ANSWER` lines go to `/dev/stderr` past libtest's capture (lines 393, 401, 491, 842). One landed after another test's `ok`, and `ci/shard.sh`'s parser (line 293) refused the log (#439's run 46351692270, shard 8; the same pair passed on `main`);
  - `cli_backlog_tier1`'s reaper timing under load (`4416` FEEDBACK).
- **The pre-push gate**, ruled 2026-11-30 and written into `CLAUDE.md`: `ci/gates.sh run`, plus each `ci/tools-only.tsv` target in a touched crate, under `flock -o ~/.cache/aet-architect/full-suite.lock`. It is applied by hand today.
  - **Two traps found applying it (2026-11-30):** plain `flock` leaks the lock's descriptor into the tests, and `adversarial_1300`'s symlink test refuses `SandboxUnavailable` ("inherited without close-on-exec: [3]"), stopping `gates.sh` early; and `ci/gates.sh` and `ci/test-shard.sh` need jq and zstd, which the tools image lacks, so they are host steps.
  - **The audit's measurements** (4-core container, 60 min, 62 of 184 binaries): `outline_tier1` 1,136 s, `fanout_tier1` 431 s and `hot_plug_tier1` 250 s repeat Sentinel-03's emit (1,818 s for 24 tests); 11 tests in six binaries fail `ScratchUnsafe` when `TMPDIR` is under `/tmp`.
- `INV-07`, `INV-08`; `RUL-12`; `ci/shard.sh`'s REFIT RULE.

> **What this is.**
> - **(1) Measure first.** Commit predictions in `spike/1920/PREDICTIONS.md`.
>   - **Every test binary's wall time and peak memory,** in the pinned image on Furnace, one binary at a time. Then the CI times from the last three green runs on `main`. Rank them.
>   - **For each of the ten most expensive binaries, where the cost goes:** emits, extracts, Renode boots, Kani proofs, repeated setup. And whether the same expensive input is computed more than once, across tests or across binaries.
>   - **Each candidate saving, with what it keeps:**
>     - **Refuse before the bound:** a refusal that today arrives after a full extract or `verify`. Can it be judged from what is already known, without computing the expensive part? Say which gate order changes and which findings the refusal still reports.
>     - **Shared expensive inputs:** a Sentinel-03 emit or extract computed once per binary (a `OnceLock` fixture) or once per CI run (a committed or cached artifact bound by hash), where tests recompute it now.
>     - **Thread and memory placement:** which binaries can't share a shard, and the plan's memory, not only its time.
>     - **The refit,** from measured rows.
>   - **Stop** with the table, the options, each one's predicted saving, and your leans.
> - **(2) Build to the ruling.**
>   - **`ci/prepush.sh`**: the tiered gate as a script. It derives the touched crates from `git diff` against the merge base and runs the matching tools-only targets, under the lock. `CLAUDE.md`'s gate line then names it.
>   - **The ruled savings.**
>   - **The two flakes' causes fixed:** the `ANSWER` lines on a channel the parser can't confuse; the reaper's timing bound.
>   - **The weights refit,** by the REFIT RULE, from this work order's own measurements.
>
> It is NOT:
> - removing, skipping, sampling, weakening or moving a test out of CI;
> - fewer rungs, a different ladder, or any change to what the engine emits for an accepted board;
> - a raised timeout or memory ceiling;
> - the steering documents.

## 1. Build

1. **(1).** Stop with the table and the options.
2. **(2), to the ruling.** Each saving is its own commit, measured.

## 2. Acceptance

- **No test is weaker.**
  - **Every test's assertions are unchanged**, shown by a diff of the test functions' bodies, except where a shared fixture replaces a local computation of the same value. Each such replacement is listed, with the value's equality shown.
  - **Every planted refusal still fires by name.** A refusal that now arrives earlier reports **the same findings** it reports today. If it can't, that refusal stays late: name it.
  - **Mutants:** every guard a moved computation touches still has a mutant that kills it.
- **Every committed board is byte-identical,** by a hash list. `ORDERED.sha256` holds 10 of 10.
- **The saving is measured,** by binary, before and after, in time and peak memory on Furnace, and on this PR's CI against `main`'s last three runs.
- **No tools shard over 20 minutes** on this PR's CI, or the remaining one named with its cause.
- **`ci/prepush.sh`** is tested: it picks a touched crate's tools-only targets and no others, and it refuses to run without the lock. It takes the lock with `flock -o`, runs the host steps on the host and the image steps in the image, and pins `TMPDIR` so no test depends on the caller's.
- **CI is green.** `ci/shard.sh plan` passes before every push.

## 3. Fences

- **Fence:**
  - test files and their shared fixtures;
  - `ci/` (the shard plan, weights, the parser, `prepush.sh`);
  - a gate's order in `verify`, `extract` or `emit` only where the stop rules it and the reported findings are unchanged;
  - `spike/1920/`;
  - `docs/work-orders/AET-WO-1920*`;
  - `CLAUDE.md`'s gate line, once `prepush.sh` exists.
- **Not:**
  - `aethelgard-ir` or any specification;
  - what the engine emits for an accepted board;
  - `examples/` and `fab/`;
  - the steering documents.
- No `unsafe`.
- A new dependency is a stop.

## 5. Adversarial pass, full

- **A shared fixture that hides a difference:** two tests that used to compute different inputs now share one.
- **An earlier refusal that drops a finding** the late path reported.
- **A cached artifact not bound by hash:** a stale value that passes because nothing recomputes it.
- **A plan that fits time but not memory:** two heavy binaries in one shard on a 16 GiB runner.

## 7. Flag-and-stop conditions

- **After (1),** with the table.
- **A saving needs a test weakened, or a reported finding dropped.** Name it and leave it.
- **A saving changes an emitted byte** of any committed board.
- **The measurement shows the cost is spread thin,** with no binary over 5 % of the total. Stop with the table rather than chase small gains.
- **A stage exceeds about 600 lines.** Propose a finer split.
- One PR per stage, left unmerged. Write `~/.cache/aet-1920/pr-title-body.md`.
