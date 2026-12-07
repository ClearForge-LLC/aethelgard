# AET-WO-4415 h2, the second probe: both shapes at Sentinel-03's 100 mm bound, scored against PREDICTIONS-h2b.md (c363067b)

2026-12-07, on `main` `920c3b35`, as the 01:07Z ruling orders. Everything is untrimmed: the split with L-V1 1.5 mm and L-RF2.
- **The prototype** is `probe-b/h2b-prototype.diff`: scratch, out of the crates again. It adds the column and L layouts, a union-of-rectangles split (`region::split_union`, `Stack::split_ground_union`) and the reader taking the zone's strips.
- **Also in `probe-b/`:** the specifications, the L's extract, the column's refusal, and the regions.

## Answer first: §7's stop. Neither shape fits the 100 × 100 mm bound. The L misses by 2.8 mm and passes every other check
| | (1) column, one rectangle | (2) two rectangles (an L) |
|---|---|---|
| Best outline over the 9 seeds, at 100 × 100 | **104.950 × 96.750**, over by **4.95 mm in width** | **98.350 × 102.800**, over by **2.8 mm in height** |
| Predicted | 104 (100–110) wide: over by about 4 | 106 (102–110) tall: over by about 6 |
| At the bound it reaches | **refused `BuckPourShort`:** U10's B.Cu joins **293 mm² against 1,500** on every ladder step (at 105 × 100) | **emits and passes** (at 100 × 103) |
| The region | one strip, 33.7 × 96.75 mm | west 26.95 × 102.8 mm, plus south 53.8 × 8.3 mm |
| Emit time | 130.1 s, to the refusal | 39.4 s, against 70.6 s for the levers alone at 100 mm (the boards differ) |

**The column's junction fails as well as its bound.**
- U10's thermal pad reaches 293 mm² of B.Cu.
- The ports beside the block bring their signal tracks across the strip, from the core to the west edge, and those cut the power ground's outer pour about U10. That cause is my reading, not traced.
- The L keeps the ports south of the block, and its U10 pours are whole.

## The L at its reached bound, 100 × 103 mm (every check the ruling lists)
| Check | Measured | Against |
|---|---|---|
| The tie's crossing (`validate`) | 613 mA | 1,500 mA held; the specification is the first probe's, so unchanged |
| Joins on the read board | 1 (R70) | — |
| `VDD_3V3` | **71.3 mV** | 110 (predicted 72, 61–104) |
| `VDD_3V3_RF` | **89.1 mV** | 145 (predicted 89, 77–120) |
| U10 F.Cu / In1.Cu / B.Cu | **17.56 / 21.00 / 20.02 cm²** | need 15 (predicted F.Cu 17, 14–21). Least margin +2.56 on F.Cu |
| U11 | 19.03 / 35.88 / 33.05 | need 7 |
| U13 | 11.82 / 17.25 / 16.47 | need 7 |
| The extract's verdict | **pass** | — |

## Parts moved (the levers at 100 × 100 → the L at 100 × 103)
- **South edge, in one row from the west:** J5 (from east), J6 (from east), J7 (from west), J8 (from east).
- **West strip:**
  - U10's block, turned 90° (21 × 39 mm), from mid-north (95.55, 67.7) to (53.9, 97.6);
  - L1, C1, and J4 above the block on the west edge;
  - R70 in the gap at (69.55, 89.3).
- **East edge:** J1 and J3, from the west.
- **Not moved:** U11, L2, U31 and the core keep their coordinates. U13 and U30 shift 2.5 mm with the outline's top.

## What the 2.8 mm is
- The L's height is the board's (the radio's antenna edge to the core's bottom, 96.75 mm), plus the south row: the JST's depth, a gap and the margin.
- The west strip costs no width the bound lacks: the L is 98.35 mm wide.
- So the shortfall is the ports' row under the core.

## For the decision (01:07Z: neither fits, so it goes to Scotty with these numbers)
- **Sentinel-03's declared bound:** 100 × 103 mm holds the L, with every check above passing.
- **Which ports join the split:** with fewer ports on the south row, the row is shorter but not shallower. Its depth is what costs height, so this doesn't help unless no port goes south. And J5–J8 left on `GND` put 2,000 mA across a 1,500 mA tie (refused, (4)).
- **Engine levers this probe did not try**, each a scratch question if wanted:
  - the south row's gap and margin (`IC_GAP_NM` 1 mm, `MARGIN_NM` 2 mm, about 3 mm between them);
  - the ports on the core's bottom edge with the region under them, which is the L with its south rectangle under the core rather than below it.
