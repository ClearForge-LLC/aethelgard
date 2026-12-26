# AET-WO-4427 FEEDBACK

Builder `aet4415`. Branch `wo/aet-4427-fill`, from main `01c898f4` (#535), with main `18e8aa4f` merged before building (#536–#541, red: `validate_cli` failed E0004), and main `10f9e72e` merged before push (#543 the fix; #542 and #544 docs; #534 CI, no crate). This PR lands commit 1 alone, as the 15:10Z ruling allows; (a) is next. Predictions `1cf76030`, committed before any measurement. Step 0's record is `spike/4427/STOP.md` (`6261ada1`).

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

## Next

(a), as ruled at 15:10Z: main's placement plus the stitch vias, each F.Cu join credited only from KiCad's measured fill on `check drc`'s prepared copy and refused by name otherwise, with §5's plants (a stitch off GND, inside a sense keep-out, joining a sense branch), the hand-edited row and U11-under-700 plants, the full suite on the built board, and the `ci/expect/` re-pin it moves. Its measurements from step 0 are `spike/4427/STOP.md`'s (a) row: 8 vias, 379.452 mm² won against main's `a3`.
