# AET-WO-4423 stage B, B0: predictions (written 2026-12-18 before any B0 measurement)

The baseline is the A3b planted board, `m/a3b-p-final`: `ci/plant-s03-bound.py` on the adopted specification, emitted by A3b's source. Since `a3408216`, `main` has changed only docs (`git diff a3408216 ce2cef21 -- crates ci examples .github` is empty), so that board is `main`'s.

**Already held there, not predicted:** `extract` and `verify` each give two `monitor_untapped`.
- **U30 → U32. Rail side:** U32.3 on `VDD_3V3_RF` reaches 14 other pads. **Ground side:** U32.1 on `GND` reaches 101 pads and `GND`'s fill on B.Cu, F.Cu and In1.Cu, apart from U30.9, and the same apart from U30.19.
- **U31.B → U33.** The same shape: the rail at U31.14 reaches 14 pads, the ground at U31.7 reaches 101 pads and the fills.

## A5: `tap.rs` reads the keep-outs

The probe: an outer fill joins an item of its net on its layer unless that item's copper lies wholly inside one of that layer's pour keep-outs (`route::sense::areas`, F.Cu and B.Cu), at least the board's clearance from the keep-out's edge. Nothing else changes: planes, F33's near test, and the overlap joins.

1. **The ground sides are credited:** U30's at U30.9 (or U30.19) and U31.B's at U31.7, as the A4b zones-cleared probe found (FEEDBACK A4b).
   - **If either stays refused, the In1.Cu plane is why:** the branch holds a via or a drilled pad, which the keep-outs (outer layers only) do not cover.
2. **Both rail sides stay refused,** each reaching 14 other pads. The rail branch is A4a, parked; keep-outs do not change which pads the piece holds.
   - **So `extract` and `verify` still give two `monitor_untapped`, rail-only.** This differs from the expectation that only U30's rail side stays.
3. **The two findings' messages lose their ground clauses.** Every pinned copy of them (`ci/expect/`, CI's job lines, the tier-1 and tier-2 tests) moves by hand at A5.
4. **`verify --fab-out` still refuses and writes nothing.** Readiness still refuses both monitors' credits: the rail side here, and U31.B's credit with them (A7, now `AET-WO-4424`).
5. **`monitor_tap_tier1`'s refusals still refuse,** and no other board's bytes move (A5 is a reader).

## A8: the supervisor window at U32's pin

6. **It cannot be judged at the pin on this board.** The residual runs through the rail branch U30.1 → U32.3, which does not exist (A4a parked), and the committed Sentinel-03 binds no monitor until A6 (`AET-WO-4424`).
   - **Predicted ruling input:** A8 needs A6, and its residual needs the rail tap. It moves to `AET-WO-4424`, or keeps only the declared check.

## A9: the GH contact rating

7. **The load model cannot state a per-port cap plus a total without a new key.** `VDD_5V`'s 2,000 mA is one load today, and a load has no connector reference.
8. **The judge, with the 2026-12-14 default** (each of J6–J8 ≤ 1,000 mA, summing to 2,000), passes on Sentinel-03, and the board's bytes do not move.
9. **U10's `VDD_5V` drop-limit refusal** (`GroundSplitGateReturn`, A1) is unchanged by A9.

## F42: the zones' 0.5 mm against the rules' 0.2 mm

Measured with `check fill` on the planted board, with each option made in a scratch copy:

10. **(a) The rules honour 0.5 mm for the fill.** The fill equals the default (no-rules) fill:
    - islands 92 / 297.163, 92 / 299.151 and 102 / 430.271;
    - the 16 rules-only touching pads drop out;
    - condition 4's smallest ratio falls to the default fill's 1.38 (U10 F.Cu), still clear of 1.10;
    - the fill stands 0.5005 mm off other-net copper;
    - `fab` plots smaller pours, so Sentinel-01's `fab/` bytes move.
11. **(b) The zones carry the specification's clearance (0.2 mm):**
    - the rules fill is unchanged (133 / 134 / 142, the same contacts);
    - the default fill becomes the rules fill;
    - every zoned board's bytes move (`INV-08`).
12. **(c) Leave it:** nothing moves. The zones' `(clearance 0.5)` stays dead in the plotted copper, and the engine already assumes about 0.2 mm.

## The surface, and size

13. **(i) A hidden `--expect`** is the smaller change, about 20 to 40 lines, and its MCP schema moves in the snapshot. **(ii) A general format** is several hundred lines.
14. **Stage B's size:** A3b ran about 2× its estimate. At 2× STOP's A5 (~200) and A9 (~270), plus the surface (~40) and F42 under (a) or (c) (small), B is under the 2,500-line ceiling unless A8 stays in B.
