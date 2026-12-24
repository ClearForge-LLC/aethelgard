# AET-WO-5100 results: the count against the predictions

**Branch:** `wo/aet-5100-family-audit`, from `main` `6a74c0de` (the code is that of `2e92efa3`).
**Rows:** `places.tsv`, assembled by `assemble.sh` and `count.awk`, using bash and awk only. Every count below is over the rows whose `count` is `yes`: leaf places only. A container whose items are themselves rows (12 rows), a duplicate (7) and a `static` declared inside a function (4) are kept in the file but not counted.
**Rules:** `CLASSES.md` with amendments 1–12. Amendments 9–12 came after the lenses had run (§5). The rows each one moved were re-decided in `decisions.tsv`, where a later row overrides an earlier one.

## 1. The answer

**The coupling outside the IR is real, and it is concentrated.** Of 892 places, **444 (50 %) are coupled to the H7**: 226 S and 218 A. They span about **27,800 lines** of item bodies in 13 crates or trees. Most are in `svd-hal` (130 places, about 8,700 lines), the IR's solver functions (96, about 4,900) and `twin` (105, about 3,300).

**The fix:**
- **Seams:** the coupled places fall into eight seam tags. `BOUNDARY.md` merges them into five modules.
- **BUG:** there is no BUG. Every path refuses a part other than `STM32H753ZITx` before any H7 fact is applied (§4).
- **`INV-08`:** a second family moves the H7's verdicts in one way only: the pinned Tviburi release enters every guarded header (§6). Every other risk is an emitted text that a byte-identical extraction keeps.

## 2. Counts by area and class

The areas are the ones in `PREDICTIONS.md`. A recall find takes its area from its path.

| Area | Places | S | A | N | V | D |
|---|---|---|---|---|---|---|
| A1 IR solver and clock (functions) | 162 | 42 | 54 | 39 | 27 | 0 |
| A2 `svd-hal` pin table and register facts | 29 | 4 | 6 | 2 | 0 | 17 |
| A3 firmware generator (`svd-hal/src/board*`) | 178 | 67 | 54 | 33 | 14 | 10 |
| A4 `emit` (eda, kicad-lib) | 28 | 0 | 2 | 13 | 9 | 4 |
| A5 twin platform and `.repl` | 179 | 58 | 43 | 34 | 18 | 26 |
| A6 Tviburi binding | 9 | 2 | 2 | 3 | 0 | 2 |
| A7 DShot and timer models | 3 | 2 | 1 | 0 | 0 | 0 |
| A8 foreign judge and ecosystems | 152 | 28 | 36 | 42 | 31 | 15 |
| A9 held data and the image | 3 | 0 | 2 | 0 | 0 | 1 |
| A10 CI | 5 | 0 | 1 | 1 | 3 | 0 |
| A11 the rest (cli, chaos, evolve, bridge) | 144 | 23 | 17 | 59 | 40 | 5 |
| **Total** | **892** | **226 (25 %)** | **218 (24 %)** | **226 (25 %)** | **142 (16 %)** | **80 (9 %)** |

**A2 and A3.** The scan filed all of `svd-hal/src/board*` (the generator, its proofs and its ledger) under A3. That is why A2 is small.

**Seams of the 444 coupled places** (`CLASSES.md` §8):

| Seam | Places | S | A | Item lines |
|---|---|---|---|---|
| clock | 106 | 68 | 38 | 2,851 |
| periph (register facts and peripheral encodings) | 74 | 45 | 29 | 2,004 |
| twin | 74 | 28 | 46 | 8,424 |
| pinmux | 65 | 42 | 23 | 1,341 |
| supply | 38 | 28 | 10 | 1,924 |
| fwgen | 35 | 4 | 31 | 8,137 |
| part | 33 | 6 | 27 | 2,055 |
| eco (ArduPilot, ChibiOS) | 19 | 5 | 14 | 1,099 |

**Lines.** `lines` is the item's span: the lines a sibling would sit beside, not the lines it would take. It is an upper bound on what an extraction touches. The two big figures (twin 8,424 and fwgen 8,137) are a few large emitters: `board.rs`'s `emit_schedule`, the HAL emitter, the platform emitter, and the two C# Renode models (1,799 lines).

## 3. The predictions

| | Predicted | Measured | Held? |
|---|---|---|---|
| **P1** total | 460 (300–700) | 892 | **No.** About twice as many. There were more small consts and accessors than guessed, and 55 recall finds |
| **P2** split | S 143, A 146, N 87, V 60, D 24 | S 226, A 218, N 226, V 142, D 80 | **No** on every count; on shares, S and A are lower and N, V and D higher |
| **P3** A+S | about 63 % | 49.8 % | **No.** Half, not two thirds. N (an ST name over a neutral meaning) is as common as S |
| **P4** emit least coupled | A4 | A4: 2 of 28 coupled (7 %) | **Yes** |
| **P5** RP2350 column | `not held` everywhere | `not held` in 425 of 444 coupled cells. The 19 eco cells read `none` from the held ArduPilot tree (amendment 4) | **Partly.** No RP2350 document is held. The ecosystem answer came from the pinned tree, not a datasheet |
| **P5** second family | answerable in under 25 % of S and A cells, all twin or hwdef | 84 of 444 (19 %): 65 twin and 19 eco cells | **Yes** |
| **P6** A places `inv08` no | over 85 % | 203 of 218 (93 %) | **Yes** |
| **P7** seams | five at most | eight tags, merged into five modules in `BOUNDARY.md` | **No** at tag grain; yes at module grain. The tags came first, and the merge is a proposal |
| **P8** BUGs | two at most | 0 | **Yes** |
| **P9** tests to source by ST-token lines | about 5:1 | 4,240 : 3,278 (1.3 : 1) by `places.sh tests` and `rust` | **No.** The sizing grep that gave 5:1 was not word-bounded |
| **P10** free adoption | `4500` takes the `mcu` dispatch; `4420` and `4424` none | `4500` yes; `4424` none; **`4420` takes one**: the twin's identity (`BOUNDARY.md` §3) | **Partly** |

## 4. BUG: none, traced

Three readers traced this independently: the builder, lens 2a and lens 2c. All three end at the same gates.
- **Gates.** Every path from a specification reaches H7 facts through one of these gates:
  - `aethelgard_svd_hal::pin_table`, which refuses any part but `STM32H753ZITx` (`svd-hal/src/lib.rs:67`, `UnknownPart`). It is called at `cli/src/main.rs:1743`, `:1828`, `:3889` (`mcu_pin_table`, which `validate` runs at `:3861`), `:3970`, `:4068` and `:4345`, and at `eda/src/schematic.rs:1682`.
  - The solver's `PartMismatch` (lens 2a and 2c, `solve_inner`).
  - `validate`, which runs `mcu_pin_table` before `readiness::conditions` (lens 2c). That is what makes P127's hard-coded `PA11`/`PA12` safe.
- **The two `--topology` subcommands** refuse too: `generate hwdef` through `mcu_row` (`hwdef/src/lib.rs:480`, against `power-parts.json`'s one MCU row), and `pinout` through pincheck (`pincheck/src/lib.rs:488`, `UnsupportedPart`).
- **The twin** refuses by its package match (`twin/src/guard.rs:245-251`, C5).

So an H7 assumption today is a **refusal**, never a wrong answer (`INV-06`). FEEDBACK F4 records one consequence: `RUL-08`'s "the H743 treated as the same target" is refused too.

## 5. How sure the count is

- **Recall: the count is a lower bound.** The token scan missed ST-specific items. Lens 1's workers found 25 among 226 unflagged items they read (11 %). A second reader of the small crates found 77 among 463 (17 %), of which **55** are new leaf places once containers and duplicates are removed (12 %). The large files (`board.rs`, `renode.rs`, `solve.rs`) were not read item by item for recall. Expect **about 10–15 % more** coupled places than counted.
- **S against A is soft.** The two blind lenses disagreed on 169 of the 481 rows both saw (35 %), mostly S against A, in both directions (S→A 44, A→S 61). Coupled against uncoupled is firmer: 58 of the 169 (12 % of 481) were N/V against S/A. Read the S:A split with that error bar. The decisions are in `decisions.tsv`, each with its reason.
- **Rules made late.** Amendments 9–12 settle cases the lenses raised and postdate them. A sweep for each after assembly re-decided 25 rows. Amendment 12 reversed the builder's own "header readers are A" precedent, which both lenses had contradicted on the twin side, and touched 16 rows.
- **Samples:**
  - **N and V** (seeded, 60 rows): no class changed.
  - **Agreements** (seeded, 31 agreements and 8 lens-2-only rows): 3 changed (P736, X-A2-2, X-A2-3), all by a rule made after the lenses.
- **Method, as it was.** Disagreements were settled from each signature and both lenses' evidence lines, which cite body lines. A full body read happened for the rows BOUNDARY cites, the samples, the BUG trace and the `INV-08` hash rows (amendment 12b).
- **Twin cells.** `second` cells in the twin seam are routed by keyword from the place's own text to a row of HELD.md's twin-facts table. A place naming three or more peripherals points to the whole table (12). One whose text names none says so (9).

## 6. `INV-08`

**Counts:** `no` 874, `risk` 18, `yes` 0.

**The two lenses read "risk" differently.** Lens 1 meant "its text reaches a committed output" (88 rows); lens 2 meant "a sibling cannot be added without rewriting shared bytes" (15 of the same rows). The builder ruled lens 2's reading (amendment 12c): `INV-08` is about **adding** a family.

**The 18 rows fall into three groups:**
- **A pinned identity: 2 rows, a real move.** `X-A6-1` (`container/TVIBURI` and `check-tviburi.sh`) and `X-A9-1` (the image's ten `stm32h7-*-restate.repl` fetches). A guarded campaign header hashes the Tviburi release and ledger (`cli/src/campaign.rs:1658-1664`). If a family needs a new Tviburi release, every guarded H7 header moves, whatever the H7 path does (FEEDBACK F5).
  - `X-A5-5` and `X-A5-6`, the two C# models, were ruled `no`. A family adds its own model files, and the H7 platform names only the models it loads (`twin/src/model.rs:57-61`).
- **Shared emitters: 13 rows.** P546, P568, P581, P621 (fwgen), P698, P701, L2R-43 (twin), L2R-02, L2R-04 (eco), P096, P189, P376, P393 (part, pinmux).
  - **The risk:** splitting a vendor out of a shared emitter must leave the H7's emitted bytes identical. The committed outputs (`boards/*`, `.repl`, hwdef, ledgers) are the test.
  - **P393 and P376:** the order in which candidates feed the solve must not change.
- **Finding text: 3 rows.** P033, L2R-44, L2R-75. These are archived trace fields or finding strings that name ST registers. Adding a sibling leaves them alone; renaming them for neutrality would not.

## 7. The 1219 tally (outside this count)

These are counted here, not classed (PRIOR §5, FEEDBACK F3):
- **R-A1-1 and R-A1-2:** two IR consts lens 1 found (`CLASSES` amendment 8). They belong to `1219`'s scope.
- **`data/ardupilot-h7-clock.tsv`** (`AET-WO-4412`, 2026-11-27): an IR table that neither audit classes.
- **The IR's growth since `1219` read it:** +18,635/−994 lines in 66 files.

## 8. The lean

**Extract five modules, in the order `BOUNDARY.md` gives. Before the first one, adopt a rule for new work.** Extract none speculatively: each one lands when a work order touches its seam anyway (P5 is trigger-started, `R` in PRIOR).
- **The order:** the part dispatch first, in `4500`; the twin's identity second, in `4420`.
- **The rule for new work:** a new ST fact goes behind the seam it belongs to, never into a neutral module.

The count says **why not to wait for a second family to start**. A quarter of the coupled code is S, meaning ST-only: it has no sibling, only a replacement. 55 coupled places were invisible to a token scan. A rule that stops the count growing is cheaper than a second audit.
