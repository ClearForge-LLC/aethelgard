# AET-WO-4415 part (1): predictions, written before any measurement

2026-11-29, branch `wo/aet-4415-ground-split` from `main` `e661f775`. **Committed before any probe.** No cargo build, test, emit or container has run on this branch: the host is held for `4414`'s timing until it posts READY. Everything here is reading, Python over committed or cached JSON and board text, and arithmetic. Scored later in `RESULTS.md`.

**Sources.**
- `data/scratch-s03-extract-4413build.json` is a scratch extract from the 4413 build (`~/.cache/aet-4413/probe/s03b`, 2026-11-27 20:44Z). Its two totals equal `ci.yml:690-691`'s pins on `main` (286657 / 220845 µV), so I use its per-term rows. Its `specification_sha256` is not `examples/sentinel-03.json`'s file hash, and the 21:31Z ruling landed after it ran, so **every row is re-measured on `main` (M1) before it is scored**.
- `data/scratch-terms.txt` is that extract's terms, printed by `data/terms.py`.
- `spike/4413/out/rail3-extract.json` is the pre-U32 board the survey's figures came from.

## 0. Answer first (predicted)

1. **The headline has moved since the survey.** On `main` the split binds on `VDD_3V3`, not on `VDD_3V3_RF`.
   - `VDD_3V3_RF` with the split, at unchanged copper: **133.2 mV against 145**, a pass by 11.8 mV on the split alone.
   - `VDD_3V3` with the split: **138.6 mV against 110**, a fail by 28.6 mV. Its own term alone is 106.9 mV, which leaves 3.1 mV of room even with every other current charged nothing.
2. **The work order's three RF levers cannot move `VDD_3V3`'s own path.** A fourth lever can: a fan-out rule that gives each of the load's power pins its own plane via beside the pad. The worst pins (33 and 130) lost their short exits when U32 went in. The median pins, at 43 and 37 mΩ, show what a short exit gives. Predicted with the split: about **96 mV against 110**.
3. **Predicted combination that passes both limits:** the split, plus the fan-out rule, plus the RF neck-down as margin against the re-placement the split forces.
   - `VDD_3V3` about 96 mV / 110.
   - `VDD_3V3_RF` about 101 mV / 145.
   - The split with the fan-out rule alone also passes at the point estimate (96 / 110 and 133 / 145). Its RF margin of 11.8 mV is inside the band the re-placement can move.
4. **The engine work is larger than the survey estimated:** 1,410–2,580 lines for the split, against the survey's 900–1,850, before either lever.
   - The biggest piece: a zone carries only `(net, layer)` today, and the reader refuses any zone whose polygon is not the outline (`route/read.rs:496`, `:1110`).

## 1. Every survey figure, re-checked on `main` by reading

| Survey claim | On `main` `e661f775` |
|---|---|
| `SPECIFICATION_SCHEMA_VERSION = 31`; bump 31 → 32 | **32** (`aethelgard-ir/src/lib.rs:167`, 4413's `power.rail_monitors`). The bump is **32 → 33** |
| `GND` constant `lib.rs:165-166` | `lib.rs:170`; the refusals that fold to `gnd` are at `:3905-3914`, `:4069`, `:4093-4094`, `:4105`. `GND_PWR` folds to `gnd_pwr` and is refused by none of them |
| DS-009 "a ground pin takes `GND`" `ds009.rs:71,84` | holds (`:71`, `:84`, the check at `:236`) |
| PGND and EP to `GND` `schematic_power.rs:785-786` | `:833-834`; one `g = b.ground()` at `:811` feeds PGND, EP, CIN_HF and CIN |
| Zones are the outline `pcb.rs:2877-2901` | `pcb.rs:2876-2902`. **Also:** `Routed.zones` is `Vec<(net, layer)>` (`route.rs:343`), and the reader refuses a zone whose polygon is not the outline (`route/read.rs:496`, `:1110`) |
| Router zone check `route.rs:4755-4777` | `route.rs:4751-4777`; `zone_core` (`:2306`, `:2511`) floods the outline less `EDGE_NM` |
| `supply.rs` return is the literal `GND` (`:1676-1678`) | holds; plane copper is the outline inset (`:818-823`) |
| `charge()` ignores the exit (`:2006-2055`) | holds |
| `junction_screen` `power.rs:4323-4328` (eda) | in **`aethelgard-ir/src/power.rs:4405`** |
| `pour.rs:285-287` "no layer counted" | the logic is now the layer loop at `pour.rs:187-199`; `min_mm2` is 0 at `:375-376` |
| No 0 Ω part with held figures | **A jumper row is held:** `CRCW0402_Z_0` (`power-parts.json:2719`; VISHAY_20035 p. 2: ≤ 20 mΩ, 1.5 A max), already drawn as the motor pull's link |
| Today's terms (§1.4: 271.3 / 240.8 mV) | **Moved** with U32 and C95 (table §2) |

## 2. Today's terms on `main` (to be re-measured, M1)

| Victim | Own: worst supply / worst return, mΩ | Own, mV | Other current | mA | Entry bound, mΩ | Charge, mV |
|---|---|---|---|---|---|---|
| `VDD_3V3` (U11.1), load 750 mA | **71.820 (pin 33) / 70.734 (pin 130)** | 106.9 | `VDD_5V` (J6–J8) | 2000 | 41.1 | 82.3 |
| | | | `VDD_3V3_RF` (U32, U31, U30) | 505 | 42.5 | 21.5 |
| | | | U10 input | 1307 | 50.3 | 65.8 |
| | | | U13 input | 261 | 39.2 | 10.2 |
| | | | **total** | | | **286.657 / 110** |
| `VDD_3V3_RF` (U13.1), load 505 mA | **179.400 (U30.1) / 26.505 (U30.9)** | 104.0 | `VDD_5V` | 2000 | 32.0 → R11 | 53.0 |
| | | | `VDD_3V3` (U1, U3, U4, U5, U7, U31, J2, J3, U12) | 750 | 38.7 → R11 | 19.9 |
| | | | U10 input | 1307 | 39.2 → R11 | 34.6 |
| | | | U11 input | 352 | 39.2 → R11 | 9.3 |
| | | | **total** | | | **220.845 / 145** |

**Why the own terms moved** (read from the two routed boards; scripts in `~/.cache/aet-4415/pinmove/`, spot-checked):
- **Pin 33.** Its VDD_3V3 via was 1.98 mm from the pad, 2.25 mm routed. It is now 2.76 mm away and reached through 5.5 mm of 200 µm track (49.0 → 71.8 mΩ).
- **Pin 130.** Its direct 0.625 mm exit is gone. It now reaches a GND via 7.8 mm away through C19's and C16's pads (65.3 at pin 31 → 70.7 mΩ at pin 130).
- **The RF path** lost four of its six vias and 3.1 mm of track (216.2 → 179.4 mΩ).
- **None of these parts moved.** The router re-routed after U32 and C95 went in.
- **The band.** One small board change moved the own terms by +25 % (`VDD_3V3`, 114.3 → 142.6 mΩ) and −17 % (RF supply). The split re-places J4, U10's block and J6–J8, so **every prediction below carries a ±25 % band on the own terms**, not a point.

## 3. Predictions

### P1. The split with today's gate (`supply.rs` unchanged)

- **P1.1** With J6–J8's and U10's ground pads off `GND`, `VDD_5V` and U10's input are unread, and each is charged at R11.
  - `VDD_3V3` = 106.9 + 2000 × 70.734 + 1307 × 70.734 + 21.5 + 10.2 = **about 372.5 mV**.
  - `VDD_3V3_RF` is **unchanged at 220.8**: every one of its charges is already at R11.
- **P1.2** So the gate change is mandatory, as the survey said. Not probed: the split cannot be drawn today.

### P2. The split with the copper-read charge (`DESIGN.md` §2), at unchanged copper

| | `VDD_3V3` | `VDD_3V3_RF` |
|---|---|---|
| Own | 106.9 | 104.0 |
| `VDD_5V` load (J6–J8 → U10 PGND, both beyond the tie) | **0** | **0** |
| U10 input (U10 PGND → J4, both beyond) | **0** | **0** |
| Other logic domain's load (enters and leaves on `GND`) | 21.5 | 19.9 |
| Other logic buck's input (enters `GND` at its PGND, leaves through the tie to J4: crosses, charged at its entry) | U13 10.2 | U11 9.3 |
| **Total / limit, point** | **138.6 / 110, fail by 28.6** | **133.2 / 145, pass by 11.8** |
| **Band (own ±25 %)** | 111.9–165.3: **fails across the band** | 107.2–159.2: passes at the point and over most of the band, fails past +13.6 % |

- **P2.1** Neither the tie's position nor its 20 mΩ enters either bound. Only the crossing currents' entries are charged, and their exit is never used (`DESIGN.md` §2).
- **P2.2** The bridge count on the read board is 1 when only the tie has pads on both nets. Each of U10's support capacitors with a pad left on `GND` would make it 2 or more.

### P3. The RF levers, each with the split

The RF supply path on `main` is 55.1 mm of 500 µm track: F.Cu 18.4, B.Cu 36.75 mm, with 2 vias.
- **The gate's track model:** 30 µm outer copper minimum, 80 % of the drawn width (200 ‰ etch), ρ at 125 °C = 1.7241e-8 × (1 + 0.00393 × 105) × 1.181 = 2.876e-8 Ω·m. That gives **2.40 mΩ per mm at 500 µm drawn**.
- So about 132 mΩ of the 179.4 is track, and about 47 mΩ is pads, vias and constriction [inferred].

| Lever | Predicted RF supply side, mΩ | `VDD_3V3_RF` with the split, mV | Notes |
|---|---|---|---|
| **L-RF1** `VDD_3V3_RF` in its own wider class, no engine change | — | — | **Undrawable.** Refused `Unroutable` at U31 pad 14 at 600–1,000 µm and at U30 pad 1 at 1,500, as 4413 measured. **Prediction M2:** 550 µm is also refused at U31 pad 14 (low confidence) |
| **L-RF2** router neck-down at fine-pitch pads, class at 1,000 µm | 66 (track at 1.20 mΩ/mm) + 47 + about 2 for the necks = **115** | (115 + 26.5) × 0.505 + 29.2 = **100.7** (band 82–119) | Router plus every per-segment width reader (`DESIGN.md` §6, 270–540 lines). Does not touch `VDD_3V3` |
| **L-RF3** U13 placed beside U30 | track 15 mm → 36, plus 47 = **83**; R11_RF also falls [inferred] | about **84** (band 60–120) | U13 is already owned by U30 (`schematic_power.rs:845-855`), but `radio_group` puts it 35 mm away. Moving U13 moves its input loop, and so the other terms; the band is wide |

### P4. `VDD_3V3`'s levers (outside the work order's list: the architect's call)

Per-pin spread on `main`'s board (scratch extract): VDD_3V3 supply min 30.0 / median 43.3 / max 71.8 mΩ; return min 35.5 / median 36.9 / max 70.7 mΩ. The gate charges the worst pin of each side.

| Lever | Predicted worst supply + worst return, mΩ | `VDD_3V3` with the split, mV |
|---|---|---|
| **L-V1** fan-out rule: each of the load's power pins gets its own plane via within 1 mm routed of its pad, routed first | ≤ 45 + ≤ 42 = **≤ 87** | (87 × 0.75 =) 65 + 31.7 = **≤ 96.6, pass by ≥ 13.4** (band 92–114) |
| **L-V2** `GND` in a class with SUPPLY_MCU's 0.75 / 0.3 mm via (specification only) | moves the routing at random, ±25 %; no reason to expect the worst return pin to fall | still fails; 1303b's precedent is `IMU_SCK` failing at 0.7 mm GND vias |
| Neither (the split alone) | 142.6 | 138.6, fail |

- **P4.1** Without the split, L-V1 alone gives `VDD_3V3` about 65 + 179.7 = 245 mV: it fails. The split is necessary for `VDD_3V3` and not sufficient. That is the survey's conclusion, with the levers now on the other domain.

### P5. The combinations

| Combination | `VDD_3V3` / 110 | `VDD_3V3_RF` / 145 | Both? |
|---|---|---|---|
| Today | 286.7, fail | 220.8, fail | no |
| Split | 138.6, fail | 133.2, pass (+11.8) | no |
| Split + L-RF2 or L-RF3 | 138.6, fail | 101 or 84 | no |
| **Split + L-V1** | **≈ 96, pass (+14)** | **133.2, pass (+11.8)** | **yes, at the point; RF is inside its band** |
| **Split + L-V1 + L-RF2** | **≈ 96, pass (+14)** | **≈ 101, pass (+44)** | **yes, with margin over both bands** |

### P6. Region and junction

- **P6.1** U10 needs **at least 15 cm² per joined layer.**
  - 1,170 mW on an 85 °C board under a 125 °C limit allows θJA ≤ 34.2 K/W.
  - The figure's first clearing point is 15 cm², at 30.0 K/W, which gives 120.1 °C. At 10 cm² it is 36.0 K/W and 127.1 °C, which fails.
  - Today U10 joins F.Cu 20.94, B.Cu 22.54 and In1.Cu 34.42 cm², so it screens at the 20 cm² point.
- **P6.2** A `GND_PWR` region about 22 × 86 mm along one long edge holds J4, U10's block and J6–J8. It is 18.9 cm² gross and, predicted, ≥ 15 cm² counted per layer after knockouts. So **U10's junction screen passes**, at the 15 cm² point: 120.1 °C, against 117.8 °C at today's 20 cm² point.
- **P6.3** U11 and U13 lose the region's area from their `GND` layers. Their needs are the 7 cm² point (570 and 512 mW clear at 42.0 K/W), against 12.8 cm² or more today: they still pass.

### P7. The planted cases (the build's acceptance; predicted outcome)

| Planted on the fixture | Predicted verdict |
|---|---|
| Single tie, members as declared | bridge count 1; the beyond-the-tie currents charged 0 under the named condition |
| A second, undeclared join (a capacitor or resistor between the nets) | bridge count 2; no zero credit; each beyond current charged at the join pads (`DESIGN.md` §2.3) and named |
| A member's pad left on `GND` (J6.6) | `VDD_5V`'s entry has a `GND` pad, so it crosses and is charged at that pad's bound, as today. `validate` refuses the declaration-versus-copper mismatch by name |
| The tie removed | bridge count 0; refused `GroundSplitUnjoined` by name |
| U10's EP on `GND` with PGND on `GND_PWR` | bridge count 2 (U10 itself joins); no credit |

### P8. Cost

- **P8.1 Lines** (code plus tests; from reading, `DESIGN.md` §6): split **1,410–2,580** (survey 900–1,850). L-V1 150–300. L-RF2 270–540. L-RF3 100–250.
- **P8.2 Sentinel-03's emit.** `4414`'s R1 measured 86.0 s on Furnace (prototype). The split adds a second stitched ground net, region masks in `zone_core` and a second pour fill per outer layer. Predicted **+5 to +20 %**, about 90–103 s on Furnace after `4414`. Measured only once a stage draws a split (the fixture), not on Sentinel-03, which does not adopt it here.
- **P8.3 `bench-package-s03`.** Unchanged by every stage of this work order: Sentinel-03 does not adopt the split here, and every stage is gated on the declared key. With the split adopted (the board follow-up): +5 to +15 % on 4413's 1,433 s Furnace figure.

## 4. What the probes in part (1) will be (after the hold, one container at a time)

- **M1.** `extract` on `main`'s Sentinel-03: every row of §2. Prediction: identical to the scratch extract, to the µV.
- **M2.** `VDD_3V3_RF` at 550 µm, specification only: an emit. Prediction: `Unroutable` at U31 pad 14.
- **M3.** L-V1 as a scratch prototype (env-gated, never committed to a crate): Sentinel-03 without the split, then the own-term arithmetic with the split. Prediction: worst supply ≤ 45, worst return ≤ 42 mΩ.
- **M4.** The emit-time baseline after `4414` merges: 3 plain runs. Prediction: within ±3 % of `4414`'s READY figure.
