# AET-WO-1325 FEEDBACK

The mechanical envelope: an exact outline, mounting holes, fixed parts and keep-out rectangles, declared, placed around, routed around and judged from the board file. With it, roadmap rows 1234, 1236 and 1237, and the split of `route.rs`. Builder `aet1325`, 2026-12-25. Branch `wo/aet-1325-envelope`, base `main` `2d9f8337` (#524), main merged in by merge commits four times: `67c22bcb` (#519, #526), `dac6d4d8` (#528, docs), `1b6ac846` (#529–#531: 5102's family dispatcher and the RUL-23 ratchet, 4420's tools image), `01c898f4` (#527, #532, #533, #535: 3310b's reason text and spec edits, 4420's B1a, two WOs).

Step 0's measurements, with their commands and loads, are in `spike/1325/RESULTS.md`; the predictions they score are in `spike/1325/PREDICTIONS.md` (committed before any measurement, `708196cd`, addendum `087b0c94`).

## Rulings relied on

**08:05Z, "AET-WO-1325 step 0 is ruled. Build."**, quoted in part:

> - **The key shape:** nested, one optional `board.envelope {outline_um, mounting_holes?, fixed_parts?, keep_outs?}`, with `outline_um` required inside it. This meets RUL-14: absent is today's board. The `side:"back"` refusal is right.
> - **Q1: (a), on conditions:** Vendor the three footprints from the pinned image, with each blob SHA checked against the KiCad 10.0.7 tag […] The symbol: one fetch, allowed. […] Hole parts are appended in `place()`, never `design()`. […] No gate is relaxed.
> - **Q2:** yes, `stack.rs`, one field and one line in `Stack::of`.
> - **Q3:** yes. `drill_um` ∈ {2200, 2700, 3200} […] `keep_out_um` is at least the footprint's pad radius.
> - **Q4:** yes, dev-dependencies on `aethelgard-svd-hal` and `serde_json` in eda's `Cargo.toml` […] show `cargo tree -e dev` for eda in FEEDBACK.
> - **Q5:** keep `judge.rs`.
> - **Q6:** […] Every committed board with test points is byte-identical under the reversed order and 8 seeded shuffles, with the list-position placer plant and its mutant. The row closes with no committed board moved. FEEDBACK says R3's premise was gone at the base.
> - **Q7:** new `EmitError` variants at emit and generate and verify […] Add a backlog row for 4425's `outline_holds` to carry them into `validate`.

**08:40Z:** row 1234 closes as measured, with two follow-up rows; 1236's `Unroutable` finding is its own decision-needed row; widenings 1–3 accepted; "aetver's TSV header edit (`c54b1626`) moves a `ci/expect/` byte. Your byte gate must list it as a named change, not fail on it."

**09:30Z:** "`EnvelopeUnsupported` for a radio module or a power ground under an envelope: your lean is right. […] Ceiling: about 2,700–2,900, one PR. Accepted […] don't go past about 3,000. […] The BOM filter […] accepted. Also leave a `Mechanical:MountingHole_Pad` part out of the placement file, unless a gate needs it there. […] `envelope: None` in each `Stack` literal […] accepted, mechanical."

**10:22Z, "received":** "2,873 is inside the ~2,700–2,900 accepted. The one surviving mutant (the F.Cu escape check in `clear_of`) is named in FEEDBACK; that's acceptable. Go on to the image jobs, prepush, push and PR." (The count then rose to 2,910 with F18 and the widened mutant; see Cost.)

**16:15Z, #531 merged:** "When you next merge main: run `AET_RUL23_WRITE=1 cargo test -p aethelgard-ir --test rul23_ratchet`, check that the baseline diff is only the keys your change meant to move, and commit it". Done: the diff is empty.

## Step 0

- **F1. R3's premise was gone at the base.** · `pcb.rs` `placing_order` · measured · The unbounded placing order is by class and then reference, never list position, so `test_points`' order moves no board: 60 of 60 orders on the six boards with test points are byte-identical (`spike/1325/reorder.sh`, 4,726 s, load 17.77 → 29.79). Row 1237 is closed by a guard, not a fix · none.
- **F2. R4 was wrong in part.** · KiCad DRC · measured · Any footprint whose library the gate's table does not name fails `check drc` with `lib_footprint_issues`, `board_only` or not, so a hole had to be a vendored footprint (Q1 (a)) · none.
- **F3. The image packs symbols as one `Mechanical.kicad_sym`,** not 10.0.7's per-symbol `.kicad_symdir` this repository vendors · `/usr/share/kicad` · measured · One fetch was needed, announced and verified: the symbol's blob `df883020…` (sha256 `ca49dd64…`) and the three footprints' blobs `7b48601b…`, `cc641ab6…`, `e5fd5f1a…` equal the `10.0.7` tag trees through GitLab's API · none.
- **F4. Row 1234, measured and closed (ruled 08:40Z).** · `pcb.rs` target · measured · The bounded rule's centroid as every board's target moves 26 of 29 boards and turns two `Unroutable` (`pair-standin`, ir `sentinel-02-power`). S03 with `IMU_CS` freed routes and passes `extract` · **two follow-up rows, the architect's:**
  - **F4a.** One target rule for every board, rebaselined in its own WO, the two `Unroutable` boards fixed first.
  - **F4b.** Drop S03's `IMU_CS` pin (moves `examples/sentinel-03.json`'s committed board).
- **F5. A reference name can decide whether an unbounded board routes.** · `pair-standin` · measured · Under 7 of 20 same-length renamings it is refused `Unroutable` ("only the fixed copper of the pair `USB_STANDIN` stands in the way"). The committed guard asserts the bounded case only · **decision needed, the architect's; owned by F4a.**

## Build

### What it is

- **IR** (`aethelgard-ir/src/envelope.rs`, `board.envelope`, no version bump): each declaration that cannot hold is refused by name: `OutlineExactBound`, `OutlineExactOverBound`, `MountingDrillUnsupported`, `MountingKeepOutUnderPad`, `EnvelopeOffBoard`, `MountingKeepOutsOverlap`, `FixedPartRotation`, `FixedPartSideUnsupported`, `KeepOutShape`, `MountingReference`, `FixedPartUnknown`.
- **Placer** (`pcb.rs`): the outline is the declared one exactly, fixed in the frame before anything is placed; holes (parts appended in `place()`) and fixed parts are seeded where declared; every other part keeps off each hole's keep-out square, each keep-out rectangle and the margin; the connector rows sit on the outline's own edges. Refusals at emit, generate and verify (Q7): `FixedPartRefused` (`FixedPartOffBoard`, `FixedPartOnHole`, `FixedPartOnKeepOut`, `FixedPartsOverlap`, `FixedPartRotation`), `EnvelopeUnreachable`, `EnvelopeUnsupported`. A final judge (`judge_frame`) refuses whatever path broke the frame.
- **Board file:** each hole's keep-out square on every copper layer and each keep-out rectangle on its layers is a KiCad rule area, `envelope <ref>` / `envelope keep_outs[i]` (`route::envelope_areas`, from `Stack.envelope`, Q2).
- **Router and judge:** no track on an area's layer, no via near any area (a via is drilled through every layer), and no other part's pad or courtyard in it.
- **`check drc --spec`** (`route::declared`): `OutlineDisagrees`, `MountingHoleDisagrees`, `FixedPartDisagrees`, `EnvelopeAreasDisagree`, from the board file alone (`INV-07`).
- **Fab:** a declared hole is its own drill hit, `Drilled::MountingHole` ("mounting hole H1").
- **Rows:** 1236's guard (`a_bounded_boards_layout_reads_no_name`), 1237's guard (`test_point_order_moves_no_sentinel_01_board`, S03's three `#[ignore]`d at 70 s an emit).

### Findings

- **F6. A radio module or a power ground under an envelope is refused, `EnvelopeUnsupported`.** · `pcb.rs` `place` · decided (ruled 09:30Z) · Each sets an outline edge itself (`radio_corner`, `power_strip`), which an exact outline cannot move · **a roadmap row, the architect's:** a radio corner and a power strip inside a fixed outline, about 300–500 lines.
- **F7. 4425's `outline_holds` should carry the envelope's emit-time refusals into `validate`** · cli `main.rs` (4425's) · backlog (Q7) · not built here · the architect's.
- **F8. A hole's reference moves to `F.Fab`.** · `pcb.rs` `reference_on_fab` · measured · On the silkscreen KiCad clips it at a hole 4 mm from a corner (`silk_edge_clearance` on H1) · none.
- **F9. The hole footprint's own `zone_connect` is dropped** for a through-hole pad with no net or an `unconnected-` one · `pcb.rs` `join` · measured · `route::grid::join_of` requires every through-hole pad's join to be the declared one; the hole's pad is in no fill, so the setting was inert · none. No committed board has such a pad (hash list identical).
- **F10. An anchored part the envelope would displace is refused by name.** · `pcb.rs` `place` · measured · A B.Cu keep-out 3 mm below the MCU moved C3 off VCAP pin 71 and `check support` refused the board (2 mm); emit now refuses first (`EnvelopeUnreachable`, "`C3` cannot sit by U1's pins") · none.
- **F11. A connector row does not move along its edge around a keep-out.** · `pcb.rs` `place_connectors` · limitation · A keep-out at the east edge is refused `EnvelopeUnreachable` ("`J3` lands on board.envelope.keep_outs[1]") rather than the row shifting · a follow-up row if a board needs it · the architect's.
- **F12. Plain `check drc` (no `--spec`) judges the envelope's areas through KiCad alone.** · `route::read` · design · Without the specification the stack declares no envelope, so the engine's own judge has nothing to derive; KiCad's rule areas are in the file and its DRC enforces them (`items_not_allowed`, measured on an unrouted keep-out board: 16 findings). `--spec` adds the exact-set check and the engine's judge · none.
- **F13. The engine's fill model does not carve the envelope's areas.** · `route/judge.rs` · design · A fill may share an area's layer, as a thermal pour may: KiCad's refill keeps it out and `check fill` judges the filled board. A keep-out rectangle that cut a pour in two would be found there, not by the router · unmeasured on such a board; none.
- **F14. A mounting hole is in neither the BOM nor the placement file.** · `schematic.rs` `emit`; the vendored footprints · measured · The BOM filter leaves it out (ruled), and KiCad's own `(attr exclude_from_pos_files exclude_from_bom)`, kept on the board, leaves it out of `kicad-cli pcb export pos`: on the four-hole board the placement file lists C1–C22, J1–J3, R1–R5 and U1–U4, and no H. My bus note of 08:50Z said the placement file still lists it; that was wrong · none.
- **F15. The rename guard does not cover two references that swap and whose keep-outs differ.** · `tests/rename_1325.rs` · by design · It permutes within one prefix and one length, so no keep-out box changes; a swap that changes one is a different board, and the layout may rightly differ · none.
- **F16. A drill file with a hole missing or added** · `fab::holes` · not planted here · The holes are plated pads and go through `fab::holes`'s generic path, whose missing and added hits #519's tests and 1311's plant already refuse; `every_mounting_hole_is_a_drill_tool_hit_named_as_one` checks the predicted tool · none.
- **F17. `/scratch` filled to 469 GB of 469 GB at about 08:55Z** and my release build failed with ENOSPC. I removed only my own debug incremental cache (9.6 GB) and posted; the architect's 09:15Z note followed · none.
- **F18. A hole whose keep-out touched the outline put its pad inside the copper edge clearance** · `envelope.rs` `validate` · found by the adversarial pass, fixed · An M3 hole at 3.5 mm with a 3.5 mm keep-out validated and emitted, and its pad (3.2 mm radius) sat 0.3 mm from the edge: `check drc` refused it, `copper_edge_clearance` (0.5 mm). `validate` now refuses it, `EnvelopeOffBoard`, unless both the keep-out disc and the pad with its clearance are inside the outline. The 0.5 mm is one constant, `aethelgard_ir::envelope::EDGE_CLEARANCE_UM`, which the router's `EDGE_NM` now reads (same value; hash list identical). At the new boundary, 3.7 mm, the board passes every gate · none.
- **F19. #540's first CI run failed four tools shards, all on this WO's two new test binaries** · `tests/rename_1325.rs`, `ci/test-weights.tsv` · found by CI (run 51866767156), fixed · Two `#[ignore = "…"]` tests: `ci/shard.sh` refuses any ignored test, and its parser reads `ignored, <reason>` as a name with no result (shards 10 and 17). `ci/prepush.sh` does not run `shard.sh result`, so it passed. Both now compile only under `--cfg aethelgard_measure`, as `pin_table_sources.rs`'s ArduPilot leg does; CI runs neither, as it ran neither before. Two tests with no weight row ran 66.6 s and 49.2 s, which P2 and P3 refused (shards 12 and 16). Eight rows now, every test of these binaries of 0.5 s or more, at its in-shard time on that run by `shard.sh`'s own `times` (rule 5; one run). The rows were named on the bus first (`ci/test-weights.tsv` is 4426's fence) · none.

### Adversarial pass

| Attack | Result |
|---|---|
| a hole exactly on the outline's edge, and one a micrometre inside | IR test: a hole whose keep-out touches the edge validates (so does one a micrometre inside it); a micrometre past it, left or below, is `EnvelopeOffBoard`; emitted with its keep-out on the edge, the board failed `check drc` (`copper_edge_clearance`): F18, fixed; at the new boundary (3.7 mm) every gate rc 0 |
| a keep-out on one layer only, with a via through it on the others | `a_via_through_a_keep_out_on_one_layer_is_refused` |
| a fixed part turned 90° whose courtyard then crosses a hole | refused `FixedPartsOverlap` (its keep-out box meets H1's); unturned, `FixedPartOnHole` |
| a fixed part that is an anchor's IC, or an anchored part | U4 (C22's IC) fixed: emits, every gate rc 0; C3 (generated, anchored) fixed: `FixedPartUnknown`, only declared references can be fixed |
| a test point, or the reset switch, declared fixed | TP1 and SW1 fixed on Sentinel-01 in 60 x 70 mm: both emit, every gate rc 0 |
| a board file edited after emit so a hole moved | `MountingHoleDisagrees` (and outline, fixed part, areas, an undeclared hole, an area's forbids) |
| a drill file with a hole missing or added | F16 |
| the rename guard with two references swapped whose keep-outs differ | F15 |
| `test_points` reversed on every committed board | 60/60 identical (F1); the guard and its mutant |
| a part's courtyard 0.1 mm into a hole's area, its pads outside | `a_part_whose_courtyard_reaches_a_holes_area_is_refused` |

### The placer mutant that ignores a hole (`spike/1325/mutant-hole.patch`)

The patch makes everything at emit ignore the hole: no hole square blocked by the placer, holes seeded only after every other part, the frame's hole judge off, the router's blocking and its judge off for a hole's area.
- **The first patch left the router blocking the hole's area.** Where a part landed on the hole, the mutant's own router refused it at emit (`Unroutable`). Where the mutant emitted, the real binary's `check drc` passed all four boards (21000-54500, 48500-33000, 30000-51000, 36000-11000): nothing reached the hole's area, so those boards proved nothing. A failed prediction: I had expected them to be refused.
- **The widened patch** (rebased past the reduction pass, committed) emits on 40 of 169 positions of H5 on a 3 mm grid; at 6 a part's origin is inside H5's keep-out square (C11, C21 three times, C8 twice). The real binary's `check drc` (in the image, 15:25Z):
  - **3 refused:** at 26000-11000 and 32000-11000, a via in `envelope H5` (`items_not_allowed`); at 29000-11000, three vias there and C21's courtyard over H5's (`courtyards_overlap`).
  - **3 pass, and they are sound boards:** at 17000-14000, 44000-17000 and 47000-17000, the nearest courtyard (C11, C8) is 0.29 mm clear of H5's area, measured from the board file (`spike/1325/near.py`, which agrees with KiCad on 29000-11000: C21 0.06 mm inside). The mutant ignored the hole there, but nothing reached it.
  - **So the exit gate holds:** every board on which the mutant broke a hole is refused by `check drc`.

## Gates

- **Hash list** (`spike/1325/hashes.sh`, 39 specifications: `validate`, `generate`, `emit`, every output file; 657 lines): the branch binary at the last merge (`24707a1f`) against main's at `1b6ac846`, **657 of 657 identical** (both lists 752 s, load 19.26 → 12.69; `diff` empty). The same held at each earlier step: at `1b32d876` and at `7e8437c4` against `67c22bcb` (402 s and 415 s). Main's own lists at `67c22bcb` and `1b6ac846` are identical too.
- **After the last merge (`49c2975e`, main `01c898f4`):** the branch binary against main's, **657 of 657 identical** (757 s for both lists, load 11.76 → 15.96). Main's own list moved 256 lines against `1b6ac846` (#527's spec edits); the branch moves the same. The protected paths don't differ from main; the RUL-23 baseline is unchanged; the envelope tests pass on main's new `fab.rs`. `check drc` with both binaries: **58 of 58 identical** (plain and `--spec`, in #530's image, 03:00–03:02Z, load 9.23 → 8.72); the same four boards exit 1 on plain drc on both binaries (`sentinel-03-radio`, `sentinel-03-unsplit`, ir `sentinel-02-power`, `examples/sentinel-03`).
- **The RUL-23 ratchet (#531):** passes on the merge; `AET_RUL23_WRITE=1` leaves `rul23-baseline.tsv` unchanged, so this branch moves no counted key and carries no baseline commit.
- **Envelope boards re-emitted after the last merge:** all 7 are byte-identical to the boards the gates judged.
- **#530's tools image (`7db85923…`, KiCad 10.0.7), after the last merge:** all seven gates rc 0 on all 7 envelope boards again; the hole mutant's 6 boards judged as before (3 refused, the same kinds); `check drc` on the 29 boards gives identical lines for both binaries (58 of 58), with the same exit codes as in the old image. The "before" was retaken after #519: main's own binary moves 186 lines against the old base `2d9f8337`, all in `generate`'s board crate (#519's SPI fix), none of them mine. The placer and router binaries were each 657/657 against the old base before the merge (422 s and 464 s).
- **`check drc` on every emitted board** (`spike/1325/drc.sh`, the 29 boards the hash list emits, plain and `--spec`, 58 lines of exit code and stdout hash): main's binary and the branch's give **identical lines** (`diff` empty). 25 plain runs exit 0; 4 exit 1, the same bytes on both binaries (cli fixtures `sentinel-03-radio`, `sentinel-03-unsplit`, ir fixture `sentinel-02-power`, `examples/sentinel-03`); all 29 `--spec` runs exit 0.
- **Committed bytes** (`boards/*`, `fab/*`, `ci/expect/*`, `crates/aethelgard-cli/tests/fixtures/fab`, `examples/`): `git diff --stat origin/main HEAD` over them is empty, at main `dac6d4d8`. **Named change, not this branch's:** aetver's `c54b1626` (AET-WO-4425) moves `ci/expect/s03-bound-fill.tsv`'s `#` header lines 8–9, sha256 `0f243777…` → `72647846…`; it is not on main yet, and main's file is still `0f243777…`.
- **Envelope boards in the pinned image** (`spike/1325/gates.sh`: drc, drc --spec, drc parity, erc, extract, support, fill, all rc 0): sentinel-01-minimal in 60 x 60 mm with four M3 holes; with a B.Cu rectangle; with a rectangle on both layers; U4 fixed; TP1 fixed; SW1 fixed; H1 at the edge boundary after F18.
- **Mutants** (`spike/1325/mutants.py`, one per guard, each against the suite it lives in; logs in `~/.cache/aet-1325/mutants/`, every kill read as a test failure, not a build error): **48, 47 killed, 1 survivor** (the 48th is F18's guard).
  - The first run left two survivors, the router's track and via blocking: no test had a keep-out in a net's path. `the_router_routes_around_a_keep_out_on_both_layers` (a strip across U2's and U3's nets, found by probing eight positions) now kills both: either mutant's emit is refused by the router's own judge.
  - **The survivor:** the escape check in `route/search.rs` `clear_of` (a pad's escape stub on F.Cu clear of an F.Cu area). No probed board has an escape the grid's own blocking leaves open. It is kept, beside the sense keep-out's identical check, because the route judge refuses anything it would catch: without it a board would be refused rather than misrouted.
- **`cargo tree -p aethelgard-eda -e dev --depth 1`:** `aethelgard-svd-hal` (path), `serde_json`.
- **Reduction pass (diff):** −32 net · 4 duplicates removed (the envelope's geometry, its sort key, the µm→nm conversion, the F/B layer lookup) · 1 dead path removed (eda `FixedPartUnknown`, unreachable behind IR step 28) · 0 protected kept · 2 findings below.
  - **R1.** `sense_keepout` and `envelope_keepout` each check a keep-out's forbids exactly, and `keep_out` and `envelope_zone` each write one: two shared helpers would save about 18 lines, but touch the sense path's emitted bytes (4423's), so they are left for a gate pass.
  - **R2.** `bound_nm` (`pcb.rs`) is the same micrometre conversion as `route::nm_of`; it predates this work order.
- **`bash ci/prepush.sh`** at `49c2975e` (base `01c898f4`): **every step passed** (rc 0; queued 21:05Z, ended 03:00Z on 12-26 with the lock wait, 21,313 s in all; load 11.99 → 9.23). Before that, at `14ff29bd` (base `1b6ac846`): **every step passed** (host routing and fixture tests; the image's fmt, clippy for the workspace, the bridge and tier 2, the shard plan, 16 tools-only rows; `ci/gates.sh run`, 159 test targets). After it: this file, and F19's fix (two tests behind a cfg, eight weight rows; host tests, clippy with and without the cfg, `ci/test-shard.sh` and the route guard pass). **CI:** on the PR.

## Cost

- **Changed lines, counted as `docs/process.md` says (#525):** 2,789 of code and tests (net against main, my files only; none is a file main changed) plus 121 of hand-written plants (`mutant-hole.patch` 70, `plant-hole.sh` 51): **2,910**, against the ~3,000 ruled at 09:30Z (2,873 when the architect read it at 10:22Z; F18 added 20, the widened mutant 17).
  - **Reported, not counted:** the split (`9b1d867d`, 5,630+ / 5,581−, a proven move); the vendored KiCad data and `Cargo.lock`; measuring tools in `spike/1325/`, 404 (`hashes.sh`, `gates.sh`, `drc.sh`, `mutants.py`, `reorder.sh`, `split.sh`, `probe-hole.sh`, `probe-1234-centroid.patch`); data, 51 (`specs.txt`, `split.tsv`); records, `PREDICTIONS.md` 84, `RESULTS.md` 82, the IR README 4, and this file.
  - Summed commit by commit the code is 3,015, because the reduction pass's 190 lines count twice; the net diff is the measure.
- **Wall time on the suite lock:** about 2 h 25 min queued (10:00Z → 12:25Z) behind three other builders' suites, then 1 min held; the second hold queued 12:48Z → 15:25Z, 3 min held; prepush queued 12:48Z, started about 15:28Z, stopped by me at about 16:20Z when #531 landed: it had passed the host steps, clippy and the tools-only rows up to `supply_four_layer_tier1`. After the merge, both queued again at 16:24Z. The image gates got the lock at 19:11Z and held it 2 min; prepush followed at about 19:14Z and ended 21:00Z.
- **Widenings, all accepted:** `workspace_shape.rs` (the four data files, eda's dev-dependencies), the path-only svd-hal dev-dependency, `Drawing::bound_holds`, the BOM filter, `envelope: None` in each `Stack` literal.

## Deferred

F4a, F4b, F5 (decision), F6, F7, F11.
