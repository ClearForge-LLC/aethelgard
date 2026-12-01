# AET-WO-4422 — the sensors wait for their power-up: a dead time in each model's `Reset()`, and a generator that waits for it

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** `main`, named in the kickoff, after `AET-WO-4421` merges.
**Branch:** `wo/aet-4422-sensor-powerup`.
**Author:** Claude (architect) · **Builder:** strong tier, with a full adversarial pass and a reduction pass.
**Phase:** P4, ahead of `AET-WO-4500`. Written 2026-12-01 from `AET-WO-4418`'s stop (its T1, ruled out of 4418 at 17:55Z). **Cadence:** a measurement and a stop, then one or two PRs.

**Why now.**
- The 2026-11-30 audit's T1: our sensor models answer at t = 0 after power-on.
  - `BMP581.cs` and `ICM42688P.cs` `Reset()` set `resetUntil = 0`. Only a soft reset sets a dead time (2 ms and 1 ms).
- **Measured by `4418`** (`spike/4418/RESULTS.md` §1, T1): on our own generated firmware, the twin reads the BMP581's identity under 20 µs after reset release and the ICM-42688-P's at 20–50 µs.
  - These are the twin's virtual times; Renode gives the clock start-up and the bus bit times little duration.
  - Silicon needs its datasheet power-up time first. A firmware that reads that early would fail on the bench, and the twin passes it.
- **Adding the dead time alone fails all 11 committed specifications** carrying either sensor (4418's cost table §3). So the generator must wait first. That is `aethelgard-svd-hal`'s firmware generator, outside 4418's fence.

**Grounds.** `INV-07`, `INV-08`. 4418 Q1 (ruled 2026-12-01T17:55Z). The existing settle wait (`svd-hal/src/board/firmware.rs`, the `settle_line` of `AET-WO-4220` / `4230` R6) is the place a power-up wait joins.

> **What this is.**
> - **(1) Measure first,** predictions in `spike/4422/PREDICTIONS.md`.
>   - **Each part's power-up time, from a held datasheet** by revision and page: BMP581 power-on to first register access; ICM-42688-P start-up to register read/write. A time not in a held document is a stop, not a guess.
>   - **What t = 0 is.** Is the model's reset release the sensor's power-on? That depends on how long the shared rail is up before the MCU leaves reset, which no specification declares today. Say what the twin should assume and why. The conservative reading is that they power up together.
>   - **Where the wait goes:** in the generated firmware, before the first access to each part (not only before data reads), and its cost on the 11 specifications' boots.
>   - **The moved bytes:** every committed generated firmware and twin verdict the wait changes, listed with the reason; the pins in `crates/aethelgard-twin/src/model.rs` (`OWN`).
>   - **Stop** with the table.
> - **(2) Build to the ruling.**
>   - Each model refuses an access inside its dead time by name, as the soft-reset path already behaves.
>   - The generator waits.
>   - A planted firmware that reads early fails.
>   - Each test comes with a mutant: no dead time; no wait.
>
> It is NOT `AET-WO-4418`'s other T-findings (T2 is its stage 6), or the DMA model (`AET-WO-4421`).

## 2. Acceptance

- **A firmware that reads either sensor inside its cited power-up time fails** in the twin, by name.
- **Every committed specification's generated firmware waits and passes.** Each moved file is listed with its cause; every other one is byte-identical, by a hash list.
- **Each power-up time is cited** by document, revision and page, with a bench row for silicon to confirm.
- **CI is green.**

## 3. Fences

- **Fence:** `models/renode/BMP581.cs` and `ICM42688P.cs` (`Reset()` and the access check); their pins in `crates/aethelgard-twin/src/model.rs`; `aethelgard-svd-hal`'s firmware generator (`src/board/firmware.rs`); their tests and fixtures; the committed outputs the wait moves (listed); `spike/4422/`; `docs/work-orders/AET-WO-4422*`.
- **Not:** the steering documents; the DMA model; 4418's stages; Tviburi.

## 7. Flag-and-stop conditions

- After (1), with the table.
- **A power-up time held in no document.**
- **A committed board moves for a reason other than the wait.**
