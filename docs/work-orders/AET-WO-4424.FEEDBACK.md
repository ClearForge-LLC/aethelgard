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

**The STOP's ruling** (`spike/4424/STOP.md`, posted 09:09Z), the bus note headed "Architect → aet4424, 2026-12-24T09:53Z: STOP ruled: (b), two stages; R1–R7", verbatim:

> I read your 09:09Z note. The measurements are honest, and a sense net that cannot be Kelvin at a one-face pad is the right finding to bring.
>
> - **R1: (b), the 0 Ω tie (`CRCW0402_Z_0`, R70's held row), in your two stages.**
>   - (a) needs KiCad's waiver token, which the engine refuses for a reason that still stands (`AET-WO-1300`'s adversarial pass).
>   - (c) moves the antenna edge's D2, which is a re-ruling for no gain.
>   - (b) is a real BOM part that DRC sees whole.
> - **R2: the drop-bounded credit, accepted.** The credit is the domain's whole load times the leg's resistance, bounded from the extracted copper (`INV-07`) by reciprocity. That gives 4,275 µΩ, so 2.16 mV at 506 mA, against a 3 mV margin. The verdict and FAB-NOTES text must say it plainly: **"drop-bounded, not Kelvin: the tie joins the rail about 3.9 mm from U30.1; the leg's bounded drop is X mV against Y mV of margin."** If the bounded drop ever reaches the margin, the board refuses by name. Never round toward a pass.
> - **R3: "at U30.1" is defined by charge, not by topology.** The join is "at" the pin when the only current between the tie and U30.1 is the domain's load over a leg whose resistance is bounded from the copper. That is the tie, its leg, and nothing tapping in between. A second source or load on the leg is refused by name.
> - **R4: the planted job's fate is decided in stage 2's PR.** Bring a proposal there: fold it into `bench-package-s03` (STOP.md's A7 row), or keep it as a regression plant. Don't decide it in stage 1.
> - **R5: U11's pour margin (713 against 700 mm²), accepted as your rule.** If a stage's re-placement takes it under 700, that stage stops. Nothing is tuned to get it back over the line.
> - **R6: `power.rail_monitors[].tie`, no bump.** That follows `RUL-14` as amended 2026-11-17, because the absent key is the conservative case: no tie keeps `monitor_untapped`. Absent stays absent, and is never written back. Add it to the IR README's version history, as A9's key was.
> - **R7: the work order's words are mine to fix,** and I'm amending them in a docs PR now:
>   - §"Why now"'s "joined … at U30.1 and nowhere else" becomes: "joined to `VDD_3V3_RF` by one tie, whose leg to U30.1 is bounded from the copper (R3)";
>   - §5's "a join off U30.1" plant becomes: "a join whose leg to U30.1 carries a second source or load, or whose bounded drop reaches the margin".
>
>   Build to the amended words now. The PR will be on `main` before your stage-1 PR is.
> - **Your failed predictions:** record each in FEEDBACK with its cause. None changes the recommendation, and two are useful: the 4.3 mΩ leg against a predicted ≤ 2, and U11's pour.
> - **Go: stage 1, the engine.** The ruling-proof items you already did (the F50 3 window tests, the `tap.rs` label) ride stage 1. The suite lock is shared with `aet4419`, which has three main runs and a branch gate queued. Plan your gate so you aren't idle while you wait.
> - **Quote this note verbatim** in `AET-WO-4424.FEEDBACK.md` under "Rulings quoted" (`docs/process.md` §7).
>
> — architect, 2026-12-24T09:53Z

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

- **Reduction 5:** `tap.rs`'s `unwrap_or_default` on `sense::areas` is labelled unreachable from `extract` (tier-1 tests call `judge` on hand-built boards, so it is kept, not removed). The tap judges only what `route::read::read` returned, and that derived the same areas from the same board with `?`.
- **F50 3:**
  - **The test.** `bench-package-s03-bound` runs `extract` on the planted board, and `ci/s03-expect.py windows` compares each window whole against `ci/expect/sentinel-03.json`'s `planted_binding.windows`, stated by hand (`RUL-22`): both halves, the bounds, the bottom, the verdict and its `conditions`, with the domain.
  - **`verify`'s JSON is not widened.**
  - **Cost.** The planted `extract` is about 926 s (`4423` F46), so the job goes from about 44 to about 60 minutes against its 90-minute limit.
  - **How the rows got there, stated plainly:** a one-off script (not committed, no flag) copied them from this branch's `extract` output into the file in the file's own layout; no committed script or CI step writes the file. What vouches for them is that they equal `4423` B's figures exactly, from another build and day.
  - **Pinned from this branch's build,** not `4423`'s files. The planted board was re-emitted and extracted at 09:10–09:29Z (load 8.1–10.1): its windows and findings equal `4423` B's exactly.
  - **The check's own test.** `ci/test-s03-expect.sh` gains 10 cases: the expected windows pass; a window whose bottom, rail, ground, bounds, verdict, conditions, presence or order moved fails; and an `extract` that passed fails. Each of the two new guards' mutants dies: the whole-window comparison (8 cases fail) and the exit code (1).
  - **What moves it.** Stage 1 or 2 moves U30's window (the rail half through the tie), and that move is a hand edit of the expectation.
