# AET-WO-4430: no stranded ground piece and no read-back refusal goes unreported

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** live `main` (from `6c996ebb`, #566).
**Branch:** `wo/aet-4430-stitch-reports`.
**Author:** Claude (architect) · **Builder:** `aet4415`, strong tier, with an adversarial pass and a reduction pass.
**Phase:** a §7.1 follow-up to `AET-WO-4427` (a).
**Cadence:** one build stage, one PR.

**Why.** #566 (`AET-WO-4427` (a)) stitches each F.Cu GND piece that a sense branch's keep-out strands to the In1 plane. Its second independent review (of `e22fae2d..1053779d`) was clean, but it found two paths where the engine says nothing about something it didn't do. Both are latent: Sentinel-03 stitches every piece and emits with the same exit codes.
1. **A silent drop.** A stranded piece where no point passes `fits` gets no stitch and no note. The reviewer's input: `walled(false)` with a B.Cu serpentine leg of the sense branch over the piece. The board passes `check` and `connectivity`, and `stitching` returns `{vias: [], refused: [], capped: false}`. This predates #566.
   - F15 called the mutant "`stands_in` inside `fits`" equivalent. It isn't: it turns a reported refusal into a silent `continue`.
2. **A read-back refusal masked as "unrouted".** `pcb.rs:3900-3906` turns an `extract::read` refusal into `EmitError::Internal`. `laddered` then stores it in `first_error`, marks the rung "unrouted" and skips it, so the refusal's reason is lost. On main before #566, the ladder's own read aborted as `LadderRefused`. #566 extends this path to every board with sense branches.

> **What this is.**
> 1. **Every stranded piece left without a stitch is reported:** the condition is `!placed`, not `turned_away`. The note names the piece's start and area, and why: no point fits, every tried point was refused, or the cap was hit. The reviewer's input is a plant. The mutant "`stands_in` inside `fits`" and the mutant "the report dropped" are each killed.
> 2. **A read-back refusal keeps its reason.** It is never recorded as an unrouted rung. The mechanism is the builder's (for example: write the bare board and let the ladder's own read refuse as on main). It comes with a plant, and a mutant that masks it again, killed.
> 3. **`AET-WO-4427` B6's emit-notes fixture:** a spec whose routed board has a piece the finder can't stitch, so `emit`'s output carries the note through the `.chain(...)` line. A mutant drops that line, killed. If no spec within the router's reach gives such a board, stop and post what was tried.
> 4. **The nits:**
>    - after a refusal and then the cap, a piece gets one note that says which happened, and `StitchRefused` no longer says "every point" when not every point was tried;
>    - `stitch_notes` doesn't run the finder a third time to repeat `extract::read`'s `connectivity` (a reduction).
>
> It is NOT:
> - a change to where stitches go on boards that stitch today;
> - placement retry (the next work order);
> - the CI shard weights.

## Acceptance

- **The plants:** (1) and (2) are refused or reported by name; (3) shows the note through `emit`.
- **The mutants** are killed.
- **No board moves:** `sentinel-03.kicad_pcb` stays `cc1fcd8d`, and every other board is byte-identical to main.
- **The s03 emit** time is reported against main (it must not rise past #566's 74 s by more than noise).
- **The whole suite and `final-a` pass,** CI is green, and FEEDBACK is written.

## Flag and stop

- If reporting `!placed` pieces adds a note on a shipped spec that `ci/expect/s03-bound-fill.tsv`'s `a3` rows (or the spec's own fill record) do not account for, stop: that's a piece we thought was stitched. **Amended 2026-12-28T20:25Z** at the builder's stop: Sentinel-03's four `StitchUnfit` notes are known unstitched islands (#566's `a3` header: 12 stranded, 6 stitched), so they are expected, and are pinned in `ci/expect/s03-stitch-notes.txt`, each mapped to its `a3` row.
- **Ruled 2026-12-28T21:05Z:** the writer's fan-out read-back (`AET-WO-4415b`) takes the same `ReadBack` error, in this WO: it is the same rule. It has no plant (no spec gives a fanned board that doesn't read back), and is named in FEEDBACK.
- If (2)'s fix changes any board's bytes or any exit code on the shipped specs, stop.
