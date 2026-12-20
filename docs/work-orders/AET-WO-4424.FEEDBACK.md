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
