# AET-WO-5104: spike the RP2350, the second vendor: what Aethelgard's seam and a twin need, measured

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** live `main`, named in the kickoff.
**Branch:** `wo/aet-5104-rp2350-spike`. The PR carries records only.
**Author:** Claude (architect) · **Builder:** strong tier, with a targeted adversarial pass.
**Phase:** P5, ordered by Scotty 2026-12-26. The RP2350 is `RUL-08`'s planned second target: a different vendor, so it is the test that Aethelgard, Tviburi and Farfield are not one vendor's tools. In Scotty's words, "the one that proves that aethelgard and tviburi and Farfield all work together regardless of the chip". ArduPilot is one use case, not a requirement: the RP2350 having no ArduPilot port is no obstacle. It runs beside `AET-WO-5103` (the F405).
**Cadence:** a measurement that stops. No crate code merges. Throwaway probes are kept under `spike/5104/`.

**Why.** Every pin model, clock tree and register fact Aethelgard holds is ST's. The RP2350 differs at the root: each GPIO picks a function from a fixed per-pin function table (`FUNCSEL`), not alternate-function numbers, and it has PIO state machines, a different clock tree, and a Cortex-M33 (with a Hazard3 RISC-V option). Renode ships no RP2350 platform. This spike measures what the seam and the twin need before any build is ordered.

**Inputs.** The owner supplies the documents. The architect relays each by sha256 to `~/.cache/aet-bus/relay/`, and they are held, not fetched:
- the RP2350 datasheet;
- *Hardware design with RP2350*;
- `RP2350.svd`, from the pico-sdk;
- the Pico 2 datasheet and schematic.

Start on the code side before they arrive, and list any other document you need on the bus.

**Grounds.** `AET-WO-5100` and `5101` (the S and A places, the baseline); `5102` (M1, `family::of`, `RUL-23`); `AET-WO-1219` (the IR's 93 % neutral keys; "not held" in all 227 RP2350 cells); `architecture.md` `RUL-08` and `RUL-23`; Tviburi's `docs/reviews/2026-11-23-chip-families-research.md` and its roadmap's Phase 5.

> **What this is.**
> 1. **Predictions first,** in `spike/5104/PREDICTIONS.md`.
> 2. **The pin model:** can the IR's pin solve express a per-pin function table with no AF number? Walk the solver, the specification keys `1219` classed as neutral, and `RUL-23`'s places. Record each key and solver step as fits, needs an adapter, or needs a rewrite, with `file:line`. From the datasheet's GPIO function table, write the RP2350's pin data as a held table in the shape the solver would read. It's a spike file, not crate data.
> 3. **The probe:** on a throwaway branch, add a `Family::Rp2350` arm and route a minimal RP2350 specification (one MCU, one UART, one I²C sensor, power) through `validate` and `solve`. Record each gate's answer. **A gate that answers with an ST fact is the finding that matters most.**
> 4. **The twin, measured, not built:**
>    - does Renode's Cortex-M33 core boot a pico-sdk `hello_uart` built for the RP2350's Arm cores, with a minimal hand-written platform (memory map, SIO, one UART, the timer, resets, clocks)?
>    - What does the bootrom need, and which peripherals block boot?
>    - Record the platform description's size and what it needed.
>    - This is Tviburi Phase 5's input. Write no Tviburi model and no guard.
> 5. **Farfield:** note whether the RP2350's 2.4 GHz board use (for example the Pico 2 W's radio module) changes anything at Farfield's seam. A paragraph, no work.
> 6. **The table and stop:** every place classed D, A or R against `5101`'s baseline, the twin's measured needs, and a proposed order of first work orders across Aethelgard and Tviburi.
>
> It is NOT: merged crate code; a committed board, verdict or `ci/` change; an RP2350 board design; a Tviburi model or guard; a Renode upstream change.

## Acceptance

`spike/5104/` holds the predictions (each scored), the held pin table with its source pages and the document's sha256, the probe's recorded answers, the Renode boot attempt's log, the table, and `docs/work-orders/AET-WO-5104.FEEDBACK.md`. The hash list holds.

## Flag-and-stop

- A document needed and not held: post its name, then go on with what doesn't need it.
- Anything that needs merged crate code to measure.
- The spike passing about 5 hours of wall time, or Renode failing to boot after about 90 minutes of platform work. Stop with what you have.
