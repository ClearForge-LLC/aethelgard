# AET-WO-4417 FEEDBACK: the guarded twin before Sentinel-02

Builder: the 4417 builder, 2026-11-29. Branch `wo/aet-4417-tviburi-gate` from `main` `e31be4f9`, with `main` `8f4a6eee` (#432, this WO) merged in. This file opens at part (1) and is finished at the work order's close. The record is `spike/4417/RESULTS.md`.

## Findings

**F1. Our foreign platforms never declare the HSE, so the stock twin runs a foreign HSE board's crystal at Renode's 8 MHz default** (ours, C1).
- `aethelgard-twin` `platform.rs:1107` `emit_hse` writes `rcc: hseFrequency` only when `foreign_clock` is absent.
- Sentinel-03's 16 MHz crystal (`mcu.hse.crystal`) is therefore not on its foreign platform. Tviburi's RCC guard refuses `TVI-RCC-HSE` at the HSE start (R5, PC `0x081088C0`), and the stock RCC silently takes 8 MHz.
- No verdict reads the derived clocks today: the foreign timers' rates are declared in `foreign_clock`. **But the stock twin's HSE is not the board's.**
- The guarded emitter declares it on `tviburiRcc`. The stock foreign platform's bytes stay unless a ruling moves them.

**F2. On the stock twin, ArduPilot reads 0 V at VBAT_SENSE** (ours, C3, a ruling).
- The guard refuses `TVI-ADC-LEVEL` (channel 10, PC `0x08107244`). The specification holds the divider (`power.sense`, 100 kΩ over 10 kΩ) and the pack's range, and no run level.
- Which level a run presents is `RESULTS.md` §11 Q2.

**F3. Tviburi's USART guard and our `AethelgardSTM32DMA` lose ArduPilot's MAVLink link together** (the seam).
- Bisected on Sentinel-03 (§3): with the USARTs stock, the rest of option (a) runs DShot. With the DMAMUX stock, it doesn't. Pacing the USART requests in our model doesn't cure it.
- The cause is not found in part (1).

**F4. `ci/shard.sh plan` must run inside the tools image after `shard.sh build`.** On the host it fails linking ngspice, and alone in the image it refuses the stale build. The route-guard memory's "before every push" recipe should say so. It passed here (3,653 names, 20 shards).

## For Tviburi (each a candidate Tviburi work order; nothing in Tviburi was changed)

- **T1. `RCC_CFGR.MCO1` = HSE refuses on every ArduPilot H7 build with an HSE.** The guard allows 000 only (`GuardedSTM32H7_RCC.cs:1569`). ArduPilot's `stm32h7_mcuconf.h` defaults `STM32_MCO1SEL` to `HSE_CK` whenever `STM32_HSECLK` isn't 0 (lines 113–121, 300–301, in Aethelgard's pinned ArduPilot image). Refused at 0 s on Sentinel-03 (PC `0x081088B8`).
- **T2. `RCC_APB2ENR.USART6EN` is allowed 0 only** ("a kernel-clocked peripheral the query does not cover", `:2035`). So USART6, Sentinel-03's WIFI MAVLink port, behaves as disabled under the guard. Its DMA requests (71, 72) refuse in the DMA guard as "no model raises".
- **T3. The release tarball ships no restate files.** A consumer fetches them by their `MANIFEST` `source` lines or emits them. Either is a second input beside the asset.
- **T4. The ten restate files are interdependent.**
  - The GPIO file names `tviburiTimer1`/`8` (47 routes).
  - The RCC file re-registers every stock name, so a consumer's own `@none` for that name is undone (E39 on Sentinel-03).
  - The DMAMUX file names `tviburiDma1`/`2`.
  - A consumer restating a subset rewrites three of the ten.
- **T5. The subset contract is undefined.** `witnessed.sh` demands every `MANIFEST` instance; `tviburi-check` admits a subset by name.
- **T6. For option (c), the DMA guard would acknowledge a paced request.** It refuses TIM1_UP (request 15) as "no model is acknowledged for". The timer guard would also take the `UDE`/`DCR`/`DMAR` burst that `retype.rs`'s models implement.
- **T7. Tviburi's armed verdict ("arms at 9.3 s with no record") is on 4400h's HSI Sentinel-03 ELF (`dbf598d8`), in recorded mode, with a stand-in battery level.** Today's Sentinel-03 (HSE, USART6) refuses T1 and T2 at 0 s. Both are true of their own ELF.
