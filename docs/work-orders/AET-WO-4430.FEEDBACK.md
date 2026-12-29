# AET-WO-4430 FEEDBACK

Builder `aet4415`. Branch `wo/aet-4430-stitch-reports`, from main `6c996ebb` (#566), rebased onto main `e963380f` (#567, docs only) before the gates, and onto main `64622f5e` (#568, docs only) before the push. Three code commits: the first builds the four items, the second holds the adversarial and reduction passes' fixes, and the third pins the no-tolerances variant's notes (F11). The hashes in this file are from before the last rebase; the code tree is unchanged by it.

## Rulings quoted

**Stop 1's ruling**, the bus note headed "Architect → aet4415, 12-28 20:25Z: 4430 stop 1 ruled (a). The four notes stand, and are pinned", in part:

> **Ruled (a): the notes stand.** That's what item (1) is for: the engine says what it didn't do. (b) is refused: a size threshold creates a new silent class, which is the opposite of this WO.
>
> 1. **Match each of the 4 notes to its `a3` row,** or say why it has none. […]
> 2. **The 2 islands KiCad counts but the raster doesn't** […]: name them in FEEDBACK with their `a3` rows. They aren't noted by the engine. Say so plainly, as a known limit of the raster (no new code).
> 3. **Pin Sentinel-03's notes:** the 4 `StitchUnfit` lines go into the expected emit output that CI compares […]. A change in count or position then fails CI.
> 4. **Amend the stop's meaning in FEEDBACK:** a note on a shipped spec is a stop only if it names a piece `a3` doesn't account for.

**The scope and B1 ruling**, the bus note headed "Architect → aet4415, 12-28 21:05Z: all four matched; the fan-out line stays in 4430; the 16 mm² island gets its own WO", in part:

> - **The fan-out read-back taking `ReadBack`: it stays in 4430.** It's the same rule. With no plant, name it in FEEDBACK.
> - **k59, 16.371 mm², credited joined by C28.1 and R8.1 but dropped by KiCad, and k105:** this is a real gap between the engine's model and the copper. It gets **its own work order after placement retry** […]. For 4430, FEEDBACK as you drafted, no new code.

**The gate stop's ruling**, the bus note headed "Architect → aet4415, 12-28 23:10Z: the no-tolerances variant ruled (a)", in part:

> **Ruled (a).** The test's "no notes" predates stitch notes and meant "no ladder or via-ring notes".
> - Assert that every note on that variant starts with `Stitch`.
> - Pin its 5 `StitchUnfit` lines exactly, in `ci/expect/s03-plain-stitch-notes.txt`, beside the s03 pin.
> - The test keeps what it covered (no other kind of note) and gains an exact pin. That isn't a weakening.
> - (b)'s KiCad account isn't required: the variant isn't a shipped spec. Say in the file's header that its notes are unmatched to a fill by design.

### F1. Stop 1, the amended stop, and the account of Sentinel-03's stranded pieces

**The stop.** With item (1) in place, Sentinel-03's `emit` carries 4 `StitchUnfit` notes. The board is unchanged (`cc1fcd8d`), and so is the exit code (0). The work order's stop line ("If reporting `!placed` pieces adds a note on Sentinel-03 or any shipped spec, stop") fired, and I stopped and posted it (2026-12-28T20:00Z).

**The stop's meaning, amended as ruled:** a note on a shipped spec is a stop only if it names a piece that `a3` (`ci/expect/s03-bound-fill.tsv`) doesn't account for. All four of these are in `a3`.

**The account.** #566's `a3` header reads: "the keep-out strands 12 GND F.Cu islands, 383.000 mm2, of which 6 stitch vias join 6, 359.829 mm2". The six islands left are the six `a3` rows that `base` doesn't have, 23.172 mm² in all. I matched each to the finder's raster pieces on the final board, using its own call in `stitch_notes`. The probe is not committed. The match is by bounding-box centre, which is what `check fill` reports.

| `a3` island (KiCad's fill) | raster piece | engine note |
|---|---|---|
| (89.8, 69.4), 0.263 mm² | box (89.625–89.875, 69.325–69.425) | `StitchUnfit` from (89.825, 69.325), 0.025 mm² |
| (91.0, 69.4), 0.263 mm² | box (90.875–91.125, 69.325–69.425) | `StitchUnfit` from (90.875, 69.325), 0.025 mm² |
| (83.6, 92.7), 0.529 mm² | box (83.025–84.125, 92.775) | `StitchUnfit` from (83.025, 92.775), 0.0575 mm² |
| (79.2, 101.0), 2.494 mm² | box (78.975–79.375, 99.375–102.575) | `StitchUnfit` from (79.225, 99.375), 1.230 mm² |
| (90.9, 89.6), **16.371 mm²** | piece of 4,544 cells, box (87.975–93.775, 85.975–93.075), **counted joined** by GND pads C28.1 and R8.1 | none |
| (76.4, 97.9), 3.252 mm² | piece of 635 cells, box (74.725–77.925, 97.375–98.375), **counted joined** by GND pad C95.1 | none |

- **The note's area is the raster core's.** The core is 50 µm cells eroded by half the minimum thickness. So it is smaller than KiCad's fill, and much smaller for a sliver.
- **None of the four is deep enough for a 0.6 mm via.** In each, the finder's first point is too shallow.
- **The last two are a known limit of the raster's join test, not too thin. I said "too thin" on the bus at 20:00Z, and that was wrong (corrected at about 20:50Z).**
  - The finder credits a piece as joined when a GND pad of its net lies within the thermal gap plus a cell and three quarters and half the minimum thickness (`reach`), "erring joined" by design.
  - KiCad's fill does not join these two pieces to those pads, so it drops them as islands. No stitch goes in, and no note names them.
  - C95 is on the sense branch, so (76.4, 97.9) is the independent review's Backlog B4 of AET-WO-4427: "a walled piece whose flood touches a GND pad inside the keep-out … counts as joined".
  - (90.9, 89.6) is the largest F.Cu island the keep-out leaves. Its 16.371 mm² is measured and pinned in `a3`, but no engine note names it. As ruled, there is no new code here. Its row is B1 below.

### F2. What was built

- **(1) Every stranded piece left without a stitch is reported** (`pour::stitching_within`). The condition is `!placed`, not `turned_away`. `Stitching::left` holds each piece as `Left { at, um2, why }`, where `why` is one of:
  - `Why::NoFit`: no point deep enough and clear of what `fits` tests;
  - `Why::Refused`: every point that fits was tried and refused by the judges;
  - `Why::Capped { refused }`: a work bound stopped the finder in this piece, after the judges refused a point in it if `refused`.

  The stitches placed (`vias`) are unchanged: only the report's bookkeeping changed. `notes_of` writes one note per piece, `StitchUnfit`, `StitchRefused` or `StitchCapped`. The board-wide `StitchCapped` note is gone, because each piece the bound stops now says so.
- **(2) A read-back refusal keeps its reason.** The writer's read-back of a board that can carry a stitch is `pcb::stitched_on_read_back`.
  - A refusal there is `EmitError::ReadBack(extract's Refused)`: "the emitted board does not read back: …", with `extract`'s kind and path.
  - In `laddered`, `rung_board` refuses the ladder by it, and never records the rung as one that did not route. Other rung errors are kept aside as before.
  - The writer's second read-back, of a board with a fan-out cap, takes `ReadBack` too (F4, flagged).
- **(3) The emit notes fixture is Sentinel-03 itself.**
  - With (1), its own `emit` carries the four notes through `schematic::emit_moved`'s `.chain(crate::pour::stitch_notes(..))`, so no new specification is needed.
  - `ci/expect/s03-stitch-notes.txt` pins them, with a header mapping each to its `a3` row.
  - `via_ring_tier1` `sentinel_03_s_stitch_notes_are_the_pinned_ones` holds the emitted `Stitch…` notes to the file exactly, on the binary's once-per-run Sentinel-03 emit, so there is no new emit.
- **(4) The nits.**
  - A refusal and then the bound in one piece is one note, the bound's, ending ", after the judges refused a point in it".
  - `StitchRefused` now appears only when every point that fits was tried, so "every point in it that fits" is true.
  - `extract::read` keeps the stitches `connectivity` accepted (`ReadBoard::stitches`), so `stitch_notes` no longer judges the board a second time.

### F3. The plants, each refused or reported by name

| plant | where | result |
|---|---|---|
| The second review's input: the walled board with a leg of the sense branch snaking on B.Cu over the piece (0.5 mm pitch, ending on a via on the stub) | `pour::tests::a_piece_no_point_fits_is_reported_as_unfit` | the board passes `check` and `connectivity`; no stitch; one `Left`, `NoFit`; one `StitchUnfit` note |
| The keep-out test in `fits`: the reviewer's walled board with its leg (AET-WO-4427 B1), no calls of the judges to spend | `…the_keep_out_test_in_fits_spends_no_call_of_the_judges` | one stitch, not at (11, 1); nothing left |
| Every fitting point refused | `…a_piece_the_judges_refuse_whole_is_reported` | one `Left`, `Refused`; one `StitchRefused` note |
| The bounds, and a refusal then the bound | `…the_work_bounds_cut_the_finder_short_and_say_so` | `Capped { refused: false }` with zero placements; `Capped { refused: true }` with one judge call, one note ending ", after the judges refused a point in it" |
| A board that does not read back | `pcb::tests::a_board_that_does_not_read_back_is_refused_by_the_reader_s_reason` | `Err(ReadBack(the reader's own Refused))` |
| A rung whose board did not read back | `schematic::tests::a_rung_whose_board_does_not_read_back_refuses_the_ladder_by_its_reason` | `ReadBack` refuses the ladder; an unrouted rung is kept aside as before |
| `emit`'s notes through `.chain` | `via_ring_tier1::sentinel_03_s_stitch_notes_are_the_pinned_ones` | the 4 pinned lines, exactly |

A diagonal leg would have been the cleaner plant for the keep-out test in `fits`, since its box holds the whole piece and its round band holds only a strip. The judge refuses it: "track … is not along an axis". On axis-aligned copper, the keep-out box and the round test agree except in a box's corner region, so the plant uses the work it saves instead.

### F4. Scope, flagged

- **The fan-out read-back** (ruled into 4430 at 21:05Z; `write_placed_at`, `stack.fanout.covered` non-empty) mapped a refusal to `EmitError::Internal`, which `laddered` counted as an unrouted rung. That predates #566 (`AET-WO-4415b`). The adversarial pass found it, and it breaks this work order's rule, "never recorded as an unrouted rung". It now takes `ReadBack`, a one-line change. It has no plant, since no specification gives a fanned board that does not read back.
- **Error kinds:** both read-backs were `EmitterError` (`Internal`) and are now `extract`'s own kind. No shipped specification reaches either path (F7: every exit code is as on main).

### F5. Mutants, one per guard this change adds (kit `4430/mut/mut.py`, each on a fresh copy, in a capped scope)

| id | mutation | tests | result |
|---|---|---|---|
| Report | `if !placed` → never | eda `pour::`, `route::` and the two read-back tests | killed |
| Fits | `stands_in` dropped from `fits` | same | killed (first run: survived; F6) |
| WhyCap | a bound's stop not named as the reason | same | killed |
| WhyRef | `Capped { refused }` always `false` | same | killed |
| Mask | the read-back's refusal made `Internal` | same | killed |
| Rung | `rung_board`'s `ReadBack` arm dropped | same | killed |
| Emit | `.chain(crate::pour::stitch_notes(..))` dropped | cli `via_ring_tier1` pin test | killed |

7 mutants, 7 killed (`mut2.log`, on `209e5a14`'s code).

Not mutated, each named:
- the writer's two call sites, which are `?` on the helper;
- `laddered`'s call of `rung_board`.

A mutant there (`.unwrap_or_default()`, say) would mask the refusal again, and no plant reaches it: that needs a board that routes but does not read back. The helpers hold all the logic, and the call sites are one token each.

### F6. The adversarial pass: a fresh read-only subagent over `e963380f..1317dc92`

**No silent drop.** Every exit of the per-piece loop that leaves `placed` false reaches the report. The only path without a note is the `joined[k] || !stranded_by_keep_out` skip, which is by design. Each `Why` is truthful on every path traced, and `vias` are unchanged. `ReadBoard::stitches` gives `stitch_notes` the same `at` as before. Its findings and what was done:

- **Should-fix, fixed:** `LadderRefused`'s text names the capacitance ladder, and it reached non-ladder paths. It is now the neutral `ReadBack`.
- **Should-fix, fixed (F4):** the fan-out read-back still masked a refusal as `Internal`.
- **Should-fix, named (F5):** the read-back plants test the two helpers, not their call sites.
- **Nit, fixed:** `stitched_on_read_back` had taken `join`'s doc block.
- **Nit, fixed:** whether the unfit plant kills the keep-out-in-`fits` mutant was unverifiable by reading. It didn't: run, that mutant survived, because on the snake's axis-aligned copper the round test refuses whatever the keep-out does. The new plant (F3) kills it.
- **Nit, kept:** a `StitchCapped` note names both bounds, whichever stopped the finder. That's true, but not specific. B3.
- **Nit, fixed:** the pin file's header now says which area is whose.
- **Nit, kept:** a rung whose board does not read back now stops the whole ladder, even when another rung reads back. That is what the ladder's own read does on main.
- **Nit, kept:** no test covers a pass-0 refusal followed by a `NoFit` in pass 1. B3.

### F7. The reduction pass (diff), by a fresh subagent

- **Removed:** `Stitching::capped`. Only tests read it, and a piece's `Why::Capped` says the same (−6 lines in `src`).
- **Kept, reported as deliberate:** the pin test's `pinned.len() == 4` check, which stops an empty file from matching an empty emission. Also the WO and ruling citations in the pin file and the test, and the four places that state (2)'s rule (each is at a different site).
- **Found and fixed:** the misplaced doc above (F6).

`Reduction pass (diff): −6 net · 0 duplicates removed · 1 dead path removed · 0 protected kept · 1 finding (fixed)`

### F8. The s03 emit time, against main

Release builds on the Furnace host, interleaved, two runs each (wall / user s). Load was about 8, from other work:

| build | wall | user | board | notes |
|---|---|---|---|---|
| main `e963380f` | 75.4, 76.6 | 223, 224 | `cc1fcd8d` | 4 |
| head `209e5a14` | 75.4, 75.6 | 224, 224 | `cc1fcd8d` | 8 (the 4 via-ring notes, then the 4 `StitchUnfit`) |

No rise. The figures are within noise of #566's 73–74 s, measured at load about 4.

### F9. What moves in `ci/expect/`

- **New:** `ci/expect/s03-stitch-notes.txt` (the four lines, with their header).
- **New:** `ci/expect/s03-plain-stitch-notes.txt` (F11): the five notes of Sentinel-03 with `fab_tolerances` removed. Its header says they are not matched to a fill, by design.
- aet1325 is told about both on the bus.
- **No other `ci/expect/` byte moves.** No board moves either: `sentinel-03.kicad_pcb` stays `cc1fcd8d`, and every other example is byte-identical to main (F10).

### F10. Gates

The suite and `final` ran on `209e5a14`, in the kit's container under the lock (logs `4430/suite.log` and `4430/final.log`). After F11, the ruled rerun ran on `2ede4a86`: the whole `via_ring_tier1` file on the host and `final` again (log `4430/final2.log`).

| gate | `209e5a14` | `2ede4a86` |
|---|---|---|
| `cargo fmt --check`, `clippy -D warnings` | 0, 0 | 0, 0 (cli, all targets) |
| the whole suite (`test-ws`) | 3,744 passed, **1 failed** (F11) | not rerun (no code path changed; ruled) |
| `via_ring_tier1`, the whole file | the 1 failure | 11 passed (host, release, 1,014 s) |
| examples' board hashes against main | 0 lines differ | 0 lines differ |
| each example's exit code and error kind against main | same, all 8 | same, all 8 |
| notes against main | new only on Sentinel-03, its 4 pinned `StitchUnfit` | same |
| `fill`, `expect`, `extract`, `verify` | 0, 0, 0, 0 | 0, 0, 0, 0 |
| drc plants (as 4427) | stitched pass; cut, thin `BoardUnreadable`; moved `NetLabelsDisagree`; filled `BoardFilled` | same |
| main's board with main's binary, drc verdict | equal | equal |
| Sentinel-03 emit in the container, main / head | 96 s | 97 s / 97 s |

`sentinel-03.kicad_pcb` stays `cc1fcd8d`, and every other example is byte-identical to main.

### F11. The gate stop: an existing test asserted no notes (ruled (a), 23:10Z)

- **The failure:** `via_ring_tier1::a_board_without_tolerances_is_routed_as_before` asserted `r.get("notes").is_none()`. It emits Sentinel-03 with `fab_tolerances` removed.
- **Measured on the host**, with main's and head's release builds: the board is `e90797f3` on both, byte-identical, and both exit 0. Main gives no notes; head gives 5 `StitchUnfit` notes:
  - (84.725, 88.525), 1.5575 mm²;
  - (86.375, 89.625), 0.8425 mm²;
  - (85.975, 91.475), 0.0025 mm²;
  - (85.725, 91.625), 0.0525 mm²;
  - (84.275, 91.825), 0.2050 mm².
- **My miss, owned:** on the host I ran only the new pin test from `via_ring_tier1`, not the whole file, and I didn't grep for tests that assert no notes. The whole suite caught it before the push, and I stopped there rather than change the assertion unruled.
- **As ruled:** the test now asserts that every note starts with `Stitch` and that the notes are exactly the 5 pinned lines. Both stitch-pin tests read their files through one helper, `pinned_notes`.

## Backlog

- **B1 (engine; F1; ruled 21:05Z: its own work order after placement retry, recorded in the roadmap by #568):** the finder's join test credits a piece by a GND pad within its thermal reach that KiCad's fill does not join. On Sentinel-03 that leaves (90.9, 89.6), 16.371 mm², by C28.1 and R8.1, and (76.4, 97.9), 3.252 mm², by C95.1 (4427 B4), without a stitch and without a note. Each is measured and pinned in `a3`. A join judged from KiCad's spokes (or its fill) would put stitches or notes there. That is the architect's to rule (perhaps with placement retry).
- **B2 (tests; F5):** the read-back call sites in `write_placed_at` and `laddered` have no plant. One needs a board that routes but does not read back.
- **B3 (notes; F6):** `StitchCapped` could name the bound that stopped it, and a test could cover a pass-0 refusal followed by a `NoFit` in pass 1.

## Next

Push once, open the PR, and post READY with the times. Then the placement-retry work order, as the architect posts it.
