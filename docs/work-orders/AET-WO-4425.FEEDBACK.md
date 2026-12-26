# AET-WO-4425 FEEDBACK

Builder `aetver`. Base `main` `2d9f8337` (#524). Predictions `a91625d5` were committed before any measurement. The measured record is `spike/4425/KINDS.md`, with `kinds.tsv` and `plants/`. The `:1566` proposal is `spike/4425/NOT-JUDGED.md`.

## Rulings relied on

Each ruling is quoted from the bus (`~/.cache/aet-bus/aetver.md`), beside the departure from the work order it allows. Line numbers are at this branch's head.

- **Step 0, architect 2026-12-25T08:05Z:**
  - **Q1: (ii).** "Widen the fence to `crates/aethelgard-cli/src/generate.rs`, for the guard's call only. The IR type and function hold the rule. svd-hal's public `board::generate`/`generate_with` get the precondition in their doc comment. Don't add (i)'s I2C half: one guard, one place."
    - Allows the `:1570` guard in the cli's `generate.rs` (`power_up_held`, `generate.rs:115`, called at `:226` and `:266`), not in svd-hal. svd-hal may not read `Specification` (`RUL-16`, `spike/4425/KINDS.md:112`), so it gets only the doc precondition (F15).
  - **Q2:** "right after the parse, before `draws_a_board` and the solve. `verify` then names exactly what `validate` names."
    - Allows `checks()` before the solve, at `verify.rs:2277` (F14).
  - **Q3:** "Edit the TSV header lines 8–9 so they're true. A `ci/expect/` byte moves, named, in FEEDBACK. Don't regenerate the `base` block. … 1325's byte gate covers `ci/expect/*`, so tell aet1325 on the bus which bytes your PR moves."
    - Allows the TSV header bytes in `ci/expect/s03-bound-fill.tsv` (`c54b1626`; lines 3–5 again at F20). aet1325 was told at 08:09Z, and again for F20.
  - **Q4:** "the full shape is confirmed, with the nested enums matched exhaustively. The `macro_rules!` list generates the match and the iterable list; the JSONL plants are read at run time."
    - Allows the enumeration test's shape (`tests/enumeration/mod.rs`, the `kinds!` lists, `tests/fixtures/refusal-plants.jsonl`).
  - **Q5:** "Build the one `supply_tier1.rs:241` case at `validate`, and keep eda's as the late guard. Acceptance line 3 will measure about 0: record that measured value plainly, with the reason (that job runs no `verify`). Don't change the job to make a saving appear."
    - Allows `limits_loaded`'s check, and acceptance line 3 recorded as ≈0 (F18).
  - **F-a:** "the 61 unplantable kinds are arms with a reason, each named in `kinds.tsv`. Not a stop."
  - **F-b:** "Add a plant for it … so the refusal is tested, since no committed fixture reaches it."
  - **`:1566`: (d).**
- **The fence, architect 08:40Z:** ":1570 as built is accepted. … (b): drop the tier-2 test. Add `--rows s03-board/rows.tsv` and a `cmp` against the `a3` block to the existing `ci.yml:697` step, and show the 'rows ignore senses' mutant killed there. … Touch only that one step, and tell aet4419 on the bus which step and lines."
  - Allows the `ci.yml:702-710` step's `--rows`, `sed` and `cmp` lines, and `with_tools.rs` restored (F12). aet4419 was told.
- **09:10Z (to all builders):** #519 merged; merge main by a merge commit. That led to `verify`'s call and svd-hal's precondition, after #519.
- **09:15Z (to all builders):** prune your own `/scratch` trees, and check `df -h /scratch` before a job writing over 10 GiB.
- **12:20Z:** "no reorder. The lock queue stays first come, first served. Push when your prepush is green."
- **16:15Z (to all builders), #531's ratchet:** "run `AET_RUL23_WRITE=1 cargo test -p aethelgard-ir --test rul23_ratchet`, check that the baseline diff is only the keys your change meant to move, and commit it with a message naming them."
  - Allows `780ace44`'s baseline key, `generate.rs fn power_up_held 1`.
- **#536's review, 20:10Z:** "One push." The blocker: remove `enumeration::probe` (F19). The `base` block: "don't add an input in this PR. Make the two statements true instead … Restoring a `base` writer moves to `AET-WO-4427`" (F20). The rulings quoted here. `lib.rs`'s `check_kinds` doc (F21). Merge main and regenerate the hash list (F16). The PR body's counts, and acceptance item 3 from this push's CI.

## §0. Step 0: measured

### F1. `verify` refused five of `validate`'s seven check kinds differently, or not before any gate

- **Where:** `verify.rs:2259` (base). The table is `KINDS.md`.
- **Type:** defect. It is the false pass of `AET-WO-4424.FEEDBACK.md:241`, measured.
- **Same in both commands:** every kind before the checks. That covers 2 `read_input`, 4 `parse_spec` and 279 planted IR kinds: 285 of 285 byte-identical.
- **Differs:**
  - **Kind differs:** `PartNotDrawable`, where `verify` names the emitter's `UnknownPart`. The no-ledger `UnwitnessedAcknowledgementStale`, where `verify` names solve's own kind.
  - **Path dropped:** `UnwitnessedAcknowledgementStale` and `OutlineTooSmall` (`verify.rs:518`'s `refuse` carries no path).
  - **Not before any gate:** `LoadNamesUndrawnPart` and `LoadPartOffRail`.
- **Recommendation:** step 1 (1).
- **Decision:** none. It is the work order.

### F2. 61 of the 342 IR kind strings cannot be planted from a specification

- **Where:** `kinds.tsv`, its last 61 rows, each with its construction site.
  - 33 only from `SolvedTopology::validate`.
  - 2 only from `ardupilot_clock::hold`.
  - 4 only from a malformed compiled-in table.
  - **22 reachable from `Specification::validate`, but only through a table row no committed table holds, or through words `solve` derives itself.**
- **Type:** limit. It is also a measured value the predictions did not state (P1 1 said 301 planted; 279 were).
- **Recommendation:** the enumeration test holds each as an arm with its reason and no plant. Because both commands share `parse_spec`, a later table that makes one reachable is refused identically.
- **Decision:** the architect (Q4, on the bus 07:30Z).

### F3. `:1570`'s live under-wait is a power-up part on the MCU's own rail at about 2.83–3.299 V. The row's 1.8 V example is already refused

- **Where:** `KINDS.md` §`:1570`.
- **Type:** limit. It is a measured value the predictions did not state (P3 21).
- **What refuses lower rails today:**
  - a BMP581 board at 1.9 V: `DomainOutsideConsumer` (the MCU's 2,680 mV floor);
  - at 2.8 V: `SupplyOutsidePart` (the flash);
  - behind a crossing: `PartOnWrongBus` (BMP581) and `OutputDelayMissing` (ICM42688P).
- **What passes:** `sentinel-01-ext-bmp581` at 2,850 mV validates, and `generate` writes the same 2,341 µs as at 3.3 V.
- **Fixtures:** no committed fixture has a power-up part below 3,300 mV.
- **Recommendation:** Q1.
- **Decision:** the architect.

### F4. `roadmap.md:1446` is partly stale

- **Where:** `roadmap.md:1446`; `ci.yml:671-775`.
- **Type:** process (a steering document).
- **What it gets wrong:**
  - `bench-package-s03-bound` runs no `verify`. The 42-minute `verify` is `bench-package-s03`'s.
  - Neither reaches `monitor_untapped` on Sentinel-03 since `4424`.
- **Measured** (main's last three green runs): `-bound` 31.2–35.7 min, of which `extract` is 25.8–28.6 min; `bench-package-s03`'s `verify --fab-out` 29.6–33.2 min.
- **What stays late, named:** `monitor_untapped` (copper-judged), and `SupplyTerminalMissing`'s board-read cases.
- **Recommendation:** the architect rewords the row.
- **Decision:** the architect (Q5).

### F5. `roadmap.md:1566` cites "`4418` I3 (b), deferred", but the record says "ruled (a)"

- **Where:** `AET-WO-4418.FEEDBACK.md` I3 reads "Informational, exit 0 (ruled (a))". The "(b)" is the other option in `spike/4418/RESULTS.md:115`.
- **Type:** process (a steering document).
- **Recommendation:** correct the row when `:1566` is ruled.
- **Decision:** the architect.

### F6. `verify` refuses a kind `validate` does not check: `ConditionAcknowledgementStale`

- **Where:** `verify.rs:2327`; `validate`'s `conditions_current` checks drift only.
- **Type:** backlog. It is the reverse direction, outside this work order ("`verify` refuses what `validate` refuses").
- **Recommendation:** a §7.1 row. `validate` could refuse it from `readiness::stale`, which takes the specification alone.
- **Decision:** the architect.

### F7. Failed predictions

- **P1 11:** `validate`'s checks on Sentinel-03, predicted at 3–15 s, measured at 0.12–0.13 s (load 33).
- **P2 14:** `-bound`'s steps (`KINDS.md` table); `check fill` takes 7–10 s, not minutes.
- **P1 10:** `drawing_holds` does judge an undrawn board.
- **P1 1** and **P3 21:** above, F2 and F3.
- **P4 26:** `--rows` on the `base` board (its keep-out stripped) does not gain a sense row: the read refuses it (F8).

## §1. Step 1: built

### F8. `check fill --rows` writes its `sense` rows (`AET-WO-4424.FEEDBACK.md:183`, F7)

- **Where:** `fill.rs:115` (`7895d2ea`). `--rows` now reads the prepared board as `extract` does, as `--expect` does. Plain `check fill` is unchanged.
- **Measured in the image** (`capped-run`, 8 GiB, swap 0; load 39.3). On main's emitted Sentinel-03 (`1a1bad12…`), `--rows` writes the `a3` block of `ci/expect/s03-bound-fill.tsv` byte for byte: 290 rows, sha256 `b7c86a8a…`. `sense_pins` is `["U32.1 F.Cu"]`. At the base it wrote 289, lacking exactly `sense U32.1 GND F.Cu`.
- **Tests:**
  - `readiness_tier1::check_fill_refuses_…` (tier 1): a keep-out-stripped board under `--rows` alone is refused before any tool, as under `--expect`, and no file is written.
  - the byte-for-byte check is CI's `check fill` step, not a tier-2 test (F12, ruled (b)).
- **Mutant:** the guard reverted to `--expect` only. Killed by the tier-1 test (`ToolMissing` instead of the refusal).
- **Adversarial (§5, a planted `--rows` file):** I planted two expectation files. One has `a3`'s sense row as `U33.1`; the other drops it. `--expect` fails both (exit 1): "senses: the board is not the one the file states: run only [U32.1 GND F.Cu], file only [U33.1 …]" (or `[]`). The committed file passes.
- **Type:** defect, fixed.
- **Open:** Q3, the TSV's header lines 8–9 ("`--rows` alone writes none"), which are now untrue. The `base` block cannot be regenerated by `--rows`: its board has its keep-out stripped, which the read refuses (the tier-1 case above).

### F9. `roadmap.md:1570`: a power-up wait on a rail below 3.3 V is refused where the crate is generated

- **Where:**
  - the IR type and function: `crates/aethelgard-ir/src/power_up.rs` (`RailBelowRamp`, kind `PowerUpRailBelowRamp`; `held`);
  - the calls: `generate.rs` `tree` and `board_tree`, after `generable` (commit `1c9726dd`).
- **Ruled:** (b) 06:40Z and (ii) 08:05Z.
- **The rule:** `held` judges every declared I2C and SPI device whose part has a wait in svd-hal's own table (`power_up_us`, passed in, so the parts judged are exactly the ones waited for). The device is refused when its domain's nominal is below 3,300 mV, or when the domain is not declared.
- **The plant:** `sentinel-01-ext-bmp581` at 2,850 mV.
  - `validate` and `solve` accept it.
  - `generate`, `prove --spec` and `verify` each refuse it by name (exit 2, id `U5`) before any tool, writing nothing (`generate_tier1::a_power_up_wait_…`, 3.0 s).
  - At 3,300 mV, `generate` writes it.
- **Mutants:** four, all killed, each log read.
  - The threshold `<` → `<=`: the IR boundary test, and the CLI's 3,300 mV generate.
  - The wait condition dropped: the IR test, and `generate_tier1`'s 1.8 V stand-in now refused (`U2 (BME280) … 0 us`).
  - `tree`'s call dropped: `generate` exit 0.
  - `board_tree`'s call dropped: `prove` reaches `cargo`.
- **The 1.8 V fixtures** keep their coverage (§7). `generate_tier1`, `own_models_tier1`, `cli_backlog_tier1`, and svd-hal's `kernel_scar` and `board` all pass. Their parts have no wait.
- **`ledger.rs:1926` needs no guard:** in `verify` it is reached only after `generated` → `tree` (`verify.rs:2297` before `:2310`). One guard, one place, as ruled.
- **Outside the fence, besides the guard's call:**
  - one `GenerateError` variant (its `Display`, `kind`, `id` and `internal` arms);
  - one `pub mod power_up;` line in IR `lib.rs` (no variant).
- **Waits for #519:** svd-hal's `board::generate`/`generate_with` doc precondition. Those functions are in `board.rs`, which is #519's.
- **Does `validate` accept that spec, and is that consistent with `roadmap.md:839`?** Yes, and it is consistent.
  - It is a generator's limit of the class `generable` already holds (`HseNotGenerated`, `CoreSupplyNotGenerated`): a true specification, accepted by `validate` and `solve`, that the generator cannot yet serve.
  - The 2026-11-15 ruling (`:839`) keeps a lower rail valid.
  - The wait table is svd-hal's, and `validate` names no generator's limit. So it is not a stop.
- **Type:** defect, fixed.

### F10. `roadmap.md:1446`: `validate` names a drop limit its load has no pin on (Q5)

- **Where:** `main.rs` `limits_loaded`, called by `drawing_holds` (`f1fc1bf4`).
- **The check:** on a drawn board, each `power.drop_limits` entry's load must be drawn with a pin on the domain and on `GND`. The load is a radio module on its own rail apart from the MCU's, or else the MCU, as eda's `load_of` (`supply.rs:1624`) chooses.
- **The refusal:** `SupplyTerminalMissing`, with eda's message, plus `id` (the domain) and `path`. Eda's check (`supply.rs:1968`) stays as the late guard.
- **Equal to the gate, measured:** `supply_tier1::a_limit_on_a_domain_…` now holds `validate`'s kind and message equal to `extract`'s on the emitted unsplit board (120 s, host).
  - First run: `validate` named `ConditionAcknowledgementDrifted` instead. The `gated()` helper rewrites the stackup, so the acknowledged conditions drift. `validate` holds them before the drawing, and `extract` judges no acknowledgement.
  - That is §5's "two refusals at once": `validate`'s order is right. The test now drops the acknowledgements, so both judge the one defect.
- **No committed spec moves:** `validate` on all 98 is byte-identical before and after.
- **`board.drawn: false` is not refused** (§5): only a drawn board reaches the gate.
- **The widened early return:** a drawn board with drop limits and no outline bound or named load (the power fixture reduced to its MCU and regulators, `validate_cli`) was accepted before and is refused now.
- **Mutants:** four, all killed. The call; the widened early return; the drawn filter; the radio-module load (Sentinel-03 then refused on `VDD_3V3_RF`).
- **Not built:**
  - the `GND` side has no plant: every load is drawn with a ground pin;
  - `SupplyTerminalMissing`'s other spec-level cases are already shadowed by IR validation (step 0).
- **Acceptance line 3:** `bench-package-s03-bound` runs no `verify`, so the time saved there will measure about 0. That will be recorded plainly, as ruled.
- **Type:** defect, fixed.

### F11. Step 0's table missed five IR variants; five kind strings are shared by eleven variants

- **Where:** the enumeration list (`tests/enumeration/mod.rs`), generated from the enums by `spike/4425/plants/enumerate.py`.
- **Missing from step 0's table:** `kinds.tsv` has no row for these five IR variants, each a real variant with its own kind string:
  - `PinCapacitanceBelowTypical`
  - `MotorTiming`
  - `OffDomainAboveLimit`
  - `SerialBaudOutOfRange`
  - `SerialBaudTolerance`
- **Shared kind strings:** five strings are spelled by more than one variant, so a plant keyed by kind string proved only one variant of each group:
  - `UnknownDomain`: the top-level variant and the pin-device one;
  - `DuplicateReference`: `DuplicateReference` and `EmitterReference`;
  - `SupplyOutsideSpeedTable`: the top-level variant and `speeds::SupplyOutsideTable`;
  - `PowerPartUnknown`: power, `pin_device::PassivePartUnknown`, and offboard;
  - `McuPinStructureUnheld`: pin-device and offboard.
- **Step 0's counts were by kind string.** By variant there are 353 (187 top-level plus 166 nested).
- **One provisional resolution was wrong, and the in-process match caught it:** the `McuPinStructureUnheld` plant reaches `offboard::McuPinStructureUnheld`, not the pin-device variant.
- **Type:** defect in step 0's record, corrected here. `KINDS.md` is left as measured.

### F12. The fence question, ruled (b): `--rows` is checked in CI's existing step

- **Where:** `.github/workflows/ci.yml:698-710`, the step "Sentinel-03's fill gives up only its sense pins" (`c0f805a1`).
- **The change:** the same `check fill --expect` run writes `--rows s03-board/rows.tsv`, and a `cmp` holds it to the file's `a3` block byte for byte.
- **The tier-2 test is dropped:** `with_tools.rs` is back to its bytes before `7895d2ea`. aet4419, who is rewriting `ci.yml`'s shards, is told the step and its lines.
- **Measured in the pinned image** (`capped-run` 8 GiB, swap 0; load 21.3), on main's emitted Sentinel-03, running the step's own script text:
  - the fixed binary passes (rc 0);
  - **mutant: the `--rows` file drops its `sense` rows.** The judged rows keep them, so `--expect` passes (verdict pass, `sense_pins ["U32.1 F.Cu"]`), and the `cmp` refuses (rc 1, line 8, `sense U32.1 GND F.Cu`). Killed;
  - **mutant: the rows ignore the senses.** `--expect` itself refuses it ("senses: … run only [], file only [U32.1 GND F.Cu]"), so it says nothing about the `cmp`;
  - restored, the step passes again.
- **The other mutant**, the `--rows` guard (`fill.rs:116` reverted to `--expect` only), is killed by `readiness_tier1` (F8). In CI's step, `--expect` is also given, so the senses are derived anyway.
- **Type:** defect, fixed.

### F13. §5, the adversarial pass (the items that need no `verify`)

The plants are `sentinel-01-ext-bmp581` with BMP581 `U5` (a power-up wait); for each, `validate` and `generate`:

| plant | `validate` | `generate` |
|---|---|---|
| rail at 3,300 mV | 0 | 0 |
| rail at 3,299 mV | 0 | 2 `PowerUpRailBelowRamp` `U5` |
| `U5` on `VDD_NONE`, a domain no one declares | 2 `UnknownDomain` | 2 `UnknownDomain` (the parse's IR validation, first) |
| `U5` with no `supply` | 2 `SchemaViolation` | 2 `SchemaViolation` (`supply` is required) |

- **The undeclared domain:** `held` itself refuses it (`nominal_millivolts: None`, the IR unit test), so a library caller of `tree` that skips `validate` is not passed.
- **Two refusals at once:**
  - stale plus drawing: `validate` names the stale acknowledgement first (step 0's plant 13);
  - drifted conditions plus the drop-limit defect: `validate` names `ConditionAcknowledgementDrifted` first (F10).
  - In each, `validate`'s order is the checks' order. `verify` will share it.
- **`board.drawn: false`:**
  - the drop-limit check judges nothing (F10);
  - step 0's undrawn `LoadPartOffRail` plant (row 14) stays refused by `validate`, as at the base.
- **A `validate` refusal with an exit code other than invalid-spec:** `UnreadableInput`, `InputTooLarge` and `InvalidJson` (exit 3). They are in the enumeration's read group, held to the same exit code in both commands.
- **The planted `--rows` file:** F8.
- **The shared check's wall time:** F14.

### F14. `verify` runs `validate`'s checks: the one call, right after the parse (Q2, after #519)

- **Where:** `verify.rs`, right after `parse_spec`. Before `draws_a_board`, the solve, `generated`, the ledger and every gate, `verify` calls `crate::checks(&spec, &spec_sha256)`, the function `validate` calls (`main.rs`). Its refusal is emitted whole, so its path is kept: `verify`'s `refuse` at `verify.rs:518` takes none.
- **Measured by the enumeration test:**
  - every plant, 306 of them, is refused by `validate` and by `verify` with the same exit code and error object (kind, id, message, path);
  - each `cli::` check plant is also refused that way by `verify --fab-out`, writing no package.
  - `validate_cli`, 5 of 5, runs in 2.6–2.8 s at load 24.
- **Mutants of the call, each log read:**

  | mutant | killed by |
  |---|---|
  | the call removed | `cli::PartNotDrawable` and `ir::PartNotDrawable`: `verify` goes on to the solve |
  | moved after the solve | `cli::UnwitnessedAcknowledgementStale` #1, the no-ledger plant: the solve names `PinClaimedTwice` first |
  | moved after `draws_a_board` | `cli::LoadPartOffRail` #1, the undrawn plant, under `--fab-out`: `draws_a_board` names the undrawn board first |

  The third is killed only because the test also runs `--fab-out`, which was added for this mutant. Plain `verify` never calls `draws_a_board`.
- **A kind planted in one command only fails the test** (the acceptance). Temporarily:
  - `read_spec` (`validate`'s path only) refused a spec named `planted-in-validate-only` as `PlantedInValidateOnly`;
  - `check_kinds::ALL` listed it;
  - the JSONL file carried its plant.

  `every_check_and_read_kind_is_refused_alike` failed: "`cli::PlantedInValidateOnly` #0: verify refuses its plant otherwise than validate". Validate gave (2, `PlantedInValidateOnly`), and `verify` went on to its first gate, giving (4, `ToolMissing` `kicad-cli`). All three edits were then removed by restoring the files, and the test passes (`git status` clean for them).
- **The shared check's wall time on Sentinel-03:**
  - `validate`, which is the parse plus every check, takes 0.12–0.16 s (debug, five runs at load 31–32);
  - `solve` takes 0.03–0.04 s;
  - so the call adds at most ≈0.13 s to a `verify` whose gates take minutes. P1 11 (3–15 s) failed at step 0 (F7); this is the same figure.
- **`verify`'s own stale check** at `ledger::stale` (`verify.rs:2324`) now never fires first: `checks()` builds the same ledger from the same solve and judges it the same way. The reduction pass removes it, and `readiness::drifted`'s copy too (F17).
- **Type:** the WO's core, built.

### F15. `:1570` after #519: `ledger.rs` needs no guard; svd-hal's precondition

- **`ledger.rs`'s one `power_up_us` use** (`ledger.rs:1938`, in `wait_rows`) is reached only through `twin_limits` (`ledger.rs:2178`). That is called only at `verify.rs:2317`, after `crate::generated` (`verify.rs:2304`), whose `generate::tree` refuses `PowerUpRailBelowRamp` first (`generate_tier1`'s test, for `verify`). `ledger::build`, which `acknowledgements_current` also calls, never calls `wait_rows`. A guard in `ledger.rs` would be unreachable, so none is added (KINDS.md:102 lists the reach).
- **svd-hal `board.rs`:** `generate` and `generate_with` now state the precondition, a device with a power-up wait on a rail of 3.3 V or more, which the caller holds with `aethelgard_ir::power_up::held` (Q1 (ii)). Docs only.
- **Type:** as ruled.

### F16. The hash list (acceptance)

- **`spike/4425/HASHES.sha256`:** 86 files, every committed `fab/` file and every committed `verdict*.json`/`.txt`, hashed from main `01c898f4`'s objects, after #535 merged.
  - It was first taken at main `51cd4078` (after #519). Rebased at the `1b6ac846` merge, one hash moved: `fab/sentinel-01-bench/package/MANIFEST.json`, whose `verdict_sha256` main's #530 (`ea1cbb7e`, AET-WO-4420) changed. This branch changes no `fab/` file (`git diff 1b6ac846 HEAD -- fab/` is empty), and main added no fab or verdict file between the two.
  - Rebased again at the `01c898f4` merge, two more hashes moved: `fab/sentinel-01-bench/package/FAB-NOTES.md` and `MANIFEST.json`, both changed by main's #527 (`b861026c`, AET-WO-3310b). This branch still changes no `fab/` file, and main added no fab or verdict file.
- **At this branch's head:** `sha256sum -c` gives 86 of 86 OK. `fab/sentinel-01-bench/ORDERED.sha256` holds 10 of 10.
- **No verdict or fab byte moved.**

### F17. The reduction pass (diff), by a fresh subagent; each proposal's trace checked against the source

- **Removed: `verify`'s `ledger::stale` refusal.** After `checks()` passes, it can never fire. `acknowledgements_current` builds the same ledger from the same solve and judges it: `solve_spec` → `solve_admitting(…, ∅)` and `aethelgard_ir::solve` → `solve_with_limit(…, NODE_LIMIT)` both reach `solve_inner(spec, table, sha, NODE_LIMIT, true, ∅)` (`solve.rs:413-466`). Where it skips (bypass, non-H1 HSE), `generated` refuses before the ledger.
- **Removed: `verify`'s `readiness::drifted` refusal.** `conditions(spec)` and `drifted` read the spec alone, and `conditions_current` judged them. Where `conditions` errs, `verify`'s own `conditions` refusal stands first. `readiness::stale` stays: `checks()` has no copy.
- **Trimmed: `check_kinds`.** It keeps the three kinds the binary spells (`main.rs`). `ALL` lists the others by their errors' own kinds, so the doc no longer claims a single source it isn't.
- **Proved:** `validate_cli` 27/27. The call's three mutants (dropped, after the solve, after `draws_a_board`) are re-run after the removal and still killed, each log read.
- **Findings, outside the fence:**
  - `limits_loaded`'s load rule restates `aethelgard-eda` `supply.rs`'s `load_of`; making `load_of` public would give it one source.
  - `"SupplyTerminalMissing"` is spelled four times in `supply.rs`.
  - `PinTableError`'s exit mapping exists in three copies in `main.rs`.
  - When acknowledgements exist, `verify` builds the ledger twice.
- Reduction pass (diff): −27 lines net · 2 duplicates removed · 2 dead paths removed · 0 protected kept · 4 findings above.

### F18. Host runs, and what CI decides

- **Host, the cli, svd-hal and IR suites, at `ebbb9741`'s tree** (6,230 s, under the full-suite lock, load 31 falling to 11). Every target passes but two, both environmental and predating this branch:
  - `battery_sag_tier1` gives `ScratchUnsafe`: `env_clear` leaves no HOME, and it passes as root in the image;
  - `supply_four_layer_tier1` gives `ToolMissing kicad-cli` (`ci/tools-only.tsv:11`).
- **Acceptance line 3:** the time saved on `bench-package-s03-bound` is ≈0. That job runs no `verify` (Q5, ruled: record it plainly; the job is unchanged).
  - Measured on #536's CI at `7244170b` (run `51834617005`): `bench-package-s03-bound` took 30 m 52 s, against 31.2–35.7 min on main, within main's spread.
- **The stage's size** (the ceiling as `docs/process.md` counts it, #525), counted from main `51cd4078`:
  - **Counted:** 1,931 lines in all.
    - tests, plants included, 1,288: the enumeration list and its 306 plants, which no test regenerates, so they count;
    - code 357;
    - the spike's scripts 279, step 0's included;
    - `ci.yml` 7.
  - **Not counted:** evidence 952; required records 314; held data (the TSV header) 4.
  - So it is under about 2,500, and not a stop.
  - **After #536's review fixes:** 1,945 counted, +14. Code +8 (`fill.rs` and `lib.rs` docs). Tests −25 (the probe out, one header line in). The probe moved to `spike/4425/probe.rs` is counted as a spike script, +31. The TSV's header (+2) is held data, and `rul23-baseline.tsv` (+1) is a generated fixture its test rewrites. Neither is counted.

### F19. CI on #536: `tools-shard (7)` refused the ignored probe; the probe moved to `spike/4425/probe.rs`

- **What failed:** run `51834617005`, job `tools-shard (7)`. Every test passed ("shard: ws: 0 failed, 1 ignored"), but `ci/shard.sh:333` refuses any ignored test (`die "$suite: $f failed, $ig ignored"`). The ignored test was `enumeration::probe`, the `#[ignore]`d helper I used to find plants. It is not a test of anything. `pin_table_sources.rs:381` already records the rule.
- **Fix:** the probe now sits in `spike/4425/probe.rs`, uncompiled, as spike 2309's and 4416's probes do, with a header saying how to paste it back. The enumeration module loses 26 lines. `validate_cli`: 27 passed, 0 ignored. Clippy and fmt are clean. No test changed.
- **Why prepush passed:** prepush runs `ci/gates.sh`, which reads cargo's results and does not apply shard.sh's ignored-test refusal. So a new `#[ignore]` passes prepush and fails CI. This is a backlog finding: one rule, now checked in only one of the two gates.

### F20. The `base` block of `ci/expect/s03-bound-fill.tsv` is held, not written (#536's review, ruled 20:10Z)

- **What changed:** `--rows` now reads the board as `extract` does (F8). On the `base` board, whose sense keep-out is stripped, that read refuses (`readiness_tier1::check_fill_refuses_…`). So `--rows` cannot write the `base` block, though two statements said it could.
- **Ruled:** "don't add an input in this PR. Make the two statements true." Both now are, and the README's copy of the claim is corrected too:
  - `fill.rs:23-27`: `--rows` writes the `a3` block. The `base` block is held as `AET-WO-4424` stage 2 wrote it (`b74ca090`, #518), and a `base` writer is `AET-WO-4427`'s.
  - the TSV header, lines 3–5, says the same. It is a named `ci/expect/` byte move (Q3), and aet1325 is told on the bus;
  - `crates/aethelgard-cli/README.md:281`.
  - The `base` rows are unchanged: their `sha256` at the head equals `b74ca090`'s.
- **What CI does with `base`:** it never re-measures the `base` board. `--expect` reads its `touch` rows only as the reference, the contacts the keep-out is judged against.
  - **Prediction:** if `--rows` could read that board, it would write the same 135 `island`, 7 `mode` and 135 `touch` rows. It would add one `sense` row, `base sense U32.1 GND F.Cu`, because the sense branch is derived from the specification, not from the keep-out.
- **`AET-WO-4427`'s carried item 3** (`AET-WO-4427.md:53`, which #538 amended to say so: "`check fill --rows` alone writes no `sense` rows") is done by this change for the `a3` board, which the gate measures (F8, and the `ci.yml` `cmp`). What remains there is the `base` writer above.
- **Left, a finding for 4427:** the `--rows` help, `main.rs:325` ("how the expectation file is written"), is copied into `crates/aethelgard-cli/tests/mcp-tools.json:258`, the MCP tool surface. So it is unchanged here. It is true of the `a3` block, which is the one written.

### F21. `check_kinds`'s doc said more than the test can see (#536's review)

- **The claim was false:** `lib.rs` said "a kind a check refuses with that is not listed here has no plant, and fails that test". No test can find a kind missing from `check_kinds::ALL`. The enumeration plants and judges only the kinds listed.
  - `UnknownPart`, `PartNotDrawable` and `OutlineTooSmall` are literals spelling the kinds that the checks pass through `kind()`, from svd-hal's `PinTableError`, the IR's drawable refusal and eda's `EmitError`.
- **Chosen:** say what the test holds, not shared constants. A shared constant in three crates would still not let a test see a kind `checks()` returns but `ALL` omits, because the kinds come from other crates' `kind()` methods.
- **Now:** the doc says the list is kept by hand from reading the checks. The test holds each listed kind planted and refused alike, and does not see a missing one. The enumeration module's header says the same.

### F22. The prepush at `ccc66d32` failed RUL-23's ratchet, on a line of mine (#536's review push)

- **What failed:** `rul23_ratchet::no_neutral_item_gains_an_st_token`. It reported `crates/aethelgard-cli/src/lib.rs	mod check_kinds	new, 1 token lines`. The F21 rewrite of the doc said "svd-hal's `PinTableError`", and `svd` is one of `places.sh`'s tokens, as in F18's `power_up_held` row.
  - Every other step passed, the image steps and the rest of `gates.sh` alike (rc 101, 18,287 s with the queue, load 9.04 at the end).
  - I ran `validate_cli`, clippy and fmt after the edit, not the ratchet. Any doc edit under `crates/*/src` needs the ratchet run as well.
- **Fixed** (`299b9cdc`): the doc names "the pin-table crate's `PinTableError`". That is what `mcu_family` (`main.rs:3900`) builds, so the claim is unchanged. No baseline row is added. The ratchet passes 10/10.
- **Main `51f6c82e` merged** (#537, #538, #539) with no conflict. The hash list holds 86/86 with no fab file moved (its header stays at `01c898f4`), and ORDERED holds 10/10. `validate_cli` passes 27/27.

### F23. Main red after #536 and #540 merged: the enumeration did not list #540's `Envelope` (fixed on `wo/aet-4425-envelope-fix`)

- **Cause:** two green PRs, merged in order and never tested together. #536 (this work order) added the enumeration, whose `kinds!` matches are exhaustive by design (Q4). #540 (`AET-WO-1325`) added `IrValidationError::Envelope` (`aethelgard-ir/src/lib.rs:2639`, wrapping `envelope::EnvelopeKind`). Each PR's CI ran without the other's change, so main `18e8aa4f` failed to compile `validate_cli`: E0004 at `tests/enumeration/mod.rs`, `&IrValidationError::Envelope(_)` not covered.
  - This is the exhaustive match working as meant: a variant added to the enum fails to compile until it is listed. What failed is the merge order, which ran neither PR's tests on the merged tree.
- **Fix:**
  - `Ir::Envelope(r) => envelope::key(&r.kind)` is added to the `ir` list's nested arms, with a new `envelope` list holding `EnvelopeKind`'s 11 kinds, each `plant`. `modules()` now holds 9 lists.
  - There are 11 plants in `refusal-plants.jsonl` (now 317 rows). Each adds one `board.envelope` to `examples/sentinel-01-minimal.json`, taken from `aethelgard-ir/tests/envelope.rs`'s `declared()` envelope with that test's own edit for its kind (`OutlineExactOverBound` also adds `board.max_outline_um`).
  - They are written by hand from that test, not by `spike/4425/plants/enumerate.py`. `kinds.tsv`, step 0's measured table, is not extended: these are no unplantable arms, and the test now holds them.
- **Held:** `validate` and `verify` refuse all 11 alike, by the same kind, id, path, message and exit 2. Both refuse at the parse, since `Board::validate` (`board.rs:800`) and `Specification::validate` step 28 (`lib.rs:3529`) both run before any check. No kind differs between them.
  - **Proved:** with the `KeepOutShape` plant broken (`x1_um` 5000), `every_other_nested_variant_planted_is_refused_alike` fails with "validate accepts its plant". Restored, it passes.
- **`check_kinds::ALL`** is unchanged: #540 changed no CLI source.
- **Counts:** 302 variants planted (299 plant, 2 parse, 1 check), 62 unplantable, 364 in all.
- **Gate (by ruling, CI decides):** `validate_cli` 27/27, `clippy -p aethelgard-cli --all-targets -D warnings` clean, fmt ok, `rul23_ratchet` 10/10.

## Parked (2026-12-26T01:2xZ, the phone window closed)

> **Architect, 2026-12-26 (at the merge of #536):** this section is superseded. #536 merged at `1750c458` with the push it describes as next.

- **Pushed:** #536 is at `7244170b`. This branch is ahead of it, committed and clean, and nothing more is pushed. No token is live.
- **Ran:** shard 7's assignment locally at `ccc66d32`, all 263 green with 0 ignored (#536's body).
- **Running:** the prepush at this head, queued on the full-suite lock overnight.
- **Next:** if the prepush is green and main has not moved, the route guard, one push, `git fetch origin`, revoke, READY, and the architect sets the body from `~/.cache/aet-bus/aetver-pr-body.md`. Otherwise fix it, or merge main, and requeue.
