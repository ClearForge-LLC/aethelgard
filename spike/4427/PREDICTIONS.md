# AET-WO-4427 (1): predictions, committed before any measurement

Written 2026-12-25 18:40–19:20Z, from reading only: the work order, its grounds (`4423` FEEDBACK §A2, §A3, §A3b and §B F48; `4424` FEEDBACK F7, F10, F14, F15 and F17; `docs/handoff.md`'s traps; roadmap §7.1's row), `ci/expect/s03-bound-fill.tsv` and `ci/expect/sentinel-03.json` as committed on main, the code (`route.rs`'s branches and stitching, `route/sense.rs`, `pour.rs`, `tap.rs`), and `4424`'s stage-2 board (`m/p-a7`, sha256 `1a1bad12…`, the provenance of the committed `a3` rows). Nothing has been emitted, filled or extracted for this file. Every number below is a prediction unless it says "read from".

## What the board is today (read, not measured)

- **Sentinel-03 binds U30 and U31.B through U32, tied to the rail by R92** (`4424`). It has one sense branch, the ground branch from U32.1 to U30's ground pad, with one keep-out, `sense U32.1`, on F.Cu.
- **Read from `4424`'s board:** U32 at (72.65, 100.6), C95 at (76.25, 99.8), U30 at (129.04, 39.3), R92 at (116.79, 35.3). The keep-out's polygon spans x 70.65–119.93 and y 45.45–100.15 mm, 41 points, 62.055 mm². The branch is therefore about 100 mm long. `sentinel-03.json`'s window bounds agree: `branch` 765,901 µΩ and `sense` 967,182 µΩ.
- **The cost, read from the committed rows** (`4424`'s method: `base` is the same board with its one keep-out stripped and nothing else):
  - 12 `GND` F.Cu islands, 383.001 mm², none gone;
  - one contact lost, U32.1 on `GND` F.Cu, by design.

  By size: 247.214, 58.357, 32.218, 16.371, 12.733, 5.940, 3.367, 3.252, 2.494, 0.529, 0.263 and 0.263 mm². Every other net and layer is identical between `base` and `a3`.

## What "pays for its code" means (stated before measuring)

Fill area is gated by nothing today (`4424` F15's backlog row). So a win is copper on the plotted board, not a gate turning green. The copper is `GND` F.Cu next to a sense branch, return area beside signals, and KiCad drops it today, so nothing floats. An option **pays** only if all of these hold:
1. it wins back at least half the keep-out's area (≥ 192 mm²);
2. every credit is unchanged by name, and `verify --fab-out` writes the package;
3. R5 holds (U11 F.Cu ≥ 700 mm²);
4. the engine's estimate stays below KiCad's piece on every gated pour;
5. `check drc` passes, and every other board is byte-identical;
6. it costs at most about 600 production lines;
7. Sentinel-03's emit grows by at most about 20%.

Otherwise the recommendation is **none**, with the measured table.

## Step 0: the loss on live main

| # | Quantity | Prediction |
|---|---|---|
| 0.1 | Sentinel-03's emit on live main (after #527, #530, #531, #532) | exits 0, in 60–100 s at load ≤ 15 |
| 0.2 | The board's sha256 against `1a1bad12…` | **moves**: #527 moved `examples/sentinel-03.json`'s bytes (the TXTFC reason), and the board carries the spec's sha in its title block or properties. Its geometry doesn't move (#527, #531 and #532 touch no placement or routing) |
| 0.3 | `check drc` | 0 |
| 0.4 | `check fill --rows`, board as emitted (`a3`) | reproduces the committed `a3` rows exactly, areas included: 147 islands, 1,092.913 mm² |
| 0.5 | The same on the board with the keep-out stripped (`base`, `strip-sense.py`) | reproduces the committed `base` rows exactly: 135 islands, 709.913 mm² |
| 0.6 | The loss, `a3` against `base` | 12 `GND` F.Cu islands, 383.001 mm², 0 gone; one contact (U32.1 `GND` F.Cu); no other net or layer differs |
| 0.7 | `check fill --expect` on the emitted board | passes |
| 0.8 | The method against `4424`'s | the same. Any difference is named |
| 0.9 | KiCad's piece holding each gated pad (`pieces.py`, on the always re-save of `check drc`'s prepared copy) | U10.9 F / B / In1 within ± 5% of `4423`'s 2,229.3 / 2,358.5 / 2,500.3; U11.9 F 1,600–1,800; U13.9 F 1,250–1,320 |
| 0.10 | Engine against KiCad on every gated pour | engine below on all of them, as in A3b. U11 F.Cu engine 1,597 (`4424` F10) |

## The three options

### (a) Stitch each cut-off F.Cu piece to In1's `GND` plane

- **Probe:** `PROBE-4427-A`, kit only, reverted after. It places one `GND` through via per stranded island, at a point I choose from KiCad's never fill on `check drc`'s prepared copy. Each point is inside the island, outside the keep-out, at least the board's clearance from other-net copper on F.Cu and B.Cu, and over In1's `GND` region, not `GND_PWR`'s.
- **What it measures:** the most stitching can win. It is not an engine design.
- **The design it stands for:** the engine finds the stranded pieces from its own raster (the `pour.rs` and `zone_core` style: `GND` F.Cu cells connected to a `GND` pad without the keep-out, but not with it) and drops a via in each. It runs as a pass after routing, on a board with a sense branch only.

| # | Quantity | Prediction |
|---|---|---|
| a.1 | Islands that can take a via | 9 of 12. The three under 0.6 mm² (0.529, 0.263 and 0.263) are too narrow for a via disk at 0.2 mm clearance. Each of the other nine has room |
| a.2 | Won back | 9 islands, 381.0–382.0 mm² (383.001 less 1.055 for the three, less ≤ 1 mm² for the via's own clearance from other copper) |
| a.3 | `check drc` | 0 |
| a.4 | `check fill`'s pad contacts | unchanged; `sense` U32.1 kept |
| a.5 | Other nets' and layers' islands | unchanged on F.Cu. On B.Cu, at most 1 new `GND` island and ≤ 2 mm² from the vias' antipads in another net's way (most likely 0) |
| a.6 | `extract` credits | U30 and U31.B credited, word for word; every window bound as committed. The vias are ≥ clearance from the branch, so F33 doesn't fire |
| a.7 | `verify --fab-out` | exit 0, package written, the same two credits in FAB-NOTES |
| a.8 | U11 F.Cu (engine) | 1,597, unmoved (no F.Cu piece holding a pad changes) |
| a.9 | Engine against KiCad | unchanged, below on every gated pour. Stitched islands join no buck's pad on F.Cu, so neither the engine nor KiCad's piece counts them |
| a.10 | Emit time | probe: +0%. The design's pass: +2–5 s |
| a.11 | `ci/expect/` | `s03-bound-fill.tsv`'s `a3` island rows (12 fewer `GND` F.Cu islands, if all are stitched), its header totals, and the `a3` sha. `sentinel-03.json` doesn't move |
| a.12 | Other boards (hash list) | byte-identical (no other board has a sense branch) |
| a.13 | Outline, drop bounds, U31.B's legs, capacitance ladder | unmoved |
| a.14 | Cost, if built | 250–450 production lines (the raster, the via choice, a refusal for each planted case of §5), plus 200–350 test lines |

### (b) A fill-aware cost for the branch

- **Read from the code:** the branch is laid right after the rest of `GND`, and `GND` is a stitched net, so it routes first. When the branch is laid, the signal nets that later fence the fill aren't laid yet. So the router can't know the final fill when it chooses the branch's path.
- **Probe:** `PROBE-4427-B`, kit only, reverted after. After every net is laid, the engine rasters `GND` F.Cu fill reachability, as `zone_blockers` does for a plane: cells clear of foreign copper and of the keep-out, connected to a `GND` pad. Then it marks the branch's nodes on the rim of each piece stranded by the keep-out as dearer, and re-lays the branch, bounded at a few rounds, as the plane's rip-up is.

| # | Quantity | Prediction |
|---|---|---|
| b.1 | Won back | 40–70% of the area (150–270 mm²), mostly the 247.214 mm² island if the branch can pass on its other side. 4–8 of 12 islands. It doesn't reach 100%: the branch still crosses about 100 mm of board between other nets' tracks |
| b.2 | New islands elsewhere on `GND` F.Cu | 1–4, where the re-laid branch now cuts |
| b.3 | Branch length | longer, by 5–25 mm |
| b.4 | Window bounds | `branch` rises with the length (about 765,901 × (1 + Δ/100)); the window still passes |
| b.5 | `check drc` | 0 |
| b.6 | Credits and `verify --fab-out` | unchanged by name; the U30 credit's figures unchanged (the leg doesn't move) |
| b.7 | U11 F.Cu | unmoved ± 10 mm² (only `GND` copper on F.Cu moves) |
| b.8 | Engine against KiCad | below on every gated pour |
| b.9 | Emit time | +5–30% (an extra raster and up to a few re-lays of a 100 mm branch) |
| b.10 | `ci/expect/` | `s03-bound-fill.tsv`'s `a3` rows, and `sentinel-03.json`'s two `branch` bounds and `bottom_microvolts` |
| b.11 | Other boards | byte-identical (the pass acts only on a branch) |
| b.12 | Outline, drop bounds, U31.B's legs, capacitance ladder | unmoved |
| b.13 | Cost, if built | 300–600 production lines in `route.rs`, plus 200–300 test lines |

### (c) A shorter branch: U32 moved

- **What is different from A2 (2026-12-16):**
  - A2 anchored U32's `VDD` pin to U30.1 for a Kelvin rail tap. Since `4424`, the rail side is the tie R92, drop-bounded and not Kelvin, so U32 no longer has to face U30.1.
  - The one long copper U32's place sets is the ground branch, to U30's ground pad.
  - Two of A2's three failing loop rules are gone: U33 was retired with the plant (R4), and the 2.0 mm "tap" rule was the WIP's own, set from no measurement.
  - The third, C95 within `MONITOR_BYPASS_RULE` of U32.3, still applies.
  - So (c) is A2's placer change, U32's ground pin anchored toward U30's ground pad, and C95 kept by U32.
- **Probe:** `PROBE-4427-C`, kit only, reverted after: A2's WIP (`a2-wip.patch`), adapted to that anchor.
- **Time-box:** 60 minutes to a board that emits. If it can't be made to emit in that, (c) is reported as measured to that point, with the refusal.

| # | Quantity | Prediction |
|---|---|---|
| c.1 | Emit | exits 0 with seed 0 or 1 (A2's needed seed 1) |
| c.2 | Branch length | from about 100 mm to 3–12 mm |
| c.3 | Won back | ≥ 90% of the area (≥ 345 mm²) and ≥ 10 of 12 islands. A few mm of keep-out by U30 strands at most 1–2 small pieces |
| c.4 | Other copper moved | **most of the board's routing**: U32 and C95 leave the U31 area, so placement re-runs and the fill meets different copper elsewhere (as `4424` F15). Total islands on every net move by ± 15 |
| c.5 | `check drc` | 0, or a loop rule refused by name: C95 to U32.3 over 2.0 mm (A2's third rule). I give that 40% |
| c.6 | U11 F.Cu | **at risk**. U11 is at (122.5, 70.15), near U30. Re-placement moved it 1,649 → 713 → 1,597 in `4424`. Predicted 900–1,700; under 700 with 15% odds, which would stop (c) by R5 |
| c.7 | Window bounds | `branch` falls about 10×, to 50,000–120,000 µΩ. `sense`, U32.3 to R92, falls likewise (U32 moves next to R92). `bottom_microvolts` rises |
| c.8 | Credits and `verify --fab-out` | U30 credited, with figures that move with the re-placement (the leg is R92 to U30.1, so ± 20%). U31.B credited, its legs ± 20% |
| c.9 | Engine against KiCad | below on every gated pour |
| c.10 | Outline, drop bounds, capacitance ladder | all move (re-placement); the outline within ± 2 mm per side |
| c.11 | Emit time | ± 15% |
| c.12 | `ci/expect/` | `sentinel-03.json` broadly (outline, drops, windows, credits' figures) and the whole `s03-bound-fill.tsv` `a3` and `base` blocks |
| c.13 | Other boards | byte-identical, if the anchor acts only on a bound monitor's ground pin (A2 measured that) |
| c.14 | Cost, if built | 150–250 production lines (A2's +123/−24, plus the anchor's choice and its refusal), plus 100–200 test lines. Its real cost is the fragility: re-placement moves every pinned value and puts R5 at risk on each later change near U30 (`4423` F27) |

## Across options

- **The ranking I expect, by area won:** (c) > (a) > (b).
- **By risk to pinned values and R5:** (a) < (b) < (c).
- **The recommendation I expect, before measuring:** (a) alone, one stage, unless (c) emits clean with U11 ≥ 700 and wins ≥ 90%, in which case (a) and (c) are compared on cost.

If (a)'s stitches can't be placed under In1's `GND` region for the 247 mm² island, (a) falls under 50% and the expected answer becomes **none**, or (c).
