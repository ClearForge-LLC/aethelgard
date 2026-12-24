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
