# AET-WO-4415 h2: the scratch probe, scored against PREDICTIONS-h2.md (fb844b1a)

2026-12-07, on `main` `920c3b35`. The prototype is `probe/h2-prototype.diff`: scratch, never a PR, and taken back out of the crates. The specifications, the two extracts and the placer's region are beside it in `probe/`. Everything is untrimmed (19:51Z, 21:46Z).

## Answer first: §7's stop. The strip does not fit Sentinel-03's 100 × 100 mm bound
- **The bounded placement:** with the split declared, the best outline over the first attempt and all 8 reseeds is **130.700 × 96.750 mm, over by 30.7 mm in width** (`OutlineUnreachable`; P2 predicted 96 mm, 82–105).
- **The cause is the group's own shape, not its area.**
  - The general placer lays the group out radially about U10, so the group is **56 × 64 mm**.
  - What sets that: J4's XT30 is 16 mm deep, C1 is 8.9 mm, L1 is 14.3 mm, and the input capacitors stand between.
  - The strip it needs is **59.45 mm** wide (P2 predicted 22–26).
  - U10's area needs only about 15.5 mm of a 97 mm strip. The parts, not the copper, set the width.
- **Everything else the split was for holds,** measured on the same specification with its bound relaxed to 200 mm, so the placer can draw the strip. The numbers below are from that board.

## Scored
| Prediction | Predicted | Measured | |
|---|---|---|---|
| P1 Sentinel-03's tie crossing | 613 mA (560–700) | **613 mA**, against 1,500 | hit |
| P2 outline width, bounded | 96 mm (82–105) | **130.7 mm** (bounded best); 133.35 × 96.75 at the 200 mm bound | **miss**: the group's shape |
| P2 strip width | 22–26 mm | **59.45 mm** | **miss** |
| P2 height | unchanged, 99.75 | 96.75 | hit |
| P4 U10 (need 15 cm²) F.Cu / In1.Cu / B.Cu | 16 / 19 / 18 | **38.3 / 50.7 / 48.8** | pass, above the band: the wider strip |
| P4 U11 (need 7) | 11 / 14 / 12 | **16.4 / 37.0 / 33.9** | pass |
| P4 U13 (need 7) | 10 / 13 / 11 | **12.4 / 18.7 / 17.4** | pass |
| P6 `VDD_3V3` / 110 mV | 73 (61–104) | **71.7** | pass, inside the band |
| P6 `VDD_3V3_RF` / 145 mV | 92 (77–120) | **88.8** | pass, inside the band |
| Joins on the read board | 1 (R70) | **1 (R70)** | hit |
| P7 emit cost | +5 to +20 % | 43.2 s split (200 mm bound) against 70.6 s for the levers alone (100 mm) | **not comparable**: the boards differ in size and placement |
| P5 the joins-2 buck member | — | not probed; it is h2's fixture plant | — |

- **For comparison,** the same levers without the split, at the 100 mm bound: `VDD_3V3` 170.8 mV and `VDD_3V3_RF` 190.4 mV, both failing.
- **The pour areas** are on the larger relaxed board. In a strip that fits, U10's area falls toward its need. The predicted band (16–19 cm²) is the one to hold a fitting strip to.

## P3, parts moved (the levers at 100 mm → the split at 200 mm)
- **Into the strip, on the west edge:** J5, J6 and J8 (from the east edge), J7 (from the west), and J4. U10's block (U10, L1, C1, the input and output capacitors, R60) moves from mid-north (95.55, 67.7) to (42.9, 87.25).
- **Off the west edge:** J1 and J3, to the east edge, because the strip owns the west.
- **Not moved:** U11, L2, U31 and the core keep their coordinates exactly. U13, L3 and U30 shift 2.5 mm with the outline's top.
- **R70** sits in the gap at (67.05, 89.65). The core is 70.7 mm wide without the west row.

## What would make it fit (for the ruling; none built)
1. **Pack the group as a column (lean; a second scratch probe).**
   - J4 in its own row; the JST ports beside U10's block; L1 and the capacitors under U10.
   - Estimated width ≈ max(16, 7.8 + gap + about 22) ≈ 31 mm, so the outline is about 31 + 2.6 + 70.7 ≈ **104 mm**: still over by about 4 mm.
   - This is an estimate, not a measurement. The second probe would measure it.
2. **An L-shaped or two-rectangle region:** ports on the south edge, U10's block on the west. Q-h3 ruled one rectangle, so this reopens it.
3. **The board follow-up:** Sentinel-03's declared 100 mm bound, or which ports join the split. Both are outside this work order's fence.
4. **Fewer ports in the group:** J5–J8 left on `GND` would put `VDD_5V`'s 2,000 mA across the tie (over its 1,500 mA). That is refused, not a lever.
