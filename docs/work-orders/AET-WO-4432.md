# AET-WO-4432: the stitch finder's join test matches KiCad's fill, and the stitch notes have no silent exits

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** live `main` (from `18f66fcd`).
**Branch:** `wo/aet-4432-join-test`.
**Author:** Claude (architect) · **Builder:** `aet1325`, standard tier, with an adversarial pass and a reduction pass.
**Cadence:** one stage, one PR.

**Why.** `AET-WO-4430` made every stranded piece reported (#570). It left one gap between the engine's model and the copper, ruled for its own WO (`AET-WO-4430.FEEDBACK.md` F1, B1):
- **The gap:** the finder credits a piece as **joined** when a GND pad of its net lies within `reach`: the thermal gap, plus a cell and three quarters, plus half the minimum thickness, "erring joined".
- **The effect on s03:** KiCad's fill doesn't join two such pieces, so it drops them as islands. No stitch goes in, and no note names them:
  - (90.9, 89.6), 16.371 mm², by C28.1 and R8.1;
  - (76.4, 97.9), 3.252 mm², by C95.1 (`AET-WO-4427` review B4).
- **The rule this breaks:** "every stranded piece is reported" is true of the engine's model, not of the board. RUL-23's spirit (the engine says what the copper does) needs the two to agree.

Also from #570's review, the notes' silent exits:
- **`stitch_notes`, `pour.rs:503`,** returns no notes when `extract::read` refuses the board it just wrote. That's a silent pass on exactly the board that most needs a look.
- **`stitching_within`, `pour.rs:580-587`,** returns `Stitching::default()` when the F.Cu pour's net has no plane. But `may_stitch` (`pour.rs:493`) doesn't check for a plane, so a board with senses and an F.Cu pour but no plane for its net gets no notes and no reason.
- **The untested paths:** the fan-out's `map_err(EmitError::ReadBack)` and `laddered`'s `?` have no test that makes them fire.
- **`StitchUnfit`'s wording:** it says "no point fits", where the finder means "no point deep enough and clear". The review asked for the words to match `Why::NoFit`'s definition.

> **What this is.**
> 1. **Step 0, measure before changing** (post it, and wait only if a stop fires):
>    - For every shipped board with a pour, list each piece the finder credits as joined. For each, say whether KiCad's fill (the emitted `.kicad_pcb` after `kicad-cli pcb` refill, or the zone's filled polygons as written) keeps it joined.
>    - Give the count of disagreements per board. s03's two are expected.
>    - Then propose the join test's fix, one of:
>      - (a) a join test that requires the thermal spoke's copper to connect, as KiCad's fill does;
>      - (b) a `reach` that matches KiCad's thermal geometry;
>      - (c) reading the join from KiCad's own fill.
>    - Name the cost of each.
> 2. **Build the ruled join test.**
>    - Every piece KiCad drops is either stitched or reported (`StitchUnfit`, `StitchRefused` or `StitchCapped`, or a new `Why` if none fits).
>    - Every piece KiCad keeps joined is not reported.
>    - Pin s03's notes again, exactly.
> 3. **No silent exits.**
>    - An `extract::read` refusal inside `stitch_notes` becomes `EmitError::ReadBack` (the same masking rule #570 applied to the fan-out), or an explicit note. Say which and why.
>    - A board with senses and an F.Cu pour whose net has no plane: `may_stitch` and `stitching_within` agree, and the board gets a note naming the missing plane, or a refusal.
> 4. **Tests that fire the untested paths:** a read-back refusal through the fan-out's `map_err`, and through `laddered`'s `?`, each by name.
> 5. **`StitchUnfit`'s text** says what `Why::NoFit` means. Re-pin the notes it changes.
>
> It is NOT:
> - placement or routing changes (`AET-WO-4431`);
> - a stitch where none is placed today, unless the ruled join test finds a piece that KiCad drops and a via fits;
> - shaped outlines.

## Acceptance

- Step 0's table.
- Every shipped board: the finder's joined set equals KiCad's, or each difference is named and ruled.
- The two s03 pieces are stitched or reported.
- The silent exits give a refusal or a note, each with a test.
- Every shipped board's bytes are unchanged, except any new stitch, each named.
- Mutants on the join test and the new paths are killed. The suite, `final`, CI green, and FEEDBACK.

## Flag and stop

- Step 0 finds a disagreement on a board other than s03: post it and wait.
- The ruled fix moves a shipped board's copper (a new or moved via): post the before and after and wait.
- Reading KiCad's fill (c) needs a new tool in the image: stop. That's a tools-image change.
