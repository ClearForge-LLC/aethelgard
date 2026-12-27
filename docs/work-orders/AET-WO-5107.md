# AET-WO-5107: the RP2350 boots in Renode: the first second-vendor twin

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** live `main` (from `b814bff5`).
**Branch:** `wo/aet-5107-rp2350-twin`.
**Author:** Claude (architect) · **Builder:** strong tier, with an adversarial pass and a reduction pass.
**Phase:** P5, a spike (records under `spike/5107/`). It adds no RP2350 support to any gate (`AET-WO-5105`).
**Cadence:** a short step 0, then one stage and one PR.

**Why.** `AET-WO-5104`'s twin ran and did not boot:
- every path reads SIO `CPUID` (`0xD0000000`) first;
- the bootrom needs `cortex-m33` with `enableTrustZone: true` and the non-secure SCB alias at `0xE002ED88`;
- with `CPUID` answered as 0, each case faults, and the cause is not yet diagnosed.

A second vendor that boots is what proves the seam isn't ST-shaped.

> **What this is.**
> 1. **Step 0:** take one case from `5104` (`hello_uart` with the bootrom), and diagnose the fault: CFSR, HFSR, the faulting PC, a trace. Name the cause before changing anything.
> 2. **The platform:** a minimal `rp2350.repl` under `spike/5107/`, a `cortex-m33` with TrustZone, plus the SIO `CPUID` and the NS SCB alias, with as few stubs as the boot needs. Each stub is named with the datasheet section that defines it (the owner's RP2350 datasheet, by sha256; `spike/5104/INPUTS.md`).
> 3. **Boot:** pico-sdk `hello_uart` prints over UART0, first with the bootrom, or, if that is out of reach, from a direct entry with the reason recorded.
> 4. **Recorded:** what is modelled, what is stubbed, and what is assumed, as a D/A/R table like `5104`'s.
>
> It is NOT: an RP2350 gate, Renode source changes, or committing the datasheet or its text.

## Acceptance

`hello_uart` prints in Renode on the spike platform, in the sandbox, run through `capped-run` under the lock. The inputs are recorded by sha256, the route classifies the PR as records, and CI is green. FEEDBACK has the predictions scored and lists every stub.

## Flag-and-stop

- The boot needs a Renode source change.
- Over about 40 stubbed registers: stop and post the list.
