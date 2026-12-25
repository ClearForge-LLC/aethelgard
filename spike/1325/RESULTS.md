# AET-WO-1325 step 0: results

Measured on `main` at `2d9f8337`, after the predictions (`708196cd`, addendum `087b0c94`). Every run used the base CLI (release, sha256 `4c971c1f…`) unless named. Host runs used `nice -n 10` in a capped user scope. The image runs used `~/bin/capped-run` under `flock -o` on the suite lock. Load averages are recorded beside each figure.

## The baseline hash list (exit gate's emitted half)

`bash spike/1325/hashes.sh BIN ROOT spike/1325/specs.txt`, on the 39 committed specifications outside `spike/` (`specs.txt`).
- **Base:** 657 lines (117 step lines, 540 output files). 382 s, load 21.5 → 19.7 (1-min), 55 MB.
  - `validate`: 36 pass, 3 refuse (`i2c-spi-bench` template, `d2-drv8833`, `invalid-zero-domain`).
  - `generate`: 33 pass, 6 refuse.
  - `emit`: 29 boards, 10 refuse.
- **After the split commit:** identical, 657 of 657 lines. 430 s, load 29.1 → 25.1.
- `check drc` on each of the 29 boards in the image is still owed: the same list, in the image, before the PR.

## Item 1: the keys

The IR commit (`ee314244`): the hash list is identical, 657 of 657 lines (527 s, load 27.64 → 30.64). Every `validate`, `generate` and `emit` output is unchanged, so `board.envelope` absent is today's board.

## Item 2: the fence, measured by a planted hole (R4)

`spike/1325/plant-hole.sh` planted one plated round pad with no net (3.2 mm drill, 6.4 mm pad: the shape of KiCad's `MountingHole_3.2mm_M3_Pad`, from memory) in two emitted boards, `sentinel-01-minimal` (2 layers) and `four-layer` (4), with the outline and the plane zones widened 12 mm to make room. `spike/1325/probe-hole.sh` then ran every gate in the image. Load 19.8 → 29.8, 41 GiB free.

| Board | `check drc` | `drc --spec` | `drc --spec --schematic` | `extract` | `support` | `check fill` |
|---|---|---|---|---|---|---|
| control (as emitted), both | 0 | 0 | 0 | 0 | 0 | 0 |
| hole, no `board_only`, both | 1 `lib_footprint_issues` | 1 same | 1 same + `extra_footprint` | 0 | 0 | 1 `lib_footprint_issues` |
| hole, `board_only`, both | 1 `lib_footprint_issues` | 1 same | 3 `BoardOnlyFootprint` (`parity.rs`) | 0 | 0 | 1 `lib_footprint_issues` |

- The one KiCad finding against the hole is a warning, "The current configuration does not include the footprint library 'MountingHole'". There was no clearance, courtyard, hole or zone finding at either layer count.
- `route::read` (`extract`) accepts the hole as a part with one drilled pad. So `drills` counts it with no change (F-e holds).
- `check fill` at 4 layers fails only by the same library warning. The plane gave the pad its clearance with no change to `pour.rs` or `fill.rs`.

**Scored:**
- **R4 is wrong in part.** It predicted that only parity would refuse. KiCad's DRC itself refuses any footprint whose library the gate does not configure, `board_only` or not. So every way of drawing a hole needs a vendored footprint, and with it the library table the gate writes.
- KiCad 10.0.7's `MountingHole.pretty` is in the pinned image (`/usr/share/kicad/footprints/`), with `MountingHole_{2.2mm_M2,2.7mm_M2.5,3.2mm_M3}{,_Pad}.kicad_mod`. `_3.2mm_M3_Pad`: sha256 `8eb6a47c…`, git blob `e5fd5f1a921d2f9538f4d451fd0ecbffcd12f9c1`. So a footprint can be vendored from the image with no web fetch, and its blob checked against GitLab's at review.
- The image's symbols are packaged as one `Mechanical.kicad_sym`, not 10.0.7's per-symbol `Mechanical.kicad_symdir/MountingHole_Pad.kicad_sym` that this repository vendors. A symbol vendored byte for byte needs GitLab (a web fetch).

## Item 3: the split

- `spike/1325/split.tsv`: ten contiguous ranges of the old `route.rs` (sha256 `53f7b079…`), partitioning its non-blank lines; every gap is one blank line.
- `bash spike/1325/split.sh make OLD DIR` writes the four files. Then 52 items, 45 methods and 30 fields got `pub(super)`, each because the compiler named it.
- `bash spike/1325/split.sh prove OLD crates/aethelgard-eda/src` checks the partition and that each file's characters equal its ranges', in order, once whitespace and the move's own additions are removed. Those additions are the module headers, `use super::*;`, the `mod`/`pub use` lines and `pub(super) `. The proof also folds the trailing comma `cargo fmt` adds when it wraps a lengthened signature.
  - It passes on the split: `route.rs` 3,559 lines, `route/grid.rs` 1,173, `route/search.rs` 3,070, `route/judge.rs` 973.
  - Negative controls fail it: two adjacent lines swapped in `search.rs`, and a one-character change in `route.rs`.
- The third module is named `judge.rs`, not `emit.rs` (S1, S2): nothing in `route.rs` emits.

## Item 4: the three rows

### `1237`: test points' order

`bash spike/1325/reorder.sh BIN ROOT`, the base binary, all six boards: 4,726 s, load 17.77 → 29.79.

| Specification | Orders | Boards identical to the declared order's | Declared order's lines (fF bound / fF declared) |
|---|---|---|---|
| `examples/sentinel-01.json` | 10 | 10 | SPI_SCK 18607/30000, SPI_MOSI 24613/30000, I2C worst 58590/100000 |
| `examples/sentinel-01-ext-bmp581.json` | 10 | 10 | **`extract` fails at the base:** SPI_MOSI 47396/30000 (SCK 23181) |
| `cli/tests/fixtures/sentinel-01-bench.json` | 10 | 10 | SPI_SCK 19103, SPI_MOSI 24893, I2C worst 61255 |
| `examples/sentinel-03.json`, `cli/tests/fixtures/sentinel-03-radio.json`, `-unsplit.json` | 10 each | 10 each | (bounded; unchanged) |

**Scored:**
- **R3 is wrong.** On today's `main`, no order of `test_points` moves any board: 60 of 60 orders are byte-identical to their declared order's. The unbounded placing order sorts by class and then reference (`pcb.rs` `placing_order`), never by list position. 3401 F1's dependence (measured 2026-11-17 on `#190`'s base) is gone at this base. The magnitudes predicted in §6 therefore do not arise.
- `examples/sentinel-01-ext-bmp581.json`'s board fails `extract` at the base, by SPI_MOSI 47.4 pF against 30. This is known: `roadmap.md:1282` lists it, with its owner, and nothing here changes it.

### `1234`: the placer's target

- **(a) The unbounded target set to the bounded rule's centroid** (`spike/1325/probe-1234-centroid.patch`, never on the branch). Hash list over all 39 specifications: 565 s, load 18.85 → 45.81.
  - 26 of the 29 emitted boards move, among them `examples/sentinel-01`, `-01-minimal`, `-01-ext-bmp581` and `-02-bench`, whose committed boards these are.
  - Two more then refuse at emit and generate with `Unroutable`:
    - `pair-standin`: `USB_STANDIN`'s conductors are 31.4/35.1 mm, 3.75 mm apart against 2 mm allowed;
    - `ir/tests/fixtures/sentinel-02-power`: GND, U5 pad 20 has no node clear to start a track.
  - The three bounded S03 boards are unchanged.
- **(b) Sentinel-03 with the `IMU_CS` pin freed** emits, and `extract` passes every line: IMU_SCK 13.7/30, IMU_MOSI 17.6/30, SPI_SCK 12.6, SPI_MOSI 17.8 pF, I2C 52–67/100. 1,301 s at load 28 → 37.
- **Ruled 08:40Z: close the row as measured, build nothing here.** Two follow-up rows go to FEEDBACK: one target rule for every board (rebaselined in its own WO, the two `Unroutable` boards fixed first), and dropping S03's `IMU_CS` pin.

### `1236`: the rename guard

`cargo test -p aethelgard-eda --release --test rename_1325 -- --ignored measure_every_committed_board --nocapture`, the controlled harness: every renamed specification validates, and an identity renaming is the control. S03's three at 8 seeds, the rest at 20. 1,218 s.

- **The bounded boards are name-independent:** `examples/sentinel-03`, `-03-radio` and `-03-unsplit`, 8 of 8 layouts each.
- **The unbounded boards are not:** 26 boards, 0–10 of 20 layouts the same under a renaming.
- **`pair-standin` is refused `Unroutable` under 7 of 20 renamings** ("only the fixed copper of the pair `USB_STANDIN` stands in the way"). On an unbounded board a reference name can decide whether it routes. Ruled 08:40Z: its own FEEDBACK row, decision needed, owned by the target-rule follow-up.
- **The committed guard** (`a_bounded_boards_layout_reads_no_name`) asserts the bounded case on `sentinel-01-minimal` under a 60 x 60 mm bound, 8 seeds, 4.9 s. Its mutant (the rank's name key dropped, `pcb.rs` `canonical_rank`) fails it.
