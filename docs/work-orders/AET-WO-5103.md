# AET-WO-5103: spike the STM32F405 as the family dispatcher's second arm, to find every H7 assumption cheaply

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** live `main`, named in the kickoff.
**Branch:** `wo/aet-5103-f405-spike`. The PR carries records only.
**Author:** Claude (architect) · **Builder:** strong tier, with a targeted adversarial pass.
**Phase:** P5, ordered by Scotty 2026-12-26: "spin up two builders that go ahead and start spiking both chips at the same time". It runs beside `AET-WO-5104` (the RP2350).
**Cadence:** a measurement that stops. No crate code merges. A throwaway probe branch is allowed and kept as a patch under `spike/5103/`.

**Why.** M1's `Family` dispatcher has one arm, the H7's (#531). A second arm on a chip that is ST, Cortex-M and modelled by Renode finds the H7 assumptions at the lowest cost. `AET-WO-5100` F9 measured the F405 as the cheapest second family (twin, firmware and Tviburi). What the F405 can't prove is vendor neutrality; that is `5104`'s job.

**Grounds.** `AET-WO-5100` and `5101` (their FEEDBACK and `spike/5101/RESULTS.md`, the baseline of 1,844 IR units and 946 places outside the IR); `5102` (M1, `family::of`, the `RUL-23` ratchet); `architecture.md` `RUL-08`, `RUL-16` and `RUL-23`; `crates/aethelgard-svd-hal/data/st-open-pin-data/SOURCE.md`.

> **What this is.**
> 1. **Predictions first,** in `spike/5103/PREDICTIONS.md`, before any measurement: which of `5101`'s S and A places will break for an F405, and which won't.
> 2. **The pin data:** fetch `mcu/STM32F405RGTx.xml` and its GPIO modes file from `STM32_open_pin_data` at the commit `SOURCE.md` pins, with their sha256. If the fetch is refused, list the files and stop that part; the architect gets them from the owner.
> 3. **The probe:** on a throwaway branch, add `Family::F4` with the F405 as its one part, and route an F405 specification (a copy of `examples/sentinel-01-minimal.json` with `mcu.part` changed, nothing else) through `validate`, `solve`, `generate` and `emit`. Record each gate's answer: accepted, refused by name, wrong without a refusal, or failed to compile. **A gate that answers "fine" with H7 facts for an F405 is the finding that matters most.** Keep the probe as `spike/5103/probe.patch`.
> 4. **The twin:** boot a minimal F405 firmware (an ArduPilot F405 target such as MatekF405, or a bare UART hello) on Renode's stock F4 platform through the engine's own run path, and record where the H7-only path refuses or misbehaves. Tviburi's guards are H7-only, so record their absence plainly; don't build any.
> 5. **The table:** every place that broke or lied, classed as data (D), adapter (A) or rewrite (R) as `5100` does, with `file:line`, against `5101`'s baseline, and the order a real F4 arm would take.
> 6. **Stop** with the table and a proposal for the first F4 work order.
>
> It is NOT: any merged crate code; a change to a committed board, verdict or `ci/` file; an F405 board design; any Tviburi model.

## Acceptance

`spike/5103/` holds the predictions (each scored), the probe patch, every gate's recorded answer with its command, the twin run's log and its witness, the table, and `docs/work-orders/AET-WO-5103.FEEDBACK.md`. The hash list holds: no committed file outside `spike/5103/` and the FEEDBACK moves.

## Flag-and-stop

- A gate that accepts the F405 and answers with an H7 fact. Record it and go on; it's the point of the spike.
- Anything that needs a crate change merged to measure.
- The spike passing about 5 hours of wall time or 2 hours of the Aethelgard suite lock. Stop with what you have.
