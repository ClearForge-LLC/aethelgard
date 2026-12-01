# AET-WO-4421 — the DMA model stops a stream as RM0433 says: clearing EN suspends it, sets TCIF and restarts at the buffer's start

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** `main`, named in the kickoff.
**Branch:** `wo/aet-4421-dma-suspend`.
**Author:** Claude (architect) · **Builder:** strong tier (`AET-WO-4417`'s builder, who has the context), with a full adversarial pass and a reduction pass.
**Phase:** P4, ahead of `AET-WO-4500`. Written 2026-12-01. **Cadence:** a measurement and a stop, then one PR.

**Why now.**
- Tviburi's `TVI-WO-1300d` stage (1) (bus 2026-12-01T04:52Z; Tviburi `spike/1300d/RESULTS.md`) traced the lost MAVLink link, `AET-WO-4417`'s open finding, to **our own DMA model**, not to Tviburi's USART guard.
- **The fault.** ArduPilot ends each received frame at IDLE by clearing `EN` while `NDT` > 0.
  - On an unpaced stream, `AethelgardSTM32DMA` (`models/renode/AethelgardSTM32DMA.cs`) sets no `TCIF` and keeps its hidden `dataOffset`.
  - So the next frame lands at `M0AR` + k. Traced: a byte at `0x38001941` where silicon puts it at `0x38001940`, and 870 of 934 bytes landed past the 64-byte buffer.
  - RM0433 Rev 9 §15.3.16 (p. 654) says otherwise: clearing `EN` suspends the stream, the transfer-complete flag is set, and the next enable starts from the programmed addresses.
- **Scratch patches** (Tviburi's, not committed): `TCIF` alone gives 347 B on usart1, the offset reset alone 719 B, **both 8,238 B with 7,360 DShot transfers**. That's `4417`'s (a′) result with the link alive.
- **Every unguarded foreign run on a DShot board uses this model today,** so some committed foreign verdicts were judged against a broken receive path.

**Grounds.** RM0433 Rev 9 §15.3.16, p. 654 (read at source before any change, its text quoted in the spike). `INV-07`, `INV-08`; `RUL-09` (b).

> **What this is.**
> - **(1) Measure first,** predictions in `spike/4421/PREDICTIONS.md`.
>   - **Reproduce** the fault in a tier-1 test on a planted ELF: a receive stream stopped with `NDT` > 0, then re-armed. Assert where the next byte lands and whether `TCIF` is set.
>   - **Quote p. 654,** and say what it prescribes for the paced and unpaced cases alike: the flag, the counter, and the restart address.
>   - **The verdicts that will move:** run every committed foreign verdict and every DShot board's `simulate`/`verify` on `main`, then predict which ones the fix changes and why. Expect the MAVLink-bearing runs on Sentinel-03 and the DShot fixtures.
>   - **Stop** with the table.
> - **(2) Build to the ruling:** the model follows p. 654 on every stream, paced or not. Each behaviour comes with a planted case, and each test with a mutant.
>
> It is NOT Tviburi's DMA guard, or any change to Tviburi.

## 2. Acceptance

- **The planted re-arm:** the next byte lands at `M0AR`, and `TCIF` is set when `EN` clears with `NDT` > 0. Mutants: the flag not set; the offset kept.
- **Sentinel-03's foreign run under (a′)** carries the MAVLink stream: about 8,238 B on usart1, as the scratch patch predicts. DShot still runs.
- **Every moved verdict is listed** with its cause. Every other committed verdict is byte-identical, by a hash list.
- **CI is green.**

## 3. Fences

- **Fence:** `models/renode/AethelgardSTM32DMA.cs`, its tests, fixtures, the committed verdicts the fix moves (listed), `spike/4421/`, and `docs/work-orders/AET-WO-4421*`.
- **Not:** Tviburi; the guarded path (`4417`'s); the steering documents.

## 7. Flag-and-stop conditions

- After (1), with the table.
- **p. 654 doesn't say what the scratch patch assumes.** Stop with the quote.
- **A verdict moves for a reason other than the receive path.**
