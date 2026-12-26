# AET-WO-4427 (1): the stop

Measured 2026-12-25 19:18Z – 2026-12-26 07:05Z (parked 23:49–03:03Z for the window and the lock) on live main `01c898f4` (#535), in the image (`capped-run`, swap 0; load 9–20, recorded per run in the kit's logs). The predictions are `1cf76030`, committed before any measurement. Kit: `/scratch/forge/aet-4424-cache/4427/` (scratch disk, not backed up). The probes are kept here as `probes.patch`, reverted from the tree. Nothing under `ci/` or `.github/` was touched.

**Main has moved since** (`01c898f4` → `4303649d`: #536, #537, #538, #539, #541). None of them touches `crates/aethelgard-eda` or `examples/`. Under `crates/aethelgard-cli`, #536 changed `fill.rs` and `main.rs` (`--rows` and the refusals), which isn't the emit path. So every number here stands on the older base, except `--rows`, below.

**`--rows` used throughout:** main's, at `01c898f4`. There `--rows` alone writes no `sense` rows, and it accepts the stripped `base` board. #536 (AET-WO-4425, not yet merged) changes both. The sense-row fix is #536's, and 4427 doesn't build it again.

## The answer

**Status: the stop.** Everything is measured on live main `01c898f4`: the screens, `extract` and `verify --fab-out` for (c) and (a), the other-board hash list with (c) set, the probe's inertness with no env, and each stitch's judged layer.

**Recommendation: (c), U32's ground pin anchored to U30's ground pad.** Every part of "pays for its code" holds. It wins back the most copper against main (449.0 mm²) and cuts the keep-out from 62.1 to 5.8 mm². It needs no new check and no exemption, and it is the cheapest to build. Both credits are kept by name, the package is written, and every other board is byte-identical. The price is a re-placed board: `ci/expect/sentinel-03.json` and both fill blocks move broadly, and U10's F.Cu margin narrows from 49 to 20 mm². **(a) is second:** 379.5 mm² with the board otherwise byte-identical, but only through a via-judge exemption (§7). **(b) is none.**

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

| Option | Change (probe) | Islands, mm² own: `base` → `a3` | Won back, own / abs | Predicted won | U11 F.Cu engine / KiCad (R5 ≥ 700) | Engine < KiCad, all 9 | drc | Emit, rung | Branch | Credits (`extract`, FAB-NOTES) and package (`verify --fab-out`) | `ci/expect/` moves | Cost if built (production + tests) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| main | none | 135 / 709.915 → 147 / 1,092.916 (loss 12, 383.001) | – | – | 1,597 / 1,706.0 | yes (tightest U13 F: 941 < 1,024.0) | 0 | 86 s, 3 | 100.0 mm | as committed (4424) | – | – |
| **(a)** stitch | 8 `GND` through vias, one in each stranded piece that fits one, written in `pcb.rs`; judge exemption | 135 / 709.915 → 139 / 713.464 (loss 4, 3.549) | 8 islands, 379.452 / 379.452 | 9 islands, 381–382 (**missed**: 8 fit; the 2.494 mm² piece has no room) | 1,597 / 1,706.0 (unmoved) | yes; U13.9 F still 1,024.0, **the split isn't recovered** | 0; board = main + 8 vias, nothing else moves | 45 s (**a.10 missed**: unexplained, see notes), 3 | 100.0 | both by name; U31.B's figures moved (**a.6 missed**); package written, all gates pass | `s03-bound-fill.tsv` `a3` block (8 rows, totals, sha); `sentinel-03.json`: `tap`, `ground`, `bottom` and U31.B's credit, by 7–34 µΩ/µV | 350–600 + 250–350 (raised from 250–450: an engine island finder after the last rung, grid placement, a judge that models the F.Cu fill join) |
| **(c)** move U32 | `bind_monitors`: U32.1 anchored to U30.9; A2's `pcb.rs` chain hunks | 139 / 642.106 → 140 / 643.945 (loss 1, 1.839) | own 381.2 of 383.0; abs 7 islands, 448.971 | ≥ 10 islands, ≥ 345 | 1,732 / 1,824.7 | yes; U10 F 1,520 (need 1,500; main 1,549), U13 F 1,179 < 1,286.5 | 0 | 31 s; 29 s repeated (**c.11 missed**: −65%, predicted ±15%), **2** | **4.12 mm** (pred. 3–12); keep-out 62.055 → 5.797 mm², 41 → 15 points | both by name, figures moved (c.8 held); package written, all gates pass | both fill blocks; `sentinel-03.json` broadly: every window bound, both credits' figures | 150–250 + 100–200 (probe: `schematic_power.rs` +49, A2's `pcb.rs` +123/−24) |
| (b) round 2 | branch-only cost 2,000 on F.Cu nodes in 27 grown island boxes (round 1, 12 boxes: own 724.390 → 968.313, abs 124.6 won; kit `s-b1`) | 152 / 761.697 → 160 / 897.986 (loss 8, 136.289) | own 246.7; **abs 194.9** (+13 islands) | 150–270 own | 1,677 / 1,820.1 | yes | 0 | 67 s (**b.9 missed**: −22%, predicted +5–30%), 3 | 124.5 (+24.5; pred. +5–25) | **not run** | both fill blocks; `sentinel-03.json` `branch` bounds | 300–600 + 200–300 |
| (b) round 3 | 35 boxes | 156 / 856.809 → 164 / 882.613 (loss 8, 25.804) | own 357.2; **abs 210.3** (+17 islands) | – | 1,429 / 1,533.5 | yes | 0 | 109 s (+27%), **6** | 115.6 | **not run** | as round 2 | as round 2 |

The predictions this departs from, besides those marked above:
- (c)'s outline moved 2.65 mm on the left side (x0 42.55 → 45.2), against c.10's ±2 mm per side.
- c.1 held at seed 0.
- c.5 held: no loop rule refused.
- (b)'s rounds make its own stripped `base` worse (709.9 → 761.7 → 856.8 mm²). The own measure overstates it by about 50–150 mm².
- (b) round 3's U11 drop of 248 mm² is outside b.7's ±10. Round 2's +80 is outside it too.
- **c.7 missed:** `branch` fell 40× (765,901 → 19,298 µΩ), against a predicted ~10× to 50,000–120,000. `sense` fell 3.1× (967,182 → 308,127), not ~10×. `bottom_microvolts` rose 6,812 µV, as predicted in direction.
- **a.6 missed:** the 8 vias raise `tap` by 7 µΩ and U31.B's ground leg by 7 µΩ (34 µV), so the windows and U31.B's credit text move. I predicted them unmoved.
- **a.10 missed:** emit took 45 s against +0% of 86 s. **c.11 missed:** 31 s and 29 s against ±15%. **b.9 missed:** round 2 took 67 s (−22%), against +5–30%.
- Each miss is a §7 "measured value the predictions did not state". All of them favour the options, except (b)'s U11 and (a)'s small rise.

## Method notes and departures (named, as 0.8 asks)

- **(a)'s oracle is KiCad.** The via points were chosen from KiCad's never fill of main's `a3` and `base` copies (`stitch-points.py`: `ZONE::IsIsland`, then the first point on the router's 0.125 mm grid where a via fits at clearance, inside In1's `GND`, off `GND_PWR`, clear of courtyards). A built (a) would have to find the pieces from the engine's own raster. That is not measured here.
- **(a) needs a judge exemption (§7, flagged).** route.rs `check()` refuses a via that isn't joined on two of the layers it crosses. It doesn't model outer fill, so a stitch in an F.Cu island counts as joined on one layer only. The probe exempted the listed stitches at `met == 1`. A built (a) must teach the judge the F.Cu fill join, proven from the raster. Otherwise it is a relaxed check, and §7 stops it. **Measured** (`probes-layers.patch`, an instrumented re-emit reproducing board `fe88a6a0`): all 8 stitches are joined on **the In1 plane** and nothing else (`[F track, B, plane] = [false, false, true]`). The "stitch to In1" premise holds by the judge. The missing second layer is the F.Cu island the via sits in, which the judge doesn't model. KiCad counts every stitch joined (drc 0, islands gone).
- **(a)'s probe writes the vias in the board writer** (`pcb.rs`), after the ladder. Injected in the router instead, they landed on every rung and rerouted the board (503 vias, 5,880 lines moved, kept in the kit as `s-a2`). Emit's report, the pours and the ladder are computed before the writer, so its engine pours are main's. `extract`'s read of the board is the check.
- **(b)'s oracle is its own output.** The dear rectangles are the stranded islands' boxes grown by 0.6 mm, taken from round 1's fill (main's islands), then added to from rounds 2 and 3 (`dear-rects.py`, 12 → 27 → 35 boxes). Each round reroutes and moves the islands, so this is a search with KiCad in the loop, not a cost the engine has.
- **(c) is the A2 WIP's `pcb.rs` hunks, plus a new `bind_monitors`** (`schematic_power.rs`) that anchors a bound monitor's ground pin to its tap part's ground pad (U32.1 to U30.9). It emitted at the first try, at seed 0.
- **Emit times are n = 1, and some are unexplained.** The stitched board (`aw`), routed exactly as main, emitted in 45 s against main's 86 s at load 13–16. The probe sets nothing for the router there, and main's 86 s reproduced at similar load, so **aw's 45 s is unexplained**. Read single emit times as provisional. The hash run repeated Sentinel-03's emit on one load (11–12): 86 s with no env, 29 s with (c) set. That reproduces main's 86 and (c)'s 31.

## The full runs

**`extract`** ran 2026-12-26 03:03–03:55Z, under the suite lock, in the image, on probe build `b92c36a5`: (c) took 1,188 s and (a) 1,294 s, at load 7–14. Both exit 0 with verdict pass and no findings. Each is judged by `ci/s03-expect.py … windows` and leaf by leaf (`kit/wdiff.py`).

| | (a) stitch (`s-aw`) | (c) move U32 (`s-c1`) |
|---|---|---|
| U30 credited, by name | yes, **word for word** as committed | yes, figures moved: leg drop 2.533 → 2.159 mV |
| U31.B credited, by name | yes, **figures moved**: ground leg 129.568 → 129.602 mV, total 236.666 → 236.700 mV | yes, figures moved: tie 63.2 → 64.3 mm, leg 107.098 → 86.389 mV, ground leg 129.332 mV, total 215.721 mV |
| Windows against `ci/expect/sentinel-03.json` | **differ by 7–34 µΩ / µV**: `tap` 27,199 → 27,206 µΩ, `ground` 44,073 → 44,081 µV, `bottom` 3,205,325 → 3,205,317 µV, U31.B ground leg 26,367 → 26,374 µΩ. `branch`, `sense`, `rail` and U30's leg are unmoved | **differ broadly**: `branch` 765,901 → 19,298 µΩ (40× less), `sense` 967,182 → 308,127, `rail` 104,554 → 93,279, `bottom` 3,205,325 → 3,212,137 µV (+6.8 mV) |
| `s03-expect.py windows` | exit 1 (the exact comparison) | exit 1 (the exact comparison) |
| Engine pours (`extract`'s `thermal`) | U10/U11/U13 F 1,549 / 1,597 / 941, as emit: below KiCad's 2,207.8 / 1,706.0 / 1,024.0 | 1,520 / 1,732 / 1,179, as emit: below KiCad's 2,224.3 / 1,824.7 / 1,286.5 |

- **(a) misses a.6.** I predicted the windows as committed and both credits word for word. Instead the stitch vias raise the ground bounds by a few µΩ. A bound that rises when copper is added is unexpected; my reading is that `extract`'s ground graph takes the new vias into a path it bounds. Not investigated: it is a §7 "value the predictions did not state", flagged.
- **`extract` doesn't credit the stitched islands to any pad's pour,** so (a)'s U13 F stays at 941, below KiCad. The inversion I feared didn't happen.

**`check fill --expect`** (the screens' `expect.json`) fails for both, as it must, only on islands. For (a): `GND` F.Cu 118 → 110. For (c): `GND` F.Cu 118 → 112 and `GND_PWR` B.Cu 6 → 5. The derived sense is still `U32.1 F.Cu` in both.

**`verify --fab-out`** failed for both at its first gate, `simulate`: `aethelgard-bridge is not beside this executable`. I had copied the probe binary into the kit without the bridge. That is my setup error, and no board was judged by it. It is rerun on the probe build in `target/img/debug`, which has the bridge beside it (`kit/verify2.sh`), under the suite lock.

**The rerun** ran 06:03–06:32Z, (c) and (a) side by side, at load 11–15:
- (c): exit 0 in 1,711 s. Verdict pass, every gate passes, and the package is written (`s-c1/package/`).
- (a): exit 0 in 1,728 s. The same, `s-aw/package/`.
- **FAB-NOTES carries both credits by name in both packages,** with the same figures as each one's `extract`.
- `s03-expect.py … fab` exits 1 for both, only on the exact credit strings. Those are the figures above, so the expectation file must be re-pinned, which is under `ci/`.

**The hash list** (`kit/hash2.sh`, 06:55–06:57Z): all 7 examples were emitted and `check drc`'d by `b92c36a5`, twice: with no env, and with `AET_PROBE_ANCHOR=1`.
- **Inert:** with no env, Sentinel-03's board is `1a1bad12…`, main's.
- **(c)'s reach:** of 15 output files, only `sentinel-03/sentinel-03.kicad_pcb` moves. Its schematic, BOM and every other example are byte-identical.
- The two refusals, `invalid-zero-domain` and `sentinel-02-bench-hse8` (emit 2), are the same in both runs.
- **Not measured for (a):** a built (a) isn't env-gated. Its reach depends on the rule for which islands it stitches, and no other example has a sense keep-out.

## Recommendation

**(c)**, against "pays for its code" as stated before measuring:
1. ≥ 192 mm²: 449.0, held.
2. Credits: both by name in `extract` and FAB-NOTES (their figures move with the re-placement, as c.8 predicted). Package: written, every gate passes, both credits in FAB-NOTES.
3. R5: 1,732, held.
4. Engine below KiCad: held.
5. drc 0: held. Other boards byte-identical: held (the hash list).
6. Lines: 150–250 estimated, held.
7. Emit: faster, held.

(a) is the fallback if (c) is refused, for example over the broad re-pin. (a) is conditional on a ruling that teaching the judge the F.Cu fill join is a model extension, not a relaxed check. Failing both, **none**. **(b) is dropped, but not on the committed bar alone.** On the absolute measure, round 2 wins 194.9 mm² and round 3 wins 210.3, both over the ≥ 192 bar. Round 2 also passes drc, R5 (1,677), the engine-below-KiCad check and emit time. (b) never had `extract` or `verify --fab-out`, which the work order asks for each option, so its credits are unmeasured. The reasons:
- its oracle is KiCad in the loop (three rounds of its own fill), not a cost the engine has. The 300–600-line design is unmeasured;
- round 3 drifts to rung 6 with emit +27% and U11 −248 mm²;
- it makes its own stripped board worse;
- (c) dominates it on every measured column.

**Not recovered by any option except (c):** U13.9's F.Cu piece. (c) restores it to 1,286.5 mm².

## Staging (at most two stages)

1. **Stage 1: the `base` writer, in `fill.rs`, once #536 is on main.**
   - What: the writer below, one tier-1 refusal case, and the TSV's header lines. The current board doesn't move, so it rewrites the `base` block byte for byte. That is its acceptance test.
   - Size: about 60–120 production lines and 80–150 test lines.
   - It goes first because stage 2 re-pins the `base` block, and today nothing but a spike script can write it.
2. **Stage 2: (c).**
   - What: `bind_monitors` (a bound monitor's ground pin anchored to its tap part's ground pad), refusing by name a bound monitor whose tap part has no ground pad to face; A2's chain anchoring in `pcb.rs`; and the re-pinned `ci/expect/sentinel-03.json` and both blocks of `s03-bound-fill.tsv`, written by stage 1's writer.
   - Size: about 150–250 production lines and 100–200 test lines, plus the re-pinned files, well under 2,500.
   - **It needs a ruling on the fence:** `ci/expect/` is under `ci/`, which AET-WO-4426 (aet5100) owns.
   - If (c) is refused, stage 2 is (a) instead: an engine pass placing grid vias in the stranded F.Cu pieces, and the judge taught the F.Cu fill join. That needs the §7 ruling first, and it costs 350–600 production lines.

## The `base` writer (#536 fact 2: 4427 owns restoring it)

#536 makes `--rows` read the board as `extract` does, so a keep-out-stripped board is refused, and `ci/expect/s03-bound-fill.tsv`'s `base` block has no writer. Proposed:

- **What it reads:** the board **as emitted**, keep-outs intact. `check fill --rows FILE --base-rows FILE2` (or one `--rows` writing both blocks) reads it as `extract` does. That read already refuses a board whose keep-outs aren't the ones its sense branches derive. `check fill` then strips, from its own `check drc` prepared copy only, exactly the keep-outs those derived branches name (`sense <pin>`), and refills that copy too.
- **What it never credits:** the stripped copy's rows carry no `sense` row and no pad contact it gains from the strip. They are islands and areas only, labelled `base`. It is the reference the keep-out is judged against, never a board the tool says it built. The stripped copy is never written back to the user's directory, and no package is made from it.
- **How a stripped board can't reach the `a3` or `sense` rows (#538's amendment):** the user never hands in the stripped board. Handed one, the read refuses it, as #536's tier-1 test holds today, and nothing is written. The `a3` block and its `sense` rows are written only from the unstripped read, and the strip removes exactly the keep-outs those `sense` rows name. So the `base` block can never carry a `sense` row, and a test holds that. The `base` block is written only from the tool's own strip of that same read, so both blocks come from one input with one sha.
- **What it retires:** `spike/4424/s2/strip-sense.py` as the block's writer. The header line naming it changes to the flag.
- **Cost:** about 60–120 production lines in `fill.rs` (the strip is a filter over zones that `fill::zones` already parses), plus one tier-1 case (a planted stripped board refused under both flags) and the header lines. It touches `fill.rs`, so by the WO it goes in the first stage that touches `fill.rs`.
