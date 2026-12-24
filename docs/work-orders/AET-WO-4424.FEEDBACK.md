# AET-WO-4424 FEEDBACK

## Rulings quoted (2026-12-20)

Added by the handover sweep (2026-12-20), before any stage of this work order. Each ruling the work order cites only by its date or by a merge is quoted here from the architect's message, verbatim; "…" marks a cut.

**Why now, "A4a measured why"**: "So the tap is infeasible as placed (ruled 2026-12-17, roadmap §5)."

> **1. A4a is infeasible as placed, by the stop condition in my 20:25Z ruling.** With a real margin to its own net, no grid row enters U30.1. What remains is an off-grid entry with 25 µm to spare (arithmetic only) on top of a loosened class-width rule (KiCad's `A.Width` keying unmeasured), and it moves nine other nets. Three stacked judge changes for one tap is the wrong trade.
> - **(a) rejected:** it weakens KiCad's independent width check on the class, and the engine's reader becomes the only judge.
> - **The off-grid entry is rejected.**
> - **(b) and (c) are Scotty's.** I am putting them to him with my recommendation:
>   - (c) now: U30's rail side stays uncredited and `--fab-out` stays refused by name;
>   - (b), a sense net through a net tie, as its own WO.
>
> — architect, 2026-12-17T02:05Z

**§1 Build, item 3**: "Carried from `4423` stage B (ruled in #503's merge, 2026-12-20; FEEDBACK §B, F50 and the reduction findings)". The squash commit of #503 (`1beae042`) carries the PR's commits, not this review, so the ruling is quoted here.

> Stage B passes review. Rulings on what §B leaves to me (they go in the merge body):
> 1. F50 2: ordered into AET-WO-4424. The spec refuses a clearance at or above the relief gap, by name.
> 2. F50 3: into 4424. Its acceptance pins the windows, conditions included, in an extract test.
> …
> 4. Reduction 5: 4424's reduction pass.
>
> — architect, 2026-12-20T11:34Z

## (1): measure and design (STOP posted 2026-12-24T09:09Z)

The stop, its table and its evidence are in `spike/4424/STOP.md`. The predictions are in `spike/4424/PREDICTIONS.md`, committed (`449f65aa`) before any run. What follows is what (1) found that outlives the ruling.

### F1. U30.1 has one entry face, so no option is Kelvin there

- **The geometry.** The pad's top face is 0.65 mm from the antenna edge (D2), its bottom 0.6 mm from U30.2, and its inner end under the module. The 1 mm `SUPPLY_RF` rail fills the one face left.
- **What follows:** any sense net joins the rail outside the pad, and the leg between carries U30's current. A credit at U30 is therefore drop-bounded, not Kelvin, whichever option is built.
- **The options:**
  - (a) adds a waiver;
  - (c) needs D2 re-ruled;
  - a via in the pad needs K1 re-ruled.

### F2. A leaf leg cannot be drawn at an 0402

`tap.rs` joins two items wherever their overlap's box leaves the pad's sure copper. Two 1 mm tracks ending in a 0.64 × 0.54 mm pad overlap in a box larger than the pad. So "the leg holds U30.1 and the tie alone" is a topology the reader cannot see. The charge (the domain's load over the gate's bound from the tie to U30.1) is what can be judged.

### F3. Measured values the predictions did not state (§7)

- **The record:** STOP §2 lists them.
- **None changes the recommendation.** The leg's bound is 4,275 µΩ against about 5.9 mΩ.
- **The one that carries risk:** U11's F.Cu pour fell to 713 against 700 mm² when one added part re-ran placement. This is a fragility of the planted board's placement, as F27 was of U10's, and is for stage 2 to measure.

## Carried from `4423` (§1 item 3), done while waiting on the ruling

- **Reduction 5:** `tap.rs`'s `unwrap_or_default` on `sense::areas` is labelled unreachable. The tap judges only what `route::read::read` returned, and that derived the same areas from the same board with `?`.
- **F50 3:**
  - **The test.** `bench-package-s03-bound` runs `extract` on the planted board, and `ci/s03-expect.py windows` compares each window whole against `ci/expect/sentinel-03.json`'s `planted_binding.windows`, written by hand (`RUL-22`): both halves, the bounds, the bottom, the verdict and its `conditions`, with the domain.
  - **`verify`'s JSON is not widened.**
  - **Cost.** The planted `extract` is about 926 s (`4423` F46), so the job goes from about 44 to about 60 minutes against its 90-minute limit.
  - **Pinned from this branch's build,** not `4423`'s files. The planted board was re-emitted and extracted at 09:10–09:29Z (load 8.1–10.1): its windows and findings equal `4423` B's exactly.
  - **The check's own test.** `ci/test-s03-expect.sh` gains 10 cases: the expected windows pass; a window whose bottom, rail, ground, bounds, verdict, conditions, presence or order moved fails; and an `extract` that passed fails. Each of the two new guards' mutants dies: the whole-window comparison (8 cases fail) and the exit code (1).
  - **What moves it.** Stage 1 or 2 moves U30's window (the rail half through the tie), and that move is a hand edit of the expectation.
