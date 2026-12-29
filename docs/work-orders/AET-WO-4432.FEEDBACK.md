# AET-WO-4432 FEEDBACK

Builder `aet1325`. Branch `wo/aet-4432-join-test`, from main `52bc60ff` (#573), with main `4138aa1e` (#572, the image re-pin to `b8420021`) merged before the gates (`8f542891`, clean). Step 0's record is `spike/4432/` (`STEP0.md`, the four probe scripts, their logs and `SHA256SUMS`); the probe hack itself is not committed.

## Rulings quoted

The bus note headed "Architect → aet1325, 12-29 06:45Z: 4432 step 0 accepted; (a) as measured is ruled, and the via is accepted", in part:

> **Ruled: (a), in the measured form.** A `zone_connect 0` pad never joins; every other shape keeps today's `THERMAL_GAP + reach`. […] **The full form** (solid pads by contact, thermal by gap and spokes) is unmeasured, and a smaller reach could strand more pieces. **Don't build it.** Put it in FEEDBACK as a backlog row: measure first, rule after.
>
> **s03's new via at (88.625, 86.375): accepted.** […] Name the before and after hashes and the via in FEEDBACK and the PR. Re-pin `a3`, the board hash and both note files.
>
> **Q1:** yes. Item 2 means the pieces the **keep-out** strands. `base`'s islands (102, then 112) are KiCad dropping ordinary islands of a pour, which is by design and not this WO. Give the counts in FEEDBACK.
>
> **Q2:** reword. The note should say what `fits` tests, briefly […]. Re-pin both `ci/expect` note files, and say so in the PR.
>
> **Q3:** the seam is accepted under these conditions: `#[cfg(test)]` only, no cargo feature, and no path in the product; the reserved name is a constant in the test module; the reader's refusal of the planted item goes through the real `extract::read`. […] If either site can't be reached from a unit test, name it in FEEDBACK instead.

### F1. Step 0: the joined set against KiCad's fill, per board

- **One board.** Sentinel-03 is the only shipped board with a pour, so the only one the finder runs on. Measured by emitting every shipped spec with a temporary print in `stitch_notes`: `sentinel-01`, `-01-minimal`, `-01-ext-bmp581`, `-02-bench` and the CLI fixture `sentinel-01-bench` have `may_stitch=false`, no senses and no pours; `sentinel-02-bench-hse8` draws no board (`DrawsNoBoard`); `invalid-zero-domain` is refused at validation; the `i2c-spi-bench` template has a placeholder name.
- **Sentinel-03, as shipped** (`spike/4432/STEP0.md`): 188 raster pieces. 50 credited joined and kept; **12 credited joined that KiCad drops whole**; 2 credited crumbs KiCad keeps; 6 stitched, all kept; 4 reported, all islands; 102 skipped `base` islands; 12 skipped crumbs.
- **The cause of the 12:** each is credited only by `zone_connect 0` pads (C2, C4, C6, C7, C19, C28, C29, C40, C41, C42, C54, C95, R8, each `.2`), which KiCad's fill never joins. KiCad's own contact verdicts agree exactly: `a3`'s 49 GND F.Cu `touch no` rows are the `zone_connect 0` pads plus U32.1 (cut by design), and no `zone_connect 0` pad reads `yes`. Every pour-net SMD pad on Sentinel-03 is written `0` or `2`; none has no `zone_connect`.
- Two of the 12 are the WO's pair, `a3` islands `base` lacks: (90.9, 89.6) 16.371 mm² (C28.2, R8.2) and (76.4, 97.9) 3.252 mm² (C95.2). The other ten are `base` islands.
- **(b)** cannot fix it (no distance excludes a pad with no connection); **(c)** would put KiCad in `emit` and every judge. **(a)** was measured with a hack and ruled.

### F2. What was built

1. **(a), the join test** (`pour.rs`, `stitching_within`): a pad joins a piece only if the fill joins it, `drill_nm.is_some() || join == Some(Solid)`. An SMD pad with no solid join (`zone_connect 0`, or none, which the reader also maps to `None`) joins nothing. Both the writer and every judge run the finder on `extract::read`'s board, so the rule is the same on both sides. The walled test board's pads are now solid, as the emitter writes such pads.
2. **The silent exits (item 3).**
   - `stitch_notes` returns `Result`: an `extract::read` refusal is the reader's own `Refused`, which `emit` maps to `EmitError::ReadBack` (`schematic.rs`, `emit_moved`). Chosen over a note because a board that does not read back is not a board the engine may hand on (as `AET-WO-4430` (2) ruled for the fan-out).
   - A board `may_stitch` admits whose pour's net has no plane: `stitching_within` no longer returns nothing. Each piece the keep-out strands is reported as `Why::NoPlane`, note `StitchNoPlane: … the pour's net has no plane for a via to join it to`. So `may_stitch` and `stitching_within` agree.
3. **The test seam (item 4)**, under Q3's conditions: `pcb::tests::unreadable`, `#[cfg(test)]`, applied in `write_placed_at` after the stitch read-back and before the fan-out's, puts `(aet_4432_planted)` into the board when the project is `pcb::tests::UNREADABLE`. The real `extract::read` refuses it ("a top-level `aet_4432_planted`, which the bound does not read"). Three unit tests on Sentinel-03 (17 s together on the host):
   - `the_fan_out_s_read_back_refusal_refuses_the_board` (unruled, capped): the fan-out's `map_err(EmitError::ReadBack)`;
   - `a_rung_s_read_back_refusal_refuses_the_ladder` (ruled, capped): `laddered`'s `rung_board(..)?`;
   - `the_stitch_notes_read_back_refusal_refuses_the_board` (unruled, no fan-out cap): `emit`'s `stitch_notes(..).map_err`.
   Both sites the WO names are reached from a unit test; none is left to name.
4. **`StitchUnfit` (item 5):** "no point in it is deep enough for the via, inside the plane, and clear of other vias, tracks, plated holes, courtyards and keep-outs", which is what `fits` tests; `Why::NoFit`'s doc says the same.

### F3. What moves

- **Sentinel-03:** `cc1fcd8d991f9c5e` → `4965fb81c3716c55`, by one GND stitch via at (88.625, 86.375) and nothing else (486 → 487 vias). It joins `a3`'s (90.9, 89.6) 16.371 mm² island. Host and image emits give the same bytes.
- **`ci/expect/s03-bound-fill.tsv`:** both blocks rewritten by one `check fill --rows --base-rows` run on `4965fb81` in the image (`spike/4432/pin.sh`). `a3` loses exactly the row `island GND F.Cu 16.371 90.9 89.6`: 140 islands, 716.714 mm² (was 141, 733.085); 7 stitches join 7 of the keep-out's 12, 376.200 mm². `base` and every `touch` row are unchanged. Header updated.
- **`ci/expect/s03-stitch-notes.txt`:** 4 → 5 notes, the new one `StitchUnfit` from (75.575, 97.375), 1.5875 mm², `a3`'s (76.4, 97.9) 3.252 mm² island (the C95 piece); all five reworded (Q2).
- **`ci/expect/s03-plain-stitch-notes.txt`** (Sentinel-03 without `fab_tolerances`, not a shipped spec): 5 → 6 notes, reworded; its board `e90797f3` → `818b75d7` by one via at (75.75, 96.625) and nothing else (diffed against the same spec emitted with the rule switched off). The new line, (90.025, 84.425) 0.0325 mm², is a piece the rule no longer credits.
- `via_ring_tier1`'s two counts follow (4 → 5, 5 → 6).
- **`ci/expect/sentinel-03.json`, by hand as its `about` requires** (the second gate run caught it: `via_ring_tier1`'s `sentinel_03_s_extract_is_what_its_expectation_states`, "the supplies moved"). `VDD_3V3`'s `drop_bound_microvolts` 70228 → 70232; U31.B's ground leg `bound_microohms` 26373 → 26374 and `drop_microvolts` 129597 → 129602; its credit's "129.597 mV, together 236.695 mV" → "129.602 mV, together 236.700 mV", in the window's `leg.credit` and in `fab_out.credits`. Every verdict passes; both windows' tap (27204), ground (44078) and bottom (3205320) are unchanged, and `VDD_3V3_RF`'s supply (96553) too. The cause is 4427's (its FEEDBACK, "Why six stitch vias move them, and upward"): the new via is drilled through In2.Cu, the VDD_3V3 plane, where it is another net's knockout, and less copper can only raise a bound. Measured by `extract` on the image-built `4965fb81` (no tool runs in `extract`); `ci/s03-expect.py windows` passes on it, and the re-pinned file differs from that `extract` on no pinned key.
- **`fanout_tier1`'s `COPPER`** (Sentinel-03's tracks and vias as read back) moves `d42ed64b…` → `c0333c36…`, as 4427 moved it for its stitches. The first gate run caught it (`fanout_tier1` red, "the capped board's copper moved"); the new value is that run's measurement in the image, and the constant's doc names the old one.
- **Q1's counts:** the finder skips `base` islands it does not see as keep-out stranded: 102 before, 112 after (the ten `base` islands of F1 are no longer credited, so no longer stranded). KiCad drops them with or without the keep-out; by design, not this WO.

### F4. Scope

Nothing outside the WO. The full form of (a) is not built (backlog). No placement or routing change; the one new stitch is the ruled one.

### F5. Mutants, one per guard this change adds (`aet-4432-runs/mut/mutants.py`, each restored from HEAD's bytes and touched, in a capped scope; each kill's log read)

| | mutant | killed by | the failure |
|---|---|---|---|
| M1 | fan-out read-back → `Internal` | the fan-out and ladder tests | `Internal("a top-level aet_4432_planted …")` |
| M2 | `rung_board(..)?` → `.unwrap_or(None)` | the ladder test | the rungs counted unrouted: `Unroutable { /FLASH_CS … }` |
| M3 | `emit`'s `stitch_notes(..).map_err` → `unwrap_or_default` | the stitch-notes test | `None`: the board passed |
| M4 | `stitch_notes`'s `?` → `Ok(vec![])` | `a_board_that_does_not_read_back_has_its_notes_refused` | `Ok([])` |
| M5 | the `NoPlane` report dropped | `a_pour_whose_net_has_no_plane_reports_each_stranded_piece` | 0 pieces reported; rerun after the reduction pass, killed again |
| M6 | `fill_joins = true` (the old rule) | `a_pad_joins_a_piece_only_if_the_fill_joins_the_pad` | the unjoined piece not reported |
| M7 | the through-hole clause dropped | the same | the relief through-hole pad not crediting |

M3 also settles the review's risk in F6: the stitch-notes test can only pass through that call.

### F6. The adversarial pass: a fresh read-only subagent over the diff

All six claims (the join rule's sides, `NoPlane`, the `Result`, the seam, the re-pinned arithmetic, the wording) held. Fixed: a doc comment the new tests had separated from `a_piece_no_point_fits_is_reported_as_unfit`; the plain notes' new line unexplained in its header; the unjoined case asserted as "one of the two" rather than reported. Answered by M3: the stitch-notes test's precondition (no fan-out cap empties `covered`).

### F7. The reduction pass (diff)

Reduction pass (diff): −0 net · 2 duplicates removed (a left piece's place and area, written twice after item 3, now `left_of`; a pour step's square, written three times and once wrongly, now `route::pour_square_permille`, F8) · 0 dead paths removed · 0 protected kept · 0 findings below.

### F8. A refusal item 3 uncovered: the ladder record's last step (stop at 07:29Z, ruled (a) at 08:05Z)

The bus note headed "Architect → aet1325, 12-29 08:05Z: 4432's stop ruled (a), with both halves", in part:

> **This is the silent exit doing exactly what item 3 asked.** It was hiding a real refusal. […] **Ruled (a), as committed locally in `42182271`** […] (b) would put back the silent exit, and (c) is routing: both are refused.

- **The stop.** With item 3 in, `outline_tier1`'s `the_forward_turn_on_the_pc0_sense_now_emits_under_every_bound` went red: `emit` refused Sentinel-03 with U5 turned forward, `ReadBack(LadderRecordMalformed: "… rung 7 pour_step 4 …")`.
- **The origin, `ef8c46f5` (#414, AET-WO-4310 (4)):** `laddered` tries steps `0..=POUR_STEPS.len()`, step k pricing at `POUR_STEPS[k - 1]`, and records the step it settles at. `parse_ladder_record` accepted only `n < POUR_STEPS.len()`, so every judge refused a board settled at step 4, and its unit test listed `rung 7 pour_step 4` as malformed. `stitch_notes`'s silent exit hid the refusal from `emit`.
- **The second half:** CLI `extract` reported `pour_square_permille` as `POUR_STEPS[step]`, a step too far: 1250 for shipped Sentinel-03's step 1, where `emit` says 1000; at step 4 it would index out of bounds.
- **The fix** (its own commit, `42182271`): the parser reads steps up to `POUR_STEPS.len()` (its test reads step 4 and refuses step 5); the mapping is stated once, `route::pour_square_permille(step)` with `.get`, used by the router, `emit` and `extract`; its test pins steps 0–5 as `[None, 1000, 1250, 1500, 1750, None]`.
- **What moves:** `extract`'s figure on Sentinel-03, 1250 → 1000 (accepted). No pin moves: `git grep` over `ci/`, `fab/`, `crates/*/tests` and `docs/` finds only `pour_ladder_tier1` (it checks `emit`'s figure, unchanged) and `package_built_4310_tier1` (null when unruled); GitHub code search finds the name in no repository but Aethelgard. Old `extract` outputs under `spike/` carry the old figure; they are records, not pins. No board byte moves (F9).
- **The forward-turn test** emits as it pins (rung 7, EXT_SCL 70 553 of 100 000 fF, step 4, rungs 0–3 unrouted): passes on `42182271` in the image (`outline_tier1` 13 of 13, 378 s), red on `d679e1b9` before the fix.
- **Mutants:** M8, the parser's bound back to `<`, killed by `a_ladder_record_reads_back_and_anything_else_is_refused` (`rung 7 pour_step 4` refused again); M9, the mapping without its offset (`POUR_STEPS.get(step)`), killed by the same test (`[1000, 1250, 1500, 1750, None, None]` against `[None, 1000, 1250, 1500, 1750, None]`). Both run on a detached copy of `42182271`, so the queued `final` could not build a mutant.

### F9. Gates

**`final`** on `eaaae2d6`. Its emits ran on the host: `emit` and `extract` run no external tool, and host and image give the same Sentinel-03 bytes (`4965fb81` from both). The KiCad half ran in the image on the same `4965fb81` (`spike/4432/pin.sh`). The image run of the whole kit was queued behind another builder's suite for 90 minutes and cancelled before it started, so that the gate could run in the window.

| spec | head `eaaae2d6` | main | |
|---|---|---|---|
| `sentinel-01` | `465568c9…` | `465568c9…` | same, notes same |
| `sentinel-01-minimal` | `ee75d595…` | `ee75d595…` | same, notes same |
| `sentinel-01-ext-bmp581` | `a03f95dc…` | `a03f95dc…` | same, notes same |
| `sentinel-01-bench` (CLI fixture) | `58918e0d…` | `58918e0d…` | same, notes same |
| `sentinel-02-bench` | `dad48756…` | `dad48756…` | same, notes same |
| `sentinel-02-bench-hse8` | exit 2, `DrawsNoBoard` | exit 2, `DrawsNoBoard` | same |
| `invalid-zero-domain` | exit 2, `ZeroNominalVoltage` | not emitted at 06:0x; `emit_tier1` pins the refusal | |
| `sentinel-03` | `4965fb81…` | `cc1fcd8d…` | the ruled via alone (F3); the non-stitch notes are the same 4, and the stitch notes are the 5 pinned |

- **Sentinel-03 in the image** (`4965fb81`): `check fill --rows --base-rows` exits 0 (the removing run is DRC); its `a3` and `base` rows equal the re-pinned blocks byte for byte; `extract` matches `ci/expect/sentinel-03.json` on every pinned key, and `ci/s03-expect.py windows` passes on it.
- Main's references are the host emits of 06:0x, made with main's code plus a stderr-only print.

**The suite** (`ci/prepush.sh`, the tiered gate under the lock) on `eaaae2d6`: every step passed, 3,756 tests in 208 binaries, none failed. That covers the host fixture tests; in the image, fmt, clippy (with and without `with-tools`), `shard.sh plan` and every touched tools-only row (`via_ring_tier1` 11/11 in 1,146 s; `outline_tier1` 13/13; `fanout_tier1`); and on the host, `ci/gates.sh run`.
- **Three earlier runs were red**, each fixed:
  - `99fd1533`: `fanout_tier1`'s `COPPER`, a pin this change moves (F3);
  - `d679e1b9`: `outline_tier1`, F8's stop;
  - `42182271`: `ci/expect/sentinel-03.json`'s supplies, a pin this change moves (F3).

### F10. CI on `fea76ee2`: three shards red on test weights (architect, 12:45Z)

- **What failed:** three `tools-shard`s, (18), (9) and (6), on the planner's guard. The three read-back tests (F2.3) had no row in `ci/test-weights.tsv`. Each emits Sentinel-03, and the ladder test routes every rung, so each took 10 s or more against the plan's 0.05 s. I missed this before the push: `prepush.sh`'s `shard.sh plan` does not time the tests.
- **The fix:** three rows by REFIT RULE 5, each at its in-shard time on run 52516306540. That is its `ok` less aethelgard-eda's `Running` in the shard that ran it, an upper bound:
  - `the_stitch_notes_read_back_refusal_refuses_the_board` 10.539 s, job 162478052114 (the guard read 10.513);
  - `the_fan_out_s_read_back_refusal_refuses_the_board` 39.802 s, job 162478052036 (the guard read 39.770);
  - `a_rung_s_read_back_refusal_refuses_the_ladder` 96.781 s, job 162478052054 (the guard read "over 60 s").
- **The WO's other new tests** ran in 0.2 s or less on the same run's shards, so none is near the line.
- `ci/test-shard.sh` passes. No re-gate (ruled): weights change the plan, not a test.

## Backlog

- **AET-WO-4433 (S1 of #575's review, deferred by the architect):** `fill_joins` also excludes SMD relief pads and SMD pads with no `zone_connect`, beyond the ruling. Unreachable from emitted boards; mine after this WO.
- **(a)'s full form, measure first:** solid pads joined by contact and thermal pads by gap and spokes, a smaller reach than today's `THERMAL_GAP + reach` for solid pads. It may strand more pieces; measure the pieces and KiCad's verdicts before any ruling.
- An SMD pour-net pad with no `zone_connect` is read as `0` would be (the reader maps both to `None`), so the finder credits it nothing, where KiCad would join it by the zone's own setting. The emitter writes no such pad today (F1); a pad that ever has none errs toward a stitch or a note, never toward a wrong "joined".

## Next

The architect merges. Then no new work unless assigned.
