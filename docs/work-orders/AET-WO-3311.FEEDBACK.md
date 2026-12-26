# AET-WO-3311 FEEDBACK

Base: `main` `dac6d4d8` (the merge of #528, which adds this work order). Builder `aet3310`, 2026-12-25. Step 0 began on `67c22bcb`; main moved only in `docs/` between the two.
- Before the PR, main `ea1cbb7e` (#529, #530) is merged in. Of what it changed, two files touch this kit. `MANIFEST.json`'s `verdict_sha256` moved, but its `files` entries, the package ELF's sha among them, did not. `container/IMAGE` moved, so the twin record was re-run in the new image (`spike/3311/twin/COMMAND`). `spike/3311/fence.sha256` is retaken at `ea1cbb7e`: one line, MANIFEST.json's, which is main's change.
- Then main `1b6ac846` (#531) is merged in. It touches no fenced file, no file of the kit and not `container/IMAGE`. Its RUL-23 ratchet passes (10 of 10). Run with `AET_RUL23_WRITE=1`, it leaves `rul23-baseline.tsv` unchanged, since this branch changes no `crates/*/src/`, so there is no baseline commit.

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

**Item 2's classes**, ruled 10:00Z, are recorded in `spike/3311/STEP0.md` §2, as that ruling asks.

**F2, F1 and the row count**, bus note 11:10Z, verbatim (F2's part is quoted under F2):

> - "**F1 (the sitting's pin options):** noted. It's the owner's, at a sitting he chooses. Keep it as the first item of the sitting preconditions."
> - "**The 517 rows (predicted 380–450):** a recorded miss, explained by the `MIN-` re-cut. Go on: self-test, mutants, delivery, the passes, prepush, PR."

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

### The twin run (self-test and mutants)

At `8811ef78`, in main's image `7db85923…` (after #530), under the lock (`spike/3311/twin/COMMAND`). The first run at `a93ec3f1`, in the old image `5072d92f…`, matched it in everything but a pid and the timestamps. The kit is byte-identical at the PR's head (`git diff 8811ef78 HEAD -- bench/ spike/3311/ fab/ models/ boards/ container/` is empty).
- **Self-test:** 76 ok, 0 FAIL. That is every case, the old ones included, plus the new ones: rank order, the refusals, the reset gate and its plant, boot-word clearing, the package ELF from MANIFEST.json, and P06's live stdin.
- **Kit mutants:** 17 of 17 killed. I read each kill's log: each fails the case that holds its own guard.
- **Binding-test mutants:** 12 of 12 killed (`spike/3311/rust-mutants.txt`), each log showing its plant failing.
- **The old 226 rows** read the same raw word and verdict as 3310's record, row by row.
- **The new rows on the twin:** PKG 203 agree, 14 disagree, 6 record, 2 unclear; MIN 148/4/0/1; S02 135/3/1/0. Each disagreement is a field its own source says the twin does not store (`spike/3311/TWIN-DISAGREES.md`).

### The adversarial pass

A fresh reviewer (Opus, read-only, its own stand-in `probe-rs`) read the diff at `6758e7e5`. I checked each finding I acted on against the source.

**F8. The boot-word gate could pass on the previous image's word.** `bench/aet/run.sh` group step 3 · defect · **fixed.**
- Every ELF writes `0x2100b007` at `0x20000000`. `.aethelgard_boot` is `NOLOAD` (`boards/sentinel-01-bench/firmware/link.x`), and a system reset keeps SRAM. `main.rs` parks without writing the word, for example when `reset_clock` fails (L176–180).
- So an image that parked would have been gated in on the last image's word. Word 1, every BI-r row, and any row whose expected value is its reset value would then have read `agree`.
- The fix: `run.sh` writes 0 to the boot word after each download and before the reset. A failed write leaves the ELF's rows `unclear`.
- Case `bootclr-fail`, plus a journal check in the full run (each download, then the write, then the reset). Mutants `R11` (no write) and `R12` (failure ignored).
- The twin cannot show the stale word itself, since each replay builds a fresh machine. Whether `probe-rs download`'s loader overwrites `0x20000000` on silicon is not known; the write makes it moot.

**F9. The `rank-r4` plant passed for the wrong reason.** `bench/aet/selftest.sh` · test defect · **fixed.**
- It ranked `PKG-W1`, already ranked, so "twice" refused it first, and mutant `R08` would have survived.
- It now plants an unranked row, and each refusal case greps its own message.

**F10. `kit_binding` left columns unbound.** The test · gap · **fixed.**
- `kind` and `pre` are now bound: the ledger rule for every ledger set, and for each `BENCH.md` row what step 0 item 2 gave it.
- The words' and supply rows' masks and expected values are held to the lines that state them: word 0's expected, word 1's "bits 3:2 = 11", `CSR1` "under `0x0000E000`" and its prediction, `D3CR`'s prediction.
- A judged row under a zero mask is refused.
- `rank.tsv` must rank exactly the `PKG-`, `MIN-` and `S02-` rows.
- Plants for each, and mutants `T08`–`T11`, all killed.

**F11. Duplicate row ids, and `rank.tsv`'s last line.** `run.sh` · defect · **fixed.**
- `run.sh` refuses an id twice in `rows.tsv`. Before, the last copy silently hid the first.
- It reads a last `rank.tsv` line that has no newline.
- Cases `rows-twice` and `rank-nonl`; mutants `R13` and `R14`.

**F12. `PKG-B2-39` (`I2C2.CR2`) is BI-r, not BI.** `spike/3311/collect.sh`; `STEP0.md` §2 · my error · **fixed.**
- `I2c2::init` writes only `CR1` and `TIMINGR`, and nothing transfers on I2C2. My grep counted the transfer function's `CR2` write.
- So B2 is 29 BI and 19 BI-r. The row is judged under the same gate, and its expected value is the reset value.

**F13. The `MIN-` and `S02-` ELFs are bound to main's build by record only.** `bench/aet/SHA256SUMS` · gap · backlog · **architect's.**
- Tier 1 cannot build firmware, so no test ties `sentinel-01-minimal-main.elf`'s sha (`ca265252`) or the `-txtfc` file (`39e38946`) to main's build.
- `STEP0.md` §4 records the build and its command.
- A later rebuild-and-compare belongs with the `bench-package` job (not this fence).

**Considered, not acted on:**
- The OT/TI cell "& mask": the raw word really is `0x000000c0` (the results file), so it is right as written.
- 3302's "153 agree" spans both results files, as written; both are cited.
- 3304 B7's "checked against §1" now says it was checked against `SHA256SUMS`, which holds §1's sha.

## Gates

Each gate with its measurement. Commands are in the files named.

- **Changed lines, counted (code and tests, `docs/process.md` §3 item 4): 1,219** (+1,186 −33, `git diff --numstat origin/main...HEAD` on `*.sh`, `*.py`, `*.rs` and `twin/probe-rs`). Under the 2,500 ceiling.
  - Predicted 600–900: **MISS.** Counting `collect.sh` by its diff from 3310's copy (123 lines, not the whole 248-line file), it is 1,094, still a miss. Per part, against the prediction:
    - `bench_board_tier1.rs`: 470 (predicted 250–350), **miss**: the adversarial pass's binding (F10) and its plants.
    - `collect.sh`: 123 by diff (80–150), hit.
    - `run.sh`: 83 (40–80), **miss** by 3: the boot-word clear and the refusals (F8, F11).
    - `selftest.sh` and `twin/probe-rs`: 102 (80–150), hit.
    - Mutants: 163 (60–100), **miss**: `mutants.py`, `mutants.sh` and `rust-mutants.py` are 17 and 12 mutants, not the 8 or so I sized.
    - Not predicted at all: 154, in `manifest.sh` 14, `rank.sh` 44, `fill-3304.py` 43, `deliver.sh` 25, `build-elfs.sh` 17, `twin-run.sh` 11.
- **Reported, not counted:**
  - Records (PREDICTIONS, STEP0, FEEDBACK, RANK.md, TWIN-DISAGREES.md): about 950 lines.
  - The 3302 and 3304 sheets: +54 −37.
  - `bench/aet/README.md`: +18 −14.
  - Data and evidence (`rows.tsv`, `rank.tsv`, the dumps, the twin record, the mutant tables): 3,565 lines.
- **The binding test:** 14 tests in about 1.5 s for the whole `bench_board_tier1` binary, and `kit_binding` well under 1 s, so under `P3_SECONDS` (10 s) and needing no ci row. `bench_board_tier1.rs` is one appended hunk (`@@ -714,0 +715,…`) with no deletion.
- **Mutants:**
  - Kit, on the twin: 17 of 17 killed (`spike/3311/twin/mutants.txt`).
  - Binding test: 12 of 12 killed (`spike/3311/rust-mutants.txt`).
  - Each kill was read in its log.
- **The self-test:** every case on the twin, the old ones included, 0 FAIL (`spike/3311/twin/selftest.log`).
- **The fence:**
  - The 53 files under `boards/`, `fab/`, `examples/` and `ci/expect/` are identical at main `ea1cbb7e`, at HEAD and in the worktree (`spike/3311/fence.sha256`, `sha256sum -c`).
  - `fab/sentinel-01-bench/ORDERED.sha256` checks 10 of 10.
  - No file outside the fence changed: `crates/*/src/`, `ci/`, `.github/`, `container/`, `scenarios/` and the steering docs are untouched against main.
- **The sheets:** the diff of the 3304 and 3302 sheets is the change itself (`git diff origin/main...HEAD -- docs/work-orders/AET-WO-330[24].bench.md`).
  - Result cells and the Results sections only. Every changed line keeps its prefix and its cell count.
  - 3302 has additions only.
  - No prediction cell moved.
- **Reduction pass (diff): −13 net** · 1 duplicate removed (README restating `run.sh`'s header) · 0 dead paths removed · 0 protected kept · 3 kept with reasons:
  - `collect.sh`'s REF block beside `ledger_set`: REF's output must stay byte for byte;
  - the six equal `BOOT` entries: one declaration per ELF;
  - the 124 `PKG-L` rows inside a B2 row: the binding needs them, and they cost no read.
- **Delivery:** `spike/3311/deliver.sh` to `/home/forge/aet-bench-kit/`, at the PR's head, checked by `sha256sum -c`, MANIFEST.json and `cmp`. Its output is posted on the bus with READY.

## After the merge (51f6c82e)

- **Main's later edits needed no re-cut.** Between the kit's commit `0484ff7b` and `51f6c82e`, #527 and #537 changed 21 fence files, +30 −30: specification-sha headers, the SPI1.IFCR `reason` text and two lines of the TXTFC comment in `board.rs`, all comment or record text. The package ELF's line in `MANIFEST.json` still reads `f309534a…fedb`, and so does the committed `sentinel-01-bench.elf`. `bench/aet/` and `spike/3311/` are unchanged across the same range (`git diff --stat` empty), so the delivered kit is main's kit. Main's push CI at `51f6c82e` itself, after #537, ran every test target, `bench_board_tier1` included: run 51872403164, 27 of 27 jobs green. The kit's `MANIFEST.json` is `0484ff7b`'s copy: it differs from main's only in the spec, topology, verdict and `FAB-NOTES.md` shas. `run.sh` reads only the ELF's sha from it (`manifest_sha`), and that line has not moved.
- **F13, rebuilt on main.** `git archive 51f6c82e` was built in IMAGE `8fa6db49…` (main's `container/IMAGE`) with `spike/3311/build-elfs.sh`, under the full-suite lock in `capped-run` (12G, swap 0, read back). Both ELFs came out byte for byte as the kit holds them: `sentinel-01-minimal` `ca265252…e7e5` and `sentinel-02-bench` `39e38946…2268`, from specs `f7f445a4…` and `b9df9644…`. So F13's gap is closed for this commit by measurement. A rebuild-and-compare in the `bench-package` job remains the backlog item that would keep it closed.
