# AET-WO-4423 (1): predictions, committed before any measurement

2026-12-14, base `main` `a4ff70a5`. Every board below is emitted by the CLI built at `a4ff70a5` (debug, as CI builds it) in the pinned image (`container/IMAGE`), and every emitted board goes through `check drc` (ERC, DRC with every loop rule, parity) as well as `extract`. The F9 count uses a separate probe tree (`/scratch/forge/aet-4423-probe`, `a4ff70a5` plus one `eprintln` per ladder rung, never committed).

**Read before predicting (not measurements):** the work order, `BOUNDS-S03.md`, FEEDBACK 4415 F9/F11/F15/F20/F24/F33/F37/F39, 4416 F2/F4/F5/F6 and Q5–Q8, 4413 G1, the 2026-12-14 audit, roadmap §7.1's six rows, `ci.yml` L650–800 and `ci/plant-s03-bound.py`. The specification diff from `examples/sentinel-03.json` to `bounds/s03-bounds.json` is: J5–J8's one ground pin each to `GND_PWR`, `power.ground_split`, `VDD_3V3`'s `fanout_max_um` 1500, the `SUPPLY_RF` class with its U31 neck. All four fields exist at specification 37, so **adopting it needs no version bump**. The eGH catalogue is held, though not in `~/.cache/aet-held/`: `~/.cache/aet-4300f/ds/eGH.pdf`, sha256 `b1dcb317…b722` (= `JST_GH_SHA256`), p. 1 "Current rating: 1.0 A AC/DC (AWG #26)". CI's s03 timings come from run 48222605661 at `54b1c1a0`.

## The measurements and what I expect

| # | Measurement | Prediction | Confidence |
|---|---|---|---|
| M1 | `main`'s Sentinel-03: emit, `check drc`, `extract` | emit 0; `check drc` pass; `extract` exit 1 with exactly CI's two strings: `VDD_3V3` 286657 µV at 750 mA over 110 mV, `VDD_3V3_RF` 220845 µV at 505 mA over 145 mV | high |
| M2 | The adopted board (`bounds/s03-bounds.json`) on `a4ff70a5` | identical to BOUNDS-S03's seed 0: board sha256 `b650df4d…`, 98.40 × 99.55 mm; `check drc` pass; `extract` pass with `VDD_3V3` 70.400 mV, `VDD_3V3_RF` 88.089 mV, joins 1 (R70), U10 1,589 / 1,913 / 1,758 mm² (nothing in `aethelgard-eda` moved since `54b1c1a0`) | high |
| M2b | J5–J8's pads on M2's board | every ground pin and both `MP` pads of each on `GND_PWR`, none on `GND` (the g2 rule, `schematic.rs:2121`); so no port is a join, and F20/F24 need no engine change for Sentinel-03 | high |
| M3 | M2's specification with U30 bound to U32 (`monitor_bound: true`): emit, then `extract` | the board is byte-identical to M2 (the binding moves no copper); `extract` exit 1 by `monitor_untapped` for U30 alone, both drop limits passing. The rail side fails as in 4416 (U32.3's piece holds other pads, U31.14 and L3.2 among them), the ground side fails (U32.1 on its own via to the plane) | medium (the placement differs from 4416's board, so the named pads may differ) |
| M4 | F9 on the adopted board (the probe's rung trace; 8 rungs × pour steps) | the ladder chooses a rung that is not bounded-first; at least 5 of the 8 bounded-first calls at step 0 refuse at `/EXT_SDA` naming held fan-outs of `VDD_3V3` (F15: with the RF class all bounded-first calls refused). Band: 4–8 | low (the split moved the layout since c2) |
| M5 | s024l split, untrimmed (U10 1,170 mW) | emit refuses `BuckPourShort`, U10 1,124 / 1,298 / 1,185 mm² against 1,500 (F39), after the router has run every rung | high |
| M6 | Emit wall time, debug, in the image | M1 3–8 min; M2 shorter than M1 by about a quarter (the cap ended 7 rungs early in 4415b), band 2–7 min | low |
| M7 | `verify` on the adopted specification with the 17 scenarios (rebased, as the plant does) | refused or failed on acknowledgements before or beside the gates: the split moves condition texts (the supply note and Q1's input path, which quotes the current), so at least one acknowledgement is `ConditionAcknowledgementDrifted`. If not, every gate passes and `--fab-out` is refused by readiness naming U30 and U31.B, as today | medium |

## The design questions, predicted

| Item | Predicted answer |
|---|---|
| **The split ports' grounds (F20, F24)** | already met by the specification change: each of J5–J8 has one ground pin, put on `GND_PWR`, and the g2 rule moves both `MP` pads with it. A board change, no engine change; footprints `JST_GH_SM0{4,6}B-GHS-TB_1x0{4,6}-1MP_P1.25mm_Horizontal` (two `MP` pads each). A test asserts the pads on the read board |
| **The bound monitor's copper (4416 F2, Q5)** | engine work in three places: a pour keep-out around U32, its bypass and the tap on F.Cu and B.Cu (pours); two tap branches (router: a dedicated trace from U30's supply and ground pads to U32's pins, carrying no other pad); U32 and its bypass placed beside U30 (placer). Then the board sets `monitor_bound`. The largest stage, about 400–600 lines |
| **U31.B's credit (F5, Q6)** | engine: a drop-bounded credit from `extract`'s bound to U31.14 against 1,080 mV, derived, no new field (U31.B's minimum is already held). With the copper's bound around 88 mV, U31.14 is far above 1,080 mV, so it passes |
| **The supervisor window (F4, F6)** | engine: read the window at U32's pin, less the tap's residual (U32's own IDD and the EN current through the tap's copper); U30's EN current held at 25 °C only, so its use is a named condition. With a tap the 1 mV margin grows, since the bound drop to U30 is about 88 mV of the 145 limit |
| **U30's 3.6 V at both ends (G1)** | a board change once the monitor senses at the pad: U13's set point may come down; otherwise stays named. Expect no change in this work order beyond restating G1 with the tap |
| **The GH ports' share** | a per-port share of `VDD_5V` (a `reference`d load per port, J6/J7/J8), each at most the 1,000 mA contact rating, the three summing to the 2,000 mA budget; needs a field and a judge (specification 38) unless the existing `loads[].reference` can carry it |
| **The strip's sizing (F39)** | `BuckPourShort` after routing stays enough for Sentinel-03 (89 mm² of margin); a pre-routing estimate is an upper bound only, so it can refuse only the hopeless. I lean to a named pre-route refusal, not widening |
| **One source for CI's expectations (`RUL-22`)** | the pinned numbers move to one committed file the test reads, and a tier-1 test compares that file with the board's own `extract`, so a pinned copy that disagrees fails |
| **Cost** | today's `bench-package-s03` is 45.7 min (`verify` 38.8, `--fab-out` refused in 4.7). Once readiness passes, `--fab-out` runs every gate again: about 80 min against the job's 90-minute limit, unless the two steps become one |
