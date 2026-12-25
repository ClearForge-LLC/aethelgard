# AET-WO-4420 Amendment 1, measured before stage B: STOP, where each schema-3 ledger row falls

Builder: aet4419, 2026-12-25, on `main` at `ea1cbb7e` (#530 merged). This measures first, as the amendment orders:
"list every schema-3 row with the member or group it falls to. If any row maps to no H7 peripheral, or to more than
one member, stop and report."

**The amendment's stop fires, on 97 rows.** Its rulings are asked here as AQ1–AQ3, apart from STOP.md's Q1–Q14,
which are ruled.
- 1,859 of Tviburi v0.3.0's 1,956 ledger rows fall to exactly one place: 1,793 to a restate member and 66 to the H7
  group. No row falls to two members.
- **97 rows map to no H7 peripheral and no member: the SPI guard's** (`Tviburi.GuardedSTM32H7_SPI`; 90 `field` rows,
  7 `bench` rows).
  - No restate file declares that class. The MANIFEST's `class` and `retype` lines have the consumer retype `spi1`
    and `spi2` to it, and the engine does so only where its platform declares them (`guard.rs:317`).
  - `spi1` and `spi2` are not in Renode's stock files. The three files declare one SPI, `spi4`. Aethelgard's own
    emitted platform lines declare `spi1` and `spi2`, so they are no instance of the H7 platform's `RENODE_FILES`. → **AQ1.**
- **Two premises of the amendment are not v0.3.0's:**
  - **`peripheral` is a model class, not an instance name.** The amendment says "a platform instance name
    (`sysbus.spi1`, `sysbus.rcc`)". In v0.3.0, the `field` and `bench` rows name a guard class
    (`Tviburi.GuardedSTM32H7_RCC`). The `model` rows name a stock class (`Analog.STM32H7_ADC`) with an `instances`
    list. The attribution still works, by class (§1). But the second limit and plant (d) are stated with instance
    names. → **AQ2.**
  - **The H7 group holds none of the states the amendment names for it.** The amendment defines the group as the
    rows "of the H7's peripherals that have no restate file (`inherited-unaudited`, `stock-wrong`, `reserved`)",
    which the guard uses as its allow-list.
    - Measured: all 147 `stock-wrong` rows and all 371 `reserved` rows are on guard classes. They fall to members,
      except SPI's 4 and 13.
    - Of the 120 `inherited-unaudited` rows, 93 are on guard classes.
    - The group is 66 rows: 27 `inherited-unaudited` `model` rows (stock classes), 37 `tag` rows (stock `Tag`
      registrations) and 2 `canned` rows.
    - So the group hash binds the stock peripherals' declarations, not the guards' allow-list rows. → **AQ3.**
- **Stage B:** folding the amendment in costs no extra rebind and no extra trace version. The size is unmeasured
  (§4).

Tool: `spike/4420/probe-ledger.py` (python3 -I, reads only its inputs; exit 1 on the amendment's stop). Inputs: the
release tarball (`672842c2…4c1d`, `container/TVIBURI`'s). Renode's three stock files come from the pinned image
`7db85923…`, each checked against the MANIFEST's `stock` line. Output:
- every row, with where it falls and why: `spike/4420/out/stage-b/ledger-rows.tsv`;
- the summary, including state by destination: `spike/4420/out/stage-b/ledger-summary.txt`.

## 1. How a row falls

The ten restate files are the MANIFEST's `file` lines, in load order.
- **Each declares exactly one guard class** (`name: Tviburi.Class @ …`; the probe checks it), and no class is
  declared by two files.
- The MANIFEST's `class` and `retype` lines add an eleventh guard, SPI, which the consumer declares.

| row kind | rows | its `peripheral` | falls to |
|---|---|---|---|
| `field` | 1,834 | a guard class | the member that declares the class; SPI's 90 to none (the stop) |
| `bench` | 46 | a guard class | the same; SPI's 7 to none (the stop) |
| `model`, with `guarded_by` | 10 | a stock class, with `instances` | the guard's member. That member cancels each of those instances (`name: @none`); all ten are checked |
| `model`, without | 27 | a stock class, with `instances` | the H7 group. Every instance is declared in the three stock files, and none is one a member cancels |
| `tag` | 37 | `Tag` | the H7 group. Each is a stock `Tag <a, b> "NAME"` registration, its name and range matched |
| `canned` | 2 | a stock class | the H7 group (`system_flash_ro`; `fmc`, not `pwr`). Declared in the stock files and cancelled by no member |

The H7 group is built from the stock files' own declarations, as the amendment requires ("never as 'no restate
file'"). The rcc file also re-registers stock instances onto `tviburiRcc` (`adc3: @ {…}`, `gpioPortA: @ {…}`). A
re-registration is not a declaration, so those instances stay with the member that declares or cancels them.

## 2. Per member, in load order

| member | rows | guard class |
|---|---|---|
| `stm32h7-rcc-restate.repl` | 692 | `GuardedSTM32H7_RCC` |
| `stm32h7-gpio-restate.repl` | 35 | `GuardedSTM32_GPIOPort` |
| `stm32h7-dmamux-restate.repl` | 27 | `GuardedSTM32H7_DMAMUX` |
| `stm32h7-timer-restate.repl` | 228 | `GuardedSTM32_Timer` (TIM1 and TIM8; the other twelve timers' stock row is in the H7 group) |
| `stm32h7-dma-restate.repl` | 140 | `GuardedSTM32DMA` |
| `stm32h7-flash-restate.repl` | 144 | `GuardedSTM32H7_Flash` |
| `stm32h7-usart-restate.repl` | 142 | `GuardedSTM32F7_USART` (8 instances; `lpuart1`'s stock row is in the H7 group) |
| `stm32h7-i2c-restate.repl` | 100 | `GuardedSTM32F7_I2C` (i2c1–3; `i2c4`'s stock row is in the H7 group) |
| `stm32h7-adc-restate.repl` | 210 | `GuardedSTM32H7_ADC` |
| `stm32h7-pwr-restate.repl` | 75 | `GuardedSTM32H7_PWR` |
| none (the stop) | 97 | `GuardedSTM32H7_SPI`, on `spi1` and `spi2`, which the consumer declares (`spi4`'s stock row is in the H7 group) |
| H7 group | 66 | none |

## 3. Rulings asked

**AQ1, the SPI guard's 97 rows.**
- **(a) [lean]:** bind them as an entry of their own, named by its guard class: one sha256 over the class's rows in
  file order, present when the run retypes `spi1` or `spi2`, which is when the guard is loaded. The code is in
  `Tviburi.cs`, already bound in the member list.
  - The binding then becomes **one entry per guard class the run loads**. Ten classes have a restate file, whose
    sha256 the entry also carries; one is the consumer's.
  - The amendment's "maps to no H7 peripheral" is relaxed for these rows only. They are on the H7 part's SPI1 and
    SPI2 (RM0433), which Renode's stock files do not model.
- (b) Fold them into `Tviburi.cs`'s entry. Then any SPI ledger change moves every guarded H7 verdict, including those
  that load no SPI guard.
- (c) Fold them into the H7 group. That puts guard rows in the group the amendment defines by the stock files.

**AQ2, the second limit and plant (d), restated for class keys.**
- Rows name a class, so the collision is not a second family's `sysbus.spi1`. It is a second family that **reuses a
  guard class**.
  - The H7's guards are mostly generic: `GuardedSTM32F7_USART`, `GuardedSTM32F7_I2C`, `GuardedSTM32_Timer`,
    `GuardedSTM32_GPIOPort`, `GuardedSTM32DMA`.
  - So an F4 or F7 family is likely to reuse one, and its rows would fall to the H7 member.
- For the H7 group the collision stays by instance name, through the `model` rows' `instances`.
- Lean: restate (d) as "a non-H7 ledger row on an H7 guard class (`Tviburi.GuardedSTM32F7_USART`) moves the H7
  member it collides with". Add a (d2) for a stock `model` row on an H7 instance name (`usart1`), which moves the H7
  group.
- The limit's text in roadmap §7.1 changes the same way. Closing it still takes ledger rows that name their family.

**AQ3, what the H7 group binds.** As measured, the group is the stock peripherals' own rows: `model`, `tag` and
`canned`.
- The guards' `stock-wrong`, `reserved` and other rows are each with their guard's entry. So under AQ1 (a), every
  allow-list row the guard reads is still bound, by its class's entry.
- **Lean:** define the H7 group as the `model`, `tag` and `canned` rows whose instance or registration is in
  `RENODE_FILES`, as the probe does, and drop the parenthesised state list from the amendment's text. If the ruling
  meant the group to hold the guards' allow-list rows across classes, say so: that is a different split, and every
  `reserved` row would move from its member to the group.

**Nothing else moves.** `RENODE_FILES` (`platform.rs:37`) is already the H7's per-family list (753 → 743 → h7). So
the amendment's "Renode's stock files" line needs no new derivation, only that the binding names those three files
and no whole set.

## 4. Stage B

**No extra rebind and no extra trace version.**
- Stage B writes the twin field and the header's tool hashes (trace 22, the package rebound once by `write`).
- Amendment 1 changes the same two places: the guarded twin field, and the `TVIBURI` and `TVIBURI_LEDGER` header
  entries at `campaign.rs:1658-1664`.
- Done separately, it is a second header change, a second trace version and a second rebind of every guarded
  verdict.

**What it adds:**
- the class → entry map, from the member files the engine already composes (`guard.rs`'s `class` and `retype`
  reading);
- the per-entry row hashes;
- plants (a) to (d), plus (d2) if ruled, each a planted release with a mutant.

**Unmeasured: stage B's size against the ~2,500-line stage ceiling.** I have not sized it. If it goes over,
STOP.md §8 already offers B1 (the binding) and B2 (the twin). Amendment 1 belongs with B2, the twin and header half,
so B2 stays one header change. I size B before building it.

**CR-H1** (each tool set against what the tool opens at run time) is measured beside this record, in
`spike/4420/out/stage-b/cr-h1.md`, with its own ruling asked (CQ1).
