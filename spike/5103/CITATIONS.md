# AET-WO-5103: the F405 facts the records state, and where each is read

**The documents.** The owner's copies are on Furnace in `~/.cache/aet-bus/relay/f405/`. They are not committed, nor is their text. Pages are PDF page indices, read from PyMuPDF 2.3 page text (`uv run --with pymupdf`), held outside the repo in `~/.cache/aet-5103/txt/`.

| Document | File | sha256 |
|---|---|---|
| DS8626 Rev 12 (datasheet) | `DS8626-stm32f405-datasheet.pdf` | `1f41b4fa49a9960215ebb76cd0a75f20241db82eed60d308345a80463caeed22` |
| RM0090 Rev 23 (reference manual) | `RM0090-reference-manual.pdf` | `2c60e4e199a2d7a093f6e04e05f2fb9184f2ab55918c0a33c5222a5ce2cfc9df` |

**ST's pin data files.** ST's copyright notice heads both, so they are cited here, not committed. The probe read them from `~/.cache/aet-5103` (`/scratch/forge/aet-5103-runs/pins/` on Furnace).

| File | Upstream repository | Commit | Path | sha256 |
|---|---|---|---|---|
| `STM32F405RGTx.xml` | https://github.com/STMicroelectronics/STM32_open_pin_data | `7d1f1514ed5583ec5007ad91236b4e1d377295b1` | `mcu/STM32F405RGTx.xml` | `3e965c28403876ea586deaf403f5cff069bb127341913fadb58985ddc135b6d3` |
| `GPIO-STM32F417_gpio_v1_0_Modes.xml` | https://github.com/STMicroelectronics/STM32_open_pin_data | `7d1f1514ed5583ec5007ad91236b4e1d377295b1` | `mcu/IP/GPIO-STM32F417_gpio_v1_0_Modes.xml` | `8ccd37f14a82da3b2acbe858e687f8e8b2df8b18fd8e5a711cfff11ad834ee6e` |

The facts the records take from them are stated in this project's own words and tables:
- **Package:** `STM32F405RGTx.xml` names the LQFP64, with 51 I/O pins. Its `<IP Name="GPIO">` version, `STM32F417_gpio_v1_0`, names the modes file.
- **The seven solved signals, each with its LQFP64 pin and its AF number** (`RESULTS.md`):

  | Signal | Pin | AF |
  |---|---|---|
  | USART1_TX | PA9 | 7 |
  | USART1_RX | PA10 | 7 |
  | I2C1_SCL | PB6 | 4 |
  | I2C1_SDA | PB7 | 4 |
  | SPI1_SCK | PA5 | 5 |
  | SPI1_MISO | PA6 | 5 |
  | SPI1_MOSI | PA7 | 5 |

  These are the same AF numbers as the H7's for these signals.
- **Positions:** PA9 is at position 42.
- **Absent:** PE2 is not on the package.

**The pin and AF data the probe used:** ST's open pin data, the two files above, not DS8626's tables. The pins it touched were checked against DS8626 Table 7 (below). The AF numbers were not re-read from DS8626 Table 9.

| Fact (where the records use it) | Read at |
|---|---|
| The HSI is a 16 MHz RC (`TABLE.md` row 14) | RM0090 §6.2.2 "HSI clock", p. 156. DS8626 §3.12, p. 25: "On reset the 16 MHz internal RC oscillator is selected" |
| I2C has `I2C_CCR` (offset 0x1C) and `I2C_TRISE`, and no `TIMINGR` (row 18) | RM0090 §27.6.8, p. 865, and §27.6.9. No page of RM0090 contains `TIMINGR` |
| SPI1 is on APB2, at 0x4001 3000 (row 17) | RM0090 Table 1, the register boundary map, p. 66 |
| The flash wait states by HCLK (row 20) | RM0090 Table 11, "Number of wait states according to CPU clock (HCLK) frequency (STM32F405xx/07xx and STM32F415xx/17xx)", p. 81. **Corrected:** an earlier draft of row 20 said Table 10 |
| VOS is `PWR_CR.VOS`, with scale 1, 2 and 3 (rows 13 and 20) | RM0090 §5.1.4 and §5.4.1 (cited at p. 121) |
| On LQFP64 the regulator is always on, with no regulator-off option, and internal reset is always on, with no `PDR_ON` (row 21) | DS8626 §3.17, the regulator ON/OFF and internal reset availability table, p. 31. DS8626 p. 27: "All packages, except for the LQFP64 and LQFP100, allow to disable the internal reset through the PDR_ON signal" |
| SRAM1 (112 KB) and SRAM2 (16 KB) are at 0x2000 0000 (row 26, `hello/link.x`) | RM0090 §2.3.1, p. 68, and Figure 1, p. 60 |
| USART1 is at 0x4001 1000; `USART_SR` is at 0x00 with TXE at bit 7, and `USART_DR` at 0x04 (`hello/hello.rs`) | RM0090 Table 1, p. 66; §30.6.1, pp. 1002–1003; §30.6.2, p. 1005 |
| On LQFP64, PA9 (USART1_TX) is pin 42, PA13 (JTMS-SWDIO) pin 46, and PH0/OSC_IN pin 5 (row 30, B1) | DS8626 Table 7, "STM32F40xxx pin and ball definitions": p. 57 for PA9 and PA13, p. 50 for PH0/PH1 |

**One new observation.** The H7 symbol that `emit` drew for the F405 has a `PDR_ON` pin (`RESULTS.md`). The F405's LQFP64 has none (DS8626 p. 27).
