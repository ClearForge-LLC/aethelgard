# AET-WO-5105 step 0: predictions, committed before any plant runs

**Base:** main `ec065eb2`. Every `file:line` is main's. **Written:** 2026-12-26 ~19:10Z, after reading the code, a read-only survey and the interim posts of 5103 (aet1325) and 5104 (aet3310). Nothing has run yet.

## The plants (no chip fact is written)
- **P1, the F405:** `examples/sentinel-01-minimal.json`, with only `mcu.part` set to `STM32F405RGTx` (5103's `runs/f405.json`).
- **P2, the `RP2350A` row:** `examples/sentinel-01-minimal.json`, with only `mcu.part` set to `RP2350A`. 5104's spec A also drops the SPI flash. The copied power row is a probe-state edit of the embedded table, so it is not a plant on the unpatched tree.
- **P3, an unknown string:** `NOPE123` on `sentinel-01-minimal`, and again on `sentinel-02-bench`. The committed plant `cli::UnknownPart` uses the second base. I expect the two bases to give different kinds; both are recorded.
- **Topology-file gates** (`generate hwdef`, `check pinout`): the plant is the H7's solved topology with `mcu` edited to each part.
- **The library layer:** each public entry is called directly with the plant part. For a gate that takes a pin table, the H7 table is relabelled to the plant part. That is synthetic (5104 did the same); no F405 data is copied.

## Known before this step, not predicted (from 5103 and 5104)
- **CLI:**
  - `validate`, `solve` and `emit` refuse P1 on `sentinel-01` by name as `PowerPartUnknown` at `mcu.part` (5103 `f405.main.*.out`). `generate` emits first, so it refuses the same way.
- **Probe state** (a `Family` variant added, the part's pin table, a renamed power row):
  - `solve` accepts and answers with H7 facts (5103 B6; 5104 step 10, after relaxations);
  - `emit` accepts once its `matches!` is widened (5103 B7);
  - `generate` accepts once the speed table is renamed (5103 B8);
  - `validate` accepts `RP2350A` once a power row is copied (5104 step 5).

## Predicted, on unpatched main

| Gate (entry) | First part read | P1 / P2 / P3 on `sentinel-01` | P3 on `sentinel-02-bench` | Before any computation? | What turns it into a lie (probe state) |
|---|---|---|---|---|---|
| `validate` (`main.rs:3837`) | `parse_spec`'s library `validate()` (`main.rs:4349`), then `mcu_family` (`main.rs:3879`) | `PowerPartUnknown`, exit 2 | `UnknownPart`, exit 2 | yes | a power row for the part (5104 step 5) |
| `solve` (`main.rs:4163`) | `parse_spec`, then `pin_table` (`main.rs:4399`) | `PowerPartUnknown` | `UnknownPart` | yes | a `Family` variant plus a pin table; `solve.rs:53`, `:64` and `offboard.rs:401` then default to H7 |
| `emit` (`main.rs:4425`) | as `solve`, then `schematic.rs:1763` | `PowerPartUnknown` | `UnknownPart` | yes | widening `schematic.rs:1763`; the symbol `schematic.rs:811` is a constant |
| `generate` (`main.rs:4624`) | as `solve`, then `board.rs:1936` | `PowerPartUnknown` | `UnknownPart` | yes | renaming the speed table; `platform.rs:838` writes `stm32h753.repl` |
| `generate hwdef` (`hwdef.rs:42`) | `t.validate()`, then `family::of` (`hwdef/lib.rs:483`) | `UnknownMcu`, by name | — | yes | an arm for the family (5104 refused it on purpose) |
| `check pinout` (`pinout.rs:93`) | `pin_table(PART)` is the H7's (`pinout.rs:107`), then `PartMismatch` (`pincheck/lib.rs:491`) | `PartMismatch`, exit 2 | — | yes | — |
| `check speeds` (`speeds.rs:92`) | `crate::solved` | as `solve` | as `solve` | yes | renaming the speed table |
| `check support` (`main.rs:1601`) | `read_spec`, then `support::row` (`support.rs:379`) | `PowerPartUnknown`, or the support row's miss | ? | yes | a power row |
| `check drc --spec` (`main.rs:1731`), `prove --spec` (`main.rs:1818`) | `pin_table` | as `solve` | `UnknownPart` | yes | a pin table |
| `verify` (`verify.rs:2259`) | `crate::checks`, then `solve_spec` | as `validate` | `UnknownPart` | yes | as `solve` |
| `extract` (`extract.rs:509`) | `solve_spec` (`extract.rs:517`) | as `solve` | `UnknownPart` | yes | as `solve` |
| `simulate --firmware --spec` (`main.rs:696`) | `solved`, then `guard.rs:239`'s literal | as `solve` | `UnknownPart` | yes | the guard's literal holds |
| `campaign` (`campaign.rs:1283`) | `solve_spec_admitting`, `pin_table` (`campaign.rs:521`) | as `solve` | `UnknownPart` | yes | as `solve` |
| `build` (`firmware.rs:662`) | **none**: it takes a crate directory | accepts any crate | — | no part read | always; it trusts what `generate` wrote |
| `simulate` platform only (`main.rs:2550`) | **none**: it takes a `.repl` | accepts | — | no part read | always |
| library `Specification::validate` | `supervisor`, `pin_devices`, `off_domain`, `offboard`, by row | `PowerPartUnknown` | **accepts** (no part check, by its contract, `lib.rs:3460`) | — | — |
| library `solve` with a relabelled table | `solve.rs:543` (`PartMismatch` only against the table) | **accepts with H7 facts**; the default at `solve.rs:53` | accepts | **no** | already a lie at the library layer |
| library `emit`/`design` | `schematic.rs:1763` | `UnknownPart`, by name | | yes | widening the `matches!` |
| library `board_tree` / `generate::tree` | `board.rs:1936` | `SpeedTableMismatch`, incidental | | yes | renaming the speed table |
| library `aethelgard_hwdef::generate` | `hwdef/lib.rs:483` | `UnknownMcu` | | yes | an arm |
| library `pincheck::named` | `pincheck/lib.rs:483` | `UnsupportedPart` | | yes | an arm |

**Not yet traced** (each will be measured or read before the table is posted): `check fill`, `check erc`, `init`, `replay`, `attribute`, `propose`, `doctor`, `mcp`, and `check support`'s CLI kind.
