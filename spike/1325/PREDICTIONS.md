# AET-WO-1325 step 0: predictions

Written before any measurement, on `main` at `2d9f8337` (#524). The only things done before this file were reading the grounds and the code, and one build of the base CLI (release, sha256 `4c971c1f…`, kept as `~/.cache/aet-1325/bin/aethelgard-base` for every before/after list). Nothing has been emitted, validated or measured yet.

Each prediction has an id. `RESULTS.md` scores every one of them, wrong ones included.

## 1. The keys (ruled: optional, no bump)

The shape proposed, under `board`, each optional. Absent means today's board. An explicit `null` is refused, as `max_outline_um` refuses it (`present`). Units are micrometres (`4100` D8). Board coordinates are measured from the exact outline's top-left corner, Y down, which is KiCad's direction.

| Key | Shape | Absent is |
|---|---|---|
| `board.outline_um` | `{ width, height }`, exact | today: the placer's outline, under `max_outline_um` if declared |
| `board.mounting_holes` | `[{ reference, x_um, y_um, drill_um, keep_out_um }]`, where `keep_out_um` is a radius from the centre, on every layer | no hole |
| `board.fixed_parts` | `[{ reference, x_um, y_um, rotation, side }]`, where `rotation` is 0/90/180/270 and `side` is `"front"` | the placer chooses |
| `board.keep_outs` | `[{ x0_um, y0_um, x1_um, y1_um, layers }]`, with `layers` from the stackup's copper names | no keep-out |

- **E1.** Each key's absence meets `RUL-14`'s 2026-11-17 terms: it adds no part, relaxes no check, and the board is judged as the board it describes. No key fails them. So the keys are not a stop.
- **E2.** All four keys except the outline need the exact outline: a position means nothing without the corner it is measured from. With no `outline_um`, a hole, a fixed part or a keep-out is refused by name. That is a refusal, not a relaxation.
- **E3.** `side: "back"` cannot be built. `pcb.rs`, the router's reader, parity and `extract` model top-side parts only (`AET-WO-1313` FEEDBACK §2.5). It is refused by name as unsupported, as a six-layer board is refused. This is the one part of the envelope these keys can express but the engine cannot build. It is not a bump.
- **E4.** Every committed specification (39, outside `spike/`) gives the same `validate` result, byte for byte, at the base and after the IR commit. That includes `examples/invalid-zero-domain.json`'s refusal.
- **E5.** "The board rules' drill range" does not exist at the base. `board.rules` declares one via drill, exactly 300 µm, and nothing else bounds a hole. The exit gate's "a drill outside the board rules' drill range" needs a range defined. This is a question with a lean: from `board.rules.via_drill_um` up to a new engine constant, as `MAX_OUTLINE_UM` is one.

## 2. The fence

- **F-a.** `crates/aethelgard-eda/src/stack.rs` is needed. `check drc --spec` judges the board through `route::declared(tree, stack)` (cli `main.rs:1466`). `Stack::of(spec)` would need to carry the envelope there, without the cli's lines changing.
- **F-b.** `crates/aethelgard-cli/tests/strict_fence.rs` is needed for the split: three `MODULES` rows (`:141-144` hold `route.rs` and `route/*.rs`). Every eda module needs a role there.
- **F-c. How a mounting hole is drawn is a fork the work order does not settle, and every option leaves the fence. Predicted: step 0 stops here.**
  - No mounting-hole footprint or symbol is vendored (`crates/aethelgard-kicad-lib/data/kicad-10.0.7/`).
  - `parity.rs` refuses every `board_only` footprint (`:177`).
  - `route::read` refuses an unplated hole (cli `fab.rs:192-195`).
  - So a hole is either a vendored part, symbol and footprint, drawn in the schematic (`aethelgard-kicad-lib`), or a board-only footprint that `parity.rs` admits.
- **F-d.** The `1236` guard as an *eda* test needs a pin table. `PinTable` is IR, but only `aethelgard-svd-hal` builds one, and eda does not depend on it. That needs a dev-dependency in eda's `Cargo.toml`, a widening beyond its `exclude` line.
- **F-e.** Nothing in the cli's `fab.rs`, `main.rs`, `fill.rs` or eda's `pour.rs`/`fill.rs` is needed. A plated mounting hole enters `drills` as a through-hole pad (`fab.rs:162-180`), with no change to `holes`.

## 3. The split

- **S1.** `route.rs` holds no s-expression writing: the board's copper is written by `pcb.rs` (`copper`, `keep_out`, `:3537-3683`). So "emit" can only mean the result types and their assembly.
- **S2.** There is a fourth cluster the three names do not cover: the judges (`check`, `connectivity`, `pairs`, `necks`, about 1,000 lines). The plan puts them with the result types in `emit.rs`, named "results and their judges", rather than adding a fourth module the roadmap row does not name.
- **S3.** The move is text-identical apart from `use` lines and `pub(super)` on items that cross a module boundary. The proof is a Rust test-free script, rerunnable: every non-`use` line of the old `route.rs`, with `pub(super) ` stripped, is the multiset of the same lines across `route.rs` and the new modules. Plus the sha256 list.
- **S4.** After the split, every emitted output is byte-identical, and so is the release binary's behaviour, by the hash list. The binary's own bytes differ, from new symbol paths.

## 4. The three rows at the base

- **R1 (`1234`).**
  - Under a declared bound, the target is already the centroid of the anchor's pads on every shared net (`pcb.rs:1293`, `1313c` (m)), not the lowest pad of the first net by name. So the row's premise holds only for unbounded boards.
  - Changing the unbounded target moves **at least 4 of the 5 emitting examples' boards**, and many fixture boards. The flag-and-stop condition fires, and the options go to the architect.
  - Sentinel-03 (bounded) does not move.
  - Its `IMU_CS` pin is still needed: freed, `IMU_SCK` or `IMU_MOSI` still exceeds 30 pF in `extract`.
- **R2 (`1236`).**
  - On the bounded boards (Sentinel-03, `sentinel-03-radio`, `sentinel-03-unsplit`), a length-keeping permutation of references, with net names prefixed, gives the same layout (the multiset of footprint, position and rotation) on every one of 20 seeds. The canonical rank reads no name.
  - On the unbounded boards the layout changes for most seeds. Reference order is their placer's rule. So the guard binds bounded boards only, and says so.
- **R3 (`1237`).**
  - Reversing `test_points` changes Sentinel-01-bench's emitted board (`3401` F1 measured its margins moving). The mechanism is the parts' list order reaching the router, not the placer: test points carry declared references, and the unbounded placer sorts by reference.
  - Sentinel-03's board does not move under reversal.
  - No committed board's judged order equals a single canonical order, so a canonical order is a stated follow-up, not adopted.

## 5. Cost

- **C1.** About 2,000 to 2,600 changed lines outside the split commit: IR about 600 with tests, placer and router about 700, the drc judge and drills about 400, the rows about 300, and tests and plants the rest.
- **C2.** The split commit moves about 8,000 lines with about 150 lines of `use` and visibility changes.

## 6. Addendum, still before any measurement

Added after a second read of the grounds, and before anything was emitted or validated. Inputs read for it: which committed specifications declare `test_points` (`jq`), and cli `main.rs:3950-3963` (read only).

- **Which specifications row `1237` covers:** six of the 39 declare test points.
  - Unbounded: `examples/sentinel-01.json` (14), `examples/sentinel-01-ext-bmp581.json` (14), `cli/tests/fixtures/sentinel-01-bench.json` (12).
  - Bounded at 100 × 100 mm: `examples/sentinel-03.json` and the fixtures `sentinel-03-radio` and `sentinel-03-unsplit` (22 each).
- **The sample (a deviation, stated):** "every order" of 12 to 22 test points is 12! to 22! orders. Step 0 measures the declared order, the reversed order, and 8 seeded shuffles (seeds 1–8, a fixed SplitMix64) per specification. `extract` runs only on an order whose board's bytes differ from the declared order's.
- **R3 magnitudes:**
  - On `examples/sentinel-01.json`, reversed, the worst SPI line's bound moves by at least 3 pF. `3401` F1 measured 18.6/24.6 pF adopted (that order is "reversed" relative to §2.1's list, so the committed order is already the reversal of the first). Across the 8 shuffles, the SPI bounds span at least 20.8–28 pF.
  - The I2C worst stays within 50–60 pF.
  - On the bounded boards the margins do not move, because the board does not.
- **R4. The planted hole.** A hand-planted mounting-hole footprint, one plated round pad, no net, in an emitted 2-layer board (`sentinel-01-minimal`) and a 4-layer one (`four-layer`), at the base:
  - without `board_only`: `check drc --schematic` refuses it by KiCad parity (an extra footprint);
  - with `board_only`: refused by `parity.rs` (`:177`) before KiCad;
  - `route::read` (extract, fab) reads it as a part with one drilled pad and refuses nothing about it. `drills` counts it as a `Pad` hole;
  - `check fill` at 4 layers: the plane gives the hole's pad its clearance with no change to `pour.rs`.
  - `support`: nothing, since it reads the netlist.
- **R5. Where the refusals land.** Three of the exit gate's refusals need footprint geometry, so they are `EmitError`s, not `IrValidationError`s: an exact outline too small for the parts; a fixed part on a hole's keep-out; a fixed part on another fixed part.
  - The first reaches `validate` through `Drawing::bound_holds` as `OutlineTooSmall`, with no cli edit (`main.rs:3955-3963`).
  - The other two reach `validate` only if returned as that kind. Otherwise they refuse at `emit` and `generate` only. **A question:** a new kind refused at `validate` needs the cli's `outline_holds`, which is `4425`'s.
  - Everything that needs no footprint is IR: the bounds, off-board, overlapping hole keep-outs, an unknown reference, the drill range, an unknown layer.
