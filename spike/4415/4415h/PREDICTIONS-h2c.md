# AET-WO-4415 h2, the third probe (layout only): the port row on the core's bottom edge. Predictions, committed before it runs

2026-12-07, after `107d12cc` (PROBE-h2b.md), as the 02:07Z ruling orders. No rule changes: `IC_GAP_NM`, `MARGIN_NM` and the clearances are as on `main`. Untrimmed, at Sentinel-03's 100 × 100 mm bound, with the split, L-V1 1.5 mm and L-RF2.

## What is under the core's bottom edge (read from the second probe's L board, `probe-b/`)
- **The core's bottom-left, x 75–99 mm, holds parts down to y ≈ 123–125:** TP4, TP11, TP15, TP16, TP25, U4 (the flash), U12, C4, C5, C51, R6, R7, R58 and R50.
- **The span the core leaves free along the bottom** is the west strip's own, about 27–31 mm. Four ports in a row take about 51 mm.

## Two layouts, both measured
- **"Row under the core":** the row is placed with its edge at the bottom edge the core already sets (the outline less its row), from the west edge eastward. It moves down only as far as any part it would overlap forces it.
- **"Split row":** only the ports that fit in the free span at that edge go south; the rest go to the west column beside U10's block (as in shape (1)).

## Predictions
| | "Row under the core" | "Split row" |
|---|---|---|
| Best outline over 9 seeds | **98.35 × 102.8 mm**, the L's own. The row collides with the core's bottom-left parts at x 75–99, so it is pushed below them | **width 98.35 + 8–10 ≈ 107 mm (104–110) × 96.75–98 mm.** Two ports fit south in the free span (J5, J6), and two join the west column, widening the strip by a JST's depth and a gap |
| Fits 100 × 100? | **no**, over by 2.8 in height | **no**, over by about 7 in width |
| If it emits at its reached bound: drops | as the L (71 / 89 mV) | 71–80 / 89–95: the south region under the core's west edge removes `GND` plane near U1's ring |
| Pours | as the L | U10 about 18–22 cm² per layer; U11 and U13 as the L |
| The core's escape and pours whole? | yes: the row is below every core part, as in the L | the risk: J7 and J8's signal tracks cross the strip (the column's `BuckPourShort`, 293 mm²) |

**In one line: neither fits 100 × 100.** "Row under the core" reproduces the L's 102.8 mm because the core's bottom-left is occupied. "Split row" trades height for about 7 mm of width. If both miss, the decision goes to Scotty as the 02:07Z ruling frames it: (a) a bound of 100 × 103 with the L as measured, or (b) the split stays off Sentinel-03.
