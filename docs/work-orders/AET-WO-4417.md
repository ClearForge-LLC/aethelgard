# AET-WO-4417 — the guarded twin before Sentinel-02: Tviburi v0.1.0 pinned, and any refusal fails `verify`, measured first

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** `main`, named in the kickoff.
**Branch:** `wo/aet-4417-tviburi-gate`.
**Author:** Claude (architect) · **Builder:** strong tier, with a full adversarial pass and a reduction pass.
**Phase:** P4, ahead of `AET-WO-4500`, written 2026-11-29. **Cadence:** a measurement and a stop, then the build in the stages the ruling names. Each stage is its own PR (`4417`, `4417a`, …).
**Pace:** at most two builders. `AET-WO-4415` runs beside you in `aethelgard-eda`'s router, pours and `supply.rs`. Stay in `aethelgard-twin`, the CLI's twin path (`renode.rs`, `verify`'s twin gates, the records reader) and the tools image. Merge `main` before touching any file 4415 has changed.

**Why now (Scotty, 2026-11-29).**
- The Grok audit of 2026-11-29 found that no Aethelgard work order owns the Tviburi integration (`docs/reviews/2026-11-29-grok.response.md` §2 #1).
- Sentinel-02 (`AET-WO-4500`) is the first board ordered on a twin verdict for flight firmware. Today that verdict comes from stock Renode, the platform that passed the SPI1 MODF scar (northstar §2).
- **Scotty ruled:** pull a slice of Tviburi's Phase 2 ahead of `4500`. The roadmap had the integration "after P4".

**The slice, corrected before it was built.**
- The response named consumer items A1–A4 and D3 as the slice. **That understated it.**
- D3 passes a run only on each guard's witness and end. A guard runs only on a platform emitted from the release's class map (B1, B2, B6–B8), with the board's properties declared (C1–C3: the crystal, the revision, the ADC levels).
- Tviburi's own verdict names those first (`TVI-WO-1205.verdict.md`, "Into Phase 2").
- So the slice is: A1–A4; D2–D5; and the B and C items that a witnessed, refusal-free run on Sentinel-02 needs. Part (1) measures which ones.

**Grounds.**
- **The release:** Tviburi v0.1.0 (`tviburi/docs/releases/v0.1.0.md`).
  - Release hash (the MANIFEST's sha256, and every witness's `model_version`): `sha256:0b9fff7e499374d5687b98da1546cdd5c563608cc9c1a6f590aaf0e689676003`.
  - Ledger: `sha256:6275b2c6322f2daeda504e1eaa72c3840fe32425e2e09dd86d92ca1f97188f5b`.
  - Tarball: `sha256:f364ecc7668ade34d2bcb89aba5d2711633d0a11372c380294ea2aa0b4fb76c1`.
  - It is built for Renode `1.17.0+20260907gitf1dd1b4af.aet1605`, the build our image runs.
  - Its binding check is `spike/2100/consumer-verify.sh` in Tviburi (`RUL-10` (f)). **Pin the release hash, never a name or a path** (`RUL-10` (c)).
- **The consumer's checklist:** `tviburi/docs/work-orders/TVI-WO-1205.consumer.md`, read in full before anything else. That's 37 items and section G.
- **The timer seam** (roadmap §7.1, "The Phase 2 seam for timers: ours is the base"; `4412` FEEDBACK §6 (2)):
  - Tviburi's `GuardedSTM32_Timer` refuses `UDE`, `CCxDE`, `DCR` and every `DMAR` write, so DShot cannot run under it.
  - Sentinel-02 is a DShot board.
  - `aethelgard-twin/src/retype.rs` already cancels and restates TIM and DMA on foreign platforms, with Aethelgard's own models. Tviburi's class map restates `dmamux1`, the DMA routes, TIM1 and TIM8 too.
- `RUL-13`: the boot's 1.5 GiB ceiling (A4). `INV-06` (refuse, never a default), `INV-07`, `INV-08`.

> **What this is.**
> - **(1) Measure first.** Commit predictions in `spike/4417/PREDICTIONS.md` before any measurement.
>   - **Where Tviburi enters.** Name the files and functions for each of these: the tools image (the pin and the binding check); the platform emitter (generated and foreign); the Renode invocation (`include`, compiler cache, synchronous logger); the records reader; `verify`'s gate; the verdict and its trace header.
>   - **A guarded run by hand.** Apply v0.1.0 in scratch to each run that `4500`'s gates will take, with Tviburi's `tests/1301/replay-1301.sh` as the reference emitter. The runs:
>     - the generated firmware's `verify` runs on `sentinel-02-bench` and `sentinel-02-bench-hse8`;
>     - the foreign ArduPilot run on Sentinel-02's platform (the `4400e` run), unarmed and armed with DShot set.
>
>     For each run, record:
>     - whether it loads;
>     - whether every restated instance gives its witness and end;
>     - every refusal, by code, record and PC;
>     - peak RSS against 1.5 GiB;
>     - wall time against the stock run.
>   - **The item table.** Every item, A1–F6 and G, gets one row. Each is one of three things: needed for this slice's witnessed pass; needed only for text or correctness, so it follows in Phase 2 proper; or not needed, with the reason.
>   - **The timer and DMA seam,** measured and not assumed.
>     - Does DShot on Sentinel-02 refuse under Tviburi's TIM1 guard?
>     - Do `retype.rs`'s restatements and the class map's restatements conflict (two restatements of one name, or a route left on a cancelled entry)?
>     - Options, each with its cost:
>       - (a) leave TIM1 and TIM8 (and any instance `retype.rs` owns) unrestated, if the release and its witness check admit a subset. Measure that admissibility, and name those instances as unguarded in the verdict;
>       - (b) port the guard onto `AethelgardSTM32Timer` (a Tviburi work order, coordinated);
>       - (c) anything better the measurement shows.
>   - **Which boards opt in.** Every board, or Sentinel-02 and its fixtures first, chosen how? Lean to the form that leaves every other board's verdict byte-identical (`INV-08`). Say what a board declares, and what is refused if it is absent (`INV-06`).
>   - **The gap list the verdict carries:** the guarded instances, from the MANIFEST's `restate` and `retype` lines, and the unguarded ones, from the ledger's `model` rows. This is the README's guarded and unguarded line, which follows this work order.
>   - **The cost:** lines per part, CI time with the guarded runs, and image size.
>   - **Stop** with the table, the options, a staging proposal (each stage green on its own) and your leans.
> - **(2) Build to the ruling, stage by stage.**
>
> It is NOT:
> - all of Tviburi's Phase 2. E, F and the items the table defers follow in their own work orders;
> - any change to Tviburi. A finding about Tviburi goes in FEEDBACK, for a Tviburi work order;
> - Sentinel-02's specification or `4500`;
> - a softer gate. A refusal is never excluded by a blanket rule (E1).

## 1. Build

1. **(1).** Stop with the table, the options and the staging proposal.
2. **(2), one stage per PR,** in the ruled order. Each stage closes with the adversarial and reduction passes and its FEEDBACK section.

## 2. Acceptance (whole work order)

- **The pin:**
  - the image build runs the binding check against the release hash, and a tarball with one byte changed fails the build;
  - the verdict and the trace header carry the release hash and the ledger hash (A1).
- **The run:**
  - the overlay is hashed against the MANIFEST before `include`;
  - the compiler cache is off;
  - the logger is synchronous (A2, D1).
- **The gate:**
  - `verify` on each opted-in board fails, by a named gate failure carrying the refusal's code, on any Tviburi refusal;
  - it fails by name on a missing witness or end, a wrong release constant, or a recorded-mode witness (A3, D3). Each is planted and each has a mutant;
  - `[ERROR]` lines are read as records, not as a failed load on their own (D4).
- **The scar:** a firmware that trips MODF on Sentinel-02's SPI1 fails `verify` on the guarded twin, where stock Renode passes it.
- **Memory:** every guarded run peaks under 1.5 GiB (A4). **Amended 2026-12-02:** the cap is 1 GiB since #463 (A4 amended, Tviburi #85). In CI, every guarded run peaks at or under **943,718 KiB** (1 GiB less 10 %), asserted from the verdict's `memory`. If one doesn't, it's a stop, and the cap rises by the fallback rule (1.25 GiB, same margin).
- **Every board not opted in is byte-identical,** by a hash list. `ORDERED.sha256` holds 10 of 10.
- **CI is green.** `ci/shard.sh plan` passes before every push.

## 3. Fences

- **Fence:**
  - `aethelgard-twin`;
  - the CLI's twin path (`renode.rs`, `verify`'s twin gates, the records reader, `doctor`'s report of the pin);
  - the tools image's definition, for the pin;
  - `ci/`, for the new runs and their weights by the REFIT RULE;
  - `aethelgard-ir`, only for a board property or opt-in the stop rules, with the version bump named;
  - fixture boards and their tests;
  - `spike/4417/`;
  - `docs/work-orders/AET-WO-4417*`.
- **Not:**
  - the Tviburi repository;
  - `aethelgard-eda` (4415's);
  - `examples/sentinel-03.json` and `fab/`;
  - the steering documents.
- **The Tviburi release is the one new input admitted,** by its hash. Any other new dependency is a stop.
- No `unsafe`.

## 5. Adversarial pass, full

- **A pass with no guard running:** a platform that never restated an instance, so no witness is expected and none is missed.
- **A refusal excluded by a rule:** a harness access (`pc: "none"`), or a DMA-caused refusal, excused without naming that access (E1).
- **A wrong overlay passing:** the compiler cache on, an edited `Tviburi.cs`, or a recorded-mode witness (A2, A3).
- **A route left on a cancelled name** (B1, B7, the `as "<stock name>"` trap), which binds with no error.
- **The verdict claiming a guard it doesn't have:** an instance named guarded that the run never restated.
- **An existing board moving a byte** by a default where the opt-in is absent.

## 7. Flag-and-stop conditions

- **After (1),** with the table.
- **A refusal on Sentinel-02 that is our firmware's or our platform's real fault.** Stop and report it; that is what the gate is for.
- **The release cannot be applied without changing it.**
- **A guarded run over 943,718 KiB in CI** (amended 2026-12-02 from "over 1.5 GiB"; the cap is 1 GiB since #463).
- **A board property the guards need is held nowhere** (the crystal, the revision, an ADC level).
- **A stage exceeds about 600 lines.** Propose a finer split.
