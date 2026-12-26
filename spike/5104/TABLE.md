# AET-WO-5104 item 6: the table, the twin's needs, and a proposed order

**Base:** main `10f9e72e`. **Classes** follow 5103's reading of the WO, "as `5100` does":
- **D, data:** the RP2350 adds rows or a file.
- **A, adapter:** a family sibling with the same job; the caller stays.
- **R, rewrite:** a neutral key, type or rule must change shape.

**A place is listed when it broke or lied** in the probe (`PROBE.md`, step numbers) or the walk (`WALK.md`, row numbers). "Lied" means it gave an RP2350 an ST value and said ok. The `5101` column is that baseline's class from ST's side (`spike/5101/classes.tsv`, `spike/5100/places.tsv`).

## The headline

**Once the gates that refuse it are opened, an RP2350 board solves to ST register words, and `solve` exits 0.** The probe opened six: the power row (an H7 copy), the one-MCU guard, the `GPIO<n>` name rule, the UART list, and the UART and I²C kernel clocks (PROBE.md steps 1–10). Each gate the probe opened was an ST answer.
- **The clock** is the H7's reset tree (HSI 64 MHz, `vos: scale2`), from code that never asks the family.
- **The serial and I²C fields** are ST's `BRR` and `TIMINGR`, which the engine synthesized on the kernel clock the probe's arm supplied.
- **`bor_level` and `core_supply`** are ST's encodings, echoed unjudged.

**What the refusals stand on.** For a same-vendor part, aet1325 reported (bus 17:34Z) that the power row plus the guard were enough to reach the same output. For the RP2350, the refusals that held stand on ST names: the UART list, the `P[A-K]n` rule and the RCC mux. None asks "is this an RP2350". Each one would let the run through once a contributor taught it the RP2350's names. So the refusals are accidents of vocabulary, not checks.

## The places

| # | Place | `file:line` | 5101 | Class | Broke or lied | Evidence |
|---|---|---|---|---|---|---|
| 1 | The power table's MCU row for the part | `ir/data/power-parts.json` | D | **D** | broke, honestly | step 1, `PowerPartUnknown` |
| 2 | The MCU row's **schema**: four-entry `bor_*` arrays (ST's `BOR_LEV`), `rain_max_ohms` by ST ADC resolution, `spi_*` cited at `OSPEEDR 11` | `ir/power_parts.rs:1531` (`RawMcu`) | S fields | **R** | broke | step 1 (read); an RP2350 row cannot be written in these fields' meaning |
| 3 | "more than one `mcu` row" | `ir/power_parts.rs:3247` | D | **D** | broke | step 3; callers already key by part |
| 4 | `mcu.bor_level`, required, and `SolvedTopology.bor_level` | `ir/lib.rs:447`, `:1455`; solved `:774` | S | **R** | broke (required), then **accepted unjudged**: `3` echoed, judged only against ST's range (`lib.rs:4105`) | spec B; step 10 |
| 5 | `mcu.core_supply`, required, and `SolvedTopology.core_supply` | `ir/lib.rs:450`, `:1421`; solved `:777` | S | **R** | broke (required), then **accepted unjudged**: `"ldo"` echoed | spec D; step 10 |
| 6 | `serial::PERIPHERALS` as the solver's UART list, and its other readers | `ir/serial.rs:188`; `ir/solve.rs:1971`; others in WALK.md | D (list) | **A** | broke, worded as a fact about the table | step 4 |
| 7 | The solved topology's serial validator: the ST list again, `BRR` recomputed, ArduPilot's `SERIAL0_BAUD` | `ir/serial.rs:838`, `:874` | S/A | **A** | broke | step 9 |
| 8 | The power table's pin-name rule `P[A-K]<0..15>` | `ir/power_parts.rs:2943` | N | **A** | broke | step 6 |
| 9 | The board emitter's `pin_name` | `svd-hal/board.rs:1902` | N | **A** | not reached; same shape as 8 | read |
| 10 | `is_ft`: five-volt tolerance as ST's `FT` prefix; `io.pins.*.structure` codes | `ir/offboard.rs:124`; `power-parts.json` | S | **A** (plus D rows) | broke; **latent**: the RP2350's own "FT" holds 5.5 V only at IOVDD 3.3 V (3.63 V unpowered). As data, a row of 3630 above the supply with a 5500 ceiling reproduces both stated points through `IoFamily::limit`. It extrapolates between them, where the datasheet states nothing (WALK row 10) | step 5; datasheet PDF page 1332, `pins.tsv` |
| 11 | The UART kernel clock: H7 RCC mux by instance name | `ir/serial.rs:202`–`204`; raised `ir/solve.rs:876` | S | **A** | broke | step 7 |
| 12 | The I²C kernel clock by instance name; `I2C1` shared with the H7 | `ir/solve.rs:1266` | S | **A** | **latent**: the RP2350's `I2C1` would take the H7 arm unannounced (a compile warning on the probe's arm, not a measured wrong answer) | step 8, `unreachable_patterns` |
| 13 | `SolvedClock` and its solve (`clock.rs`, `kernel_clock.rs`, `vos.rs`: no family) | `ir/clock.rs`; `ir/vos.rs` | S | **R** | **lied, engine alone** (HSI 64 MHz, `vos: scale2`) | step 10; aet1325's F405 the same |
| 14 | `SolvedSerialPort.brr` | `ir/serial.rs` (`solve_brr`) | S | **R** | **lied, on the probe's kernel-clock arm** (`556`) | step 10 |
| 15 | `i2c_timings.*.cr1` and `timingr` | `ir/solve.rs` (I²C synthesis) | S | **R** | **lied, on the probe's kernel-clock arm** (three `TIMINGR` words) | step 10 |
| 16 | `pin_speeds` (an `OSPEEDR` grade) | `ir/solve.rs:829`; `ir/speeds.rs:29` | S | **R** | **unreached**: `0` is the default for a non-SPI net (`solve.rs:846`), and the `OSPEEDR` table was never consulted | step 10; WALK row 11 |
| 17 | `of(part).unwrap_or(Family::H7)` | `ir/solve.rs:53`, `:64`; `ir/offboard.rs:401` | A | **A** | **latent**: any unheld part is solved as the H7's | read; their comments say so |
| 18 | `reserved_pins`'s arm | `ir/solve.rs:30` | A | **A** | broke (E0004) | step 0 |
| 19 | The pin-table loader pinned to the H7: `PART`, `MCU_FILE`/`MCU_SHA256`, `RefName` check | `svd-hal/lib.rs:22`–`28`, `:68`, `:101` | A | **A** (plus a D file) | broke (E0004) | step 0; aet1325, as reported on the bus at 17:34Z |
| 20 | `pincheck` and `hwdef` arms | `pincheck/lib.rs:483`; `hwdef/lib.rs:483` | A | **A** | broke (E0004) | step 0. `hwdef` stays a refusal: no ArduPilot port, none required |
| 21 | The schematic's part gate (`matches!` H7) and its constant symbol and footprint | `eda/schematic.rs:1763`, `:811` | A | **A** | broke, honestly | `generate` (PROBE.md); aet1325 widened it to an H7 symbol |
| 22 | The twin's platform: `using "platforms/cpus/stm32h753.repl"` | `twin/platform.rs:838` | A | **A** (Tviburi side) | not reached here | aet1325 bus 17:34Z |

**Tally:** 22 places.
- **D: 2** (places 1 and 3).
- **A: 13** (places 6–12 and 17–22; four of them, places 10, 19, 21 and 22, also need data).
- **R: 7** (places 2, 4, 5 and 13–16).

(The adversarial pass corrected the first tally of A 14 and R 6.)

**What the lies are:**
- **Lied, engine alone:** place 13, the clock.
- **Lied, given the probe's kernel-clock arms:** places 14 and 15. The ST synthesis ran on an injected clock.
- **Accepted unjudged:** places 4 and 5. The spec's ST values are echoed, and no per-family meaning is checked.
- **Latent:** places 12 and 17, and place 10 beside its break.
- **Unreached:** places 9, 16 and 22.

All of them sit in the solved topology's ST-meaning fields, or in the name-keyed functions that feed them. The SPI path (`OSPEEDR`, `vos::limit_hz`) was not probed (PROBE.md, "Not probed").

## Farfield (item 5)

Farfield's seam is declared data, chip-blind: the stackup, the outline region, the footprint and keep-out, the matching network, and the 50 Ω feed (Farfield `docs/architecture.md` §4, `RUL-01`, `OQ-03`). None of it names the MCU. So the RP2350 changes nothing at the seam.

The 2.4 GHz part of a Pico 2 W design is the radio, not the RP2350. The Pico 2 W datasheet (relayed, `pico-2-w-datasheet.pdf`, PDF pages 5, 8 and 18) says:
- the radio is an Infineon CYW43439, on the board, with an antenna licensed from Abracon;
- it is "connected via SPI to the RP2350". Four GPIOs carry it:
  - GPIO23, power on;
  - GPIO24, data and IRQ on one line;
  - GPIO25, chip select;
  - GPIO29, the clock, shared with the VSYS ADC.

`pins.tsv` shows the bus cannot be the hardware SPI: GPIO29's FUNCSEL has no SPI clock (its F1 is `spi1_ss_n`), and the data runs on a single shared line. The pico-sdk settles it as PIO. `pico_cyw43_driver/cyw43_bus_pio_spi.c` (sha256 `e7b73256…ab66`, pico-sdk 2.3.1) claims a PIO state machine for the bus pins, and `boards/pico2_w.h` names them `CYW43_DEFAULT_PIN_WL_REG_ON` 23 and `WL_DATA_OUT`/`IN` 24.

So the bus lands in **Aethelgard's** pin solve, as a PIO function on a few pins: one more FUNCSEL column, data (WALK row 2). The antenna, with its keep-out and feed, lands in Farfield's existing seam whatever the MCU. One note for Farfield's `OQ-03`: a chip-down radio (not a certified module) makes the matching network Farfield's, as `RUL-01` already allows. **No Farfield work.**

## Proposed order of first work orders (item 6)

Each one is small and lands on its own. The first comes before any RP2350 data, because it closes the headline for every family.

**Aethelgard:**
1. **Refuse ST meanings for a family that is not the H7** (places 4, 5, 13–17). Every solved field whose meaning is an ST register (`clock`, `brr`, `cr1`/`timingr`, `bor_level`, `core_supply`, `pin_speeds`) is produced only on an `H7` arm, and refused by name otherwise. `of(part).unwrap_or(Family::H7)` becomes a refusal.
   - This needs no RP2350 data: the probe's step 10 becomes a named refusal.
   - aet1325's F405 gets the same fix.
   - Proven by the probe's spec-C run turning red.
2. **The family-shaped schema** (places 2, 4, 5, 13–15). The MCU row and the solved fields become per-family (the H7's unchanged; byte-identical topologies on every example as the proof).
   - This is the one rewrite step, and the R count (7) lives here.
   - A spike first if the architect wants the shape argued, since it touches `RUL-16`'s copy contract.
3. **The RP2350 pin table and names** (places 6, 8, 9, 10, 18, 19, 20), from `pins.tsv` (held).
   - The table: `GPIO<n>` arms in the power-table loader and the board emitter, taking the package's range (0–29 on QFN-60).
   - The lists: the UART list and the I²C list from the family, not `serial::PERIPHERALS`.
   - The pins: an empty `reserved_pins` arm (SWD and XOSC are dedicated pins), the FT and ADC rows in `io.families` (place 10, data), and an `is_ft` sibling that does not match on the name.
4. **The RP2350 clock tree and the PL011/DW synthesis** (places 7, 11, 12, 14, 15): `UARTIBRD`/`UARTFBRD`, `IC_*_HCNT`/`LCNT`, from the reset clocks (XOSC, PLL_SYS) in the SVD.
5. **The schematic part and footprint** (place 21), after the owner rules on a symbol source.

**Tviburi**, independent of the order above:
1. **An RP2350 `.repl` with named refusals** (place 22): CPU, NVIC, memories and PL011 at the SVD bases. Each unmodelled block that boot touches (RESETS, XOSC, PLL_SYS/USB, CLOCKS, TICKS, TIMER0/1, BOOTRAM, and the bootrom itself) is a named refusal, not a silent tag. Sized and listed in TWIN.md.
2. **The atomic register aliases** (`+0x1000` XOR, `+0x2000` SET, `+0x3000` CLR). Every SDK peripheral write goes through them (`static.out`), so a model that ignores them reads as working and is wrong.
