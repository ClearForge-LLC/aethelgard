# AET-WO-4415c Q2: how KiCad 10.0.7 evaluates a courtyard-keyed neck rule (scratch, in the tools image)

2026-11-29, to the 18:59Z ruling ("run the KiCad 10.0.7 measurement now … if KiCad doesn't evaluate it as intended, stop with what it does").

## Method

- **The board and its files:** `main`'s Sentinel-03 board, prepared exactly as `check drc --spec` prepares it: the strict-read board, `.kicad_pro`, `.kicad_dru` and library tables, written by `probe/prep.rs` from the gate's own functions. The gate's sandbox clears `PATH`, so a `kicad-cli` wrapper could not capture its directory.
- **The planted edits** (`probe/cases.py`): some of `VDD_3V3_RF`'s segments (class `POWER`, exactly 0.5 mm) narrowed to 0.2 mm, and one rule added:
  `(rule "neck_U31" (condition "A.NetName == 'VDD_3V3_RF' && A.intersectsCourtyard('U31')") (constraint track_width (min 0.2mm) (max 0.2mm)))`
- **The run:** `kicad-cli pcb drc --exit-code-violations --format json --refill-zones`, as the gate runs it, in `container/IMAGE` (KiCad 10.0.7). The reports are in `out/q2/`.
- **The segments:** U31 (TSSOP-14) sits at (80.3, 90.25), and its courtyard spans x 76.45–84.15 and y 87.85–92.65 across the pad rows.
  - **A** (83.625, 88.125)–(88.25): inside, at pad 14;
  - **B** (83.625, 87.625)–(88.125): crosses the courtyard's edge;
  - **C** (83.625, 87.625)–(83.875, 87.625): its centre line is outside, its 0.25 mm half-width reaches in.

## Results

| Case | Narrowed to 0.2 mm | Neck rule | Track-width findings |
|---|---|---|---|
| 0 | none | none | **0** |
| 1 | A | none | A, by `class_POWER` (min 0.5) |
| 2 | A | after the class rules | A **passes**. Four 0.5 mm segments are flagged by `neck_U31` (max 0.2): B, C, and two more outside whose copper reaches the courtyard |
| 3 | A, B, C | after | C is flagged by `class_POWER`: at 0.2 mm it no longer reaches the courtyard. Two 0.5 mm segments are still flagged by `neck_U31` |
| 4 | A, B, C | **before** the class rules | A, B, C all flagged by `class_POWER`: the later rule wins |
| 5 | A, B, C, and one far segment | after | The far one is flagged by `class_POWER`, as in case 3 |

## What KiCad does

1. **The rule placed later wins.** A neck rule must follow the class rules (case 4 against case 2).
2. **Inside the courtyard, the neck rule binds alone.** The rest of the net stays exactly the class width (cases 1, 2, 5). That much is as intended.
3. **`intersectsCourtyard` judges a track's copper at its own width, not its centre line.**
   - A full-width segment wholly outside the courtyard is bound by the neck rule when its half-width reaches in (case 2).
   - Narrowing a segment can carry it back out, under the class rule (case 3, C).
4. **The rule binds every segment of the net whose copper meets the courtyard,** not only the one that ends at the pad.

## What this changes in the ruled design (why I stop)

**Q3 as ruled** ("a neck only on the segment that ends at the pad, within the declared length") **cannot be what KiCad checks.** KiCad checks the courtyard, not a length. For the board and the rule to agree, the neck must be defined as KiCad sees it:

- **Every segment of the net whose copper meets a necked part's courtyard is the neck width.** Every other segment is exactly the class width.
- **So the neck runs from the pad to beyond the courtyard's edge,** and the wide track starts where its own half-width clears the courtyard. That is at least `class width / 2` outside, at U31 about 0.5 mm for 1,000 µm. U31.14's outer end lies 0.25 mm inside the courtyard, so the neck is at least about 0.75 mm long.
- **No other segment of the net may pass through or near a necked part's courtyard at the class width.** The router keeps it clear by `class width / 2`, or it is a neck too and counts against the length.
- **`max_length_um`** then bounds the neck's total length at each necked part. If the geometry needs more, the board is refused by name, never drawn.
- **The rule is written after every class rule,** one per necked part, keyed by its courtyard.

**Q (one):** do you accept the courtyard as the neck's extent, with the declared `max_length_um` as a bound the courtyard's geometry must fit under? Or do you want another DRC form? The one I'd measure next is a per-neck condition on the necked pad itself, for example `A.intersectsArea` with a keepout drawn by the emitter. It is more machinery and is not measured.

## The split, from this design (the ruling asks for it now)

- **c1: the declaration and the judges, with no router change.** About 500 lines, of which about 75 are the version bump's hand edits and about 150 tests.
  - `net_classes[].neck {width_um, max_length_um}` and its validation;
  - specification 35 and its regeneration;
  - `Segment` carries its width, read per segment by the strict reader, `extract`, the supply gate, `fab` and `pour`;
  - the DRC rule writer (one courtyard rule per necked part, after the class rules).

  With a neck declared and no router to draw it, emit refuses by name (`NeckUndrawn`, naming the pad). With none declared, every board is byte-identical.
- **c2: the router's neck-down.** About 350 lines.
  - Segments touching a necked courtyard are laid at the neck width, the rest at the class width;
  - other segments of the net keep clear of a necked courtyard by `class width / 2`;
  - the neck's length is held under `max_length_um`, or refused by name.

  It proves Sentinel-03 at 1,000 µm drawable, then re-reads the capped choice set.
