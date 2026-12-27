# AET-WO-5105 step 0: the gate list, measured

**Base:** main `ec065eb2`. Every `file:line` is main's. **Predictions:** `PREDICTIONS.md`, committed at `954df92d` before anything ran.
**Records:**
- `runs/main/`: the CLI plants, from `plants.sh`, on the debug build of `ec065eb2`. `table.tsv` holds the gate, plant, exit and kind; `<gate>.<plant>.out` holds each answer.
- `runs/lib-probe-main.txt`: the library plants, from `lib_probe.rs`, run once as a throwaway test.

## The answer in one paragraph

**On unpatched main, no CLI gate lies.** Every gate that reads a specification refuses all three plants before it computes anything from the part, but never in one kind, and never naming the gate:
- on `sentinel-01-minimal`, `PowerPartUnknown`;
- on `sentinel-02-bench`, `UnknownPart` (the pin table's words);
- at the topology gates, `UnknownMcu` or `PartMismatch`.

**Below the CLI, the library already lies.** `Specification::validate` accepts all three by its contract (`lib.rs:3460`). `aethelgard_ir::solve`, given a table labelled with the part, returns the H7's clock tree for an F405, an `RP2350A` and `NOPE123` alike (`solve.rs:53`, `:64` and `offboard.rs:401` default to H7). `twin::platform::emit` writes the H7's platform for any `mcu`.

**The CLI lies only in the probe states** 5103 and 5104 measured: a `Family` variant added, plus a pin table or a power row. There, nothing between `family::of` and the H7 constants asks whether this gate models the family.

## The gate table

Exit and kind are measured on `ec065eb2` (CLI) and from the library probe. **Plants:**
- **P1:** `STM32F405RGTx`.
- **P2:** `RP2350A`.
- **P3:** `NOPE123`.
- **A1:** the plants on `sentinel-01-minimal`.
- **A2:** on `sentinel-02-bench`. Only P3 ran at the CLI there; P1 and P2 ran in the library probe.

| # | Gate | Entry | First part read | A1: P1, P2, P3 | A2 | Refused before computing? | What makes it lie |
|---|---|---|---|---|---|---|---|
| 1 | `validate` | `main.rs:3837` | `parse_spec`'s `validate()` (`main.rs:4349`), then `mcu_family` (`main.rs:3879`) | 2 `PowerPartUnknown` | 2 `UnknownPart` | yes | a power row (5104 step 5) |
| 2 | `solve` | `main.rs:4163` | `parse_spec`, `pin_table` (`main.rs:4399`) | 2 `PowerPartUnknown` | 2 `UnknownPart` | yes | a family and a pin table: the H7 defaults (5103 B6) |
| 3 | `emit` | `main.rs:4425` | as 2, then `schematic.rs:1763` | 2 `PowerPartUnknown` | 2 `UnknownPart` | yes | widening `schematic.rs:1763` (5103 B7) |
| 4 | `generate` | `main.rs:4624` | as 2, then `board.rs:1936` | 2 `PowerPartUnknown` | 2 `UnknownPart` | yes | renaming the speed table (5103 B8) |
| 5 | `check speeds` | `speeds.rs:92` | `crate::solved` | 2 `PowerPartUnknown` | 2 `UnknownPart` | yes | as 4 |
| 6 | `check support` | `main.rs:1601` | tools, then the spec | 2 `PowerPartUnknown` | 4 `ToolMissing`: the tool check comes first | yes (a tool check computes nothing) | a power row |
| 7 | `check drc --spec` | `main.rs:1731` | tools, then `pin_table` (`main.rs:1746`) | 2 `PowerPartUnknown` | 4 `ToolMissing`, as 6 | yes | a pin table |
| 8 | `check fill` | `fill.rs` | tools, then the spec | 2 `PowerPartUnknown` | 4 `ToolMissing`, as 6 | yes | as 7 |
| 9 | `extract` | `extract.rs:509` | `solve_spec` (`extract.rs:517`) | 2 `PowerPartUnknown` | 2 `UnknownPart` | yes | as 2 |
| 10 | `verify` | `verify.rs:2259` | `crate::checks`, then `solve_spec` | 2 `PowerPartUnknown` | 2 `UnknownPart` | yes | as 2 |
| 11 | `simulate --firmware --spec` | `main.rs:696` | `solved`; then `guard.rs:239`'s literal | 2 `PowerPartUnknown` | 2 `UnknownPart` | yes | the guard's literal `"STM32H753ZITx"` holds until it is widened |
| 12 | `campaign` | `campaign.rs:1283` | `solve_spec_admitting` (`campaign.rs:755`) | 2 `PowerPartUnknown` | 2 `UnknownPart` | yes | as 2 |
| 13 | `prove --spec` | `main.rs:1818` | `pin_table` (`main.rs:1831`) | 2 `PowerPartUnknown` | 2 `UnknownPart` | yes | as 2 |
| 14 | `generate hwdef` | `hwdef.rs:42`, `hwdef/lib.rs:477` | `family::of` (`hwdef/lib.rs:483`) | 2 `UnknownMcu` (a topology plant) | | yes | an arm for the family |
| 15 | `check pinout` | `pinout.rs:93` | the H7's table (`pinout.rs:107`), then `pincheck/lib.rs:491` | 2 `PartMismatch` (a topology plant) | | yes | — |
| 16 | `build` | `firmware.rs:662` | **none**: it reads a crate directory | — | — | no part is read | it trusts what `generate` wrote. The crate records the part only in `link.x`, `firmware/Cargo.toml`, `.cargo/config.toml` and the `.repl`, never as a field |
| 17 | `simulate --platform` only | `main.rs:2550` | **none**: it reads a `.repl` | — | — | no part is read | as 16 |
| L1 | library `Specification::validate` | `lib.rs:3466` | by row only (`supervisor`, `offboard`, `pin_devices`, `off_domain`) | `PowerPartUnknown` | **ok, all three** | — | **lies now**, by its doc's contract |
| L2 | library `aethelgard_ir::solve` | `solve.rs:426` | `solve.rs:543` compares the part with the table only | `PowerPartUnknown` (its `validate`) | **ok, all three, with the H7 clock** (`d1cpre`, PLL1…) | **no** | **lies now**: the defaults `solve.rs:53`, `:64` and `offboard.rs:401` |
| L3 | library `eda::schematic::emit` | `schematic.rs:1038` | `schematic.rs:1763` | | `UnknownPart` (`EmitError`), by name | yes | widening the `matches!` |
| L4 | library `generate::tree` / `board_tree`, `svd_hal::board::generate` | `generate.rs:220`, `:260`; `board.rs:537` | `board.rs:1936` | | `SpeedTableMismatch`, incidental | yes | renaming the speed table |
| L5 | library `aethelgard_hwdef::generate` | `hwdef/lib.rs:477` | `hwdef/lib.rs:483` | | `UnknownMcu`, by name | yes | an arm |
| L6 | library `twin::platform::emit` | `platform.rs:648` | **none** | | **ok, all three**: writes `stm32h753.repl` (`platform.rs:838`) | **no** | **lies now** |
| L7 | library `pincheck::judge` | `pincheck/lib.rs:518` | `named` (`pincheck/lib.rs:483`) | | `UnsupportedPart` (by the code; not probed, `named` is private) | yes | an arm |

**Read, and not a part gate:**
- `init` writes a template; `doctor` reads tools; `check erc` reads a schematic, no specification.
- `mcp` runs the binary, so it takes the CLI's gates.
- `replay` and `attribute` read archives and committed H7 examples (`campaign.rs:3123`, `:3139`).
- `propose` writes a scenario.
- The `pin_table(..).unwrap()` sites at `analog.rs:1316` and `renode.rs:4993`, `:6678` and `:6965` are reached only after `solve_spec` has passed.

## Predictions, scored

The predictions table has 21 rows. `check drc` and `prove` share one; `check fill` was on the untraced list.

| Outcome | Rows |
|---|---|
| **Right**, in every base measured | `validate`, `solve`, `emit`, `generate`, `check speeds`, `extract`, `verify`, `simulate --spec`, `campaign`, `generate hwdef`, `check pinout`; `prove` (A1 and A2); `check support` A1; L1 (both bases); L3; L4; L5 |
| **Missed** | `check drc` A2: predicted `UnknownPart`, measured `ToolMissing`, because the tool check comes first. L2 A1: predicted "accepts with H7 facts", measured `PowerPartUnknown`, from `solve`'s own `validate`; on A2 it accepts, as predicted |
| **Not scored** | `check support` A2 (I wrote `?`); `build` and `simulate --platform` (read in the code, not run); L7 (`named` is private, so not probed) |
| **New, not predicted** | `check fill` (measured, as row 8); L6 `twin::platform::emit`, a lie today |

## The build, proposed

1. **The predicate:** in `crates/aethelgard-ir/src/family.rs`, `modelled(part, gate) -> Result<Family, NotModelled>`.
   - `Gate` names every row above. `NotModelled { part, gate }` is the one kind, `PartNotModelled`: "`<part>` is not a part the `<gate>` gate models (it models STM32H753ZITx)".
   - The decision is `family::of`, then an exhaustive `match` per gate on the family. A second variant then fails to compile at each gate until that gate's arm is written. That is the guard against "a pin table but no clock model": no default arm exists.
   - No chip fact is written.
2. **Every row calls it first**, before any computation from the part:
   - rows 1–15 at the CLI (one call where the spec is read; the topology gates where the topology is read);
   - L1, L2, L3, L4, L5, L6 and L7 at their library entries.
   - The three H7 defaults go, and their `None` arms become the refusal.
3. **Plants:** one per gate × P1/P2/P3, each refused as `PartNotModelled`, naming the part and the gate. One mutant per call drops it.
4. **The enumeration:** `PartNotModelled` goes into `check_kinds::ALL` with a `cli::PartNotModelled` plant, and `validate` and `verify` refuse it alike.
5. **No H7 byte moves:** the H7 passes every predicate, and it is checked against the hash list and `ORDERED`.

## Forks (each needs a ruling before the build)

- **Q1. The kind and its order at the CLI.**
  - **(a)** `PartNotModelled` comes first, right after the JSON parse and ahead of `validate()`, at every gate. Every refusal of a non-H7 `mcu.part` moves, from `PowerPartUnknown` (A1) or `UnknownPart` (A2) to `PartNotModelled`. What moves:
    - the plant `cli::UnknownPart` (`refusal-plants.jsonl:6`, `/mcu/part` → `NOTAPART`);
    - the tests that assert today's kind for an MCU part, a count I owe at build;
    - `mcu_family`'s doc, which pins 5102's ruling (c): "no refusal's kind, text, exit code or order moves".

    `UnknownPart` stays for device parts (`drawable`, the emitter's arms).
  - **(b)** The predicate sits where `mcu_family` and `pin_table` sit today. A part no family holds keeps today's kind and words, and `PartNotModelled` fires only for a held family a gate does not model. That is unreachable until a second family, so the CLI plants would show today's kinds, and the enumeration could not plant it at the CLI.
  - **Lean (a):** the WO asks for one kind naming the part and the gate, planted at `validate` and `verify` alike. Only (a) gives that, and it moves no H7 byte.
- **Q2. `build` and `simulate --platform` read no part** (rows 16 and 17). Their inputs carry the part only as text in generated files, so a gate there needs a part record that doesn't exist (the WO's flag-and-stop).
  - **(a)** They leave the list. `generate` refuses upstream, and FEEDBACK records the row.
  - **(b)** Refuse a crate whose `link.x` or `.repl` does not name the H7, by a new reader of generated text.
  - **Lean (a).**
- **Q3. The library `Specification::validate` (L1)** changes its contract: "does not check that a part exists" becomes "refuses a part no gate models". Its callers are the CLI, the campaign's `validate_admitting` and tests; every committed test I found names `STM32H753ZITx`. **Lean: yes**, since `validate` is on the WO's list.
- **Q4. The refusals that already name the part** (`EmitError::UnknownPart`, `hwdef::Refusal::UnknownMcu`, `pincheck::Refusal::UnsupportedPart`) become `PartNotModelled` through the one predicate. Their "no family" arms then die, and the reduction pass removes them where nothing else reaches them. That moves `generate hwdef`'s and `check pinout`'s kind for a non-H7 topology. **Lean: yes**, as Q1 (a).

**Cost so far:** predictions committed 18:54Z (`954df92d`), these records 18:59Z (`28c54173`); the step's start is not recorded. One debug build and one library-test build on Furnace, capped; no suite lock.
