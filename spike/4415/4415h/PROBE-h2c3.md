# AET-WO-4415 h2, investigation (c): the last 0.3 mm by a part choice

2026-12-07, as the 06:47Z ruling orders and 07:46Z's "go" starts. This is scratch with no PR.
- **No rule changed:** `IC_GAP_NM`, `MARGIN_NM` and every courtyard are `main`'s (`920c3b35`).
- **The prototype** is probe c's row-under-the-core layout plus a diagnostic print and one scratch parts row: `probe-c3/h2c3-prototype.diff`. It has been taken back out of the crates.
- **The specification:** the copy in `probe-c3/` is untrimmed, with the split, L-V1 1.5 mm and L-RF2. `examples/sentinel-03.json` is untouched.

## Answer first: R91 as an 0402 fits 100 × 100 on 4 of 9 seeds and passes every check
- **The change:** R91, U30's IO2 strap pull-up (10 kΩ 1 %), goes from `CRCW0603_F_K` to `CRCW0402_F_K`.
- **The result:** every seed gets exactly 1.0 mm shorter and keeps its width. The best outline is **98.35 × 99.30 mm**, with 0.70 mm to spare in height.
- **The datasheet is already held:** Vishay D/CRCW e3, document 20035, sha256 `113d2d57…8b3` (`VISHAY_20035`, the one the 0603 row cites). The footprint `R_0402_1005Metric` is already vendored (R70 uses it).
- **What it needs besides the specification:** one new parts row in `power-parts.json`, citing that held document.

## 1. What sets the depth (seeds 1 and 4, 98.35 × 100.3)
The board's height, top to bottom, from the placer's own lines (`probe-c3/seeds-base.txt`):

| Link | mm | Set by |
|---|---|---|
| The antenna edge (outline top) to the radio group's bottom | 17.945 (the group 17.905 below the antenna edge, read in the module's frame; the 0.04 snap is inferred from the total) | **R91** (0603, turned 270°): its keep reaches 3.63 mm below U30's courtyard, the lowest part of the group |
| The gap to the core's top | 1.000 | `IC_GAP_NM` (the group sits above every core part) |
| The core: from L2's top (51.145) to TP16's keep bottom (123.675) | 72.530 | the placement |
| The gap to the row | 1.000 + 0.025 snap | `IC_GAP_NM` |
| The JST GH header (J7, J8): keep top to courtyard bottom | 7.775 | the silk reference text, 1.325 above the courtyard (y −3.9 in KiCad's footprint), plus the courtyard, 6.45 |
| Courtyard bottom to the board edge | 0.025 | snap |
| **Total** | **100.300** | |

- **The margin isn't in the south stack.** The header's courtyard bottom is the board edge (132.475 against 132.5). `MARGIN_NM` only set the row's starting position (128.2–128.95), and the overlap push replaced that.
- **The 0.3 mm doesn't belong to one link.** It is the total's excess.
- **Which ports bind:** only J7 and J8. J5 and J6 have 7.1–7.7 mm free above them (C1).
- **What binds them:** TP16, at 0.025 mm, over both J7 and J8.
  - C51 is next, 0.09 mm behind TP16, over J8.
  - R7 and R6 follow at 0.755 and 0.855 mm.
  - On J7, TP11 or TP15 follow at 1.425 mm.
- **The threshold:** with the snaps, the row fits when the bottom is at most 132.2 mm. Either J7's and J8's keep-to-edge falls from 7.8 to 7.525 or less (**0.275 mm shallower**), or something above the row gives up 0.3 mm.

## 2. Candidates
| Part | Replacement | Same function and pinout | Current | Depth (mm) | Saved | JLC / LCSC | Datasheet held? | Verdict |
|---|---|---|---|---|---|---|---|---|
| **R91** (sets the radio group's bottom) | **CRCW0402_F_K**: CRCW040210K0FKED | yes: 10 kΩ, ±1 %, ±100 ppm/K for 1 Ω to 10 MΩ (D10/CRCW0402 e3, p. 2), the same series | needs 0.36 mA (1.3 mW). Rated P70 0.10 W, 75 V (held datasheet, p. 1); JLC's listing says 63 mW / 50 V. Both are far above the need | the radio group is 1.10 mm shorter (its bottom moves from −786.195 to −787.295 in the module's frame) | **1.0 on every seed** | LCSC C71617. Search snapshots, 2026-12-07: JLC "Available Order Qty: 526", offered for SMT assembly; LCSC in stock (100 to 176,400 across snapshots) from about $0.0017. Snapshots, not live: check before ordering. Sources: jlcpcb.com/partdetail/VishayIntertech-CRCW040210K0FKED/C71617, lcsc.com/product-image/C71617.html | **yes**, `VISHAY_20035`, sha256 `113d2d57a320a1b1736c92ba201e9a705c38ebf2c78a8f79523ee47aebdae8b3` | **fits: probed below** |
| J7, J8: SM06B/SM04B-GHS-TB | BM06B/BM04B-GHS-TBT (JST GH top entry) | same mating plug and pinout | 1.0 A per contact (eGH p. 1) | courtyard 6.6 (±3.3), reference text at −4.0: **deeper** than 6.4 | none | not looked up | yes, eGH.pdf `b1dcb317…722` | **rejected:** deeper, and no edge opening, so the placer's connector rule (`AET-WO-4300k` (4)) has no row for it |
| J7, J8 | SM06B-SRSS-TB (JST SH, held) | **no:** a different series. DS-009 TELEM and I2C name GH, and `ds009.rs:207` refuses another series | 1.0 A | its body runs to +2.575 against GH's +2.45: **deeper** | none | not looked up | yes, eSH.pdf | **rejected** |
| J7, J8 | a third-party GH-compatible side-entry header | claimed by the maker | unknown | unknown. One with JST's body and tails gets the same courtyard under KiCad's rule | unknown | not searched | **no.** KiCad 10.0.7 has no footprint for one, so it would be our own | **listed, unusable:** no held datasheet or footprint, and not needed |
| TP16, C51 (the blockers) | — | — | — | both must clear by 0.3 mm. TP16's footprint is the engine's one test point; C51 is already 0402, the smallest held | under 0.1 mm for TP16 alone | — | — | **no part choice** |

- **The ports' current:** each of J6, J7 and J8 has one `VDD_5V` pin. GH is rated 1.0 A per contact at AWG #26 (eGH p. 1). The specification declares a 2,000 mA `VDD_5V` port budget shared over the ports, with no share per port, and DS-009 states none for TELEM or I2C. That 2,000 mA in one port would be over even JST's own rating. This is a finding, not a part choice.
- **A ruled step not done:** the ruling says "held library first, then sources". I didn't search sources for third-party GH headers, or look up JLC for the rejected row parts, because the held library already gave a fit. It is open if a second candidate is wanted.
- **DS-009, rechecked:** a wider grep of the held `ds009.txt` finds only the power port's 2.5 A, the sensor ranges and the debug port's 100 mA. TELEM and I2C have no current figure.
- **The silk reference text** above each header is 1.325 mm of the 7.775. Moving it is footprint artwork or an emitter rule, not a part choice, so it is outside the fence.

## 3. The probe: R91 as CRCW0402_F_K, probe c's layout, at 100 × 100 mm
- **Every seed** (`probe-c3/seeds-*.txt`, from a 90 × 90 run that tries all 9):

| Seed | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|---|
| Probe c (R91 0603) | 100.85 × 100.3 | 98.35 × 100.3 | 100.85 × 100.3 | 98.35 × 100.7 | 98.35 × 100.3 | 98.35 × 100.7 | 98.15 × 102.55 | 100.85 × 100.3 | 100.85 × 100.3 |
| R91 0402 | 100.85 × 99.3 | **98.35 × 99.3** | 100.85 × 99.3 | **98.35 × 99.7** | **98.35 × 99.3** | **98.35 × 99.7** | 98.15 × 101.55 | 100.85 × 99.3 | 100.85 × 99.3 |

  Every seed is 1.000 mm shorter and the same width, and J7's and J8's depths are unchanged (7.8). So this is a recovery, not a re-roll: the saving is in the radio group, above the core.

- **At 100 × 100 mm** (the emit takes seed 1, `emit-r91.json`; the extract is `x-r91.json`):

| Check | R91 0402 | Probe c at 100 × 100.3 | Against |
|---|---|---|---|
| Outline | **98.35 × 99.30** | 98.35 × 100.30 | 100 × 100 |
| The tie's crossing | 613 mA | 613 mA | 1,500 |
| Joins | 1 (R70) | 1 (R70) | — |
| `VDD_3V3` | **71.159 mV** | 71.280 | 110 |
| `VDD_3V3_RF` | **86.650 mV** | 89.107 | 145 |
| U10 F.Cu / In1.Cu / B.Cu | **16.71 / 20.28 / 18.77 cm²** | the same | 15 |
| U11 | 18.65 / 35.09 / 32.28 | 18.38 / 35.12 / 32.48 | 7 |
| U13 | 10.98 / 16.60 / 15.50 | 11.82 / 17.24 / 16.44 | 7 |
| The extract's verdict and findings | **pass**, none | pass, none | — |
| Emit time | 33.7 s | 39.1 s | — |
| Extract time | 462 s | — | — |

- **The core's escape and pours stay whole:** the board routes, and extract finds nothing. U31's rail improves by 2.5 mV, and U11 and U13 keep 4–28 cm² over their need.

## 4. For Scotty (through the architect)
- **(c) holds:** Sentinel-03 stays inside 100 × 100 mm, with 0.70 mm to spare in height and 1.65 mm in width.
- **The specification change:** U30's `straps.IO2.resistor.part` goes from `CRCW0603_F_K` to `CRCW0402_F_K`.
- **The library change it needs:** one row, `CRCW0402_F_K`, in `crates/aethelgard-ir/data/power-parts.json`.
  - It is the 0603 row with the footprint `Resistor_SMD:R_0402_1005Metric`, citing D10/CRCW0402 e3 on p. 2 of the held `VISHAY_20035`.
  - It is engine data, so it goes in the PR that carries h2.
- **Scratch evidence:** the measured rows are in `probe-c3/`. Build output is under `/scratch/forge/aet-4415-cache/h2-c3`.
