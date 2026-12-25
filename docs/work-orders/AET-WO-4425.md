# AET-WO-4425 — `verify` refuses what `validate` refuses: the drawing checks before any gate, every refusal kind held in both by one test, a device rail below 3.3 V refused, and `check fill --rows` writing its sense rows

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** `main` after #519 (`AET-WO-3310`) merges, named in the kickoff. Step 0 and the IR half may start earlier (below).
**Branch:** `wo/aet-4425-verify-refuses`.
**Author:** Claude (architect) · **Builder:** `aetver`, strong tier, with a full adversarial pass and a reduction pass.
**Phase:** P4. Written 2026-12-25. **Cadence:** step 0 measures and posts on the bus, then one stage and one PR. Step 0 is not a stop.

**The owner's direction (Scotty, 2026-12-25):** more builders at once, and larger chunks per builder, each ending in one PR. Quality is not traded for it: the adversarial pass, the reduction pass, mutants and CI all stay. So four rows that share `validate`'s and `verify`'s refusal path are built together here.

**The dependency.** `crates/aethelgard-cli/src/verify.rs` is in open PR #519's fence. **Only the `verify.rs` part of step 1 waits for #519 to merge.** Until then, do step 0 and every part of step 1 outside #519's files: the shared check function in IR validate and `main.rs`, `:1570`'s refusal in svd-hal `board/firmware.rs`, `AET-WO-4424.FEEDBACK.md:183`'s `--rows` fix in the cli's `fill.rs`, and their tests. **The `ledger.rs` part of `:1570`** (`power_up_us` is called at the cli's `ledger.rs:1926`) **waits for #519, like `verify.rs`.** Touch nothing in either, and never base on #519's branch. (Architect, 2026-12-25T06:40Z, so the builder never idles waiting on #519.)

**Why now:**
- **A live false pass** (`AET-WO-4424.FEEDBACK.md:241`, F11). `verify` skips `validate`'s drawing checks (`drawing_holds`, `crates/aethelgard-cli/src/main.rs:3935`).
  - `validate` (`main.rs:3859`) runs five checks after parsing: `mcu_pin_table`, `drawable`, `acknowledgements_current`, `conditions_current`, `drawing_holds` (`:3861-3865`).
  - `verify` (`verify.rs:2259`) runs only the parse, with `Specification::validate` inside it (`main.rs:4307`), then solves and goes on to the gates.
  - So #512 merged a Sentinel-03 that `validate` refuses (`LoadPartOffRail`), and CI passed it. That breaks `INV-06` and `INV-03`.
- **`roadmap.md:1446`:** refusals that arrive after the expensive work. `bench-package-s03-bound`'s 42-minute `verify` before `monitor_untapped`, and `supply_tier1`'s full Sentinel-03 extract before `SupplyTerminalMissing`. `AET-WO-1920` O3 moved part of the second (its FEEDBACK §2), and `4424` moved what the first refuses. The row is still open.
- **`roadmap.md:1570`** (`4422` F1): a device's rail is assumed 3.3 V. `power_up_us` counts the ramp over 2.64 V, and the generator reads no domain. A part on a lower rail is under-waited: at 1.8 V the BMP581's allowance is 0.625 ms, not 0.341. The row asks for the domain plumbed into the solved device, **or a refusal below 3.3 V until then.** This work order builds the refusal.
- **`AET-WO-4424.FEEDBACK.md:183`** (F7): `check fill --rows` writes no `sense` rows, because only `--expect` reads the board as `extract` does. So `fill.rs`'s module doc (`:21-23`, "the one way `ci/expect/s03-bound-fill.tsv` is written") is short by those rows.

**Out of scope, ruled: `roadmap.md:1566`** (how a not-judged fact weighs on fabrication readiness). It needs its own ruling. Step 0 writes a one-page proposal for it, `spike/4425/NOT-JUDGED.md`, and **does not build it.**

**Grounds:**
- **Read in full first:** `AET-WO-4424.FEEDBACK.md` F7 and F11; `AET-WO-1920.md` and its FEEDBACK §2 (O3, the rule that an earlier refusal reports the same findings); `AET-WO-1209b` (`loads_drawn`) and `AET-WO-1316` (one drawing for both checks).
- **Code:** `main.rs` `validate` (`:3859`), `drawing_holds` (`:3935`), `parse_spec` (`:4264`); `verify.rs` `verify` (`:2259`); `readiness.rs`; `fill.rs`; `Specification::validate` (`crates/aethelgard-ir/src/lib.rs:3459`) and `IrValidationError` (`:1595`).
- **Invariants and rulings:** `INV-03`, `INV-06`, `INV-08`; `RUL-01` and `RUL-16` (a new refusal's type lives in `aethelgard-ir`); `RUL-14`; `RUL-22`.

> **What this is.**
> - **(0) Measure first.** Commit predictions in `spike/4425/PREDICTIONS.md` before any measurement, then measure on current `main`.
>   - **The refusal table** (`spike/4425/KINDS.md`). List every refusal kind `validate` can emit: each `IrValidationError` kind, and each kind from the five CLI checks. Plant one specification per kind, run both commands on it, and record for each:
>     - whether `verify` refuses it, and with the same kind, id, path and exit code;
>     - where it refuses: before any gate, after a gate, or never.
>   - **`:1446`:** what is left of the two late refusals at the base. For each, whether it can be judged from the specification alone, and which findings it would still report. Read `bench-package-s03-bound`'s time from main's last three green runs, step by step.
>   - **`:1570`:** every committed specification and fixture with a device on a rail below 3.3 V, and every test that reads one. At least `crates/aethelgard-ir/tests/fixtures/sentinel-02-power.json` (U5 on `VDD_1V8`) and `crates/aethelgard-cli/tests/fixtures/imu-baro-1v8.json`, read by about ten cli test targets. The power fixture keeps its 1.8 V domain as test coverage (ruled 2026-11-15, `roadmap.md:839`), so a refusal at `validate` would change what those tests cover.
>     - **Ruled (architect, 2026-12-25T06:40Z): (b).** Refuse only where `power_up_us` is used (svd-hal `board/firmware.rs:410`, used at :489 and :525 for the generated board crate's waits; and the cli's `ledger.rs:1926`), on every command that reaches it. The 2026-11-15 ruling stands: the 1.8 V fixtures stay valid at `validate`, and their tests keep their coverage. (a) would re-decide that ruling. Measure which commands reach `power_up_us`, and list them in KINDS.md.
>   - **`:1566`:** the one-page proposal. Its options, its lean, and the two cases it must cover (`foreign_dshot_period_unread`, and `validate`'s `hse_load`). Not built.
>   - **Post** the table and the `:1566` proposal on the bus, then go straight on to (1). **This is not a stop.** I answer the `:1566` proposal on the bus while you build.
> - **(1) Build to the ruling, after #519 merges,** in one stage and one PR. One commit per item.
>   - **`verify` runs `validate`'s checks before any gate.** Both commands call one function, so they cannot drift. In `verify` it runs after the parse and the solve, before the ledger and any gate. A refusal has the same kind, id, path and exit code as `validate`'s.
>   - **The enumeration test.** Every `validate` refusal kind is refused by `verify`. The list of kinds is derived, never kept by hand: an exhaustive `match` on `IrValidationError`, plus **one list of the CLI checks' kinds that both the checks and the test use**. The CLI kinds are strings today (`main.rs:3958`, `:4023`), so make them a const array, or an enum the checks return. A kind added to one command and not the other then fails the test. The table goes in FEEDBACK.
>   - **`:1570`,** as ruled in (0), option (b). The refusal is by name, with a type in `aethelgard-ir`, and its message cites the row it holds until the rail is plumbed.
>   - **`:1446`:** each late refusal that can be judged from the specification moves ahead, with the same findings. One that cannot stays late and is named (`1920`'s rule).
>   - **`AET-WO-4424.FEEDBACK.md:183`:** `check fill --rows` derives the `sense` rows as `--expect` does, so `ci/expect/s03-bound-fill.tsv` regenerates byte-identical. If `--rows` cannot read the board as `extract` does without a new input, stop.
>
> It is NOT:
> - `:1566` built;
> - **the verdict header's shape:** no field added, renamed or moved;
> - a relaxed check, a waiver, or a refusal moved later;
> - a change to what `emit` or `extract` writes for an accepted board.

## 1. Acceptance

- **A planted drawing refusal** (`LoadPartOffRail` and `OutlineTooSmall` at least) is refused by `verify` before any gate, with the same refusal kind as `validate`.
- **Every `validate` refusal kind is refused by `verify`:** the table, plus the test that enumerates them. Show in FEEDBACK that a kind planted in one command only makes the test fail, then remove the plant.
- **The time saved on `bench-package-s03-bound` is measured,** on this PR's CI against main's last three runs.
- **The new guards' mutants are killed:** the shared call in `verify`, its place before the gates, the `:1570` threshold at its boundary, and `--rows`' sense rows. Report the count and name any survivor.
- **Every committed verdict and fab file is byte-identical,** by a hash list taken after #519 merges, or its move is explained. `ORDERED.sha256` holds 10 of 10.
- **Full CI is green.** Run `bash ci/prepush.sh` on Furnace before every push.

## 2. Fences

- **Fence:**
  - `crates/aethelgard-cli/src/main.rs`, only where `verify` reaches `validate`'s checks (`validate` and the functions it calls);
  - `verify.rs` (after #519 merges), `readiness.rs`, and `crates/aethelgard-cli/src/fill.rs`;
  - `crates/aethelgard-svd-hal/src/board/firmware.rs`, for the `:1570` refusal only;
  - the cli's `ledger.rs`, for the `:1570` refusal only, after #519 merges;
  - `aethelgard-ir`'s validation (`Specification::validate` and the steps it calls);
  - tests and their fixtures;
  - `spike/4425/` and `docs/work-orders/AET-WO-4425*`.
- **Not:** the verdict header's shape; `ci/` (add tests to existing targets; a new target needs `ci/` rows, so ask first); `examples/`, `fab/`, `ci/expect/` except `s03-bound-fill.tsv` regenerated byte-identical; the steering documents.
- No `unsafe`. A new dependency is a stop.

## 3. Running beside it

- **Aethelgard:**
  - `aet3310` (#519, which holds `verify.rs`);
  - `aet4415`;
  - `aet4419` (`4420`);
  - `aet5100` (the M1 ratchet);
  - `aet1325` (the envelope);
  - `aetslc` (`2315`).
- **Tviburi:** `tvi1300d`, `tvi1311`, `tvi1312`, `tvi1313`.
- **Farfield:** `far1107`, `far2100`, `far1111`.
- A file in your fence and another builder's open fence is a stop, **except** IR `lib.rs`:
- **Shared, pre-ruled (architect, 2026-12-25): `crates/aethelgard-ir/src/lib.rs`**, `IrValidationError` (:1595) and `Specification::validate` (:3459), with `AET-WO-1325` and `AET-WO-5102`. **This sharing is not a stop.**
  - Each builder only appends its own new variants and its own checks. Nobody edits another's lines.
  - Whoever merges second rebases, makes this work order's exhaustive match on `IrValidationError` compile, and adds a plant for each of their variants to its enumeration test.


## 4. Compute and push

- **On Furnace:** every container through `~/bin/capped-run`, at `nice -n 10`, one at a time. Heavy test runs under `flock -o ~/.cache/aet-architect/full-suite.lock`. Start no container while the host has less than 16 GiB available.
- **Scratch** is `~/.cache/aet-4425/`. Write the PR's title and body to `~/.cache/aet-4425/pr-title-body.md`.
- **The bus:** post step 0's tables and each question on `~/.cache/aet-bus/aetver.md`, with a note to `~/.cache/aet-bus/architect.md`.
- **Push:** mint a token, keep it in a 0600 file, push with `~/bin/gh-write`, then revoke it. One PR, left unmerged. Builders never merge.

## 5. Adversarial pass, full

Each attack is a test that now passes, or a finding in FEEDBACK.
- **Two refusals at once** (a stale acknowledgement and a drawing refusal): `verify` names the one `validate` names.
- **A specification with `board.drawn: false`:** `validate` and plain `verify` treat it alike.
- **A rail at exactly 3.3 V, and just under it;** a device on a rail no domain declares; a device whose `supply` is absent.
- **A `validate` refusal with an exit code other than invalid-spec:** `verify` uses the same code.
- **A drawing check that costs a gate's time:** the shared check's wall time on Sentinel-03, measured.
- **A planted `--rows` file** whose sense rows differ from what `--expect` derives: `--expect` refuses it.

## 7. Flag-and-stop conditions

- **A measured value the predictions did not state.**
- **Any test reading a 1.8 V fixture now refuses.** `:1570`'s ruling (b) keeps those fixtures valid.
- **A `validate` refusal that `verify` cannot reach before a gate** without changing the verdict header.
- **A committed verdict or fab byte moves** and you cannot say why.
- **#519 is not merged** when everything outside `verify.rs` is done. Wait for it; don't rebase onto its branch. Post the state on the bus.
- **The stage passing about 2,500 changed lines.**
