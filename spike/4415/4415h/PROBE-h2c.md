# AET-WO-4415 h2, the third probe (layout only): the port row on the core's bottom edge, scored against PREDICTIONS-h2c.md (5f62145d)

2026-12-07, as the 02:07Z ruling orders. No rule changed: `IC_GAP_NM`, `MARGIN_NM` and every clearance are `main`'s. Untrimmed, with the split, L-V1 1.5 mm and L-RF2.
- **The prototype:** `probe-c/h2c-prototype.diff`, scratch, out of the crates again. It is h2b's L with two row modes.
- **Also in `probe-c/`:** the specification at its reached bound, its extract, both refusals at 100 × 100, and the placer's lines.

## Answer first: §7's stop. The row under the core misses 100 × 100 by 0.3 mm in height, and passes every other check
| | "Row under the core" (the L, its row at the core's bottom edge) | "Split row" (the blocked ports to the west column) |
|---|---|---|
| Best outline over the 9 seeds at 100 × 100 | **98.350 × 100.300 mm, over by 0.3 mm in height** | **104.950 × 96.750 mm, over by 4.95 mm in width** |
| Predicted | 98.35 × 102.8: the L's own | about 107 wide (104–110) |
| Why | the row starts at the core's bottom edge (128.2–129.45 mm). It moves down to 132.5 to clear the core's bottom-left: TP15, TP16, R6, R7, C51 (the best seed) | J7 is blocked by TP15 and TP16, J8 by R6, R7, C51 and TP16. J5 and J6 go south, and J7 and J8 widen the west column |
| At the bound it reaches | **emits (39.1 s) and passes, at 100 × 100.3** | not run: it misses by more than the L (h2b) |

The row did better than I predicted: it shares about 3.4 mm of the core's bottom band rather than all of it.

## "Row under the core" at 100 × 100.3 mm: every check the ruling lists
| Check | Measured | Against |
|---|---|---|
| The tie's crossing | 613 mA | 1,500 held; the specification is unchanged |
| Joins | 1 (R70) | — |
| `VDD_3V3` | **71.28 mV** | 110 |
| `VDD_3V3_RF` | **89.107 mV** | 145. Identical to the L's to the µV: U31's supply copper is the same |
| U10 F.Cu / In1.Cu / B.Cu | **16.71 / 20.28 / 18.77 cm²** | need 15. Least margin **+1.71** on F.Cu (the L's was +2.56: the south rectangle is shorter) |
| U11 | 18.38 / 35.12 / 32.48 | need 7 (the L's: 19.03 / 35.88 / 33.05) |
| U13 | 11.82 / 17.24 / 16.44 | need 7 (unchanged) |
| The extract's verdict and findings | **pass**, no finding | — |
| Emit time | 39.1 s | the levers alone at 100 × 100: 70.6 s. The boards differ |

## Does the row under the core leave the core's escape and pours whole? (the ruling's question)
**Yes, on every reading the gate has:**
- the board routes, and extract finds nothing;
- `VDD_3V3_RF`'s bound, U31's supply path, is unchanged to the µV from the L;
- `VDD_3V3`'s bound moves by 0.02 mV;
- U11's joined pour loses at most 0.76 cm² on any layer and keeps 11–28 cm² over its need;
- U13's is unchanged.

The row sits below the core's bottom-left parts by the placer's own gap (`IC_GAP_NM`). It doesn't cut U11's or U31's copper.

## Parts moved (the levers at 100 × 100 → the row under the core at 100 × 100.3)
- **South edge, in one row from the west** (y 129.25): J5, J6, J7, J8.
- **West strip:** U10's block (turned 90°), L1, C1, J4 (above it), and R70 in the gap.
- **East edge:** J1 and J3, from the west.
- **Correction to PROBE-h2.md's "the core keeps its coordinates exactly":**
  - That holds for U1, U11, L2 and U31, the parts it named.
  - About 40 small parts (test points, resistors, a few capacitors) are re-placed. Taking the group out of the core changes the canonical rank and the compaction.
  - U13's radio group shifts 2.5 mm with the outline's top.

## For the decision (02:07Z: not at 100 × 100, so it goes to Scotty)
- **The layout measured best:** the row under the core, **98.35 × 100.3 mm, every check passing.**
- **The choice, as ruled:**
  - **(a)** Sentinel-03's declared bound becomes **100 × 100.3** (this layout), or 100 × 103 (h2b's L).
  - **(b)** The split stays off Sentinel-03, and both 3.3 V rails fail (170.8 and 190.4 mV).
