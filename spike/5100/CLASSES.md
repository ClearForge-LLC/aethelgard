# AET-WO-5100: the class rule

Written and committed on 2026-12-24, before any place was read. `places.tsv` is classed by this rule and nothing else. Any later change to the rule is an amendment, with its reason, added at the end of this file.

This rule reuses `AET-WO-1219`'s rule (`spike/1219/RULES.md` §2, its tie-breaks a–g, and its amendments 1–4). It adds one class, (A), as the work order orders, and one unit, the place. Where this file is silent, `1219`'s rule governs.

## 1. What a place is

A **place** is one item of the tree whose meaning is specific to the STM32H7 or to ST. **It is never a line.** The kinds:

| Kind | Code | One place is |
|---|---|---|
| Function | `fn` | one `fn` (with its body), outside `#[cfg(test)]` and outside `tests/` |
| Item | `item` | one `const`, `static`, `struct`, `enum` or `type` outside test code |
| Template | `tpl` | one template file, or one emitted block (one `format!`/`writeln!` group that writes one construct) where a file holds several |
| Data file | `data` | one held file the engine reads (a table, a `.repl`, a vendored XML or SVD), classed by its schema |
| Script | `sh` | one shell script, Dockerfile stage, or `RUN` block |
| CI job | `job` | one workflow job, or one `ci/*.sh` subcommand |

- **Selection:** a place is listed when its body names ST or the H7. That means a part string, an ST register, field or instance, an ST numbering or document, a Renode or ArduPilot H7 file, or an H7 value. The candidates come from the token scan (`places.sh`, §5). A place the scan misses but a reader finds is added and marked `found-by-reading`.
- **Test code:** `#[cfg(test)]` modules, `tests/` and `fixtures/` are **tallied, not classed**. Their count is given per file. Tests follow the code they test, so they move when it moves.
- **Committed outputs** (`examples/`, `boards/`, `fab/`, `scenarios/`, `ci/expect/`): **tallied** by directory, never classed line by line. They are what `INV-08` protects, so they are the cost axis, not places.
- **Already classed by `1219`:** an IR key, refusal kind or held table is not re-classed. An IR **function** is a place (`1219` amendment 2 listed those functions and did not class them).

## 2. The classes, decided in order

As in `1219`, classes are judged **from ST's side alone**. No class may rest on a fact about the RP2350 or any other part. The second-family columns (§4) are separate.

**Rule 1: D, data, not code.** The place is a held data file, or a row or value inside one, and a second family would add a file or rows, not code or columns. A `data` place with an ST-only column is S (`1219` §3). A source `const` holding one ST figure in generic units is D (`1219` amendment 4).

**Rule 2: S, ST-only meaning.** The place's **job** cannot be stated without ST's documents. Examples: an ST register, bit or option byte, an ST numbering (AF, VOS, `OSPEEDR` grade, `BOR_LEV`), or an ST clock-tree mux position. Such a place's job has no counterpart in units or a published standard. A second family brings its own S places beside it. It does not reuse this one.

**Rule 3: A, an adapter (new).** The place's **job** can be stated in units, a published standard, or a generic engine step, but its **body** is one vendor's. A second family needs a **sibling** with the same job, not a rewrite of the caller. Test sentences, one for each side:
- **Job:** "emit the simulator platform description for the solved board", "list a part's pins and their alternate functions", "pick a pin's output drive for a signal's edge rate", "write the firmware ecosystem's board definition".
- **Body:** includes `stm32h753.repl`, reads `STM32H753ZITx.xml`, or writes `MCU STM32H7xx`.

A place is A only when **both** hold. If its body is neutral, it is N or V. If its job is ST's, it is S.

**Rule 4: N, neutral meaning, ST name.** Both the job and the body are neutral, and only names are ST's vocabulary: an identifier, a log or error string, an `hse` field, or a `P<port><n>` name only matched against a table (`1219` tie-break b). A rename alone would make it V.

**Rule 5: V, vendor-neutral.** The scan picked it up, but nothing in it is ST's. Examples: a false match, Arm architecture (`1219` tie-break e), a published standard, or another part vendor (tie-break d).

**Tie-breaks.** These are `1219`'s a–g, plus three more:
- **h. Unsure.** Take the more coupled class, in the order S, A, N, V, and flag it `?` with the doubt in one line.
- **i. A function that mixes jobs.** It is classed by its most coupled part. The `what` cell names the coupled lines.
- **j. A dispatcher.** A place that only *selects* a vendor's path (`match part { "STM32H753ZITx" => … }`) is A. It is the seam itself, already written.

## 3. The defect flag

A place where the H7 assumption is **a correctness bug today**, not only a portability cost, is flagged `BUG` with the evidence. Examples: an H753 fact applied to a specification that declares another part and is not refused, or an H743 the engine treats differently from what `RUL-08` rules. A `BUG` is a stop condition of the work order (§ "Flag-and-stop"). It is named on the bus at once.

## 4. The answer columns (S and A places only)

| Column | What a cell holds | Source allowed |
|---|---|---|
| `rp2350` | an equivalent, with its document and page; or `none`, with its document and page; or `not held` | the RP2350 datasheet only (not held: PRIOR G1) |
| `second` | the same three forms, prefixed `nrf52840:` or `f405:` | twin cells: Renode's `nrf52840.repl` and `stm32f4.repl` from the pinned tools image, cited with their sha256. hwdef and ChibiOS cells: the pinned ArduPilot tree. **Never** a KiCad symbol, another chip's port read as this chip's, ArduPilot's tables read as ST's pin data, or memory (PRIOR G3) |

The nRF52840 comes first, as a different vendor (PRIOR R5). The F405 is written only where a held file answers it, as a same-vendor control.

## 5. Costs

For each place:
- **`lines`:** the place's own line span. That is the most a sibling or a move touches at that site, not counting callers.
- **`crate`:** the crate, or `ci`, `container`, `models`, `bridge`.
- **`inv08`:** would a sibling introduced beside this place move any committed verdict or output?
  - `no`: the H7 path stays byte for byte.
  - `risk`: the extraction reorders, renames or re-derives something the committed outputs carry, such as an emitted string, a hash input, or a sort order.
  - `yes`: the outputs must move.
  - Stated as a reading of the code, never measured: no solver or emit is run (the WO's method).

**The scan** (`places.sh`, bash, `rg` and `awk` only, per `RUL-12`):
- It lists candidate items: each non-test `fn`, `const`, `static`, `struct` and `enum` whose span holds an ST token, with the item's first line.
- It also lists the non-Rust files (templates, data, scripts, CI) that hold one.
- **The token set:** a part string (`STM32`, `H7`, `H753`, `H743`), an ST document (`RM0433`, `DS12117`, `AN`, `ES0392`), an ST register or field (`RCC`, `MODER`, `OSPEEDR`, `PUPDR`, `AFR`, `BSRR`, `IDR`, `ODR`, `DMAMUX`, `EXTI`, `PWR`, `SYSCFG`, `BOR_LEV`, `VOS`, `TIMINGR`, `BRR`), an ST numbering (`AF<n>`, `P[A-K]<n>`), an ST clock name (`HSE`, `HSI`, `CSI`, `LSE`, `PLL`), a Renode or ArduPilot H7 artifact (`.repl`, `nucleo`, `STM32H7xx`, `ChibiOS`, `hwdef`), or `CMSIS`/`SVD`.
- The token list is fixed here, before the scan runs. A token added later is an amendment.

## 6. Method for the count

- **If the candidate list holds no more than about 400 places,** each is classed by reading it.
- **If it holds more** (the WO's threshold): places whose class follows mechanically from a pattern are classed by the pattern. The rule is written below as an amendment before it is applied. An example: a `fn` whose only ST token is inside an error or log string is N. A **stated random sample** of each mechanical rule's places is hand-checked: at least 10 % and at least 10 places per rule, with the seed recorded. Every S, A and BUG is read by hand.
- **Workers:** areas may be classed by worker agents, as `1219` did. A worker's row is a claim. Every S, A and BUG row and every `?` row is checked at source before it is counted. A blind second lens classes a stated sample, and where the two disagree, that is reported, never averaged.

## 7. Amendments

| Date | Change | Reason |
|---|---|---|
| 2026-12-24 | **1.** The §5 tokens are matched case-insensitively, as whole words (`rg -i`, `\b`), so `hse_hz`, `rcc` and `pa9` match. The crate names `aethelgard-svd-hal` and `aethelgard-hwdef` are not tokens: `svd` and `hwdef` match only as whole words, never inside `svd_hal` or `aethelgard_hwdef`. Three tokens are added. `AN` is written `AN<4 digits>`, so it does not match the word "an". `LDO` and `SMPS` are added, because RM0433 Table 34's supply modes are ST's rows (`1219` F2). `IDR`/`ODR` keep their register meaning | §5 listed the tokens in upper case, without saying how they are matched. Code spells most of them in lower case. Made before the scan's first run |
| 2026-12-24 | **2.** The scan, after its first run and before any place was classed. **(a) Attribution.** A comment or attribute line (`//`, `///`, `#[`) goes to the item that starts next, if one starts before any other code line. Otherwise it goes to the enclosing item. **(b) Tokens added:** `BOR`, the pin-structure letters `FT`/`TT` (with one suffix letter), `OPTSR`, the timer registers `CCMR`, `CCER`, `BDTR` and `PSC`, and peripheral base addresses `0x4…`/`0x5…` (8 hex digits). **(c) Considered and rejected:** `renode` and `ardupilot`. They are the simulator and the firmware ecosystem, not ST. Adding them took the list from 757 to 1,062, 513 of them comment-only. A place specific to Renode or ArduPilot but neutral to the chip is outside "specific to the STM32H7 or to ST". **(d)** A bodiless `mod x;` declaration is not a place. **(e)** `places.sh all` lists every non-test item, flagged or not, for the recall check (§6) | **(a)** The first run attached a fn's doc comment to the enclosing item, or dropped it at top level. So a fn citing RM0433 in its doc over a body of bare numbers was missed. **(b)** The token list missed the vocabulary of the timer area and the pin-structure letters (`1219` rule 2's own example). **(c), (d)** As stated |
| 2026-12-24 | **3. Method (§6), fixed before classing.** The candidates number **757 Rust items + 30 non-Rust files**, past the WO's ~400. The split is 330 with tokens only in comments, 125 only in literals, and 302 in code. **No token-level rule classes them safely.** Comment-only items name registers (`rcc` 46, `moder` 34, `pupdr` 14) over bodies that encode them as numbers. Literal-only items are mostly emitters (the `.repl`, the hwdef, the generated crate), which are the (A) places. So the "classifier" is **worker agents classing each place by this file**, by area. Its checks: **(i)** every S, A, BUG and `?` row read at source by the builder before it counts; **(ii)** a seeded sample of the N and V rows re-read by the builder, 10 % and at least 10 per worker; **(iii)** a blind second lens on a seeded sample of 40 places; **(iv)** recall: each worker reads every unflagged item in its area's named files (`places.sh all`) and adds any ST-specific one as `found-by-reading`. The miss rate is reported. The IR area is IR **functions** only | The WO's threshold fired, and its remedy ("a classifier for the mechanical ones") found no mechanical class it could trust. Stated before any place was classed |
| 2026-12-24 | **4.** In the `rp2350` column, a hwdef or ChibiOS cell (does the ecosystem support the chip?) may cite the pinned ArduPilot tree (`HELD.md`), as the `second` column may. Every chip fact in it still comes from the RP2350 datasheet only, which is not held | §4 allowed only the datasheet in that column. Whether ArduPilot has a port is a fact about ArduPilot, which the held tree answers, and not a fact about the chip. Made after the workers started and before any answer cell was filled (the workers fill no answer cells) |
| 2026-12-24 | **5.** A function that **returns an encoded ST register word** (TIMINGR, BRR, a PLL or mux word) is classed by its **input**. It is **A** when the input is a neutral quantity (a bus speed, a baud rate, a frequency), because the place adapts a neutral request into ST's encoding and a second family needs a sibling with the same signature. It is **S** when the input is itself ST's (a register, an option-byte level, a mux position) | Worker A1's rule gap (`synthesize_timingr`, `solve_brr`, `solve_mbr`, `h1_words`). The worker had split them by the output's form, and rule 3's "job" test gave no answer. Made after the first worker returned, **before any row was verified**. The rows it touches are re-read under it |
| 2026-12-24 | **6.** **(a)** A const holding an ST register's **reset value or bit pattern** (`RCC_CR` = `0x1`) is **S**. It is the content of an ST register, not a figure in generic units, so `1219` amendment 4 (D) does not reach it. **(b) A is for items with a body** (`fn`, `impl`, template, script, job). A `struct`, `enum`, `type`, `const` or `static` is never A. It is classed like a `1219` table, by its fields or value (§3): **S** if a field's meaning or value set is ST's, **N** if only names are, **D** if it holds rows a second family would add to, **V** otherwise. The one exception is an enum whose variants *are* the vendor dispatch (tie-break j), which is A | Rule gaps raised by workers A5 (P652, P670, P671) and A8 (P132, P144, P146, P052). Made before any row was verified. The rows they touch are re-read under it |
| 2026-12-24 | **7.** **Tie-break i decides only whether a place is coupled at all** (V/N against S/A/D). **Between S and A, the job at the signature decides** (rule 3, amendment 5). A function whose callers ask for a neutral thing is **A**, even when its body writes ST-only constructs. Examples: emit the board crate's `lib.rs` or `main.rs`, solve a pin or clock schedule, validate the motor outputs. **S** is kept for a place whose own job, as its signature and callers state it, is an ST register, option byte, numbering or mux, asked for by name | Worker A3 took S for its large emitters (P546, P581, P610, P621) under tie-break i, and worker A1 was unsure on P284 and P376. Under the WO, a whole-crate emitter is the type case of A ("job right, body one vendor's"). Made before any row was verified |
| 2026-12-24 | **8. Verification, replacing amendment 3 (i)**, made before any row was verified. 840 lens-1 rows hold 429 S or A and 119 `?`, more than one reader can check at source in this work order. **(i)** Every S, A and `?` row is classed again by a **blind second lens**: Opus agents not shown lens 1's class, working under amendments 1–8, with a `seam` tag (§8). **(ii)** The builder reads **at source** every row where the two lenses disagree, every row BOUNDARY cites, every `inv08` of `risk` or `yes`, and a seeded 10 % sample of the agreements (seed 5100). **(iii)** Amendment 3 (ii)–(iv) stand. **(iv)** Lens 2 also reads in full the unflagged items of the small named crates: the rest of `twin`, `svd-hal`'s `lib.rs` and `cmsis.rs`, `hwdef` and `pincheck`. The miss rate counts only items from a seeded or full list; rows found beside them are reported apart. **(v)** IR constants are outside "IR functions only" (amendment 3). R-A1-1 and R-A1-2 move to the stale-`1219` tally (RESULTS) | One builder cannot read 430+ places at source in this WO's budget. A blind second lens over every coupled row, with every disagreement read at source, checks more than one skim does |
| 2026-12-24 | **9.** **(a)** A `const` or `static` whose value is **emitted code text** (a template) is a `tpl` place (§1). It has a body, so it may be A (6(b) does not bar it). **(b)** Amendments 5 and 7 are one test: the signature's job decides S against A. Amendment 5 applies it to register-word functions, and amendment 7 to emitters. When they seem to differ, the place's **input** settles it: an ST-only input (a register, a level, a mux position) gives S, and a neutral input gives A. **(c)** A vendored vendor header or XML is D (rule 1, as `1219` H classed its tables). **(d)** N and V rows take the seam `text`, or none | Lens 2b's unsettled cases. Made after lens 2b returned and before any lens disagreement was read. Rows they touch are settled under it at verification |
| 2026-12-24 | **10.** **(a)** A field whose type is another struct or enum that is itself a place does not count toward the container's class. That inner item is classed on its own (`1219` tie-break g), and the container is classed by its own scalar fields. **(b)** A `const`, `static` or function whose body is only a literal list of ST names a second family would add rows to (instance names, port letters) is **D** (`1219` amendments 1 and 3). A list of register, bit or encoding values is **S** (6(a)). **(c)** A function that only delegates (a thin wrapper) is classed by its own body, which is N or V. The place it calls is classed on its own | Lens 2c's unsettled cases (P082, P696, P697, P052, P095, R-A6-6). Made after lens 2c returned and before its disagreements were read |
| 2026-12-24 | **11.** **(a)** A function keyed on a peripheral **instance name** that derives a fact from it (its kernel clock, its bus, its mux) is **S**, because it derives meaning from the name (`1219` amendment 3). One that only matches the name against a table is N. **(b)** A constant naming a firmware ecosystem's symbol for ST's port (`STM32H7xx`, ChibiOS's `gpio_default_config`) has seam `eco`. It is N when the code only matches the symbol, and S when the code derives an ST layout from it. **(c)** An inline `mod` is classed by its own items, as lens 2a did (P445) | Lens 2a's unsettled cases. Made after it returned and before its disagreements were read |
| 2026-12-24 | **12.** **(a)** Amendment 9b's **input** test extends to types and held data. A function is **S** when one of these is its input: the vendored header, a held ST table, a type classed S (including `&self` of one), or an ST register word. It is S only when its body reads the ST content of that input; a neutral body, such as serialisation, keeps its class. **The output type does not decide.** A function that builds an S type from neutral input (`pwr_rule(topology)`, `HsePlan::new(SolvedHse)`) stays A. A judge or emitter keeps amendment 7's job test, even when an S type is among its inputs. This reverses the builder's own precedent in the lens-2b decisions ("header readers are A"), which both blind lenses had contradicted on the twin side (P713–P718, P172). The first wording ("input **or output**") was too broad: it would have moved about 50 builders, judges and emitters against amendment 7. It was narrowed before RESULTS, and every method and reader the sweep listed has a row in `overrides.tsv`. **(b)** The real verification method: every lens disagreement was settled from the signature plus both lenses' evidence lines, which cite body lines. A full body read happened only for the rows the builder cites, the seeded sample, the BUG trace and the INV-08 hash rows. A reason string of "L2 kept" says exactly this. **(c)** `inv08`: lens 1 marked `risk` wherever a place's text reaches a committed output (88 of the 481 rows lens 2 also saw). Lens 2 marked `risk` only where a sibling cannot be added without rewriting shared bytes (15 of those rows). INV-08 is about **adding** a family, so lens 2's reading is the rule. A lens-1-only `risk` (an N or V row lens 2 never saw) becomes `no` | Found by the post-assembly sweep for the amendments that postdate the lenses. Made before RESULTS was written |

## 8. Seams (the `seam` tag, for BOUNDARY and the answer columns)

Each S, A or D place is tagged with the one seam where a second family's sibling, or its data, would live. The seams are named from the H7 side alone (PRIOR §5, R11):

| Tag | What sits there |
|---|---|
| `part` | the part's identity, package and pin/function table, and the dispatch on the part string |
| `pinmux` | a pin's configuration written as the chip's encoding (mode, alternate function, output speed, pull) |
| `clock` | the clock tree: oscillators, PLLs, kernel and bus clocks, VOS, and divisor words (BRR, TIMINGR) |
| `supply` | core supply mode, brown-out, option bytes, reset and power sequencing |
| `periph` | peripheral-instance facts: instances, DMA/DMAMUX requests, IRQs, base addresses, ADC and timer channels |
| `fwgen` | the board crate generator's emitters (code text written for the chip) |
| `twin` | the simulator platform description, stock instances, the twin's own models, and Tviburi's per-family models |
| `eco` | a firmware ecosystem's board definition and its runtime (ArduPilot hwdef, ChibiOS) |
| `text` | reporting, messages and docs strings only (N and V places) |

