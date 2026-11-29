# AET-WO-4416 FEEDBACK: a monitor credited only when it is bound at its part

Builder: the 4416 builder, 2026-11-29. Branch `wo/aet-4416-monitor-binding` from `main` `6be7d1ee`. This file is opened at part (1) and is finished at the work order's close.

- **Part (1):**
  - the predictions are `df00796d`, scored in `spike/4416/RESULTS.md`;
  - the stop is `spike/4416/STOP.md`, which holds the definition, the table and Q1–Q8.
- **The probe:** nothing in the engine has changed. The probe is a scratch test, kept as `spike/4416/probe/tap.rs`.

## Findings

- **F1. A Kelvin tap cannot be judged by `route::connectivity`'s rule.**
  - That rule joins a track only where its end lies inside another item (`route.rs:4862-4881`). That is enough to prove labels equal copper, and too little to prove no current crosses a branch.
  - A load's track crossing the sense trace mid-body is not a join under it, so planted (m) is certified falsely.
  - The tap test joins items wherever their copper overlaps outside the guarded pad.
- **F2. On every board carrying a thermal pad, a ground tap cannot be drawn without a pour keep-out.**
  - `4300k` (ii-a) pours GND on every outer layer no plane fills when `stack.thermal` is non-empty (`stack.rs:503`).
  - The radio module's own pad 19 declares thermal vias, so every board with the module is poured on F.Cu and B.Cu.
  - The keep-out is pours (4415's fence) and the board follow-up's.
- **F3. Readiness runs before every gate in `--fab-out`** (`verify.rs:2516`, `4300k` (c)), so it cannot read the copper where it runs. The lean (R1) reads the tap in `extract` and keeps that order.
- **F4. The supervisor window reads the source-to-U30 drop limit as the drop to U32's pin.** No copper bound reaches U32, and the margin is 1 mV (3,158 against a release of 3,157). For a bound monitor, the figure is the minimum at the bound part's pin, less the tap's residual. For an unbound one it is a claim (STOP Q7).
- **F5. One monitor cannot credit two parts.** Two cuts at two parts' pads conflict. U31.B stays named with U32 bound at U30. Its judged minimum is 1,080 mV, so a drop-bounded credit would serve it (STOP Q6).
- **F6. U30's EN input current is held at 25 °C only** (50 nA, ESP32-C3-WROOM-02 Table 6-3). It enters the window's residual, never the floor.
- **F7. The work order was not on `main` at kickoff.** It is in docs PR #428 (`7b4d204e`), byte-identical to `~/.cache/aet-4416-wo.md` (sha256 `afaa5423…b844`). The kickoff named it "on main".
