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

## Amendment 1 (2026-12-28): R3 ruled by the owner. Ship ST's Apache-2.0 copy of the SVD

**The owner's words** (Scotty, 2026-12-28): "Go ahead and look up ST's terms to make sure it's okay to ship with. If it's okay to ship with, I say let's go ahead and add the F405 file because it helps Ethelgard and everything that we're doing. However, if it goes against what their policies are, I have no issue with requiring whoever is using it to need to have that documentation pulled for themselves".

**What the architect found:**
- **The file pinned above has no licence.** It is Antmicro's mirror, `STM32F40x.svd` v1.5 (sha256 `d71b3e11…`), which carries no licence or copyright text. ST's older standalone SVD downloads also shipped without a licence (ST community thread "License for System View Description (SVD) files", 2019).
- **ST's current copy is licensed.** ST's own device family pack, `Keil.STM32F4xx_DFP` **3.1.1** (2025-08-18; `https://keilpack.azureedge.net/pack/Keil.STM32F4xx_DFP.3.1.1.pack`, sha256 `345231106fe697df24bbe9133aeeec1b0383d7891c4adf4f47bbb8b478e9f2f0`, 2,085,496 bytes), carries `CMSIS/SVD/STM32F405.svd`:
  - version 1.7, 2,017,033 bytes, sha256 `6e23cd354ca99a617a4e743566c93b130b42326474dc520aec939decf0a97716`;
  - its header says "Copyright (c) 2024 STMicroelectronics." and "SPDX-License-Identifier: Apache-2.0";
  - the pack's `LICENSES` says "CMSIS add-ons are licensed under the Apache-2.0 license".
- **Apache-2.0 allows redistribution** if the licence text and the file's notice go with it.

**Ruled: the image ships ST's `STM32F405.svd` v1.7 under Apache-2.0, not the unlicensed v1.5 mirror.** This replaces item 2's file. Everything else in this WO stands.
1. **Step 0, before any image change:** the stock `stm32f4.repl` applies `STM32F40x.svd` (`:394`).
   - Diff ST's v1.7 against the v1.5 mirror for every register's reset value and address that the F405 hello's run touches (`spike/5106`'s trace).
   - Run the hello with v1.7 in place of v1.5, with Renode run directly as in 5106.
   - Post the reset-value diff and the hello's output.
2. **The image:**
   - fetch the pack at build, check its sha256, extract `CMSIS/SVD/STM32F405.svd`, and check that sha256 too;
   - place it where the stock repl's `ApplySVD` reads, or point a wrapper `ApplySVD` at it (your call, stated);
   - ship `LICENSE-Apache-2.0` beside it, with the file's own header unchanged;
   - a wrong hash on either fails the build by name.
3. **`TOOLS-SOURCES.md`** gets a row: the pack URL and sha256, the file and its sha256, "Apache-2.0, Copyright (c) 2024 STMicroelectronics", and where the licence text sits in the image.
4. **The mirror (`dl.antmicro.com`) is no longer fetched** for this file.

**Flag and stop (added):**
- If step 0's hello output differs between v1.5 and v1.7, stop. The same applies if a reset value the run reads differs, or if v1.7 doesn't load under the stock repl (unknown peripherals, an `[ERROR]` line). Post the diff; don't choose between the files yourself.
- If a later pack version removes the Apache-2.0 header, the pin stays at 3.1.1. Report it; don't follow it.
