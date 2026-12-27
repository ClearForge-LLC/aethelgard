# AET-WO-5105 FEEDBACK: every gate refuses a part it cannot model

**Base:** main `ec065eb2`, with main `4803c3ef` (#548) merged at `5c96a234`. **Branch:** `wo/aet-5105-refuse-unmodelled`. **Records:** `spike/5105/`:
- `PREDICTIONS.md`, committed first (`954df92d`);
- `STEP0.md`, the gate list measured;
- `runs/main/` and `runs/after/`, from `plants.sh`, the CLI plants on main and on this branch;
- `runs/lib-probe-main.txt`, from `lib_probe.rs`, the library entries on main;
- `mutants.py`.

Findings are numbered, each **finding · where · recommendation · decision needed, and from whom**.

## Rulings relied on

- **Kickoff, architect 2026-12-26T18:50Z** (bus): "Step 0: the gate list, predicted, then confirmed with the three plants. Post it, then build. No H7 byte may move."
- **Amendment 1, architect 19:40Z** (`AET-WO-5105.md`, PR #549):
  - **Q1 (a):** `PartNotModelled` comes first, superseding `AET-WO-5102` ruling (c) for non-H7 parts only.
  - **Q2 (a):** `build` and `simulate --platform` leave the list.
  - **Q3:** `Specification::validate` refuses a part no gate models.
  - **Q4:** the three per-gate kinds are folded, and their dead arms go in the reduction pass.
- **Q5 (a), architect 20:12Z** (bus): "Build (a). A CLI command that reads a specification refuses at the library `Specification::validate`, with gate \"validate\", so validate and verify stay byte-alike and the enumeration is not relaxed. Each library entry names its own gate. Topology-reading commands name themselves. Use the plants as you described. Quote this ruling in FEEDBACK." I asked because the enumeration compares the whole error object (`enumeration/mod.rs:205`).

## The gate table

`STEP0.md` holds every row with its `file:line` and what it reads. On this branch, measured (`runs/after/table.tsv`):

| Gate | P1 `STM32F405RGTx`, P2 `RP2350A`, P3 `NOPE123` (sentinel-01-minimal); P3b `NOPE123` (sentinel-02-bench) | The call | Its mutant |
|---|---|---|---|
| `validate`, `solve`, `emit`, `generate`, `check speeds`, `check support`, `check drc`, `check fill`, `extract`, `verify`, `simulate --spec`, `campaign`, `prove` | exit 2 `PartNotModelled`, naming `validate`, for all four | `Specification::validate`'s first step (`ir/src/lib.rs`, `validate_admitting`) | M1 killed |
| `generate hwdef --topology` | exit 2 `PartNotModelled`, naming `generate hwdef` (P1–P3) | `hwdef::generate`'s first act | M6 killed |
| `check pinout --topology` | exit 2 `PartNotModelled`, naming `check pinout` (P1–P3), also for a topology its own `validate` would refuse | `pinout.rs`, before the topology's `validate`; then `pincheck` `named`, the table's part then the topology's | M11, M7, M8 killed |
| library `aethelgard_ir::solve` | `PartNotModelled`, naming `solve`, before its own `validate` | `solve_inner`'s first act | M2 killed |
| library `eda::schematic::emit` | naming `emit` | `place`, before its `validate` | M3 killed |
| library `eda::extract::lines` (the emitter's `design` without `place`) | naming `emit` | `design` | M4 killed |
| library `svd_hal::board::generate`, `board::pin_speeds`, `board::register_fields` | naming `generate` | `Plan::new`'s first act; it is the only gate for the other two (review B1) | M5 killed, by the `pin_speeds` plant |
| library `svd_hal::board::check_silicon` (public; `generate` runs it after `Plan::new`) | naming `generate` | its first act | M12 killed |
| library `twin::platform::emit` | naming `twin platform` | `emit_opened`'s first act | M9 killed |
| the predicate itself | | `family::modelled`'s refusing arm | M10 killed |
| `build`, `simulate --platform` | read no part (Q2 (a)): left out | | |

The library rows are planted on both bases with the H7's own solved inputs and only the part edited (`crates/aethelgard-cli/tests/enumeration/gates.rs`). The CLI rows `validate`, `solve`, `emit`, `generate`, `check speeds`, `verify`, `check drc`, `generate hwdef` and `check pinout` are planted there too. The enumeration's `ir::PartNotModelled` holds `validate` and `verify` alike on seven plants.

- **F1. Two library gates lied on main, and the mutants show it.** · M5, M9 · none.
  - Without its call, `svd_hal::board::generate` writes an H7 firmware crate for an F405 topology (`ok`).
  - Without its call, `twin::platform::emit` writes the H7's platform for one (`ok`).
  - Neither had any part check on main (`STEP0.md` L4 and L6). Each now refuses first.
- **F2. How the plants are made, plainly.** · `gates.rs` · none.
  - No chip data was added.
  - The F405's "own pin table" exists only as the H7's table relabelled `STM32F405RGTx`, at the library entries.
  - `RP2350A`'s "copied power row" was not built: it needs an embedded-table edit, and the one-MCU-row guard (`power_parts.rs:3247`) refuses it.
  - What a plant shows is the refusal at each gate's entry. That "a family with a pin table but no clock model is refused" is held by `models`' match having no wildcard, so a second `Family` variant fails to compile there. No plant shows it.

## Every prediction scored

Step 0's predictions are scored in `STEP0.md` § "Predictions, scored":
- **Right:** 18 rows.
- **Missed:** 2 (`check drc` on sentinel-02, and the library `solve` on sentinel-01).
- **Not scored:** 4.
- **New:** 2, among them `twin::platform::emit`, a lie that had not been predicted.

For the build: I predicted that every CLI gate would refuse every plant as `PartNotModelled` with the H7 unmoved. Measured: right, all 15 gates and 4 plants (`runs/after/table.tsv`).

## What moved (Amendment 1, Q1 (a) and Q4)

**No H7 byte moved:**
- **CLI verdicts:** all 28 of `plants.sh`'s H7 and H7b outputs are byte-identical to main's, once the output directory's name (`gen-main` against `gen-after`) is normalized. Both tables' H7 rows are identical.
- **Generated files:** the 20 files `emit` and `generate` write for the H7 (`h7`, `h7b`, `h7-tree`) are identical, as is the H7's solved topology.

**Moved, for non-H7 parts only:**
- **The plant** `refusal-plants.jsonl:6`, `cli::UnknownPart` (`/mcu/part` = `NOTAPART` on sentinel-02-bench), is re-keyed `ir::PartNotModelled`. Six rows are added: P1–P3 on both bases.
- **`check_kinds::ALL`** drops `UnknownPart`: 8 kinds become 7. Its doc sentence on the pin-table kind goes with it.
- **The CLI's `mcu_family`** (`main.rs`) is removed with its doc, which quoted 5102 (c): "no refusal's kind, text, exit code or order moves". `checks()` ran it only after `parse_spec`'s `validate`, which now refuses first, so it was dead.
- **`Specification::validate`'s contract** (`lib.rs`): "does not check that a part … exists" becomes "first, an `mcu.part` that no gate models is refused as `PartNotModelled`". The IR README gains step 0.
- **Folded kinds:**
  - eda `EmitError::UnknownPart` for the MCU is now `EmitError::PartNotModelled`. `UnknownPart` stays for devices, and for the held part on a foreign table.
  - hwdef's `UnknownMcu` at `generate`'s head is now `Refusal::PartNotModelled`. Its other site, `mcu_row`'s missing row, is folded into `PartNotModelled` too, and the variant is removed (Q4; review nit).
  - pincheck's `UnsupportedPart` is removed, and `PartNotModelled` replaces it, exit 2 (`AET-WO-5102` F3). The CLI README's rows follow, and the exit-70 list no longer names `check pinout`. On main, `UnsupportedPart` at 70 could not be reached from the CLI: it always loads `PART`'s table, so an F405 topology met `PartMismatch` at 2 first. #557's exit-70 contract case for it is removed, not repointed (architect 06:35Z, correcting the 06:10Z note). I had first followed the 06:10Z note and split the exit, keeping 2 for the topology's part and 70 for `admit`'s. The split and its two mutants (M13, M14) are withdrawn.

**Tests moved, each with its doc citing 5105:**
- `ir/tests/solve.rs`:
  - `PART` was `TEST_PART`, solved as the H7's family under the default. It is relabelled to `STM32H753ZITx`, so its family is unchanged.
  - `a_part_with_no_family_gets_exactly_the_h7s_reserved_pins` becomes `the_held_part_gets_exactly_the_h7s_reserved_pins`.
  - `a_part_no_family_holds_is_not_solved` is new.
  - `an_invalid_specification_hash_or_part_is_refused_before_the_search`: `PartMismatch` is now planted with a foreign table, not a foreign spec.
  - `the_pull_up_floor_at_3v3_and_400khz`: past the 1,517 Ω floor, the held part's MCU row refuses the 50 % domain (`DomainOutsideConsumer`), a later step. `TEST_PART` had no row. The floor's boundary, 1,516 Ω refused, is unchanged.
- `ir/src/solve.rs`, the differential module: both tables and the spec are relabelled from `T` to the H7 string. The shared-only-pin fixture's MISO pins move from port C to port D, because the held part's analog pads are `PC2` and `PC3` (`analog_pads`), which no digital MISO is offered.
- `ir/tests/validate.rs`:
  - The `mcu.part` row of `refuses_invalid_identifiers_at_every_path` goes.
  - `identifier_boundaries` moves from `mcu.part` to `voltage_domains[0].id`, with every bad and every good value kept. The good ones are checked with the domain renamed wherever it is named.
  - `an_mcu_part_is_judged_by_the_predicate_before_its_shape` is new.
- `ir/tests/offboard.rs`: `an_mcu_with_no_row_is_refused_where_the_row_is_needed` becomes `…_whether_or_not_the_row_is_needed`. It was `PowerPartUnknown` where needed and accepted where not. It is now `PartNotModelled` in all three configurations.
- `ir/tests/pin_devices.rs`: `an_unknown_mcu_is_refused_at_mcu_part` was `PowerPartUnknown` and is now `PartNotModelled`. The sentinel-02 case was accepted and is now refused.
- `hwdef/tests/generate.rs`: `a_part_with_no_family_is_refused_as_unknown_mcu` becomes `a_part_with_no_family_is_not_modelled`.
- `pincheck/tests/check.rs`:
  - `a_pin_table_whose_part_has_no_family_is_unsupported` was `UnsupportedPart` and is now `PartNotModelled`.
  - `a_topology_naming_another_mcu_is_refused` was `PartMismatch` and is now `PartNotModelled`.
- `cli/tests/parts_arms_tier1.rs` `a_part_with_no_family_is_not_drawn`: `PartNotModelled` for the three foreign parts, and `UnknownPart` kept for the held part on a foreign table.
- `cli/tests/pinout_tier1.rs`: `a_pad_claim_is_refused_whatever_the_topology_calls_its_mcu` and `a_topology_refusal_is_reported_beside_an_unreadable_elf` were `PartMismatch` and are now `PartNotModelled`. The latter's order holds: refused before the ELF is read.
- `cli/tests/solve_cli.rs` `an_unknown_part_is_exit_2`: was `PowerPartUnknown`, now `PartNotModelled`.
- `cli/tests/validate_cli.rs` `an_mcu_part_with_no_pin_table_is_refused_by_validate_on_every_path`: was `UnknownPart` in `pin_table`'s words with no path, now `PartNotModelled` at `mcu.part`.
- **The `RUL-23` ratchet** is lowered and rewritten (`rul23-baseline.tsv`, six rows down, none up). The H7 defaults and `matches!` gone remove ST tokens from neutral functions.

## Findings

- **F3. The CLI's `pin_table` `UnknownPart` arms** (`main.rs` `prove`, and `solve_spec_admitting`) are unreachable with one family, since `validate` refuses first. · keep · none.
  - They go live when a second family is modelled before its pin table exists.
  - The reduction pass's agent leaned to removing them. I kept them by its own rule for the other future guards.
- **F4. Further arms unreachable today but live with a second family, all kept:**
  - pincheck `PartMismatch` (both parts are now the one held string);
  - offboard step 26's "MCU row missing" `PowerPartUnknown`;
  - `plain(&mcu.part)` at `validate` step 2.

  · reduction pass · none.
- **F5. The part string `STM32H753ZITx` has homes beside `family::of`:** `svd-hal` `PART`, `pincheck::PART`, and `twin/guard.rs`'s package arm. · a later extraction · architect, when a second family is held.
- **F6. `spike/4425/plants/enumerate.py` no longer runs on main.**
  - It fails with `ir::Envelope: no kind arm`, since #543 hand-extended the fixture for the Envelope kinds.
  - This work order extends the fixture by hand the same way (row 6 re-keyed, six rows added), as #543 did.
  - **Recommendation:** the generator learns the `envelope` enum and `ir::PartNotModelled`, or is retired. · architect.
- **F8. Public helpers that read no part but compute H7 facts from a topology** (adversarial pass): `twin::platform::instances`, `spi_wiring`, `clocked`, `timer_hz`, `unclocked`; `eda::support::judge` (fails closed through `row()`); `pincheck::refuse_unjudged_gpio`. The independent review (architect, 06:35Z) adds `vos::judge_generated`, `kernel_clock::check`, `twin::boot::expected` and `twin::serial::ports`. The CLI reaches each only after a solve, so with the H7. Not gated: they are not gates on step 0's list, and gating each is more calls and plants than this work order's scope. · backlog · architect, whether a helper's caller or the helper holds the predicate.
- **F7. A reader of generated text** for `build` and `simulate --platform` (Q2 (a)): a crate or `.repl` names the part only as text (`link.x`, `firmware/Cargo.toml`, the `.repl`), never as a field. · backlog · architect, if wanted.

## Gates

- **Adversarial pass** (a fresh subagent, read only; each finding checked against the code before acting):
  - *Important, fixed:* `check pinout` validated the topology (`pinout.rs`, `SolvedTopology::validate`, whose analog pads are the part's) before `admit`'s predicate, so a non-H7 topology that also broke `validate` got that refusal. The CLI now asks first; the plant is the topology with two nets on one pin (M11's kill: `DuplicatePin`).
  - *Important, fixed:* `svd_hal::board::check_silicon` is public and ran the H7's RM0433 rules on any topology. It now asks first (M12's kill: `ok`).
  - *Caught by the gate, fixed:* the comment I put on that call named the family and its reference manual, a new ST-token line in a neutral item. The RUL-23 ratchet failed the second prepush on it (`board.rs fn check_silicon 16 -> 17`); the comment no longer names either. I had not rerun the ratchet after that edit.
  - *Important, fixed:* `the_pull_up_floor_at_3v3_and_400khz` had lost its pass side at the wide tolerance. Kept: at 90 permille, which the held part's row admits, 1,065 ohms is refused and 1,066 ohms solves.
  - *Reported:* F8 (helpers), F4 (`PartMismatch` and the other future guards), and that the `identifier_boundaries` good values are checked with the domain renamed everywhere rather than one field set.
  - *Nothing found:* no H7 byte or order can move (the predicate is a no-op for the held string); no new chip fact; no plant passes with its call dropped.
- **Reduction pass (diff,** a fresh subagent, read only; I applied what survived checking**):** −25 net · 0 duplicates removed · 1 dead path removed (nine `Gate` variants no caller built, and the `check_kinds` doc's `UnknownPart` sentence) · 3 protected kept (`belt-and-suspenders:` in `Model::new`, `reserved_refusal`, `hand_free`) · 3 findings above (F3, F4, F5). Its lean to remove the CLI's `pin_table` arms (F3) I did not take.
- **Mutants:** 12 of 12 killed on the final tree (`57719ad1`; `spike/5105/mutants.py`, every kill's log read), one per call. M11 and M12 came after the adversarial pass.
  - **The earlier "12 of 12" was wrong for M5** (independent review B1). That run came before M12 put the same refusal in `check_silicon`, which `generate_with` runs right after `Plan::new`. On the tree as pushed, M5 survived: no plant told the two apart. `Plan::new` is also the only gate for `board::pin_speeds` and `board::register_fields`, which, with M5 applied, gave the H7's pin speeds and register fields for an F405 topology. Both are now planted, and M5 is killed at the `pin_speeds` plant (`ok`).
  - **M6** is now killed only by the CLI's malformed-topology plant (`InvalidTopology`). With `UnknownMcu` folded, `mcu_row` refuses `PartNotModelled` by the same gate when the head call is dropped, so the library plant cannot tell them apart.
  - Each kill's assertion is at its own gate's line.
  - Each shows what the dropped call let through: the old kinds (`PowerPartUnknown`, `UnknownPart`, `PartMismatch`, `DuplicatePin`, `InvalidTopology`), another gate's name, or `ok` (M5, M9, M12).
  - Every source was restored byte for byte and touched.

## Cost

| What | When (UTC, commit stamps) |
|---|---|
| Step 0: predictions, records | 18:54Z (`954df92d`), 18:59Z (`28c54173`) |
| Build: main merged, predicate and calls, tests moved, plants, mutants, docs | 19:38Z–20:06Z (`5c96a234`–`5f3be138`) |
| Reduction | `79041725` |
| Adversarial fixes, M11 and M12 | the commit after it |

- **Builds:** one debug build of each state, plus test builds, all capped at 32 GiB, swap 0. No suite lock before prepush.
- **Crate diff:** 31 files, +581 −148, generated fixtures included. That is under the 2,000-line stop.
