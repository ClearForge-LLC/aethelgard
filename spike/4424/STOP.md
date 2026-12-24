# AET-WO-4424 (1): the options, measured. STOPPED for the ruling

**Base:** 2026-12-24, `main` `11f5e5d2`.
- **Predictions:** `PREDICTIONS.md`, committed `449f65aa` before any run.
- **The baseline** is `4423` stage B's planted board (`/scratch/forge/aet-4423-cache/m/b-p-final`). `main`'s engine source is that stage's, and no figure of it was re-run.
- **Evidence:** under `/scratch/forge/aet-4424-cache/m/` (scratch disk, not backed up). The figures are quoted here.
- **Conditions:** every container ran capped, one at a time, with MemAvailable ≥ 16 GiB. The load average is given with each timing.

**In short:**
- **(b), a 0 Ω part, is the one option that works without a waiver or a re-ruled antenna.** It uses `CRCW0402_Z_0`, the held jumper R70 already ties the ground split with.
- **The probe emits, and KiCad's DRC finds nothing on its copper:** no short and no clearance finding.
- **It is not a Kelvin connection at U30.1, and no separate-net option can be.** The pad has one entry face, and the 1 mm rail fills it, so the join is the part's pad on the rail, upstream of U30.1. So U30's credit becomes **drop-bounded**: the monitor's falling minimum, less U30's current over the rail leg from the join to U30.1. That is the mechanism A7 needs for U31.B, so it is built once.
- **The margin is 3 mV:** U30's VDD33 minimum is 3,000 mV, against TPS3839G33's VIT− minimum of 3,003 mV. So the leg must stay under about 5.9 mΩ at 506 mA. On the probe it is about 1.4 mV by arithmetic; the engine's bound is not yet measured.
- **(a) needs a waiver,** measured.
- **(c) needs the antenna ruling D2 changed,** not a placement.

## 1. The table

| Option | Change | Predicted | Measured | Cost |
|---|---|---|---|---|
| **(a)** Net-tie footprint, no `net_tie_pad_groups` | a footprint whose copper joins a `VDD_3V3_RF` pad to the sense net's | KiCad reports ≥ 1 `shorting_items` and ≥ 1 `clearance` on the tie's own copper; with the token, none. So a waiver | **KiCad 10.0.7 (`m/a-tie/`), with no token:** 2 `shorting_items` (the footprint's copper against each pad) and 2 `solder_mask_bridge`, all errors; **no `clearance`** (failed prediction). **With the token:** none. A two-pad part with no copper bridge: none. | **Needs a waiver** (§7). Either KiCad's token, which `board::prepare` refuses (`BoardWaiver`), or an engine rule accepting four named errors: the same waiver in another place. Its join would sit where (b)'s does, upstream of U30.1. **Not proposed.** |
| **(b)** 0 Ω part `CRCW0402_Z_0` (≤ 20 mΩ, 1.5 A, VISHAY_20035 p. 2, held) | +1 part (R92 in the probe), +1 net (`/VDD_3V3_RF_SENSE`, default class). U32.3 and C95.1 move to it. The part is anchored to U30.1 | emit passes; DRC clean; ERC passes; `extract` refuses U30's rail as off-net. Sense route 60–90 mm. Islands 142 ± 12, contacts unchanged. U10 F.Cu 1,532 ± 40. 5–12 nets move. Emit 55 ± 10 s | **The probe** (`m/probe-b.patch`, `AET_PROBE_TIE=U32:U30:1`, on the planted board; `m/p-b2/`): see §2 | Engine change in six places (§3). BOM +1 line. No new parts row. One optional specification key, no bump. |
| **(c)** Placement giving U30.1 a second face, same net | U30 moved so that its rail pad has a free face | No placement within the ruled rules does it | **Geometry on the baseline** (`m/geo1.py`): U30.1 is at x 119.54–121.04, y 32.85–33.75. **Top face:** 0.65 mm below the board's edge, which is the antenna edge (`radio_corner`, D2); the edge rule leaves 0.15 mm, and a `SUPPLY_RF` branch needs 1 mm. **Bottom face:** 0.6 mm to U30.2 (`/U32_RESET`). **Inner face:** under the module. The 0.65 mm is the footprint's own, so every corner gives the same. Not emitted: `radio_corner` puts the outline's top edge on the antenna edge by construction, so the probe would only move the edge. | **Needs D2 re-ruled** (antenna area on the board): U30 ≥ 0.85 mm lower against the edge, with its group. Then a 1 mm `SUPPLY_RF` branch of about 80 mm (A4a's length), against U10's 32 mm² F.Cu margin. **Not proposed.** |

## 2. (b) measured: the probe

Run under the suite lock, 2026-12-24 08:30–08:50Z, load average 4.05 → 1.77, MemAvailable 45 GiB.

| What | Predicted | Measured |
|---|---|---|
| emit | 0, 55 ± 10 s | **0, 72 s** (load 4–5, three builders) — failed by time |
| outline | — | 95.75 × 99.55 mm (baseline 95.90 × 98.90) |
| `check drc` | 0 | **1, one `loop_rule`:** R92 2,585 µm from U30.1 against the probe's own 2.0 mm anchor bound, an arbitrary number. KiCad's copper findings: **none**. |
| `check erc` | 0 | **1, `power_pin_not_driven` at U32.3** (failed). The fix is known: draw the sense net as a rail, and it gets its `PWR_FLAG` (`schematic.rs`: every rail does). |
| `extract` | 1, U30's rail off-net | **2, `SupplySinkUncounted`:** "R92 … is on `VDD_3V3_RF`, and no `power.loads` entry names it" (failed). The tie is the monitor's path, not a sink; an engine change. |
| `extract` with a planted R92 load row (946 s, load 2.8–4.1) | 1 | **1, as predicted:** `monitor_untapped` U30, rail: "U32.3 is on `/VDD_3V3_RF_SENSE`, not `VDD_3V3_RF`"; U30's ground side credited. `supervisor_window_unbounded`: "U32.3 is no pad on `VDD_3V3_RF`". U31.B as before, its rail piece reaching 13 other pads (14 on the baseline; U32.3 left the net). |
| the sense route | 60–90 mm | **80.25 mm** (41.25 F.Cu, 39.0 B.Cu), 8 vias |
| the join | J.1 within 3 mm, leg ≤ 1 mV | R92.1 meets the 1 mm rail at about (116.3, 34.75). The rail runs about 4.4 mm into U30.1's face (0.6 + 1.1 + 2.75 mm of 1 mm track). **Arithmetic, not the engine's bound:** about 2.2 mΩ at 35 µm, 2.75 mΩ at the gate's 0.8 width, so 1.1–1.4 mV at 506 mA against the 3 mV margin. |
| islands, contacts | 142 ± 12; contacts unchanged | **158 / 729.643 mm²** (failed; baseline 142 / 685.053). **Contacts identical** to `ci/expect/s03-bound-fill.tsv`'s `a3` rows (137 touch rows). |
| other nets moved | 5–12 | **55** (failed). Adding a part re-runs placement: U32 moved from about (84, 80) to (123, 101). |
| U10 F/B/In1 | 1,532 ± 40 | 1,541 / 1,711 / 1,861 mm² |
| **U11 F.Cu** | not stated | **713 mm² against 700 needed** (baseline 1,649): a 13 mm² margin. B/In1 2,883 / 3,404. U13 F.Cu 1,067 (1,185). This is a fragility of the re-placed board, as F27 was of U10. |
| `VDD_3V3_RF` drop | — (A6: ± 5 mV) | **97,793 µV / 145 mV** (planted baseline 89,113), load 507 mA with the planted row |
| U33's window | — | passes, bottom 3,202,493 µV, margin 45.5 mV (baseline 53.5). U32's: rail half refused (above), ground half 56,199 µV (baseline 44,106). |

**Failed predictions,** as `4423` §B0 listed them:
- 3, the clearance finding;
- 6, ERC;
- 8, `extract`'s first refusal;
- 10, the islands;
- 11, the nets moved;
- 12, the emit time;
- not stated at all: U11's F.Cu pour and the window's ground half.

None changes the recommendation. U11 changes the risk (§5, R5).

## 3. (b): what the engine needs

1. **The key** (`aethelgard-ir`, `RUL-01`).
   - `power.rail_monitors[].tie`: `{reference, part}`, a held `jumper` row (refused by name otherwise, as `GroundSplitTieUnheld` is).
   - **Absent:** the monitor's pin stays on the rail and the rail side is refused as today. That is the conservative case (`RUL-14`, 2026-11-17).
   - **No bump**, by the README's version-16 precedent and `power.port_budgets` (`4423` F49).
2. **The schematic and placement.**
   - The sense net is `/<monitor>_SENSE`, drawn as a rail, so it gets a `PWR_FLAG`.
   - The tie is drawn as `ground_tie` draws R70, and anchored to the part's supply pad.
   - The anchor's bound is set from the margin (R3).
3. **The router.**
   - The leg is laid as an A4b branch: U30.1 to the tie's rail pad.
   - The rest of the rail is fenced off it, and joins only inside the tie's pad. That is what "at U30.1" is: U30.1 is a leaf of the rail, and its only neighbour is the tie.
   - The rail has no fill, so the leg needs no A3 keep-out. The sense net is foreign copper to every fill.
4. **The load model.** A declared tie is the monitor's path, not a sink: no load row, and U32's 1 mA is charged through it.
5. **The tap** (`tap.rs`, single-threaded). A tied rail side is two pieces, both judged from the copper:
   - **the sense piece:** U32.3, C95.1 and the tie's sense pad, no fill, F33's clearance;
   - **the leg:** U30.1 and the tie's rail pad, no other pad, no fill.
   - **§5's six plants, each refused by name:**
     - a second join;
     - a join off U30.1 (the leg holds another pad or a fill);
     - a sense branch meeting the rail upstream (a short, which DRC also refuses);
     - no join;
     - the tie on the board but not in the BOM;
     - the waiver token (`BoardWaiver`, as today).
6. **The credit, drop-bounded: one mechanism.**
   - A device's guaranteed minimum is the monitor's falling minimum, less the device's current times the copper's bound from the sense point to its pin.
   - It is judged against the device's own minimum, by `extract`, on the copper.
   - **U30:** over the leg (3 mV margin).
   - **U31.B (A7):** over the rail from the tie to U31.14, against its 1,080 mV minimum (> 1.9 V margin).
   - U30's credit condition then states that it is drop-bounded, not that "no current-carrying copper" lies between. The A8 window's rail half runs through the tie: U32's 1 mA over the tie's 20 mΩ and the sense copper.

Carried from `4423` (§1 item 3), in stage 1:
- **F50 2.** `validate` refuses a clearance ≥ 0.5 mm by name. `THERMAL_GAP_NM` moves to `aethelgard-ir`, and `aethelgard-eda` reads it from there. All 39 specifications are at 200 µm, so nothing moves.
- **F50 3.** An `extract` test pins each window.
- **Reduction 5.** The unreachable `unwrap_or_default` is labelled.

## 4. Staging proposal (two stages)

| Stage | What | Moves | Lines (estimate, source + tests) |
|---|---|---|---|
| **1: the engine** | §3 items 1–6, F50 2/3, reduction 5. `ci/plant-s03-bound.py` declares the tie on its U30 binding. Proven on the planted board and on fixtures. Ends with an adversarial and a reduction pass. | **The planted board only.** Sentinel-03's bytes and every other board's do not move (hash list, `check drc` on each). | 1,300–1,900 |
| **2: the board, A6 and A7** | Sentinel-03 declares the tie and binds U30. U30 is credited, drop-bounded. U31.B is credited off the tie (A7), readiness passes, and `verify --fab-out` writes the package. `ci/expect/` moves by hand (`RUL-22`). `check fill --rows` is regenerated, and its islands and contacts are reported against `4423`'s. `bench-package-s03` becomes one `verify --fab-out` (about 40 min in CI against 90). The planted job is retired or kept as R4 rules. FEEDBACK. | Sentinel-03's bytes and package | 500–900 |

The WO's A6 (U30 credited, U31.B still named) and A7 land together in stage 2, because one mechanism credits both. Split them only if the ruling wants A6's intermediate state pinned in CI.

## 5. Rulings asked

- **R1:** (b), and the two stages.
- **R2:** U30's credit becomes drop-bounded, with its condition text changed. The margin is 3 mV (3,003 against 3,000 mV), so the leg must bound under about 5.9 mΩ. If stage 1 measures the engine's bound over that, it stops.
- **R3:** "at U30.1" is defined by the copper: U30.1 is a leaf whose only neighbour is the tie, and the leg holds no other pad and no fill. The tie's anchor bound is an engine choice, set so the leg fits the margin, and cited to it.
- **R4:** the planted job after stage 2. R6 kept it "through A7". After stage 2 the real board carries U30's binding, and U33 proves only a second monitor. Retire it into a tier-1 test, or keep it.
- **R5: U11's F.Cu margin.** It fell to 13 mm² when the extra part re-ran placement. Stage 2's board is a different placement, so it is measured there. If it is refused (`BuckPourShort`), that stage stops: nothing is tuned.
- **R6:** the key's name and shape (`power.rail_monitors[].tie`), and no bump.
