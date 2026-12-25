# AET-WO-3311: The Nucleo bench, second kit. Sentinel-01's package ELF on silicon before its boards, the rows that can change a bench decision first, the kit's rows held to the generator by a tier-1 test, and `3310`'s silicon results recorded

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** `main` at the merge of the docs PR that adds this file (written against `67c22bcb`). Pin its sha in the FEEDBACK's first line.
**Branch:** `wo/aet-3311-second-kit`.
**Author:** Claude (architect) · **Builder:** `aet3310`, strong tier, with a full adversarial pass and a reduction pass.
**Phase:** P3's bench clause (`3302`, `3304`, and Sentinel-01's `BENCH.md`), and the audit's evidence row (`roadmap.md:1576`).
**Cadence:** step 0 measures first, commits its predictions, and posts its tables on the bus. Step 0 **stops for a ruling once**, at item 2 (which of `BENCH.md`'s predictions count on a Nucleo), because that reads a prediction written for another board. Item 6 stops only if its condition holds. Every other step-0 item is posted, and the build goes on. The build ends in **one PR**.

## The owner's direction

Scotty, 2026-12-25: larger chunks per builder, each ending in ONE PR, so one CI pass covers more. Quality is not traded for it: predictions first, an adversarial pass, a reduction pass, a killed mutant for every new guard, and the full CI gate. Scotty, 2026-12-24 (`AET-WO-3310.md:7`): only what physically needs his hands waits for him.

This work order is sized to what is ready and outside every open fence today. It closes or narrows three §7.1 rows and the kit's three carried items.

## Session, bus and the builders beside you

- **Your session is `aet3310`,** continuing. Your bus file is `~/.cache/aet-bus/aet3310.md`. Notes for the architect go to `~/.cache/aet-bus/architect.md`. Quote every ruling that comes back into your FEEDBACK (`docs/process.md` §3).
- **Running beside you, whose files you never write:** `aet1325` (`AET-WO-1325`), `aet5100` (`AET-WO-5102`), `aetver` (`AET-WO-4425`), `aetslc` (`AET-WO-2315`), `aet4419` (`AET-WO-4420`, slice H), and `aet4415` (the TXTFC spec-text follow-up, `AET-WO-3310b`, `roadmap.md:1594`). Tviburi's and Farfield's builders share Furnace.
- **Builders don't reach `t9o777`** (`AET-WO-3310.md:21`). Everything that touches silicon is a kit the architect copies there and runs. **You do not run silicon yourself.**
- **Furnace:** every container through `~/bin/capped-run` at `nice -n 10`, one at a time, heavy runs under `flock -o ~/.cache/aet-architect/full-suite.lock`; no container while the host has less than 16 GiB available. Scratch is `~/.cache/aet-3311/`.

## Why now

- **Sentinel-01's package ELF has never run on silicon.** It is `fab/sentinel-01-bench/package/sentinel-01-bench.elf`, sha256 `f309534a…fedb` (`fab/sentinel-01-bench/package/MANIFEST.json:76`, `fab/sentinel-01-bench/BENCH.md:5`).
  - `BENCH.md` B10 already runs this ELF on the Nucleo (`fab/sentinel-01-bench/BENCH.md:400`: "a NUCLEO-H753ZI, as `3302`, with the package ELF"), so the sheet's author treats the Nucleo as a host for it.
  - Its register image (`BENCH.md` B2, `:151-240`) includes each I2C controller's `TIMINGR`, whose exact word "is the generator's" (`:165`). Read back on silicon before the boards arrive, a disagreement changes the Sentinel-01 bench plan while it is still cheap to change.
- **The audit's evidence row** (`roadmap.md:1576`, from `docs/reviews/2026-12-14-cx.md:102-114`): 197 of 404 ledger rows are judged, and GPIO and USART hold 134 of the 207 others. "Prioritize the rows whose failure could change a bench decision. For timing, read back the chosen mode and measure the bus period separately." The read-back half needs no hands. The scope half does, and stays open.
- **The kit is proven, and adding an ELF is rows plus one entry.** `3310` ran 226 rows on silicon (`AET-WO-3310.FEEDBACK.md:218-222`: 194 agree, 4 disagree, 4 record, 0 unclear; then F19's fix, 18 agree, 6 record, 0 disagree, `:203-212`). A new ELF needs its rows in `bench/aet/rows.tsv`, its sha in `bench/aet/SHA256SUMS`, and its boot word in `run.sh`'s `BOOT` (`bench/aet/run.sh:42-43`).
- **The kit's `rows.tsv` is bound to nothing in CI.** `ledger_tier1` pins the reference's bench rows by sha (`spike/3310/README.md:10`), but nothing ties the kit's rows to them.
  - The reference's 153 rows were cut by `spike/3310/collect.sh` from a dump that only a test hook writes (`AET_LEDGER_DUMP`, `crates/aethelgard-cli/tests/ledger_tier1.rs:666`; `spike/3310/README.md:10`).
  - `bench/` is not docs-only (`ci/route.sh:35`), so a kit PR pays the full CI pass and CI tests nothing in it.
  - `3310` F26 (`AET-WO-3310.FEEDBACK.md:299-307`) is what an unbound copy of a binding costs: a red READY run on `BENCH.md:5`.
- **`3310`'s silicon results are not yet in the sheets.** `AET-WO-3310.md:43` defers them to "a later docs PR". `roadmap.md:1188` still names "the next `3302` bench session" for `D2CKRDY` (REF-151, `AET-WO-3310.FEEDBACK.md:78`, `:90`; result `:221`), `BOR_LEV` and the 120 rows, all of which ran (`AET-WO-3310.FEEDBACK.md:161-168`, `:218-222`).
- **`3310`'s carried kit items:** P06's survivor (no case gives `run.sh` a live stdin, `AET-WO-3310.FEEDBACK.md:357`); F6's Renode `OPTLOCK` behaviour, noted nowhere a later twin test would see it (`:118-122`); and the reviewed `bor.sh` (`0ef12026…`), not yet redelivered (`:345-346`).

## Grounds

- **Read in full first:** `AET-WO-3310.md` and its FEEDBACK (you wrote them); `fab/sentinel-01-bench/BENCH.md` (all of it: B2, the records table at `:72-111` (its rows `:83-90`), "U2 empty" at `:113-137`, B10 at `:397-410`); `AET-WO-3302.bench.md` B0 (`:18-28`, the pin-conflict table and its corrections at `:174-177`); `AET-WO-3304.bench.md` B0 (`:50`, UM2407 Rev 6 by sha256 `b493e14f…a4cd`); `docs/reviews/2026-12-14-cx.md:100-114`.
- **Code (read, never edit):**
  - `crates/aethelgard-cli/src/ledger.rs`: `on_the_bench` (`:2838`), `bench_rows` (`:2875`), `WRITE_ONLY` (`:2832`), and `LedgerRow.address`, which the verdict does not carry (`#[serde(skip)]`, `:157-158`);
  - `crates/aethelgard-cli/tests/ledger_tier1.rs` (`reference_ledger` `:66-69`, `the_reference_s_bench_rows_are_pinned` `:658`);
  - `crates/aethelgard-cli/tests/bench_board_tier1.rs` (`package_elf` `:517-522`, `the_bench_sheet_names_the_package_elf` `:635-641`);
  - `ci/shard.sh` (`DEFAULT_WEIGHT` `:46`, `P3_SECONDS` `:312`, the unweighted-test refusals `:343` and `:348`).
- **Invariants:** `INV-03` (the kit names the ELF it judges by sha), `INV-06` (a row whose source is missing is refused, never defaulted), `INV-07` (a prediction never comes from the run it judges), `NG-05`.
- **Rulings:** `RUL-12` (the kit stays bash and probe-rs; the test is Rust), `RUL-20` (each row's source class), `RUL-22` (a fact described from one source: the kit reads the ELF's sha from `MANIFEST.json`, it never retypes it).

> **What this is.**
> - **(A) Sentinel-01's package ELF in the kit,** with three row sets, each cut by script, never retyped, each row naming its source:
>   1. `ledger::bench_rows` on `examples/sentinel-01.json` (the ledger's not-judged, readable rows for the ordered board's firmware);
>   2. `BENCH.md` B2's register rows and the records table, **only the rows step 0's ruling says count on a Nucleo**;
>   3. the boot word, as for every kit ELF.
> - **(B) Main's `sentinel-02-bench` build's `ledger::bench_rows`,** on the ELF main builds for `examples/sentinel-02-bench.json` at the base. Step 0 predicts which kit ELF that is.
> - **(C) The decision-first order (`roadmap.md:1576`):** every not-judged row of the kit's main-built ELFs, ranked by the bench decision its disagreement would change. The kit's `--all-unattended` runs them in that order, and the results file groups them by rank.
> - **(D) The kit held to the generator:** a tier-1 test that the kit's generated rows are exactly `ledger::bench_rows` at HEAD, and that the kit's package-ELF sha is `MANIFEST.json`'s. A plant and a mutant for each.
> - **(E) `3310`'s silicon results into the sheets:** `AET-WO-3304.bench.md` B1 and B2's result columns and B7, and `AET-WO-3302.bench.md`'s "Still to run" (`:256`). **Never edit a prediction.** F19's four disagreements are recorded as disagreements, with F19's cause cited.
> - **(F) The kit's three carried items:** a live-stdin self-test case for P06; F6's `OPTLOCK` behaviour as a stated twin limit in `bench/aet/README.md`; the reviewed `bor.sh` in the delivered kit.
>
> It is NOT:
> - any engine change: nothing in `crates/*/src/`, `boards/`, `fab/`, `examples/`, `scenarios/`, `ci/` or the workflows. **`BENCH.md` is a `fab/` byte and is not edited**; the Nucleo predictions live in `docs/work-orders/AET-WO-3311.bench.md`;
> - a change to any prediction already written, in any sheet;
> - the rows that need hands or a scope: `roadmap.md:1499` (SCK within a byte), `:1571` (the power-up ramp), the audit's bus-period measurement, `BENCH.md` B10's SCK and B11 (both need a power-on reset, `:402`), `4240d`'s B-1 gate (`AET-WO-4240d.bench.md:119-121`);
> - `3310` F26 (below, "Not taken");
> - the Tviburi `TXTF` row (`AET-WO-3310.FEEDBACK.md:216`): Tviburi's repository.

## Step 0: measure and predict, committed before any code

Commit `spike/3311/PREDICTIONS.md` **before** any measurement. Then measure on the base, and post one table per item on the bus.

1. **The pins** (the `3302` B0 precedent). For the package ELF, list every pin its firmware configures (from the generated `boards/sentinel-01-bench/firmware/src/main.rs` and `src/board.rs`), its mode (input, output, open-drain, AF push-pull), and the Nucleo net on that pin from UM2407 Rev 6 (`b493e14f…a4cd`), with the page.
   - **Not a build stop:** the build never touches silicon. A conflict found here becomes a **precondition of the bench sitting**: the FEEDBACK lists each pin the ELF drives push-pull onto a net that something on the Nucleo also drives (or a net tied to 5 V), with the options, and the architect settles it with the owner before any sitting.
   - **The precedent:** `sentinel-01-minimal` already ran on this Nucleo in `3310`, with PA0, PA5–PA7 and PA9/PA10 push-pull (its spec's reasons). Say which of the package ELF's pins are new; I2C2's PB10/PB11, open-drain, may be the only ones.
   - **Settle these two by UM2407, not memory:** PA7, whose Ethernet use `3302` left unconfirmed (`AET-WO-3302.bench.md:179`; `3304` used PB5 instead); and PA9/PA10, which may be the USB OTG FS VBUS and ID lines on this Nucleo. If PA7 needs a solder bridge changed, say so: that needs the owner's hands.
   - `3302`'s correction stands (`AET-WO-3302.bench.md:177`: on this board LD2 is PE1, not PB7).
2. **Which of `BENCH.md`'s predictions count on a Nucleo. This is the one stop.**
   - For each B2 row and each records-table row (`BENCH.md:83-90`), class it:
     - **board-independent:** the firmware writes the field and reads nothing back from the board (a configuration word);
     - **board-dependent:** a pad level, a device's answer, or a status that depends on what is wired. These are `record` on the Nucleo, never judged;
     - **unclear:** say why. Never guess toward judged.
   - The records' Nucleo values follow "U2 empty" (`BENCH.md:113-137`) and B10's "No flash is fitted there, so record 1's value is … not a row" (`:400`). U3 is absent too, so record 2 is TXIS.
   - `FLASH_OPTSR_CUR` (word 1, `BENCH.md:84`; "record 1" in `BENCH.md` is the SPI flash read, words 4 and 5): this Nucleo's `BOR_LEV` is 11 since `bor.sh` (`AET-WO-3310.FEEDBACK.md:161-168`), so the row is `bor-programmed`.
   - **Post the table and stop** for the architect's ruling on it.
3. **The ledger rows.** For `examples/sentinel-01.json` and `examples/sentinel-02-bench.json`, `ledger::bench_rows` at the base: the count, and the counts by class and family.
   - **The audit's count:** say on which specification 404 / 197 / 207 reproduce. If none does, say so and give the counts you measure. Not a stop.
   - **Rows the kit cannot judge on the Nucleo:** a mux can keep a previous image's *input* across a system reset (`BENCH.md:402`), so any row that judges the mux's behaviour (an SCK, a kernel-clock frequency) needs a power-on reset and is `record`. **A selector's read-back value stays judgeable:** B10 says "a read cannot show the mux's input, only the selector's value". The kit does only a system reset (`probe-rs reset`), never a power-on reset.
   - **Joined against `bench/aet/rows.tsv`** on register, field, address, mask and expected: how many are already run, and on which ELF.
4. **The ELFs.**
   - The package ELF: its sha256 equals `MANIFEST.json`'s (`:76`). It is copied from `fab/`, never rebuilt.
   - **The kit's main-built ELFs are `sentinel-01-minimal` and `sentinel-02-bench`.** Build each from main in the pinned image, as `spike/3310/build-elfs.sh` did, and predict each sha256. `sentinel-01-minimal.elf` (`6c08709b…`) was built before #519's TXTFC fix changed the SPI driver (svd-hal `board.rs:2366`), and its spec uses SPI1, so the lean is that it moves: then it is re-cut with its rows, and the old rows stay as a record of what ran. For `sentinel-02-bench`, The lean is `39e38946…2268`, the kit's `sentinel-02-bench-txtfc.elf` (`bench/aet/SHA256SUMS:3`), because `3310` built that ELF from its own branch's generator (`AET-WO-3310.FEEDBACK.md:200`, `:215`), which #519 merged. If it differs, it is a new kit ELF with its own rows, and the FEEDBACK says by what.
5. **The rank** (`spike/3311/RANK.md`, item C). For each row in item 3, the bench decision a disagreement would change, one of:
   - **R1:** a pass line in `BENCH.md` or a `FAB-NOTES` procedure (for example `TIMINGR`, `BRR`, a pin's `AFR`/`OTYPER`);
   - **R2:** a twin model or a ledger class (the row would become `observed`, or a Tviburi row);
   - **R3:** nothing yet: recorded evidence only.
   - Post it on the bus. **Not a stop:** build to your ranking while the architect reads it, and re-order if the answer moves a row.
6. **The fence.** On Furnace, read every other builder's worktree branch for `crates/aethelgard-cli/tests/bench_board_tier1.rs` and `docs/work-orders/AET-WO-330{2,4}.bench.md`. If anyone else touches them, stop.
7. **The cost:** predicted changed lines, counted as `docs/process.md` §3 item 4 says, and the kit's new row count.

## The build: one stage, each item one commit, one PR

1. **(D) first: the binding test,** appended to `crates/aethelgard-cli/tests/bench_board_tier1.rs`.
   - **Rows:** for each kit ELF built from main, the kit's generated rows (their `register`, `address`, `mask`, `expected`) equal `ledger::bench_rows` of its specification at HEAD, row for row and in order. Build the ledgers as `ledger_tier1.rs:66-69` does. `ledger.rs` is not edited.
   - **The ELF (ruled, not a choice):** the kit is delivered with a copy of the package's `MANIFEST.json` and ELF, made at delivery from `fab/`. **No copy is committed in `bench/aet/`,** so there is no fifth binding to move (F26's lesson). `run.sh` refuses a package ELF whose sha256 is not that `MANIFEST.json`'s, and the binding test holds the kit's expected name and path to `package_elf()` (`:517-522`).
   - **Weight:** the test must run well under `P3_SECONDS` (10 s, `ci/shard.sh:312`), so it needs no `ci/test-weights.tsv` row. A row there is `AET-WO-4420`'s fence: if the test needs one, stop.
   - **Plants, each a test:** a kit row dropped, one added, one with a mask changed, rows reordered, the package ELF's sha one character off. Each fails, naming the row.
2. **(A) and (B): the rows.** Copy `spike/3310/collect.sh` to `spike/3311/collect.sh` (3310's stays as its record) and extend the copy to cut the new sets: from the ledger dump for (A1) and (B), and from `BENCH.md` by line for (A2), exactly as step 0's ruling classed each row. Every old row of `rows.tsv` stays byte-identical (`cmp` of the old rows, as `3310` did). Add the new ELFs' `BOOT` entries.
3. **(C): the order.** `run.sh --all-unattended` runs R1 rows first. The results file groups the rows by rank, and the header states the counts per rank.
4. **The self-test.** Every new path runs against the twin on Furnace: the package ELF on `boards/sentinel-01-bench/sentinel-01-bench.repl`, and main's `sentinel-02-bench`. Record which rows the twin disagrees with, and that each is one the row's source says the twin cannot tell (as `spike/3310/TWIN-DISAGREES.md`).
5. **(F):** the live-stdin case (P06): `run.sh` given a live stdin, with the stand-in checking that `probe-rs` never reads it. The `OPTLOCK` note, citing `STM32H7_FlashController.cs` L86–94 as F6 read it. The reviewed `bor.sh` in the kit.
6. **(E): the results,** from `~/bench-kit-results/aet-eac50b4c/` and `~/bench-kit-results/aet-088a9220/` on Furnace (`AET-WO-3310.FEEDBACK.md:213`, `:221`). Fill only result cells and the Results sections. A `git diff` of each sheet must touch no prediction cell: show it in FEEDBACK.
7. **Deliver** the kit to `/home/forge/aet-bench-kit/`, checked with `sha256sum -c` and `cmp`, and post its commit and the exact command lines on the bus. The architect reads `run.sh` before it touches silicon.

## Exit gate

- **The new rows are on the bus before any flash,** committed to the branch with their ELFs' shas, and every prediction in them is a row of the ledger at HEAD or a cut of `BENCH.md` by line.
- **The binding test passes, and each plant fails by name.**
- **Each new guard has its killed mutant,** with the count reported and any survivor named. At least: the binding test's row compare, its order compare and its sha compare; each new `BOOT` entry; the rank order in `--all-unattended`; `run.sh`'s refusal of a package ELF whose sha is not `MANIFEST.json`'s; the precondition on every `bor-programmed` row.
- **The self-test passes** on Furnace (every case, the old 54 included, `AET-WO-3310.FEEDBACK.md:341`).
- **Nothing committed outside the fence moves a byte:** a sha256 list of `boards/*`, `fab/*`, `examples/*`, `ci/expect/*` before and after. `ORDERED.sha256` holds 10 of 10.
- **The sheets' diffs touch no prediction cell.**
- **`bash ci/prepush.sh` passes on Furnace, and full CI is green** on the PR's head.
- **Silicon is not this PR's gate, and nothing in this work order waits for a board.** Running the kit on silicon, Sentinel-01's package ELF included, needs a bench sitting the owner chooses and approves for this kit. The owner packed the bench up on 2026-12-25 and was told no Aethelgard bench work was needed, so no sitting is assumed. The architect reads `run.sh` and runs the kit only at such a sitting. The owner's approval for it must name what flashing does (each `probe-rs download` erases and programs flash sectors) and the pin preconditions from step 0 item 1. `bor.done` must travel with the kit, so `bor.sh` refuses a second run. Its results go in a later docs PR, as `3310`'s did.

## Adversarial pass, full

Attack your own change before the PR. Each attack is a test that passes, or a finding in FEEDBACK:
- the package ELF on the bench after another ELF without a power-on reset: which rows can read a previous image's state;
- a package write that moves the ELF (as F25's did): the binding test must fail until the kit is re-cut, and `run.sh` must refuse the old ELF;
- a ledger row whose `value` is decided at run time: never a judged row;
- a `BENCH.md` row cut from the wrong line after a docs edit above it: the cut names the line and the row's text, so a shifted line is refused;
- a kit copied without `MANIFEST.json`, or with another board's;
- `bor.done` lost between copies (F15): every `bor-programmed` row reads `unclear`;
- two probes attached, and a live stdin (F5, P06).

**Mutants.** For each guard this work order adds, a deliberate mutation must make a test or a self-test case fail. Report the count killed, and name any survivor: a surviving mutant is a missing test.

## Reduction pass

After the adversarial pass, remove what the change does not need: duplicated cut logic in `collect.sh`, self-test cases that pin nothing, prose in the kit README that restates `run.sh`'s header, and any row the rank shows is already judged elsewhere. A reduction must not weaken a gate. Report what was removed, and what was considered and kept.

## Fences

- **Fence:**
  - `bench/aet/` (all of it);
  - `spike/3311/`;
  - `docs/work-orders/AET-WO-3311*` (the WO's own records, and `AET-WO-3311.bench.md`);
  - `docs/work-orders/AET-WO-3302.bench.md` and `AET-WO-3304.bench.md`: **result cells and Results sections only**;
  - `crates/aethelgard-cli/tests/bench_board_tier1.rs`: **appended tests only**, under the shared-file rule below.
- **Not the fence:**
  - `crates/*/src/` of every crate. In particular `ledger.rs` and `verify.rs` (`AET-WO-4425`), `rebind.rs` and svd-hal `board.rs` (`aet4415`'s follow-up);
  - `fab/` (`BENCH.md` included), `boards/`, `examples/`, `scenarios/`;
  - `ci/`, `.github/workflows/`, `container/` (`AET-WO-4420`);
  - any test fixture (`AET-WO-4420`'s fence names fixtures);
  - the steering documents, `README.md`, the licences and `docs/inputs/**`. A finding about one goes in FEEDBACK.
- **Read anything,** other builders' branches included. Never write them.
- No `unsafe`, and no new dependency (bash, coreutils and `probe-rs` 0.32 in the kit, as `bench/aet/run.sh:29` says).

## The shared-file rule: `bench_board_tier1.rs`

- **Append only.** New `#[test]` functions and their helpers go at the end of the file. Never edit an existing line; reuse `root()`, `manifest()` and `package_elf()` as they are.
- If another builder's branch touches the file when you start (step 0 item 6), stop.
- **Whoever merges second rebases** and keeps both sets of tests. If a package write lands first and moves the ELF or the ledger's rows for Sentinel-01, re-cut the kit with `collect.sh` in the rebase, and say so in FEEDBACK.
- **For `aet4415`'s follow-up (`AET-WO-3310b`):** if this work order merges first, its package write must also pass this binding test. If the kit reads the sha from `MANIFEST.json` (build item 1), only a change to Sentinel-01's ledger rows moves it.

## Push rules

- `git` and `gh` on Furnace are read-only. Write only through `~/bin/gh-write`, on your own branch.
- For each push: mint a token, put it in a 0600 file, push, revoke. No token in an argument, an environment variable, a log or the repository.
- **One PR, left unmerged.** Its title and body go in `~/.cache/aet-3311/pr-title-body.md`. Merge `main` before the PR, and run `bash ci/prepush.sh` after the merge.

## FEEDBACK

`docs/work-orders/AET-WO-3311.FEEDBACK.md`: one section for step 0, one for the build. Findings `F1`, `F2`, … across both, each as **finding · where · type (defect, limit, cost, process, backlog) · recommendation · decision needed, and from whom.** It records every measurement with its command, every failed prediction, each ruling quoted, the cost (code and test lines counted; rows, records and logs reported beside them), and what was deferred to which §7.1 row.

## Flag-and-stop conditions

- **The binding test's time:** measure it in step 0. If it passes `P3_SECONDS` (10 s), it needs a `ci/test-weights.tsv` row, which is `AET-WO-4420`'s fence: stop.
- **Step 0 item 2:** always, for the ruling.
- **A measured value the predictions did not state.**
- **A row whose prediction is ambiguous about what silicon should read** (`AET-WO-3310.md`'s rule). List it; don't guess.
- **The build needs a file outside the fence**, or one in another builder's open fence (step 0 item 6).
- **The binding test needs a `ci/` row**, or a change to `ledger.rs`.
- **`AET-WO-4425`'s `:1570` refusal reaches `ledger::build`** for either specification (it refuses a device below 3.3 V where `power_up_us` is used, `AET-WO-4425.md`, step (0)). Then the rows cannot be built from main as written.
- **A committed byte outside the fence moves.**
- **The stage passing about 2,500 changed lines.**

## Not taken: `3310` F26, and why

`AET-WO-3310.FEEDBACK.md:299-307` recommends either that the re-bind names and moves `BENCH.md:5`'s binding, or that the READY step after a package write runs `bench_board_tier1`. Both collide with open fences today:
- **The re-bind sees only the package directory.** `verify.rs:2944` calls `rebind::matches(committed, &derived, firmware)`, and `rebind.rs:1-31` admits lines in `MANIFEST.json` and `FAB-NOTES.md` only. Moving `BENCH.md:5` needs both files. `verify.rs` is `AET-WO-4425`'s. `rebind.rs` is `aet4415`'s, whose follow-up widens it for FAB-NOTES reason lines (`roadmap.md:1594`).
- **The READY step's check.** `bench_board_tier1` is not a `ci/tools-only.tsv` row, so `ci/gates.sh run` already runs it on the host as part of `ci/prepush.sh`. The miss was that READY ran only the route checks (`AET-WO-3310.FEEDBACK.md:303`). Making that mechanical means `ci/prepush.sh` or the `bench-package` job (`.github/workflows/ci.yml:606-655`), both `AET-WO-4420`'s fence.
- **Recommendation:** F26 rides `aet4415`'s follow-up, which is the next package write and already owns the re-bind. Its acceptance gains one line: after the write dispatch, run `bench_board_tier1` before READY, and if the ELF moved, move `BENCH.md:5` with it (only that sha, as F26's fix did). The `roadmap.md:1594` edit beside this file says so.
