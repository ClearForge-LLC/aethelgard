# AET-WO-4415: Sentinel-03's predicted bounds with the split (h2b, for the board follow-up)

2026-12-08, measured on h2b's placer (`wo/aet-4415h2b-row`), every board run through `check drc` in the pinned image. Not built on Sentinel-03 here (§2): `examples/sentinel-03.json` is untouched.

## The specification (`bounds/s03-bounds.json`)
- `examples/sentinel-03.json` with:
  - the split (the input and U10 members, R70 `CRCW0402_Z_0` the tie);
  - the 5 V ports J5 to J8 grounded on `GND_PWR`;
  - L-V1 (`VDD_3V3`'s `fanout_max_um` 1.5 mm) and L-RF2 (`VDD_3V3_RF` in its own net class).
- R91 is the 0603 (the 03:36Z ruling); the bound is Sentinel-03's own, 100 × 100 mm.
- It is probe d's `s-0603.json` (sha256 `8c66cc40…`) with the bound at 100 mm instead of 130.

## Answer first
- **`emit` returns 98.40 × 99.55 mm** (seed 0, the first seed inside the bound). It passes `check drc` and `extract`: `VDD_3V3` **70.400 mV** of 110, `VDD_3V3_RF` **88.089 mV** of 145, one join (R70), and every buck's junction screen.
- **The best outline over the 9 seeds is 95.90 × 98.90 mm** (seeds 1 and 4): `VDD_3V3` 70.430 mV, `VDD_3V3_RF` 89.034 mV. The predicted 98.9 holds on these two seeds alone.
- **8 of 9 seeds are inside 100 × 100 and pass `check drc`.** Seed 6 reaches 100.70 mm tall and `check drc` refuses it by name (`OutlineExceedsBound`, 0.70 mm over). Under the bound, `emit` never returns it.

## The 9 seeds (`bounds/seeds.log`, `bounds/s<k>.drc.json`)
Each seed was emitted alone through a scratch switch (`bounds/seeds.sh`; the switch is not in h2b) at a 130 mm bound, then judged against the 100 mm specification.

| Seed | Outline (mm) | `check drc` |
|---|---|---|
| 0 | 98.40 × 99.55 | pass (the board `emit` returns; sha256 `b650df4d…`, identical with and without the switch) |
| 1 | **95.90 × 98.90** | pass |
| 2 | 98.40 × 99.55 | pass |
| 3 | 95.90 × 99.55 | pass |
| 4 | **95.90 × 98.90** | pass |
| 5 | 95.90 × 99.55 | pass |
| 6 | 95.75 × 100.70 | refused: `OutlineExceedsBound` |
| 7 | 98.40 × 99.55 | pass |
| 8 | 98.40 × 98.95 | pass |

## The two boards in full (`bounds/s0.x.json`, `bounds/s1.x.json`)
| Check | Seed 0 (`emit`'s) | Seed 1 (the best) | Against |
|---|---|---|---|
| Outline | 98.40 × 99.55 | 95.90 × 98.90 | 100 × 100 |
| `check drc` | pass | pass | every loop rule |
| `VDD_3V3` | 70.400 mV | 70.430 mV | 110 |
| `VDD_3V3_RF` | 88.089 mV | 89.034 mV | 145 |
| Joins | 1 (R70) | 1 (R70) | — |
| U10 F.Cu / In1.Cu / B.Cu (mm²) | 1,589 / 1,913 / 1,758 | 1,547 / 1,855 / 1,671 | 1,500 |
| U11 | 1,671 / 3,488 / 3,301 | 1,741 / 3,428 / 3,199 | 700 |
| U13 | 1,312 / 1,798 / 1,695 | 1,156 / 1,674 / 1,587 | 700 |
| `extract`'s verdict | pass, no findings | pass, no findings | — |

## What sets the height (seed 0)
- **The lift** (`LIFT_DEPTH_NM`, one `IC_GAP_NM`) moved C51 and TP16, the two parts over the row's span within 1 mm of the deepest (C51's keep bottom, 124.085 mm).
- R7 and R6 sit 1.14 and 1.24 mm above it, so the bound leaves them; the row is then lowered until it clears R7.
- Seeds 1 and 4 are 0.65 mm shorter. Their core lies differently, and which parts the lift moved there was not traced.
- The bound was not widened to reach 98.9 on every seed (the 05:15Z ruling: a prediction until measured).
