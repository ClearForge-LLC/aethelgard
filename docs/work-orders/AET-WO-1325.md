# AET-WO-1325: The mechanical envelope (an exact outline, mounting holes, fixed parts and keep-outs) declared, placed around, routed around and judged from the board file. With the placer's three open rows

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** `main` at the merge of the docs PR that adds this file. Pin its sha in the FEEDBACK's first line.
**Branch:** `wo/aet-1325-envelope`.
**Author:** Claude (architect) · **Builder:** a new builder, session `aet1325`, strong tier, with a full adversarial pass and a reduction pass.
**Phase:** P4. Roadmap §7.1 orders it "after the engine work order and before `4500`" (`roadmap.md:1559`).
**Written and ordered 2026-12-25.** No owner decision, no hardware and no other work order gates it. It starts today.
**Cadence:** step 0 measures first and posts its tables on the bus. Then the build goes straight on, to the rulings below, ending in **one PR**. Step 0 is a stop only if one of the flag-and-stop conditions hits (architect, 2026-12-25T06:45Z, so the builder doesn't idle).

## The owner's direction

Scotty, 2026-12-25: more builders at once, and larger chunks per builder, each ending in ONE PR, so that one CI pass covers more work. Quality is not traded for it. This work order keeps its adversarial pass, its reduction pass, its mutants and the CI gate. It is sized to that direction: it closes four §7.1 rows in one PR.

## Session, bus and the builders beside you

- **Your session is `aet1325`.** Your bus file is `~/.cache/aet-bus/aet1325.md`. Notes for the architect go to `~/.cache/aet-bus/architect.md`, one dated block each, and every stop is a note there. Read your bus file at every stop and before the PR. A ruling that comes back on the bus is quoted into your FEEDBACK (`docs/process.md` §3): a reader who never saw the bus must be able to check the PR against it.
- **Running beside you, and whose files you never write:**
  - Aethelgard: `aet3310` (PR #519), `aet4415`, `aet4419` (`AET-WO-4420`), `aet5100` (`AET-WO-5102`), and the other new builders (the slice C spike and verify-honesty);
  - Tviburi: `tvi1300d`, `tvi1311`, `tvi1312`, `tvi1313`;
  - Farfield: `far1107`, `far2100`, `far1111`.
- **Shared, pre-ruled (architect, 2026-12-25): `crates/aethelgard-ir/src/lib.rs`**, `IrValidationError` (:1595) and `Specification::validate` (:3459), with `AET-WO-5102` and `AET-WO-4425`. **This sharing is not a stop.**
  - Each builder only appends its own new variants and its own checks. Nobody edits another's lines.
  - Whoever merges second rebases, makes `AET-WO-4425`'s exhaustive match on `IrValidationError` compile, and adds a plant for each of their variants to `4425`'s enumeration test.
  - Your new refusals are `IrValidationError` variants judged in IR `validate`. So `4425`'s shared check carries them into `verify` with no edit of yours to the cli.
- **Furnace:**
  - every heavy command runs under `capped-run` at `nice -n 10`;
  - one container of yours at a time, under the suite lock (`flock -o ~/.cache/aet-architect/full-suite.lock`, never plain `flock`);
  - start no container while the host has less than 16 GiB available;
  - scratch goes in `~/.cache/aet-1325/`.

## Why now

- Today `board.max_outline_um` is a ceiling only (`crates/aethelgard-ir/src/board.rs:80`). The placer compacts inside it (`crates/aethelgard-eda/src/pcb.rs:945-990`), and nothing fixes a board's size, a hole or a part's place.
- `4500`'s mounting pattern (20 or 30.5 mm) needs holes. So the envelope must exist before `4500` is written (Scotty, 2026-11-28, `roadmap.md:1559`).
- The placer has three open rows that the same code touches. They are closed here, so the placer is opened once:
  - `roadmap.md:1234`: the placer targets an anchor's lowest pad on the first shared net by name (`1313` D2, Q2);
  - `roadmap.md:1236`: a name-independence guard should rename references keeping their lengths, so it measures order and not keep-out size (`1313` Q4);
  - `roadmap.md:1237`: `extract`'s margin on a line can depend on `test_points`' document order (Sentinel-01's SPI_MOSI moves 20.8–30.7 pF by order alone, `3401` F1).
- `route.rs` is 8,729 lines. The house rule splits it on the next touch (`roadmap.md:952`), and this work order touches it.

## Grounds

- **Read in full first:**
  - `roadmap.md:1559-1561` (this row, shaped outlines, and spending slack: the last two are NOT this work order);
  - `AET-WO-1313.md` and its FEEDBACK (D2, Q2, Q4, and the two renamers at `AET-WO-1313.FEEDBACK.md:161-166`);
  - `AET-WO-3401.FEEDBACK.md` F1 (line 236) and Q4 (line 323).
- **Code:**
  - `crates/aethelgard-ir/src/board.rs` (`OutlineBound`, and its check at :775);
  - `crates/aethelgard-eda/src/pcb.rs` (the placer, `judge_bound`, `bound_holds`, anchors at :531-640);
  - `route.rs` and `route/`;
  - `fab.rs` (`drills` and `holes`);
  - `strict.rs` (the one strict reader every gate uses).
- **Invariants:**
  - `INV-01`;
  - `INV-06` (a declaration that cannot hold is refused by name);
  - `INV-07` (`check drc` judges from the board file, never from the placer's own record);
  - `INV-08`'s gate as this work order applies it: every committed board, fab file and emitted output byte-identical (the exit gate).
- **Rulings:**
  - `RUL-01` and `RUL-16` (the new types live in `aethelgard-ir` only);
  - `RUL-03` (the rules DRC judges come from the specification);
  - `RUL-12` (Rust; the rename guard is Rust, not a port of a Python script);
  - `RUL-14` and its 2026-11-17 amendment (a key may be optional only when its absence is the conservative case).
- **The version-bump precedents:**
  - `roadmap.md:1495` (a key added without a bump is a bump, or the work order says why not);
  - `AET-WO-4423` B's `power.port_budgets` at 37 with no bump (`crates/aethelgard-ir/src/lib.rs:190-191`);
  - `AET-WO-4424`'s `power.rail_monitors[].tie`, no bump (`roadmap.md:1806`);
  - `AET-WO-4416`'s renumbering when another bump merged first (`lib.rs:176`).

> **What this is.**
> - **Four declarations under `board`,** in a new IR module, `crates/aethelgard-ir/src/envelope.rs`. Each is refused by name when it cannot hold:
>   1. an **exact rectangular outline**, beside the maximum;
>   2. **mounting holes:** each with its position, its drill, and its keep-out on every layer;
>   3. **fixed parts:** a reference, with its position, rotation and side (a connector, the IMU, a button);
>   4. **keep-out rectangles,** each with its layers.
> - **The placer** treats holes, keep-outs and fixed parts as obstacles already placed, and places the rest around them.
> - **The router** routes and drops vias around them, on every layer each keep-out names.
> - **`check drc`** reads the board file and judges every hole, keep-out and fixed part from it, not from what the placer recorded (`INV-07`).
> - **`fab.rs`** emits each mounting hole in the drill file, and `holes` checks KiCad's drill file against it. Nothing else in `fab.rs` changes.
> - **The three placement rows** (`1234`, `1236`, `1237`).
> - **`route.rs` split** by `roadmap.md:952` into grid, search and emit (`route/read.rs` exists already). The split is its own commit, byte-identical, before any behaviour change.
>
> It is NOT:
> - shaped outlines, arcs, cutouts or slots (`roadmap.md:1560`);
> - spending a board's slack (`OQ-08`, `roadmap.md:1561`);
> - a new fixture in `examples/`, or any change to a committed board's bytes;
> - Slice F. It is a later work order, and rides whatever version is current then (the ruling below).

## The architect's ruling on the schema

**Ruled (architect, 2026-12-25T06:45Z): optional keys at the current version, with no bump.**
- A bump would change all 39 committed specifications' sha256s, and with them every `boards/*` header and `fab/sentinel-01-bench/package/MANIFEST.json`. Those sit in #519's and `aet4415`'s fences, and this work order's byte-identical gate (the exit gate) could not hold.
- Each new key must meet `RUL-14`'s 2026-11-17 terms: its absence is the conservative case. It adds no part, relaxes no check, and the board is judged as the board it describes. In practice, a specification that declares no envelope is judged exactly as today, and every committed file stays byte-identical.
- **A key whose absence would relax a check is a stop** (below). So is an envelope that cannot be expressed as such keys: then report what would need a bump.
- Slice F, a later work order, rides whatever version is current then, and owns any bump it needs.

## Step 0: measure first, then post

Commit `spike/1325/PREDICTIONS.md` **before** any measurement. Then measure on the base, and post one table per item below, with a build plan, on the bus. A failed prediction is information: say so plainly.

1. **The keys** (ruled above: optional, no bump). For each new key, state:
   - the keys and their shapes;
   - whether each key's absence is the conservative case by `RUL-14`'s 2026-11-17 terms: it adds no part, relaxes no check, and is judged as the board it describes;
   - that no committed file moves: every committed specification still validates unchanged at the current version.

   Post the table on the bus. **This is not a stop** unless a key fails `RUL-14`'s terms.
2. **The fence.** Name every file outside this work order's fence that the build needs, with the reason for each. `eda/src/schematic.rs`'s `EmitError` already holds the outline refusals (:116, :127).

   **Pre-ruled widening (architect, 2026-12-25):**
   - **eda `board.rs`:** only the read path `check drc` uses (`board::read` and `board::prepare_read`, called at the cli's `kicad.rs:109-111`).
   - **eda `schematic.rs`:** new `EmitError` variants, appended, with their arms in `kind()` (:278) and `id()` (:314), and the call path through `place()` (:1146). **Never `design()` (:1677)**: its part gate at `:1682` is `AET-WO-5102`'s.
   - **Drill output** is written by KiCad through the cli's `fab.rs:299` (`output(…, ".drl")`), and checked there by `aethelgard_eda::fab::holes` at `:300`. Read it only. The cli's `fab.rs` is #519's, so any change to the hole check at `:300` waits for #519 to merge. Your mounting holes enter that check through eda `fab.rs`'s `drills`, which is yours.
   - **You do NOT edit the cli's `main.rs` outline check** (`outline_holds`, `:3955-3963`), which is `AET-WO-4425`'s area. Your refusals are `IrValidationError` variants in IR `validate`, and `4425`'s shared check carries them.
   - **The cli's `fill.rs` is `AET-WO-4425`'s.** If eda's plane fill (`pour.rs`) or any eda `fill.rs` must change for a hole's keep-out, that is a stop.

   Name what you touch in each. Any other file, and any file in another builder's open fence, is a stop, not a widening you take.
3. **The split plan.** List each item of `route.rs` and the module it moves to. Name the proof that the split is byte-identical, which must be one someone else can rerun:
   - every moved item's text is unchanged, apart from `use` lines and visibility (state how you show it);
   - every committed board, fab file and eda golden is identical after it, by sha256.
4. **The three rows, measured at the base:**
   - **`1234`:** which committed boards change if the target becomes the pads of the most shared nets. The fixture's `IMU_CS` on PB12 is the known case. **If any committed board moves, stop** with the options.
   - **`1236`:** the guard keeps each reference's length and permutes only references of the same prefix and length (`AET-WO-1313.FEEDBACK.md:163-166`). **`spike/1313/rename_perm.py` is not committed at `main`**, so write the guard in Rust from that description, as an eda test. Predict, then measure, its result on each committed board.
   - **`1237`:** how much each committed board's margins move under every order of its `test_points`. Sentinel-01's order was chosen, judged and ordered (`fab/sentinel-01-bench/ORDERED.sha256`). It cannot move. **Ruled:** close it without moving any committed board. Add a guard that the judged order is the emitted order, so a reorder is refused rather than silently re-judged, with a plant and a mutant. A canonical order is adopted only if it equals every committed order. Otherwise it is a stated follow-up.
5. **The cost:** the changed lines you expect, outside the split commit.

## The build, after the ruling: stages, each item one commit, one PR

1. **The split.** One commit: `route.rs` into `route/grid.rs`, `route/search.rs` and `route/emit.rs`, beside `route/read.rs`. No behaviour changes. Run the step-0 proof and quote it in the commit message.
2. **The IR.** `envelope.rs`: the types, `validate`'s refusals as `IrValidationError` variants, and their registration as ruled: the crate README's note on the new keys and on why there is no bump (`roadmap.md:1495`).
3. **The placer.** Holes, keep-outs and fixed parts become obstacles already placed. `bound_holds` and `judge_bound` judge the exact outline as they judge the maximum.
4. **The router.** No track, via or pad on a layer a keep-out names. A via is a drilled hole and meets every hole keep-out.
5. **`check drc`.** It reads, through `strict.rs`, each hole, keep-out and fixed part from the board file, and judges them against the specification. Plant a board file whose hole or fixed part differs from the specification, and check it is refused by name.
6. **The drill file.** Mounting holes go in `drills`, and `holes` checks KiCad's drill file holds each one.
7. **The three rows,** as ruled at step 0.

**The ceiling.** About 2,500 changed lines, not counting the split commit, which is a move reviewed by its proof. Under the owner's direction a larger PR is allowed, but if the rest passes the ceiling, say so on the bus before you go on.

## Exit gate

- **Each declaration that cannot hold is refused by name, with a plant for each.** At least these:
  - an exact outline larger than the maximum;
  - an exact outline too small for the parts;
  - a hole or a keep-out outside the outline;
  - two hole keep-outs that overlap;
  - a fixed part off the board, on a hole's keep-out, or on another fixed part;
  - a fixed part with an unknown reference;
  - a drill outside the board rules' drill range;
  - a keep-out naming a layer the stackup lacks.
- **A placer mutant that ignores a hole** places a part on it, and `check drc` fails that board (`INV-07`). The judge did not come from the placer.
- **Nothing committed or emitted moves a byte**, by the sha256 list before and after, with `check drc` run on each board. The list covers:
  - `boards/*` and `fab/*`;
  - `ci/expect/*`;
  - `crates/aethelgard-cli/tests/fixtures/fab`;
  - what each committed specification emits: `generate` and `emit` run on every one, and their outputs hashed.
- **The split commit is byte-identical** by its proof.
- **Each new guard has its killed mutant**, with the count reported and any survivor named.
- **`bash ci/prepush.sh` passes on Furnace, and full CI is green** on the PR's head.

## Fences

- **Fence:**
  - `crates/aethelgard-ir/src/envelope.rs`, and its registration only:
    - `board.rs`: the one field and its `validate` call;
    - `lib.rs`: the module line and the new refusal variants;
    - the IR crate's `README.md`;
    - the IR's tests for the new module;
  - in `crates/aethelgard-eda/src/`: `pcb.rs`, `route.rs`, `route/`, `fab.rs` (drill holes only) and `strict.rs`;
  - the pre-ruled widenings in step 0 item 2, each only as far as it says;
  - `crates/aethelgard-eda/tests/` and its new fixtures, and the eda crate's `exclude` line for new test files only;
  - `spike/1325/` and `docs/work-orders/AET-WO-1325*`.
- **Not the fence:**
  - **new fixtures in `examples/`.** New fixtures go only in eda tests;
  - **PR #519's fence:**
    - svd-hal `board.rs` and `board/ledger.rs`;
    - the cli's `fab.rs`, `ledger.rs`, `rebind.rs` and `verify.rs`;
    - `boards/sentinel-01*` and `fab/sentinel-01-bench`;
  - **`AET-WO-4420`'s fence:**
    - tool pins;
    - the verdict and trace writers;
    - `container/`, `ci/` and the workflows;
  - **`aet4415`'s files:** `examples/*.json`, FAB-NOTES and rebind;
  - the steering documents, `README.md`, the licences and `docs/inputs/**`. A finding about one goes in FEEDBACK.
- **Read anything,** other builders' remote branches included. Never write them.

## Adversarial pass, full

Attack your own change before the PR:
- a hole exactly on the outline's edge, and one a nanometre inside;
- a keep-out on one layer only, with a via passing through it on the other layers;
- a fixed part rotated 90° whose courtyard then crosses a hole;
- a fixed part that is also an anchor's IC, or an anchored part;
- a test point, or the reset switch, declared fixed;
- a board file edited after emit so that a hole moved, and `check drc` run on it;
- a drill file with a hole missing or added;
- the rename guard on a board where two references swap and their keep-outs differ;
- `test_points` reversed on every committed board.

Each attack is a test that passes, or a finding in FEEDBACK.

**Mutants.** For each guard this work order adds, a deliberate mutation of that guard must make a test fail. Report the count killed, and name any survivor: a surviving mutant is a missing test.

## Reduction pass

After the adversarial pass, remove what the change does not need:
- dead code, and helpers the split made duplicate;
- comments that restate code;
- tests that pin nothing;
- prose that repeats a ruling instead of citing it.

A reduction must not weaken a gate. Report what was removed, and what was considered and kept.

## Push rules

- `git` and `gh` on Furnace are read-only. Write only through `~/bin/gh-write`, on your own branch.
- For each push: mint a token, put it in a file with mode 0600, push with `~/bin/gh-write`, then revoke the token. No token is ever written in an argument, an environment variable, a log or the repository.
- **One PR, left unmerged.** Write its title and body to `~/.cache/aet-1325/pr-title-body.md`. **Builders never merge.**
- Merge `main` before the PR, and run `bash ci/prepush.sh` on Furnace after the merge.

## FEEDBACK

Write `docs/work-orders/AET-WO-1325.FEEDBACK.md`, with one section for step 0 and one for the build. Number the findings `F1`, `F2`, … across both. Write each as **finding · where · type (defect, limit, cost, process, backlog) · recommendation · decision needed, and from whom.** It records:
- every measurement, with the command that reproduces it;
- every failed prediction;
- the cost (lines, CI time, disk);
- each ruling relied on, quoted or cited;
- what was deferred, and to which §7.1 row.

## Flag-and-stop conditions

- **A committed or emitted file moves a byte** (the exit gate's list), including any committed board under row `1234`.
- **The build needs a file outside the fence**, or one in another builder's fence.
- **A key whose absence would relax a check** (`RUL-14`, 2026-11-17).
- **A measured value the predictions did not state.**
- **The split cannot be shown byte-identical.** Stop. Never fold a behaviour change into it.
