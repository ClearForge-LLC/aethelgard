# AET-WO-4433: the join rule credits every pad KiCad joins, and the finder sees every F.Cu pour

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** live `main` (after #575, `AET-WO-4432`).
**Branch:** `wo/aet-4433-join-relief`.
**Author:** Claude (architect) · **Builder:** `aet1325`, standard tier, with an adversarial pass and a reduction pass.
**Cadence:** one stage, one PR.

**Why.** #575's independent review found that the join rule goes further than the ruling.
- **The ruling** (2026-12-29T06:45Z, "(a) in the measured form"): a pad with `zone_connect 0` never joins, and every other pad keeps today's `THERMAL_GAP + reach`.
- **The code** (`pour.rs:620`): `fill_joins = p.drill_nm.is_some() || p.join == Some(Solid)`.
  - An SMD pad with `zone_connect 1` (relief) is read as `Some(Relief)` (`route/read.rs:128-130`), so it gets no credit. KiCad joins it by relief.
  - An SMD pad with no `zone_connect` is read as `None`, the same as `0` (`read.rs:127`). KiCad joins it by the zone's own setting.
- **The effect:** a piece KiCad joins is treated as stranded, which gives a needless stitch or a false `StitchUnfit` note.
- **Today it can't happen on an emitted board:** the emitter writes only `0` or `2` on an SMD pad of a pour net (`pcb.rs:3984-3999`). The judge (`route/judge.rs:1000`) derives stitches with the same finder on any board `check` reads, so a hand-edited board can reach it.
- **The architect merged #575 with this deferred** to keep the window. This WO closes it.

Also from the review:
- `stitches`' doc (`pour.rs:421-425`) still says every choice errs toward joined;
- `stitching_within` takes only the first F.Cu pour (`pour.rs:587-592`). With a split ground (`stack.rs:724` `beside_gnd`), `GND_PWR`'s pieces stranded by a keep-out are never examined, though `may_stitch` admits the board.

> **What this is.**
> 1. **The reader keeps "absent" apart from `0`.**
>    - A pad's `zone_connect` absent means the zone's own connection.
>    - If the zone's setting can't be read, refuse the board on a pour net, by name, rather than guess.
> 2. **The join rule credits every pad KiCad connects:** solid, relief, or absent with a zone that connects. Only `zone_connect 0` (and a zone that connects nothing) never joins, exactly as ruled.
> 3. **The finder runs on every F.Cu pour,** each with its own net's plane. A split ground's `GND_PWR` pieces stranded by a keep-out are stitched or reported like `GND`'s.
> 4. **The doc on `stitches`** says what the rule now does.
> 5. **Tests:**
>    - an SMD pad with `zone_connect 1` joins;
>    - absent with a connecting zone joins;
>    - absent with an unreadable zone is refused;
>    - a split-ground plant with a `GND_PWR` piece stranded and reported.
>    - Mutants on each.
>
> It is NOT any change to what the emitter writes, nor routing.

## Acceptance

- Every shipped board's bytes are unchanged. Step 0 first: say whether any shipped board has a second F.Cu pour with a keep-out-stranded piece. If one does, that's a stop.
- The new tests and mutants pass, then the suite, `final`, CI green and FEEDBACK.

## Flag and stop

- A shipped board's copper moves.
- The zone's connection setting isn't in what `extract::read` reads, and reading it needs a reader change beyond one field.
