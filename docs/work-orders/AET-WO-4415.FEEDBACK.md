# AET-WO-4415 FEEDBACK: the single-join ground split, with the supply-path levers

Builder: the 4415 builder, 2026-11-29. Branch `wo/aet-4415-ground-split` from `main` `e661f775`, with `main` `6be7d1ee` (4414) merged in. This file is opened at part (1) and is finished at the work order's close.

## Findings

**F1. The supply gate counts copper in whole 62.5 µm cells, so a track's bound width moves in steps of 156.25 µm drawn** (the architect's 05:42Z ruling: a finding about the gate's resolution, not a defect).

- **How the gate counts width:**
  - `copper()` counts a cell (`PITCH_NM`, `supply.rs:1277`) only when the whole cell lies inside the etched stadium (`in_union`, `:260`).
  - The stadium's half-width is 0.4 W at 200 ‰ etch (`:763`).
  - Router tracks lie on the 125 µm grid, which falls on cell boundaries.
  - So the counted width is **125 µm × ⌊0.4 W / 62.5⌋**.

| Drawn width W, µm | 200 | 300 | 400 | 500 | 750 | 1,000 |
|---|---|---|---|---|---|---|
| Counted width, µm | 125 | 125 | 250 | 375 | 500 | 750 |

- **A 300 µm class therefore bounds exactly as 200 µm does.**
- **Bends and diagonals add about 12 %.** On both routed Sentinel-03 boards, U1's 200 µm fan-outs fit 8.56 mΩ/mm, against 7.67 for a straight 125 µm track (`spike/4415/data/perpin.txt`, `bands.py`).
- **The bound stays sound.** It is conservative: it is never under the copper's true resistance.
- **The cost is pessimism**, largest on narrow track: 200 µm drawn is priced at 125 µm counted, against 160 µm etched.
- **For future class choices:**
  - The counted width steps up at W = 156.25 n µm drawn. The smallest whole-µm widths that reach each step are 313, 469, 625 and 782 µm. A width just under a threshold counts as the step below: 312 µm counts as 125 µm, the same as 200.
  - **Measured (M2):** `VDD_3V3_RF` at 550 µm drawn routed the same 55.12 mm, 2-via path as at 500 µm, and its bound is the same 179,400 µΩ. Both count as 375 µm.
  - Any width estimate should use the counted width, not 0.8 W. `PREDICTIONS.md` P3 did not, and under-counted every track by 12–30 % (corrected in `PREDICTIONS-2.md` §2).
- **A finer pitch** would tighten the bound at the cost of the gate's time. That is out of this work order's scope and recorded for the backlog.

**F2. The survey's lever list was stale by one board change.**
- `spike/4413/survey-ground.md`'s figures predate U32 (`86a1f280`).
- On `main` the split binds on `VDD_3V3`, not on `VDD_3V3_RF`.
- Part (1)'s re-check on current `main` caught it, and the 04:46Z ruling widened the levers to the domain that binds.

**F3. The worst pins on both routed boards are the ones `route_ground`'s goal lets reach a via through other pads' copper** (`route.rs` `route_ground`: `joined.contains(&n)`).
- U1.33 and U1.32 reach their via through C3.1 and U1.30.
- U1.130 reaches its via through C19.2 and C16.2.
- So a later part's routing contention moves the supply bound with no endpoint moving. L-V1's cap (ruled 05:42Z) turns that silent movement into a refusal by name.
