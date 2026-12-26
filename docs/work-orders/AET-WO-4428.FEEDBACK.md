# AET-WO-4428 FEEDBACK

Builder `aetver`. Base `main` `fe3a3788` (after #543, `fa2ee974`). Step 0 was posted read-only from `18e8aa4f` (bus, 2026-12-26T07:5xZ). Line numbers are at this branch's head.

**Status: stopped on D3-ii's reach** (WO §7, bus 2026-12-26T10:5xZ). Items 1–3 are built; D3-ii's stdout rule and D4 wait for the ruling. This file is finished after it.

## Rulings relied on

- **WO §0, architect 2026-12-26:**
  - "**D3-i, yes.** `check drc --spec` with `power` and an unknown `mcu.part` gives `UnknownPart` with `id` = the part, as every other path does. Plant it, so the test that pins it fails on today's `main`."
    - Allows `power_gate`'s mapping to go through `mcu_pin_table`. The plant turned out to be impossible through the CLI (F2), so unit tests hold it.
  - "**D3-ii, yes.** Exit `70` prints nothing on stdout, everywhere, as the CLI README's contract says." Its reach is asked (F4).
  - "**D4: exit `70` in both cases.**" Waits on F4.
  - Item 4: "Build it … only if the measured saving is at least 2 s or 10% of `verify`'s wall, whichever is larger. Otherwise record the measurement in FEEDBACK and don't build it." It is not built (F5).

## Findings

### F1. Items 1–3: one source each

- **Item 1:**
  - `aethelgard_eda::supply::load_of` is `pub`, and its message is `supply::no_pin_message`.
  - `limits_loaded` (`crates/aethelgard-cli/src/main.rs`) calls both. Its MCU lookup stays its own (the drawing, not the board).
- **Item 2:**
  - `supply::SUPPLY_TERMINAL_MISSING` is the one spelling. Its ten literals are gone, and `check_kinds::SUPPLY_TERMINAL_MISSING` re-exports it.
  - `supply::no_regulator` is the one "no regulator sources" refusal; it had three copies.
- **Item 3:**
  - `mcu_pin_table` (with `pin_table_refusal`) is the one mapping, and `unknown_part` the one `UnknownPart`, which `mcu_family` uses too.
  - All seven sites go through it: `generated_board`, `mcu_family`, `solve_spec_admitting`, `power_gate`, `acknowledgements_current`, `campaign::prepare_droop`, `pinout`. Each keeps its surface.
  - `quiet_solve`'s silence and the `#[cfg(test)]` `unwrap`s stay, as ruled.
  - `stop_of` is the one `(Refusal, code)` → `run::Stop` conversion. It had three hand-written copies (the `read_spec` callers), and now has six callers: those three and three table loads.
- **Bytes:** no reachable refusal moves. The one branch that changes is `power_gate`'s `UnknownPart`, and no input reaches it (F2).

### F2. D3-i: `check drc --spec`'s `id: null` cannot be reached (step 0 was wrong)

- **Step 0 said it was reachable at tier 1. It is not.** With `power` declared, the library's `validate` refuses an MCU part outside the power parts table's `mcu` rows (`PowerPartUnknown`) before `check drc` reads a pin table. The only `mcu` row, `STM32H753ZITx`, has a pin table.
  - Tried on an emitted `sentinel-02-power` board, with `NOTAPART` ("not in the power parts table"), and with `TLV803SDBZR` and `LMR33630ADDA` ("is not a mcu row").
- **Held instead by unit tests** in `main.rs`:
  - `an_unknown_part_is_the_specifications_with_the_part_as_id`: exit 2, `id` the part, `pin_table`'s words, and `mcu_family`'s refusal equal to it;
  - `a_table_failing_its_own_check_is_internal`: both internal kinds give exit 70.
  - **Mutants, each log read:** the mapping returning 2 for an internal kind (killed: left 2, right 70); `unknown_part` dropping `id` (killed: `None` against `Some("NOTAPART")`).

### F3. Item 1's "missing test" was not missing (step 0 was wrong)

- A mutant dropping the radio branch from `limits_loaded` (the load is always the MCU) fails three `validate_cli` tests: `a_crystal_boards_load_is_reported_not_judged`, `an_acknowledgement_whose_condition_changed_is_refused` and `an_mcu_part_with_no_pin_table_is_refused_by_validate_on_every_path`.
- **Why:** each validates `examples/sentinel-03.json`, whose `VDD_3V3_RF` limit is judged on U30.
- **The log read:** exit 2, `SupplyTerminalMissing`, "the load U1 has no pin on `VDD_3V3_RF`, so the drop limit on `VDD_3V3_RF` judges nothing".
- So no test was added; it would duplicate these.

### F4. Open: how far D3-ii's "exit 70 prints nothing on stdout, everywhere" reaches

- **Beyond the three paths D3-ii names,** these exit-70 paths print a refusal on stdout today:
  - `pinout.rs:58` (`UnsupportedPart`) and `pinout.rs:145`;
  - `main.rs`'s `board_tree` internal error and the twin's `Register` error;
  - `verify.rs:2322` (`ledger::build`, D4's path) and `verify.rs:2882`.
- One rule in `stopped()`/`emit` would move all of them, which is beyond the ruled bytes (§7). Asked: (a) the pin table's paths only, the rest a finding, or (b) every path.
- **Also asked:** `acknowledgements_current` turns a pin-table internal failure into `UnwitnessedAcknowledgementStale`, exit 2, the same shape as D4's case.

### F5. Item 4: measured, not built

- **Where:** in the pinned image at `c16020f5` (its production source equals main `a96e4d6d`'s), `capped-run --mem 16G`, under the full-suite lock, `--network none`.
- **Timings, three runs each:**
  - `validate --file examples/sentinel-03.json`: 0.14 / 0.13 / 0.14 s, exit 0. That is all of `checks()`, `acknowledgements_current`'s solve and ledger and `drawing_holds`' quiet solve included. Load 11.1.
  - `solve --file examples/sentinel-03.json`: 0.04 / 0.04 / 0.04 s.
  - `verify --spec examples/sentinel-03.json` (no scenarios): 1,652.8 / 1,613.1 / 1,570.2 s, exit 7 each, 606,082 B each. Load 8.6 / 7.0 / 5.6.
- **The arithmetic:** the saving is at most two solves and a ledger, under about 0.1 s. The floor is max(2 s, 10% of 1,570 s) = 157 s.
- **Not built.** The order and kinds of refusals are unchanged.

### F6. The adversarial pass (WO §5), so far

- **Method:** each mutant planted alone, its tests run, the failing assertion read in the log, then the source restored and touched (`/tmp/…/scratchpad/mut4428.py`, run 2026-12-26 12:4xZ, load about 5–7).
- **Killed (assertion read):**
  - a fifth copy of the no-pin message in the CLI, drifted: `a_drop_limit_on_a_domain_its_load_has_no_pin_on_is_refused_from_the_drawing` (`validate_cli.rs:687`, the literal);
  - `SUPPLY_TERMINAL_MISSING`'s value changed: that test (the kind, `:41`) and the two enumeration tests;
  - `check_kinds::SUPPLY_TERMINAL_MISSING` replaced by a drifted literal: the same three;
  - `no_pin_message`'s text changed: `:687`;
  - `load_of`'s radio branch dropped: the three tests of F3;
  - `mcu_pin_table` returning 2 for an internal kind, and `unknown_part` dropping `id`: the F2 unit tests;
  - `stop_of` dropping `id`: **survived** eight tier-1 targets (`adversarial_1301`, `cli_backlog_tier1`, `descriptors_tier1`, `emit_tier1`, `generate_tier1`, `outline_tier1`, `tools_tier1`, `via_ring_tier1`; 1,700 s). None reads the `id` of these `Stop`s, as none did for the three hand-written copies. The unit test `a_stop_carries_its_refusals_code_kind_id_and_message` was added; it kills it (`None` against `Some("NOTAPART")`).
- **Survives, explained:** `no_regulator`'s kind changed passes `validate_cli` and eda's unit tests. No validated specification reaches it: the IR refuses a voltage domain no regulator outputs first (`DomainWithoutSource`, `crates/aethelgard-ir/src/power.rs:1364`), so the three sites are late guards. Their literal was as unreached before this WO. Not a gap this WO can close from the CLI; recorded.
- **Waits on D3-ii/D4:** their mutants.
