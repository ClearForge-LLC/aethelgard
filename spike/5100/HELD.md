# AET-WO-5100: held sources for the answer columns

Read on 2026-12-24 from the layers of the pinned images on Furnace, with no container run. The layer directories come from `podman image inspect <id> --format '{{.GraphDriver.Data.UpperDir}}:{{.GraphDriver.Data.LowerDir}}'`. Each file below is the first layer in that list that holds it. **Nothing was fetched.**

| Image | Pin | Local id |
|---|---|---|
| tools | `container/IMAGE`: `aethelgard-tools@sha256:5072d92f…94ea38` | `fe83ce0e8292` |
| ArduPilot | `container/ARDUPILOT-IMAGE`: `aethelgard-ardupilot@sha256:e1809b90…17c2b6` | `328ea81a9891` (tree at `fb773567`, 2026-10-11) |

| File (in the image) | sha256 | Lines | Answers |
|---|---|---|---|
| `/opt/renode/platforms/cpus/nrf52840.repl` | `84395ea2faf6d61efe23b95d626cfd9246ab8ae6edba248909f39df66e58fe1e` | 119 | nRF52840 twin cells |
| `/opt/renode/platforms/boards/nrf52840dk_nrf52840.repl` | `10414c90a9f9a4931e3223d537b089d423957bca4cfb5c1ed85675817cc126db` | 31 | nRF52840 board cells |
| `/opt/renode/platforms/cpus/stm32f4.repl` | `a78bb20f3e594fffa9aec25d2ee85a7b165e8a381c603303ee237e7ce67d1194` | 398 | F405 twin cells |
| `/opt/renode/platforms/cpus/stm32h753.repl` | `13c5571ea3c2a66d23d7dc5e49d09c6013d31c946abdbfc450aebb08929d10ce` | 5 | the H7 side (for comparison) |
| `/opt/renode/platforms/cpus/stm32h7.repl` | `b85cb4af7a7e98f784ed822941ddc2ec4ddc0c3928c3efe7ef7bb4702764251e` | 810 | the H7 side |
| `/opt/ardupilot/libraries/AP_HAL_ChibiOS/hwdef/scripts/STM32F405xx.py` | `25aa1ea349963c0455a589e98085047a9c72f6e184d127074c9e43a76ccc92f4` | — | F405 hwdef cells (ArduPilot's table, **not** ST's pin data) |
| `/opt/ardupilot/libraries/AP_HAL_ChibiOS/hwdef/scripts/STM32H753xx.py` | `58fd32c3dd2c2049d541bb18189f16eb6fc6dc6c4cc04dba7c36a6bb4542c0b4` | — | the H7 side |

## The ArduPilot ecosystem facts (PRIOR G5, answered)

These come from the held tree at `fb773567`:
- **MCU tables.** `hwdef/scripts/` holds STM32 MCU tables (`STM32H7*`, `STM32F4*` and others) and none named `RP*` or `nRF*`.
- **ChibiOS ports.** `modules/ChibiOS/os/hal/ports/` has `RP/` with `RP2040` only. It has no RP2350 and no nRF port.
- **No name match.** `rg -il 'rp2350|nrf52840'` over `AP_HAL_ChibiOS/hwdef` finds nothing.
- **ESP32.** `libraries/AP_HAL_ESP32` exists, a separate HAL that is not ChibiOS.

So in the held tree, ArduPilot's ChibiOS HAL has **no RP2350 and no nRF52840 target**. That answers the hwdef and ChibiOS cells with `none` for both. It replaces roadmap §5 P5's "*unverified*" (PRIOR L5) with a held reading of the pinned tree, though only of that tree.

**Not held** (PRIOR G1–G3): the RP2350 datasheet, the nRF52840 Product Specification, RM0090/DS8626, and ST's `STM32_open_pin_data` XML for any F4 part.

## Twin facts read from the held platforms (for the `second` column's twin cells)

Line numbers are those of the held files above.

| Fact | H7 (`stm32h7.repl`) | nRF52840 (`nrf52840.repl`) | F4 (`stm32f4.repl`) |
|---|---|---|---|
| GPIO model | `GPIOPort.STM32_GPIOPort`, ports A–K (L100–L178) | `GPIOPort.NRF52840_GPIO`, `gpio0`/`gpio1` (L48, L50), plus `NRF52840_GPIOTasksEvents` (L52) | `GPIOPort.STM32_GPIOPort`, ports A–K (L67–L117): **the same class as the H7** |
| Clock and reset controller | RCC (in the H7 chain) | `Miscellaneous.NRF_CLOCK` (L39): no RCC | `Miscellaneous.STM32F4_RCC` (L173) |
| Timers | `Timers.STM32_Timer` (`timer1`, `8`, `15`–`17`, …) | `Timers.NRF52840_Timer` ×5 (L60–L76) and `NRF52840_RTC` ×3: no PWM peripheral modelled | `Timers.STM32_Timer` (L177 on): **the same class as the H7** |
| DMA | `DMA.STM32DMA` ×2, `STM32_DMAMUX` (L248–L260), `STM32LDMA` (BDMA, L94) | **no DMA controller or DMAMUX peripheral**; the UARTs declare `easyDMA: true` (L9, L13), DMA inside the peripheral | `DMA.STM32DMA` ×2 (L155, L158), **no DMAMUX** |
| SPI | `SPI.STM32H7_SPI`, `spi4` only (L193) | `SPI.NRF52840_SPI`, `spi2` only (L45) | `SPI.STM32SPI` ×3 (L130–L139) |
| I2C | `I2C.STM32F7_I2C` (L199, L341, …) | `I2C.NRF52840_I2C` ×2 (L42, L57) | `I2C.STM32F1_I2C` ×3 (L143–L151): **a different model from the H7's** |
| UART | `UART.STM32F7_USART` | `UART.NRF52840_UART` ×2 (L8, L12) | `UART.STM32_UART` ×5 (L16–L28): **a different model from the H7's** |
| ADC | `Analog.STM32H7_ADC` (L84, L231) | none in the file | none in the file |
| Radio | none | `Wireless.NRF52840_Radio` (L86) | none |
