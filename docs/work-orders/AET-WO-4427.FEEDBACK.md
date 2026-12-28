# AET-WO-4427 FEEDBACK

Builder `aet4415`. Branch `wo/aet-4427-fill`, from main `01c898f4` (#535), with main `18e8aa4f` merged before building (#536–#541, red: `validate_cli` failed E0004), and main `10f9e72e` merged before push (#543 the fix; #542 and #544 docs; #534 CI, no crate). That PR (#545, merged) landed commit 1 alone, as the 15:10Z ruling allows. (a) follows on its own branch, `wo/aet-4427-stitch`, under its own heading below. Predictions `1cf76030`, committed before any measurement. Step 0's record is `spike/4427/STOP.md` (`6261ada1`).

## Rulings quoted

**The amendment** (`docs/work-orders/AET-WO-4427.md`, 2026-12-25T20:10Z, at #536's review): "So this work order owns restoring a `base` writer. Step 0's stop table proposes it: what it reads, what it never credits, and how a stripped board cannot reach the `a3` or `sense` blocks."

**The stop's ruling**, the bus note headed "Architect → aet4415, 07:35Z: AET-WO-4427 step 0 ruled: (c), one PR in two ordered commits", verbatim:

> - **(c) is ruled: move U32**, anchored to U30.9 as measured: 449.0 mm² won back, credits by name, other boards identical. (a) and (b) are not built. (a)'s judge question (flag 3) is moot.
> - **One PR, not two,** to save a CI wall: commit 1 the `base` writer, commit 2 (c) and the re-pin.
>   - **Commit 1's proof:** on main's board, before (c), the new writer reproduces the held `base` block of `ci/expect/s03-bound-fill.tsv` byte for byte (the block AET-WO-4424 stage 2 wrote, `b74ca090`). A stripped board handed in is refused, by name. It never writes `sense` rows.
>   - **Commit 2** moves U32, then regenerates both blocks with the writers, `base` and `a3`.
> - **Flag 1, U13.9's F.Cu split restored:** a finding in FEEDBACK, unpredicted, with its numbers. No ruling needed.
> - **Flag 2, the prediction misses:** carry each into FEEDBACK as a failed prediction with its measured value.
> - **Flag 4, the `ci/expect/` re-pin is yours.** It's data your change moves, not 4426's scripts. Name every moved byte in FEEDBACK, and tell aet1325 on the bus (1325's byte gate covers `ci/expect/*`). If 4426's #534 has merged first and you conflict, you resolve.
> - **Main is now `18e8aa4f`** (#536, #540). #540 changes `crates/aethelgard-eda` (the envelope). Merge it before building. If Sentinel-03's emitted board sha moves, re-measure (c)'s row and say so before going on. If it doesn't, the step-0 numbers stand.
> - The size estimates (60–120 and 150–250 production lines) are fine. Go.

**The §7 flag's ruling**, the bus note headed "Architect → aet4415, 15:10Z: 4427's §7 flag ruled: (a) stitching, judged from the measured fill; commit 1 lands regardless", verbatim:

> Good flag, and the miss is owned. (c) grows Sentinel-03 0.8 mm in height and pushes five bounded variants out of the 100 mm bound. That's a real loss to buy fill with, so (c) is not built, and option 1's re-pins are refused.
>
> - **(a), ruled:** main's placement plus the stitch vias. It moves no placement, so none of the 11 tests move.
> - **The §7 judge question, ruled as an extension, failing closed.** A stitch via's F.Cu join is credited only from KiCad's fill as measured on `check drc`'s prepared copy, never assumed. A stitch via whose F.Cu join isn't in the measured fill is refused by name. `INV-07` holds: the credit comes from the copper. The plants in §5 stand: a stitch on a net other than GND, inside a sense keep-out, or joining a sense branch.
> - **Order:** commit 1 (the base writer) first. If (a) can't be built and green inside today's window, open the PR with commit 1 alone and say (a) is next; don't rush (a).
> - `ci/expect/` stays yours, as ruled at 07:35Z. Run the full test suite on the built board before pushing, not only the hash list.

## (1): measure (STOP posted 2026-12-26T07:10Z)

The table, the recommendation and the staging are `spike/4427/STOP.md`. The probes are kept there as reverted patches (`probes.patch`, `probes-layers.patch`), with the kit's scripts, rows and hashes.

### F1. U13.9's F.Cu piece: the keep-out splits it (unpredicted; ruled: a finding)

- **Measured on main** (`1a1bad12`, KiCad's always refill of `check drc`'s prepared copy, `pieces.py`):
  - in `base`, U13.9 and U30.9 share one `GND` F.Cu piece of 2,105.5 mm²;
  - in `a3`, U13.9's piece is 1,024.0 mm² and U30.9's 311.7. That cuts about 770 mm² off those pads beyond the 12 islands, still joined through vias, so not islands.
- **On (c)'s board** (`b1726f88`): U13.9's piece is 1,286.5 mm² and U30.9's 247.0. The engine's U13 F.Cu pour is 1,179 there, below KiCad's 1,286.5 (941 below 1,024.0 on main).
- **With (c) ruled out,** the split stands: (a) adds stitch vias to main's placement and leaves U13.9's piece at 1,024.0 (measured on the probe's board).
- **The prediction** (0.9) was U13.9 F 1,250–1,320 on main. It missed by 226 mm².

### F2. Failed predictions, each with its measured value (ruled: carried here)

| # | Predicted | Measured |
|---|---|---|
| 0.2 | the board sha moves after #527 | unmoved, `1a1bad124c07bcf3`: the board doesn't carry the spec's sha |
| 0.9 | U13.9 F 1,250–1,320 mm² | 1,024.0 (F1) |
| a.1 / a.2 | 9 of 12 islands take a via; 381–382 mm² won | 8; 379.452 mm² (the 2.494 mm² piece has no room on the grid) |
| a.6 | windows as committed, both credits word for word | `tap` +7 µΩ, `ground` +8 µV, `bottom` −8 µV; U31.B's ground leg +7 µΩ (+34 µV) |
| a.10 | emit +0% | 45 s against main's 86 s (unexplained; main's 86 s reproduced) |
| b.7 | U11 ±10 mm² | round 2 +80, round 3 −168 (engine 1,677, then 1,429, against 1,597) |
| b.9 | emit +5–30% | round 2 −22% (67 s); round 3 +27% (109 s) |
| c.7 | `branch` falls about 10×, to 50,000–120,000 µΩ; `sense` about 10× | `branch` 765,901 → 19,298 µΩ (40×); `sense` 967,182 → 308,127 (3.1×) |
| c.10 | outline within ±2 mm per side | left side 2.65 mm (x0 42.55 → 45.2) |
| c.11 | emit ±15% | 31 s, then 29 s and 32 s, against 86 s (−63 to −66%) |

### F3. My setup errors in (1), owned

- **The first queued full runs ran nothing.** An unquoted heredoc expanded the image path to empty, so each command ran on the host, found no `/kit` and stopped. Nothing was written.
- **The first `verify --fab-out` couldn't find the bridge,** because the probe binary was copied into the kit without `aethelgard-bridge` beside it. Rerun on the build in `target/img/debug`.
- **The probe's first stitches were injected in the router.** They landed on every ladder rung and rerouted the board. They were moved to the board writer.

Each was found by its own output, and each was rerun and measured. The cost was about three hours of the window, on top of the lock's wait.

## Carried: `4424`'s `--rows` finding (§1 item 3)

Its writing half is #536's (`--rows` reads the board as `extract` does and writes the `sense` rows). This work order's half is the doc: `fill.rs`'s module doc now names both writers, and the TSV header names `--base-rows`. The tier-1 test that holds `--rows` and `--expect` refusing a stripped board now holds `--base-rows` too.

## Commit 1: `check fill --base-rows` (this PR's `AET-WO-4427 (1/2)` commit)

### F4. The writer, and its proof on main's board

- **What it reads:** the board as emitted, keep-outs intact, read as `extract` reads it. That read refuses a board whose keep-outs aren't the ones its sense branches derive.
- **What it strips:** `aethelgard_eda::fill::strip` works on `check fill`'s own prepared copy alone. It removes exactly the rule areas named `sense REF.PAD` for the derived pins, whole lines and nothing else, and refuses a keep-out that shares its line with anything (F5). Each pin must name exactly one rule area, and the copy is read back as the zones less those.
- **What it fills:** the stripped copy, always and never, in `base-always/` and `base-never/`. Those are two more KiCad runs; the whole command took 11 s here.
- **What it writes:** `fill::rows` with an empty sense set: islands, modes and touches, and **no `sense` row**. Its DRC findings are not judged. The stripped copy never leaves the scratch directory.
- **Proof, on main's board** (`1a1bad12`, in the image): one run of `check fill --rows a3.tsv --base-rows base.tsv` writes the committed `base` block (277 rows, `b74ca090`) and `a3` block (290 rows) **byte for byte**.
- **A stripped board handed in** (`strip-sense.py`'s copy) is refused, exit 3: "BoardUnreadable: the board's 0 pour keep-out(s), [], are not the 1 its sense branches derive, [\"sense U32.1 on F.Cu\"]". No file is written.
- **How a stripped board can't reach `a3` or `sense`:** the user never hands in the stripped board; handed one, it is refused. The `a3` block and its `sense` rows come only from the unstripped read. The `base` block comes only from this command's own strip of that same read, so both blocks come from one input with one sha.

### F5. The adversarial pass on commit 1

- **The change review** (one read-only `security-reviewer`, since the MCP surface gains an output path) found one defect, medium severity, high confidence, now fixed:
  - `strip` widened a keep-out to its whole line without looking at what stood before it on that line;
  - so two derived keep-outs on one line panicked on the slice (exit 101, no refusal by name);
  - and an item written before a keep-out on its line (a `gr_line`, a segment) was cut with it, unseen by the read-back, which compares zones only. The base rows would then have described a board that doesn't exist.
  - **Fixed:** a keep-out with anything but whitespace before it on its line is refused, "the rule area `sense U32.1` shares its line with other text", with three cases in the unit test (a fill zone, a `gr_line`, a second keep-out). The read-back stays, labelled `belt-and-suspenders:`: it backs up the span arithmetic, and the line check now refuses first, so no test reaches it.
  - The reviewer found the `base-rows` path policy the same as `rows` (MCP `--base-rows=<v>`, `create_new` plus `O_NOFOLLOW`), and the stripped copy never leaving scratch. Change review: 1 finding (0 blocking), 0 hardening, 2 threat-model updates (the new output path; two more sandboxed KiCad runs on a copy the tool edits).
- **Mutants, one per guard, against the suites they live in:**

| Guard | Mutant | Killed by |
|---|---|---|
| `strip`'s zone count | `if false` | `the_base_copy_strips_exactly_the_derived_sense_keep_outs` |
| `strip`'s one area per pin | `[i, ..]` takes the first of many | the same |
| `strip`'s line check | `if false` | the same |
| `strip`'s read-back | `if false` | the same, before the line check; protected since (above) |
| `strip`'s whole lines | the span alone, not its line | the same |
| `--base-rows` reads the senses | `base_out.is_some()` dropped from the senses' condition | `check_fill_refuses_a_board_extract_refuses_and_a_file_with_no_a3_board` |
| the base rows' empty sense set | `&senses` for `&BTreeSet::new()` | **no test in the suite.** The byte compare kills it (a `sense U32.1 GND F.Cu` row at line 8 of `base`). Backlog row B1 |

- **The plants:** a stripped board handed to `--base-rows` is refused by name with no file written (tier-1, with `--rows` and `--expect`). §5's hand-edited row and U11-under-700 plants are (c)'s and (a)'s, judged on the board that moves; commit 1 moves no board.

### F6. The reduction pass (diff), by a fresh subagent

`Reduction pass (diff): +1 net · 3 duplicates removed · 0 dead paths removed · 1 protected kept · 1 finding below`.
- The three: one refill-and-measure closure serves both copies (the islands, contacts and rows tail was written twice); one top-level zone span reader serves `strip` and `never`; the run's name is read from `runs` and not passed beside its index. Net +1 is the new reader's doc line.
- Protected: `strip`'s read-back (F5).
- Declined, a finding: the placer's chain-of-anchors walks (`pcb.rs`) could share a helper, but a merged walk risks the placement order. Moot now that (c) isn't built.
- Proven: the fill unit tests, the `check_fill` tier-1 test, and the byte proof on main's board, rerun after each cut and after F5's fix.

## (c): built, held at §7, ruled out (2026-12-26T15:10Z)

### F7. (c) moved five bounded variants out of their bound; the step-0 claim "other boards identical" rested on the examples' hash list alone (owned)

- **Built as ruled at 07:35Z,** on the held local branch (not pushed): production `bind_monitors` (U32's `GND` anchored to the first ground pin in U30's row) and A2's chain of anchors in the placer. The board was the probe's byte for byte (`b1726f88`), every other example byte-identical; `extract` and `verify --fab-out` passed with both credits; both fill blocks were regenerated by the writers and `sentinel-03.json` re-pinned by hand (15 lines), passing `ci/s03-expect.py`'s `windows`, `verify` and `fab`.
- **The full suite then failed 11 `aethelgard-cli` tests,** all on Sentinel-03 variants the hash list can't see:
  - under a 100 × 100 mm bound, now over in height (`outline_tier1`): `a_reseeded_placement_is_deterministic_and_name_free` and `the_forward_turn_on_the_pc0_sense_now_emits_under_every_bound` (95.85 × 100.20), `a_turned_imu_is_compacted_whole_with_its_keepouts_inside_the_bound` (95.75 × 101.05), `each_size_sample_places_with_its_gaps_or_is_refused_by_name` (sample 1, 96.70 × 100.80), `removing_one_declared_part_never_stops_a_bounded_board_fitting` (the forward turn no longer places whole);
  - pinned to the old figures: `the_fixture_places_at_the_spikes_outline_with_every_gap_kept` (98.40 × 97.70 → 95.75 × 98.50), `the_fixture_fits_its_bound_with_connectors_on_the_side_edges` (U10 F.Cu 1,477 → 1,473 of 1,500), `via_ring`'s `sentinel_03_on_rule_sized_vias_passes_every_bound_judged_by_extract_alone` (rung 3 → 2), `fanout`'s `a_1_5_mm_cap_is_met_on_every_pin_the_gate_reads` (the capped board's copper sha);
  - a planted refusal changing kind: `a_board_no_rung_fits_is_refused_with_every_net_over_its_bound`, `CapacitanceOverBound` → `Unroutable` (`/FLASH_CS`).
- **No prediction covered it:** c.10 bounded the outline at ±2 mm per side (missed on the left, F2); the 0.8 mm of height that cost the bound was within it.
- **The lesson:** "every other board identical" needs the suite on the probe's build, not only the hash list. Step 0 ran the hash list on (c)'s probe, not the suite.
- **Ruled:** (c) is not built; the re-pins are refused; (a) is next. None of (c) lands: not the placer, not `bind_monitors`, not the re-pin.

## What this PR moves in `ci/expect/` (ruled mine; aet1325 told on the bus)

`ci/expect/s03-bound-fill.tsv`, the header comment only. No row moves:
- lines 3–5: "The `a3` rows are written by `check fill --rows`. The `base` rows are held as AET-WO-4424 stage 2 wrote them … a base writer is AET-WO-4427's …" becomes "Both blocks are written by one `check fill` run on the board as emitted: `a3` by `--rows`, `base` by `--base-rows` (AET-WO-4427; from AET-WO-4424 stage 2 until then, b74ca090, #518, it was held as written)";
- lines 8–9, the `base` legend: "removed and nothing else (spike/4424/s2/strip-sense.py; sha256 3e695bb1b18818dc)" becomes "the sense keep-outs it derives (`sense U32.1`) removed and nothing else, stripped by `--base-rows` from its own prepared copy".

`ci/expect/sentinel-03.json` is not touched.

## Gates (on the pushed head)

Run on the tree of commit 1 with main `fe3a3788` merged; main's later #534 changes no crate, only `ci/`, workflows, docs and spike files. The image is the pinned tools image under `capped-run`, 32 GiB, at load 9–11.
- `cargo fmt --all -- --check`: clean.
- `cargo clippy --locked --offline --workspace --all-targets -- -D warnings`: clean.
- `cargo test --locked --offline --workspace --no-fail-fast`: 3,702 passed, 0 failed, 0 ignored, in 208 binaries (15:23–17:02Z). `readiness_tier1`, the block holding the lengthened `check_fill` test, finished in 130.6 s, against its 462.9 s weight in `ci/colocate.tsv`. No test is added, so no `ci/test-weights.tsv` row is needed.
- On main `10f9e72e` merged: `ci/test-shard.sh` 194 PASS, exit 0; `ci/test-route.sh` exit 0.
- On main's board, the writer as pushed writes both committed blocks byte for byte (F4), and rerun after the reduction cuts and after F5's fix.

## Backlog

- **B1 (CI, `AET-WO-4426` / aet5100's `ci/`):** a CI line that runs `check fill --rows --base-rows` on the bound board and compares both files with the committed blocks byte for byte. It is the only check that kills F5's last mutant (base rows given the sense set). `ci/` scripts are fenced from this work order, so it is proposed, not built.
- **B2 (engine, a later work order if wanted):** the stitch finder counts a piece joined when any `GND` copper is within reach, so two pieces that could take a via, 16.371 mm² and 3.252 mm², stay islands (F8). The cut is safe: fewer stitches, never a wrong one. A finder that floods `GND` copper by layer would win them back. It isn't tuned here.
- **B3 (CI):** `check drc` now saves its own copy's fill on a stitched board, but no CI line runs `--save-board` and the probe both (F9's cut probe is kit-only). The unit test and the tier-1 plants hold the judge; a fixture of a KiCad re-save less one polygon would hold the read-back end to end.
- **B4 (engine; the independent review's row):** a walled piece whose flood touches a `GND` pad inside the keep-out, such as U32.1, counts as joined and isn't stitched. It errs safe, like B2.
- **B5 (engine; the review's row):** the finder ignores other nets' pours on `B.Cu` and the inner layers, and the ladder's figures are taken before stitching.
- **B6 (tests; ruled (c) at 14:35Z):** the one untested line of this change is `emit`'s wiring of the stitch notes into `Emission.notes` (`schematic::emit_moved`'s `.chain(crate::pour::stitch_notes(..))`). `notes_of` and the finder's report are tested. The architect will write the follow-up work order, (a). `emit` writes boards only from a specification, and Sentinel-03, the only one with sense branches, has every stitch accepted. A specification fixture whose board has a piece the judges refuse whole would plant it (F15). The shared keep-out test in `fits` is equivalent to the judges in the loop and stays unplanted, as ruled at 13:55Z.

## (a): stitching (this PR, `AET-WO-4427 (2/2)`)

Branch `wo/aet-4427-stitch`, from main `ec065eb2` (#545), with main `b814bff5` merged (#547–#555; #550 touches `supply.rs` and the CLI's 70 paths, none of this diff's lines), and main `2305a460` merged before the final runs (`faa27f06`, clean; it touches `schematic.rs`, `schematic_power.rs`, `supply.rs` and the CLI, no `ci/` and no workflow).

**The rulings, verbatim.** The 15:10Z ruling is quoted above. The architect's go, 18:50Z: "Build (a) as ruled at 15:10Z: a stitch via's F.Cu join is credited only from KiCad's measured fill, and a missing join is refused by name. Run the full suite on the built board before you push, not only the hash list." The fork I raised on where the join is measured, ruled (C) at 19:20Z:

> Build (C). `check drc` judges each stitch's F.Cu join on its own scratch copy's saved fill, adding `--save-board` only when the board as read has stitches. Nothing leaves scratch, and the input is never saved (`RUL-03`). A board with no stitches runs byte-for-byte as today.
> - It fails closed wherever `check drc` runs, verify and CI included.
> - In FEEDBACK, record this ruling and show both: a stitched board refused when a join is cut, and an unstitched board unchanged.

### F8. What is built

- **The finder, `pour::stitches`** (`aethelgard-eda`). On a board with an `F.Cu` sense keep-out, an `F.Cu` pour and a plane of the pour's net, it finds each piece of that pour that is unjoined only because of a keep-out. "Only because" means unjoined in the pour as drawn, and part of a joined component of the same pour drawn without the keep-outs. It puts one through via in each such piece, at the first of the router's grid points, in (y, x) order, that lies at least the via's radius inside it. Depth is counted out to the radius only, so this is not the deepest point; the independent review's nit, F15, and the doc now says so. The point must:
  - lie inside the plane's region;
  - keep the clearance to every via, array and earlier stitch;
  - keep the clearance to every track of every net, so a stitch touches no track and can join no sense branch;
  - stay out of every courtyard ring and inner via keep-out, and clear of every drilled pad;
  - stay out of every sense keep-out, as the judge tests it: its square, on every layer (`route::sense::stands_in`, F15);
  - be accepted by the judges themselves, `route::check` and `connectivity`, with the stitches before it. A refused point gives way to the next (F15).

  It counts joins generously: a piece within reach of any copper of the net counts as joined. So it errs toward fewer stitches, never a wrong one. Its work is held to `check`'s own order: at most `MAX_ITEMS` placements are tried on one board (change review, F10).
- **The writer** (`pcb::write_placed_at`). It writes the board bare, reads it back as `extract` does, derives the stitches there, and writes them. The finder has already judged each one (F15). `emit` notes any piece the judges refuse whole, and any work bound reached (`StitchRefused`, `StitchCapped`). Placement, routing, the ladder's figures and its record are the router's.
- **The judge** (`route::connectivity`, run by emit's read-back and by `extract` on every board). A via joined on fewer than two layers is refused unless it is a stitch: on the `F.Cu` pour's net, outside every sense keep-out, and one of the stitches the board derives again. Its `F.Cu` join is not credited there. `connectivity` returns the stitches.
- **The credit, (C)** (`check drc`). When the board as read has stitches:
  - `check drc` hands its own scratch copy to KiCad as writable, adds `--save-board` after `--refill-zones`, and reads the re-save back;
  - the re-save's zones must be the board's own (`fill::matched`, as `check fill`);
  - each stitch whose centre is not strictly inside a non-island filled polygon of its net on `F.Cu` is a `StitchNotJoined` error, by name;
  - a stitched board whose copy already carries a fill is refused before KiCad runs (`BoardFilled`), so every fill read back is KiCad's;
  - on a board whose sense branch derives an `F.Cu` keep-out, a via-judge refusal refuses `check drc` too (`NetLabelsDisagree`, exit 3). Otherwise a moved stitch would have skipped the join judge.

  A board with no stitch runs exactly as before: no `--save-board`, no writable copy, no read-back.

**Measured on the built board** (head `bed38043`, image build, 2026-12-27 01:23–01:47Z, load 5):

| | main (`1a1bad124c07bcf3`) | (a) (`cc1fcd8d991f9c5e`) |
|---|---|---|
| Sentinel-03's board | rung 3, pour step 1 | rung 3, pour step 1; main's text plus 6 via blocks (48 lines), nothing else |
| Stitches | — | 6: (80.125, 97.625), (84.625, 89.75), (85.625, 71), (86.625, 75.375), (91.25, 51), (110.625, 41.875) mm |
| `base` | 135 islands, 709.915 mm² (rows) | byte-equal rows |
| `a3` | 147 islands, 1,092.916 mm² (rows; 1,092.913 exact) | 141, 733.087 (733.085 exact): 359.829 mm² won back |
| The keep-out's stranded `GND` F.Cu islands | 12, 383.000 mm² | 6, 23.172 mm² |
| U11 F.Cu (engine; R5 ≥ 700) | 1,597 | 1,597 |
| Engine below KiCad, all nine | yes (step 0, 0.10) | the nine engine figures equal main's; every stitch lies in an island it joins, none in a pad's piece, and every touch row is unchanged, so KiCad's pad pieces don't shrink |
| `check drc`, `check fill`, `extract`, `verify --fab-out` | pass | pass, exit 0 each; the package is written with both credits by name |
| Sentinel-03 emit | 86 s (step 0) | 102 s (load 5; an earlier screen took 124 s at load 16–22) |

**Every other board is byte-identical.** The hash list emits every example with `check drc` on each; its one differing line is `sentinel-03/sentinel-03.kicad_pcb` (`h-none` from main against `h-a`). `check drc` exits 0 on every board.

**Failed predictions, with the measured values.**
- Step 0's probe stitched 8 pieces and won 379.452 mm². The production finder stitches 6 and wins 359.829.
- Two pieces it leaves unstitched are big enough for a via: 16.371 mm² at (90.9, 89.6) and 3.252 at (76.4, 97.9). The finder counts a piece joined when it lies within reach of any `GND` copper (a pad's thermal gap, a track, a via), and both lie close to `GND` pads. That is by design: it errs toward fewer stitches. I record it as a finding and don't tune it (B2).
- The emit time is above step 0's 86 s: the writer reads the board back once more, and runs the two judges once per stitch.

**The rung failures on the way (owned; fixed before measuring).**
- The first build derived the stitches from emit's in-memory board. The judge derives them from the board as read. Rungs 3 and 7 then failed "not one of the board's stitches", rung 4 failed "the In1.Cu plane of GND does not reach via (94.5, 123)", and the ladder chose rung 0.
- Deriving them from the read-back, with each stitch kept only if the judges accept it, put the board back on main's rung 3.
- The first finder also stitched every unjoined piece (35 vias, and `base` moved). The "stranded by keep-out" test narrowed it to the keep-out's pieces.

### F9. The §5 plants, each refused by name

Planted on the bound board (tier-1 `the_bound_board_stitches_its_stranded_ground_and_a_planted_stitch_is_refused_by_name`), as `extract` reads it, and through `check drc` where noted:

| Plant | Refused |
|---|---|
| the stitch moved one grid step | `NetLabelsDisagree`: "via (82000000, 51000000) is joined on the `GND` plane alone and is not one of the board's stitches"; `check drc` alike, exit 3 |
| the stitch on `VDD_3V3` (its class's via size) | "via … on `VDD_3V3` is joined on one layer: only a stitch of `GND`, the F.Cu pour's net, may be" |
| a stitch inside the keep-out | "stitch via (81625000, 60000000) stands in the pour keep-out `sense U32.1`" |
| a stitch on the sense branch's track, mid-track | "stitch via (81000000, 60000000) stands in the pour keep-out `sense U32.1`" |
| a stitch at a branch track's end | the branch takes it as its own via, and its keep-out on B.Cu is missing: "the board's 1 pour keep-out(s), ["sense U32.1 on F.Cu"], are not the 2 its sense branches derive" |
| a fill put into the stitched board's `F.Cu` `GND` zone | `check drc`: `BoardFilled`, "the board has stitch vias and carries a fill (1 filled polygon(s)): …", exit 3, before KiCad |
| an expectation row edited by hand: `a3 touch U11.9 GND F.Cu yes` → `no` | `check fill --expect`: exit 1, "touches: the board is not the one the file states: run only [(("U11.9", "GND", "F.Cu"), true)], file only [… false]" |
| an island row's area edited by hand (16.371 → 16.372) | not refused, by the file's standing design ("Counts per net and layer are gated; areas are reported", AET-WO-4423 A3b): exit 0. A gated edit is refused, above |
| a version that drops U11's F.Cu to 699 | emit refuses it by name: `BuckPourShort`, id `U11`, "no step of the pour ladder keeps every buck's copper at its junction screen's need; nearest: U11 on F.Cu 699 mm2 under 700 mm2" (mutant U11, F13: U11's F.Cu figure forced to 699 where the schematic reads it) |

**Cutting a join from the board file never reaches the join judge.** Earlier guards refuse each try first:
- an extra pour keep-out over a stitch: "the board's 2 pour keep-out(s), ["cut on F.Cu", "sense U32.1 on F.Cu"], are not the 1 its sense branches derive";
- the `F.Cu` zone's `min_thickness` raised to 3 mm: "zone `GND` on F.Cu: its fill is not the engine's solid fill";
- a fill put into the board: `BoardFilled`.

So the join judge is shown twice:
- **a unit test on saved fills** (`fill::tests::a_stitch_is_joined_only_inside_its_nets_f_cu_fill_as_saved`): inside joins; outside, on the edge, an island, another net or another layer is named;
- **a kit probe** (`probe-cut.patch`, reverted, never committed). It takes KiCad's real re-save inside `check drc` and removes the filled polygon that holds the first stitch. Unprobed: exit 0, `pass`, no finding. Probed: exit 1, `fail`, `StitchNotJoined`: "stitch via (80.125, 97.625) mm on `GND` is not joined on F.Cu in KiCad's fill".

**An unstitched board is unchanged.** main's binary was built from `b814bff5` in its own target dir and run beside this one. On each of these, `check drc`'s verdict JSON is equal key for key once the sandbox fields are left out, including `ran`, `findings` and `verdict`:
- `sentinel-01`;
- `sentinel-02-bench`;
- main's own Sentinel-03 board, whose keep-out is there but which has no stitch.

None of them gets a writable copy, `--save-board` or a read-back. The stitched board passes `check drc` in 5 s (main's board: 3 s).

### F10. The adversarial pass: the change review, by a fresh read-only reviewer

Change review: 2 findings (0 blocking), 3 hardening, 3 threat-model updates.
- **Medium: a stitch's join could be credited from the board's own `filled_polygon`** if KiCad exited accepted without rewriting the copy. Fixed: a stitched board whose copy carries any fill is refused before KiCad runs (`BoardFilled`), so a save KiCad did not make leaves no fill, and `unjoined` refuses it.
- **Medium: the finder's work was unbounded**, one board-sized buffer per stranded piece, plus a box scan and a `fits` per candidate. Fixed:
  - one buffer, cleared cell by cell;
  - candidates come from the piece's own cells, not its box;
  - at most `MAX_ITEMS` placements are tried on one board, so the finder's work is of `check`'s own order (`MAX_ITEMS` items against each other).

  A piece the bound cuts short gets no stitch. In the judge that fails closed: fewer derived, the board's extra refused.
- **Hardening, all three taken:**
  - the re-save is bound to the board's zones (`fill::matched`, as `check fill`);
  - `unjoined` credits no island;
  - the third (the plane-alone rule) is answered under F11.
- **Threat-model updates, for the gate audit:**
  - `check drc --spec` now reads routing and runs `connectivity` on a board with an `F.Cu` sense keep-out;
  - it reads KiCad's re-save of an arbitrary board when the board has stitches;
  - `extract` and `verify` accept a derived stitch with no fill measured, and only `check drc` credits its join.

### F11. The reduction pass (diff), by a fresh subagent

Reduction pass (diff): −13 net · 3 duplicates removed · 1 dead path removed · 0 protected kept · 3 findings below.
- **Removed, dead:** the "not joined on the plane alone" refusal. A derived stitch keeps clear of every track, and the plane's flood refuses a via it does not reach, so a via that passes "one of the board's stitches" is joined on the plane alone. The B.Cu-zone case the reviewer raised is the same: such a board has no plane, so it derives no stitch, and every one-layer via is refused as not one of the board's stitches.
- **Removed, duplicates:** three hand-written point-grown rects became `Rect::point(..).grow(..)`, and `segment_distance`'s cast closure became `f64_of`.
- **Found, kept:**
  - the judge's keep-out refusal is subsumed by derivation, but names a distinct plant;
  - "the F.Cu pour's net" is looked up twice (pour and judge). A helper would save about four lines;
  - the writer's first `stitches` call only skips the read-back on boards with none.
- **After the mutants (F13), by me:**
  - I removed the keep-out half of the judge's precondition, then **restored it** (`f846fe5e`, F13). The removal was after the change review, so it was unreviewed gate logic. It also changed the refusal on a board with an `F.Cu` pour and no `F.Cu` keep-out to "joined on the `GND` plane alone", which is false for a via met on B.Cu. A surviving mutant calls for a test, not a deletion;
  - two backing layers are labelled `belt-and-suspenders:`: the writer's judge filter, and `check drc`'s own connectivity refusal. That was my call, and the independent review found both wrong (F15). The writer's filter was reachable, and is now the finder's own judging, with no label. D2's stated reason was false, and its label now gives the true one.

### F12. What (a) moves in `ci/expect/` (mine, as ruled at 07:35Z; aet1325 told on the bus)

`ci/expect/s03-bound-fill.tsv`:
- the `a3` block, written from `check fill --rows` on the built board: six rows go, none is added, and the rest keep their order. The six are the islands the stitches join, `GND F.Cu`: 3.367 at (80.4, 97.2), 5.940 at (85.7, 90.7), 32.218 at (87.6, 78.6), 12.733 at (87.6, 71.8), 247.214 at (98.7, 58.9), and 58.357 at (113.2, 45.6);
- the `base` block: no byte moves. `--base-rows` on the built board writes it byte for byte;
- the header, by hand:
  - `a3`'s sha `1a1bad124c07bcf3` becomes `cc1fcd8d991f9c5e`, with "its stitch vias in it (AET-WO-4427 (a))";
  - the row sums "709.915 and 1092.916" become "709.915 and 733.087";
  - `a3`'s "147 island(s), 1092.913 mm2" becomes "141 island(s), 733.085 mm2", adding "of which 6 stitch vias join 6, 359.829 mm2 (…; before it, 147 and 1092.913)";
  - two lines are rewrapped.

`ci/expect/sentinel-03.json`, by hand, as its `about` requires. Both windows, U30 and U31.B:
- `bounds_microohms.tap` 27199 → 27204;
- `ground.bound_microvolts` 44073 → 44078;
- `bottom_microvolts` "3205325" → "3205320".

U31.B's leg only:
- `ground.bound_microohms` 26367 → 26373;
- `ground.drop_microvolts` 129568 → 129597;
- the credit's "129.568 mV, together 236.666 mV" → "129.597 mV, together 236.695 mV", in the window's `leg.credit` and in `fab_out.credits`.

`extract.supplies`, missed in my first re-pin and found by the full suite (`via_ring_tier1`):
- `VDD_3V3`'s `drop_bound_microvolts` 70219 → 70228;
- `VDD_3V3_RF`'s 96550 → 96553.

The full run's own `extract` on the built board had them (`f-a/x.json`). I checked only what `ci/s03-expect.py` reads, and it doesn't read the supplies' bounds; `via_ring_tier1` alone compares them. Owned.

Outside `ci/expect/`, one test constant moves the same way: `fanout_tier1`'s `COPPER`, the digest of Sentinel-03's routed tracks and vias as read back. It goes from `5e025b56…` to `d42ed64b…`, because the board now carries its stitch vias.

Every verdict is unchanged (pass). **a.6 predicted no move: scored a miss.** The architect ruled at 11:15Z that the re-pin stands with its cause named. The cause, measured by a probe that calls `supply::supplies` at the extract's own 400 iterations (kit `4427/probe-b`, under the lock). On each board, the probe reproduces the pinned figures it prints exactly: stitched 70228/96553, tap 27204, ground 44078; main's board 70219/96550, 27199, 44073. The first probe didn't print U31.B's ground leg (26367 → 26373 µΩ, 129568 → 129597 µV), the largest µV move here. I first said it reproduced every pinned figure, which was wrong, and I corrected it on the bus. A second probe (`4427/probe-c`) prints it, below.

- **Which nets moved.** The largest move is on VDD_3V3, not GND. Every one of the 16 VDD_3V3 supply-pin bounds rises, each by 3–12 µΩ (pin 6 29976 → 29988, pin 17 33117 → 33129, pin 108 29855 → 29858, pin 144 30072 → 30082). (My 10:4xZ bus note said 5–12; pin 108 moves 3.) The GND returns rise by 0–2 µΩ: VDD_3V3's ten move 0 or 1, VDD_3V3_RF's two move 2. Then come the RF windows' shared `tap` and `ground` (+5) and U31.B's ground leg (+6). VDD_3V3_RF's own supply pin doesn't move (107205). The supplies' drops move with their legs: +9 and +3 µV.
- **Why six stitch vias move them, and upward.** A stitch via is drilled through the whole stack, not just the two layers it joins. In2.Cu is Sentinel-03's VDD_3V3 plane. There each stitch is another net's via, so it is a knockout (`supply.rs:839`, `v.net != net`) of radius `knockout_raw(600 µm)` = 515 µm, with the fill's opening ring around it. KiCad's fill clears the same antipad. Six new holes in the 3V3 plane remove copper from the regulator-to-load path. Less copper can only raise a resistance (Rayleigh), so the bound rises, toward caution. On In1.Cu, the GND plane, each stitch's junction region replaces sheet cells (`supply.rs:922-926`) with a junction priced at the worst hole position. Most GND bounds move 0–2 µΩ, but one stitch moves the RF windows' `tap` (a GND bound, `one(gnd, ret_pad, tp)`) by +5 µΩ, so a small hole near a pad still moves its bound. (The commit message for `e22fae2d` says "GND moves 0-2": this corrects it.) The stitch's `F.Cu` island isn't modelled copper. Physically it is a DC dead end: its barrel carries no current, so it adds no parallel path to offset either.
- **The size fits.** An insulating hole of radius a in a sheet of resistance Rs, where the current spreads over a width W, adds about 2πa²·Rs/W² (the dilute limit, σ_eff = σ(1 − 2f)). With ρ at 125 °C and the model's 1.181 factor (2.88e-8 Ω·m) and the plane's 15 µm minimum, Rs = 1.92 mΩ/sq. At a = 515 µm, one hole adds 32 µΩ where the current runs 10 mm wide, and 3.5 µΩ at 30 mm wide. The measured 3–12 µΩ across six holes, most of them off the main path, falls in that range. A via's own resistance is not the measure: its barrel is about 2.7 mΩ (300 µm drill, 18 µm plating, 1.6 mm), but here it carries no DC current.
- **Which stitch moves which bound.** The probe was run again on the stitched board less each stitch, one at a time. Within ±2 of rounding, the six shares add up to the totals:
  - VDD_3V3's rise comes from the three stitches on the x ≈ 85 mm column: (84.625, 89.75) 0–5 µΩ per pin; (86.625, 75.375) 2–7; (85.625, 71) 1–3; and (91.25, 51) at most 1;
  - the RF windows' moves all come from (110.625, 41.875): the GND returns +2, the tap and ground +5, and the drop +3 µV. VDD_3V3_RF's own pin doesn't move. This is the GND side, the junction cells on In1.Cu;
  - (80.125, 97.625) moves none of the bounds the first probe prints. It is near U31, so the second probe tests it on U31.B's ground leg.
- **U31.B's ground leg, by the second probe** (`4427/probe-c`, 12:16–13:32Z, under the lock). It prints each window's ground leg and runs the stitched board less each of the three stitches nearest the leg:
  - it reproduces the pinned figures on both boards: U30.9 → U31.7 at 4,914 mA, 26373 µΩ / 129597 µV stitched, and 26367 / 129568 on main's board;
  - (80.125, 97.625) carries 1 µΩ, (84.625, 89.75) 3 µΩ and (110.625, 41.875) 2 µΩ, so the three make the whole +6. In µV the shares are 4 + 14 + 9 = 27 against +29, within rounding at 4,914 mA. The other three stitches weren't run alone; the sum leaves them 0 within rounding;
  - the cause is the GND plane's: the leg is a GND bound on In1.Cu, from U30's tapped pad to U31's ground pad, and each of the three stitches puts its junction region, its drilled hole in the plane, into the plane between them;
  - so the first probe's "(80.125, 97.625) moves nothing" held only for the bounds it printed. On the leg it moves 1 µΩ.
- **Not run:** the same probe at 4,000 iterations, which would show how much of the move is the solver. The cause was ruled named at 11:15Z, so I stopped that run when it started (12:11Z), to free the lock.
Step 0's probe moved the same fields by 7–34 µΩ/µV. It was not probed: the mechanism is likely the same, but I haven't measured it. a.6 predicted no move, missed then and missed again here. The lesson for the next prediction: any new through via of one net moves every other net's plane bounds, toward caution. `ci/s03-expect.py` passes `windows`, `verify` and `fab` on the built board against the re-pinned file.

### F13. Mutants, one per guard this change adds

There are 24 mutants, one per guard (kit `mut-a.py`, four streams, each on its own copy of the workspace, in the image under the lock). Each is run against the suites the guard lives in: `aethelgard-eda`'s tests, and the tier-1 stitch test. The first run, on `b5be733b`, killed 11. I added plants for the survivors that a plant can reach (below), and reran those plus the three judge mutants on the tree committed as `80d0e532`. All 9 were killed, and the clean tier-1 test passed in 143 s. J5 is killed by a unit test added after that (below).

**Killed (17):**
- the judge: J1 (a stitch off the pour's net), J2 (in a keep-out), J4 (not one of the derived), J5 (the precondition's keep-out half). J5 is killed by `route::tests::a_one_layer_via_on_a_poured_board_with_no_keep_out_is_refused_as_before`, an `F.Cu` pour with no keep-out and a ground via met on B.Cu. Under the mutant it is refused as "joined on the `GND` plane alone", which is false; on the head it is refused as before (run on the host, both ways);
- the finder:
  - P1 (the stranded-by-keep-out test);
  - P11 (judged vias set aside);
  - P2b (the depth break), P3 (the plane's reach): both by the new plane plant;
  - P7 (every track), P8 (courtyards), P10 (inner via keep-outs): each by its new plant;
- the writer gate W2;
- `unjoined`: F1 (`In`, not `On`), F2 (`F.Cu` only), F3 (islands credit nothing);
- `check drc`: D1 (`BoardFilled`), by the new filled-board plant;
- the U11 plant (F9).

**The new plants** are in the tier-1 stitch test, on the bound board as read. Each is put at the stitch the finder finds, (81.875, 51):
- a B.Cu track of another net through it;
- a courtyard 0.4 mm square around it;
- an inner via keep-out on the plane;
- the plane's zone cut to reach only the grid point a pitch above it. That point is inside the piece but shallower than the via's radius, and the piece must then get no stitch.

`check drc` on the stitched board with a filled polygon in its `F.Cu` `GND` zone must give exit 3, `BoardFilled`.

**Survived (7), each with its reason:**
- **P4, P5 and P9: equivalent within the raster's half cell.** These are the clearance checks to vias, to array vias and to drilled pads. Every via, array via and drilled pad of another net is blocked in the `F.Cu` raster with the fill's margin (clearance, at least 202.5 µm, plus half a cell's diagonal). One of the pour's own net within its radius plus 212.5 µm of a piece joins the piece. So a point at depth ≥ r is clear of each by construction, and no plant reaches these checks. The writer's judge filter backs them (`route::check`).
- **P6, earlier stitches: no plant.** Two stitches stand in different pieces. Pieces are separated in the raster by a keep-out box (a track's width plus twice the clearance) or by another net's copper with its margin on each side. Each stitch is at depth ≥ r in its piece, so two are at least 2r + 2c apart. The writer's filter judges each stitch alone, so a pair that was too close would be held by this separation only, not by a test.
- **P12, the trial cap.** At first I reasoned that it bounds work only, since no board here reaches 20,000 trials, and that it fails closed, giving fewer stitches. Superseded: the review asked for the cap to be reported and tested, and it is now killed (F15).
- **W1, the writer's judge filter.** I wrote "reachable only through a defect in the finder's own checks" and labelled it `belt-and-suspenders:`. That was wrong: the review reached it (B1, F15). It is replaced by the finder's own judging, and its mutant is killed.
- **D2, `check drc`'s own connectivity refusal.** It survives, and no board reaches it. My stated reason was false: there is no board with senses and no power tree, because sense branches come only from the power tree (`supervisor::bindings`), and `power_gate` runs the same `route::connectivity` first (`main.rs:1510-1513`). The comment now says that (F15).

### F14. Gates for (a)

All runs use the pinned tools image, under `capped-run` at 32 GiB and under the suite lock, one container at a time. The first block is the first full run, on `80d0e532`. The next blocks are on `faa27f06` and `089349fa`, the code before the independent review. The last block, at the end of F15, is on the final code, `f31987bb`.

**The first full suite, on `80d0e532`** (05:54–07:29Z): fmt and clippy were clean; 3,706 passed and 3 failed, all three mine:
- `reader_fence`: `BoardFilled`'s read of the prepared copy had no role. It now goes through `run::tool_file`;
- `via_ring_tier1`: the supplies' drop bounds, missed in my re-pin (F12). They are re-pinned;
- `fanout_tier1`: Sentinel-03's copper digest (F12), updated.

A rerun of just those binaries on the fix was green. It was not the whole suite, and I wrongly posted it on the bus as "green on the final head" (corrected there). Since then, J5's precondition has been restored with its unit test (`f846fe5e`, F11 and F13), and main `2305a460` has been merged (`faa27f06`).

**The board, on `faa27f06`** (`final-a.sh`, 07:59–08:26Z):
- main `2305a460` built from its own tree emits every example. `invalid-zero-domain` and `sentinel-02-bench-hse8` exit 2, as on main; the rest exit 0. The head emits the same list, with the same exits. `check drc` exits 0 on every emitted board;
- the examples' hash list, against main's, moves only `sentinel-03.kicad_pcb`: `1a1bad12…` → `cc1fcd8d…`;
- on Sentinel-03:
  - `check fill` 0;
  - `--expect` against the committed `ci/expect/s03-bound-fill.tsv` 0;
  - `extract` 0 (1,084 s);
  - `verify` 0 (1,316 s);
- `check drc`'s plants (F9):
  - stitched, pass;
  - a join cut by a keep-out, `BoardUnreadable`;
  - a thin fill, `BoardUnreadable`;
  - a moved stitch, `NetLabelsDisagree`;
  - a filled board, `BoardFilled`;
- main's board passes;
- `check drc` under main's binary and this one gives the same report on Sentinel-01, Sentinel-02-bench and main's Sentinel-03, less sandbox, input and tool;
- on the host, `ci/s03-expect.py` passes `windows`, `verify` and `fab` on these outputs against the re-pinned file. The engine's figures are main's, U11's F.Cu among them (1597 / 3181 / 3437 mm²).

**The whole suite, on `089349fa`** (08:27–10:11Z), the board's code plus a FEEDBACK-only commit:
- `cargo fmt --all -- --check`: clean;
- `cargo clippy --locked --offline --workspace --all-targets -- -D warnings`: clean;
- `cargo test --locked --offline --workspace --no-fail-fast`: 3,735 passed, 0 failed, 0 ignored, 208 binaries, 6,246 s.

**On the host, after the merge:**
- `ci/test-shard.sh` 194 PASS, exit 0;
- `ci/test-route.sh` 105 PASS, exit 0.

No test binary is added: the stitch test grows. Each binary it touches stays under its weight: `readiness_tier1` 147 s against 462.9 s, `via_ring_tier1` 1,183 s against 1,850.6 s, and `fanout_tier1` 130 s against 275.4 s and 448 s. I concluded that no `ci/test-weights.tsv` row was needed. **That was wrong** (F16): I checked only the binaries the change touches, not every binary that emits a board with sense branches, and CI's time guard tripped on one of those.

The commit after `089349fa` changes FEEDBACK only.

**A lock slip, owned.** I stopped the probe's task at 12:11Z. Stopping it released the lock, but the container kept running, and another builder's container started beside it. I found it and stopped it by its id 45 s later. Next time I stop the container first, then the task.

### F15. The independent review (13:00Z) and its fix

The ruling, verbatim in its parts:
- "**B1 (blocking): W1 can be reached, so its label is false and a stitch can be dropped silently.**" `fits` measured round distance against the `F.Cu` raster only. The judge refuses a stitch whose bounding square overlaps a keep-out box on any layer.
- "**Ruled fix:** 1. `fits` uses the judge's own keep-out test, square on every layer: one function, called from both. 2. W1 is relabelled as a real guard, with its reachable reasons named … 3. When W1 drops a candidate, try the next point that fits. If none fits, the dropped piece is reported in `emit`'s output (its area and position), not silent. 4. Commit the reviewer's input as a plant, with a mutant that removes W1."
- "`MAX_ITEMS`: … When it's hit, record it in `emit`'s output, and add a test that kills P12." "D2: … Fix the comment and F13." "Nit: `depth` stops at r … Fix the doc, or make it the deepest."

**What I built:**
1. **One keep-out test.** `route::sense::stands_in`: the via's square against every branch's boxes, on every layer. The judge refuses by it, and `fits` keeps clear by it.
2. **W1 moved into the finder,** where it guards in fact. The judge derives the stitches by the finder and refuses any other ("not one of the board's stitches"). So a next point picked in the writer would be refused, and the retry has to be in the derivation that both share.
   - For each point that fits, the finder runs the judges themselves on the board with the stitches before it: `route::check`, and `connectivity` with those stitches given (`route::connectivity_given`, the same judge minus the derivation, so there's no recursion).
   - A refused point gives way to the next.
   - The reachable reasons are named at the site. `fits` measures round, on `F.Cu`'s raster. It does not see a part's keep-out on an outer layer, another net's pad on `B.Cu`, or a plane the via's hole cuts (`In2.Cu`'s `VDD_3V3` around a ground stitch).
   - The writer's filter is gone. The finder's stitches are judged already, on the same read-back board.
3. **Two passes.** The first puts each piece's first fitting point. If the judges accept that set whole, it stands, because a judge that accepts a set accepts every non-empty subset of it. The reason is given per judge in a comment at the site (the architect asked for it at 13:55Z): `check` judges items alone and in pairs; a stitch is a hole only in other nets' planes, so removing it only adds fill; on its own plane it is a seed, not a cut; it joins no track; and the stitch rules are per stitch. The "non-empty" matters, because `connectivity` refuses a plane that reaches no via; every set the second pass judges holds the point it tries. Otherwise the second pass judges each point in turn. So a board the judges accept costs one call of each, as W1 did.
4. **Reported, not silent.** `pour::stitching` returns the stitches; each piece whose every fitting point was refused, with where it starts and its area; and whether a bound was hit. The bounds are `MAX_ITEMS` placements and `MAX_JUDGED` = 64 calls of the judges. `emit` notes them on the board it wrote (`pour::stitch_notes`, read back as the judge reads it): `StitchRefused: the F.Cu pour's piece from (x, y) mm, a mm2, gets no stitch …` and `StitchCapped: …`. A board with no sense branch reads nothing more.
5. **D2's comment** now gives the true reason (F13). **The `depth` doc** and F8 say "first at least r deep", not "deepest". The behaviour is unchanged, so no point moves.

**Plants** (`pour.rs` tests, on the reviewer's board as described: 20 mm, 4 layers, `GND` poured on `F.Cu` and planed on In1, U32.1's branch from (7, 6) to U30.9 at (18, 6) with stubs at x = 10 and 16, and a `B.Cu` leg from a via at (16, 9) bending at the stitch plus 0.8 of its clearance on each axis):
- **On the head before the fix** (`e22fae2d`), the finder put (11, 1), and `connectivity` refused it: "stitch via (11000000, 1000000) stands in the pour keep-out `sense U32.1`". So W1 dropped it, and the piece stayed an island with no word. I ran this before the fix.
- **After the fix,** the stitch is at (10.875, 1.75). The judges accept it, nothing is refused, and the cap is not hit.
- A `B.Cu` via keep-out on (11, 1) alone, which `fits` doesn't test: the next point is taken.
- A `B.Cu` via keep-out over the whole piece: no stitch, and the piece is reported with its start and area, as the `StitchRefused` note.
- Zero placements, then zero calls of the judges: no stitch, `capped`, and the `StitchCapped` note.
- **The In2 cut** (the architect's 13:55Z ruling): the reviewer's board with `VDD_3V3` planed on In2.Cu. Its via at (13, 2.5) is reached only along a 1.5 mm neck through (11, 1). A stitch at (11, 1) passes `route::check`, and `connectivity` refuses it: "the In2.Cu plane of VDD_3V3 does not reach via (13000000, 2500000)". The finder takes (13.75, 1), which the judges accept.

**Mutants** (kit `mut-b/mut.py`, each on a fresh copy, against `aethelgard-eda`'s `pour::` and `route::` tests, one stream, in a capped scope): 14 mutants. The first run killed 11. With the In2 plant added, the finder's `connectivity` half is killed too: 12 killed, 2 survived.
- **Killed:**
  - the shared test made `F.Cu`-only;
  - W1 (the finder's judges removed);
  - its `check` half;
  - the whole-set shortcut;
  - giving way to the next point;
  - the refused report;
  - each bound's `capped`;
  - the judges' bound itself;
  - each note.
- **Survived:**
  - **The shared test removed from `fits`.** Equivalent: the judges in the loop refuse the same point, and the same next point is taken. It saves judge calls; it does not change a stitch.
  - (Killed on the rerun: the finder's `connectivity` half, by the In2 plant.)
  - **`emit`'s wiring of the notes.** No example board gives a note, and `notes_of` is tested. It is the one untested line, ruled (c) at 14:35Z, with a specification fixture to follow as its own work order (B6).

**Byte identity, predicted and checked.** Sentinel-03's six stitches already passed the judge's square test (drc 0), so the fix should leave every board as it was. On the host, the head's `emit` writes `sentinel-03.kicad_pcb` as `cc1fcd8d…`, the same bytes, with the same notes: no stitch note. The other boards have no sense branch, so the finder returns at once. The container gates are in F14.

**The gates on the final code, `f31987bb`** (pinned image, `capped-run` at 32 GiB, under the suite lock, one container at a time):
- the whole suite (14:33–16:08Z):
  - `cargo fmt --all -- --check`: clean;
  - `cargo clippy --locked --offline --workspace --all-targets -- -D warnings`: clean;
  - `cargo test --locked --offline --workspace --no-fail-fast`: 3,740 passed, 0 failed, 0 ignored, 208 binaries, 5,668 s;
- `final-a.sh` (16:08–16:34Z), each figure as on `faa27f06`:
  - main `2305a460` and the head emit the same list, with the same exits;
  - `check drc` exits 0 on every emitted board;
  - the hash list moves only `sentinel-03.kicad_pcb`, `1a1bad12…` → `cc1fcd8d…`;
  - on Sentinel-03, `check fill` 0, `--expect` 0, `extract` 0 (1,069 s), `verify` 0 (1,297 s);
  - the drc plants give the same names (stitched, pass; cut and thin, `BoardUnreadable`; moved, `NetLabelsDisagree`; filled, `BoardFilled`), and main's board passes;
  - `check drc` under main's binary and this one gives the same report on Sentinel-01, Sentinel-02-bench and main's Sentinel-03;
- on the host, after the B1 fix:
  - `aethelgard-eda`'s tests are green;
  - clippy `-D warnings` is clean on eda and cli, and so is fmt;
  - `ci/test-shard.sh` 194 PASS and `ci/test-route.sh` 105 PASS.

  `f31987bb` adds only the In2 test and a comment to that code.

No path in `ci/expect/` moves beyond F12's. The `tools` time guard is F16.

### F16. CI's `tools` job: the shard time guard, tripped by the stitching's cost

The architect found it on #566 at 15:55Z: run 52106865197, `e22fae2d`, the step "the tier-2 canary, and the guard across the shards". Every test passed: 3,988 passed, and tier 2's 235 met its floor of 226. `ci/shard.sh aggregate` refused one unit: "block tests/outline_tier1.rs (part a_turned_imu_is_compacted_whole_with_its_keepouts_inside_the_bound): 1423.8 s against its row of 711 s (over 1422.0)". That test emits four boards with sense branches.

**Per-unit times**, the PR run against two green main runs (52077741452 and 52074303757, same units):

| | main runs | PR run |
|---|---|---|
| suite total | 23,918 and 25,775 s | 26,956 s |
| that unit | 717 and 1,018 s | 1,424 s |
| board_tier2 `each_size_sample…` | 876 and 1,075 s | 1,367 s |
| neck_tier1 `sentinel_03_draws…` | 161 and 207 s | 335 s |

Runners vary by up to 40 % from one main run to the next, but the boards with sense branches ran longer on the PR every time.

**Measured**, Sentinel-03's release `emit` on the Furnace host, interleaved, two runs each (wall / user s):

| build | wall | user | board |
|---|---|---|---|
| merge base `2305a460` | 60.7 and 62.4 | 190 and 196 | `1a1bad12` |
| `e22fae2d` | 79.6 and 83.1 | 273 and 287 | |
| `f31987bb` | 78.5 and 78.7 | 239 and 239 | `cc1fcd8d` |
| `f31987bb` without `stitch_notes` | 76.3 and 78.5 | 231 and 236 | |

In the container, `final-a`'s s03 emit took 82 s on main and 102 s on the head. So the stitching costs about 28 % of a sense board's emit. The B1 fix costs less than the filter it replaced, and `emit`'s notes cost 1–2 s.

**Where it goes**, from a timing probe that is not committed: one s03 emit calls the finder 67 times, for 35.6 s of thread time at 0.2–0.8 s a call. Most of each call is pass 0's whole-set judge. The writer (`pcb.rs` `write_placed_at`) calls the finder twice per board it writes, 33 writes in all:
- once on the in-memory board, only to decide whether to read the board back;
- once on the board read back.

The judge's own derivation in `connectivity` is almost never reached.

**The remedy, ruled (ii) at 2026-12-28T16:20Z** ("it removes duplicated work, and its bytes are unchanged by construction. It's a reduction"). The other options were:
- (i) weights only, a refit raising 145 rows and 6 blocks from one run of the PR's own slower code;
- (iii) as is, with the weights in a follow-up.

**Built (`e1f270b0`):**
- The writer reads its board back when the board can carry a stitch at all: it has sense branches and an `F.Cu` pour. This is `pour::may_stitch`, the test `stitch_notes` already made, now one function both call.
- It then runs the finder once, on the board read back. With no stitch found, the board is written as it was.
- **Bytes.** Wherever the old in-memory call found a stitch, the board is the same. Where it found none and the board read back would strand a piece, the old board lacked a stitch the judge derives, and drc would have refused it.
- **Measured:**
  - Sentinel-03 stays `cc1fcd8d…`, with the same four notes;
  - its release emit on the host, interleaved, took 59.0 and 59.3 s on the merge base and 73.0 and 74.2 s here (user 185 and 187 s; 218 and 221 s). Before, it was 78.5 and 78.7 s;
  - so the stitching now costs about 24 % of the wall time, down from 28 %, and 17 % of the user time, down from 23 %. What remains is one finder call and one read-back per board written.
- **`emit`'s notes stay as they were.** Taking them from the writer's call would thread a value through `write_placed_at`'s six callers to the rung `emit` keeps. That isn't clean, and the notes cost 1–2 s once per emit.
- **Mutants:**
  - `may_stitch` forced false: killed by `readiness_tier1` `the_bound_board_stitches_its_stranded_ground_and_a_planted_stitch_is_refused_by_name`;
  - forced true: equivalent, since it only reads back a board on which the finder returns at once.

**Gates on `e1f270b0`** (pinned image, `capped-run` at 32 GiB, under the suite lock, one container at a time):
- the whole suite (12-28 16:24–17:55Z): fmt and clippy clean; 3,740 passed, 0 failed, 0 ignored, 208 binaries, 5,469 s;
- `final-a.sh` (17:55–18:21Z): every line as on `f31987bb` but the timings:
  - the same list and exits;
  - `check drc` 0 on every board;
  - only `sentinel-03.kicad_pcb` moves, `1a1bad12…` → `cc1fcd8d…`;
  - `check fill`, `--expect`, `extract` (1,073 s) and `verify` (1,303 s) all 0;
  - the drc plants give the same names, and the reports match main's;
  - the s03 emit in the container took 80 s on main and 100 s on the head.

## Next (after (a))

Nothing further is ruled for 4427. B1–B3 (Backlog) are proposals.

- **§7, ruled at 11:15Z:** the re-pin stands, with its cause named in F12. a.6 is scored a miss.
- **The independent review (13:00Z):** B1 and the three small items are fixed (F15). Its two FEEDBACK rows are B4 and B5 in the Backlog.
- **CI's time guard (F16):** remedy (ii) is built and gated. If the guard still trips on `a_turned_imu…`, one weights row for that unit alone, refit from that green run's artifacts, rides a follow-up push, after I tell the architect.
