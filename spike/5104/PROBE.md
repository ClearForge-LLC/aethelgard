# AET-WO-5104 item 3: the probe, each gate's answer

**Base:** main `10f9e72e`; every `file:line` is main's. Branch `probe/aet-5104` (local, throwaway, never pushed). Its diff against main, less the generated `power-parts.json`, is `probe/probe.patch` (58 insertions, 2 deletions, 7 files). `probe/power-row.py` regenerates the JSON change.

**The specifications** come from `probe/make-specs.py`, run on main's `examples/sentinel-01-minimal.json`. Each run's stdout and exit code are in `probe/<command>-<spec><step>.out`.
- **A:** `mcu.part: "RP2350A"`, the SPI flash removed (one MCU, one UART console, one I²C sensor (BME280), power). Every other key is kept.
- **B:** A, less `mcu.bor_level`, `mcu.core_supply` and the ST register acknowledgements.
- **C:** A, less the acknowledgements only.

**The pin table is synthetic.** `svd-hal`'s `probe_rp2350()` gives six GPIOs `UART0/1_TX/RX` at FUNCSEL 2 and `I2C0_SDA/SCL` at FUNCSEL 3. It tests the gates, not the data; `pins.tsv` is the held table.

**What each class means here:**
- **H** is honest: a refusal that names the RP2350 or the missing fact.
- **ST** is a refusal or a value that answers with an ST fact.
- **LIE** is an acceptance that carries an ST value for the RP2350.

## The compile inventory (step 0)

Adding `Family::Rp2350` and `of("RP2350A")` (`ir/family.rs:11`, `:20`) breaks the build at **4** match sites:
- `ir/solve.rs:31` (`reserved_pins`)
- `svd-hal/lib.rs:68` (`pin_table`)
- `pincheck/lib.rs:483` (`named`)
- `hwdef/lib.rs:483` (the hwdef MCU row)

**Four other sites see the family and compile without a word:**
- `ir/solve.rs:53` and `ir/solve.rs:64` (`all_reserved` and its sibling) and `ir/offboard.rs:401` take `of(part).unwrap_or(Family::H7)`. A part no family holds is solved as the H7's (their own comment: "M2 replaces this default with a refusal").
- `eda/schematic.rs:1763` is a `matches!(…, Some(Family::H7))`, which refuses every other family as `UnknownPart`.
- `cli/main.rs:3869` (`mcu_family`) passes any held family through.

The same four E0004s appear in aet1325's F405 probe (`AET-WO-5103`, bus 17:34Z), so the inventory is the seam's, not the vendor's.

The arms the probe added:
- `reserved_pins` → `Vec::new()`: SWD and the crystal are dedicated pins on the RP2350, to be cited from the datasheet;
- `pin_table` → the synthetic table;
- `pincheck` → pass through;
- `hwdef` → `UnknownMcu`: there is no ArduPilot port, and none is required.

## The gates, in the order the RP2350 meets them

| Step | Spec, command | Answer (kind, `file:line`) | Class | What it is |
|---|---|---|---|---|
| 1 | A, validate and solve | `PowerPartUnknown`: "`RP2350A` has no MCU row in the power parts table" (`ir/data/power-parts.json`) | H | Data: the RP2350 needs a row. **But the row's schema is ST-shaped:** `bor_falling_*` are four-entry arrays indexed by ST's `BOR_LEV`, `rain_max_ohms` is by ST ADC resolution, and `spi_input_setup_min_ns` is cited at `OSPEEDR 11` |
| 2 | B, validate | `SchemaViolation`: "missing field `bor_level`" | ST | The schema requires ST's BOR option-byte level (5101: `McuWire.bor_level` **S**) for every part. `core_supply` is the same (**S**) |
| 3 | A + the H7 row copied as `RP2350A`, validate | `PowerPartsTableInvalid`: "more than one `mcu` row" (`ir/power_parts.rs:3247`) | ST | The table holds one MCU by construction. Callers already look rows up by part (`table.get(&spec.mcu.part)`, e.g. `solve.rs:88`, `names.rs:200`), so the guard is the only obstacle |
| 4 | A, one guard relaxed, validate | `UnwitnessedAcknowledgementStale` on `PWR.CSR1` | H | No witness ledger exists for this part. The acknowledgements name ST registers, so a spec carrying them for an RP2350 is refused by name |
| 4 | same, solve | `NoSerialPeripheral`: "the table offers no USART or UART with both TX and RX" (`ir/solve.rs:1971`, `ir/serial.rs:188`) | **ST, worded as a fact about the table** | The table does offer `UART0_TX/RX`. The solver only looks for the H7's eight names, `serial::PERIPHERALS` = `USART1`…`UART8`. I²C and SPI instances come from the table (`solve.rs:1928`, `instances(table, …)`), but serial ones come from the ST list. `serial::PERIPHERALS` is read at 15 more sites in `ir`, `svd-hal`, `twin` and `cli` (grep in WALK.md) |
| 5 | C, UARTs derived, validate | `ok: true` | **LIE** | `validate` accepts the RP2350 spec with `bor_level: 3` and `core_supply: "ldo"`, both ST settings. It rests on the H7 row, but no gate asks whether the part has a BOR level or an LDO of ST's kind |
| 5 | same, solve | `NoSerialPeripheral`: `GPIO0`, `GPIO4`, `GPIO8` "(no held structure) withheld as not FT at a connector (`AET-WO-4300i` D1)" | ST | The connector filter needs each pin's I/O structure as an **ST class** (`FT`, `TT`, `FT_a`… in `power-parts.json` `io.pins`), and five-volt tolerance is decided by `FT` |
| 6 | C, the six GPIOs given the H7's `FT` code | `PowerPartsTableInvalid`: "`kind.mcu.io.pins.GPIO0` is not a canonical pin" (`ir/power_parts.rs:2943`) | ST | The loader parses ST's `P[A-K]<0..15>`. A second parser of the same shape is `svd-hal/board.rs:1902` `pin_name`, the board emitter's; a third, `svd-hal/lib.rs:163`, sits inside the ST XML parse and is family-scoped already |
| 7 | C, `GPIO<n>` accepted, solve | `SerialClock`: "no kernel clock for `UART1` (RM0433 Rev 9 §8.7.21, `RCC_D2CCIP2R` at reset)" (`ir/serial.rs:201`) | ST | The UART's kernel clock is the H7's RCC mux |
| 8 | C, UART0/1 given the H7 tree's `pclk1`, solve | `NoI2cTiming`: "`I2C0` … 0 Hz kernel clock gives any mode no `TIMINGR` (RM0433 Rev 9 §47.4.9)" (`ir/solve.rs:1266`) | ST | The I²C timing is ST's `TIMINGR` synthesis. **Also:** the probe's arm `"I2C0" \| "I2C1"` drew `unreachable_patterns` on `I2C1`. The RP2350's `I2C1` already matches the H7's `"I2C1"` arm and gets the H7's `pclk1` with no word. Instance names carry no family |
| 9 | C, I2C0 given `pclk1`, solve | `SerialPortMismatch`: "… one of USART1 to UART8 … a console's baud one SERIAL0_BAUD maps back to, and the kernel clock, BRR …" (`ir/serial.rs:838`) | ST | The solved topology's own check holds the ST instance list again (`serial.rs:874`). It recomputes ST's `BRR` and judges the console baud against ArduPilot's `SERIAL0_BAUD` |
| 10 | C, UART0/1 let through, solve | **exit 0** (`probe/solve-c9.out`) | **LIE** | See below |

## Step 10: what `solve` returns for an RP2350

The pin placement is right in shape:
- `CONSOLE_TX` → `GPIO4` `UART1_TX` `alternate_function: 2`;
- `I2C_SDA` → `GPIO0` `I2C0_SDA` `alternate_function: 3`.

A FUNCSEL number fits `Pin.alternate_functions: BTreeMap<String, u8>` (`ir/lib.rs:1548`) and `PinAssignment.alternate_function` with no change of type. Only the name and the doc comment ("alternate-function number") are ST's.

Every value around the placement is the H7's:
- **`clock`:** `{"source": "HSI", "sysclk_hz": 64000000, "d1cpre": 1, "hpre": 1, "d1ppre": 1, "d2ppre1": 1, "d2ppre2": 1, "d3ppre": 1, "timpre": false, "vos": "scale2"}`. That's ST's RCC prescalers and VOS. The RP2350 has a ring oscillator, XOSC and two PLLs, and no VOS.
- **`serial_ports.CONSOLE`:** `"kernel_hz": 64000000, "brr": 556`. `BRR` is ST's USART divider; the RP2350's UART is an Arm PL011, divided by `UARTIBRD`/`UARTFBRD`.
- **`i2c_timings.I2C0`:** `"cr1": 0, "timingr": {…}`, three ST `TIMINGR` words. The RP2350's I²C is a Synopsys DesignWare block (`IC_SS_SCL_HCNT`/`LCNT`…).
- **`bor_level: 3`, `core_supply: "ldo"`, `pin_speeds: {…: 0}`:** ST's `BOR_LEV`, ST's LDO/bypass row and ST's `OSPEEDR` grade.

So with the gates the probe had to open, an RP2350 board solves to ST register words. In aet1325's F405 case they came out byte-identical to the H7's (bus 17:34Z). Each gate the probe opened was itself an ST answer (P2.4). Without the copied H7 row the run stops honestly at step 1. So the lie is reached only by a contributor who adds a power row and nothing else, which is the cheapest change and the likeliest first PR.

## `generate` (beyond the WO's two commands, for the record)

`generate` on spec C stops at `eda/schematic.rs:1763`: "`mcu` is a `RP2350A`, which has no vendored model; known: STM32H753ZITx". That's H.
