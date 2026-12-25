# AET-WO-5102 FEEDBACK: M1's `Family` dispatcher, the `RUL-23` ratchet, `1219` F1's page guard, the `1351` sweep

Base `2d9f8337` (main at the merge of #524). Branch `wo/aet-5102-family-gate` (ruled 08:05Z: "keep `wo/aet-5102-family-gate`, the one my bus note made"; the work order's text names `wo/aet-5102-family-m1`). Predictions first (`20b8f3b7`, `spike/5102/PREDICTIONS.md`); step 0 at `5f39e2ea` (`spike/5102/STEP0.md`, every table's command and output under `spike/5102/`).

Findings are numbered across both sections, each **finding · where · type · recommendation · decision needed, and from whom**.

## Rulings relied on

- **(R1)–(R3)**, the work order's own (`AET-WO-5102.md:30-39`). R3: "The twin's `guard.rs` arm comes last, and only after `AET-WO-4420` stage B has merged. If it has not merged when you reach that commit, the arm is left out, and FEEDBACK states it as a follow-up with its §7.1 row." It had not merged (F17).
- **Step 0, architect 2026-12-25T08:05Z** (bus), quoted in substance:
  - **Item 2: (c).** "`Specification::validate` and its contract (`lib.rs:3452`, 'does not check that a part exists') stay as they are. The family is decided in the CLI's `validate` (`main.rs:3888`) by `family::of`, and `lib.rs` changes only by `family.rs`'s module line." Each library gate "matches on `family::of(part)` itself". "Place the CLI call where no refusal's kind, text, exit code or order changes. Prove it with `refusals.sh`, before against after, on every committed spec and fixture." "FEEDBACK records this as the reading of 'validate calls it once' (the CLI's validate)."
  - **Item 1:** "`cli/src/pinout.rs:107` is not added as a gate … List it in FEEDBACK as an M2 site. Also say in FEEDBACK whether `check pinout` can be handed a board or spec whose part isn't the H753, and what it does then."
  - **Item 3: (i).** "Change the signature. The fence is widened to exactly `offboard.rs:398`'s one call line. No output moves; prove it with the byte list."
  - **Item 5:** "`?` passes, and it is ratcheted … A row with an empty page fails … The guard counts the `?` rows against a committed number and fails if it rises … Fix the stale row (W25Q64JV 9.2, p. 59 in `parts.json`) to its held page … The 22 class-chosen H ids are must-exist."
  - **Failed predictions:** "record them as failed with the measure. Nothing else follows from them."
  - **Item 3, the default, architect 2026-12-25T08:40Z** (bus): "`family::of(part).unwrap_or(Family::H7)` at those three callers, each with one comment: 'a part no family holds is solved as the H7's, as before M1 (`lib.rs:3452`'s contract); M2 replaces this default with a refusal'. No output moves. (γ) is refused for the reason you give, and (δ) isn't needed." "Add a test that a synthetic part gets exactly the H7's reserved pins." "Add a FEEDBACK row for M2: the three `unwrap_or` sites become a refusal when a second family exists." (F13, F18.)
  - **Main moved, architect 2026-12-25T09:10Z** (bus, to all builders): #519 and #526 merged; "merge main before your next push, using a merge commit, and rerun what the merge touches" (F26).
  - **Disk, 09:15Z** (bus, to all builders): prune your own trees; before a job writing more than about 10 GiB, check `df -h /scratch`, and under 40 GiB free, prune first and post (F19).
  - **09:30Z** (bus): "the disk is free, run prepush." F21: "fail on any difference. A fall fails too, printing 'lower than the baseline: rewrite it with AET_RUL23_WRITE=1 and commit'. So the baseline only moves by a deliberate commit, and a fall can't leave headroom for a later rise. Add the plant (a key that falls, unrewritten, fails) and its mutant." "F20, F22 and F23: FEEDBACK limit rows as you have them. F20's `0x5802_0400` blind spot goes in the M2 row as a token the ratchet must learn." "Ceiling: 2,342 by #525's count, accepted. The 7 `?` rows, not 9 (two consts in `#[cfg(test)]`): right, in FEEDBACK."
  - **Step 4 (work order text):** "the part strings stay where they are. No item moves into `family.rs`".

## Step 0

The step-0 tables are `spike/5102/STEP0.md`; the findings they carry:

- **F1.** `Specification::validate` already refuses most unknown parts, by the power-parts lookups (`PowerPartUnknown` at IR step 26, `offboard.rs:132`, for `sentinel-01*`; at step 16, `power.rs:874`, for `sentinel-03`). Only `sentinel-02-bench*` and the four solve fixtures reach the CLI's `UnknownPart`. So deciding the family inside the IR's `validate` changes a refusal wherever it sits · `STEP0.md` item 2; `spike/5102/refusals.sh`, `allspecs.sh`; `out/first-refusal-by-spec.tsv` · limit · ruled (c): the family is decided in the CLI's `validate` · none further.
- **F2.** No test pinned four of the gates' refusals at the base: `UnsupportedPart` (pincheck), `UnknownMcu` and `UnsupportedSeries` (hwdef), eda's `mcu` `UnknownPart` · `STEP0.md` item 1 table A · defect (a test gap) · built: a library-level test each (F11) · none.
- **F3.** `UnsupportedPart` exits **70** (`pinout.rs:58`, `EXIT_INTERNAL`), where every other part refusal exits 2. It is unreachable from the CLI today (`check pinout` always loads `pin_table(PART)`, so a non-H753 topology meets `PartMismatch`, exit 2, first) · `pincheck/src/lib.rs:483-487`, `cli/src/pinout.rs:58,107` · limit · when M2 makes `pinout.rs:107` a gate (F4), decide the exit for a part with no family: 2 like the others · the M2 work order's author (architect).
- **F4.** **`check pinout` cannot silently judge a non-H753 part.** It loads the H753's table by constant (`pinout.rs:107`: `pin_table(aethelgard_pincheck::PART)`), then `admit` compares the topology's `mcu` with the table's part: any other part, case, suffix or near-miss is `PartMismatch`, exit 2, before the ELF is read (measured, `out/refusals-base.tsv` rows `check pinout`: H743, `ZITX`, lowercase, `ZITxx`, BMP581; a trailing space or empty string is `InvalidIdentifier`, exit 2). It takes no spec. So there is no silent-judgement finding; `pinout.rs:107` is **an M2 site** (a part constant with no branch: a second family breaks it, and the ratchet's baseline holds it) · `cli/src/pinout.rs:107` · backlog · M2 routes it through `family::of(&topology.mcu)` · architect, at M2.
- **F5.** `reserved_pins` has a third non-test caller outside the fence, `offboard.rs:398` · `STEP0.md` item 3 · limit · ruled (i): the fence widened to that one line; built (F12) · none.
- **F6.** **The ratchet's spans differ from `places.sh`'s in 49 keys** (14 span-only, 35 places-only), more than "a handful" (P8). Every one is classified (`spike/5102/out/ratchet-vs-places-causes.tsv`): 32 are a file's leading `//!` block or comment run, which `places.sh` credits to the first item and the span rule to `<file>`; 3 are items nested in a `fn`, which `places.sh` counts as their own and the span rule gives to the `fn`; 14 are the other side of those moves. Token lines in total agree (3,325 at the base, ratchet prototype and the Rust ratchet both) · `spike/5102/proto/ratchet.py`, `out/ratchet-vs-places.txt` · limit · the ratchet's counts are its own, not `5101`'s 946 places; P5 costs against the ratchet's baseline, not `places.sh`'s · architect (P5's first work order).
- **F7.** The baseline is **939** keys at the base (888 items and 51 file entries), not P9's 1,200–1,600. P9 added the IR's items to `5101`'s 946 *places*, but a place is a line-holding item under `places.sh`'s rules and the IR's own were already among them · `out/ratchet-proto.txt` · failed prediction · none (ruled: "nothing else follows").
- **F8.** **The sidecar holds 7 `?` rows, not step 0's 9.** Two of the prototype's finder hits, `H:bench:VDD` (`bench.rs:199`) and `H:solve:BOARD` (`solve.rs:2948`), are consts inside `#[cfg(test)]` modules: test data, not held data. The Rust guard skips `#[cfg(test)]` modules by the ratchet's own span rule; the Python prototype did not. So `UNRESOLVED` is 7 · `crates/aethelgard-ir/tests/pages.rs`, `spike/5102/sidecar.py` · process (a prototype error, mine) · none; posted on the bus 08:26Z.
- **F9.** `cargo package --list -p aethelgard-ir` lists `data/pages.tsv`, and nothing refuses it (P12 held). It also lists `tests/versions.rs`, which reads the repository at run time like the ratchet and the guard, which are excluded · `crates/aethelgard-ir/Cargo.toml` `exclude`, `out/package-list.txt` · backlog (pre-existing, not this work order's fence) · exclude `tests/versions.rs` the next time the manifest is touched · architect.
- **F10.** A probe's CLI tests rebuilt the shared `target/debug/aethelgard` with the probe inside, and one step-0 table was first taken from that binary (`id` `PROBE5102`). Rebuilt clean and re-taken; `refusals-base.tsv` byte-identical. Since then every proof is taken from a binary built on a clean tree (`git diff --quiet` first) · process · a probe's edits and the proof binary never share a `target/` · none.

**Failed predictions** (ruled: recorded with the measure, nothing follows):

| # | Predicted | Measured |
|---|---|---|
| P3 | `validate` accepts any part; first refusal at `solve` | the IR's `validate` already refuses most (F1) |
| P4 | exit 2 or 3; 1–3 pinning tests each | exit 2, and **70** for `UnsupportedPart` (F3); **no** test for four refusals (F2) |
| P8 | spans within a handful of `places.sh` | 14 + 35 key differences, all classified (F6) |
| P9 | baseline 1,200–1,600 | 939 (F7) |
| — | (the sweep's base count, not predicted) | 34; 38 after `1351` (P13's rise of 4 held) |
| P11 | about 98 rows plus 0–10 `?` | 105 rows, 7 `?` (F8; step 0 said 9) |
| P15 | 1,200–2,000 changed lines | 2,342 of code and tests (F16) |

## Build

### What was built, one commit each

| Item | Commit | What |
|---|---|---|
| `1351` | `9579b522` | the solve fixtures in `current_specifications()` (`versions.rs`); the floor stays `>= 20`, the count is 38 by measure (all 10 `versions` tests pass) |
| `family.rs` and the CLI | `68a9d9d3` | `Family::H7`, `family::of`; the CLI's `mcu_family` in `validate` (`main.rs:3888`), at the place `mcu_pin_table` held, so it refuses with `pin_table`'s kind, text and exit |
| svd-hal | `50ecc643` | `pin_table` matches `family::of(part)` |
| hwdef | `36a4b877` | `generate` matches `family::of(&t.mcu)` before `mcu_row` |
| pincheck | `30aec57e` | `named` matches `family::of(&package.part)` |
| eda | `15551f43` | `design` draws only `Some(Family::H7)` (the fifth site, step 0's table A) |
| ratchet | `8f78609c` | `tests/rul23_ratchet.rs`, `tests/rul23/mod.rs`, `tests/rul23-baseline.tsv` |
| guard | `0d404637` | `tests/pages.rs`, `data/pages.tsv` |
| solve | `263f4e17`, `dcb84c14` | `reserved_pins(family, hse)`; `offboard.rs:398`'s call; the default at its three callers, as ruled 08:40Z (F13) |
| twin `guard.rs` | — | left out by R3 (F17) |

- **F11.** The reading of "validate calls it once" (ruled, item 2): the CLI's `validate` calls `family::of` once, and every library gate matches on it again for itself, so a library caller that skips `validate` (a caller of `pin_table`, `generate`, `named` or `design`) meets the same refusal. Each gate has a test that reaches it with no `validate`: svd-hal `src/tests.rs` `an_unknown_part_is_refused`; hwdef `tests/generate.rs` `a_part_with_no_family_is_refused_as_unknown_mcu`; pincheck `tests/check.rs` `a_pin_table_whose_part_has_no_family_is_unsupported`; cli `tests/parts_arms_tier1.rs` `a_part_with_no_family_is_not_drawn` (eda has no svd-hal dependency, so its test lives in the cli) · as listed · limit · none · none.
- **F12.** `offboard.rs:398` changed by exactly its one call line (`git diff 2d9f8337..HEAD -- crates/aethelgard-ir/src/offboard.rs`: 1 line out, 1 in) · ruled item 3 · none · none.
- **F13.** **What `reserved_pins` gets for a part no family holds: ruled (β), 08:40Z.** Built first as one helper, `engine_family` (`263f4e17`), with the question open on the bus since 07:54Z; on the ruling, the helper was removed and `family::of(&spec.mcu.part).unwrap_or(Family::H7)` written at each of the three callers with the ruled comment (`dcb84c14`). The library admits a synthetic part (`ir/tests/solve.rs`'s `TEST_PART`, 36 tests; the in-crate tests' `"T"`), and only the CLI refuses a part by name, before any solve, so (β) is today's behaviour (byte list, allspecs and refusals byte-identical at `11d2a902`, after it). Pinned by `ir/tests/solve.rs` `a_part_with_no_family_gets_exactly_the_h7s_reserved_pins`: of seven candidate pins, a hand pin on `TEST_PART` is refused as `ReservedPin` exactly when `reserved_pins(Family::H7, hse)` holds it, with no HSE and with a crystal. A mutant that gives a part no family holds no reserved pins (M27) fails it · `solve.rs` `all_reserved`, `reserved_refusal`; `offboard.rs` `validate` · limit · F18 · none.
- **F14.** **Every `Family::H7` arm is a ratchet token line** (`H7` matches `places.sh`'s `h7[0-9a-z]*`). Routing the gates through `Family` raised four keys over the step-0 prototype (`fn generate` 13 → 15, `fn named` 0 → 1, `fn pin_table` 1 → 2, `fn reserved_pins` 7 → 9) and added one (`fn engine_family`, 2). The baseline was taken after the gates, as step 4 says, so the ratchet passes; but M2's second arm at each gate will rise each key again and need `AET_RUL23_WRITE=1`, a reviewed baseline rewrite · `tests/rul23-baseline.tsv` · limit · either accept that a family's arm is reviewed by a baseline rewrite (the ratchet's purpose), or exclude `Family::<variant>` from the token match · architect, before M2.
- **F15.** **Mutants: 36 of 37 killed** (`spike/5102/mutants.py`, `out/mutants.txt`, each kill with the tests that failed, every file restored and touched; M1–M35 run at `11d2a902`; F21's M36 and M37, with M14 and M15 again, at `88a33362`; after the merge, M3–M6, whose kill suites it touched (the CLI's and svd-hal's), at `40336d37`, all killed): every gate arm (accept another part; refuse as another kind), `family.rs`'s mapping both ways, the CLI's call, `reserved_pins`' HSE pins and the ruled default (M27), 7 of the ratchet's rules and 17 of the guard's. M11 and M25 also print a compiler warning (an unused binding) in their test column; their named tests fail. The survivor, M7 (hwdef's `None` arm reading `mcu_row` instead of refusing), is **equivalent**: no part outside the family has an `mcu` row in the held data, so `mcu_row` refuses with the same `UnknownMcu`. It was predicted at step 0. A test cannot tell the two apart without a held row for a non-family part · `hwdef/src/lib.rs` `generate` · limit · none · none.
- **F16.** **The ceiling** (~2,500), counted by `process.md` as amended in #525 (main `1d0a6d39`: "code and tests … Reported beside it but not counted: generated fixtures that a test regenerates and compares …, evidence logs …, held data files, and the work order's required records"): **2,342 changed lines of code and tests**, under it: 1,918 in `crates/` and 424 of `spike/5102/` scripts. Beside it: the ratchet's generated baseline 941, the sidecar (held data) 106, the measured outputs and records under `spike/5102/out/`, `STEP0.md`, `PREDICTIONS.md` and this file 3,753. I posted on the bus at 08:26Z, before #525, that the change was past the ceiling if the baseline counted; by #525 it does not. Accepted at 2,342 (09:30Z). F21's ruled fall check and its plant then added 59, so **2,401** at `40336d37` (1,975 in `crates/`, 426 of scripts), still under it · `git diff --shortstat origin/main HEAD -- crates ':!crates/aethelgard-ir/data/pages.tsv' ':!crates/aethelgard-ir/tests/rul23-baseline.tsv'`, and `-- 'spike/5102/*.sh' 'spike/5102/*.py' 'spike/5102/*.rs' spike/5102/proto` · cost · none · none.
- **F17.** **Deferred by R3: the twin's `guard.rs` arm** (`crates/aethelgard-twin/src/guard.rs:239-246`, C5's package match, `"STM32H753ZITx" => "LQFP144"`). `AET-WO-4420` stage B had not merged at the last commit (no stage-B branch on `origin`). Proposed §7.1 row: *"The twin's C5 package match (`twin/src/guard.rs:239-246`) through `family::of`, M1's last gate | `5102` F17, R3 | after `AET-WO-4420` stage B merges: its next stage, or a one-gate work order"* · backlog · as the row says · architect (the row's owner).
- **F18.** **M2: the three `unwrap_or(Family::H7)` sites become a refusal when a second family exists** (ruled 08:40Z), by path:line at `dcb84c14`:
  - `crates/aethelgard-ir/src/solve.rs:53` (`all_reserved`);
  - `crates/aethelgard-ir/src/solve.rs:64` (`reserved_refusal`);
  - `crates/aethelgard-ir/src/offboard.rs:401` (`validate`, the call at `:398`).

  M2 also teaches the ratchet the token F20 names, a register address with Rust's digit separator (`0x5802_0400`, `cli/src/anchor.rs:553`), in `places.sh`'s `TOK` and the ratchet together, with the baseline rewrite that follows (ruled 09:30Z).

  The ratchet counts each as token lines (`Family::H7`, and "H7" in the comment), so the baseline holds them, but it cannot tell a default from an arm: this list is the record. With a second family, `Specification::validate`'s contract (`lib.rs:3452`) must say which refusal a part no family holds meets, and the 36 `TEST_PART` tests and the in-crate `"T"` move to a held part or a test family · backlog · as ruled · the M2 work order's author (architect).
- **F19.** `/scratch` was at 96% (19 GiB free of 469) during the build, and at 100% (1.3 GiB free) about 08:55Z. I removed my own base worktree and this tree's `target/debug/incremental` (13.6 GiB together) and posted it; after the 09:15Z prune it had 335 GiB free (09:30Z). This work order's `target/` is 26 GiB. The base worktree was made again at `6d32730b` for the proofs after the merge (F26) and removed · `df -h /scratch`, `du -sh` · cost · none from this work order · the forge architect (FUR-WO-1123: cleanup there is theirs).

### Exit gate, measured

| Clause | Command | Result |
|---|---|---|
| `INV-08`: every verdict, `boards/*`, `fab/*` byte-identical | `spike/5102/bytelist.sh <binary> <dir>`, a base worktree's binary then this branch's, `cmp` | identical: 55 exit codes, 141 output files (solve, emit, generate, generate hwdef, check speeds over every `examples/*.json` and solve fixture), 180 committed blobs. First `2d9f8337` against a clean build at `11d2a902`; after the merge (F26), main `6d32730b` against `40336d37` (`out/bytelist-{base,after}.txt`, those two) |
| refusals unchanged | `spike/5102/refusals.sh` (64 rows: 8 part strings × 8 entries), and `spike/5102/allspecs.sh` (228 rows: every committed spec and fixture as committed, with `STM32H743ZITx` and with `TEST_PART`, through `validate` and `solve`), base binary against head | byte-identical, both, at `11d2a902` (and at each gate's commit before it) against `2d9f8337`, and at `40336d37` against main `6d32730b`; the refusals at `40336d37` also equal `out/refusals-base.tsv` (`2d9f8337`) |
| each gate arm's mutant killed; `family.rs`'s mapping | `spike/5102/mutants.py` | 36/37; M7 equivalent (F15) |
| the ratchet's three plants fail | `cargo test -p aethelgard-ir --test rul23_ratchet` | a new item, a raised item (`fn reserved_pins`), a new file: each fails, on a copy under `CARGO_TARGET_TMPDIR`; and (F21, ruled) a key that falls and one that vanishes, unrewritten |
| the guard fails on a removed row, a vanished id, an empty page, a planted page-less citation | `cargo test -p aethelgard-ir --test pages` | each fails; also a `?` rise, a `?` with no document, a wrong document's sha256 |
| the sweep's count | `cargo test -p aethelgard-ir --test versions` | 38 |
| `ci/prepush.sh` on Furnace after merging main; full CI | `bash ci/prepush.sh` at `ef50c3b7` (base `6d32730b`, main at the time), 10:45Z–14:13Z; full CI on the PR | prepush: "every step passed": route and the five `ci/test-*.sh` on the host, then in the image: fmt, the three clippy runs, the shard plan, the 16 tools-only CLI rows the change runs, and `ci/gates.sh run`. Only this file changed after it. Full CI: the PR's run, posted on the bus with READY |

### The ratchet

- **Scope:** every `.rs` under `crates/*/src`, less `tests.rs`, `test.rs`, `tests/` directories and `aethelgard-ir/src/family.rs` (the family place). **Tokens:** `places.sh`'s `TOK`, by hand (no regex crate, no new dependency): the hand matcher equals `rg -i -e "$TOK"` on **every one of the 4,262 token lines** in scope (`spike/5102/proof.sh`, `out/matcher-proof.txt`). **Spans:** `5101`'s `items.py` rule (F6). **Key:** the parent chain with `#n` for repeats, no line numbers, so a move inside a file is no change. Fails on any difference (F21, ruled 09:30Z): a rise or a new key, and a fall or a vanished key, which prints "lower than the baseline: rewrite it with AET_RUL23_WRITE=1 and commit"; `AET_RUL23_WRITE=1` rewrites the baseline.
- Baseline: 940 keys, taken after every gate (3,329 token lines at `0d404637`); 3,337 after the ruled default (`dcb84c14`), 3,338 after main's #519 (F26).
- Adversarial attacks, each a test: a token in a string literal and in a comment counts; one in a nested `fn` counts to its `fn`; one in a `#[cfg(test)]` module does not count; one in a new file is a new key.

### The page guard

- **Finder,** by hand: every JSON object with a string `document` in `data/{parts,power-parts,output-speeds,radio-parts}.json` whose text has no `p. N`/`pp. N`; every non-test IR `const`/`static` whose `///` block names a document (`1219`'s `DOC`) with no page. **Must-exist:** every sidecar id still names a citation (so the 22 class-chosen `H:` ids are kept).
- **Sidecar** `crates/aethelgard-ir/data/pages.tsv`, 105 rows: `5101`'s 98 (`spike/5101/citations.tsv`), the stale W25Q64JV 9.2 row moved to its held page (p. 59, `parts.json`) and its id to the row's current section, and 7 `?` rows each naming its document. sha256s from the held tables' own fields and `~/.cache/aet-1211/ds/SHA256SUMS` (DS12117 Rev 10, RM0433 Rev 9); 8 rows' documents have no held hash (`?`). Built by `spike/5102/sidecar.py`. No page was answered from memory.
- `UNRESOLVED = 7`: more `?` rows fail; fewer pass and print. Seven, not the nine posted at step 0: two finder hits were consts in `#[cfg(test)]` (`H:bench:VDD`, `H:solve:BOARD`), which the sidecar no longer lists (accepted 09:30Z).

### Adversarial pass

Run by me against the work order's list, and by a fresh read-only reviewer over `2d9f8337..HEAD` (it ran nothing; its claims were checked at source before any is stated here).

**The work order's attacks, each a test that passes:**

| Attack | Test |
|---|---|
| a part string differing in case, by a trailing space or a suffix; the H743 | `ir/tests/family.rs` (11 near-misses map to `None`); each gate's test above with H743, `ZITX`/`ZITxx`, a trailing space; the CLI's `validate_cli` with the exact text, no path |
| a solved topology whose `mcu` differs from the spec's part | eda: `a_part_with_no_family_is_not_drawn` (an H753 spec with an H743-named table); pincheck's existing `PartMismatch` tests; `check pinout` measured (F4) |
| a gate reached without `validate` | F11's four library-level tests |
| the ratchet: a token in a string literal, a comment, a nested `fn`, a `#[cfg(test)]` module, a new file | `rul23_ratchet.rs`'s unit tests and plants |
| the guard: a sidecar row with a page for the wrong document | `a_row_with_a_page_for_the_wrong_document_fails` (an RM0433 row with DS12117's sha256; a row resolved in its own table's document with another sha256) |

**The reviewer found no behaviour change at any gate.** It found gaps, which were closed in the guard and the ratchet where cheap and inside the fence (each with a plant in `the_adversarial_plants_fail` and a mutant), or are rows here:

- **Closed:**
  - a page-less citation whose nested child names a page read as paged (`has_page` over the whole object): it now reads the citation's own fields;
  - one sidecar id could cover any number of new page-less citations sharing a document and a 60-character section prefix: it now fails when one id holds two different texts (the 6 repeated `CHIBIOS_HAL_LLD_TYPE1` ids are one text each, repeated on several rows, and pass);
  - a sidecar row stayed valid after its citation gained a page: a row whose citation names its own page must name that page (the W25Q64JV 9.2 row, kept with p. 59 as ruled, passes);
  - a `document` that is not a string was skipped: it is now a finder hit;
  - a sidecar page that is neither a page, `?` nor `5101`'s `not held data (V)` (one row, `H:power:BATTERY_NET`) passed: it now fails;
  - `static mut`, a plain `//` citation above a const, and a const whose line ends in a comment were missed;
  - the ratchet named an item after `->` in a bound (`impl<F: Fn() -> u8>`): no committed key moved by the fix;
  - `AET_RUL23_WRITE` set to anything (even `0`) rewrote the baseline: now `1` exactly. No test can kill that mutant (tests run without the variable), so it is not counted among the mutants.
- **F20.** **The ratchet inherits `places.sh`'s `TOK`, and its blind spots:** a register address with Rust's digit separator (`0x5802_0400`, `cli/src/anchor.rs:553`) is not `0x5` plus seven hex digits; a token inside a longer identifier (`rcc_cr`) is not a whole run; ST document ids other than `TOK`'s are not tokens · `tests/rul23/mod.rs` `is_token` · limit · widen `TOK` once, in `places.sh` and the ratchet together (an underscore-separated address; prefix tokens), and rewrite the baseline in that work order · architect.
- **F21.** **The ratchet capped each key, not the tree:** a fall passed and printed, and nothing lowered the baseline, so shrinking an item and later adding an ST fact back under the same key passed with no baseline change; deleting an earlier `impl` renumbers later `#n` keys onto old ones the same way · `rul23_ratchet.rs` · limit · **ruled 09:30Z: fail on any difference; built** (`88a33362`): `judge` fails on a fall or a vanished key with the ruled text; plant `a_key_that_falls_unrewritten_fails` (`fn reserved_pins` 9 → 8, then `const RESERVED_PINS` to 0, on a copy); mutants M36 (a fall passes) and M37 (a vanished key is ignored), both killed by it · none further.
- **F22.** **The ratchet's scope is by path:** `tests.rs`, `test.rs` and `tests/` directories are skipped by name, not by `#[cfg(test)]`; `boards/*/src`, `bridge/` and `build.rs` files, `#[path]` modules outside `src`, and ST facts in data files (`include_str!`, `data/*.json`) are not read · `tests/rul23/mod.rs` `sources` · limit · the held data is the page guard's and `1219`'s; widen the scope to `boards/` and `bridge/` if `RUL-23` is meant to cover them · architect.
- **F23.** **The page guard's remaining limits:** it reads four tables (`TABLES`) and only the key `document`; one page anywhere in a source item's doc block satisfies every document it names (`H:serial:LPUART`'s block cites RM0433 and DS12117, each with its own page today); it reads the IR's top-level `src/*.rs` alone; two consts of one name in different `impl` blocks share an `H:` id · `tests/pages.rs` · limit · none now; a new held table is added to `TABLES` by the work order that adds it · architect.
- **Nits, no row:** `reserved_pins`' public signature changed (ruled (i); only tests call it outside the IR). In hwdef, a part with no family now meets `UnknownMcu` before `power_parts::table()` is read, where a failing table would have given `PartsTable`; the table is embedded, and does not fail.

- **F26.** **The merge of main `6d32730b`** (#519, #526, #528, #529; merge commit `2a3fc8ae`) moved one ratchet key: #519's TXTFC comment in `cli/src/ledger.rs` `fn table` (96 → 97 token lines). #519 merged before the ratchet existed, so the baseline was rewritten for it with `AET_RUL23_WRITE=1` (`40336d37`), one line, and no other key moved. The same comment cites "RM0433 Rev 9 §50.4.11" with no page; the guard does not see it, being a comment in a CLI `fn` body (F23's scope). Rerun after the merge: the ratchet and the guard (10 and 9 pass), the byte list, allspecs and refusals against a fresh base at `6d32730b` (identical, the exit-gate table) · `git diff 2a3fc8ae~1 40336d37 -- crates/aethelgard-ir/tests/rul23-baseline.tsv` · limit · none · none.
- **F27.** **Two CLI tool tests fail on this host as `forge`, by the code, not the change:** `supply_four_layer_tier1` `a_placed_power_ground_is_read_from_the_copper_and_written` stops at `ToolMissing` (`kicad-cli` is not on Furnace's PATH), and `battery_sag_tier1` `sentinel_03_s_scenarios_…` clears the environment (`env_clear`, `PATH=""`), so as a non-root user `scratch_base` refuses with `ScratchUnsafe` ("neither TMPDIR nor an absolute HOME is set") before the `ToolMissing` it expects; as root (a container), `ROOT_SCRATCH` is used. Neither path reads a part. In the image, under `ci/prepush.sh` at `ef50c3b7`, both pass: `battery_sag_tier1` 3 of 3, `supply_four_layer_tier1` 9 of 9 · `~/.cache/aet-5102/cli-fails.txt` · limit · none from this work order · none.

### Reduction pass

Run by a fresh read-only reviewer over the diff's `crates/` (the four questions), then checked at source.

`Reduction pass (diff): −5 lines · 0 duplicates removed · 1 dead path removed (the unread Row.method field) · 1 redundant allow removed · 0 protected kept · 2 findings below`

- **Removed:** `tests/pages.rs`'s unread `Row.method` field (the column stays, pinned by the header and the five-column assert), and its own `#![allow(dead_code)]` (clippy clean without it).
- **Considered and kept:**
  - the `PART` constants: every one still has readers (svd-hal `lib.rs:21`, read by `build()`'s SVD check, a different job from the gate; pincheck `lib.rs:26`, read by its message, by `pinout.rs:107` and by its tests). A shared `family::H7_PART` would remove copies of the string but no lines;
  - svd-hal's near-miss loop in `an_unknown_part_is_refused`: the reviewer would cut it as duplicating `ir/tests/family.rs`; kept, because the work order's attack list asks each gate to be attacked with them, and the gate's mutants are killed by it;
  - pincheck's `match` as an `if is_none()`: the same refusal and two lines fewer, but it loses the compiler's exhaustiveness check when a second variant lands, which is the dispatcher's point;
  - hwdef's `None` arm, the CLI's `mcu_family` returning a `Family` the caller drops, `FAMILY_PLACES` as an array: none is smaller another way.
- **F24.** hwdef's `ap.series != "STM32H7xx"` (`UnsupportedSeries`) is unreachable now that the family gate and `mcu_row` admit only the H753 (F2 measured it unreachable from the CLI at the base) · `hwdef/src/lib.rs` · backlog (outside the fence: the check predates this work order) · remove it, or make it M2's second arm's check · architect, at M2.
- **F25.** The part string has four homes: `family.rs`, svd-hal's and pincheck's `PART`, and eda's `known: "STM32H753ZITx"` · as listed · backlog · M2 reads them through one family table · architect, at M2.

### Costs

- **Lines:** F16.
- **Test time, local** (Furnace, 6 threads): `rul23_ratchet` 2.5 s, `pages` 0.4 s, `family` < 0.1 s; `ci/prepush.sh` 3 h 28 min on Furnace. CI: the PR's run, on the bus with READY.
- **Disk:** F19.
