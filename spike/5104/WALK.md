# AET-WO-5104 item 2: the pin model, walked

**Base:** main `10f9e72e`; every `file:line` is main's. **Baseline class:** `spike/5101/classes.tsv` (keys) and `spike/5100/places.tsv` (places), read from ST's side.

**Verdict column:**
- **fits:** the RP2350 adds rows or data.
- **adapter:** a family sibling with the same job; the caller stays.
- **rewrite:** a neutral type, key or rule must change shape.

A verdict marked *probe* was measured in `PROBE.md`. One marked *read* comes from the code alone.

**The answer.** Yes: the pin solve can express a per-pin function table with no AF number. The table type, the candidate search and the placement fit as they are (rows 1–4). What breaks sits around the placement:
- who names the instances (row 5);
- who parses pin names (row 9);
- which electrical facts sit on a pin (rows 10–11);
- every solved value derived from ST's clock tree (rows 18–21), and the ST-meaning keys (rows 15–16).

## The table and the search

| # | Item | `file:line` | 5101 | Verdict | Why |
|---|---|---|---|---|---|
| 1 | `PinTable.pins: BTreeMap<String, Pin>` keyed by pin name | `ir/lib.rs:1535` | (type) | **fits** | Any string key; the doc says "such as `PB8`" only. *probe:* `GPIO0`… held and solved |
| 2 | `Pin.alternate_functions: BTreeMap<String, u8>`, signal to number | `ir/lib.rs:1548` | S (via `PinAssignment.alternate_function`) | **fits** | A FUNCSEL value per (pin, signal) is the same shape as an AF number per (pin, signal): the RP2350's table names a function per GPIO per selector column. *probe:* placed `UART1_TX` at 2, `I2C0_SDA` at 3. Only the name and doc are ST's. **From the RP2350's side 5101's S is too strong:** the value set is the vendor's, but the job, "which selector routes this signal to this pin", is generic. A rename makes it V |
| 3 | `instances(table, kind)`: I²C and SPI instances found in the table by prefix and digits | `ir/solve.rs:1741` | V (fn) | **fits** | `I2C0`, `SPI0` pass (`n` may be `0`). *probe:* `I2C0` found |
| 4 | Candidate lookup: `alternate_functions.get("{inst}_{sig}")` over unreserved, non-pad pins | `ir/solve.rs:1986`–`1999` | V | **fits** | Name-keyed, data only. *probe* |
| 5 | Serial instances from `serial::PERIPHERALS` (`USART1`…`UART8`), not from the table | `ir/solve.rs:1971`; list `ir/serial.rs:188` | D (list) | **adapter** | The one instance list not taken from the table. *probe:* "the table offers no USART or UART" with `UART0/1` in the table. 12 more non-test readers (below). Deriving it from the table, as row 3 does, removes the ST list from the solve path |
| 6 | Instance names carry no family: `"I2C1"` and others in name-keyed `match`es | `ir/solve.rs:1268`; `ir/serial.rs:203` (`"USART1" \| "USART6"`) | S | **adapter** | *probe:* the RP2350's `I2C1` already matches the H7's `"I2C1"` arm (`unreachable_patterns` on the probe's own arm). Every name-keyed fact (kernel mux, APB domain) answers for whichever chip shares the name. The arm must dispatch on `Family` before the name |
| 7 | `reserved_pins(family, hse)`: SWD and LSE/HSE pins | `ir/solve.rs:30` | A (5102 M1) | **adapter** | Dispatched already. The RP2350's SWD and crystal pins are dedicated, not GPIOs (to cite from the datasheet, `pins.tsv`), so its arm is empty. Held: SWCLK 24, SWDIO 25, XIN 21, XOUT 22 on QFN-60 (datasheet Tables 1676–1677). *probe* |
| 8 | `of(part).unwrap_or(Family::H7)`: an unheld part solved as the H7's | `ir/solve.rs:53`, `:64`; `ir/offboard.rs:401` | A | **adapter** | Their comments say "M2 replaces this default with a refusal". *read* |
| 9 | Pin-name parsers of ST's `P[A-K]<0..15>` | `ir/power_parts.rs:2943` (the power table's `io.pins` keys); `svd-hal/board.rs:1902` (`pin_name`, the board emitter); `svd-hal/lib.rs:163` (inside the ST XML parse: family-scoped already) | N (`Signal.pin`, "never parsed") | **adapter** | *probe:* `GPIO0` refused at `power_parts.rs:2943`. 5101's N for `Signal.pin` holds for the spec key, but two neutral loaders and emitters do parse the name. `GPIO<n>` needs a family arm in each |
| 10 | The connector filter: a pin at a connector must be `FT` (`is_ft`, the structure's prefix) | `ir/offboard.rs:124`; data `power-parts.json` `io.pins.*.structure` and `io.families` | S (codes) | **adapter**, data D | `io.families` is already data in units (`above_supply_millivolts`, `max_millivolts`), so the RP2350 can hold its own structure families. `is_ft` hard-codes ST's `"FT"` name for "five-volt tolerant": a sibling, or a property on the family row. *probe:* "withheld as not FT at a connector". *Held:* the RP2350 datasheet also writes "FT", but it means Fault Tolerant: 5.5 V only with IOVDD at 3.3 V (PDF page 1332). GPIO26–29 on QFN-60 are ADC pads, not FT. The IR already holds ST's FT as supply-relative data (`io.families`, `IoFamily::limit`). A row of `above_supply_millivolts` 3630 and `max_millivolts` 5500 reproduces both of the RP2350's stated points through `limit` (`power_parts.rs:814`): IOVDD 0 V gives 3630, and IOVDD 3.3 V gives min(6930, 5500) = 5500. So it fits as data. The datasheet states nothing between the two supplies; that same row gives 5430 at IOVDD 1.8 V, a value it never states. What does not fit is `is_ft`'s name match, plus the ADC pads, which need their own row. Its erratum on the Bank 0 pad pull-downs (datasheet PDF page 1360) says the pin model will need errata as data too |
| 11 | Output speed: `pin_speeds`, an `OSPEEDR` grade per pin, from `output-speeds.json` | `ir/solve.rs:829`, `:846`; `ir/speeds.rs:29` | S | **rewrite** | The RP2350's pad control is drive strength (2/4/8/12 mA) and slew (fast/slow), two dimensions, not one grade. That is to be cited (`pins.tsv`'s pad section). A `u8` grade per pin in `SolvedTopology` cannot hold it without changing meaning. *probe:* `pin_speeds: {…: 0}` emitted for the RP2350 |
| 12 | Analog pads from the MCU row | `ir/solve.rs:85` | V | **fits** | Row data. *read* |

## The specification keys (`1219`/`5101` neutral or shallow ones on this path)

| # | Key | `file:line` | 5101 | Verdict | Why |
|---|---|---|---|---|---|
| 13 | `mcu.part`, `mcu.supply`, `mcu.supply_source`, `mcu.reserved_pins`, `ReservedPin.pin/reason`, `Signal.pin`, `PinAssignment.signal/pin` | `ir/lib.rs` (5101 `value_at`) | V/N | **fits** | Names matched against held tables. *probe:* all accepted `RP2350A`/`GPIO<n>` once the tables held them |
| 14 | `mcu.hse` / `hse_hz` | `ir/lib.rs:445`, `ir/clock.rs:81` | N | **fits** (rename) | "An external crystal of f Hz" is generic; the RP2350's is XOSC (to cite). Only the name is ST's |
| 15 | `mcu.bor_level` (**required**) | `ir/lib.rs:447`; required at `:1455`–`1458`; solved `:774` | S | **rewrite** | *probe:* `SchemaViolation: missing field bor_level` (spec B). ST's `BOR_LEV` 0–3, required for every part. The RP2350's brown-out detector has its own threshold encoding (to cite). The key must become optional per family, or a threshold in mV |
| 16 | `mcu.core_supply` (**required**) | `ir/lib.rs:450`; required at `:1421`–`1423`; solved `:777` | S | **rewrite** | *probe:* `missing field core_supply` (spec D). ST's LDO/bypass rows (RM0433 Table 34). The RP2350's core regulator is a switching one with its own modes (to cite) |
| 17 | `acknowledge_unwitnessed` (ST register names) | `ir/lib.rs` | S | **fits** | Refused for a part with no ledger (H, *probe* step 4). A second ledger would add rows |

## The solved values (`SolvedTopology`), each from ST's clock tree

| # | Field | `file:line` | 5101 | Verdict | Why |
|---|---|---|---|---|---|
| 18 | `clock: SolvedClock` (`d1cpre`, `hpre`, `d1ppre`, `d2ppre1/2`, `d3ppre`, `timpre`, `vos`) | `ir/clock.rs`; `ir/kernel_clock.rs`; `ir/vos.rs` | S (5101: T S 68 → 99) | **rewrite** | ST's RCC prescalers and VOS by field name. None of `clock.rs`, `kernel_clock.rs` or `vos.rs` takes a family (aet1325 measured the same). The RP2350's tree is ROSC/XOSC, `pll_sys`/`pll_usb` and `clk_ref`/`clk_sys`/`clk_peri` (to cite). *probe:* H7 HSI 64 MHz and `vos: scale2` emitted for the RP2350 |
| 19 | `serial_ports.*.brr`, `kernel_hz` via `serial::kernel_hz` | `ir/serial.rs:202`–`204`, `solve_brr` | S | **rewrite** (field), **adapter** (fn) | The field is ST's USART `BRR`. The RP2350's UART is a PL011, divided by `UARTIBRD`/`UARTFBRD` (to cite). The function's job ("a UART's divider for a baud") is generic, so a sibling serves it, but the field's name and meaning in the neutral type must change |
| 20 | `i2c_timings.*.{cr1, timingr}`, via `i2c_kernel_hz` | `ir/solve.rs:1266` | S | **rewrite** (field), **adapter** (fn) | ST's `I2C_CR1` and `TIMINGR`. The RP2350's I²C is DesignWare (`IC_*_SCL_HCNT/LCNT`; to cite) |
| 21 | `SolvedTopology.validate` serial step: `PERIPHERALS.contains`, `BRR` recomputed, `SERIAL0_BAUD` | `ir/serial.rs:838`, `:874` | S/A | **adapter** | *probe* step 9. The ST list a second time, and an ArduPilot parameter in the neutral IR's validator |

## `RUL-23`'s places, as an RP2350 arm would meet them

- **(1) A new ST fact lives in a family place.** No `…::rp2350` place exists, and no rule says where an RP2350 fact goes.
  - The probe's facts went where the H7's sit: `serial.rs:203`, `solve.rs:1268`, `power-parts.json`. That's the RUL-23 breach the rule exists to stop, mirrored.
  - **A gap in the rule:** it names ST facts only. Its second-family reading is the first decision a real RP2350 WO needs.
- **(2) No ST-shaped type in a neutral signature.** `serial::kernel_hz(clock: &SolvedClock, …)` and `i2c_kernel_hz(clock: &SolvedClock, …)` take the ST-shaped `SolvedClock`. They predate the rule, so the rule does not reach them. Rows 18–20 are where the rule's (2) meets existing code.
- **(3) No new part-string compare.** The dispatcher exists (5102). The probe's arms all dispatch on `Family`, except row 6's name-keyed matches, which are exactly the compares (3) forbids, keyed by instance name instead of part.
- **(4) Emitters keep vendor text in their H7 arm.** Not reached: `generate` stops at `eda/schematic.rs:1763` (`PROBE.md`).

## The readers of `serial::PERIPHERALS` (row 5): 13 in non-test code, 18 with test modules

`ir`:
- `lib.rs:1333`, `:1340`
- `names.rs:56`
- `serial.rs:204`, `:694`, `:874` (and `:913`, test)
- `solve.rs:894`, `:904`, `:1971`
- `motor.rs:671` (doc)

`svd-hal`:
- `board.rs:1853`

`twin`:
- `lib.rs:250`
- `platform.rs:1006`
- `serial.rs:1999`, test (module at `:1985`)
- `tests.rs:1148`, `:1198`, test

`cli`:
- `renode/foreign.rs:4723`, `:5286`, test (module at `:4466`)
- `ledger.rs:358` (doc)

They come from `grep -rn 'PERIPHERALS'` over `crates/*/src` at main `10f9e72e`. Doc-only lines are listed but not counted. Integration tests under `crates/*/tests/` are not counted. (Corrected by the adversarial pass: the first count said 16 and missed `serial.rs:204` and `:913`.)

## Tally

21 rows, plus the `RUL-23` notes:
- **fits: 8.** Rows 1–4, 12, 13, 14 (by rename) and 17.
- **adapter: 7.** Rows 5–10 and 21; row 10 also needs data.
- **rewrite: 4.** Rows 11, 15, 16 and 18.
- **Split: 2.** Rows 19 and 20 are a rewrite of the field and an adapter for the function, and are counted under neither (made consistent by the adversarial pass).

Every rewrite is a neutral key or a solved field whose **meaning** is an ST register or numbering. None is in the search.
