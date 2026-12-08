# AET-WO-4415 h2, probe e: U10's block laid out narrower (the 11:51Z ruling)

2026-12-07, scratch only, DRC-gated. The prototype is `probe-e/h2e-probe.diff`: probe d's tree plus two probe switches and one grid fix, in the separate probe worktree. h2's own tree is untouched.
- **The diff, trimmed in h2b** (the 2026-12-08T11:44Z ruling): it keeps its `src` hunks alone. The full diff (13,157 lines, mostly the s024l fixture's bytes, tests, README and `colocate.tsv`) had sha256 `a85b286706b379bd971f04ad3c5890537d787bb703fa537178d5fd06f7acff63`.
- **Fences held:** no rule changed (loop rules, `IC_GAP_NM`, `MARGIN_NM`, courtyards); `examples/sentinel-03.json` untouched.
- **The specification:** probe d's `s-0603.json` (untrimmed, with the split, L-V1 1.5 mm and L-RF2; R91 as the 0603).
- **The layout:** the strip plus the row under the core, each IC straight before its anchored parts (probe d's order).
- **Every board was emitted alone per seed and run through `check drc`** in the pinned image (`probe-e/drc.log`).

## Answer first: the best DRC-clean outline is 95.90 × 100.30 mm. Still nothing reaches 100 × 100
- **Width: 8.60 mm narrower than probe d** (104.50), and 4.10 mm inside the bound.
- **Height: unchanged at 100.30**, 0.30 mm over. The strip never set the height (§4).
- The decision goes to Scotty with this number (the ruling: "the best DRC-clean number from d or e").

## 1. The levers, as built
- **`AET_TURN=<θ>`: the block turned whatever its aspect.**
  - The whole block (U10 and its parts) turns θ about its centre after layout.
  - h2's rule turns it 90° only when that narrows it.
- **`AET_BAND=<mm>`: the block laid out flat.**
  - While the group is laid out, every block part except U10 is kept inside a horizontal band that tall, centred on U10.
  - The anchored parts, each still placed by `place_anchored` under its own loop rule, line up beside U10: C1 and the input capacitors on the VIN/GND side, L1 on the SW side.
  - Turned 270°, the row becomes a column with C1 north, directly under J4: "C1 above with J4".
- **Why C1 cannot simply go above the probe-d block:**
  - U10's pin 1 (GND, C1's loop) and pin 8 (SW, L1's 4 mm loop) are at the same end of the package.
  - In probe d's block, L1 sits there. C1 above L1 would be more than 18 mm from pins 1 and 2, against its 10 mm rule.
- **A grid fix the turn needed (a finding for h2):**
  - h2's turn rotates about the block's centre, which can fall off the 50 µm placement grid.
  - Turned 270°, U10's thermal-via array then landed off the 1 µm drill grid, and the router refused: "the array's via at (48772500, 98597500) nm is off the 1 um grid an Excellon drill file writes".
  - The probe snaps the centre to the grid. h2's own 90° turn has the same latent fault; it passed so far only because the centre happened to fall on the grid.

## 2. The 9 seeds (row under the core, R91 0603)
| Variant | Best outline | Seeds at the best | Emit | `check drc` |
|---|---|---|---|---|
| Probe d (h2's turn rule), seed 1 re-run | 104.50 × 100.30 | (d: 1, 3, 4, 5) | ok | pass |
| Turned 270°, no band | 105.65 × 100.30 | 1, 3, 4, 5 | ok, all 9 | **pass, all 9** |
| **Band 22 mm, turned 270°** | **95.90 × 100.30** | **1, 4** | **ok, all 9** | **pass, all 9** |
| Band 24 mm, turned 270° | 95.90 × 100.30 (the same board: identical sha256 to band 22 on seeds 1 and 4) | 1, 4 | ok, all 9 | pass, all 9 |
| Band 18 or 20 mm, turned 270° | 92.40 × 100.80 (emit's own outline) | 1, 4 | **refused, all 9** | not run (no board) |

- **Band 22, every seed:** 98.40 × 100.70 (seeds 0, 2, 7), 95.90 × 100.30 (1, 4), 95.90 × 100.70 (3, 5), 95.75 × 102.55 (6), 98.40 × 100.30 (8).
- **Bands 18 and 20 fail U10's junction screen (`BuckPourShort`).**
  - The narrower strip leaves too little copper around U10: 1,361 to 1,472 mm² on F.Cu and B.Cu, against 1,500.
  - So 22 mm is the narrowest band that passes; it is a pour limit, not a loop rule.
- **Turning alone is wider:** probe d's block is nearly square (26.5 mm wide, 26.95 turned).

## 3. The best DRC-clean board in full (band 22, turned 270°, seed 1)
| Check | Probe e | Probe d's best | Against |
|---|---|---|---|
| Outline | **95.90 × 100.30** | 104.50 × 100.30 | 100 × 100 |
| `check drc` | **pass** (every loop rule, below) | pass | — |
| The tie's crossing | 613 mA (the specification's, unchanged) | 613 mA | 1,500 |
| Joins | 1 (R70) | 1 (R70) | — |
| `VDD_3V3` | 71.206 mV | 70.578 | 110 |
| `VDD_3V3_RF` | **103.119 mV** | 89.034 | 145 |
| U10 F.Cu / In1.Cu / B.Cu (cm²) | **15.45** / 18.81 / 17.36 | 20.48 / 24.14 / 20.18 | 15 |
| U11 | 17.76 / 34.51 / 32.40 | 18.02 / 34.67 / 32.46 | 7 |
| U13 | 11.95 / 16.80 / 15.89 | 11.81 / 17.36 / 16.47 | 7 |
| The extract's verdict and findings | pass, none | pass, none | — |
| Extract | 535 s | 542 s | — |

- **U10's loop rules on this board** (µm, against the bound): C11 1,250 / 1,250 (2,000); C12 1,250 / 1,250 (2,000); L1 3,495 (4,000); C13 1,322 (2,000); R10 1,520 (2,000); R11 1,773 (2,000); C10 3,110 / 4,691 (5,000); C60 4,633 / 3,055 (5,000); C1 8,013 / 8,019 (10,000).
- **What gets thinner:**
  - U10's F.Cu pour is 0.45 cm² over its 15 cm² need, the smallest margin on the board.
  - `VDD_3V3_RF` drops 14 mV more (103.1 of 145).
  - Both pass.

## 4. What moved
- **U10's block is now a column under J4:**
  - J4: y 61.90–76.20;
  - C1, the 8 × 10 bulk, turned 0°: y 77.25–86.05;
  - C60, C11 and C10 in a row: about y 87.0–89.8;
  - U10, turned 270° so its VIN/GND pins face north: y 90.60–98.10;
  - R10, R11, C12 and C13 beside it;
  - L1 below: y 101.07–115.33.
  - Geometry: `probe-e/b22-1-geometry.txt`.
- **The strip's width is now set by J4** (its courtyard is 15.85 mm wide; the XT30's west edge is the board's, 45.05). The strip runs from the west edge to the tie, **24.50 mm** (45.05 to 69.55), against probe d's 33.10.
- **The port row** (J5–J8) moves 8.60 mm west with the strip, at the same y (129.25).
- **Unchanged:** R70 (69.55, 89.25), the core (U11, U13 and U1), the east connectors and the east edge (140.95).
- **The height is probe c's depth chain, untouched by the strip** (PROBE-h2c3 §1): the radio group with R91 as the 0603, `IC_GAP_NM`, the core, then the row.
  - The row's depth is held by the core's bottom parts: TP16 (81.75, 122.65) now sits over J7, and C51 (94.35, 123.1) over J8.
  - The row's courtyard bottom is 132.45 on a 132.50 edge.

## For the decision (11:51Z: no further probes after e without Scotty's word)
- **The best DRC-clean board measured:** 95.90 × 100.30 mm (band 22, turned 270°), every check passing; or probe d's 104.50 × 100.30.
- **The 0.30 mm of height is the same in d and e:** it is the radio group's depth with R91 as the 0603. The 0402 that recovered it fails C63 (probe d §1), so no measured layout reaches 100 × 100.
- **For h2, if it builds this layout** (a ruling, not done here):
  - the band and the forced 270° turn are placer rules: a band height (22 mm here, set by U10's pour) and the turn's direction (the side C1 lies on, toward the input);
  - plus the grid-snapped turn centre, which h2 needs anyway.
- **(b), no split, stays excluded** (Scotty).
