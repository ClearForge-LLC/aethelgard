# AET-WO-5103: every place that broke or lied for the F405, classed D / A / R

The classes are `spike/5100/CLASSES.md`'s, applied to what was measured here:
- **D:** data a second part supplies;
- **A:** an adapter, an arm or a parameter where the shape holds;
- **R:** a rewrite, where the H7's shape does not hold for the F4.

`5100`/`5101` is the baseline place, with its class there. **new** marks a place neither audit lists. Lines are on `main` `10f9e72e`.

**How each place showed:**
- **E0004:** failed to compile.
- **refused:** refused by name.
- **lied:** accepted with an H7 fact.
- **misnamed:** refused under a wrong name or cause.

## M1, the part

| # | Place | Baseline | How it showed | Class | What a real F4 arm needs |
|---|---|---|---|---|---|
| 1 | `ir/src/family.rs:18` `of` | new (`5102`) | the dispatcher | D | the part string's row |
| 2 | `ir/src/solve.rs:31` `reserved_pins` | P372 A | E0004 | A | an F4 arm. Its facts equal the H7's (PA13/PA14, PC14/PC15, PH0/PH1) |
| 3 | `svd-hal/src/lib.rs:68` `pin_table` | P629 A | E0004 | A + D | an arm and the two fetched files |
| 4 | `svd-hal/src/lib.rs:26-31` the file name and sha256 constants | R-A2-17 D | misnamed: exit 70, "vendored file `STM32H753ZITx.xml` has sha256 3e96…" for the F405's file | D | the F405's names and hashes |
| 5 | `svd-hal/src/lib.rs:106` `build` | L2R-29 A | misnamed (as 4) | A | the files passed in, per part |
| 6 | `svd-hal/src/lib.rs:190` `parse`'s `RefName` check | R-A2-1 A, L2R-31 A | refused: "`STM32H753ZITx.xml` is not the <Mcu> of STM32H753ZITx" | A | check against the part asked for |
| 7 | `svd-hal/src/lib.rs:269` `part: PART.into()` | **new** | would have labelled an F405 table the H7's, had 6 not refused first | A | the part asked for |
| 8 | `ir/data/power-parts.json` (no F405 row) | D | refused, `PowerPartUnknown` | D | an F405 row from DS8626, cited |
| 9 | `ir/src/power_parts.rs:3247` "more than one `mcu` row" | **new** | refused, `PowerPartsTableInvalid`. The table holds one MCU by construction | A | lift the rule. Its readers (`supervisor.rs:390`, `:527`, `pin_devices.rs:787`, `names.rs:200`) already look up by part |
| 10 | `ir/src/solve.rs:53`, `:64` and `ir/src/offboard.rs:401`, `unwrap_or(Family::H7)` | P374 N, P309 A | not reached for F4. They still solve any unknown part as the H7 | A | a refusal (M2's stated plan) |
| 11 | `cli/src/main.rs:3869` `pin_table`'s family check | new (`5102`) | passes F4, as built | — | nothing: it refuses `None` only |
| 12 | `cli/src/main.rs:4113` the ledger's "the part has no pin table" | P114 V | misnamed: every `pin_table` error, the hash check included, reads as "no pin table" | A | name the error's kind |

## M2, the clock and supply: where `solve` lied

| # | Place | Baseline | How it showed | Class | What a real F4 arm needs |
|---|---|---|---|---|---|
| 13 | `ir/src/motor.rs:293` `SolvedClock`, its serialised fields `d1cpre`, `hpre`, `d1ppre`, `d2ppre1`, `d2ppre2`, `d3ppre`, `timpre`, `vos`, `kernel_switch` | `5101` §4 (T S) | lied: the H7's domains for an F405 | **R** | an F4 shape: one AHB and two APBs, PLL M/N/P/Q, and `PWR_CR.VOS`. It is serialised into every topology (`INV-08`), so it is a schema change |
| 14 | `ir/src/motor.rs:346` the reset clock, HSI at 64 MHz | P285 S | lied: the F405's HSI is 16 MHz | R | an F4 reset tree |
| 15 | `ir/src/motor.rs:488` `from_rcc` | P292 S | lied (through 13) | R | an F4 decode of `RCC_CFGR`/`RCC_PLLCFGR` |
| 16 | `ir/src/solve.rs:1153` `hsi_switch_words` | P385 S | lied: `PLLCKSELR`, `PLL1CFGR`, `PLL1DIVR` words | R | F4 PLL words in an F4 shape |
| 17 | `ir/src/silicon.rs:99` `per_ck_at_reset`, and `:190` `spi_kernel_on` | P350 S, P353 S | lied: SPI1 on `per_ck` at 64 MHz. On the F405, SPI1 is clocked by PCLK2 | R | no kernel select on F4: the bus clock |
| 18 | `ir/src/solve.rs:1333` `synthesize_timingr` | P390 A | lied: `i2c_timings.timingr`. The F405's I2C (v1) has `CR2.FREQ`, `CCR` and `TRISE`, and no `TIMINGR` | **R** | an I2C v1 timing solve and its own serialised field |
| 19 | `ir/src/serial.rs:220` `solve_brr` | P336 A | lied, through its kernel clock (BRR 556 at 64 MHz) | A | the formula holds (`USARTDIV`, oversampling 16). Its kernel comes from the F4 tree |
| 20 | `ir/src/vos.rs:157` `limit_hz` and `:455` `flash_at_reset` | P404 S, P411 S | lied: `vos: scale2` and the H7's flash latency | R | F4's VOS scales and its `FLASH_ACR` table (RM0090 Table 11, p. 81; `CITATIONS.md`) |
| 21 | `ir/src/solve.rs:516` `core_supply` | P376 A | lied: `ldo`. The F405 has one regulator and no choice | A | an F4 refuses any declared mode but its own |
| 22 | `ir/src/speeds.rs:340` `parse_output_speeds` | P400 A | lied in `solve`: `pin_speeds` from DS12117 Table 149. Refused in `generate` (row 25) | A + D | compare `mcu` with the part in `solve` too, and give it an F405 table (DS8626) |

## M3, register facts and the firmware: where `generate` lied

| # | Place | Baseline | How it showed | Class | What a real F4 arm needs |
|---|---|---|---|---|---|
| 23 | `svd-hal/src/board.rs:1661-2904`, the oracle's clock and supply plan (`HsePlan`, `SwitchPlan`, `cr_words`, `cfgr_word`, `FlashFacts`, `PwrFacts`, `VOS_SCALE2_CODE`, `supply_bits`, `d3cr_scale2`, `clock_facts`, `select_code`) | P492–P538, all S | lied: the F405's firmware writes `PWR_CR3.LDOEN`/`BYPASS`, waits on `PWR_D3CR.VOSRDY` and `RCC_CR.PLL1RDY` (`runs/board.rs.diff`: the specification's hash only) | **R** | an F4 power-up and clock sequence |
| 24 | `svd-hal/src/cmsis.rs` (the cmsis-device-h7 header and its pinned hash) | P627 A, P628 S, R-A2-11..13 | lied: every generated file cites `stm32h753xx.h` | D + A | cmsis-device-f4's `stm32f405xx.h`, and a parser arm where its layout differs |
| 25 | `svd-hal/src/board.rs:1937` `SpeedTableMismatch` | P506 A | refused by name, correctly | — | nothing |
| 26 | `generate`'s `link.x` | (in 23's area) | correct by coincidence: the F405 also has 1 MB of flash at `0x08000000` and 128 KB of SRAM at `0x20000000`. The comment says `D1_DTCMRAM_BASE` | A | the memory map from the part's facts |

## M1/M3, the board: where `emit` lied

| # | Place | Baseline | How it showed | Class | What a real F4 arm needs |
|---|---|---|---|---|---|
| 27 | `eda/src/schematic.rs:1763` `design`'s `matches!` | P222 A | refused by name (`UnknownPart`, "known: STM32H753ZITx") | A | an F4 arm, with 28–29 |
| 28 | `eda/src/schematic.rs:811` `MCU`, and `pcb.rs:4460-4461` | **new** | lied (with 27 widened): the H7 symbol and footprint for any part. The power-parts row's `symbol` and `footprint` are not read for the MCU | A | read the row's symbol and footprint |
| 29 | `eda/src/library.rs:89`, `:185`, `:655` (the vendored symbol and footprint list) | P216 D | lied (through 28) | D | the F405's KiCad symbol and LQFP-64 footprint, vendored |
| 30 | the pad map (emit's pin positions) | (in P222's area) | **lied: the F405's LQFP-64 positions on the H7's LQFP-144 pads.** `CONSOLE_TX` on pad 42 (the H7's PA6); pad 101 (the H7's PA9) unconnected | A | follows once 28–29 draw the part's own package |

## M4, the twin

| # | Place | Baseline | How it showed | Class | What a real F4 arm needs |
|---|---|---|---|---|---|
| 31 | `twin/src/platform.rs:838` `using "platforms/cpus/stm32h753.repl"`, and its peripheral blocks (`SPI.STM32H7_SPI`, `dmamux1`, the H7's IRQs) | P698 A | lied: `generate` wrote the H7 platform for the F405 | **R** | an F4 emitter: Renode's F4 models, IRQs, and DMA streams with no DMAMUX |
| 32 | `twin/src/platform.rs:53` `STOCK_FILE` and the include chain | P689 D | (as 31) | D | `platforms/cpus/stm32f4.repl`'s chain and hashes |
| 33 | `twin/src/guard.rs:240` the package map | P669 A | see `TWIN.md` | A | an F405 row |

## The tally against `5101`'s baseline

- **Places:** 33 in all. 28 are in the baseline. 5 are new: rows 1 and 11 are `5102`'s own, and rows 7, 9 and 28 are missed by both audits.
- **Classes:**

  | Class | Count | Places |
  |---|---|---|
  | R | 9 | 13–18, 20, 23, 31: the clock shape and its words, the SPI kernel, the I2C timing, VOS and flash, the firmware's power-up, the twin's platform |
  | A | 14 | 2, 5–7, 9, 10, 12, 19, 21, 26–28, 30, 33 |
  | D | 5 | 1, 4, 8, 29, 32 |
  | A + D | 3 | 3, 22, 24 |
  | none needed | 2 | 11, 25 |

  Row 26 is classed A: right today by coincidence, it needs the map from the part.
- **Where the R places fall:** all 9 are in M2, M3 and M4. M1 is A and D throughout.
- **The S places of `5101`:** every S place the F405 reached lied. None refused. The A places split: those on the part path refused (rows 2, 3, 5, 6, 27), and those on the clock path lied (rows 18–22).

## The order a real F4 arm would take

1. **M1's refusals first** (rows 10, 12, 27, 28). Every `unwrap_or(H7)` becomes a refusal. Each place that lied gets an F4 arm that refuses by name. So `solve`, `emit` and `generate` refuse an F405 before any F4 fact exists. This closes the lie without modelling anything.
2. **M1's data** (rows 3–9, 22, 29): the pin table per part, the multi-MCU power table with an F405 row, the F405 speed table, and its symbol and footprint. After this, `emit` can draw an honest F405 board.
3. **M2's shape** (rows 13–21): an F4 clock tree as its own module, behind a `SolvedClock` that is per family. This is the `INV-08` schema change `5101` §4 names, and the largest piece.
4. **M3** (rows 23–24, 26): the F4 firmware's power-up and clock from cmsis-device-f4.
5. **M4** (rows 31–33): an F4 platform emitter, then the guards (Tviburi's are H7-only; `TWIN.md`).
