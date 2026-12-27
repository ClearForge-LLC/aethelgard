# AET-WO-5106: the stock F4 twin loads offline, and an F405 firmware boots on it

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** live `main` (from `b814bff5`).
**Branch:** `wo/aet-5106-f4-twin`.
**Author:** Claude (architect) · **Builder:** strong tier, with an adversarial pass and a reduction pass.
**Phase:** P5, a spike (records under `spike/5106/`) that the F4 arm will stand on. It does not add F4 to any gate: `AET-WO-5105` keeps every gate refusing a part it can't model.
**Cadence:** a short step 0, then one stage and one PR.

**Why.** `AET-WO-5103` T1: `simulate` can't load the stock F4 platform, because Renode fetches `STM32F40x.svd.gz` from dl.antmicro.com at load, and the sandbox has no network. Until the twin loads offline, no F4 claim can be simulated.

> **What this is.**
> 1. **Step 0:** find how the pinned Renode resolves a platform's SVD (`.repl` `svd:` path, the cache directory, or an environment setting), and whether a local file is honoured. Predict, then measure.
> 2. **The SVD is pinned like every other twin input.** Fetch it once from its published URL into user space, record the URL and sha256 in `spike/5106/INPUTS.md`, and load it from a local path. Never fetch at run time. If the image must carry it, the change goes through the tools-image route (`RUL-15`) as a named follow-up; don't edit the image here.
> 3. **Boot:** build a minimal F405 firmware (`5103`'s `hello.rs`, or the stock F4 UART example) and run it on the stock `stm32f4.repl`, in the sandbox, with no network. Record the UART output and Renode's version.
> 4. **The 5103 twin run** (`fcff62d0`, local) is folded into this PR's records.
>
> It is NOT: an F4 arm in any gate, a new chip fact in a crate (`RUL-23`), or an image rebuild.

## Acceptance

The stock F4 platform loads with no network, the F405 firmware prints over UART, and each input is recorded by sha256. The route classifies the PR as records, and CI is green. FEEDBACK has the predictions scored.

## Flag-and-stop

- The pinned Renode can't take a local SVD without an image change.
- A crate change looks needed.
