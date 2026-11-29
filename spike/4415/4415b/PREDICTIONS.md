# AET-WO-4415b: L-V1 in the router — predictions, committed before any measurement

2026-11-29, to the architect's 13:56Z ruling (stage b). `main` is `294e1071` (stage a merged, specification 33).

## What stage b builds (the design these predictions are about)

- **The covered set:** every pin the supply gate reads for a capped domain, plus its terminals.
  - It comes from one function, shared by the gate (`supply.rs`) and the emit.
  - It is computed only when a cap is declared, at routing time, so `placement()` and every uncapped board never reach it.
- **The per-pad hold:** `near` skips held copper as rippable, `unlay` re-lays it, and `route_ground` starts from the net's laid copper. Gated on a held pad existing.
- **The pre-pass:** via-site assignment over runs of consecutive covered pins, before any net is queued.
  - **Adjacency** comes from the pads' geometry (neighbours along the package edge at its pitch), not from parsing pad numbers.
  - **The objective is P3's:** the smallest worst exit, then the smallest sum. It is not "stop at the first assignment that meets the cap", so P3's lengths and its 72.8 mV are what is reproduced.
  - **Its depth rule (the "deep" second row) and run length** are derived from the via rule and the pitch, or named with their derivation, never left as this board's literals.
  - **Its search has its own counted work bound;** the board's work limit is not lifted.
- **The cap's judge:** after routing, the emit measures each covered pin's exit with the gate's own walk (`supply.rs` `Exits`) on the read-back board, and refuses `FanoutUnmet` by name. In the ladder, such a rung counts as not routed.

## The measurement first (M-b1), on a scratch copy of probe P's prototype at `294e1071`

**B1. The pre-pass's winners are identical in every route call** of Sentinel-03's emit, across all 8 rungs and every pour step it runs.
- **Why:** the pre-pass runs before any net is queued. The rung's parameters price bounded nets, and the pour step prices the copper about the bucks' thermal pads. Neither is near U1's fan-outs or the two terminals.
- **Confidence:** about 70 %. The terminals L2.2 and U11.1 sit near U10 and U11, where the pour step's `EXIT_COST` region could move a path.
- **If B1 holds,** the assignment is computed once and handed to every rung, which reproduces P3 exactly.
- **If B1 fails,** the search is bounded by a count and an enumeration order independent of the board, and a miss is refused by name.

**B2. Sentinel-03's emit makes 8 × k route calls,** for k pour steps run in sequence (k ≤ 5). I don't know k. My point is k = 2, band 1–5.

**B3. The pre-pass costs about 40 / k s of wall time per step** on `dev`. P3 added about 40 s over `main`'s 66 s, and each step's 8 rungs run in parallel.

## The build's acceptance figures

**B4. Sentinel-03 with a 1.5 mm cap declared on `VDD_3V3`** (a fixture, not the board):
- It routes, and every covered pin exits within 1.25 mm: P3's lengths, pin for pin.
- `extract` passes the cap.
- The `VDD_3V3` gate figure (no split) equals P3's: 173.5 mV in the probe's record.

**B5. With a 1.0 mm cap, the emit refuses `FanoutUnmet`,** naming FEEDBACK F4's 10 pins.

**B6. The emit budget, capped, on `dev`** measured the 4414 way: 66 s plus one pre-pass, plus the held copper's cost.
- The point is 80 s, band 70–100 s.
- The acceptance line is about 105 s.

**B7. Uncapped, nothing moves:**
- every committed specification that emits is byte-identical in its emit and its extract, by hash list over all of them, not only `examples/`;
- `route_measured`'s work count is unchanged (the tests at `route.rs` that pin it);
- Sentinel-03's `dev` emit time stays at 66 s ± 3 s, with a fast path when nothing is held.

**B8. Size:** 550–750 lines (code about 330–420, tests about 220–330). That is likely over the "about 600" line. I say it now; the bus note carries it.
