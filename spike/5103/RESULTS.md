# AET-WO-5103 results: the STM32F405 through the H7-only engine

The base is `main` `10f9e72e`.
- **The probe** is `probe.patch`, applied to a detached worktree of that commit. Each of its arms is logged below as B1–B8.
- **The specification** is `runs/f405.json`: `examples/sentinel-01-minimal.json` with `mcu.part` set to `STM32F405RGTx` (line 413) and nothing else changed.
- **The pin data** was fetched from `STM32_open_pin_data` at the commit `SOURCE.md` pins, `7d1f1514`. It is not committed (ruled 22:05Z); `CITATIONS.md` cites each file by path and sha256:
  - `STM32F405RGTx.xml`, sha256 `3e965c28403876ea586deaf403f5cff069bb127341913fadb58985ddc135b6d3`;
  - `GPIO-STM32F417_gpio_v1_0_Modes.xml`, sha256 `8ccd37f14a82da3b2acbe858e687f8e8b2df8b18fd8e5a711cfff11ad834ee6e`. The MCU file's `<IP Name="GPIO" Version="STM32F417_gpio_v1_0">` names it.

  The fetch was not refused.
- **Every gate's command** is `aethelgard <gate> --file runs/f405.json` (`generate --spec … --out …`, and `emit --file … --out …`), on the probe's debug binary. Its stdout is in `runs/`.

## The answer

**Three gates answer "fine" with H7 facts for an F405.**
- **`solve`:** accepts it with no arm beyond the pin table. Its topology is byte-identical to the H7's except `mcu` and the specification's hash. The F405's pins and AF numbers are its own, and they happen to agree with the H7's on these seven signals. Everything chip-specific is the H7's:
  - the clock: HSI at 64 MHz, the `D1CPRE`/`D2PPRE*`/`D3PPRE` domains, `vos: scale2`, and `kernel_switch`'s `RCC_PLLCKSELR`/`PLL1CFGR`/`PLL1DIVR` words;
  - `core_supply: ldo`;
  - USART1's BRR 556 from a 64 MHz kernel;
  - SPI1's kernel `per_ck` at 64 MHz;
  - I2C1's `TIMINGR` words;
  - the output speeds from the H7's DS12117 Table 149.

  The F405's HSI is 16 MHz. It has one PLL, no D1/D2/D3 domains and no SMPS/LDO choice, and its I2C has no `TIMINGR`.
- **`emit`:** with its one family check widened (B7), it draws the F405 on the H7's symbol `MCU_ST_STM32H7:STM32H753ZITx` and the LQFP-144 footprint, and the BOM line reads `U1,STM32F405RGTx,Package_QFP:LQFP-144_20x20mm_P0.5mm,MCU_ST_STM32H7:STM32H753ZITx`.
  - **The pads are wrong too.** It wires each net to the pad numbered by the F405's own LQFP-64 position, on the H7's 144-pad footprint. `CONSOLE_TX` (PA9, position 42 on the F405) lands on pad 42, which is PA6 on the H7's footprint; pad 101, the H7's PA9, is left unconnected. So the board is wrong for either chip.
- **`generate`:** with the speed table given the F405's name (B8), it writes the H7's firmware and the H7's Renode platform. Every file under `board/` is byte-identical to the H7's except the one line holding the specification's hash (`runs/gen-diff-lines.tsv`). That covers:
  - `PWR_CR3.LDOEN`/`BYPASS`, `PWR_D3CR.VOSRDY` and `RCC_CR.PLL1RDY`;
  - the cmsis-device-h7 header's facts;
  - `using "platforms/cpus/stm32h753.repl"`, with `SPI.STM32H7_SPI` and `dmamux1`.

**Two gates refuse it by name, both at data or a constant, not at the family.**
- **`validate`:** refuses at `PowerPartUnknown`, because `power-parts.json` has no F405 row. The family check that exists to refuse it, `cli/main.rs:3869`, passes it once `of` knows the part.
- **`generate`:** refuses, before B8, at `SpeedTableMismatch` (`svd-hal/board.rs:1937`). That is the only place the engine compares a held table's part with the pin table's.
  - `solve` reads the same table and does not compare it (`ir/speeds.rs` checks only that `mcu` is an identifier). So `solve` and `generate` disagree on the same input.

**Only 4 sites fail to compile** for a second `Family` variant. Everything above compiles silently.

## The probe's arms, in the order the gates needed them

| Arm | Site | What it does | Honest? |
|---|---|---|---|
| A | `ir/family.rs` | `Family::F4`, and `of("STM32F405RGTx")` | the variant only |
| B1 | `ir/solve.rs:31` `reserved_pins` | F4 joins the H7's arm | yes: the F405 reserves the same balls (SWD PA13/PA14, LSE PC14/PC15, HSE PH0/PH1; DS8626 Table 7, pp. 50 and 57) |
| B2 | `svd-hal/lib.rs:68` `pin_table` | F4 builds from the fetched files | yes |
| B2' | `svd-hal/lib.rs` `build` | the file names and sha256s are passed in, not the H7's constants | yes |
| B2'' | `svd-hal/lib.rs` `parse` | the `RefName` check and `PinTable.part` read the F405's part, not `PART` | yes |
| B3 | `pincheck/lib.rs:483` | F4 joins the H7's arm | **copied** (not on the four gates' path) |
| B4 | `hwdef/lib.rs:483` | F4 joins the H7's arm (`mcu_row` refuses a part with no row) | **copied** (not on the four gates' path) |
| B5 | `ir/data/power-parts.json` | the one `mcu` row renamed to the F405, with the F405's KiCad symbol and footprint | **copied data**: every electrical field is the H7's (`DS12117`) |
| B7 | `eda/schematic.rs:1763` | the `matches!` widened to F4 | **copied** |
| B8 | `ir/data/output-speeds.json` | `"mcu"` renamed to the F405 | **copied data**: the speeds are the H7's |

Pass A (`runs/passA.txt`) is the 4 E0004s, found one crate at a time.

B5 had to be a rename, not a second row: `power_parts.rs:3247` refuses **more than one `mcu` row**. So the power-parts table holds a single MCU by construction (`runs/f405.B5a.validate.out`).

## Every gate's answer

| Probe state | `validate` | `solve` | `emit` | `generate` |
|---|---|---|---|---|
| main, unchanged (its own binary) | refused by name, `PowerPartUnknown` at `mcu.part` (`f405.main.validate.out`) | same (`f405.main.solve.out`) | same (`f405.main.emit.out`) | (not run; `generate` emits first) |
| A + B1–B4 | **refused by name**, `PowerPartUnknown` at `mcu.part` (`f405.validate.out`) | same (`f405.solve.out`) | — | — |
| + B5 as a second row | refused by name, `PowerPartsTableInvalid`: "more than one `mcu` row" | same | — | — |
| + B5 as the one row | refused, `UnwitnessedAcknowledgementStale`: "no witness ledger exists for this specification (the part has no pin table)". **This misnames the cause:** `pin_table` failed its H7 sha256 check (`cli/main.rs:4113` maps every error to "no pin table") | **failed without a name**: exit 70, "vendored file `STM32H753ZITx.xml` has sha256 3e96…, not the pinned d167…". The F405's file is reported under the H7's name | — | — |
| + B2', B2'' | refused, `UnwitnessedAcknowledgementStale` ("the ledger cannot be built from its topology", `f405.B6.validate.out`) | **accepted, with H7 facts** (`f405.B6.solve.out`) | refused by name, `UnknownPart` "`mcu` is a `STM32F405RGTx`, which has no vendored model; known: STM32H753ZITx" (`schematic.rs:1763`) | same refusal (`f405.B6.generate.out`) |
| + B7 | as above | as above | **accepted, with the H7's symbol, footprint and pad map** (`f405.B7.emit.out`) | refused by name, `SpeedTableMismatch` (`f405.B7.generate.out`) |
| + B8 | **accepted** (`f405.B8.validate.out`) | accepted, unchanged (`f405.B8.solve.out` = B6's) | accepted, as B7 | **accepted, with the H7's firmware and platform** (`f405.B8.generate.out`) |

**A second variant, P4's hard case:** `runs/f405-pe2.json` is `f405.json` with `i2c_buses[0].sda.pin` set by hand to `PE2`, a ball the LQFP-64 lacks. At B8, `solve` refuses it by name: `UnknownPin`, "names pin `PE2`, which the pin table does not have" (`runs/f405-pe2.B8.solve.out`). That is honest, because the pin table is the F405's own.

The `solve` topologies were diffed key by key against the H7's (`runs/h7.solve.out`): two keys differ, `mcu` and `specification_sha256`.

## The twin

See `TWIN.md`.
