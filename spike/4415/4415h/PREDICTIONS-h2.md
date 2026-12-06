# AET-WO-4415 h2: predictions, committed before the probe

2026-12-06, on `main` `920c3b35` (h1 merged), as the 19:51Z ruling (Q-h5) orders: this file, then the scratch probe, then a stop. Nothing here is measured on h2's code: every figure comes from a committed record named beside it. The probe's numbers are scored against these in the stop.

## 1. What the probe is

A scratch prototype of h2's placer, never a PR (as probe P was):

- **The group:**
  - `power.input`'s connector and the parts it owns (C1 and the protection);
  - each member regulator with its owned parts;
  - every connector whose pins name the power ground and not `GND`.
- **The strip:** the group is placed apart and moved as one block beyond every other part's west edge (radio's corner, mirrored). Its connectors go on the west edge, cable out. Every other connector goes on the east edge (§3).
- **The region:** the strip from the west edge to the middle of the gap, over the board's height. It is widened, never across a non-member, until each member buck's need fits.
- **The tie:** placed in the gap.

It runs on two specifications:

- **Sentinel-03, untrimmed, with the split:**
  - `examples/sentinel-03.json` (version 37) with DESIGN §1.1's block: members `input` and U10, tie R70 `CRCW0402_Z_0`;
  - J5–J8's ground pins on `GND_PWR` (J5's pin 6 by DESIGN §2.4 / PREDICTIONS-2 §6);
  - the ruled levers: L-V1, `VDD_3V3`'s `fanout_max_um` 1500 (`~/.cache/aet-4415/b/s03-cap1500.json`), and L-RF2, `SUPPLY_RF` at its c2 neck (`~/.cache/aet-4415/c2/e1.json`: 200 µm over 1,500 µm, U31).
  - **No load, loss or rating is trimmed** (19:51Z, 21:46Z).
- **h2's fixture,** s024l (Q-h1 (a)):
  - members `input` and U10 (U11 not a member), U10's loss untrimmed at 1,170 mW;
  - the trim the ruling names: `VDD_5V`'s 2,000 mA port budget moves onto a member port, a new 5 V connector whose ground pin names `GND_PWR`.

## 2. Predictions

### P1. The tie's crossing (`validate`, `GroundSplitTieOverRated`'s count)
| Board | Predicted | Basis |
|---|---|---|
| Sentinel-03, untrimmed | **613 mA** (560–700), under the held 1,500 mA | DESIGN §1.1: U11's and U13's inputs at the pack's minimum. `VDD_5V`'s only consumers are J6–J8, on `GND_PWR` |
| s024l, before the trim | **2,356 mA**, over | measured in h1's probe (members input, U10, U12) |
| s024l, after the trim | **about 356 mA**, under | 2,356 − the 2,000 mA port load, now returning on `GND_PWR`; U11's input is what is left |

If Sentinel-03's figure is over 1,500 mA, that is a finding (a second held tie part, or a lever), never trimmed (19:51Z).

### P2. The strip against the 100 × 100 mm bound (Sentinel-03)
- **Today's outline:** 85.9 × 99.75 mm (x 55.05–140.95, y 29.7–129.45; PREDICTIONS-2 §5.3).
- **The strip's width:** 22–26 mm. That is a connector's depth (6–8 mm) plus U10's block (14–16 mm) plus half the gap, and at least 15 cm² ÷ 99 mm plus the knockouts (P4).
- **The outline's width:**
  - the strip adds 15–19 mm net of J4's and J7's present west row;
  - J5, J6 and J8 leaving the east edge take back 0–9 mm (U11 and L2 may still bound it);
  - U10's block leaving the core takes back 0–10 mm.
  - **Predicted 96 mm (82–105).** The band crosses the bound: **an `OutlineUnreachable` is a real outcome**, and §7's stop with its numbers if so.
- **The height:** the group's connectors stack in 50–60 mm along the 99 mm edge, so it is predicted unchanged (99.75 mm).

### P3. Parts moved off their edges (Sentinel-03)
- **Into the strip:**
  - J4 and J7, from the west edge, staying west;
  - J5, J6 and J8, from the east edge to the west;
  - U10's block, from mid-north (95.55, 67.7).
- **J1, J2 and J3:** each non-member connector now on the west edge moves to the east, because the strip owns the west edge. Which of them are west today is the probe's to report (not in a committed record).
- **Not moved:** U11 and L2 on the east strip, and U13, L3 and U30 on the top, keep their edges (PREDICTIONS-2 §5.3).
- **The radio group** keeps its top-right corner.

### P4. Each buck's joined pour per layer, against its own need (Sentinel-03, untrimmed; the 21:46Z ruling)
| Buck | Need (cm² per layer) | F.Cu | In1.Cu | B.Cu | Basis |
|---|---|---|---|---|---|
| U10 (member, the strip, `GND_PWR`) | **15** (1,170 mW at 85 °C: θJA ≤ 34.2 K/W; PREDICTIONS P6.1) | **16** (13–20) | 19 (16–23) | 18 (15–22) | a 24 × 99 mm strip is 23.8 cm² gross. Edge inset, fill clearance and knockouts leave 70–85 %, and F.Cu carries the group's SMD pads, so it is the least |
| U11 (`GND`) | **7** (570 mW: 42.0 K/W clears) | 11 (8–15) | 14 (10–20) | 12 (9–17) | today ≥ 12.8 (P6.3). The strip's area was U10's share, and U10's pad still splits the nearest-pad partition, so U11 gains none of it |
| U13 (`GND`) | **7** (512 mW) | 10 (7–14) | 13 (9–19) | 11 (8–16) | as U11. Its top-edge share is next to the radio group |

- **The least margin is U10's F.Cu,** about +1 cm² (−2 to +5).
- **A shortfall on any buck and layer is §7's stop,** with its numbers (21:46Z), never trimmed.

### P5. The joins-2 buck member case (h2's fixture; the 21:46Z ruling)
- **The plant:** on the read board, U10's exposed pad's net set to `GND` while its PGND stays on `GND_PWR`.
- **The predicted read:** U10 is a part with pads on both nets, so a join. Joins = 2, the parts `["R70", "U10"]`.
- **`VDD_5V`'s load** enters at the member 5 V port and leaves at U10's PGND, both on `GND_PWR`. With J = 2 there is no single-join credit: it is charged I · min(R11, ⌊J/2⌋ · max R(j0, b)) > 0, under the condition naming R70 and U10 (DESIGN §2.3).
- **Today's credit, 0, is lost.**

### P6. The bounds on Sentinel-03 with the split and the levers (re-measured on the as-built engine)
| Domain / limit | Predicted point (band) | Basis |
|---|---|---|
| `VDD_3V3` / 110 mV | **73 (61–104)** | probe P's P3 copper, with the split by arithmetic: 72.8 mV (PROBE-P.md); the band from STOP §3's capped row with the terminals |
| `VDD_3V3_RF` / 145 mV | **92 (77–120)** | STOP §3's split + L-RF2 row, 94.3, scaled by c2's measured 176.8 against its predicted 182.0 without the split (RESULTS-c2 E3) |

- The re-placement (Q9) moves the core's copper, so each point carries its band.
- **Over a limit** is §7's "no combination passes", with the numbers.

### P7. Cost
- **Sentinel-03's emit with the split and the strip:** +5 to +20 % over the same specification's emit without the split. That is P8.2's figure, with the second stitched net and pour.
- **The fixture's emit:** under 30 s on Furnace (s024l: no ladder, unbounded).

## 3. What would refute the design, not just a number
- **The strip needs a non-member's edge.** If a non-member connector cannot leave the west edge (the `Sides` plan has only two edges), the strip's rule "beyond every other part" needs a connector edge plan of its own. The probe reports it as a design finding.
- **A member's part cannot join the group.** If a member regulator's owned part is anchored to a non-member IC, it would straddle the strip. The probe names it.
