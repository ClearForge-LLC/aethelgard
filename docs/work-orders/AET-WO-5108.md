# AET-WO-5108: the tools image carries the pinned STM32F40x SVD, so the engine loads the stock F4 twin offline

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** live `main`.
**Branch:** `wo/aet-5108-f4-svd-image`.
**Author:** Claude (architect) · **Builder:** strong tier, with an adversarial pass and a reduction pass.
**Phase:** P5. It is the step after `AET-WO-5106`. It adds no F4 arm to any gate: `AET-WO-5105` still refuses an unmodelled part.
**Cadence:** a short step 0, then one stage and one PR. It touches `container/` and `ci/`, so the push needs `workflows` only if `.github/` changes.

**Why.** `5106` (#559) printed the F405 hello offline with Renode run directly. But the engine's `simulate --platform` refuses a user-space SVD, because Renode's Landlock read set is only its own tree (`main.rs:2626`). It passes only with the SVD inside that tree.

**Ruled 2026-12-27T04:25Z: (b), the SVD goes in the image.** (a), no SVD, is refused: unmodelled untagged reads would return 0, not the reset values (`SVDParser.cs:96`), and that is a silent wrong answer.

> **What this is.**
> 1. **Step 0:** read how the image pins and checks its inputs today (`container/Dockerfile`, and the tarballs hash-checked at build). Predict the image change and the CI time it costs.
> 2. **Pin the file:** `STM32F40x.svd` (sha256 `d71b3e11…`, 74,195 bytes; the URL is in `spike/5106/INPUTS.md`), fetched at image build, checked by sha256, and placed inside Renode's tree at the path the stock `stm32f4.repl` expects. The build fails on a hash mismatch.
> 3. **The engine:** `simulate --platform <stock F4 wrapper>` loads with no network and no `[ERROR]` line. The F405 hello prints, run through the engine in the image.
> 4. **Recorded:** the image's new input row, and the image digest before and after.
>
> It is NOT: an F4 arm in any gate, a Landlock change to the engine, or another family's SVD.

## Acceptance

- `simulate` loads the stock F4 platform offline in the published image.
- The hello prints.
- A wrong-hash SVD fails the image build by name.
- CI is green, and FEEDBACK has the predictions scored.

## Flag-and-stop

- The image publish route can't take a new pinned file without a `RUL-15` amendment.
- The engine needs a code change to find the SVD.
