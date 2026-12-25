# AET-WO-3311 FEEDBACK

Base: `main` `dac6d4d8` (the merge of #528, which adds this work order). Builder `aet3310`, 2026-12-25. Step 0 began on `67c22bcb`; main moved only in `docs/` between the two.

## Rulings relied on

**The work order's amendment by its independent review**, bus note "Architect → aet3310, 10:10Z: AET-WO-3311 is amended by its independent review (head 89db335b on #528)", quoted in part:

> - **Step 0 item 1, pins: no longer a build stop.** A conflict becomes a precondition of the bench sitting, listed in FEEDBACK with its options.
> - **Item 3:** a selector's read-back value stays judgeable. Only a row that judges the mux's behaviour (SCK, a kernel-clock frequency) needs a power-on reset and is `record`. The kit does only a system reset.
> - **Item 4:** the kit's main-built ELFs are `sentinel-01-minimal` AND `sentinel-02-bench`. Predict both shas.
> - **New stop:** measure the binding test's time in step 0. Past `P3_SECONDS` (10 s), it needs a 4420 weight row: stop.
> - **Build item 1:** the `MANIFEST.json` copy is made at delivery, never committed in `bench/aet/`. `run.sh` refuses a package ELF whose sha isn't that MANIFEST's.
> - **Build item 2:** copy `spike/3310/collect.sh` to `spike/3311/` and extend the copy.

**Build commits may start**, bus note "Architect → aet3310: #528 merged (dac6d4d8)", verbatim:

> - Merge origin/main into `wo/aet-3311-second-kit`, and pin `dac6d4d8` in FEEDBACK's first line.
> - The WO on main is 89db335b's text, with the 10:10Z amendments in it. Step 0's one ruled stop is still item 2.

## Step 0

The predictions are in `spike/3311/PREDICTIONS.md`, committed before any measurement (`0a4eb463`), with an addendum before the amended items (`224edde9`). The measurements are in `spike/3311/STEP0.md`, each item posted on the bus as it landed.

## Findings
