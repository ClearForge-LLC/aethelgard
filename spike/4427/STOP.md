# AET-WO-4427 (1): the stop

Measured 2026-12-25 19:18Z–23:49Z, **parked at the 01:00Z window with the full runs still queued** on live main `01c898f4` (#535), in the image (`capped-run`, swap 0; load 9–20, recorded per run in the kit's logs). The predictions are `1cf76030`, committed before any measurement. Kit: `/scratch/forge/aet-4424-cache/4427/` (scratch disk, not backed up). The probes are kept here as `probes.patch`, reverted from the tree. Nothing under `ci/` or `.github/` was touched.

**`--rows` used throughout:** main's, at `01c898f4`. There `--rows` alone writes no `sense` rows, and it accepts the stripped `base` board. #536 (AET-WO-4425, not yet merged) changes both. The sense-row fix is #536's, and 4427 doesn't build it again.

## The answer

**Status: parked, not yet the stop.** Every screen is measured: emit, `check drc`, both fills, KiCad's pieces, the engine's pours, branch length. The full runs (`extract` and `verify --fab-out`: credits, windows, package) did not get the suite lock before the window. They are queued overnight for (c) then (a), and they need no ruling or push to finish. The stop proper comes once they land.

**Provisional recommendation: (c), U32's ground pin anchored to U30's ground pad, if its full run credits both sense branches and `verify --fab-out` writes the package.** It wins back the most copper against main (449.0 mm²) and cuts the keep-out from 62.1 to 5.8 mm². It needs no new check and no exemption, and it is the cheapest to build. The price is a re-placed board: `ci/expect/` moves broadly, and U10's F.Cu margin narrows to 20 mm². **(a) is second:** 379.5 mm² with the board otherwise byte-identical, but only through a via-judge exemption (§7). **(b) is none.**

## Step 0: the loss on live main

Method: 4424's, unchanged. `check fill --rows` runs on the emitted board (`a3`) and on the same board with its one keep-out stripped by `strip-sense.py` (`base`). Each run uses `check drc`'s prepared copy and KiCad's always and never refills. **One addition:** KiCad's piece holding each gated pad (`pieces.py`) is read from the always re-save. `--rows` doesn't write it, so I kept the copies with a probe (`PROBE-4427-KEEP`).

| # | Predicted | Measured | |
|---|---|---|---|
| 0.1 | emit 60–100 s | 86 s (load 12.5) | held |
| 0.2 | board sha moves | **unmoved**, `1a1bad124c07bcf3`. The board doesn't carry the spec's sha | **missed** |
| 0.3 | drc 0 | 0 | held |
| 0.4 | `a3` rows exact | exact, except the `sense U32.1` row, which `--rows` doesn't write (4424 F7; #536 fixes it) | held |
| 0.5 | `base` rows exact | byte-equal to the committed block | held |
| 0.6 | loss 12 islands, 383.001 mm², 1 contact | 12, 383.001, U32.1 `GND` F.Cu | held |
| 0.7 | `--expect` passes | passes | held |
| 0.8 | same method | same, plus the pieces read named above | held |
| 0.9 | U10.9 F/B/In1 ±5% of 2,229.3/2,358.5/2,500.3; U11.9 F 1,600–1,800; U13.9 F 1,250–1,320 | 2,207.8/2,314.4/2,472.9; 1,706.0; **U13.9 F 1,024.0** | **U13 missed** |
| 0.10 | engine below KiCad, U11 F 1,597 | below on all nine; U11 F 1,597 | held |

**An unpredicted cost (§7, flagged):** the keep-out also splits the F.Cu piece that U13.9 and U30.9 share in `base` (2,105.5 mm²). In `a3`, U13.9's piece is 1,024.0 and U30.9's is 311.7. That is about 770 mm² of F.Cu cut off from those pads beyond the 12 islands, still joined through vias and so not islands. The engine's U13 F.Cu pour (941) stays below KiCad's 1,024.0, so 0.10 holds.

## The table

Two measures of what each option wins back, both kept, because they disagree for (b):
- **own:** the keep-out's loss on that option's board, `a3` against its own stripped `base`;
- **abs:** the islands on that option's `a3` against main's `a3` (147, 1,092.916 mm²). This is the copper the board actually gains.

| Option | Change (probe) | Islands, mm² own: `base` → `a3` | Won back, own / abs | Predicted won | U11 F.Cu engine / KiCad (R5 ≥ 700) | Engine < KiCad, all 9 | drc | Emit (n = 1), rung | Branch | `ci/expect/` moves | Cost if built (production + tests) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| main | none | 135 / 709.915 → 147 / 1,092.916 (loss 12, 383.001) | – | – | 1,597 / 1,706.0 | yes (tightest U13 F: 941 < 1,024.0) | 0 | 86 s, 3 | 100.0 mm | – | – |
| **(a)** stitch | 8 `GND` through vias, one in each stranded piece that fits one, written in `pcb.rs`; judge exemption | 135 / 709.915 → 139 / 713.464 (loss 4, 3.549) | 8 islands, 379.452 / 379.452 | 9 islands, 381–382 (**missed**: 8 fit; the 2.494 mm² piece has no room) | 1,597 / 1,706.0 (unmoved) | yes; U13.9 F still 1,024.0, **the split isn't recovered** | 0; board = main + 8 vias, nothing else moves | 45 s (unexplained, see notes), 3 | 100.0 | `s03-bound-fill.tsv` `a3` block (8 rows, totals, sha); `sentinel-03.json`: full run pending | 350–600 + 250–350 (raised from 250–450: an engine island finder after the last rung, grid placement, a judge that models the F.Cu fill join) |
| **(c)** move U32 | `bind_monitors`: U32.1 anchored to U30.9; A2's `pcb.rs` chain hunks | 139 / 642.106 → 140 / 643.945 (loss 1, 1.839) | own 381.2 of 383.0; abs 7 islands, 448.971 | ≥ 10 islands, ≥ 345 | 1,732 / 1,824.7 | yes; U10 F 1,520 (need 1,500; main 1,549), U13 F 1,179 < 1,286.5 | 0 | 31 s, **2** | **4.12 mm** (pred. 3–12); keep-out 62.055 → 5.797 mm², 41 → 15 points | both fill blocks; `sentinel-03.json` broadly (outline, windows, credits' figures: full run pending) | 150–250 + 100–200 (probe: `schematic_power.rs` +49, A2's `pcb.rs` +123/−24) |
| (b) round 2 | branch-only cost 2,000 on F.Cu nodes in 27 grown island boxes | 152 / 761.697 → 160 / 897.986 (loss 8, 136.289) | own 246.7; **abs 194.9** (+13 islands) | 150–270 own | 1,677 / 1,820.1 | yes | 0 | 67 s, 3 | 124.5 (+24.5; pred. +5–25) | both fill blocks; `sentinel-03.json` `branch` bounds | 300–600 + 200–300 |
| (b) round 3 | 33 boxes | 156 / 856.809 → 164 / 882.613 (loss 8, 25.804) | own 357.2; **abs 210.3** (+17 islands) | – | 1,429 / 1,533.5 | yes | 0 | 109 s (+27%), **6** | 115.6 | as round 2 | as round 2 |

The predictions this departs from, besides those marked above:
- (c)'s outline moved 2.65 mm on the left side (x0 42.55 → 45.2), against c.10's ±2 mm per side.
- c.1 held at seed 0.
- c.5 held: no loop rule refused.
- (b)'s rounds make its own stripped `base` worse (709.9 → 761.7 → 856.8 mm²). The own measure overstates it by about 50–150 mm².
- (b) round 3's U11 drop of 248 mm² is outside b.7's ±10.

## Method notes and departures (named, as 0.8 asks)

- **(a)'s oracle is KiCad.** The via points were chosen from KiCad's never fill of main's `a3` and `base` copies (`stitch-points.py`: `ZONE::IsIsland`, then the first point on the router's 0.125 mm grid where a via fits at clearance, inside In1's `GND`, off `GND_PWR`, clear of courtyards). A built (a) would have to find the pieces from the engine's own raster. That is not measured here.
- **(a) needs a judge exemption (§7, flagged).** route.rs `check()` refuses a via that isn't joined on two of the layers it crosses. It doesn't model outer fill, so a stitch in an F.Cu island counts as joined on one layer only. The probe exempted the listed stitches at `met == 1`. A built (a) must teach the judge the F.Cu fill join, proven from the raster. Otherwise it is a relaxed check, and §7 stops it. Not yet measured: which layer the judge counted for each of the 8 stitches (`met == 1`). The In1 split puts seven of them at x < 93.7 (all but 109.625), inside `GND_PWR`'s In1 region by the router's model. So the layer it joined on is likely B.Cu, not In1, and the "stitch to In1" premise is unproven by the judge. KiCad counts every stitch joined (drc 0, islands gone).
- **(a)'s probe writes the vias in the board writer** (`pcb.rs`), after the ladder. Injected in the router instead, they landed on every rung and rerouted the board (503 vias, 5,880 lines moved, kept in the kit as `s-a2`). Emit's report, the pours and the ladder are computed before the writer, so its engine pours are main's. `extract`'s read of the board is the check.
- **(b)'s oracle is its own output.** The dear rectangles are the stranded islands' boxes grown by 0.6 mm, taken from round 1's fill (main's islands), then added to from rounds 2 and 3 (`dear-rects.py`, 12 → 27 → 33 boxes). Each round reroutes and moves the islands, so this is a search with KiCad in the loop, not a cost the engine has.
- **(c) is the A2 WIP's `pcb.rs` hunks, plus a new `bind_monitors`** (`schematic_power.rs`) that anchors a bound monitor's ground pin to its tap part's ground pad (U32.1 to U30.9). It emitted at the first try, at seed 0.
- **Emit times are n = 1, and some are unexplained.** The stitched board (`aw`), routed exactly as main, emitted in 45 s against main's 86 s at load 13–16. The probe sets nothing for the router there, so the difference is the box, not the option. Read emit times as provisional (±50% on this box today).

## The full runs: queued, not yet run

- **Queued as** `fulls2.sh` (kit), under `~/.cache/aet-architect/full-suite.lock` with `flock -o`: (c) then (a). Each runs `extract` and `verify --fab-out` side by side in one container, at 24 GiB with swap 0. Results land in the kit as `s-c1/x.json`, `fab.json` and `package/`, and the same for `s-aw/`.
- **The lock** was held 19:43–23:08Z. My first batch then failed at once: an unquoted heredoc expanded the image path to empty, so it ran nothing, on the host or in the image.
- **To judge on landing:**
  - `ci/s03-expect.py` on each `x.json`: windows, credits by name, and fab;
  - the engine pours from `extract` against `pieces.tsv`. For (a), U13 F inverts if `extract` credits the stitched islands to U13.9's piece;
  - (a)'s FAB-NOTES credits.
- **Not run:**
  - the other-board hash list for the recommended option;
  - the inertness re-check of the current probe binary (`b92c36a5`, no env, expect board `1a1bad12`; last checked on `ebb913d1`);
  - repeat emit timings;
  - the per-stitch judged layer above.

## Recommendation

Provisional, as in the answer: **(c)**, if its full run holds, against "pays for its code":
1. ≥ 192 mm²: 449.0, held.
2. Credits and package: pending.
3. R5: 1,732, held.
4. Engine below KiCad: held.
5. drc 0: held. Other boards: not yet measured.
6. Lines: 150–250 estimated, held.
7. Emit: faster, held.

If (c)'s credits move by name or the package isn't written, the recommendation falls to (a). (a) is conditional on a ruling that teaching the judge the F.Cu fill join is a model extension, not a relaxed check. Failing both, **none**. (b) fails on its own oracle and its drift: rung 6 and U11 −248 by round 3. It is dropped.

**Not recovered by any option except (c):** U13.9's F.Cu piece. (c) restores it to 1,286.5 mm².

## Staging (at most two stages)

1. **Stage 1, `fill.rs` plus the anchor:**
   - the `base` writer (below), building on #536's sense rows;
   - (c)'s `bind_monitors` with a refusal when a bound monitor has no ground pad to face, plus A2's chain anchoring in `pcb.rs`;
   - the re-pinned `ci/expect/sentinel-03.json` and `s03-bound-fill.tsv`.

   About 250–400 production lines and 150–250 test lines, under 2,500. **This needs a ruling on the fence:** `ci/expect/` is under `ci/`, which AET-WO-4426 (aet5100) owns.
2. **Stage 2, only if (c) is refused:** (a) as an engine pass with the judge extension, after a ruling on the §7 item. Otherwise there is no stage 2.

## The `base` writer (#536 fact 2: 4427 owns restoring it)

#536 makes `--rows` read the board as `extract` does, so a keep-out-stripped board is refused, and `ci/expect/s03-bound-fill.tsv`'s `base` block has no writer. Proposed:

- **What it reads:** the board **as emitted**, keep-outs intact. `check fill --rows FILE --base-rows FILE2` (or one `--rows` writing both blocks) reads it as `extract` does. That read already refuses a board whose keep-outs aren't the ones its sense branches derive. `check fill` then strips, from its own `check drc` prepared copy only, exactly the keep-outs those derived branches name (`sense <pin>`), and refills that copy too.
- **What it never credits:** the stripped copy's rows carry no `sense` row and no pad contact it gains from the strip. They are islands and areas only, labelled `base`. It is the reference the keep-out is judged against, never a board the tool says it built. The stripped copy is never written back to the user's directory, and no package is made from it.
- **How a stripped board can't reach the `a3` block:** the user never hands in the stripped board. Handed one, the read refuses it, as #536's tier-1 test holds today, and nothing is written. The `a3` block is written only from the unstripped read. The `base` block is written only from the tool's own strip of that same read, so both blocks come from one input with one sha.
- **What it retires:** `spike/4424/s2/strip-sense.py` as the block's writer. The header line naming it changes to the flag.
- **Cost:** about 60–120 production lines in `fill.rs` (the strip is a filter over zones that `fill::zones` already parses), plus one tier-1 case (a planted stripped board refused under both flags) and the header lines. It touches `fill.rs`, so by the WO it goes in the first stage that touches `fill.rs`.
