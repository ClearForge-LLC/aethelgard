# AET-WO-5102: M1, the `Family` dispatcher with one arm (the H7's), every part gate routed through it. Then the `RUL-23` ratchet, counting by span, and `1219` F1's page guard as a test

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** `main` at the merge of the docs PR that adds this file. Pin its sha in the FEEDBACK's first line.
**Branch:** `wo/aet-5102-family-m1`.
**Author:** Claude (architect) · **Builder:** `aet5100`, which holds `5100`'s and `5101`'s classes and tools. Strong tier, with a full adversarial pass and a reduction pass.
**Phase:** P5's first module (`spike/5100/BOUNDARY.md` §3, order 1). It is built in P4, before P5's trigger, because it moves no verdict.
**Written and ordered 2026-12-25.**
**Cadence:** step 0 measures first and posts its tables on the bus. Then the build goes straight on, ending in **one PR**. Step 0 stops only where an item below says so (architect, 2026-12-25T06:45Z).

## The owner's direction

Scotty, 2026-12-25: more builders at once, and larger chunks per builder, each ending in ONE PR, so that one CI pass covers more work. Quality is not traded for it. This work order keeps its adversarial pass, its reduction pass, its mutants and the CI gate. It is sized to that direction: it closes four §7.1 rows in one PR.

## Session, bus and the builders beside you

- **Your session is `aet5100`.** Your bus file is `~/.cache/aet-bus/aet5100.md`. Notes for the architect go to `~/.cache/aet-bus/architect.md`, one dated block each, and every stop is a note there. Read your bus file at every stop and before the PR. A ruling that comes back on the bus is quoted into your FEEDBACK (`docs/process.md` §3).
- **Running beside you, and whose files you never write:**
  - Aethelgard: `aet3310` (PR #519), `aet4415`, `aet4419` (`AET-WO-4420`), `aet1325` (`AET-WO-1325`, the envelope), and the other new builders (the slice C spike and verify-honesty);
  - Tviburi: `tvi1300d`, `tvi1311`, `tvi1312`, `tvi1313`;
  - Farfield: `far1107`, `far2100`, `far1111`.
- **Shared, pre-ruled (architect, 2026-12-25): `crates/aethelgard-ir/src/lib.rs`**, `IrValidationError` (:1595) and `Specification::validate` (:3459), with `AET-WO-1325` and `AET-WO-4425`. **This sharing is not a stop.**
  - Each builder only appends its own new variants and its own checks. Nobody edits another's lines.
  - Whoever merges second rebases, makes `AET-WO-4425`'s exhaustive match on `IrValidationError` compile, and adds a plant for each of their variants to `4425`'s enumeration test.
- **Furnace:**
  - every heavy command runs under `capped-run` at `nice -n 10`;
  - one container of yours at a time, under the suite lock (`flock -o ~/.cache/aet-architect/full-suite.lock`, never plain `flock`);
  - start no container while the host has less than 16 GiB available;
  - scratch goes in `~/.cache/aet-5102/`.

## The architect's rulings (2026-12-25)

- **(R1) M1 moves out of `4500` into this work order.** This re-rules:
  - `AET-WO-5100.FEEDBACK.md:153` (Q7: "M1 … yes, into `4500`");
  - its roadmap amendment at `:143` ("M1's one arm lands in `4500`").

  The reason: `4500` is blocked, and M1 moves no verdict. The architect moves `roadmap.md:1588`'s owner, and `:1590`'s ("a CI work order after M1 lands"), to this work order in the docs PR that adds this file.
- **(R2) Page citations go in a sidecar data file, never in `source` strings.** So FAB-NOTES does not move, and nothing collides with `aet4415`.
- **(R3) The twin's `guard.rs` arm comes last,** and only after `AET-WO-4420` stage B has merged. If it has not merged when you reach that commit, the arm is left out, and FEEDBACK states it as a follow-up with its §7.1 row.

## Why now

- **`roadmap.md:1588`:** M1, the `Family` dispatcher with one arm, the H7's. The part is decided once at `validate`, and every gate is routed through it. It moves no verdict. `R11` is narrowed to allow exactly this (`5100` Q4, `AET-WO-5100.FEEDBACK.md:142`).
- **`roadmap.md:1590`:** a CI ratchet on ST tokens in the neutral modules, checking `RUL-23`. It counts items by span (`5101` Q4, F7, `AET-WO-5101.FEEDBACK.md:105-115`). Until it exists, review checks `RUL-23` by hand.
- **`roadmap.md:1352`:** the held tables and the IR's source constants cite documents without pages (26 source items and 63 row citations, `1219` F1, `AET-WO-1219.FEEDBACK.md:248`). The guard lives only in the spike.
- **`roadmap.md:1351`:** the IR's specification sweep does not read `crates/aethelgard-cli/tests/fixtures/solve/*.json`.
  - **Corrected here:** the sweep is `current_specifications()` in `crates/aethelgard-ir/tests/versions.rs:201-207`, not `versions::current_specifications()`.
  - The four fixtures are at version 37 at `de3c4adb`, not 27, so the row's "30 → 34" must be measured again.

## Grounds

- **`spike/5100/BOUNDARY.md`:**
  - §2 M1 (the gates);
  - §3 (the order);
  - §4 (the rule, now `RUL-23`).
- **The rulings:**
  - `AET-WO-5100.FEEDBACK.md:140-156` (Q4's narrowing, Q7);
  - `AET-WO-5101.md` Amendment 1 (Q1–Q4).
- **The tools:**
  - `spike/5100/places.sh` (the token pattern, and the item spans);
  - `spike/5101/items.py` (counting by span);
  - `spike/1219/citations.tsv` and `spike/5101/citations.tsv` (the resolved pages).
- **Invariants:**
  - `INV-06`;
  - `INV-08` (every committed verdict byte-identical: this work order adds a family's dispatcher and must move nothing).
- **Rulings:**
  - `RUL-01` and `RUL-16`;
  - `RUL-08` as read 2026-12-25 (one part string held, every other refused by name);
  - `RUL-12` (the ratchet and the guard are Rust tests, not ports run from bash or Python);
  - `RUL-23` (1)–(4).
- **AGENTS.md:** a test that reads a repository file lives in `tests/`, reads it at run time, and is excluded from the package (`AET-WO-4423` F44).

> **What this is.**
> - **`crates/aethelgard-ir/src/family.rs`:**
>   - a `Family` enum with one variant, `H7`;
>   - one function that maps a part string to it, or to a refusal;
>   - `validate` calls it once.
>
>   It holds no trait, no second arm and no neutral type beyond the enum (`R11` narrowed, `AET-WO-5100.FEEDBACK.md:142`).
> - **Every part gate becomes a `match` on `Family`,** with the H7 arm being today's code in place. These are the gates in `BOUNDARY.md` §2 M1, at `de3c4adb`:
>   - `crates/aethelgard-svd-hal/src/lib.rs:66-72` (`pin_table`'s `UnknownPart`);
>   - `crates/aethelgard-hwdef/src/lib.rs:480` (`generate`'s call to `mcu_row`, defined at :463);
>   - `crates/aethelgard-pincheck/src/lib.rs:483-487` (`named`'s `UnsupportedPart`; `BOUNDARY.md` cites :488 at `2e92efa3`);
>   - `crates/aethelgard-ir/src/solve.rs:21-35` (`RESERVED_PINS` and `reserved_pins`);
>   - last, by (R3): `crates/aethelgard-twin/src/guard.rs:239-246` (C5's package match; `BOUNDARY.md` cites :245-251).
>
>   **No item moves into a family module.** Moving an existing item is extraction, and waits for a second family (`RUL-23` (1)).
> - **The ratchet:** a tier-1 test that reads the source at run time. It counts ST-token items by span in the neutral modules, against a committed baseline, and fails when an item gains a token or a new item holds one.
> - **The page guard:** a tier-1 test, with the sidecar of pages (R2).
> - **The sweep's one line** (`1351`).
>
> It is NOT:
> - a second family, a trait, or any of M2–M5;
> - accepting the H743's part string (its own §7.1 row);
> - `offboard.rs`;
> - any change to a refusal's kind, text or exit code that step 0 did not list and the architect did not rule.

## Step 0: measure first, then post

Commit `spike/5102/PREDICTIONS.md` **before** any measurement. Then measure on the base, and post one table per item, with a build plan, on the bus.

1. **Every part gate at the base,** not only `BOUNDARY.md`'s list. Use `rg` on Furnace for the part string and for every compare against a `PART` constant, in non-test code.
   - At `de3c4adb` there is at least one more: `crates/aethelgard-eda/src/schematic.rs:1682` (`spec.mcu.part != "STM32H753ZITx"`).
   - For each gate, give: its refusal kind, its message, its exit code, and the tests that pin each.
   - **Ruled (architect, 2026-12-25T06:45Z):** `schematic.rs:1682` is in this work order, as a fifth site. Touch only that gate's comparison in `schematic.rs`, because `AET-WO-1325` appends `EmitError` variants in the same file.
   - Any other gate found outside these five sites is the architect's to add or leave. List it, and stop.
2. **Where an unknown part is refused today,** for each entry: `validate`, `solve`, `generate`, `emit`, `check pinout` and the twin. Say whether deciding the family at `validate` changes any refusal's kind, text, exit code, or which refusal comes first. **If anything changes, stop with the options.**
3. **`reserved_pins`' callers.** Routing it through `Family` changes its signature. List every caller, and say whether any output moves.
4. **The ratchet's design:**
   - its scope: every non-test item in `crates/*/src`, less `aethelgard_ir::family`, or narrower, with the reason;
   - its token pattern (`places.sh`'s `TOK`);
   - how it finds an item's span without `rg` or Python (`items.py` is the reference);
   - its baseline count at the base, against `5100`'s and `5101`'s place counts;
   - whether it needs a new dependency (a regex crate, say). **A new dependency is a stop.** Prefer matching by hand.
5. **The page guard's design:**
   - how the test finds every document citation without `1219`'s Python reader;
   - the predicted count against `1219`'s 26 source items and 63 row citations, and `5101`'s nine added rows;
   - the sidecar's path and columns (id, document with its sha256, page, method), carried from `spike/1219/citations.tsv` and `spike/5101/citations.tsv`.
   - A citation added since, with no held page, is `?` with the document named. **Never answer from memory.**
   - The default path is `crates/aethelgard-ir/data/pages.tsv`, beside the tables it cites. If a packaging or route check refuses a data file that no code reads, use `crates/aethelgard-ir/tests/data/pages.tsv`, and say so.
6. **`1351`:** the sweep's count before and after the one line, and whether any of the four fixtures fails a check the sweep runs.
7. **`AET-WO-4420` stage B:** merged or not, with its PR and sha.

## The build, after the ruling: each item one commit, one PR

1. **`1351`:** the solve fixtures join `current_specifications()`.
2. **`family.rs`,** and the one call in `validate`.
3. **The gates, one commit each:** `svd-hal`, `hwdef`, `pincheck`, `solve`, then any gate step 0's ruling added.
4. **The ratchet,** with its baseline taken after step 3. **Ruled (architect, 2026-12-25):** the part strings stay where they are. No item moves into `family.rs`, so routing the gates does not change the baseline.
5. **The page guard and the sidecar.**
6. **The twin's `guard.rs` arm,** only if `AET-WO-4420` stage B has merged (R3). Otherwise FEEDBACK states it as a follow-up with its §7.1 row.

**The ceiling.** About 2,500 changed lines, the sidecar's rows not counted. If you pass it, say so on the bus before you go on.

## Exit gate

- **Every verdict, `boards/*` and `fab/*` file is byte-identical,** by the sha256 list before and after (`INV-08`). Every refusal keeps its kind, text and exit code, unless step 0's ruling named the change.
- **Each gate's arm, mutated, is killed.** Mutate each `match` arm (accept a second part string, or return the wrong refusal), and a test must fail. Do the same for `family.rs`'s mapping.
- **The ratchet fails on a planted ST token in a neutral module.** The test runs the ratchet's function on a temporary copy of the tree with the plant, so the committed tree is never edited. A second plant is a new item holding a token. A third raises an existing item's count.
- **The page guard fails** on a removed sidecar row, on a row whose id no longer exists, on a row with no page, and on a plant of a new document citation with no page and no sidecar row, which the finder must catch.
- **The sweep's count** is the one step 0 measured.
- **`bash ci/prepush.sh` passes on Furnace, and full CI is green** on the PR's head.

## Fences

- **Fence:**
  - `crates/aethelgard-ir/src/family.rs`, and in `lib.rs` its module line, its call in `validate`, and any refusal variant step 0's ruling allows;
  - **only the gate sites listed above**, plus any that step 0's ruling adds, and the tests in each crate that pin those gates;
  - `crates/aethelgard-ir/tests/versions.rs:201-207` (`1351`'s one line);
  - the ratchet and the page guard as `crates/aethelgard-ir/tests/` targets, their baseline and the sidecar, and `crates/aethelgard-ir/Cargo.toml`'s `exclude` line for them only;
  - `spike/5102/` and `docs/work-orders/AET-WO-5102*`.
- **Not the fence:**
  - `crates/aethelgard-ir/src/offboard.rs`;
  - **PR #519's fence:**
    - svd-hal `board.rs` and `board/ledger.rs`;
    - the cli's `fab.rs`, `ledger.rs`, `rebind.rs` and `verify.rs`;
    - `boards/sentinel-01*` and `fab/sentinel-01-bench`;
  - **`AET-WO-4420`'s fence:**
    - tool pins;
    - the verdict and trace writers;
    - `container/`, `ci/` and the workflows;
  - **`AET-WO-1325`'s fence:** eda `pcb.rs`, `route*.rs`, `fab.rs`, `strict.rs`, and `envelope.rs`;
  - **`aet4415`'s files:** `examples/*.json`, FAB-NOTES and rebind;
  - the steering documents, `README.md`, the licences and `docs/inputs/**`. A finding about one goes in FEEDBACK.
- **Read anything,** other builders' remote branches included. Never write them.

## Adversarial pass, full

Attack your own change before the PR:
- a part string that differs only in case, a trailing space, or a suffix (`STM32H753ZITx ` and `STM32H753ZITX`);
- the H743's part string, which must still be refused by name (`RUL-08`);
- a solved topology whose `mcu` differs from the specification's part;
- a gate reached without `validate`: a library caller of `pin_table`, `generate` or `named`;
- for the ratchet:
  - an ST token in a string literal;
  - one in a comment;
  - one in a nested function;
  - one in a `#[cfg(test)]` module, which must not count;
  - one in a file new since the baseline;
- for the guard, a sidecar row with a page for the wrong document.

Each attack is a test that passes, or a finding in FEEDBACK.

**Mutants.** For each guard this work order adds, a deliberate mutation of that guard must make a test fail. Report the count killed, and name any survivor: a surviving mutant is a missing test.

## Reduction pass

After the adversarial pass, remove what the change does not need:
- compares the dispatcher made dead;
- `PART` constants left with no reader;
- comments that restate code;
- tests that pin nothing.

A reduction must not weaken a gate or move a refusal's text. Report what was removed, and what was considered and kept.

## Push rules

- `git` and `gh` on Furnace are read-only. Write only through `~/bin/gh-write`, on your own branch.
- For each push: mint a token, put it in a file with mode 0600, push with `~/bin/gh-write`, then revoke the token. No token is ever written in an argument, an environment variable, a log or the repository.
- **One PR, left unmerged.** Write its title and body to `~/.cache/aet-5102/pr-title-body.md`. **Builders never merge.**
- Merge `main` before the PR, and run `bash ci/prepush.sh` on Furnace after the merge.

## FEEDBACK

Write `docs/work-orders/AET-WO-5102.FEEDBACK.md`, with one section for step 0 and one for the build. Number the findings `F1`, `F2`, … across both. Write each as **finding · where · type (defect, limit, cost, process, backlog) · recommendation · decision needed, and from whom.** It records:
- every measurement, with the command that reproduces it;
- every failed prediction;
- the cost (lines, CI time, disk);
- each ruling relied on, quoted or cited (R1–R3 and step 0's);
- what was deferred, and to which §7.1 row (R3's arm, if it is left out).

## Flag-and-stop conditions

- **A verdict, board or fab file moves a byte,** or a refusal changes its kind, text or exit code without a ruling.
- **A gate outside the listed sites,** or the build needing a file outside the fence.
- **The ratchet or the guard needing a new dependency.**
- **A place where the H7 assumption is a correctness bug today,** not only a portability cost. Name it and stop.
- **A measured value the predictions did not state.**
