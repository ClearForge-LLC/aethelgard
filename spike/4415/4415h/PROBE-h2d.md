# AET-WO-4415 h2, probe d: DRC-gated (the 10:31Z ruling, (ii))

2026-12-07, scratch only. The prototype is `probe-d/h2d-probe.diff`: h2's uncommitted placer plus three probe switches (each IC before its anchored parts, the L shape, one seed at a time), in a separate worktree. h2's own tree is untouched.
- **Fences held:** no rule changed (loop rules, `IC_GAP_NM`, `MARGIN_NM`, courtyards); `examples/sentinel-03.json` untouched.
- **The specification:** untrimmed, with the split, L-V1 1.5 mm and L-RF2; R91 as the 0603 and as the 0402 (`probe-d/s-*.json`).
- **Every gate here includes `check drc`** in the pinned image.

## Answer first: nothing DRC-clean reaches 100 × 100. The best is 104.50 × 100.30 mm, with R91 as the 0603
- **Over by 4.5 mm in width and 0.3 mm in height.** The board decision goes back to Scotty with these numbers.
- **R91 as an 0402 is not DRC-clean on any board:** C63 fails, with or without the split (below).

## Erratum: probes h2, h2b, h2c and h2c3 are electrical only, with DRC unchecked
- Those probes ran `emit` and `extract`, never `check drc`. Their "every check passing" covers extract's gates only.
- Probe c's layout (all ICs first, at 100 × 100) fails 6 loop rules (`probe-d/drc-probe-c-order-0402.json`):

  | Part | Distance | Bound |
  |---|---|---|
  | C11 to U10 | 5,337 µm | 2,000 |
  | R11 to U10 | 2,773 µm | 2,000 |
  | C10 to U10 | 6,380 µm | 5,000 |
  | C60 to U10 | 7,625 µm | 5,000 |
  | C1 to U10 | 12,843 µm | 10,000 |
  | C63 to U13 | 6,375 µm | 5,000 |

## 1. C63's cause: R91 as an 0402, not the split
| Board (no split, 100 × 100) | R91 | `check drc` |
|---|---|---|
| `main`'s placer, the probe's levers | 0603 | pass |
| `ns-0603` | 0603 | pass |
| `ns-0402` | **0402** | **fail: C63 6,375 µm from U13** |

- **The mechanism** (`radio_band_at`, `AET-WO-4411` (a)): the module's regulator block (U13 and its parts) is kept above the lowest of the module's own parts, and R91 is that part.
  - The 0402 raises that floor by 1.1 mm, so U13's whole block sits 1.0 mm higher (`probe-d/radio-order-*.txt`).
  - C63 then loses its 270° spot beside U13 and lands at 0°, 6,375 µm from U13's pins.
- **The 1.0 mm R91 saved (PROBE-h2c3) and C63's failure are the same movement.**
- **What restores it without a rule change:** R91 as the 0603. Nothing else was found; the radio band is the placer's rule (4411 (a)).

## 2. The best DRC-clean outline over the 9 seeds
Each seed's board was emitted on its own and checked (`probe-d/seeds.log`; the DRC files are in the build output).

| Layout | R91 | Best outline | Seeds at the best | DRC |
|---|---|---|---|---|
| **Strip + row under the core** | **0603** | **104.50 × 100.30** | 1, 3, 4, 5 | **pass, all 9 seeds** |
| Strip + row under the core | 0402 | 104.50 × 99.30 | 1, 3, 4, 5 | **fail, all 9: C63 6,375 µm** |
| L (probe b's two rectangles) | 0603 | 104.50 × 102.80 | 1 | pass, all 9 |
| L | 0402 | 104.50 × 101.80 | 1 | fail, all 9: C63 6,375 µm |

- Every seed is 104.35 to 107.00 wide.
- The order is each IC straight before its anchored parts, then the group's other parts. With that order, U10's five loop rules pass on every board.

## 3. The two DRC-clean bests, in full (R91 0603, seed 1)
| Check | Row under the core | L | Against |
|---|---|---|---|
| Outline | 104.50 × 100.30 | 104.50 × 102.80 | 100 × 100 |
| `check drc` | pass | pass | — |
| The tie's crossing | 613 mA (the specification is probe c's, unchanged) | 613 mA | 1,500 |
| Joins | 1 (R70) | 1 (R70) | — |
| `VDD_3V3` | 70.578 mV | 70.982 mV | 110 |
| `VDD_3V3_RF` | 89.034 mV | 89.064 mV | 145 |
| U10 F.Cu / In1.Cu / B.Cu (cm²) | 20.48 / 24.14 / 20.18 | 20.86 / 24.94 / 23.75 | 15 |
| U11 | 18.02 / 34.67 / 32.46 | 18.32 / 35.38 / 33.18 | 7 |
| U13 | 11.81 / 17.36 / 16.47 | 11.76 / 17.36 / 16.53 | 7 |
| The extract's verdict and findings | pass, none | pass, none | — |
| Emit | not timed (each seed emitted alone) | not timed | — |
| Extract | 542 s | 536 s | — |

## 4. What moved, against probe c (the strip 6.15 mm wider)
- **U10's block:** its capacitors now sit beside it (C11 and C60 within their 2 mm and 5 mm rules, and C10 and C1 west of U10). The block is laid out 2-D, and its "narrower when turned" test leaves it unturned.
- **The strip** from the west edge to the tie is **33.10 mm** (36.45 to 69.55), against probe c's 26.95 (42.60 to 69.55).
- **The row:** J5–J8 move 6.15 mm west with the strip.
- **Unchanged:** R70 (69.55, 89.3), the core (U11, U13 and U1), the east connectors (J1) and the outline's east edge (140.95).

## For the decision (10:31Z: no DRC-clean board reaches 100 × 100, so it goes to Scotty)
- **The DRC-clean layout measured:** 104.50 × 100.30 mm (row under the core, R91 0603), with every check above passing; or the L at 104.50 × 102.80.
- **Scratch levers not tried here,** each a layout question with no rule change:
  - U10's block laid out narrower under its own loop rules (C1, the 8 × 10 mm bulk capacitor, above with J4 rather than west of U10);
  - the block turned whatever its aspect.
- **(b), no split, stays excluded** (Scotty).
