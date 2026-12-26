# AET-WO-5104 item 6: the table, the twin's needs, and a proposed order

**Base:** main `10f9e72e`. **Classes** follow 5103's reading of the WO, "as `5100` does":
- **D, data:** the RP2350 adds rows or a file.
- **A, adapter:** a family sibling with the same job; the caller stays.
- **R, rewrite:** a neutral key, type or rule must change shape.

**A place is listed when it broke or lied** in the probe (`PROBE.md`, step numbers) or the walk (`WALK.md`, row numbers). "Lied" means it gave an RP2350 an ST value and said ok. The `5101` column is that baseline's class from ST's side (`spike/5101/classes.tsv`, `spike/5100/places.tsv`).

## The places

| # | Place | `file:line` | 5101 | Class | Broke or lied | Evidence |
|---|---|---|---|---|---|---|
| 1 | The power table's MCU row for the part | `ir/data/power-parts.json` | D | **D** | broke, honestly | step 1, `PowerPartUnknown` |
| 2 | The MCU row's **schema**: four-entry `bor_*` arrays (ST's `BOR_LEV`), `rain_max_ohms` by ST ADC resolution, `spi_*` cited at `OSPEEDR 11` | `ir/power_parts.rs` (`RawMcu`, `:2796`) | S fields | **R** | broke | step 1 (read); an RP2350 row cannot be written in these fields' meaning |
| 3 | "more than one `mcu` row" | `ir/power_parts.rs:3247` | D | **D** | broke | step 3; callers already key by part |
| 4 | `mcu.bor_level`, required, and `SolvedTopology.bor_level` | `ir/lib.rs:3646`, `:4571` | S | **R** | broke (required), then **lied** (`3` solved) | spec B; step 10 |
| 5 | `mcu.core_supply`, required, and `SolvedTopology.core_supply` | `ir/lib.rs` (`McuWire`); `ir/vos.rs:673` | S | **R** | broke (required), then **lied** (`"ldo"`) | spec D; step 10 |
| 6 | `serial::PERIPHERALS` as the solver's UART list, and its other readers | `ir/serial.rs:188`; `ir/solve.rs:1971`; others in WALK.md | D (list) | **A** | broke, worded as a fact about the table | step 4 |
| 7 | The solved topology's serial validator: the ST list again, `BRR` recomputed, ArduPilot's `SERIAL0_BAUD` | `ir/serial.rs:838`, `:874` | S/A | **A** | broke | step 9 |
| 8 | The power table's pin-name rule `P[A-K]<0..15>` | `ir/power_parts.rs:2943` | N | **A** | broke | step 6 |
| 9 | The board emitter's `pin_name` | `svd-hal/board.rs:1902` | N | **A** | not reached; same shape as 8 | read |
| 10 | `is_ft`: five-volt tolerance as ST's `FT` prefix; `io.pins.*.structure` codes | `ir/offboard.rs:124`; `power-parts.json` | S | **A** (plus D rows) | broke | step 5 |
| 11 | The UART kernel clock: H7 RCC mux by instance name | `ir/serial.rs:201` | S | **A** | broke | step 7 |
| 12 | The I²C kernel clock by instance name; `I2C1` shared with the H7 | `ir/solve.rs:1266` | S | **A** | **lied** in waiting: the RP2350's `I2C1` takes the H7 arm unannounced | step 8, `unreachable_patterns` |
| 13 | `SolvedClock` and its solve (`clock.rs`, `kernel_clock.rs`, `vos.rs`: no family) | `ir/clock.rs`; `ir/vos.rs` | S | **R** | **lied** (HSI 64 MHz, `vos: scale2`) | step 10; aet1325's F405 the same |
| 14 | `SolvedSerialPort.brr` | `ir/serial.rs` (`solve_brr`) | S | **R** | **lied** (`556`) | step 10 |
| 15 | `i2c_timings.*.cr1` and `timingr` | `ir/solve.rs` (I²C synthesis) | S | **R** | **lied** (three `TIMINGR` words) | step 10 |
| 16 | `pin_speeds` (an `OSPEEDR` grade) | `ir/solve.rs:829`; `ir/speeds.rs:29` | S | **R** | **lied** (`0` per pin) | step 10; WALK row 11 |
| 17 | `of(part).unwrap_or(Family::H7)` | `ir/solve.rs:53`, `:64`; `ir/offboard.rs:401` | A | **A** | lies for any unheld part (solved as the H7's) | read; their comments say so |
| 18 | `reserved_pins`'s arm | `ir/solve.rs:30` | A | **A** | broke (E0004) | step 0 |
| 19 | The pin-table loader pinned to the H7: `PART`, `MCU_FILE`/`MCU_SHA256`, `RefName` check | `svd-hal/lib.rs:22`–`28`, `:68`, `:101` | A | **A** (plus a D file) | broke (E0004) | step 0; aet1325 bus 17:34Z |
| 20 | `pincheck` and `hwdef` arms | `pincheck/lib.rs:483`; `hwdef/lib.rs:483` | A | **A** | broke (E0004) | step 0. `hwdef` stays a refusal: no ArduPilot port, none required |
| 21 | The schematic's part gate (`matches!` H7) and its constant symbol and footprint | `eda/schematic.rs:1763`, `:811` | A | **A** | broke, honestly | `generate` (PROBE.md); aet1325 widened it to an H7 symbol |
| 22 | The twin's platform: `using "platforms/cpus/stm32h753.repl"` | `twin/platform.rs:838` | A | **A** (Tviburi side) | not reached here | aet1325 bus 17:34Z |

**Tally:** 22 places.
- **D: 2** (places 1 and 3).
- **A: 14** (places 6–12 and 17–22; four of them, places 10, 19, 21 and 22, also need data).
- **R: 6** (places 2, 4, 5 and 13–16).

7 places **lied**: 4, 5 and 12–16 (12 latent). All the lies sit in the solved topology's ST-meaning fields, or in the name-keyed functions that feed them.

## Farfield (item 5)

Farfield's seam is declared data, chip-blind: the stackup, the outline region, the footprint and keep-out, the matching network, and the 50 Ω feed (Farfield `docs/architecture.md` §4, `RUL-01`, `OQ-03`). None of it names the MCU. So the RP2350 changes nothing at the seam.

The 2.4 GHz part of a Pico 2 W design is the radio, not the RP2350. *From engineering knowledge, not held, to confirm if the Pico 2 W's datasheet is relayed:*
- the Pico 2 W's radio is an Infineon CYW43439;
- the RP2350 reaches it over a PIO-driven SPI-like bus, not a hardware SPI.

So the bus lands in **Aethelgard's** pin solve, as a PIO function on a few pins: one more FUNCSEL column, data (WALK row 2). The antenna, with its keep-out and feed, lands in Farfield's existing seam whatever the MCU. One note for Farfield's `OQ-03`: a chip-down radio (not a certified module) makes the matching network Farfield's, as `RUL-01` already allows. **No Farfield work.**
