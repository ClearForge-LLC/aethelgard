# AET-WO-4434 FEEDBACK: the fabrication bytes are judged against the board; `check speeds` before a package

Builder `aet1325`. Branch `wo/aet-4434-fab-judged` from main `3b692422`. A measurement (step 0), then one build.

## Rulings

- **Bus, 2026-12-30T00:30Z (step 0 accepted):**
  - **R1:** a refusal is a `Stop` under `fab`, kind `FabMismatch`, as `BindingMismatch` is. No `GATES` row, so `verdict_sha256` does not move, and `MANIFEST.json` gains only the `judged` entries.
  - **R2:** compare each opening's extent and corner radius with its pad's. Refuse by name any nonzero margin or ratio, any pad angle off a right angle, any aperture other than C, R or `RoundRect`, rather than model KiCad's margin arithmetic.
  - **R3:** one small strict reading from the tree `derive` holds. Silk arcs are judged as a chord plus a sagitta bound, applied conservatively.
  - **Silk is judged clear of the openings only, and its one-way limit is stated.**
  - **`check speeds` is ruled (c),** a precondition of writing a package: `SpeedsFailed` under `fab`.
- **Bus, 2026-12-30T01:50Z:** the committed s01 manifest is the one the writer will write, built from the real `fab::derive` output and pinned by a tier-1 test. The architect's bench dispatch confirms it byte for byte (F6). `rebind::without_new_judged` is accepted, narrowly, with the refusals its tests must show (F3).

## F1. Step 0 (posted 00:08Z, corrected 00:13Z)

Posted on the bus, 12-30 00:08Z and 00:13Z. No stop: every proposed judge passed both shipped boards and five more specifications. In short:
- **The bytes `fab.rs` writes after the gates and nothing judged:**
  - the paste, mask and silk Gerbers;
  - the position file;
  - the JLCPCB CPL's position and rotation.

  The copper is judged only through `pours()`: each declared zone has a region of its net, and nothing else is compared.
- **DRC in the gates catches part of it:**
  - a pad that loses its mask or paste layer raises `lib_footprint_mismatch`;
  - silk on a pad raises `silk_over_copper`.

  Neither reads the exported bytes.
- **KiCad 10.0.7 plots each opening exactly at its pad, to the nanometre,** with the zero margins `prepare` writes. It lists a `dnp` footprint in the position file. No shipped board has one.

## F2. What was built

1. **`aethelgard-eda::gerber`** (fence role Other): a strict reader of KiCad 10.0.7's Gerbers.
   - **It accepts only the measured set:**
     - format 4.6 in millimetres;
     - apertures C, R and KiCad's own `RoundRect` macro (compared line by line, its corners an axis-aligned rectangle about its centre, in drawing order);
     - flashes, strokes, G75 arcs with both ends on one circle (1 nm), and G36/G37 regions with one closed contour;
     - `%TO.C` component attributes.
   - **One command per line.** Anything else refuses the file by line and name.
   - **Y is negated into the board's frame.**
2. **`aethelgard-eda::fab_judge`** (fence role Gate), reading only the strict tree `derive` already holds:
   - **`footprints`:** each footprint's reference, value, package, origin, angle and `attr`, and each pad that carries a mask or paste layer (its centre, its extent rotated by a right angle, its corner radius rounded as KiCad rounds it). Refused by name:
     - a margin key at setup, footprint or pad level;
     - a footprint off the front;
     - a turn other than a right angle;
     - a custom, chamfered, padstack or oval pad, or a pad on silk;
     - an empty reference.
   - **`openings` (paste and mask, each side):** each file's function and polarity, then a two-way multiset match on (component, centre, shape). Any other mark refuses.
   - **`silk` (each side):** its function and polarity; every stroke, arc chord (grown by its sagitta plus 2 nm) and region edge clear of every mask opening. The geometry is exact in integers, and a region over an opening's centre is found by winding number.
   - **`position`:** one row per footprint not excluded from position files, each field the footprint's, side `top`.
   - **`placement`:** one CPL row per fitted footprint (not `dnp`), position and layer `T` the footprint's, rotation KiCad's, normalised, with no library offset.
3. **`fab::judge` in `derive`,** after the export and before anything is written. A refusal is `FabMismatch`, exit 5, `id` `fab`, its message naming the judge and the mismatch. `Exported::judged`, and so `MANIFEST.json`'s `judged` (the last key, absent when empty), names each judged file and its judge:
   - the six Gerbers above;
   - the position and placement files;
   - the drill file, each copper layer with a declared zone, and the ELF, as their existing checks judge them.
4. **`check speeds` before a package:** `verify::speeds_precondition`, called first in `package`, under `--fab-out` with or without `--rebind`. A line it fails is `SpeedsFailed`, exit 2, naming each line; a specification it cannot judge keeps `check speeds`' own code. `--against-fab` writes nothing and is not refused.
   - `speeds::failed` shares `check speeds`' judgement. Its capacitance note, which draws the whole board, is now asked only by `check speeds`: 121 s on Sentinel-03 in a debug build, and none for the precondition.
   - `check speeds`' output is unchanged.
5. **`rebind::without_new_judged`** (F3).
6. **The committed s01 manifest** (F6) and **the CLI README** (the exit table, `MANIFEST.json`'s row, and how the package is made).

## F3. The re-bind allowance (named for review)

**What it does:** a package committed before the judges admits their `judged` block, once, as its last key, only when the held manifest has none. The block is left out of the derived manifest before the comparison, and nothing else is.

**`a_rebind_admits_the_judged_block_once_at_the_end_and_nothing_else` shows it refuses:**
- another key added, removed or changed beside the block;
- the block anywhere but last, or followed by anything;
- a second block;
- a block after a close with no comma, a block closed otherwise, or a nested body;
- a moved `files` line.

Shapes it cannot read are returned unchanged, without indexing out of the text. Once the held manifest states `judged`, the block is compared as every other line is.

## F4. Every shipped and tested board passes; no exported byte moves

The real `fab::derive`, judges included, ran in the pinned image (KiCad 10.0.7) on seven boards through a scratch probe, never committed:
- Sentinel-01 as ordered (`sentinel-01-bench`) and Sentinel-03, the two shipped boards;
- sentinel-01-minimal, sentinel-01-ext-bmp581, sentinel-02-bench, the four-layer fixture and the connectors fixture.

| board | files | judged | every exported byte vs main's export |
|---|---|---|---|
| sentinel-01-bench | 16 | 11 | identical |
| sentinel-03 | 18 | 14 | identical |
| sentinel-01 | 16 | 11 | identical |
| sentinel-01-ext-bmp581 | 16 | 11 | identical |
| sentinel-02-bench | 16 | 11 | identical |
| sentinel-01-4l | 18 | 12 | identical |
| connectors | 16 | 11 | identical |

- **Run three times:** at `2d9fc789`, after the adversarial fixes at `0e38aca0`, and at `7df42fa3`, the head's code (after the reduction and the mutation pass). All three gave the same result. At the head, Sentinel-01's `judged` equals the committed block byte for byte.
- **Against the committed s01 package:** every file is byte-identical, but `FAB-NOTES.md`, whose stated fields the probe leaves empty (as at step 0).
- **MANIFEST:** the probe writes the exported files, not a manifest, and only Sentinel-01 commits one. Its manifest, rebuilt from the probe's `judged` map, differs from main's only by the appended block (F6). `Manifest` gains no other field.
- **The shipped Gerbers carry the measured set only:**
  - no line holds a second command;
  - every RoundRect lists its corners in one of KiCad's four cyclic orders (360 apertures);
  - all 102 silk arcs have both ends on one circle (0 nm apart);
  - mask is `Negative`, and paste and silk `Positive`.

## F5. Tests

**Tier 1, each under 2 s on the host:**
- **`fab::tests`:**
  - The committed package passes every judge, and the committed manifest's `judged` is exactly what they return.
  - **Each planted mismatch is refused by its judge:**
    - a missing paste opening, an extra mask opening, a wider mask opening;
    - a CPL row turned and moved; a position row turned;
    - silk strokes short and long, an arc that only its bulge puts on a pad, a region over a pad, the same region drawn twice;
    - polarity on mask and silk; an unknown aperture; another side's file.
  - A `dnp` part keeps its position row and loses its CPL row.
  - Margins at each level, a 135° pad and an unmodelled shape are refused.
  - Each footprint, margin key and file case of the mutation pass.
- **`fab_judge::tests`:** silk geometry in exact integers:
  - across, at an end, along a side, past a corner, over a rounded corner, at an odd width's rounding;
  - an arc whose 0.182 mm sagitta alone meets;
  - a whole circle;
  - a region inside a rectangular opening.
- **`gerber::tests`:** every reader refusal by its own words, a second command hidden on a line among them.
- **`verify::tests`:**
  - every `examples/` specification that solves passes `check speeds`, `sentinel-02-bench-hse8` included (it draws no board, so `--fab-out` refuses it first);
  - a planted line refuses `--fab-out` and `--rebind`, not `--against-fab`;
  - a passing run whose specification `check speeds` cannot judge writes no package, with exit 2, before the export's own code.
- **`rebind::tests`:** as F3.
- **`SpeedsFailed`'s plant:** no solved topology carries a failing line, because the topology's validator checks every stored speed against `solve`'s. So the plant is the table judged: SCK's pin listed as fed from VBAT, at note 2's limit lowered to 1 Hz.

**Tier 2 in the pinned image, at `3e8d8110`:**
- `against_fab_tier2` 4/4 (500 s), including the re-bind of the package it wrote;
- `four_layer_fab_tier2` 2/2 (429 s);
- `verify_2k2_tier2` 2/2 (330 s);
- `verify_47k_tier2` 2/2 (155 s), `board_tier2` 30/30 (3,116 s) and `battery_sag_tier1` 3/3 (116 s).
- **Since `3e8d8110`:** two checks were removed (`meets`' `inside(a)` and two re-bind tail checks), `check speeds`' entry was renamed, and tests were added. CI's tier 2 on the head is the run that covers them.

## F6. The committed s01 manifest

- **`fab/sentinel-01-bench/package/MANIFEST.json` gains only `judged`, its last key, 11 entries.**
  - It was written from the probe's `fab::derive` map, as JSON.
  - Python's `json.dumps(indent=2)` reproduces the committed manifest byte for byte, so the only change is the appended block.
  - Every other line is unchanged: R1 adds no gate, so `verdict_sha256` holds.
- **`ORDERED.sha256` holds:** `sha256sum -c` passes every entry.
- **The architect's bench dispatch must equal it byte for byte** (ruled 01:50Z). The cmp is posted on the bus after the push; if the two differ, a second push follows with the reason.

## F6b. The merge-up after 0.4.0 (#582, `0cba8460`)

#582 changed the committed s01 manifest's `verdict_sha256` and FAB-NOTES' hash, from the version bump. Merged as `aaf13f3e`, with no conflict. The manifest was then rebuilt, not resolved by hand:
- Sentinel-01 was re-emitted with the merged tree. Its board differs from step 0's only by `generator_version` (`0.4.0-dev` to `0.4.0`).
- `fab::derive`, judges included, on that board: every judge passes. The 15 exported files are byte-identical to the committed package's; FAB-NOTES differs only by the probe's empty stated fields.
- **The rebuilt manifest:** #582's `MANIFEST.json`, which `json.dumps(indent=2)` reproduces byte for byte, plus the probe's `judged` map (11 entries) as the last key. It is byte-identical (`cmp`) to the merged file.
- The tier-1 pin and the re-bind tests pass, `ORDERED.sha256` holds, and the route checks pass.

## F7. Adversarial pass

A fresh reviewer, read-only, given the diff and the rulings. It verified each claim in a throwaway crate. Findings, all fixed in `0e38aca0` with a test each:
1. **False pass: a second command hidden on a line.** `G04 x*X…D03*`, a `%TF.`/`%TO.C` line with `*%…*%` inside: the reader took one line as one command. Every line must now hold exactly one command.
2. **False pass: a bow-tie `RoundRect`.** Its corners were compared as a set; crossing corners plot half the rectangle. They must now go round the box in order.
3. **Non-conservative:** an arc whose ends are on two circles (a viewer's sweep is its own). Refused beyond 1 nm.
4. **Non-conservative:** even-odd `within`, against a contour drawn twice. It is now nonzero winding, which holds every point even-odd does.
5. **`FilePolarity` was read and not judged.** It is now compared on each file.
6. **An empty reference would match flashes with no component.** Refused at both ends.
7. **Messages:**
   - an engine fault was `SpeedsFailed` exit 2 (now its own code, 70);
   - "the board judge: the board:" doubled;
   - an arc's refusal names its chord.

It found nothing in the openings match, the rotation and Y flip, the integer rounding, the CSV readers or the re-bind block.

## F8. Mutants

- **Mutation pass on `2d9fc789` (a subagent): 164 mutants, 47 killed, 117 survived, 0 invalid.**
  - Each survivor got a test in `cd94b129`.
- **Rerun at `cd94b129`, each mutant alone in a copy, in its own suites:** of the 117 survivors, 96 killed, 12 survived, 9 gone (their text no longer in the code).
  - Every kill is a panic in the test written for its guard: the reader table 45, the file plants 23, the footprint and margin plants 12, silk geometry 11, re-bind 4, the package stop 1.
- **Five of the 12 were my test's fault:** it iterated the `SETUP` and `MARGINS` arrays the mutants shrink, and it had no nameless footprint. The keys are now listed in the test, and a nameless footprint is planted. All five are killed.
- **The 9 gone:**
  - two were re-made against the current code and killed: g07 (`corners != want`, by a corner drawn twice, a case the review had not found) and r07 (the block's close);
  - `inside(a)` and two re-bind tail checks were removed (F9). `inside(b)`, which a region's zero-width edge needs, is killed by the region case;
  - two moved to `route::read`'s own coordinate reader, unchanged;
  - one (`within`) was rewritten as winding, and is killed as N5.
- **The adversarial fixes' guards (`0e38aca0`): 9 of 9 killed,** each by its own plant.
- **Named, not killed (7):**
  - **j38–j40, the sagitta's `|ra − rb|` term, its +2 nm and `r = max(ra, rb)`:** each moves the bound by at most 2 nm, now that both ends must lie on one circle to 1 nm. No integer test places a mark inside a float's rounding. They are kept as margin.
  - **j67, a CPL row with no `",` after its reference:** equivalent, since the field count refuses the row in the same words.
  - **r01, an unparsable held manifest, and r03, no `judged` line (`unwrap_or(0)`):** equivalent. The comparison refuses the first, and `start == 0` returns the second unchanged.
  - **s02, `speeds.rs`' out-of-scope `failed.push`:** unreachable through a validated topology, which holds every out-of-scope pin at 0. `ok = false` is set beside it either way.

## F7b. The independent review of #583 (bus, 12-30 04:45Z)

**Clean at `394c1249`: no B or S findings.** Two nits, fixed in `d09431e6`, each with a test and one mutant of its guard, which failed:
- **N1:** `rebind::without_new_judged` admitted any body line that began `    "`. It now admits only `"file": "judge"` string entries, one to a line, a comma after each but the last. A number, `null`, an array, two entries on one line, a missing or extra comma, or an empty block is compared as it stands.
- **N2:**
  - `gerber::read` accepted a `RoundRect` aperture with no `RoundRect` macro before it. It now refuses it by name.
  - `fab_judge::function`'s fallback took any unknown layer for `B.SilkS`. It now refuses: "no judge reads the … Gerber".

Neither could make a false pass at `394c1249`. Both now fail closed.

## F9. Reduction pass

Reduction pass (diff): −7 net in `3e8d8110`, plus three guards in `cd94b129` · 5 duplicates or redundancies removed:
- `fab_judge`'s copies of `route::read`'s `one` and `xy_of`;
- `meets`' `inside(a)`: each edge's start is the end of the one before, and a stroke's end is `to_box`'s;
- two re-bind tail checks that the comparison already holds.

0 dead paths · 0 protected kept · 2 findings below.

## F10. Gates

- **Tier 1 (`ci/gates.sh run`, host, under the suite lock) at `f4194ca5`:** 160 targets, every one green but `rul23_ratchet`.
  - The split of `check speeds` had moved its report's `OSPEEDR` line into a new item (`fn judge`), and `failed`'s doc named the datasheet, so RUL-23 refused both.
  - Fixed in `3eafab36`, with the baseline unchanged: the shared judgement keeps the name `speeds`, the command's entry is `check`, and the doc names no datasheet.
- **Tier 1 at `58052ab7` (`3eafab36` plus FEEDBACK):** 160 targets, all green.
- **In the pinned image at `3eafab36`:**
  - the 16 tools-only targets of `aethelgard-cli` (`ci/tools-only.tsv`; `aethelgard-eda` has none): all pass, 153 tests;
  - fmt (workspace and bridge) and clippy (workspace with and without `with-tools`, and the bridge): clean;
  - `ci/shard.sh build`, then `plan`: the guard holds, 4,029 test names in 20 shards.
- **No new test needs a `ci/test-weights.tsv` row:** each runs under 2 s alone.
- **After the review's nits and the merge-up:** tier 1 at `9871e375`, 160 targets, all green. The nits' six mutants, one per new guard, all failed (F7b). fmt and clippy are clean.
- **The route checks** (`ci/route.sh check ci/docs-tests.tsv`, `ci/test-route.sh`): pass at `1d801089`.

## For the next release's notes

0.4.0's known limit **V6** is closed by `AET-WO-4434`, except the rows below. The paste, mask and silk Gerbers, the position file and the JLCPCB CPL are judged against the board before a package is written. `verify --fab-out` runs `check speeds` first. Silk is judged clear of the openings only.

**Main is still `0.4.0-dev`.** If this merges before 0.4.0 is cut, 0.4.0's own V6 line is stale. That is the architect's call.

## Backlog

- **Copper beyond the declared zones is still unjudged** (ruled): pads, tracks and vias on the copper Gerbers, and the board outline (`Edge.Cuts`).
- **The flipped polarised part** (V6's other half) stays with the deferred JLCPCB library-frame offset row (`roadmap.md` §7.1, `AET-WO-1604` O1 (c)).
- **Silk's one-way limit** (ruled): an empty silkscreen, or one missing a pin-1 mark, passes. The judge says "silk clear of every pad opening", never "silk equals the board".
- **Reduction findings:**
  - the re-bind's three admissions (`without_new_ready`, `without_new_scenarios`, `without_new_judged`) are three mechanisms of one shape, and could be one;
  - a Gerber's file name, `{project}-{suffix}`, is composed in both `derive` and `judge`.
