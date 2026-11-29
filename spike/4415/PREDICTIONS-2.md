# AET-WO-4415 part (1), to the architect's 04:46Z ruling: `VDD_3V3`'s own path, designed and predicted as bands

2026-11-29, branch `wo/aet-4415-ground-split` from `main` `e661f775`. **Committed before any probe**, as `PREDICTIONS.md` (`757925f1`) was. The CPU hold still stands (no cargo, emit or container). Everything here is Python over the two routed boards and their extracts, plus reading the gate.

**Files.**
- `data/perpin.py`, `near.py`, `src.py`, `ring.py` and `an.py`: the readers. Their output is `data/perpin.txt`.
- `data/bands.py` → `data/bands.txt`: every number below.
- **The boards.** Main's is `~/.cache/aet-4413/probe/s03b`, the one whose totals equal `ci.yml:690-691`. The pre-U32 board is 4413's `rail3`. Both are scratch, so `perpin.py` is re-run on M1's board before anything is scored.

This file does not edit `PREDICTIONS.md`; §7 lists what it revises there.

## 0. Answer first (predicted)

1. **For `VDD_3V3`, only a fan-out cap passes across the band.** The cap requires each pin the gate reads to reach its plane within a declared routed length (L-V1, §4).
   - **Cap 1.0 mm on U1's 26 power pins:** 84.2 mV (band 68.2–100.1) against 110.
   - **Cap 1.5 mm on those pins plus the gate's terminals** L2.2 and U11.1: 85.8 mV (band 61.2–101.7).
   - Under a cap the result is "passes, or refused by name": the bound can never quietly get worse. Whether the router can meet the cap on every pin is measured by M3 (§8), not assumed.
2. **The ruling's items (1) and (2) do not pass across the band, alone or together.**
   - A 500 µm `VDD_3V3` class with `GND` in a 500 µm class passes at the point (82.8 mV) and fails in the band (up to 127.5).
   - **A 300 µm class buys nothing.** The gate counts copper in whole 62.5 µm cells, so 200 and 300 µm drawn both count as 125 µm (§2).
3. **`VDD_3V3_RF` needs a lever after all.** The split alone passes at the point (133.2 / 145) but fails in the band (109.6–166.1).
   - **L-RF2** (the neck-down, class 1,000 µm) passes across the band: 94.3 mV (76.8–120.1).
   - One router change, the neck-down, serves L-RF2 and also items (1) and (2) if those are ever wanted.
4. **Placement, the named finding.** U32's change moved no endpoint of the gate's paths and no intercept. It moved only where U1's pins reach their vias, through routing contention between U1 and U31 (§5).
   - With L-V1, `VDD_3V3` does not depend on `AET-WO-1325`, as predicted.
   - **What is not established:** the split's own re-placement. Every edge strip of today's board holds a part that is not a member, so the split moves more than U32 did, possibly including U11 and L2 (§5.3).
5. **The combination recommended for the ruling:** the split, L-V1 and L-RF2.
   - `VDD_3V3`: 84–86 mV, band top 100–102, against 110.
   - `VDD_3V3_RF`: 94.3 mV, band top 120.1, against 145.
   - **This is not §7's "no combination passes both".** The stop stays open on the split's own re-placement band (Q9).

## 1. The band: what moved, measured on both boards

Each of U1's power pins' bound is fitted as **R = c + L × r200 + e**. L is the pin's routed 200 µm fan-out to its first plane via (`perpin.txt`).

| Fit | r200, mΩ/mm | c, mΩ | Residual e, mΩ |
|---|---|---|---|
| Supply, main / pre-U32 | 8.83 / 8.38 | 23.74 / 25.27 | −2.5 … +2.1 / −3.4 … +4.9 |
| Return, main / pre-U32 | 8.62 / 8.56 | 30.62 / 30.38 | −2.3 … +1.6 / −1.2 … +1.1 |
| **Pooled** | **8.56** | **24.75 supply, 30.53 return** | **−3.4 … +5.0** |

- **U32's change moved L and never c.** The intercepts agree to 1.5 mΩ across the two boards.
- **The gate's terminals did not move:**
  - L2.2 → its first via is 0.75 mm on both boards.
  - U11.1, the return terminal (the extracts' `return` key), → its via is 2.125 mm on both. That is 18.2 of `c_ret`'s 30.5 mΩ.
- **Which pins moved:**
  - **Supply.** U1.33 went from 2.25 to 5.5 mm and U1.32 from 1.625 to 5.125. Both now reach the via at (90.75, 104.875) through C3.1 and U1.30's pads.
  - **Return.** U1.130 went from 0.625 to 4.625 mm, through C19.2 and C16.2. On the pre-U32 board the worst return pins were U1.31 at 4.0 mm (through C3.2) and U1.107 at 3.5 mm (through C9.2).
  - **On both boards the worst pins are the ones `route_ground`'s goal lets reach a via through other pads' copper** (`route.rs:2236-2238`).
- **The band used for every row below:**
  - **Uncapped.** Each worst pin's L moves by **4.0 mm either way**, the largest single-pin move observed (U1.130). Add the residual e, the region's effect on the return intercept (+0 … +3 mΩ, inferred), and the other currents' entries ±25 %, each capped at R11.
  - **Under a cap**, L lies anywhere in [0.625 mm, the cap].
  - **The limit of this band.** Two boards are two samples, and nothing caps an uncapped L above 8.6 mm. This band is the movement observed, not a worst case.

## 2. The track model, read from the gate (revises P3)

- `copper()` counts a 62.5 µm cell (`PITCH_NM`, `supply.rs:1277`) only when the whole cell lies inside the etched stadium (`in_union`, `:260`). The stadium's half-width is 0.4 W at 200 ‰ etch (`:763`).
- Router tracks lie on the 125 µm grid, which falls on cell boundaries. So **the counted width is 125 µm × ⌊0.4 W / 62.5⌋**, not 0.8 W.
- ρ/t = 958.7 mΩ·µm/mm (ρ at 125 °C over 30 µm).
- **k** is the excess of bends and diagonals over a straight track: 8.56 / 7.67 = 1.116, fitted at 200 µm. On widened track it is banded 1.0–1.25.
- The straight-track test (`supply.rs:2325-2348`) is exact only at 0 etch on a whole number of cells, and only checks "≥" at 200 ‰. It does not contradict this model.

| Drawn, µm | 200 | 300 | 400 | 500 | 750 | 1,000 |
|---|---|---|---|---|---|---|
| Counted, µm | 125 | **125** | 250 | 375 | 500 | 750 |
| mΩ/mm at k fit (band) | 8.56 (fit) | 8.56 (7.67–9.59) | 4.28 (3.83–4.79) | 2.85 (2.56–3.20) | 2.14 (1.92–2.40) | 1.43 (1.28–1.60) |

- **RF, refitted** from both boards (6 vias / 58.25 mm → 216.2 mΩ; 2 vias / 55.12 mm → 179.4 mΩ) at 2.853 mΩ/mm:
  - each via ≈ 6.97 mΩ;
  - base 8.2 mΩ;
  - track 157.2 of the 179.4.
- P3 had 2.40 mΩ/mm and a 132 + 47 split. That under-counted every track by 12–30 %.

## 3. The ruling's items, each with its band (with the split; `bands.txt`)

`VDD_3V3` = 0.750 × (S + R11) + 0.505 × min(R11, 42.5) + 0.261 × min(R11, 39.2), against 110 mV. Today's lengths: S = U1.33 at 5.5 mm, R11 = U1.130 at 4.625 mm.

| Item | Worst supply S / R11, mΩ | mV, point | Band | Verdict |
|---|---|---|---|---|
| The split alone | 71.8 / 70.1 | 138.2 | 73.8–207.2 | fail |
| **(1)** `VDD_3V3` class 300 / 400 / 500 µm, 0.6 mm neck at U1 | 71.8 / 47.6 / 39.6 ; 70.1 | 138.2 / 120.0 / 114.0 | top 214.6 / 179.9 / 168.4 | fail |
| **(2)** `GND` class 300 / 400 / 500 µm, neck | 71.8 ; 70.1 / 43.8 / 35.0 | 138.2 / 118.4 / 107.0 | top 215.0 / 178.5 / 166.4 | fail; 500 passes only at the point |
| (1) + (2) at 400 / 500 µm | 47.6 / 43.8 ; 39.6 / 35.0 | 100.3 / 82.8 | 53.6–151.3 / 47.9–127.5 | **passes at the point, fails in the band** |
| **(3) L-V1** cap 1.0 mm on U1's power pins | 33.3 / 39.1 | **84.2** | **68.2–100.1** | **passes across the band, or refused** |
| L-V1 cap 1.5 mm on U1's power pins | 37.6 / 43.4 | 92.4 | 68.2–109.2 | passes, by 0.8 mV at the band top |
| L-V1 cap 1.5 mm on U1's pins plus L2.2 and U11.1 | 37.6 / 38.0 | **85.8** | **61.2–101.7** | **passes across the band, or refused** |
| L-V1 cap 2.0 mm on U1's pins / plus the terminals | 41.9 / 47.7 ; 41.9 / 46.6 | 98.8 / 98.0 | top 116.5 / 115.7 | fails in the band |
| L-V1 cap 2.0 mm (pins and terminals) + (1) + (2) at 400 µm | 32.7 / 31.5 | 72.2 | 49.5–91.7 | passes, with the most margin; needs the neck-down too |

- **(1), a wider `VDD_3V3` class.**
  - Drawable only with the neck-down at U1's 0.3 mm pads. This is the 1303b `IMU_SCK` precedent, and 4413's RF class refused at U31 pad 14.
  - It acts on S only, and only on the part of L beyond the neck. Its whole benefit sits inside the 4 mm length band.
- **(2), `GND` in a class.**
  - **Expressible today.** `classes.rs` refuses `GND` only in a pair (`PairOnRail`, `:193`). `known()` (`:240`) admits it in a class, and the router takes `self.rule(net)` per net.
  - **It is board-wide.** Every `GND` pad's fan-out and every stitching via goes to the class width and via. Above 300 µm it is refused at the first fine-pitch `GND` pad (U1's 0.3 mm pads, the QFNs) without the neck-down. It perturbs the routing of every board net, so the band's 4 mm move applies across the whole board.
  - It moves R11 by widening U1.130's 4.625 mm and U11.1's 2.125 mm.
- **(3), R11 by name: U1.130, 70.734 mΩ.** That is the intercept (30.5 mΩ) plus 4.625 mm × 8.56 mΩ/mm of 200 µm track through C19.2 and C16.2, to the via at (97.0, 81.625).
  - **The lost exit.** On the pre-U32 board, pin 130 had its own via at (98.25, 90.625), 0.625 mm routed. That site is now crossed on F.Cu by `/WIFI_TX`, from U1.129, the pad next to 130, to U31.2.
  - **What moves R11:**
    1. Pin 130's fan-out length. L-V1 brings it to 0.625–1.0 mm, about 36–39 mΩ, and the next worst pin is U1.16 at 42.2.
    2. U11.1's 2.125 mm exit, 18.2 mΩ of the intercept. L-V1 with the terminals included, or a `GND` class, reduces it.
    3. The rest of the intercept: two via barrels and In1.Cu's spreading. It moves only with the stack-up or with U11's position relative to U1.
  - **R11 also caps the others' charges.** At R11 ≤ 42.5 mΩ, the RF load and U13's input are charged at R11, so lowering R11 lowers them too.
- **(4), placement:** §5.
- **(5), the RF levers through the band.** `VDD_3V3_RF` = 0.505 × (S + R11) + 1.102 × R11, against 145 mV. The band is the observed move either way: 4 vias and 3.13 mm.

| RF | S, mΩ | mV, point | Band | Verdict |
|---|---|---|---|---|
| The split alone, 500 µm | 179.4 | 133.2 | 109.6–166.1 | passes at the point, **fails in the band** |
| L-RF2 neck-down, class 750 µm, 0.6 mm necks at 500 | 140.9 | 113.8 | 93.2–143.1 | passes, by 1.9 at the band top |
| **L-RF2, class 1,000 µm** | **102.5** | **94.3** | **76.8–120.1** | **passes across the band** |
| L-RF3, U13 at U30's pin, 15 mm at 500 µm [inferred] | 64.9 | 75.4 | 48.9–112.5 | passes; it moves U13's input loop, so its band is the least certain |

L-RF1, the wider class without the neck-down, stays undrawable (4413: refused at U31 pad 14 and U30 pad 1). M2 checks 550 µm.

## 4. L-V1, the design (to replace `DESIGN.md` §5's first item once ruled; Q1)

- **The key, on the domain:** `voltage_domains[].fanout_max_um`. It is required to be absent or a positive integer, and is absent on every existing example, so no board moves.
  - **What it covers:** every pin the gate reads for that domain. That is the load's supply pins, its return pins, the source terminal (the buck's inductor pad) and the return terminal (the buck's `GND` pad).
  - A class-level key would not cover U1's `GND` pins without `GND` in a class (item 2's board-wide cost), so the domain is the right home.
- **The router.**
  - The covered pads are routed first, before any signal net.
  - Each covered pad's goal is its own net's via within the cap, routed. `route_ground`'s `joined` alternative is dropped for these pads, so they never reach a via through another pad's copper.
  - A pad that cannot meet the cap is refused, `FanoutUnmet {reference, pin, cap_um, best_um}`, never routed long.
  - `4414`'s `rip` and `remap` are not touched. These pads are routed before the queue exists.
- **The gate** reads the cap from the copper: each covered pin's routed exit, which `perpin.py`'s walk does in the scratch. A pin over the cap is a refusal, so the judge does not trust the router (`INV-07`).
- **Drawability, by hand (the hardest run, U1 pins 30–33, alternating V G V V at 0.5 mm pitch).**
  - The pads are 1.475 × 0.3 mm, with their inner end at x ≈ 90.08.
  - Vias of 750 µm (V) and 600 µm (G) at 200 µm clearance need ≥ 0.875 mm between centres.
  - V30 goes to (90.75, 105.5) and V32 + V33 share (90.75, 107.0): 1.5 mm apart, both about 0.7–0.9 mm routed.
  - G31 goes outward to (87.9, 106.25), about 0.7 mm, past pins 27–29 and 35, which are unconnected.
  - So 1.0 mm is drawable for this run if the sites are reserved first. Each other run is a G V pair (16/17, 38/39, … 130/131) and takes one via inward and one outward.
  - **The risk:** an outward via on a pin's axis sits 0.5 mm from its neighbour's outward signal stub, which needs 0.6 mm. The stub must jog, or that pin goes inward at about 1.5 mm. This is why the 1.5 mm row with the terminals is offered beside the 1.0 mm row.
- **Lines:** 200–350 (key and validation, router order and goal, the judge's check, planted tests).

## 5. Placement, the named finding (item 4)

### 5.1 What U32's change moved, by part

| Part | Before → after | Effect |
|---|---|---|
| U1, U11, L2, C3, C16, C19, U31 | not moved | the gate's endpoints and intercepts are unchanged (§1) |
| **U32** (4413's rail monitor, SOT-23-3) and **C95** | added at (75.4, 100.15) and (79.0, 99.35), in the channel between U1's west row and U31 | contention: the router re-routed U1's fan-outs |
| `/WIFI_TX` (U1.129 → U31.2) | re-routed | now crosses U1.130's old via site, which cost R11 +34 mΩ |
| U1.31's `GND` via | moved to (90.75, 106.5) | sits 0.76 mm from pin 33's old via site, which moved pins 32 and 33 onto C3.1, adding about 22 mΩ to S |
| J5 and J6 | swapped positions on the east edge (92.15 ↔ 105.2) | none on these paths |
| J4, J7, the outline's west edge | 0.9 mm west | none on these paths |
| L3, U13 | 0.5 mm east | the RF path (§3 (5)) |

**§2 of `PREDICTIONS.md` said "None of these parts moved."** That holds for the gate's endpoints and the decoupling capacitors, not for the board: J4, J5, J6, J7, L3, U13 and the outline moved.

### 5.2 What it means for `AET-WO-1325`

- **Where the endpoints sit matters little** (inferred). In `c_sup`'s 24.75 mΩ, about 6.4 is L2.2's fan-out, about 14 is two vias, and about 4 is In2.Cu's spreading over the 37 mm from L2 to U1.
- **Placement acts through routing contention at U1's ring.** Fixing parts' positions (1325's envelope) does not by itself stop a later part from changing that contention.
- **With L-V1, no 1325 dependency is predicted for `VDD_3V3`.** Without it, (1) and (2) fail across the band, and the dependency would be on routing order rather than on fixed-part placement.

### 5.3 What this band does not cover: the split's own re-placement

- **Every edge strip of today's board holds a part that is not a member.** The outline is x 55.05–140.95, y 29.7–129.45.

| Strip | Not members inside it |
|---|---|
| Top | U13, L3, U30 |
| Bottom | U1's ring |
| East | U11, L2 |
| West | U32 |

- **The members are spread across the board.** J4 (68.7, 68.55) and J7 are on the west edge, U10 (95.55, 67.7) is mid-north, and J5, J6 and J8 are on the east edge.
- So the power group moves parts that are not members, and possibly U11 and L2, the gate's terminals.
- With L-V1 covering the terminals, the remaining sensitivity is the via and plane share of the intercepts, about 14–18 mΩ, inferred as stable. **That is an inference, not a measurement.**
- **Measured at:** 4415d (the fixture, end to end: region plus placer) for the mechanism, and Sentinel-03's adoption, the board follow-up outside this fence, for the number (Q9).

## 6. The tie and J5 (the ruling's tie paragraph)

- **The tie:** CRCW0402_Z_0, ≤ 20 mΩ, 1.5 A (`power-parts.json:2719`). The on-board DC crossing is U11's plus U13's inputs, about 613 mA.
- **J5 goes on the battery side by design.** J5's pin 6 names `GND_PWR` in `connectors[]`.
  - A plain connector admits it through the same change that admits it for DS-009. `net_kinds` (`connectors.rs:330`) gains the declared net as `NetKind::Ground`. No J5-specific engine code.
  - **J5 joins the power group** and so the region. It already sits on the east edge with J6 and J8.
  - **The off-board loop.** ESC ground → battery minus → J4 minus is then entirely on N1, so it never crosses the tie, and J5 drops out of `DESIGN.md` §2.4's false condition.
  - **The cost, named:** MOTOR1–4's signal return crosses the tie, a few mA of DShot edges, which is not a gate current.
- **What stays named.** Any port left on `GND` whose peer is grounded elsewhere is an off-board loop with an unbounded current. That is J2 and J3 if a grounded host is attached while the pack is in.
  - **The tie's rating check covers the on-board crossing only.** Its verdict states this: `supply: the tie's rating covers the on-board crossing (613 mA); an off-board loop through a port on GND is unbounded and is not covered`.
  - Q8 asks whether that is the right shape.

## 7. What this revises in `PREDICTIONS.md` (left as committed)

| There | Now |
|---|---|
| §2: "None of these parts moved" | §5.1: the endpoints and decoupling caps did not move; J4–J7, L3, U13 and the outline did |
| §2's band: own terms ±25 % | §1: fan-out length ±4.0 mm per worst pin, or [0.625, cap] under a cap; residual −3.4 … +5.0; others' entries ±25 % capped at R11 |
| P2: RF passes over most of the band | fails in the band (109.6–166.1): a lever is required |
| P3: 2.40 mΩ/mm at 500 µm; 132 + 47 split | 2.853 mΩ/mm (375 µm counted, k 1.116); vias 6.97 each, base 8.2, track 157.2 |
| P3 L-RF2: 115 mΩ, 100.7 mV (82–119) | 102.5 mΩ, 94.3 mV (76.8–120.1) |
| P4 L-V1: ≤ 87 mΩ, ≤ 96.6 mV (92–114) | cap 1.0 mm: 72.4 mΩ, 84.2 mV (68.2–100.1); with the terminals at 1.5 mm: 85.8 (61.2–101.7) |
| P4 L-V2 (`GND` in a class): "no expected gain" | expressible today, but drawable above 300 µm only with the neck-down; it moves R11 (43.8 at 400 µm, 35.0 at 500) but fails in the band |
| P5: split + L-V1 passes both | `VDD_3V3` yes; RF only at the point. **Split + L-V1 + L-RF2** passes both across the band |

## 8. The probes, revised (after `4414`'s READY, one container at a time)

- **M1.** `extract` on `main`'s Sentinel-03, and `perpin.py` on that emitted board: the fit (§1) re-checked against the repository's own board.
- **M2.** `VDD_3V3_RF` at 550 µm, specification only. Predicted refused at U31 pad 14. It confirms L-RF1 is undrawable without L-RF2.
- **M3.** L-V1 as a scratch prototype (env-gated, never committed): covered pads routed first, with the `joined` goal dropped.
  - It reports per cap value (1.0, 1.5 and 2.0 mm) the pins that miss, each with its best length. Then come the own terms and the bands.
  - Predicted: the 1.0 mm cap is met on U1's pins, or missed only on pins next to a signal pad's outward stub. At 1.5 mm with the terminals, every pin is met.
- **M4.** The emit-time baseline: 3 plain runs. Predicted within ±3 % of `4414`'s READY figure.

## 9. The staging, revised

| Stage | Content | Lines |
|---|---|---|
| 4415 | `supply.rs`: the copper-read charge and its conditions, on planted boards; no IR | 200–320 |
| 4415a | The IR block, validation, `net_kinds` and DS-009, version 33; emit refuses a declared block it cannot draw | 300–570 |
| 4415b | Zones carry a region (reader, `copper()`, pour); outline-only boards identical | 330–640 |
| 4415c | Schematic (rail, tie, members) + stack + router region masks + judge | 310–560 |
| 4415d | Placer power group, region sizing, the fixture end to end, the planted cases, the junction screen; first measure of the re-placement (Q9) | 250–520, may split |
| **4415e** | **L-V1**: `fanout_max_um`, router order and goal, the gate's check, `FanoutUnmet` | 200–350 |
| **4415f** | **The neck-down** (`Segment` gains a width; every per-segment width reader), required for L-RF2 | 270–540 |

Each stage is gated on a declared key, so every existing board stays byte-identical. Sentinel-03's adoption is the board follow-up (outside the fence).

## 10. Questions (Q1 and Q9 are new or changed)

- **Q1 (changed).** Is L-V1 adopted as `VDD_3V3`'s lever, on the domain (`fanout_max_um`) and covering the gate's terminals? And which cap: 1.0 mm on U1's pins, or 1.5 mm with the terminals? I lean to 1.5 mm with the terminals, which has more room to draw and passes across the band at 101.7 / 110.
- **Q2.** The IR shape: connector pins name `GND_PWR` themselves.
- **Q3.** The region is derived by the placer, never declared.
- **Q4.** For J ≥ 2 joins: the ⌊J/2⌋ lemma, or R11.
- **Q5.** Do capacitors count as joins?
- **Q6 (answered by design, §6).** J5's pin 6 goes on `GND_PWR`, inside the region.
- **Q7.** The bump to 33 moves the `specification_sha256` lines in 18 files under `boards/` and S01-bench's MANIFEST, but no copper. Does that count as a board moving a byte?
- **Q8.** Should the tie's rating check state the off-board loop as uncovered (§6)?
- **Q9 (new).** The split's own re-placement band cannot be predicted from these two boards (§5.3). Is it acceptable that 4415d measures it on the fixture and the board follow-up measures it on Sentinel-03, with §7's stop applying there if it fails?
