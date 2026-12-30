# AET-WO-4435: Tviburi v0.4.0 pinned, then `AET-WO-4417` stages e–g on it (the guarded twin, ahead of Sentinel-02)

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** live `main`. **Branch:** `wo/aet-4435-tviburi-040`.
**Author:** Claude (architect) · **Builder:** `aet1325`, strong tier.
**Cadence:** a measurement (step 0, posted, then ruled), then up to three PRs, each stage under about 600 lines and green on its own, each with an adversarial pass.

**Why.**
- **`AET-WO-4417`'s stages e–g are the P4 work that is written but not built.** Stage e is `AET-WO-4500`'s (Sentinel-02's) named precondition (`roadmap.md` §5, "4417 stages b–e merged").
- **Stage e waited on Tviburi's audit work** (`TVI-WO-1309`, in v0.3.0, pinned by `AET-WO-4420`).
- **Stage f was ruled (a′), "DShot unguarded, named in the verdict"** (4417 FEEDBACK Q1), because v0.3.0's timer guard refused every DMAR write. **Tviburi v0.4.0 changes that:** `TVI-WO-1315` puts DShot under the guards (option (c)), and its notes say what a consumer must wire.
- **So the pin and e–g go together, on v0.4.0.** Exit clauses 2 and 4.

**Inputs.**
- **Tviburi v0.4.0:**
  - notes at `ClearForge-LLC/tviburi` `docs/releases/v0.4.0.md` (#157). **Read the notes, not `TVI-WO-2101`'s step 0:** its adversarial pass corrected three points;
  - release `sha256:068be6f7…0326`, tarball `sha256:59c6a326…2ad`, built and reproduced by the release job's run 52706978893 on `0166dc9a`.
  - **The tag is published only after Scotty's go.** Step 0 can use that run's artifact, but the pin (step 1) waits for the published release.
- **`AET-WO-4417.md` and its FEEDBACK:** the F25 switch (`Ready.tviburi`), F32's refusal names, Q1–Q3, and the `4417g` ruling.

> **What this is.**
> 0. **Step 0, a measurement, posted before any build.** Against v0.4.0's artifact, with Aethelgard main unchanged except for a scratch binding change:
>    - **The binding:** what has to change to bind v0.4.0:
>      - `container/check-tviburi.sh:50` and the twin's `FORMAT` (`aethelgard-twin/src/tviburi.rs:88`), MANIFEST 3 → 4, and their tests;
>      - the `image` line;
>      - anything else the notes' "What changed for a consumer" §1 and §5 require.
>    - **Every board, guarded** (every `examples/` spec that boots, plus Sentinel-03's HSE replay and the bench scenarios): run each guarded under v0.4.0. **A table:** board, refusals by rule, records, wall time and peak memory.
>      - Classify each refusal: (i) a real firmware or specification fault, naming it; (ii) a guard limit, citing the notes' known limits; or (iii) Aethelgard's own wiring.
>      - **The clock-off enable refusals (#110) and `TVI-RCC-VOS` are the likeliest. Name every one.**
>      - **A refusal on a shipped board that is class (i) is a stop:** post it. It's a real bug.
>    - **DShot:** does Aethelgard's platform emitter wire `tviburiTimer1: UpdateDmaRequest -> tviburiDmamux1@15` (and TIM8 `@51`)? What does a guarded DShot board (Sentinel-03 or the bench) give under v0.4.0: zero refusals, as Tviburi's own rehearsal did?
>      - **Recommend re-ruling stage f from (a′) to (c),** if the numbers hold.
>    - **Memory:** the S03 guarded boot against the 1 GiB margin (`roadmap.md`, `4417` stage e asserts it).
>    - **Staging:** a proposal for at most three PRs (the pin; e; f with g, or f and g apart), each with its size estimate.
> 1. **The build, as ruled:**
>    - the pin;
>    - stage e, the guarded opt-in from the specification, with its bump. `Ready.tviburi` is set from the spec, the F32 names are documented, and the end-to-end fixtures run;
>    - stage f, as re-ruled;
>    - stage g: stock named in every verdict, every moved verdict listed.
>
> It is NOT:
> - Sentinel-02;
> - a Tviburi change. A guard limit is posted for Tviburi's backlog, never patched here.

## Acceptance

- Step 0 posted and ruled.
- Each PR green, each with an adversarial pass.
- Every board's guarded result tabled in FEEDBACK.
- `final` against main per PR: each moved verdict listed and explained; no fab byte moves unless named.
- 4417's FEEDBACK closed with a pointer here.

## Flag and stop

- A class (i) refusal on a shipped board.
- A guard refusal that needs a Tviburi change to clear.
- The S03 guarded boot over the 1 GiB margin.
- A stage over about 600 lines.
