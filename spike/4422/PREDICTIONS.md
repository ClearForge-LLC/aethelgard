# AET-WO-4422 (1): predictions, written before any measuring

Written 2026-12-03 on `wo/aet-4422-sensor-powerup` from `main` d4e01bdd, before opening either datasheet and before any `generate`, `build` or `simulate` run.

## Known before predicting (read, not measured)

- **T1 (`spike/4418/RESULTS.md` §1).**
  - `BMP581.cs` and `ICM42688P.cs` `Reset()` set `resetUntil = 0`. Only a soft reset sets a dead time (2 ms and 1 ms).
  - Our generated firmware reads the BMP581's identity under 20 µs and the ICM-42688-P's at 20–50 µs after reset release, in twin virtual time (sentinel-02-bench).
- **The 11 specifications carrying either sensor (4418 §3).** `examples/sentinel-01-ext-bmp581`, `sentinel-02-bench`, `sentinel-02-bench-hse8`, `sentinel-03`; fixtures `hse-crystal-16`, `hse-external-8`, `logger-4600`, `sentinel-02-own`, `sentinel-02-shaped`, `sentinel-03-radio`; the `i2c-spi-bench` template.
- **The generator today (`svd-hal/src/board/firmware.rs:1020-1040`, `AET-WO-4230` R6).** The firmware makes every identity and configuration step, then waits once, for the largest cited start-up (`settle_us`), then makes every data read.
  - The wait is sized in spins at HSI's fastest (64,958,976 cycles a second).
  - On the own fixture that is the ICM-42688-P's 20 ms, which covers the BMP581's 10 ms (`own_models_tier1.rs`).
- **The datasheets.** The repo cites Bosch BST-BMP581-DS004-13 v1.13 and TDK DS-000347 v1.9 by page. Neither is under `~/.cache/aet-held/`; copies are on the box under `~/.cache/aet-ds/aet-4220/ds/` and `~/.cache/aet-4230/ds/`.

## Predictions

| # | Prediction | Confidence |
|---|---|---|
| P1 | **BMP581.** The held v1.13 states a power-on time before the first register access. I expect about 2 ms, max, the same figure as `t_soft_res`. | medium: the figure might be typical only, or the soft-reset row alone |
| P2 | **ICM-42688-P.** The held v1.9 states "start-up time for register read/write from power-up" as 1 ms, max (the electrical table, not the gyro/accel start-up). | medium-high |
| P3 | **The 10 ms and 20 ms `settle_us` cite something else.** They are data start-up figures (the BMP581's first conversion; the ICM's accel or gyro start-up), not the power-on-to-register-access rows. So the new wait is a different, smaller figure, and the existing wait stays. | medium |
| P4 | **4418's "held nowhere" means no document under `aet-held`,** not that the documents lack the figure. Both figures are in the copies on the box. | medium |
| P5 | **t = 0.** No specification declares rail-up to reset release. The conservative reading, that the sensors power up when the MCU leaves reset (the twin's t = 0), is the one to adopt. Held bounds (the reset supervisor's delay, the STM32H7's reset temporization) only add margin, so they are an option, not a premise. | high |
| P6 | **Where the wait goes.** One wait, the largest of the parts' power-up times, before the first access to any scripted sensor: before the identity reads, at the start of the scripted section, as R6's "power up together" reasoning gives. The existing data wait stays where it is and is not shortened. | medium-high |
| P7 | **Every one of the 11 specifications' generated `main.rs` moves by one line,** a second `settle(N)` call, and so does its ELF. Every committed verdict that hashes the firmware or the boot's witnessed steps moves. Nothing else moves. | medium |
| P8 | **Twin virtual time per spin is far shorter than silicon's** (Renode executes a spin loop at its own instructions-per-second, not HSI's). So a wait sized for silicon may still land the identity read inside a model dead time counted in virtual time. I expect it does not: the spin count for 2 ms is about 130,000 iterations, which I expect Renode to account at or above its nominal clock. This is the measurement that decides whether the build is "a wait plus a dead time" or needs the dead time in model time. | low |
| P9 | **The boot cost is about 2 ms on silicon** per board, against a 100 ms window. No committed verdict's pass/fail changes; only bytes and hashes move. | medium |
| P10 | **The OWN pins** in `crates/aethelgard-twin/src/model.rs` for both model files move (their sha256), and `crates/aethelgard-cli/src/ledger.rs`'s line citations into `ICM42688P.cs` (L198–201, L200, L287) move if lines shift. `ledger.rs` is outside the fence: a fence question. | high |
| P11 | **Fab packages.** If a committed package's MANIFEST hashes the firmware (`fab/sentinel-01-bench`, a board without either sensor), it does not move. No package of the 11 moves unless it holds generated firmware: I expect none does. | medium |
