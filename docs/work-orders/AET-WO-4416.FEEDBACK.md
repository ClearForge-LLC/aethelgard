# AET-WO-4416 FEEDBACK: a monitor credited only when it is bound at its part

Builder: the 4416 builder, 2026-11-29. Branch `wo/aet-4416-monitor-binding` from `main` `6be7d1ee`. This file is opened at part (1) and is finished at the work order's close.

- **Part (1):**
  - the predictions are `df00796d`, scored in `spike/4416/RESULTS.md`;
  - the stop is `spike/4416/STOP.md`, which holds the definition, the table and Q1–Q8.
- **The probe:** a scratch test, kept as `spike/4416/probe/tap.rs`.
- **The ruling (2026-11-29T08:02Z):** Q1 (B), Q2 R1, Q3 (in `aethelgard-eda`, no `route.rs` edit), Q4 V1 with leave for the examples' version lines, Q5 to the board follow-up, Q6–Q8 as rows. The F1 scan came first.
- **The F1 scan:** clean (`spike/4416/F1-SCAN.md`, `3ada77f9`), posted on the bus.
- **Part (2):** built to the ruling (`f4868122`, `edf2cf40`).
- **The 12:52Z ruling:** built (`67c36202`):
  - the credit states its condition;
  - a broken tap fails `verify --fab-out` end to end.
- **The 13:56Z ruling:** `main` merged at `294e1071` (4415a takes 33), and this work order re-bumped to 34.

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

## Part (2): what was built

### The field

- **`monitor_bound`** (Q1 (B)) sits beside each `monitor` a part names:
  - `radio_modules[].enable.monitor_bound`;
  - `power.{crossings,uart_crossings}[].controls[].monitor_bound`.

  It is optional, absent and `false` alike, and `false` is not written back.
- **Specification 33 → 34** (Q4 V1; 4415a merged first and took 33, ruled 13:56Z): one `versions::CHANGES` row, and the IR README's version-34 sentence, its heading, rule 1, the example line and the `radio_modules` paragraph.
- **`validate` refuses three things by name** (`RailMonitorInvalid`):
  - a binding with no `monitor`, on an enable or on any control;
  - two parts binding one monitor (one monitor is tapped at one part's pads);
  - a binding on a board not drawn. That one closes the only excuse `extract` has, `not_applicable`.

### The tap (`aethelgard_eda::tap`, Q3)

- **It is written on `route`'s public types**, with no `route.rs` edit and no new dependency.
- **The test, per side** (`spike/4416/STOP.md` §2.2, sharpened by A5):
  - the rail side: the cut is at the part's supply pin by its row's number, which must be on the monitor's rail and be the part's only pad there;
  - the ground side: the cut is at one of the part's row ground pins on the net of the monitor's ground pin.
  - The piece holding the monitor's pin may hold no pad but the monitor's and its bypass's, no plane and no zone, and must reach the pad.
- **Joins are by copper overlap outside the pad's sure copper** (F1), never by endpoints. Planes join vias and drilled pads, and an outer zone floods every item of its net on its layer.
- **It is an outer approximation in exact integers,** so it can refuse a true tap and never pass a false one (ADVERSARIAL A7).

### The credit (Q2 R1)

- **`extract`** judges every declared binding and refuses an untapped one by name: `monitor_untapped`, with each side's net, the pad it is tapped at or why not, and its verdict.
  - Its `taps` and its `extract.taps` row appear only where a part binds, so no existing report moves.
  - This is a departure from `1609`'s every-part row, named here.
- **`supervisor::judged`** credits a bound part at its own pins by the monitor's falling minimum, as the monitor itself is credited (ruled 12:52Z).
  - The credit is `Judgement::Conditional(monitor_tap_judged:<device>)`, never `Pass`, and a lower threshold is a `Floor`.
  - `supervisor::check` states the condition: the sense and ground pins, conditional on `extract`'s tap judgement. A package rests on it and acknowledges it, so nothing reads as credited from the declaration alone.
  - **Readiness** credits it before the gates, and `--fab-out` writes a package only when every gate, `extract` among them, passed on the same hashes.
  - **The radio line** names the binding as the tap's.
- **End to end** (ruled 12:52Z), `ci/plant-s03-bound.py`:
  - the plant binds U30 to U32, and drives U31's OE with, and binds it to, a second monitor U33;
  - readiness credits both on their conditions, and `verify --fab-out` reaches the gates;
  - `extract` refuses both taps (`monitor_untapped`) beside its two drop limits, every other gate passes, and nothing is written.
  - Measured in the image on Furnace: 18 min 19 s (`spike/4416/out/e2e-s03-bound-local.txt`).
  - In CI it is its own required job, `bench-package-s03-bound` (accepted 13:56Z).
- **Sentinel-03 binds nothing,** so it is refused by readiness for U30 and U31.B as before.
  - **Declared bound at U30,** its own copper is refused by `extract` on both sides.
    - **Rail:** U32.3's piece holds 12 other pads, L3.2 and U31.14 among them.
    - **Ground:** U32.1 is on its own via and the In1 plane.
  - **Readiness** then names only U31.B.

## Deviations, named

- **A5, found by the adversarial pass and fixed before any push.** The first build cut the ground side at any of the part's pads on the ground net. U31's pins 3 and 4 are inputs it ties to ground, and a tap there was certified.
  - `Binding` now carries the part's row supply pin and ground pins, and the cut is taken only there. Planted (r) is refused.
  - On a radio module these are `supply.number` and `ground_pins`; on a translator side, `VCCA`/`VCCB` and `GND`.
- **The `extract.taps` row is conditional** (above).
- **A part with a second pad on its rail is refused,** even when that pad is only an input strapped there. That is conservative: it refuses, never credits.

## Gates and proof

- **Tier 1** on Furnace at specification 34 (the workspace, 6 threads): 3,412 passed, 2 failed.
  - `cli_backlog_tier1::a_verify_that_stops_early_leaves_no_lane_gate_and_no_late_file` saw a reaper still alive 0.7 ms after `verify` exited, under a load of 9. It passed 3 of 3 alone, and nothing here touches its path: an observed flake, not this work order's.
  - `bench_board_tier1`'s committed-package check fails by design until the Sentinel-01-bench write. **Its FAB-NOTES.md and MANIFEST.json carry the specification sha, so it needs your write dispatch**, as in 4413.
- **After the reduction:** `monitor_tap_tier1` 18 of 18; fmt and clippy clean.
- **Mutants:**
  - 25 of 25 killed (`spike/4416/mutants/p2.out`), then 6 of 6 for A5's guards (`p2b.out`);
  - 14 of 14 tap mutants re-run on the reduced code (`p2c.out`).
  - 2 of 2 for the conditional credit and its stated condition (`p2d.out`, ruled 12:52Z).
  - p2's T9 and T11 mutated code A5 replaced; G3 and G4 are their successors.
  - Each planted case and each branch has its mutant.
- **INV-08 at specification 34** (`spike/4416/out/inv08-p34-compare.txt`), all 44 committed specifications, main `294e1071`'s binary on its own files against this branch's:
  - every exit code is equal;
  - every emitted schematic, BOM and board is byte-identical (81 files), Sentinel-03's included;
  - each emit's and solve's report differs by a sha256 or the `--out` path alone (58);
  - each older-version fixture's refusal differs by the version 34 row alone (22).
  - The same comparison at 33, against `6be7d1ee`, is `inv08-p2-compare.txt`.
- **The moved files, each listed** against `294e1071` (`spike/4416/out/moved-files.txt`, 110):
  - 9 engine files, 3 CI files and 2 READMEs;
  - 17 tests: 7 for the binding, and 10 version pins. `order_2203`'s and `solve_cli`'s digests are each shown sha-only (`spike/4416/order/out_34.txt`).
  - 40 specifications by their `schema_version` line alone (`examples/` by leave);
  - 39 generated files by their specification sha line alone (`boards/*`, the hwdef fixtures, the svd-hal UI boards).
- **`ORDERED.sha256`** binds files that carry no specification sha; it is to be read after your dispatch.
- **CI cost: `bench-package-s03-bound`,** a new parallel job.
  - One full Sentinel-03 `verify --fab-out` on a GitHub runner, about 40 min: the plain one takes 37.7 min in `bench-package-s03`.
  - That is runner minutes, not wall time. It is required by `tools`.
- **CI cost: `supply_tier1`** gains one `extract` of Sentinel-03 on its shared board.
  - The binary took 1,182 s on Furnace; its block weight (`ci/colocate.tsv`) is an estimate of 1,350 s.
  - The first CI run measures it, and a refit is yours.

## Adversarial and reduction

- **The full adversarial pass** is `spike/4416/ADVERSARIAL.md`:
  - the WO's four attacks held (A1–A4);
  - A5 found and fixed;
  - A6–A10 named.
- **Reduction pass (diff), by a fresh subagent:** −20 lines net · 3 duplicates removed (`Rect::contains` for a local helper, one pad lookup, one `Side` constructor) · 1 dead path removed (the `What` enum's never-matched variants) · 1 duplicate rule merged (a pad's layer) · 0 protected kept · 1 finding below.
  - Earlier, in the build, a redundant thermal-array join was also removed: the overlap test already joins an array via to its pad.
  - **The finding:** `check_rail_monitors`' two "`monitor_bound` with no `monitor`" loops could be one iterator (about 10 lines). It was declined, because it would change which refusal comes first when `power` is absent. It is left for the gate pass.

## Rows (ruled, for the roadmap)

- **Q5 / F2 (the board follow-up, inside 4415's fence):**
  - a pour keep-out around the monitor, its bypass and the ground tap on every outer layer the `4300k` pours fill;
  - the router's two tap branches;
  - U32 placed for routability. Anchoring a second IC in the radio group is untested.
- **Q6 (the board follow-up):** U31.B's drop-bounded credit. Its minimum is 1,080 mV, and `extract` would bound the drop to U31.14.
- **Q7 (the board follow-up):** the supervisor window reads the source-to-U30 limit at an unbound monitor's pin (F4). For a bound monitor, the tap's residual lowers V(M) under the minimum at the part's pin; U30's EN current over temperature is held nowhere (F6).
- **Q8:** the credited case is synthetic only; the board follow-up re-proves it on Sentinel-03.
