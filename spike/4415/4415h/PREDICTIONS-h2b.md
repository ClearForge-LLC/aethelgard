# AET-WO-4415 h2, second probe: predictions, committed before it runs

2026-12-07, on `wo/aet-4415h2-placer` after `287aba61` (PROBE-h2.md), as the 01:07Z ruling orders: this file, then the second scratch probe, then a stop. Both shapes are measured at Sentinel-03's **100 × 100 mm bound, untrimmed**, the specification as in PREDICTIONS-h2 §1: the split, plus L-V1 at 1.5 mm, plus L-RF2.

## The inputs (measured in the first probe, `probe/region.txt`)
- **The core without the west connector row** (U1's ring, U11 and L2 east, the radio group top-right, J1–J3 on the east edge): 70.7 mm wide. The board's height is set by the radio's antenna edge and the core's bottom: 96.75 mm.
- **U10's block** (U10, L1, C1, C10–C17, R10, R11, R60, C60), laid out by the placer about U10: about 39 × 22 mm, as it lay.
- **The connectors' depths to the edge:** J4 (XT30) 16 mm; J5–J8 (JST GH/SH) 7.8 mm.
- **The gap with the tie:** 2.6 mm (two IC gaps and R70's keep).

## Shape (1): the column, one rectangle
- **The layout:**
  - J5–J8 stack on the west edge beside U10's block;
  - U10's block is turned 90° when that makes it narrower (about 22 wide × 39 tall);
  - J4 sits on the same west edge in its own row, above or below the block, so its 16 mm depth sets no other row's width.
- **The strip's width** ≈ max(16, 7.8 + 1 + 22) ≈ **31 mm (27–36)**.
- **The outline:** **104 mm (100–110) × 96.75 mm.** Predicted **over by about 4 mm in width.** The band reaches the bound only at its low end.
- **Pours, if it fits:** U10 has a strip of about 31 × 97 mm, 30 cm² gross, so F.Cu about 21 cm² (17–25) against 15. U11 and U13 are about their first probe's figures, less the narrower board: F.Cu 14 (10–17) and 11 (8–13) against 7.

## Shape (2): two rectangles, U10's block west and the ports on the south edge
- **The layout:**
  - **West rectangle:** U10's block (turned as in (1)) with J4 on the west edge, at full height.
  - **South rectangle:** J5–J8 in one row on the south edge, cable down, from the west edge eastward, below every other part.
  - **The region:** the union of the two, an L at the south-west corner. `GND` is the rest, one piece. The tie sits in the west strip's gap.
- **The width:** max(16, 22) + 2.6 + 70.7 ≈ **96 mm (92–101)**. Predicted to fit.
- **The height:** the south row adds its 7.8 mm depth and a gap below the core, so 96.75 + 9 ≈ **106 mm (102–110)**. Predicted **over by about 6 mm in height.**
- **Pours, if it fits:** U10 has its west strip (about 24 × 97 mm, 23 cm² gross) plus the south strip. F.Cu about 17 cm² (14–21) against 15. U11 and U13 are as in (1).

## Both, if either fits
| | Predicted |
|---|---|
| The tie's crossing | 613 mA (unchanged by placement); joins 1, R70 |
| `VDD_3V3` / 110 mV | 72 (61–104): the core doesn't move (the first probe: U11, L2 and U31 kept their coordinates) |
| `VDD_3V3_RF` / 145 mV | 89 (77–120) |
| Emit time at the 100 mm bound | +0 to +20 % over the levers alone, 70.6 s |

## The prediction, in one line
**Neither shape fits:** (1) over by about 4 mm in width, (2) by about 6 mm in height. Each band reaches the bound only at its edge. If both miss, it is §7's stop. The board decision (Sentinel-03's declared bound, or which ports join the split) goes to Scotty with the measured numbers (01:07Z).
