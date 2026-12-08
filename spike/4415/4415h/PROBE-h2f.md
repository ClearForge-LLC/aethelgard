# AET-WO-4415 h2, probe f: the height-binding parts moved (the 2026-12-08 02:48Z ruling)

2026-12-08, scratch only, DRC-gated. The prototype is `probe-f/h2f-probe.diff`: probe e's tree plus one probe switch and a diagnostic print, in the separate probe worktree. h2's own tree is untouched.
- **The diff, trimmed in h2b** (the 2026-12-08T11:44Z ruling): it keeps its `src` hunks alone. The full diff (13,201 lines, mostly the s024l fixture's bytes, tests, README and `colocate.tsv`) had sha256 `e991a2cc7471392486be8d7a6d42eb21b39a13763fdc18ba36fd49f3c9cd059b`.
- **Fences held:** no rule changed (loop rules, `IC_GAP_NM`, `MARGIN_NM`, courtyards); `examples/sentinel-03.json` untouched.
- **The specifications:** probe d's `s-0603.json` and `s-0402.json` (untrimmed, with the split, L-V1 1.5 mm and L-RF2); they differ only in R91's part.
- **The layout:** probe e's (U10's block as the 22 mm column, turned 270°; the row under the core).
- **Every board was emitted alone per seed and run through `check drc`** in the pinned image (`probe-f/drc.log`).

## Answer first: DRC-clean inside 100 × 100, with R91 as the 0603
- **The best outline: 95.90 × 99.55 mm** (seeds 1, 3, 4 and 5). Every one of the 9 seeds is inside 100 × 100 and passes `check drc`.
- **R91 as the 0402 fails C63 on all 9 seeds** (6,375 µm against 5,000), as in probe d.
- **So the 0603 is the variant that fits, and the R91 parts row is not needed.** No C63 or U13 lever was tried, since the 0603 fits without one.

## 1. The lever, as built
- **`AET_LIFT=TP15,TP16,C51`:**
  - after the strip and before the port row, each part named is placed again at the free spot nearest its old place, wholly above its old top;
  - every other placed part is kept clear at `GAP_NM`;
  - the rotation is unchanged.
- **The row's binders:**
  - before the lift: TP16 at 25 µm of slack, C51 at 115, then R7 at 755 and R6 at 855;
  - after it: R7 at 5 µm and R6 at 105, on every seed and with either R91 (`probe-f/lift-and-binders.txt`).
  - So the row rises 0.75 mm: the row's keep top goes from 124.70 to 123.95.

## 2. The 9 seeds (probe e's layout, the three parts lifted)
| R91 | Outlines | Best | `check drc` |
|---|---|---|---|
| **0603** | 98.40 × 99.55 (seeds 0, 2, 7, 8); **95.90 × 99.55 (1, 3, 4, 5)**; 95.75 × 99.55 (6) | **95.90 × 99.55** | **pass, all 9** |
| 0402 | the same widths, all 98.55 tall | 95.90 × 98.55 | **fail, all 9:** C63 3,425 / 6,375 µm from U13 (5,000) |
| Probe e (no lift), seed 1, for reference | 0603: 95.90 × 100.30; 0402: 95.90 × 99.30 | — | 0603 pass; 0402 fail (C63, the same) |

## 3. The best DRC-clean board in full (R91 0603, seed 1)
| Check | Probe f | Probe e | Against |
|---|---|---|---|
| Outline | **95.90 × 99.55** | 95.90 × 100.30 | 100 × 100 |
| `check drc` | **pass** | pass | — |
| The tie's crossing | 613 mA (the specification's, unchanged) | 613 mA | 1,500 |
| Joins | 1 (R70) | 1 (R70) | — |
| `VDD_3V3` | 70.728 mV | 71.206 | 110 |
| `VDD_3V3_RF` | 89.517 mV | 103.119 | 145 |
| U10 F.Cu / In1.Cu / B.Cu (cm²) | **15.50** / 18.69 / 16.96 | 15.45 / 18.81 / 17.36 | 15 |
| U11 | 17.97 / 34.13 / 31.83 | 17.76 / 34.51 / 32.40 | 7 |
| U13 | 11.35 / 16.75 / 16.02 | 11.95 / 16.80 / 15.89 | 7 |
| The extract's verdict and findings | pass, none | pass, none | — |
| Extract | 474 s | 535 s | — |

- **The loop rules on this board** (µm, against the bound):
  - **U10:** C11 1,250 / 1,250 (2,000); C12 1,250 / 1,250 (2,000); L1 3,495 (4,000); C13 1,322 (2,000); R10 1,520 (2,000); R11 1,773 (2,000); C10 3,110 / 4,691 (5,000); C60 4,633 / 3,055 (5,000); C1 8,013 / 8,019 (10,000).
  - **U13:** C31 1,250 / 1,250; C32 1,250 / 1,250; L3 3,811 (4,000); C33 1,338; R30 1,570; R31 1,790; C30 4,681 / 3,101; **C63 3,375 / 3,497** (5,000).
- **The thinnest margin:** U10's F.Cu pour, at 0.50 cm² over its 15 cm² need. It is the same as probe e's, from the column's narrower strip.

## 4. What moved (seed 1; `probe-f/lift-0603-1-geometry.txt`)
| Part | From (mm) | To (mm) | What it is |
|---|---|---|---|
| TP16 | (81.75, 122.65) | (72.25, 117.40) | the `/CRSF_RX` test point |
| C51 | (94.35, 123.10) | (79.10, 114.35) | 100 nF on `VDD_3V3`, no loop rule; about 7.9 mm from U4's centre, against 9.8 before |
| TP15 | (78.55, 113.75) | (77.55, 110.50) | the `/CRSF_TX` test point |
| J5–J8 | y 129.25 | 0.75 mm higher | the port row |

- **Unchanged:** U10's column, the strip (24.50 mm), R70, the core's other parts, the radio group and the east edge.
- The height chain is probe c's, but the row is now held by R7 (`/U4_HOLD`'s 10 kΩ pull-up), 0.755 mm higher than TP16.

## For the ruling (02:48Z: a fit means h2 resumes on this layout)
- **Sentinel-03's layout:** 95.90 × 99.55 mm, R91 as the 0603, DRC-clean, with every check passing.
- **The R91 0402 row is not needed:** the 0603 fits, and the 0402 fails C63.
- **What h2 would build on top of `158cf960` and the uncommitted work** (these are rules, so each is a placer change with its own test):
  1. the order: each IC straight before its anchored parts (probe d);
  2. the block laid out in a band (22 mm here, the narrowest at which U10's junction screen holds) and turned 270°, so the input's bulk faces the input connector (probe e);
  3. the turn's centre snapped to the grid (probe e's finding: off-grid vias otherwise);
  4. the lift.
- **The lift as a rule:** the probe names three parts. h2 needs a rule for which parts are lifted. One candidate: every part over the row's span that has no loop rule and whose keep is within some depth of the row, placed again above. That choice is the architect's.
- **Size, a forecast:** items 1–4 add to h2's ~540 lines, so h2 likely passes the 600-line tripwire. I'll post the estimate before coding, as the 09:07Z ruling asks.
