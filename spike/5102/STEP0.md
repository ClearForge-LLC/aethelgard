# AET-WO-5102 step 0: measured at the base

Base `2d9f8337` (main at the merge of #524). Predictions were committed first (`20b8f3b7`). Every table here comes from a command in `spike/5102/`, and the outputs are under `spike/5102/out/`.

**Step 0 stops** on items 1, 2 and 3, under the work order's own stop rules:
- item 1: gates outside the five sites are the architect's to add or leave;
- item 2: deciding the family at `validate` changes a refusal;
- item 3: a file outside the fence.

Items 4–7 are designs and counts, posted so that a ruling covers them too.

## Item 1. Every part check in non-test code

**Commands:**
- `rg -n 'STM32H7[0-9A-Za-z]*' crates/*/src` (non-comment lines; `out/part-strings.txt`);
- `rg` for every compare, match or lookup on `mcu.part`, `.mcu` or a `PART` constant (`out/part-uses.txt`).

Each site was then read at source.

### A. The five sites, plus the twin's

| # | Site at `2d9f8337` | Check | Refusal: kind · text · CLI exit | Reached from the CLI by an unknown part? | Tests that pin it |
|---|---|---|---|---|---|
| 1 | `svd-hal/src/lib.rs:67-72`, `pin_table` | literal: `part != PART` (`:21`) | `UnknownPart` · "no pin table for part \`{part}\`; only \`STM32H753ZITx\` is known" · exit 2, `id` the part, no `path` | **yes,** where the IR's `validate` passes: 6 of the 11 committed specifications measured (`sentinel-02-bench*` and the four solve fixtures), on `validate` (`main.rs:3888`), `solve`, `emit`, `generate` and `check speeds` | svd-hal `src/tests.rs:150-154`; cli `tests/validate_cli.rs:540-548` (`NOTAPART` on `sentinel-02-bench`: kind and `id`) |
| 2 | `hwdef/src/lib.rs:481`, in `generate` | literal: `ap.series != "STM32H7xx"` | `UnsupportedSeries` · "\`{part}\` is a \`{series}\` part; this generator knows the flash sectors of \`STM32H7xx\` alone" · exit 2 | **no.** `mcu_row` (`:463-473`, a table lookup) refuses first with `UnknownMcu` (measured), and only `STM32H753ZITx` has an `mcu` row | **none** |
| 3 | `pincheck/src/lib.rs:483-487`, `named` | literal: `package.part != PART` (`:26`) | `UnsupportedPart` · "…" · exit **70** (`pinout.rs:58`) | **no.** `check pinout` always loads `pin_table(PART)` (`pinout.rs:107`), so an H743 topology meets `PartMismatch` (`:488`, exit 2, measured) | **none** |
| 4 | `ir/src/solve.rs:21-35`, `RESERVED_PINS` and `reserved_pins` | **no check.** It is the H7's pins, returned for any part | none | n/a | `ir/tests/solve.rs:311, 320` |
| 5 | `eda/src/schematic.rs:1682-1688`, `design` | literal (`!= "STM32H753ZITx"`), and `table.part != spec.mcu.part` | `EmitError::UnknownPart` (`reference: "mcu"`, `known: "STM32H753ZITx"`) | **no.** `emit` solves first (measured: `PowerPartUnknown` or `UnknownPart`, exit 2) | **none** for `reference: "mcu"` (the `parts_arms_tier1` pins are device refusals) |
| 6 | `twin/src/guard.rs:239-246`, C5 (by R3, last) | literal match: `"STM32H753ZITx" => "LQFP144"` | `TwinError` undeclared, "no package the GPIO guard holds for \`{other}\` (C5)" | **no.** `simulate --firmware --spec` solves first (measured: `PowerPartUnknown`, exit 2) | cli `tests/tviburi_class_map_tier1.rs:352` |

### B. Found outside the five: the architect's to add or leave

| Class | Site | What it does |
|---|---|---|
| **A literal choice of the H7's table** | `cli/src/pinout.rs:107` | `pin_table(aethelgard_pincheck::PART)`: `check pinout` judges every topology against the H753's table. A non-H753 topology is refused as `PartMismatch` (exit 2), never `UnsupportedPart`. **The one candidate gate.** It would become `match family::of(&topology.mcu)` |
| **Consistency of two values** (no H7 literal) | `ir/src/solve.rs:530` (`PartMismatch`, spec vs table); `pincheck/src/lib.rs:488` (`PartMismatch`); `svd-hal/src/board.rs:1924` (`SpeedTableMismatch`, PR #519's fence); `eda/src/support.rs:387` (the netlist's MCU by value) | Not gates: they compare two held values, and route through nothing |
| **Lookups in the power-parts table by `mcu.part`** (held data, D) | `ir`: `offboard.rs:132` (`PowerPartUnknown` at `mcu.part`, step 26: **the first refusal for `sentinel-01*`**); `power.rs:874` `Ctx::row` (`PowerPartUnknown`, `id` `mcu`, no path: **the first for `sentinel-03`**); `pin_devices.rs:786`; `supervisor.rs:390, 527`; `off_domain.rs:208`; `names.rs:200`; `power.rs:1671, 2389, 3350`; `solve.rs:72` `analog_pads` (an empty list, no refusal). `eda`: `support.rs:264` `row` and its callers (`schematic.rs:2046`, `schematic_support.rs:49`, `support.rs:379, 496`). `hwdef`: `mcu_row` `:463` (`UnknownMcu`) | A second family adds its rows (`BOUNDARY.md` §2 M1). These are not compares |
| **H753 names as constants** (no check) | eda `schematic.rs:780` `MCU`, `library.rs:185, 638`, `pcb.rs:3920` (`AET-WO-1325`'s fence); kicad-lib `lib.rs:199-201` | Drawn whatever the part, but reached only after gate 5 |
| **Message text** | svd-hal `lib.rs:37`; hwdef `lib.rs:85` | Text only |

There is no other literal compare against the part string or a `PART` constant. Everything else that names the H7 (twin model names, `ledger.rs`'s probe-rs line, records) belongs to M3/M4, not M1.

## Item 2. Where an unknown part is refused today, by entry

**Command:** `spike/5102/refusals.sh <binary> <dir>`, on `sentinel-01` with eight part strings (`out/refusals-base.tsv`). Each other committed specification was run with `STM32H743ZITx` and `TEST_PART` (`out/first-refusal-by-spec.tsv`).

| Entry | `STM32H743ZITx`, `STM32H753ZITX`, `stm32h753zitx`, `STM32H753ZITxx`, `BMP581` on sentinel-01 | `"STM32H753ZITx "`, `""` |
|---|---|---|
| `validate`, `solve`, `emit`, `generate`, `check speeds`, `simulate --firmware` (the twin) | `PowerPartUnknown` @ `mcu.part`, exit 2 (IR `validate` step 26, `offboard.rs:132`) | `InvalidIdentifier` @ `mcu.part`, exit 2 |
| `generate hwdef` (a topology whose `mcu` is the part) | `UnknownMcu`, exit 2 (`hwdef` `:463`) | `InvalidTopology`, exit 2 |
| `check pinout` (the same topology) | `PartMismatch`, exit 2 (`pincheck` `:488`) | `InvalidIdentifier`, exit 2 |

**The first refusal depends on the specification:**

| Specification (part set to `STM32H743ZITx`) | First refusal | From |
|---|---|---|
| `sentinel-01`, `-minimal`, `-ext-bmp581` | `PowerPartUnknown` @ `mcu.part` | IR `validate`, step 26 |
| `sentinel-03` | `PowerPartUnknown`, `id` `mcu`, no path | IR `validate`, step 16 (`power.rs:874`) |
| `sentinel-02-bench`, `-hse8`; the four solve fixtures | `UnknownPart`, `id` the part, no path | the CLI after the IR's `validate` passes: `mcu_pin_table` (`main.rs:3888`) on `validate`, `pin_table` on the others |
| `invalid-zero-domain` | `ZeroNominalVoltage` | an earlier step |

**So the answer is yes: deciding the family inside `Specification::validate` changes a refusal, wherever the call sits.**
- **At validate's head:** the `sentinel-01*` and `sentinel-03` refusals change kind (`PowerPartUnknown` becomes the family's).
- **At its tail (after step 27):** every CLI output above stays byte-identical, provided the family's refusal is kind `UnknownPart`, `id` the part, no `path`, and pin_table's exact text. The CLI prints an IR refusal as `Refusal::new(kind, id, text).at(path)` (`main.rs:4307`).
- **But the library contract changes either way.** `Specification::validate` "does not check that a part … exists" (`lib.rs:3452-3454`). `main.rs:3883-3887` says so on purpose: "its solver tests may name a synthetic part with a table of their own". `ir/tests/solve.rs` does this: `PART = "TEST_PART"` through its `spec()` helper, used by most of its 44 tests. So does the in-crate test spec at `solve.rs:3021` (`part: "T"`).
- **The probe** (`out/probe-a.txt`): a refusal of any part but `STM32H753ZITx` was appended after step 27, then reverted. The IR, svd-hal, hwdef, pincheck and eda tests and the cli's `solve_cli` and `validate_cli` were run against it. **41 library tests fail:**
  - IR `tests/solve` 36 (`TEST_PART`);
  - IR lib 2 (`part: "T"`);
  - `tests/offboard` 1 and `tests/pin_devices` 1. These two assert, on purpose, that `validate` **accepts** `STM32H743ZITx` where no MCU row is needed (`offboard.rs:747`, `pin_devices.rs:1326`). That is pinned behaviour, and (a) reverses it;
  - `tests/validate` 1 (`identifier_boundaries`, a 64-byte `mcu.part` that must pass).

  The one cli failure is the probe's own `id`, not (a)'s.

**Options:**

| | What | What moves |
|---|---|---|
| **(a)** | `validate` calls `family::of` once, as **its last step**. The refusal is a new `IrValidationError` variant, appended. Its kind is `UnknownPart` (there is precedent: `PartWithoutRow` is kind `UnknownPart`, `lib.rs:2817`), with `id` the part, no `path`, and pin_table's exact text. Tests that name a synthetic MCU part move to `STM32H753ZITx`, or to a part the family maps | **No CLI byte** (proven by `refusals.sh`, before against after). The library's `validate` refuses what it accepted. The tests in `out/probe-a.txt` change their part. `main.rs:3888`'s `mcu_pin_table` becomes dead, to be removed in the reduction pass |
| **(b)** | As (a), but at **validate's head** | The `sentinel-01*` and `sentinel-03` refusals change kind (`PowerPartUnknown` becomes `UnknownPart`). Refused without a ruling on a text change |
| **(c)** | The family is decided once, by the CLI's `validate` entry (`mcu_pin_table`, `main.rs:3888`, now calling `family::of`). The library's `validate` is unchanged, and each gate matches on `family::of` itself | Nothing moves. But "validate calls it once" is read as the CLI's `validate`, not `lib.rs`'s, and no `lib.rs` line changes |

**Recommendation: (a).** It is the work order's reading (the fence names `lib.rs`'s call in `validate`), and it moves no CLI byte. The cost is 41 tests' part strings, which needs the fence widened to `ir/tests/{solve,offboard,pin_devices,validate}.rs` and `ir/src/solve.rs`'s test module. Two of those tests reverse what they assert, which is the architect's to rule.

## Item 3. `reserved_pins`' callers

| Caller | File | In the fence? |
|---|---|---|
| `all_reserved` (`:44`), `reserved_refusal` (`:55`) | `ir/src/solve.rs` | yes |
| `offboard::validate` (`:398`) | `ir/src/offboard.rs` | **no** ("Not the fence") |
| `RESERVED_PINS` (the const, not the fn) | `svd-hal/src/board.rs:1936` (PR #519's fence); `ir/src/lib.rs:49` (the re-export) | no / yes |
| tests | `ir/tests/solve.rs:311, 320` | yes |

**No output moves.** Only the H7 reaches it, and its list is unchanged.

**Options:**
- **(i)** Change the signature to `reserved_pins(family, hse)`. Needs `offboard.rs:398`'s one line in the fence.
- **(ii)** Keep the public signature. Route inside `solve.rs`'s two callers only. They take the family from `spec.mcu.part` and must handle a part the family refuses. Under option (a) of item 2, `validate` refused it first, and the solver's own tests meet `TEST_PART` there too. `offboard.rs:398` stays an unrouted reader.
- **(iii)** Leave `reserved_pins` unrouted, and state that.

**Recommendation: (i).** It is one line, and the only way every reader of the H7's reserved pins goes through `Family`.

## Item 4. The ratchet

- **Scope:** every non-test `.rs` under `crates/*/src`, less `ir/src/family.rs`. That is 141 files at the base: 144 less 3 `tests.rs`/`tests/`. There is no `#[cfg(test)] mod x;` whose file is named anything but `tests`/`test` (measured), so files are skipped by name, as in `places.sh`. `bridge/src` and `models/renode/src` (in `places.sh`'s roots) are outside `crates/*/src`, and so outside the work order's scope.
- **Tokens:** `places.sh`'s `TOK`, case-insensitive. Every alternative is word characters only, so `\b(…)\b` is the same as checking each maximal `[A-Za-z0-9_]` run, lowercased, against the alternatives. `.repl` is matched where it is followed by a non-word character or the end. The hand matcher is proven by a one-off diff against `rg -o -i` over every line of the scope, in the spike.
- **Spans:** `items.py`'s rule, ported by hand:
  - blank comments and literals (keeping newlines);
  - find item heads; take the span to the matching `}` or the `;`;
  - recurse into `impl`, `trait` and inline `mod`, never into a `fn` body (5100's leaf rule);
  - skip `#[cfg(test)] mod`.

  Leading `///` and `#[…]` lines go to the item below them. A token line in no item goes to the file's own `<file>` entry, so a new file holding a token is caught.
- **Counted:** token lines in code, string literals and comments alike, as `places.sh` counts them. This is the stricter reading. Under the narrower one, code and literals only, a comment citing RM0433 would not count.
- **Key, free of line numbers:**
  - `path`, then `kind name`, under the chain of enclosing `impl`/`mod` heads, plus `#n` where the same key repeats in one parent;
  - `impl`'s name is its header, whitespace-normalised.

  `lib.rs` is append-shared, so a key never holds a line number.
- **Fails when:**
  - an item's count rises above its baseline;
  - a key not in the baseline holds a token.
- **A decrease:**
  - passes, and is printed;
  - the baseline is rewritten only by `AET_RUL23_WRITE=1 cargo test -p aethelgard-ir --test rul23_ratchet`, so a lower count is locked in only by a commit a reviewer sees.
- **The baseline at the base**, from the prototype (`spike/5102/proto/ratchet.py`, `out/ratchet-proto.txt`):
  - 888 items plus 51 `<file>` entries, 939 in all, holding 3,325 token lines;
  - IR 320, svd-hal 180, cli 171, twin 132, pincheck 47, chaos 39, eda 29, hwdef 12, evolve 8, kicad-lib 1.
- **Against the other counts:**
  - `places.sh rust` over the same scope gives 909 rows.
  - By `path` + `kind` + `name`, there are 876 span keys against 897 `places.sh` keys: 14 only in the spans and 35 only in `places.sh` (`out/ratchet-vs-places.txt`).
  - The causes read so far:
    - `places.sh` credits a file's `//!` block to the first item below it (`chaos/src/power.rs` `struct Source`), where the spans give it to `<file>`;
    - `places.sh` counts an item nested in a `fn` as its own item (`mcp.rs` `fn walk`).
  - The full reconciliation is the build's proof, item by item.
  - `5100`'s 892 and `5101`'s 946 are leaf places **outside the IR**, from scan, lenses and recall, including non-Rust files. They are not comparable one to one.
- **No new dependency.**

## Item 5. The page guard

- **Finder, without 1219's reader:**
  - **(1) Row citations:** every JSON object with a string `document` in `ir/data/{parts,power-parts,output-speeds,radio-parts}.json`, whose JSON holds no `p. N`/`pp. N` (1219's `PAGE`). The key is 1219's: `row|file|document|section[:60]`.
  - **(2) Source items:** every IR `const`/`static` whose `///` block names a document (1219's `DOC` list) with no page.
  - **(3)** Every sidecar `H:` id must still name a `const`/`static` of that name in that module.
- **At the base** (`spike/5102/proto/pages.py`, `out/pages-proto.txt`):
  - **(1):** 355 citation objects; 68 distinct page-less ones, all 68 in `5101`'s `citations.tsv`.
    - One sidecar row is now stale: `W25Q64JV 9.2`. Its table row has since gained `p. 59` (`parts.json:925`), so the row is dropped.
    - `ardupilot-h7-clock.tsv` holds no `document` objects. Its three rows (`HSI_HZ`, `D1CPRE`, `D1HPRE`) are `H:ardupilot_clock:` source items.
  - **(2):** 16 items. 7 are in the sidecar; 9 are not (`bench:VDD`, `connectors:MAX_OFFBOARD_FEMTOFARADS`, `ds009:DOCUMENT`, `electrical:VOL_MILLIVOLTS`, `electrical:I2C_PIN_CI_FEMTOFARADS`, `parts:DRIVEN_SPI_MODE`, `power_parts:POWER_PARTS_SCHEMA_VERSION`, `serial:TOLERANCE_SOURCE`, `solve:BOARD`).
  - **(3):** 29 `H:` ids, 22 of them **not** finder hits. `1219` chose them by class (D, S or N, from its classes), not by a cited document, and a Rust test has no classes.
- **The finder's limit, stated:**
  - it catches a new page-less citation that names a document;
  - it cannot catch held data cited by no document at all, which `1219`'s 22 were;
  - those stay guarded by (3), as rows that must not vanish.
- **The sidecar:** `crates/aethelgard-ir/data/pages.tsv`, columns `id`, `document`, `sha256`, `page`, `method`.
  - Carried from `5101`'s 98 rows, less the stale one, plus the 9 new source items as `?` with the document named: 106 rows.
  - The sha256 is the full one, from `~/.cache/aet-1211/ds/SHA256SUMS` (DS12117 `607b9ead…c032`, RM0433 `672a9433…a6b1`), or from the held table's own `sha256` field for a row's document; `?` where neither holds one.
- **A question:** item 5 makes an unheld page `?`, but the exit gate fails "on a row with no page". **Does `?` pass (unresolved, named), or fail?** As written, the 9 new rows would fail the guard on the first run.
- **Package and route:** the IR's `Cargo.toml` has no `exclude` today. The ratchet, the guard and the baseline go in a new `exclude`. `route.sh` classes `crates/*/data/*` as code. Measured: `cargo package --list` with a placeholder `data/pages.tsv` lists it and refuses nothing (`out/package-list.txt`). Note that `tests/versions.rs`, which reads `examples/` at run time, is packaged today: a pre-existing gap against `AGENTS.md`'s rule, reported here and not fixed.

## Item 6. `1351`, the sweep

| | Count | Command |
|---|---|---|
| Before (examples 7 + cli fixtures 24 + ir fixtures 3) | **34** | `eprintln!` in `current_specifications()`, `cargo test -p aethelgard-ir --test versions` |
| After, with `crates/aethelgard-cli/tests/fixtures/solve` | **38** | the same, with the one line added (then reverted) |
| The four fixtures | version 37 (current); all parse | all 10 `versions` tests pass with them in |

## Item 7. `AET-WO-4420` stage B

**Not merged.** Stage A is #514 (`d7198d2f`). #523 (`de3c4adb`) is the interim timeout. There is no stage-B branch on `origin` (`git ls-remote`). By (R3), the `guard.rs` arm is left out, unless stage B merges before the build's last commit.

## Predictions

| # | Prediction | Measured | Held? |
|---|---|---|---|
| P1 | 0–2 more gates | 1 candidate (`pinout.rs:107`), plus 14 table lookups and 4 consistency checks, listed for a ruling | held, for literal choices |
| P2 | within ±40 lines | all within 1 line | held |
| P3 | `validate` accepts any part; first refusal at `solve` | **failed:** the IR's `validate` already refuses most unknown-part specifications, by the power-parts lookups (`PowerPartUnknown`) | **failed** |
| P4 | exit 2 or 3, 1–3 pinning tests each | exit 2, and **exit 70** for `UnsupportedPart`; **no** test pins `UnsupportedPart`, `UnknownMcu`, `UnsupportedSeries` or eda's `mcu` refusal | **failed** |
| P5 | 2–4 non-test callers, no output moves | 3 non-test callers (`offboard.rs` among them); none moves | held, but one caller is outside the fence |
| P6 | scope without narrowing | so proposed | held |
| P7 | `TOK` by hand | so proposed | held |
| P8 | spans within a handful of `places.sh` | 14 + 35 key differences | **failed** (more than a handful; causes named) |
| P9 | baseline 1,200–1,600 | **939** (888 items + 51 file entries) | **failed** |
| P10 | no new dependency | none | held |
| P11 | about 98 rows, plus 0–10 `?` | 98 − 1 stale + 9 `?` = 106 | held |
| P12 | `data/pages.tsv` passes | `cargo package --list -p aethelgard-ir` lists it, and nothing refuses it (`out/package-list.txt`) | held |
| P13 | the sweep rises by exactly 4 | 34 → 38, all pass (the base count, 34, was not predicted) | held for the rise |
| P14 | stage B not merged | not merged | held |
| P15 | 1,200–2,000 lines | after the ruling | — |

## Notes, one line each

- **The branch:** the work order names `wo/aet-5102-family-m1`; the bus command made `wo/aet-5102-family-gate`, which this branch is. The push goes to whichever the architect names.
- **A name clash:** `hwdef` already has its own `enum Family` (`hwdef/src/lib.rs:455`, peripheral families). The IR's `Family` is imported there under an alias.
- **A probe rebuilds the shared binary:** the probe's cli tests rebuilt `target/debug/aethelgard` with the probe inside, and the first per-specification table was taken from it (`id` `PROBE5102`). It was rebuilt clean, and the tables re-taken. `refusals-base.tsv` is byte-identical on the clean rebuild.
- **Gate tests:** the exit gate kills each arm's mutants, so gates 2, 3 and 5 each need a new library-level test. None of them is reachable from the CLI.
