# AET-WO-5100: the proposed chip boundary

A proposal for the architect. Nothing here is built.

**Sources.**
- **Counts** are leaf places from `places.tsv` (`RESULTS.md` §2).
- **Cited places** were read at source by the builder (`CLASSES` amendment 8).
- **Second-family facts** come from `HELD.md` only.

**The shape.** There is one dispatcher, the part's **family**, decided once from `mcu.part`. Five modules hang behind it, each holding one H7 sibling (tie-break j). Today the dispatcher is four or more separate string compares, each a refusal. They are the BUG trace's gates (`RESULTS.md` §4).

## 1. The modules

| # | Module (seam tags) | Places (S / A) | Item lines | Crates (places in each) | Where it lives | `INV-08` |
|---|---|---|---|---|---|---|
| M1 | **Part**: the part string, package, pin names, AF table, reserved pins and pin speeds (`part`, `pinmux`) | 98 (48 / 50) | 3,396 | 9: svd-hal 25, twin 19, pincheck 18, ir 16, cli 10, evolve, chaos, eda, workflow | `aethelgard-ir::part`, with the table readers in `svd-hal` | no, if the candidate order is kept (P376, P393) |
| M2 | **Clock and supply**: the tree, per-instance kernel clocks and buses, VOS, LDO/bypass and BOR (`clock`, `supply`) | 144 (96 / 48) | 4,775 | 5: ir 63, svd-hal 39, twin 28, cli 10, chaos 4 | `aethelgard-ir::family::h7::{clock, supply}` behind a `ClockTree` trait | no |
| M3 | **Register facts and generated firmware**: the vendored header's facts, peripheral encodings, and the board crate, proofs and ledger emitters (`periph`, `fwgen`) | 109 (49 / 60) | 10,141 | 6: svd-hal 66, ir 15, twin 15, cli 6, chaos, evolve | `svd-hal::family::h7` | **risk** in four shared emitters (P546, P568, P581, P621): extraction must be byte-identical against the committed `boards/*` |
| M4 | **Twin**: the platform emitter, stock instances and models, judges and Tviburi restatements (`twin`) | 74 (28 / 46) | 8,424 | 6: twin 43, cli 21, chaos 4, container 3, models 2, ci 1 | `twin::platform::<family>` | **risk**: the Tviburi release hash (F5); the emitter (P698, P701) |
| M5 | **Ecosystem**: the hwdef emitter and pincheck's ChibiOS and ELF reading (`eco`) | 19 (5 / 14) | 1,099 | 4: pincheck 10, hwdef 5, container 2, ir 2 | `hwdef`, keyed by family | no |

## 2. What each module holds today, and what a second family meets

### M1. Part

**Places read at source:**
- `pin_table` refuses any part but the H753 (`svd-hal/src/lib.rs:66-72`).
- The twin's package match (`twin/src/guard.rs:245-251`).
- hwdef's `mcu_row` (`hwdef/src/lib.rs:480`, inside `generate`, P252, which carries the `eco` tag).
- pincheck's `UnsupportedPart` (`pincheck/src/lib.rs:488`).
- `reserved_pins` holds PA13/PA14/PC14/PC15/PH0/PH1 literally (P372).
- The pin-name parsers `split_pin`, `pin_name` and `canonical` (P032, P505, P630).

**The proposal:**
- A `Family` enum, decided once at `validate` from `mcu.part`.
- Each gate above becomes a `match` on it, and the H7 arm is today's code.
- The pin table is already data-driven from ST's held XML (D). A sibling family brings its own held table, or a refusal.

**What a second family meets:**
- **RP2350:** not held (PRIOR G1).
- **nRF52840:** not held (G2).
- **F405:** ST's pin data for it is not held (G3). ArduPilot's `STM32F405xx.py` is held, but it is ArduPilot's table, not ST's.

### M2. Clock and supply

**Places read at source:**
- `serial::kernel_hz` keys USART1/6 to `d2ppre2` and the rest to `d2ppre1` (`ir/src/serial.rs:201-208`).
- `motor::apb` puts TIM1/8/15–17 on APB2 (`ir/src/motor.rs:776-782`).
- `vos::cr3_supply_bits` encodes LDOEN/BYPASS (`ir/src/vos.rs:717-724`).
- `solve::h1_words` computes the PLL1 words (`ir/src/solve.rs:1052`).

**The proposal:**
- A `ClockTree` trait with three parts:
  - `solve(declared) -> SolvedClock`;
  - `kernel_hz(instance)` and `bus(instance)`, which are S by amendment 11a: each family derives them from its own instance names;
  - the supply rules.
- `SolvedClock`'s H7 fields (`d2ppre1`, …) move into the H7 arm.
- **The schema keys stay.** `1219`'s ruling (R10, "leave the two keys as they are") covers `mcu.bor_level` and `mcu.core_supply`. A family without them refuses them by name.

**What a second family meets:**
- **nRF52840:** the held twin has `NRF_CLOCK` and no RCC (`nrf52840.repl` L39).
- **F405:** `STM32F4_RCC` (`stm32f4.repl` L173). It is a different controller from the H7's, so it needs a sibling, not a reuse.

### M3. Register facts and generated firmware

**Places read at source:**
- `emit_lib`, 980 lines (`svd-hal/src/board.rs:3292-4272`), writes every typestate.
- `cmsis::register_facts` reads ST's vendored header. The header reader is S, and the facts structs it returns are S (amendment 12a).

**The proposal:**
- Split each emitter into a neutral skeleton (plan order, crate layout, proof harness) and H7 arms for the register writes.
- The register-facts reader stays per vendor. Its sibling reads the other vendor's header, which is D: held data.
- **This is the biggest module by lines and the riskiest for `INV-08`.** The committed `boards/*` crates are the byte-identity test. Extract only when a work order needs a second generator.

**What a second family meets:** not held for all three (no RP2350 SDK, nRF MDK or F4 CMSIS header is held).

### M4. Twin

**Places read at source:**
- `RENODE_FILES` pins the H7 `.repl` files by hash (`twin/src/platform.rs:37-48`).
- `STOCK` holds 26 H7 instances.
- `emit_opened` writes the platform (`platform.rs:712-883`), using `platforms/cpus/stm32h753.repl` at `:836`.
- The guard's C5 (`guard.rs:245-251`).
- The two C# models (`models/renode/AethelgardSTM32{DMA,Timer}.cs`, 1,799 lines).
- The image fetches ten `stm32h7-*-restate.repl` (`container/Dockerfile:182-206`).

**The proposal:**
- `twin::platform::<family>`, holding the stock file list, instances, emitter arms and judges.
- The models are already per file. A family adds its own, and the H7 platform names only what it loads (`model.rs:57-61`).

**What a second family meets** (HELD.md twin facts):
- **F405** reuses the H7's GPIO and timer classes (`STM32_GPIOPort` L67–L117, `STM32_Timer` L177). It has a different I2C (`STM32F1_I2C`) and UART (`STM32_UART`), DMA without DMAMUX (L155, L158), and no ADC model.
- **nRF52840** shares nothing:
  - its own GPIO, I2C, SPI (spi2 only), UART and timers;
  - **no PWM model**, so the DShot path has no twin;
  - **no DMA controller**, only EasyDMA inside the UARTs (L9, L13);
  - no ADC.

### M5. Ecosystem

**What it holds:** the hwdef emitter (ChibiOS AF labels, ADC lines, SPI divisor 256: L2R-01, L2R-02, L2R-04) and pincheck's ChibiOS header and ELF readers (P430, P431, P456).

**What a second family meets:**
- **RP2350 and nRF52840:** **none**. The held ArduPilot tree `fb773567` has no RP2350 or nRF52840 target, and its ChibiOS RP port is RP2040 only (HELD.md). Such a family refuses `generate hwdef` by family. That is today's `mcu_row` refusal, under a better name.
- **F405:** ArduPilot's `STM32F405xx.py` is held, so a sibling is possible.

## 3. Order, and who adopts each module for free

| Order | Module | Free adoption point | Why |
|---|---|---|---|
| 1 | **M1** part dispatch | **`AET-WO-4500`** (Sentinel-02's specification shape, not yet written) | It already changes the specification's shape. Deciding `Family` once at `validate` and routing the gates through it moves no verdict (every gate refuses today), and every later module needs it |
| 2 | **M4**'s identity, not its body | **`AET-WO-4420`** (the image job, live) | 4420 binds every tool by sha256, the stock `.repl` files a run loads among them, and names `twin: stock\|tviburi@<sha>`. Bind **only the files the run loads**, as a per-family list from `RENODE_FILES`. A second family's files then never enter an H7 verdict. That is the zero-cost half of F5 |
| 3 | **M2** clock and supply | none in flight | The largest IR surface. It lands with the first work order that solves a second family's clock |
| 4 | **M3** generator | none in flight | Biggest by lines, and `INV-08` risk. Last among the code modules, when a second generator is ordered |
| 5 | **M5** ecosystem | none needed | For RP2350 and nRF52840 it stays a refusal |

**`AET-WO-4424`** (rail monitor) adopts none. Its margin reads the device minimum from `power-parts.json` rows (D), which is already per part.

**The open half of F5.** A family that needs a **new Tviburi release** moves every guarded H7 header, because the release hash is one value. Either a guarded header names only the H7's Tviburi members, or the release is per family. That is the architect's call (FEEDBACK Q5).

## 4. A rule for new work, proposed now, before any module is extracted

1. **A new ST fact lives in a family place, never in a neutral one.** An ST fact is a register, field, encoding, address, instance list, reset value or datasheet figure. A family place is an `…::h7` module, or a held table (D). The 226 S places are where this already went wrong.
2. **A neutral signature takes no S type.** A function whose input or output is ST-shaped (`UsartFacts`, `PinPlan`) is S by amendment 12a. Adding one to a neutral module is a review finding.
3. **No new part-string compare.** A new `== "STM32H753ZITx"` or a new hard-coded `PA13` is a finding. Until M1 exists, route through `pin_table`'s refusal.
4. **An emitter keeps vendor text in its H7 arm.** Its committed H7 outputs are its `INV-08` test.

**How to check it.** `places.sh` is bash plus rg. It counts ST-token lines per item, and could be used as a ratchet over the neutral modules once M1 exists. That would be a CI work order. This audit proposes it and does not build it.
