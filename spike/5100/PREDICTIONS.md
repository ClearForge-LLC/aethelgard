# AET-WO-5100: predictions

These were committed on 2026-12-24 with `CLASSES.md`, before any place was read and before `places.sh` existed. Failed predictions are reported in `RESULTS.md` as information.

## What I had already seen

Predictions made blind to these would be dishonest, so here is what I saw before predicting:
- **The work order, the steering documents' family rows, and `1219`'s record** (`PRIOR.md`).
- **The file names** under each crate's `src/`, plus `ci/`, `container/`, `models/`, `bridge/` and `.github/workflows/`.
- **Source line counts per crate** (`src/`):

  | Crate | Lines |
  |---|---|
  | cli | 51,941 |
  | eda | 44,590 |
  | ir | 38,156 |
  | svd-hal | 15,484 |
  | twin | 13,353 |
  | chaos | 10,808 |
  | pincheck | 3,966 |
  | evolve | 3,379 |
  | hwdef | 1,559 |
  | kicad-lib | 404 |

- **A sizing grep:** the number of lines in each crate's `src/` matching an ST-token pattern close to `CLASSES.md` §5's list.

  | Crate | Lines | Files |
  |---|---|---|
  | svd-hal | 670 | 7 |
  | twin | 614 | 15 |
  | cli | 570 | 21 |
  | ir | 390 | 23 |
  | eda | 64 | 17 |
  | pincheck | 53 | 4 |
  | chaos | 39 | 5 |
  | hwdef | 28 | 1 |
  | evolve | 20 | 1 |
  | kicad-lib | 2 | 1 |

  In `ci/` and `.github/`, 47 lines across 10 files matched. The count outside `src/` (tests, data and outputs) was about 9,000.
- **Renode's `nrf52840.repl` and `stm32f4.repl`, and ArduPilot's `STM32F405xx.py`, are in container layers on Furnace** (file names only; none opened).

I had not opened any source file of the areas below.

## The areas

| # | Area | Files |
|---|---|---|
| A1 | The pin solve and clock tree, as IR code (`1219` did not class it) | `crates/aethelgard-ir/src/` functions: `solve.rs`, `clock.rs`, `kernel_clock.rs`, `vos.rs`, `ardupilot_clock.rs`, `silicon.rs`, `serial.rs`, `speeds.rs`, and others the scan finds |
| A2 | `svd-hal`'s generator and pin table | `crates/aethelgard-svd-hal/src/` |
| A3 | The firmware generator and its templates | `crates/aethelgard-cli/templates/`, `cli/src/firmware.rs`, `generate.rs`, `svd-hal/src/board/firmware.rs` |
| A4 | `emit`: KiCad, BOM, FAB-NOTES | `crates/aethelgard-eda/src/`, `aethelgard-kicad-lib` |
| A5 | The twin platform and `.repl` | `crates/aethelgard-twin/src/` (not `tviburi.rs`, `dshot.rs`, `timer.rs`), `twin/data/`, `models/renode/` |
| A6 | The Tviburi binding | `twin/src/tviburi.rs`, `cli/src/tviburi.rs`, `container/TVIBURI`, `check-tviburi.sh` |
| A7 | The DShot and timer models | `twin/src/dshot.rs`, `timer.rs` |
| A8 | The foreign judge and firmware ecosystems | `aethelgard-hwdef`, `cli/src/hwdef.rs`, `renode.rs`, `renode/foreign.rs`, `elf.rs`, `aethelgard-pincheck`, `ci/foreign-judge.sh`, `container/ardupilot*` |
| A9 | Held data and the image's tool set | `svd-hal/data/`, `container/Dockerfile`, `IMAGE`, `TOOLS-SOURCES.md`, `engine.Dockerfile` |
| A10 | CI | `.github/workflows/`, `ci/` |
| A11 | Everything else | the rest of `cli`, plus `chaos`, `evolve`, `bridge` |

## Predictions

**P1: total places.** 460 (range 300 to 700). So the WO's 400 threshold probably fires, and the method moves to `CLASSES.md` §6's mechanical rules plus a sample.

**P2: per area** (places, and the class split):

| Area | Places | S | A | N | V | D |
|---|---|---|---|---|---|---|
| A1 IR solver/clock | 70 | 30 | 25 | 10 | 5 | 0 |
| A2 svd-hal | 60 | 20 | 25 | 5 | 5 | 5 |
| A3 firmware gen | 40 | 10 | 20 | 5 | 5 | 0 |
| A4 emit | 35 | 3 | 5 | 15 | 10 | 2 |
| A5 twin platform | 60 | 20 | 25 | 10 | 5 | 0 |
| A6 Tviburi binding | 15 | 4 | 8 | 3 | 0 | 0 |
| A7 DShot/timer | 20 | 8 | 8 | 4 | 0 | 0 |
| A8 foreign judge/ecosystems | 60 | 25 | 20 | 10 | 5 | 0 |
| A9 held data/image | 20 | 3 | 0 | 0 | 2 | 15 |
| A10 CI | 25 | 10 | 0 | 5 | 8 | 2 |
| A11 rest | 55 | 10 | 10 | 20 | 15 | 0 |
| **Total** | **460** | **143 (31 %)** | **146 (32 %)** | **87 (19 %)** | **60 (13 %)** | **24 (5 %)** |

**P3:** A and S together are over half the places (about 63 %). Unlike the IR (93 % V keys), the code outside the schema is where the coupling lives, as `1219` F2 said.

**P4:** `emit` (A4) is the least coupled area. KiCad, the BOM and FAB-NOTES are chip-neutral except where they draw the MCU symbol, its footprint and the HSE crystal.

**P5:** the RP2350 column is `not held` in every cell (PRIOR G1). The second-family column is answerable (an equivalent or `none` from a held file) in under 25 % of S and A cells, all of them twin or hwdef cells.

**P6: `inv08`.** Over 85 % of A places are `no`: a sibling beside them leaves the H7 path byte for byte. The `risk` places are where an emitted string or a hash input carries an ST name: the `.repl` text, the hwdef text, the generated crate's source.

**P7: the boundary is five seams at most.**
- The part's pin and function table (`svd-hal`).
- The clock tree and supply (IR).
- The register facts and generated HAL (`svd-hal`).
- The twin platform (`twin`).
- The firmware ecosystem's board definition (`hwdef`).

Each holds one dispatcher (tie-break j) and one H7 sibling. No seam is needed in `eda`.

**P8:** no more than two `BUG` places. A bug is most likely where a specification can declare a part other than `STM32H753ZITx` and an H753 fact is still applied without a refusal.

**P9: tests outnumber places about 5:1 by ST-token lines.** The sizing grep found about 9,000 lines outside `src/` against about 2,450 in `src/`.

**P10:** of the in-flight work orders, `4420` (an image job) adopts no seam. `4424` (rail monitor) adopts none, because it works on power, not the chip. `4500` (Sentinel-02's specification shape) is where one seam, the `mcu` part dispatch, could land for free.
