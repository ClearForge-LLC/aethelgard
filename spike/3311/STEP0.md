# AET-WO-3311 step 0: measurements

Base: main `67c22bcb`. The work order is read at `89db335b` (#528, amended 10:10Z). Predictions: `PREDICTIONS.md` (`0a4eb463`, with its addendum `224edde9`), each committed before the item it predicts was measured. A miss is marked **MISS**.

## 1. The pins (a sitting precondition, amended 10:10Z)

**Source:** the generated `boards/sentinel-01-bench/firmware/src/main.rs` L202–211 (which pins, and in what mode) and `src/board.rs` L345–546 (the `MODER`, `AFR`, `OTYPER` and `PUPDR` writes). The nets are from UM2407 Rev 6 (sha256 `b493e14fad9b…a4cd`, held at `~/.cache/aet-3304/ds/um2407-rev6.pdf`). Defaults are the bold rows (`um2407-p28-34-bold.txt`).

| Pin | Mode (board.rs) | Nucleo net by default (UM2407) | In `sentinel-01-minimal`? | Precondition |
|---|---|---|---|---|
| PA0 | output, push-pull (L350–356) | Zio CN10 pin 29 (SB75 ON, Table 14, p. 33). B1 USER is on PC13 (SB51 ON, SB58 OFF; §7.6.2 p. 28, Table 14 p. 32) | yes | none |
| PA5 | AF5, push-pull | D13. LD1 is on PB0 by default (SB39 ON, SB47 OFF; `AET-WO-3304.bench.md` B0) | yes | none |
| PA6 | AF5, an input (MISO) | D12 | yes | none |
| **PA7** | **AF5, push-pull (MOSI)**. `SPI1.CFG2` = `0x84400000` (L803), so `AFCNTR` = 1 and the SPI holds the pin while idle | **`RMII_CRS_DV`, an output of the Ethernet PHY U15.** SB31 is ON by default (Table 13 p. 30; Table 14 "RMII signals … ON", bold, p. 33). D11 is PB5 (SB33 OFF, SB35 ON, p. 32) | yes | **yes:** clean only with SB31 opened (owner's hands) |
| **PA9** | **AF7, push-pull (USART1 TX, idles high)** | **`USB_FS_VBUS`, CN13 pin 1, "5 V power".** SB23 is ON (Table 12 p. 30; Table 14 p. 33; Table 16 p. 36). 5 V only with a host on CN13, or with the power switch U18 on (its enable is PD10, SB77 ON, which the ELF leaves at reset). UM2407 shows no series resistor and no U18 default. §7.6.6 (p. 29) warns of "current injection on STM32H7 I/Os" | yes | **yes:** no cable in CN13 while the kit runs |
| PA10 | AF7, an input (USART1 RX) | `USB_FS_ID` (SB24 ON) | yes | none (an input) |
| PB6, PB7 | AF4, open-drain (`OTYPER` `0xcc0`, L545) | Zio D1/D0. The VCP bridges are OFF (`3302` correction; `3304` B0) | yes | none |
| PB10, PB11 | AF4, open-drain | CN10 D36/D35 (header table, p. 38). Nothing on the board by default. UM2407 §7.6.5 (p. 29) names them only for the USART bootloader: "Flying wires must be connected between PD8/PD9 (USART3 available on SB19/SB12) and PB10/PB11". With those wires fitted, the ST-LINK VCP's TX on PD9 would drive PB11 | **no: new** | **yes, one line:** no USART-bootloader flying wires from PD8/PD9 while the kit runs |

- **The new pins against `sentinel-01-minimal`** (pin names in each spec): PB10 and PB11 only. Prediction (addendum): hit. They are clear by default. A first reading called them "header pins" before the §7.6.5 paragraph naming them was read; it is read now (above).
- **PA7's exposure** [inferred from the driver]:
  - the read bytes are `0x00` (`board.rs` L856);
  - with no cable, the PHY holds `CRS_DV` low;
  - MOSI drives a 1 only for the five 1-bits of `0x9F`, about 312 ns per boot at 16 MHz;
  - after the transfer, MOSI rests at its last level, a 0 (inferred: RM0433's text on `AFCNTR` was not reread here).
- **Precedent:** `3302`'s ELF (2026-11-16) and `3310`'s reference ELF (2026-12-24) drove the same PA5–PA7 and PA9/PA10 on this Nucleo, and no fault was reported. That is not a measurement of current.
- **Predictions:**
  - PA7 on the PHY: **hit**.
  - PA9 "through a resistor or divider, no stop": **MISS in part.** SB23 is ON, but UM2407 says nothing of a resistor. The flag stands as a precondition.
  - "One stop": the rule changed (10:10Z). It is now one precondition, PA7, plus PA9's.

## 2. Which `BENCH.md` predictions count on a Nucleo (the ruled stop)

**Classes:**
- **BI, board-independent:** the firmware writes the field and reads nothing back from the board.
- **BI-r:** the firmware never writes the register, and the row predicts its reset value. A system reset restores it whatever ran before. On this Nucleo, after other images, every such row agreed: `3304-B2-08`…`-23` and `REF-147`…`-150`, in `~/bench-kit-results/aet-eac50b4c/results-20261224T212919Z.md`.
- **BD, board-dependent:** `record`.
- **U, unclear:** `record`, with the reason.

**Writes checked:** the firmware writes `Usart1` 0x00, 0x04, 0x0c, 0x28; `GpioA`/`GpioB` 0x00–0x24; `Rcc` 0x000, 0x028–0x030, 0x050, 0x0e0, 0x0e8, 0x0f0; `I2c1`/`I2c2` 0x00, 0x04, 0x10, 0x1c, 0x28; `Spi1` 0x00–0x18; `Pwr` 0x0c, 0x18. This is a `grep` of `write`/`modify` in `board.rs`. `SCB.CPACR` is written in `main.rs`.

### B2's register table (`BENCH.md:170-217`, 48 rows)

| Lines | Rows | Class |
|---|---|---|
| 170, 171, 173 | USART1.CR1, CR2, BRR | BI |
| 174–179, 197–202 | GPIOA/B MODER, AFRL, AFRH, OTYPER, PUPDR, OSPEEDR | BI (whole words written, L514–515 and L545–546). The pins are only configured; nothing is read from a pad |
| 183, 185, 187 | RCC.AHB4ENR, APB1LENR, APB2ENR | BI |
| 195 | SCB.CPACR | BI |
| 196 | RCC.D2CCIP1R | BI, by the amended rule: a selector's read-back is judged |
| 203–208 | I2C1/I2C2 CR1, TIMINGR, CR2 (masked) | BI. `CR2`'s mask leaves out what a transfer sets (`BENCH.md:166`) |
| 209–211 | SPI1.CR1, CFG1, CFG2 | BI |
| 212 | RCC.CR under `0x8018` | BI: `D2CKRDY` is the chip's, not the board's (REF-151 agreed here) |
| 172, 180–182, 184, 186, 188–194, 213–217 | USART1.CR3, the six unwritten RCC ENRs, SysTick, NVIC ×5, RCC.CFGR, D1CFGR, D2CFGR, D1CCIPR, D2CCIP2R | BI-r |

**All 48 are judged** (30 BI, 18 BI-r). None is BD or U.

### The records (`BENCH.md:83-90`)

| Word | Address | Class | Nucleo value |
|---|---|---|---|
| 0, boot word | `0x20000000` | BI, and the kit's gate. Its value also depends on the supply's history, because the firmware writes `0x2100b0f1` if `PWR_CR3` reads back other than LDO (`board.rs` L1141–1145). That is the gate's job, not a reason to record it | `0x2100B007`, judged |
| 1, `FLASH_OPTSR_CUR` at boot | `0x20000004` | judged, `bor-programmed`, mask `0x0000000c` | `0x0000000c` |
| 2, 3: record 0 status and value | `0x20000008`, `0x2000000C` | BD: what answers `0x76` on PB6/PB7 (nothing is wired) | record (`0x22020001`, `0`) |
| 4: record 1 status | `0x20000010` | **U:** the sheet's "OK whatever MISO reads" is `[inferred]` (`BENCH.md:254`), and PA7 meets the PHY (item 1) | record (`0x22020000` expected) |
| 5: record 1 value | `0x20000014` | BD: no flash on the Nucleo, "not a row" (`BENCH.md:400`) | not a row |
| 6, 7: record 2 status and value | `0x20000018`, `0x2000001C` | BD: U3 is absent | record (`0x22020001`, `0`) |

### The supply state (`BENCH.md:229-236`, `4240`'s B-2)

| Read | Class |
|---|---|
| `PWR_CR3`, `PWR_D3CR`, `PWR_CSR1` "power cycle, attach under reset" | **out:** each needs a power-on reset by hand |
| `PWR_CR3` after the boot | **U, record.** `LDOEN`/`BYPASS`/`SCUEN` are write-once from power-on (RM0433, as `BENCH.md:219`), so the word is the first writer's since the Nucleo's last power-on, which the kit cannot know. Rev V prediction: `0x00000042` |
| `PWR_CSR1` under `0x0000E000` after the boot | BI: `0x0000A000` |
| `PWR_D3CR` after the boot | BI: `0x0000A000` |

**Totals:**
- judged: 48 + 2 (words 0, 1) + 2 (`CSR1`, `D3CR`) = **52**;
- recorded: 5 (words 2, 3, 4, 6, 7) + 1 (`CR3`) = **6**;
- not a row: 1 (word 5);
- out: 3.

**Predictions:**
- 45 + 3 under the old selector rule became 48 judged under the amended rule (addendum): **hit**.
- Records and the supply rows: **hit**, row for row.
- Totals, 52 judged (addendum): **hit**. **MISS, in my own arithmetic:** the first prediction's "3 + 5 + 1 = 9 record or not a row" miscounts its own rows: 3 selectors, 5 record words, 1 not-a-row word and `CR3` make 10. Under the amended rule, the 7 left are 6 record and 1 not a row, row for row as predicted.

### Ruled, 2026-12-25T10:00Z (architect → aet3310): the three leans hold

Quoted from `~/.cache/aet-bus/aet3310.md`, "10:00Z: AET-WO-3311 step 0 item 2 ruled":

1. "**BI-r rows are judged.** … `run.sh` issues its own system reset before each ELF, and each BI-r row is read only after it. If the reset is skipped or fails, the row is `unclear`, never judged. `rows.tsv` marks the class (BI or BI-r) … One plant: a BI-r row fed a non-reset value reads `refutes`. One mutant that drops the reset gate, killed." The kit's word for `refutes` is `disagree`.
2. "**Word 4 (record 1 status) is `record`.** The sheet's "OK whatever MISO reads" is `[inferred]`, and PA7 meets the PHY."
3. "**`PWR_CR3` after the boot is `record`.** It's write-once since power-on, so the first writer's word. The three power-cycle reads are out of this kit."
- "**The GPIO rank:** R1 only for a pin the package configures, on a Sentinel-01 build. Build to `rank.sh`'s table. The R1 miss (86 against 15–35) is a recorded prediction miss, not a re-order."
- "**sentinel-02-bench's `BOR_LEV` row** (predicts 00, this Nucleo is at 11): make it `record`, with the reason "bor-programmed Nucleo", not a row that is `unclear` forever."

**Correction (adversarial pass, after the build):** `I2C2.CR2` (`BENCH.md:208`) is **BI-r**, not BI. `I2c2::init` writes only `CR1` and `TIMINGR` (`boards/sentinel-01-bench/src/board.rs`, `impl I2c2<Clocked>`), and `main.rs` makes no I2C2 transfer (L213 binds `_i2c2` and never uses it). My grep counted the transfer function's `CR2` write. So B2 is **29 BI and 19 BI-r**, all 48 still judged: both classes sit behind the same reset gate, and the row's expected `0x00000000` is the reset value. The table above keeps its first reading as the record.

**As built** (`spike/3311/collect.sh`): B2's rows are `PKG-B2-01`…`-48`, each note opening `BI:` or `BI-r:` (19 BI-r after the correction above); words 0, 1 and `CSR1`, `D3CR` are judged; words 2, 3, 4, 6, 7 and `CR3` are `record`; word 5 and the power-cycle reads are no row. A ledger row of `FLASH.OPTSR_CUR (BOR_LEV)` predicting `0x00000000` is cut as `record`, noted "bor-programmed Nucleo (ruled 10:00Z)".

## 3. The ledger rows

**Measured** by a scratch test, never committed. It is `crates/aethelgard-cli/tests/zz_3311_step0.rs`, which solves each spec as `ledger_tier1.rs:36-46` does, then runs `ledger::build`, `ledger::bench_rows` and `ledger::on_the_bench`. Host cargo, debug profile, base `67c22bcb`. Its dumps are committed as `spike/3311/dumps/<spec>.bench-rows.md` (the sheet) and `<spec>.ledger.tsv` (every row, with its class, judged, family, access, value and on-the-bench).

| Spec | Ledger rows | Judged | Other | `bench_rows` |
|---|---:|---:|---:|---:|
| `sentinel-01` | 404 | 197 | 207 | **167** |
| `sentinel-01-minimal` | 351 | 168 | 183 | 153 (equal to `3310`'s `REF-` set row for row) |
| `sentinel-02-bench` | 330 | 161 | 169 | **139** |

**By family and class, on the bench:**
- `sentinel-01`:
  - GPIO: 61 same-source, 32 ignored-by-model;
  - USART: 32 ignored, 9 same;
  - I2C: 14 same;
  - RCC: 8 ignored, 1 same, 2 silicon-only;
  - FLASH: 3 silicon-only;
  - SPI: 2 ignored;
  - CORE: 2 same;
  - PWR: 1 silicon-only.
- `sentinel-02-bench`:
  - GPIO: 65 same, 48 ignored;
  - I2C: 7 same;
  - RCC: 8 ignored, 1 same, 2 silicon-only;
  - FLASH: 3;
  - SPI: 2;
  - CORE: 2;
  - PWR: 1.
- No bench row in any of the three has a run-time value.

**The audit's count reproduces exactly, on `examples/sentinel-01.json`'s whole ledger** at the base: 404 rows, 197 judged (independent-rule 126 + observed 71), 207 other. Every cell of the audit's family-by-class table (`docs/reviews/2026-12-14-cx.md:102-112`) is equal. GPIO 93 and USART 41 make the 134. Prediction "not exactly, within ±10 %": **MISS** (it is exact).

**Kernel-clock rows:** 4 in each set (`D1CCIPR` `CKPERSEL`, and `D2CCIP2R` `USART16SEL`, `USART28SEL`, `I2C123SEL`). Under the amended rule each is a selector read-back, so judged. **No row judges a mux's behaviour.** Addendum prediction (0): **hit**. The first prediction's "3–6 rows" was right in count, under the old rule.

**Joined against `bench/aet/rows.tsv`** on register (field), address, mask and expected:

| Spec | Equal to a kit row | On which ELF | Not in the kit |
|---|---:|---|---:|
| `sentinel-01` | 151 | `sentinel-01-minimal.elf` (`REF-`) | 16: I2C2 (`CR1.PE`, `CR2` ×6), `APB1LENR.I2C2EN`, PB10/PB11 `MODER`, `AFRH`, `OTYPER`, `OSPEEDR` |
| `sentinel-01-minimal` | 153 | `sentinel-01-minimal.elf` | 0 |
| `sentinel-02-bench` | 99 | `sentinel-01-minimal.elf` (`REF-`), none on a `sentinel-02-bench` ELF. One more matches a `3304-` row on address, mask and expected only | 39: GPIOD (PD14's mode and speed, `OTYPER` ×16, `PUPDR` ×16, `GPIODEN`), PB5's mode, AF and speed, PA5's speed, and `FLASH.OPTSR_CUR` `BOR_LEV` expected `00` |

- **None of the 167 has run on the package ELF.** Prediction (≥ 100 on `REF-`, none on the package ELF): **hit**.
- `sentinel-02-bench` "30 or more match a `3304-` or `3310-` row": **MISS**. One does. Its 99 shared rows match `REF-` rows, which ran on another ELF.
- **A row the kit can never judge on this Nucleo:** `sentinel-02-bench`'s `FLASH.OPTSR_CUR` `BOR_LEV` predicts `00`, the part as delivered. This Nucleo is at `11` since `bor.sh` (`3310` F16), so the row is `bor-unprogrammed`, and on this part it reads `unclear` forever. Listed, not guessed.
- **`4425`'s `:1570` refusal:** `ledger::build` built all three at the base without error, so it does not reach either specification today.

## The binding test's time (amended stop)

The scratch test solves and builds all three ledgers and their bench rows in **0.24 s** (libtest's "finished in"). Each spec: solve 0.017–0.026 s, `ledger::build` 0.055–0.067 s, `bench_rows` 0.001 s (`times.tsv`, host, debug). The binding test does that work plus string compares, so it is two orders under `P3_SECONDS` (10 s). **No weight row, no stop.** Prediction 2–8 s: **MISS** (faster). The CI runner is slower than Furnace's host, but not 40-fold.

## 4. The main-built ELFs (measured 2026-12-25, after the 10:00Z ruling)

**How:** `spike/3311/build-elfs.sh`, as committed, in `container/IMAGE` (`aethelgard-tools@sha256:5072d92f…ea38`), from `git archive` of the branch head `24126be9` (its `crates/`, `examples/`, `boards/`, `Cargo.*` equal `origin/main` `dac6d4d8`'s: `git diff --quiet origin/main HEAD -- crates examples boards Cargo.lock Cargo.toml` exits 0), mounted read-only:

```
flock -o ~/.cache/aet-architect/full-suite.lock nice -n 10 ~/bin/capped-run --mem 12G --tasks 8192 -- --rm \
  -v /scratch/forge/aet-3311-work/src-24126be9:/repo:ro -v /scratch/forge/aet-3311-work/elfs:/work -w /repo \
  -e CARGO_HOME=/work/cargo-home -e CARGO_TARGET_DIR=/work/target-img -e CARGO_BUILD_JOBS=6 -e RUST_TEST_THREADS=6 \
  "$(cat container/IMAGE)" env -u TMPDIR bash /repo/spike/3311/build-elfs.sh
```

| ELF | sha256 | Prediction |
|---|---|---|
| `sentinel-01-minimal` | `ca26525231ea1b8639375a06573ee2b623ea1d6d141e6715b80f1b69b414e7e5` | moves from `6c08709b…`: **hit** |
| `sentinel-02-bench` | `39e3894672a9fad2bb76f361b26ce6f3fc68a9fe23ecbb42cc8c229d43fa2268`, the kit's `sentinel-02-bench-txtfc.elf` | `39e38946…2268`: **hit** |
| the package ELF | `f309534a…fedb` = `MANIFEST.json`'s (`bench_board_tier1`) | **hit** |

**So:** `sentinel-01-minimal` is re-cut as `MIN-` on a new kit ELF, `sentinel-01-minimal-main.elf`; `REF-` and its ELF stay, unranked and unbound, as the record of what ran. `sentinel-02-bench`'s rows (`S02-`) run on the kit's `-txtfc` file, the same bytes: no second copy.

## 5. The rank

`spike/3311/RANK.md`, made by `spike/3311/rank.sh`, whose header gives the rule. GPIO rows are R1 only for the pins the package configures, and only on a Sentinel-01 build. Otherwise B2's whole-word `OTYPER`/`PUPDR` masks would make every pin of a port a pass line, which is what a first run did (130 of 167 R1).

| Spec | R1 | R2 | R3 |
|---|---:|---:|---:|
| `sentinel-01` (A1) | 86 | 59 | 22 |
| `sentinel-01-minimal` | 72 | 59 | 22 |
| `sentinel-02-bench` (B) | 21 | 53 | 65 |

Prediction "R1 15–35": **MISS**. Every configured pin's `MODER`/`AFR`/`OTYPER`/`PUPDR`/`OSPEEDR` is under a B2 row, as are both I2C `CR2` masks and `USART1.CR1`'s bits, so R1 holds 86. Posted, not a stop. I build to this ranking unless it is re-ordered.

## 6. The fence

No worktree on Furnace, and no unmerged remote branch, changes `crates/aethelgard-cli/tests/bench_board_tier1.rs`, `docs/work-orders/AET-WO-3302.bench.md` or `AET-WO-3304.bench.md` against `origin/main`. Read with `git diff --name-only $(git merge-base …) -- <files>` for each of the 16 worktrees (`git worktree list`), and for each `origin/*` branch ahead of main. Prediction: **hit**. No stop.

## 7. The cost (measured at the build)

- **The kit's new rows: 517** (package 225, `MIN-` 153, `S02-` 139). Predicted 380–450: **MISS**, because the minimal re-cut (153) was not counted. The amended estimate, about 517, holds.
- **Counted lines** (code and tests) are in FEEDBACK's gates, measured at the end.
