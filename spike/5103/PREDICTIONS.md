# AET-WO-5103 predictions, written before any measurement

The base is `main` `10f9e72e`. Committed at 17:24Z on 2026-12-26 from reading code only. Nothing has been fetched, compiled or run. Each prediction is scored in `RESULTS.md`.

**The spec.** `examples/sentinel-01-minimal.json`, with `mcu.part` set to `STM32F405RGTx` and nothing else changed (`f405.json`).

**The probe.** It has two passes.
- **Pass A:** the `Family::F4` variant and its `of` arm only.
- **Pass B:** the smallest arm or data row that lets each gate run, each one logged.

## Pass A: what fails to compile

- **P1.** Each exhaustive `match` on `Family` fails with E0004, and nothing else does. That is five sites: `ir/solve.rs:31` (`reserved_pins`), `svd-hal/lib.rs:68` (`pin_table`), `pincheck/lib.rs:483`, `hwdef/lib.rs:483` and `ir/tests/family.rs`, if that test matches. Three other sites compile unchanged and change meaning silently:
  - `schematic.rs:1763`, a `matches!`;
  - `cli/main.rs:3869`, an `ok_or_else`;
  - the three `unwrap_or(Family::H7)` defaults, `solve.rs:53`, `:64` and `offboard.rs:401`.

## Pass A's binary, with the F4 arms unfilled: what each gate answers

- **P2. `validate`:** it refuses the F405 by name, and not at the family: `PowerPartUnknown` at `mcu.part`, because `ir/data/power-parts.json` has no `STM32F405RGTx` row. If `validate` reads the pin table first, the refusal is `pin_table`'s `UnknownPart` instead.
  - The family check at `cli/main.rs:3869` now passes, since `of` returns `Some(F4)`. So the refusal comes from a data table, not from the gate meant to refuse.

## Pass B: each gate with the smallest arms

The arms are these.
- **`pin_table`:** builds the F405's own table from the fetched XML.
- **`reserved_pins`:** the F405's SWD pins and its OSC pins `PH0`/`PH1`. On the 64-pin F405RG these are `PH0`/`PH1` too.
- **The other matches:** each copies the H7 arm, and is logged as copied.
- **The data:** an F405 `power-parts.json` row, copied from the H7's with its rail fields unchanged, logged as copied data.

Predictions under those arms:
- **P3. `validate`:** it accepts. Nothing in `validate` reads a chip fact beyond the part's rows.
- **P4. `solve`:** it accepts or refuses by pin. sentinel-01-minimal's pins are on LQFP144 balls. Some, such as `PE*`, `PF*` and `PG*`, do not exist on the F405RG's LQFP64. If the spec names hand pins there, `solve` refuses them by name as absent from the table, which is honest. Any auto-assigned pin is drawn from the F405's own AF table, which is honest too.
- **P5. `solve` answers H7 facts for an F405 without a refusal.** This is the predicted headline finding. The clock solve (`ir/clock.rs`, `kernel_clock.rs`) and the VOS solve (`vos.rs`) take no family. They will solve the F405's clock as an H7's:
  - a 480 MHz-class PLL1 with the H7's VCO ranges and `PLL1RGE` codes;
  - the `D1CPRE`/`HPRE` domains;
  - a VOS0/VOS1 scale and the H7's flash wait-state table;
  - `SolvedKernelSwitch.pllckselr`, `.pllcfgr` and `.pll1divr` words, which are H7 register layouts.

  An F405 tops out at 168 MHz, has one main PLL with different `M/N/P/Q` limits, its own `PWR_CR.VOS` and a different `FLASH_ACR` latency table. All of that is wrong, without a refusal.
- **P6. `solve`'s UART and timer placement answer the H7's AF numbers,** where the solve reads them from held tables and not from the pin table. In the predicted order of the AF classes: the SPI and I2C kernel clocks, and `UartPlaced`/`Channel`, which `5101` §4 names as AF-carrying.
- **P7. `generate`:** it accepts and emits H7 firmware:
  - the H7's RCC, PWR and FLASH register words, from the oracle constants in `svd-hal/board.rs:5613-6103`;
  - the H7's memory map, with AXI SRAM at `0x24000000` and the H7 vector table size;
  - a `cortex-m7` target triple or linker script;
  - no refusal. This is the second headline finding, M2 and M3 in `BOUNDARY.md`.
- **P8. `emit`:** it refuses by name at `schematic.rs:1763`, as `UnknownPart` with `known: "STM32H753ZITx"`, unless pass B widens that `matches!`.
  - If widened, `emit` draws the F405 from the pin table, which is honest for its pins.
  - The decoupling and power pins come from H7-shaped held rows (`VCAP`, `VDDLDO`, `VDD33USB`), so the F405's `VCAP_1`/`VCAP_2` are drawn wrong, or refused only if a pin is missing from the table.
- **P9. `twin` (the engine's run path):** `twin/platform.rs:838` writes `using "platforms/cpus/stm32h753.repl"` for any part.
  - `simulate` boots an F405 topology on an H7 platform, a Cortex-M7 at the H7 map, with no refusal.
  - `twin/guard.rs:240` maps only `STM32H753ZITx` to a package, so the twin's guard refuses the F405 by name or panics. Predicted: by name.
- **P10. The stock F4 twin:** Renode 1.17.0 in the pinned image holds `platforms/cpus/stm32f4.repl` (and an `stm32f405` or `stm32f407` variant). A bare UART hello, built for `thumbv7em-none-eabihf` at `0x08000000` with USART2 at `0x40004400`, prints on it.
  - The engine's own run path cannot select it: the platform include is a constant, so the boot needs a probe arm.
  - Tviburi's guards are H7-only and absent for F4.

## The table, before measuring

- **P11. Of `5101`'s 470 S+A places:**
  - **Will break or lie for an F405:** most of M2, the clock and supply (162), and M3, the register facts and firmware (105).
  - **Will not:** M1's part data (101) splits about half and half. The AF tables and package are D: the pin table carries them. The kernel clock types are S: they need an adapter.
  - **M4, the twin (82):** breaks wholesale on the platform constant. Most of it is A.
  - **M5, the ecosystem (20):** ArduPilot `hwdef`. It is D for the MCU row (`hwdef/lib.rs:483`), and it holds in the F405, since ArduPilot has F405 targets.
- **P12. The class mix of what breaks:** more A than R. R falls in M2: an F4 clock tree is not the H7's with other numbers, since it has one PLL, no D1/D2/D3 domains and no SMPS/LDO choice. So `clock.rs` and `kernel_clock.rs` need an F4 module, not a table. The pin and AF side is D, because the XML is the data.
- **P13. The first F4 work order:** M1 plus M2's refusal. Make every `Family` default a refusal, `unwrap_or(H7)` at `solve.rs:53`, `:64` and `offboard.rs:401`, then give `clock`, `vos` and `generate` an F4 arm that refuses by name. That comes before any F4 clock model. Then M2 proper.

## Scored after measuring (`RESULTS.md`, `TABLE.md`, `TWIN.md`)

| # | Score | What was measured |
|---|---|---|
| P1 | **Mostly right.** | 4 E0004s, not 5: `ir/tests/family.rs` uses `assert_eq!`, not a `match`. The three silent sites and the `unwrap_or` defaults were as named. |
| P2 | **Right.** | `PowerPartUnknown` at `mcu.part`, on main and on the probe. |
| P3 | **Wrong.** | `validate` did not accept under the planned arms. Three more had to move first: the single-MCU rule (`power_parts.rs:3247`), the pin-table loader's three H7 constants, and the speed table's part, through the witness ledger. With them, it accepted. |
| P4 | **Right.** | `sentinel-01-minimal`'s solved pins all exist on the LQFP-64 with the same AF numbers. In the hard case, a variant with a hand pin on `PE2` (`runs/f405-pe2.json`), `solve` refuses by name as `UnknownPin`. |
| P5 | **Right, and wider than predicted.** | The whole `clock` object, `core_supply`, the UART BRR, SPI's `per_ck`, I2C's `TIMINGR` and the output speeds are the H7's. Two keys differ from the H7 topology: `mcu` and the specification hash. |
| P6 | **Wrong in kind.** | The AF numbers came from the F405's own table, and they are right. The lie was in the kernel clocks feeding the timings, not in the AF numbers. |
| P7 | **Right, with one wrong detail.** | The H7's register words, header and platform, with no refusal. But the linker script's map is right for the F405 by coincidence: 1 MB of flash at `0x08000000`, and 128 KB at `0x20000000`, which is not AXI SRAM. The target triple is the same, and right for an M4F. |
| P8 | **Right, and worse than predicted.** | Refused at `schematic.rs:1763` as predicted. Widened, it drew the H7's symbol and footprint, and wired the F405's pin positions onto the H7's pads. |
| P9 | **Right, read statically** (`TWIN.md`). | The emitted platform is `stm32h753.repl` for any part. The twin's guard refuses by name. Not booted: the lock was held. |
| P10 | **Half scored** (`TWIN.md`). | The engine's path cannot select stock F4, and Tviburi is absent for F4. That `stm32f4.repl` is in the image and that the hello prints on it is unscored: not run, lock held. |
| P11 | **Right on M2, M3 and M4; M1 wider.** | M1 needed more A and D places than predicted (the loader, the one-MCU table). M5 was not reached by the four gates. |
| P12 | **Right.** | The R places are all in M2, M3 and M4 (9). M1 is A and D only. |
| P13 | **Kept, with the refusals widened.** | The first work order is the refusals, but at more places than the three `unwrap_or`s: everywhere that lied (`TABLE.md`, order 1). |
