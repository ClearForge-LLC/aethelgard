# AET-WO-4425 (0): predictions (written 2026-12-25, before any measurement)

**Base:** `main` `2d9f8337` (#524). Nothing below has been run on it; the binary is built (`target-4425-host/debug/aethelgard`) and not yet invoked. Every figure is from reading the code. Three read-only research notes fed these, each spot-checked against the file it cites: `~/.cache/aet-4425/r-kinds.{tsv,md}`, `r-1570.md`, `r-1446-1566.md` (kept outside the repo).

## Read before predicting (code, not run)

- `validate` (`main.rs:3859`) = `read_spec` (`read_input` then `parse_spec`, which ends in `Specification::validate`) and then five checks, each mapped to exit 2.
- `verify` (`verify.rs:2259`) calls the same `crate::read_input` (`:2265`) and the same `crate::parse_spec` (`:2269`) on the same bytes, and emits the refusal with the same `crate::emit`. It then runs `draws_a_board` (fab modes only), `solve_spec`, `generated` (the whole generated tree, the board emitted when `board.drawn`), the ledger, `ledger::stale`, `readiness::stale`, `readiness::drifted`, and only then any gate.
- `verify`'s own refusals go through `verify.rs:518` `refuse`, whose body has no `path` field.
- **Kinds `validate` can emit (r-kinds):** 2 `read_input` (`UnreadableInput`, `InputTooLarge`, exit 3), 4 `parse_spec` (`UnsupportedSchemaVersion` 2, `VariantMissing` 2, `SchemaViolation` 2, `InvalidJson` 3), 305 IR kind strings reachable from `Specification::validate` (301 plantable, 4 only from a malformed compiled-in table), and 7 from the checks: `UnknownPart`, `PartNotDrawable`, `UnwitnessedAcknowledgementStale`, `ConditionAcknowledgementDrifted`, `OutlineTooSmall`, `LoadNamesUndrawnPart`, `LoadPartOffRail`. 37 IR kind strings are not reachable from a specification's `validate` (33 only from `SolvedTopology::validate`, 2 `ForeignClock*` only from `ardupilot_clock::hold`, plus `VariantMissing`/`PartNotDrawable` reached the other way).
- `IrValidationError` has 194 top-level variants; seven nest a refusal enum (`Power`, `Hse`, `Pwm`, `PinDevice`, `Radio`, `Offboard`, `PinSpeedUnserved`).

## P1. The refusal table (`KINDS.md`)

Columns: kind · source · `validate` (kind, id, path, exit) · `verify` (kind, id, path, exit) · where `verify` refuses (before any gate / after a gate / never) · same (yes/no, and which field differs).

1. **Every `read_input`, `parse_spec` and IR kind:** `verify` refuses with the same kind, id, path, message and exit code as `validate`, before any gate (at the parse). That is 2 + 4 + 301 planted rows, all `same: yes`. The claimants field also agrees where present.
2. **`UnknownPart` (`mcu_pin_table`):** `verify` refuses at `solve_spec`, same kind, id (`mcu.part`), message, no path in either, exit 2, before any gate. `same: yes`.
3. **`PartNotDrawable` (`drawable`):** `verify` refuses in `generated` (the emitter's arm list), by the emitter's kind (`UnknownPart`), not `PartNotDrawable`, with no path, exit 2, before any gate. `same: no` (kind, id, path).
4. **`UnwitnessedAcknowledgementStale` (`acknowledgements_current`)**, ledger built: `verify` refuses at `ledger::stale` with the same kind and id and message, **no path** (`validate`'s is `acknowledge_unwitnessed[i].fields`), exit 2, before any gate. `same: no` (path).
   - **No ledger** (the specification does not solve, or the ledger cannot be built): `validate` refuses `UnwitnessedAcknowledgementStale` at `acknowledge_unwitnessed[0].fields`; `verify` refuses by `solve`'s own kind (exit 2), or by `ledger::build`'s kind with exit 70. `same: no` (kind, and exit in the second case).
   - **Generator refuses (`generable` false):** `validate` accepts the acknowledgement unjudged (`Ok(None)`); `verify` refuses at `generated` by the generator's kind. Not a `validate` refusal, so not a row; recorded.
5. **`ConditionAcknowledgementDrifted` (`conditions_current`):** `verify` refuses at `readiness::drifted`, same kind, id, message, no path in either, exit 2, before any gate. `same: yes`.
6. **`OutlineTooSmall` (`drawing_holds`):** `verify` refuses in `generated` (the emitter's `bound_holds`), same kind and id, message the same, **no path** (`validate`'s is `board.max_outline_um`), exit 2, before any gate. `same: no` (path).
7. **`LoadNamesUndrawnPart`, `LoadPartOffRail` (`drawing_holds`):** `verify` **never** refuses them. It runs every gate; plain `verify` on a planted Sentinel-01-class board exits 0 or by a gate's own verdict, not 2. `same: no` (the false pass, F11).
8. **The reverse direction:** `verify` refuses `ConditionAcknowledgementStale` (`readiness::stale`), which `validate` never checks. One row, recorded, not built.
9. **Two refusals at once** (a stale unwitnessed acknowledgement and `LoadPartOffRail`): `validate` names the stale acknowledgement (its check runs before `drawing_holds`); `verify` names it too, without its path.
10. **`board.drawn: false`:** `drawable` and `drawing_holds` judge nothing on it (`drawable_parts` returns early; `Drawing::of` is not reached for a declared outline? — predicted: `drawing_holds` still draws, `loads_drawn` judges it). Plain `verify` runs and reports each board gate `not_applicable`; `verify --fab-out` refuses `DrawsNoBoard`. A `LoadPartOffRail` planted on an undrawn board: `validate` refuses it, plain `verify` does not.
11. **Wall time:** the five checks on `examples/sentinel-03.json`, debug build on Furnace: `validate` 3–15 s in all, `drawing_holds` (one solve plus `Drawing::of`, no placement) under 10 s of it. Far under a gate's (ERC/DRC are minutes on Sentinel-03).
12. **No IR kind refuses differently** between the two commands: zero `same: no` rows outside the seven check kinds.

## P2. `roadmap.md:1446`, the two late refusals

13. **`bench-package-s03-bound` runs no `verify`** at the base (ci.yml:671–727: build, `emit`, `check fill --expect`, `extract` and `s03-expect.py windows`). The 42-minute `verify` the row names is now `bench-package-s03`'s (`verify --fab-out` with 17 scenarios). `monitor_untapped` is reached by neither on Sentinel-03, which binds U30 and U31.B through R92 and passes the tap since `4424`.
14. **Its time, main's last three green runs:** 38–46 min in all for `-bound`: image pull 1–3 min, build 4–8 min, `emit` 1–2.5 min, `check fill` 8–15 min, `extract` and windows 20–28 min. `bench-package-s03`: 38–50 min, almost all one `verify`.
15. **`monitor_untapped` cannot be judged from the specification:** `tap::judge` reads the routed copper and `tie_unfitted` the drawn footprints, and the refusal's message carries per-side copper reasons. It stays late, named (`1920`'s rule, `AET-WO-1920.md:101-102`).
16. **`SupplyTerminalMissing`:** its spec- and table-only cases (no regulator sources the domain; a part not in the power parts table; no pin of that name; not a regulator the gate models; no MCU) can be judged from the specification and move ahead with the same message. The board-read cases (a load with no pin on its side; no inductor joins SW) cannot without the drawing and stay late, named.
17. **`supply_tier1`'s `a_limit_on_a_domain_the_load_does_not_use_is_refused`** now costs one shared emit of the unsplit board (60–140 s), not a full extract (since `1920` O3). Moving its case ahead saves that test at most the emit, and only if it no longer needs the board at all.

## P3. `roadmap.md:1570`, rails below 3.3 V

18. **No committed specification or fixture puts a part with a nonzero `power_up_us` (`BMP581`, `ICM42688P`) on a rail below 3,300 mV.** Two have devices below 3.3 V, both on parts whose wait is 0: `imu-baro-1v8.json` (BME280, ICP10111, ICM20948 × 2 on `VDD_1V8`) and `sentinel-02-power.json` (U5 ICM20948 on `VDD_1V8`).
19. **So a refusal keyed on "nonzero wait and rail below 3,300 mV" changes no committed test's outcome**, including the ~10 cli targets that read `imu-baro-1v8.json` through `generate` and `verify`. A refusal keyed on the rail alone would break them (`generate_tier1.rs:207`, `own_models_tier1.rs:54`, `cli_backlog_tier1.rs:499/659/731`, `kernel_scar.rs`, and others): that is not proposed.
20. **The threshold reads the domain's nominal millivolts** (the value `power_up_us`'s 2.64 V span is 80 % of: 3,300 × 0.8). A rail at exactly 3,300 mV passes; 3,299 mV refuses. Tolerance is not read (a 3.3 V ±5 % rail is the case the wait was derived for).
21. **Commands that reach `power_up_us` today:** `generate` (`--spec`), `verify` (every mode, through `generated` at `verify.rs:2297`, then `ledger::twin_limits` at `:2310`) and `prove --spec` (through `generate::board_tree`). Not `validate`, `solve`, `emit`, `extract`, `simulate`, `campaign` or `generate hwdef`. Measured with a planted BMP581 on a 1.8 V rail: those three accept it today and write a 2,341 µs wait; the others never mention one.
22. **`firmware.rs:489`/`:525` cannot see a device's rail:** the solved devices carry no supply, `SolvedPower`'s consumers carry a name string and a floor (not the rail), and with `power: null` there is no device-to-rail fact at all. svd-hal may not read `Specification` (`RUL-16`). So the ruled refusal cannot live inside `firmware.rs` without plumbing the domain (a topology field, moving `topology_sha256`). **This is a question for the architect (Q1 below), not built either way until answered.**

## P4. `AET-WO-4424.FEEDBACK.md:183`, `--rows`' sense rows

23. **The fix needs no new input:** `fill.rs:115-125` reads the board as `extract` does (`extract::read_tree` on the prepared tree and the stack) only when `--expect` is given; `--rows` has the same tree and stack in hand.
24. **`check fill --rows` on Sentinel-03 at the base** writes the `a3` block's rows less exactly one: `sense U32.1 GND F.Cu` (s03-bound-fill.tsv:302). With `--rows` deriving senses, the `a3` block regenerates byte-identical.
25. **The file's header comment** (`s03-bound-fill.tsv:8-9`, "`--rows` alone writes none") becomes untrue after the fix. Changing it moves a byte of `ci/expect/`; leaving it leaves a false comment. A question (Q3).
26. **The `base` block** (the board with its sense keep-out stripped by `spike/4424/s2/strip-sense.py`): CI never measures it (`--expect` reads it as a stored expectation). `--rows` with senses on that board either derives `sense U32.1` (the sense branch is routing, not the keep-out) or refuses; I predict it derives it, so a regenerated `base` block would gain one row. The base block is not regenerated by this work order unless you say so.

## P5. Not built: `roadmap.md:1566`

27. The proposal (`NOT-JUDGED.md`) covers `foreign_dshot_period_unread` (a `simulate --foreign` error finding, `renode/foreign.rs:714`, never in `verify`'s readiness) and `validate`'s `hse_load` (informational, exit 0). **The roadmap row's "`4418` I3 (b), deferred" does not match the record:** `AET-WO-4418.FEEDBACK.md` I3 reads "Informational, exit 0 (ruled (a))"; "(b)" is the other option in `spike/4418/RESULTS.md:115`.

## Questions I expect to put on the bus with the table

- **Q1 (`:1570`):** where the refusal lives, since `firmware.rs` cannot see the rail. Lean: an IR function and type (`RUL-16`) judged at the cli's generator entry (`generate::tree` and `board_tree`, both holding the specification), which covers `generate`, `verify` and `prove`; `ledger.rs:1926` is reached only after it in `verify`. That needs `crates/aethelgard-cli/src/generate.rs` in the fence.
- **Q2 (placement):** the shared check in `verify` right after the parse, before `draws_a_board` and the solve, rather than after the solve, so that every refusal `validate` makes is named first and identically (P1 3, 4); its solve is a second solve, priced by P1 11.
- **Q3 (`--rows`):** the TSV's header line 9.
