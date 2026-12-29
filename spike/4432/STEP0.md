# AET-WO-4432 step 0: the stitch finder's joined set against KiCad's fill

**The answer.**
- Every disagreement comes from the finder crediting a piece through a GND pad that KiCad's fill does not connect at
  all. These are the 0402/0603 passives, which the emitter writes with `zone_connect 0` (`pcb.rs` `join`,
  `AET-WO-4300k`).
- The cause is not the size of `reach`.
- Fix (a) credits each pad only as KiCad's fill connects it. Measured, it adds one stitch via to Sentinel-03, which is
  the WO's stop line, so step 0 is posted and held.

## Boards

- Only `examples/sentinel-03.json` has sense branches, so `pour::may_stitch` is true for it alone.
- On every other shipped board the finder does not run. It credits no piece, so there is nothing to disagree with.

## How it was measured

- **The probe:** uncommitted, saved as `/scratch/forge/aet-4432-runs/step0/probe-hack.patch` (`50129853…`). It has
  `pour.rs` `probe_4432`, gated on `stitch_notes`' call, and `fill.rs` `AET_4432_DUMP`, which keeps `check fill`'s two
  re-saves.
- **The image:** the tools image `8fa6db49`, through `capped-run` (16 GiB, swap 0), under the suite lock.
- **The steps:**
  1. **`step0.sh`:**
     - build;
     - emit s03 (`cc1fcd8d`, the shipped board);
     - `check fill --expect ci/expect/s03-bound-fill.tsv`, which gives rc 0, with both re-saves kept: always
       `380227b2…`, never `ca89ee52…`.
  2. **`step0b.sh`:**
     - emit again, with the probe reading the never-removing fill;
     - the two boards are byte-identical.
  3. **`step0c.sh`:** fix (a), approximated by the `AET_4432_ZC0` hack (the 53 `zone_connect 0` pads listed in
     `step0/zc0.txt`, left out of the join shapes), then s03 emitted.
  4. **`step0d.sh`:** `check fill` on that board, with the same rule for the reader, which derives the stitches by
     the same finder.
- **The probe's method:**
  - Each of the finder's raster pieces (core cells, 50 µm) is tested cell by cell, by centre, against KiCad's GND F.Cu
    fills in the never-removing re-save.
  - KiCad marks 112 of those fills `(island yes)`, which is exactly `a3`'s 112 GND F.Cu islands
    (`step0/islands.txt`).

## Sentinel-03 as shipped

| The finder | KiCad's fill | Pieces |
|---|---|---|
| credited joined | kept | 50 |
| credited joined | **dropped: wholly inside an island** | **12** |
| credited joined | kept (crumbs of 2 and 31 cells) | 2 |
| not joined, keep-out stranded, stitched | kept | 6 |
| not joined, keep-out stranded, reported (`StitchUnfit`) | island | 4 |
| not joined, not stranded (skipped) | island (`base`'s) | 102 |
| not joined, not stranded (skipped) | kept (crumbs) | 12 |

**The 12 disagreements:**
- **Who credits them:** each is credited only by `zone_connect 0` pads, 13 in all. These are C2, C4, C6, C7, C19,
  C28, C29, C40, C41, C42, C54, C95 and R8, each their `.2` pad. Checked by assertion against the emitted board.
- **The keep-out's pair:** two are `a3` islands that `base` doesn't have:
  - (90.9, 89.6), 16.371 mm², by C28.2 and R8.2;
  - (76.4, 97.9), 3.252 mm², by C95.2.
- **The other ten are `base` islands:** KiCad drops them with or without the keep-out. The finder counts them as
  keep-out stranded only because its open raster credits the same pads.

## Fix (a), measured

- **One new stitch:** a GND through via at (88.625, 86.375), in the 16.371 mm² piece.
  - The board goes from `cc1fcd8d` to `4965fb81`, with that via alone.
  - The board's vias go from 486 to 487.
- **KiCad's fill of the new board:**
  - `check fill` gives rc 0, DRC clean;
  - the rows are `a3` less exactly one row, `island GND F.Cu 16.371 90.9 89.6` (`step0/a3-vs-fixed.diff`);
  - 140 islands, 111 of them GND F.Cu;
  - every `touch` row is unchanged.
- **One new note:** `StitchUnfit` from (75.575, 97.375), 1.587500 mm², for the C95 piece. No point in it is deep
  enough for the via.
- **No change for the rest:** the ten `base` islands and the two crumbs are no longer keep-out stranded, so they get
  no note and no via.
- **After the fix, the two agree on every candidate:** 7 stitched pieces, all of which KiCad keeps, and 5 reported
  pieces, all of which are KiCad islands.

## The options

- **(a) Credit each pad as KiCad's fill connects it.**
  - `zone_connect 2` joins by contact.
  - A thermal (through-hole) pad joins by its gap and spokes.
  - `zone_connect 0` never joins.
  - The cost:
    - the SMD pad's `zone_connect` is carried in `route::Pad`, whose `join` is read for through-hole pads only today;
    - the join shapes change;
    - tests;
    - about 60–100 lines, and no new tool.
  - Sentinel-03 gains one via, `a3` loses one row, and the notes are re-pinned.
- **(b) A `reach` tuned to KiCad's thermal geometry.**
  - It cannot fix this. The pads are credited at contact distance, and no distance excludes a pad with no connection.
- **(c) The join read from KiCad's own fill.**
  - Exact. It needs no new tool: `check fill` already refills with `kicad-cli`.
  - But `emit` and the reader (`extract::read`, which every judge runs) would need KiCad at run time. Both are
    tool-free today, and the refill would add minutes per emit.
