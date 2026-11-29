# AET-WO-4414 — Sentinel-03's emit, profiled and made cheaper, with no byte moved

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** `main`, named in the kickoff.
**Branch:** `wo/aet-4414-emit-cost`.
**Author:** Claude (architect) · **Builder:** strong tier, with a full adversarial pass and a reduction pass.
**Phase:** P4, slice D's follow-up, written 2026-11-28 after the weekly reset. **Cadence:** a measurement and a stop, then the build.

**Why this first.**
- The engine work that follows (the single-join ground split, an RF supply-path lever, a monitor credited only at its part) adds work to the same emit.
- Every PR until then pays the emit's cost in `gates`, three times per run.
- Making the emit cheaper first, with a profile in hand, makes everything after it cheaper and tells the next work order where its own cost will land.

**Grounds.**
- **Roadmap §7.1, "Sentinel-03's emit costs `gates` about 310 s".**
- **`AET-WO-4310a`'s normalization of #419:** `gates`' `cargo test` was about 1,831 s at `86a1f280`'s runner speed, against 1,517 s predicted.
  - The remainder is in three binaries that stay in `gates`, each emitting Sentinel-03: `radio_tier1`, `emit_tier1` and `battery_sag_tier1`. They stay because they reach `verify` or `check drc`.
  - On Furnace, back to back, the emit took 103.3 and 107.1 s on the `4310` build (specification 31), and 143.7 and 147.1 s on the `4413` build (specification 32): **about 39 % heavier.**
  - The board gained U32, C95 and `/U32_RESET`, and lost R90 and C90.
  - Where the 40 s goes is unprofiled: placement, compaction, routing, the capacitance ladder's eight rungs (`crate::route::RUNGS`, `AET-WO-1314`), pours, or `extract`'s judging of each rung.
- `INV-07` (the same specification gives the same bytes), `RUL-20` (the router consults the judge's arithmetic, never its verdict), `AET-WO-1314` D3 (the ladder's selection rule).

> **What this is.**
> - **(1) Measure first.** Commit predictions in `spike/4414/PREDICTIONS.md` before any measurement.
>   - **A profile of Sentinel-03's emit on `main`,** by stage, with wall time and the counts that drive it: rungs routed, router expansions or searches per rung, `extract` calls, pour passes, placement and compaction iterations.
>   - **The same profile on the `4310` build's specification-31 Sentinel-03,** so the 40 s is located by stage, not inferred.
>   - **The three binaries:** how much of each one's time is the emit, and whether any of them emits more than once.
>   - **Stop** with the table and the options. For each option, give its predicted saving, and say whether any emitted byte could move and why not.
> - **(2) Build the ruled options**, so that every committed board's emitted bytes are identical before and after. That means every `examples/*.json` board `emit` accepts, and both `fab/` packages.
>   - Prove it with a hash list: the emitted files of each board, before and after, committed in `spike/4414/`.
> - **(3) Show the gain:**
>   - Sentinel-03's emit time on Furnace, before and after, three runs each;
>   - `gates`' `cargo test` on this PR's own CI run, normalized to `86a1f280`'s runner the way `4310a` did, by the binaries no work order touched.
>
> It is NOT:
> - a change to what the engine emits, on any board;
> - fewer rungs, a different ladder selection, or anything else that changes which board is chosen (`1314` D3);
> - moving a test out of `gates`, or skipping, sampling or weakening one;
> - the ground split, the RF lever or the monitor binding. Those are the next work order's, which this one's profile informs.

## 1. Build

1. **Measure (1).** Stop with the table, the options and your leans.
2. **Build (2) and (3) to the ruling.** Name every source change and the saving it buys.

## 2. Acceptance

- **No emitted byte moves** on any committed board: the before-and-after hash list matches file for file.
- **`fab/sentinel-01-bench/ORDERED.sha256` holds 10 of 10.**
- **The emit is faster by a measured amount, attributed by stage.**
  - The goal is the `4413` increase removed: Sentinel-03 at or below about 105 s on Furnace.
  - If the profile shows the increase is inherent (honest new work for the new parts), say so with the numbers. A smaller, honest gain is a result. A gain bought by changing the output is not.
- **Normalized `gates` time:** with the number of tests in `gates` unchanged, back toward 1,517 s.
- **Determinism:** two emits of Sentinel-03 in a row are byte-identical, and so are emits under `--test-threads` 1 and 2.
- **CI is green.** `ci/shard.sh plan` passes before every push. Weights are refit only by `ci/shard.sh`'s REFIT RULE.

## 3. Fences

- **Fence:**
  - `crates/aethelgard-eda` and `crates/aethelgard-cli`, for performance changes only (placement, compaction, routing, ladder, pours, `extract`'s reading of a rung);
  - `ci/test-weights.tsv` and `ci/colocate.tsv`, by the REFIT RULE only;
  - `spike/4414/`;
  - `docs/work-orders/AET-WO-4414.*`.
- **Not:**
  - `aethelgard-ir` or any specification;
  - any rule or refusal;
  - `RUNGS` or the ladder's selection;
  - any board or package (no package should need regenerating);
  - `ci/tools-only.tsv`;
  - the steering documents.
- No `unsafe`.
- A new dependency is a stop.
- One PR, left unmerged. Write `~/.cache/aet-4414/pr-title-body.md`.

## 5. Adversarial pass, full

- **A cache keyed on less than its result depends on:** two specifications, or two rungs, that collide and get each other's answer. `INV-07` breaks only on the board the hash list didn't cover.
- **A speedup that reorders iteration** (a `HashMap` where a `BTreeMap` was, or a parallel reduction), giving the same bytes today by luck.
- **A shortcut on a refusal path:** a board that should be refused, emitted because a check was skipped for speed. Every planted refusal in the suite must still fire, by name.
- **A gain measured on a warm cache, or on a different runner,** reported as the fix.

## 6. Reduction pass

Every helper added for speed earns its place by the profile. Remove any change that measured under 1 % of the emit.

## 7. Flag-and-stop conditions

- **After (1),** with the table.
- **Any emitted byte moves** on any board.
- **A saving needs a change to the ladder, the rungs or a rule.**
- **A saving needs a new dependency or `unsafe`.**
- **The profile shows the cost is spread thin,** with no stage over 15 % of the increase. Stop with the table rather than chasing small gains.
