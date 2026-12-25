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

Each finding: finding · where · type · recommendation · decision.

**F1. The sitting's pin preconditions** (step 0 item 1; a precondition, not a stop, by the 10:10Z amendment). `spike/3311/STEP0.md` §1 · precondition · the owner's approval for the sitting names the flashing and these three · **the sitting's, not mine.**
- **PA7** (SPI1 MOSI, push-pull, `AFCNTR` = 1) meets the PHY U15's `RMII_CRS_DV` through SB31, ON by default. Options:
  - (a) open SB31 before the sitting (owner's hands; clean);
  - (b) run as `3302` and `3310` did with SB31 closed: MOSI drives a 1 for about 312 ns per boot against the PHY's low output [inferred], with no fault reported on either sitting (no current measured);
  - (c) leave the package ELF out of this sitting (its 225 rows), and run the rest.
- **PA9** (USART1 TX, push-pull, idles high) is on `USB_FS_VBUS` through SB23. Precondition: no cable in CN13 while the kit runs. U18 stays off, because the ELF leaves PD10 at reset.
- **PB10/PB11** (I2C2, open-drain) are clear by default. Precondition: no USART-bootloader flying wires from PD8/PD9 (UM2407 §7.6.5).

**F2. (C) is an ordering, not passes.** `bench/aet/run.sh` · design · **ruled 11:10Z; rebuilt to it.**
- As first built, `run.sh` made one pass per rank and flashed each ELF in every pass with rows on it: 9 flashes instead of 6.
- The ruling, verbatim: "**F2: one flash per ELF,** each reading its rows in rank order (R1 first), with the ELFs ordered by their highest-ranked row. It's 6 flashes, not 9, and a sitting cut short still yields R1 rows first. `run.sh` prints the rank beside each row, so the order is checkable. FEEDBACK records that this reads (C) as ordering, not passes."
- So the results file is one table in read order, with a `Rank` column after `Note`, and the header counts the rows per rank. "Groups by rank" is met within each ELF; the table is not split per rank.
- The self-test checks the flash order (6, each ELF once), each ELF's rank sequence, and each line's rank against `rank.tsv`. Mutant `R01` reverses the order.

**F3. Two items in one commit.** `895c5fbd` · process · (C)'s passes and (A3)'s MANIFEST check share `group()`'s lines, so I did not split them · none.

**F4. Two old self-test checks change with (C).** `bench/aet/selftest.sh` · test change, listed as the WO asks · none.
- The flash-order check now expects the ruled order (F2): six ELFs, each once.
- `ref_bor` is narrowed to `REF-`: `PKG-L-166` is a second `FLASH.OPTSR_CUR` row, and without the narrowing the check reads two rows as one.
- No other old check is edited. The new cases are listed in `9cd77555`.

**F5. `manifest.sh`'s hex check was removed.** `bench/aet/manifest.sh` · reduction · none.
- `run.sh` compares what it reads with the ELF's own sha256, which refuses any other text. So a mutant dropping the check would be equivalent.
- The count check stays (exactly one entry), and the `pkgdup` case kills its mutant `M01`.

**F6. The ruled BOR_LEV `record` row keeps the ledger's cells.** `spike/3311/collect.sh` `ledger_set` · design · none.
- A ledger row of `FLASH.OPTSR_CUR (BOR_LEV)` predicting `00` (sentinel-02-bench's) is cut `record`, noted "bor-programmed Nucleo (ruled 10:00Z)", with the ledger's own mask and expected.
- `kit_binding` binds it like any other row, and `run.sh` never judges a `record` row.

**F7. No per-row BI-r gate.** `bench/aet/run.sh` (header step 3) · design · none.
- The 10:00Z condition is met by the reset that already follows every flash: a failed reset sets the group's note, so every row of that ELF is `unclear`.
- The `bir-reset` case forces the boot word to the magic, so only the reset decides. Its mutant `R05` (the failure ignored) is the ruled "drops the reset gate" mutant.
- The class is marked in each B2 row's note (`BI:` or `BI-r:`). No column was added, so 3310's 226 rows stay byte for byte.
