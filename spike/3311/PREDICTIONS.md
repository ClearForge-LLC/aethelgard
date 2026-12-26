# AET-WO-3311 step 0: predictions

Written 2026-12-25 by `aet3310` on `wo/aet-3311-second-kit`, from main `67c22bcb`, **before any measurement**. Sources: the work order (PR #528 at `f0b3d0c7`) and the documents it names, read but not run (`BENCH.md`, `AET-WO-3310*`, `AET-WO-3302.bench.md`, `AET-WO-3304.bench.md` B0). Nothing here was built, generated, dumped or opened in UM2407 first. Each prediction is checked in `spike/3311/STEP0.md`, and a miss is recorded there, not edited here.

## 1. The pins

The package ELF configures **11 pins**, read off `BENCH.md` B2's `MODER`, `AFR`, `OTYPER` and `PUPDR` rows and B4/B9:

| Pin | Use | Mode |
|---|---|---|
| PA0 | FLASH_CS | output, push-pull |
| PA5 | SPI1 SCK | AF5, push-pull |
| PA6 | SPI1 MISO | AF5 (an input while the SPI is master) |
| PA7 | SPI1 MOSI | AF5, push-pull |
| PA9 | USART1 TX | AF7, push-pull |
| PA10 | USART1 RX | AF7 (an input) |
| PB6, PB7 | I2C1 SCL, SDA | AF4, open-drain |
| PB10, PB11 | I2C2 SCL, SDA | AF4, open-drain |

PA13, PA14, PA15 and PB3, PB4 stay at reset (SWD and JTAG). `PUPDR`'s expected words are their reset pulls, not the firmware's.

**The Nucleo nets I expect, with low confidence (UM2407 not yet opened for this list):**
- **PA7: the Ethernet PHY's `RMII_CRS_DV`**, a LAN8742A output, joined by a default-ON solder bridge. On this board D11 is PB5, not PA7 (`AET-WO-3304.bench.md` B0, SB35 ON, SB33 OFF). **If so, the stop fires:** PA7 is driven push-pull against a PHY output, which holds CRS_DV low with no cable. `3302`'s "PA7's Ethernet use is still to be confirmed" (`AET-WO-3302.bench.md`, B0 corrected) is this question, still open.
- **PA9: USB OTG FS `VBUS` sense** from the user USB connector. I expect a series resistor or divider and not a hard 5 V tie, so **no stop**, but this is the second candidate. If UM2407 shows PA9 tied to VBUS without a resistor, it is a stop.
- PA10: USB OTG FS ID or nothing. No stop: it is an input.
- PA0, PA5, PA6: header pins only (PA5 is D13; LD1 is on PB0 by default, SB39 ON). No stop.
- PB6, PB7: Zio D1 and D0, with the VCP bridges OFF (`3302`'s correction, `3304` B0). PB10, PB11: header pins. Open-drain either way, so no stop.

**Prediction: one stop, on PA7,** unless UM2407 shows its Ethernet bridge OFF by default. Note that `3302`'s ELF and `3310`'s reference ELF (`sentinel-01-minimal`) already drove SPI1 on this Nucleo. If they used PA7, the contention has already happened, with no fault seen.

## 2. Which `BENCH.md` predictions count on a Nucleo (the stop)

**The B2 register table (48 rows):**
- **45 board-independent:** every `USART1`, `GPIOA`/`GPIOB`, `RCC.*ENR`, `SysTick`, `NVIC`, `SCB.CPACR`, `I2C1`/`I2C2` (`CR1`, `TIMINGR`, masked `CR2`), `SPI1` (`CR1`, `CFG1`, `CFG2`), `RCC.CR`, `CFGR`, `D1CFGR` and `D2CFGR` row. The firmware writes the field, or never writes the register and the row predicts the reset value. Nothing wired changes either. `RCC.CR`'s `D2CKRDY` is a chip status, not a board one (REF-151 agreed on this Nucleo).
- **3 kernel-clock selector rows**, `RCC.D2CCIP1R`, `D1CCIPR` and `D2CCIP2R`. By the work order's item 3 rule they are **`record`**, because the kit flashes after other ELFs with only a system reset (`BENCH.md:402`). The selector **registers** are reset by a system reset and written by the firmware, so I expect a read-back to show the written value whatever the history. The rule's concern is the mux's input, which no read shows. I list them as the rule says, and flag the argument for the ruling.
- **None unclear.**

**The records table (`BENCH.md:83-90`, 8 words):**

| Word | Class on the Nucleo | Value predicted there |
|---|---|---|
| 0, boot word | board-independent (judged; the kit's gate) | `0x2100B007` |
| 1, `FLASH_OPTSR_CUR` at boot | judged, `bor-programmed` | bits 3:2 = `11` |
| 2, 3: record 0 status, value | board-dependent: what answers `0x76` on PB6/PB7 | record (`0x22020001`, `0`) |
| 4: record 1 status | **unclear:** the sheet infers OK whatever MISO sees, but PA7 may be contended (item 1), and the inference is `[inferred]` in the sheet | record |
| 5: record 1 value | board-dependent: no flash on the Nucleo (`BENCH.md:400`), not a row | not a row |
| 6, 7: record 2 status, value | board-dependent: U3 absent, so TXIS | record (`0x22020001`, `0`) |

**The supply-state table (B2, `4240`'s B-2, 6 reads):**
- The three reads "power cycle, attach under reset" need a power-on reset by hand. They are **out** (hands).
- `PWR_CR3` after the boot: **record**. Its `LDOEN`/`SCUEN` are write-once from a power-on reset, so after another ELF it shows that image's supply word.
- `PWR_CSR1` (masked `0xE000`) and `PWR_D3CR` after the boot: **board-independent**. The firmware sets VOS, and VOS readiness is the chip's.

**Totals predicted:** 45 + 2 (words 0, 1) + 2 (CSR1, D3CR) = **49 judged**, and 3 + 5 + 1 = 9 record or not a row. Three of the six supply reads are out.

## 3. The ledger rows (`ledger::bench_rows` at the base)

Both counts are low-confidence. `3310`'s reference, `sentinel-01-minimal`, gave 153.
- `examples/sentinel-01.json`: **160–200 rows**, more than `sentinel-01-minimal` because of I2C2, PWR and `FLASH.ACR` (`BENCH.md:238` names three of them).
- `examples/sentinel-02-bench.json`: **150–200 rows**.
- **By family:** GPIO the largest in each, then RCC, then the peripherals.
- **The audit's 404 / 197 / 207:** I expect it to be `sentinel-01.json`'s **whole ledger** (every class), not its bench rows, and **not to reproduce exactly at the base**: the ledger has gained rows since 2026-12-14, such as `3310`'s TXTFC entry. Within ±10 %.
- **Kernel-clock selector rows** (`D2CCIP1R`, `D2CCIP2R`, `D3CCIPR` fields) in each spec's set: **3–6, each `record`.**
- **Joined against `bench/aet/rows.tsv`:**
  - `sentinel-01`: **at least 100** match a `REF-` row, run on `sentinel-01-minimal.elf` (`6c08709b…`). **None** has run on the package ELF.
  - `sentinel-02-bench`: **30 or more** match a `3304-` row (held ELF `375fd31a…`) or a `3310-` row.

## 4. The ELFs

- The package ELF's sha256 equals `MANIFEST.json`'s, `f309534a…fedb`. It is held equal by `bench_board_tier1` today.
- **Main's `sentinel-02-bench` build is `39e38946…2268`**, the kit's `sentinel-02-bench-txtfc.elf`, as the work order leans. It would differ only if a generator, firmware-crate, toolchain or spec change landed on main after `3310` built it (`1140d1b7`). I know of none.

## 5. The rank

Of the not-judged rows of the kit's main-built ELFs:
- **R1, 15–35 rows:** `TIMINGR` (both buses), `BRR`, each pin's `AFR`/`OTYPER`/`MODER`, `FLASH.ACR` `LATENCY`/`WRHIGHFREQ`, and `BOR_LEV`.
- **R2, 10–40 rows:** fields whose ledger class is `ignored-by-model` or `same-source` and that a twin model could observe.
- **R3: the rest, the majority.**

## 6. The fence

**No other builder's worktree branch touches `crates/aethelgard-cli/tests/bench_board_tier1.rs` or `docs/work-orders/AET-WO-330{2,4}.bench.md`** beyond what is already on main. `aet4415`'s `3310b` follow-up could move `BENCH.md:5` with a package write, but not the test.

## 7. The cost

- **Counted (code and tests):** about **600–900** changed lines:
  - `bench_board_tier1.rs` plus its plants, 250–350;
  - `collect.sh`, 80–150;
  - `run.sh` (MANIFEST sha, rank order, new `BOOT`), 40–80;
  - `selftest.sh` and `twin/probe-rs`, 80–150;
  - mutants, 60–100.
- **Not counted:** `rows.tsv` and the row tables, `RANK.md`, the logs and the records, 800–1,500 lines.
- **The kit's new rows: about 380 to 450.**
  - (A1) 160–200;
  - (A2) 49 judged plus about 6 records;
  - (B) 150–200.
  - Each is fewer by any row the binding test or the rank shows to be a duplicate.

## Addendum, after the work order's amendment (`89db335b` on #528, bus 10:10Z), before measuring items 3, 4 and the test time

The predictions above stand as written. Where the amendment changed a rule, the old prediction is judged against the old rule and the change is noted in `STEP0.md`.
- **Item 1** is no longer a stop. The amendment's precedent is that `sentinel-01-minimal`'s pins are the package ELF's, less I2C2. So I predict the **new pins are PB10 and PB11 only** (open-drain).
- **Item 2, the selectors under the amended rule:** a selector's read-back is judged. So the three B2 selector rows (`D2CCIP1R`, `D1CCIPR`, `D2CCIP2R`) are **board-independent**, and the item 2 totals become **52 judged**.
- **Item 3, the amended rule:** **0** of either spec's `bench_rows` judge a mux's behaviour (an SCK or a frequency). Every ledger bench row is a register read.
- **Item 4, `sentinel-01-minimal` from main:** **its sha256 moves from `6c08709b…`**, because #519 changed the SPI driver's `IFCR` word and this spec uses SPI1. I don't predict the new sha. `sentinel-02-bench` stays `39e38946…2268`, as above.
- **The binding test's time:** building three ledgers (`sentinel-01`, `sentinel-01-minimal`, `sentinel-02-bench`) as `ledger_tier1.rs:66-69` does, plus the compares, takes **2–8 s** in the test profile on Furnace. That is under `P3_SECONDS`, so it needs no weight row. Low confidence, since I have not timed a ledger build.
