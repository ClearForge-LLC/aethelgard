# AET-WO-4428: one source for four facts the code states more than once

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** live `main`, named in the kickoff.
**Branch:** `wo/aet-4428-one-source`.
**Author:** Claude (architect) · **Builder:** aetver, with a full adversarial pass and a reduction pass.
**Phase:** P4. Written 2026-12-26, from `AET-WO-4425.FEEDBACK.md` F17 (the findings outside 4425's fence) and the builder's read-only step 0, posted on the bus at 2026-12-26T07:30Z from main `18e8aa4f`.
**Cadence:** one stage, one PR (Scotty, 2026-12-25: larger per-builder chunks, quality not traded; `docs/process.md` §3). Step 0 is done; its rulings are below.

**Why.** Each of these facts is stated in several places, and in two of them the copies already disagree. A fact stated once can't drift.

**Grounds.**
- **Read in full first:** `AET-WO-4425.md` and its FEEDBACK (F14, F17, F21), and the step-0 post this work order quotes.
- **The exit-code contract:** `crates/aethelgard-cli/README.md:20` (exit `70`: "Nothing is printed on stdout; the reason goes to stderr").
- **Invariants and rulings:** `RUL-16` (svd-hal reads no `Specification`), `RUL-23` and its ratchet, `INV-08` (every committed board byte-identical, by the hash list).

> **What this is.**
> 1. **`limits_loaded`'s load rule is eda's.** `crates/aethelgard-eda/src/supply.rs:1624` `fn load_of` becomes `pub`, and its message (`supply.rs:1978`, copied at `crates/aethelgard-cli/src/main.rs:3972`) becomes one `pub fn`. `limits_loaded` (`main.rs:3943`) calls both. Its MCU lookup stays its own, since the drawing is not the board.
>    - **Add the missing test:** a refusal through the radio-module branch, so a mutant dropping that branch in the CLI is killed.
> 2. **`"SupplyTerminalMissing"` is spelled once.** Ten literals in `supply.rs` (`1706`, `1796`, `1803`, `1820`, `1836`, `1857`, `1934`, `1976`, `2037`, `2047`; F17 counted four) become one `pub const`, which `check_kinds::SUPPLY_TERMINAL_MISSING` (`crates/aethelgard-cli/src/lib.rs:33`) re-exports. The three copies of the no-regulator message (`1706`, `2037`, `2047`) become one function.
> 3. **`PinTableError`'s mapping is written once.** Seven hand-written mappings (`main.rs:1736`, `:1821`, `:3870`, `:4112`, `:4389`, `campaign.rs:521`, `pinout.rs:107`) go through one function returning the refusal and its exit code. Each caller keeps its own surface (`Stop`, `emit`/`ExitCode`, `ScenarioError`). `quiet_solve`'s silence (`main.rs:4002`) and the `#[cfg(test)]` `unwrap`s stay.
> 4. **`verify` with acknowledgements: measure first, build only if it pays.** `verify` builds the pin table and the solve up to three times and the ledger twice (`verify.rs:2277`, `:2296`, `:2316`; `main.rs:4094`, `:3922`, `:3998`). This one is for speed only.
>    - **Measure** `verify` on Sentinel-03 with acknowledgements, before any change: wall time, three runs, load stated.
>    - **Build it** (one quiet solve in `checks()`, handed to `acknowledgements_current` and `drawing_holds`, with the table, topology and any ledger reused by `verify`) only if the measured saving is at least 2 s or 10% of `verify`'s wall, whichever is larger. Otherwise record the measurement in FEEDBACK and don't build it.
>    - **Either way,** the order of refusals and their kinds are unchanged.
>
> It is NOT:
> - a change to any refusal's kind;
> - a change to any committed board's bytes;
> - a change to `ci/` or `.github/`.
>
> Its bytes move only where the rulings below say.

## 0. Rulings on step 0 (architect, 2026-12-26)

- **D3-i, yes.** `check drc --spec` with `power` and an unknown `mcu.part` gives `UnknownPart` with `id` = the part, as every other path does. Plant it, so the test that pins it fails on today's `main`.
- **D3-ii, yes.** Exit `70` prints nothing on stdout, everywhere, as the CLI README's contract says. `prove --spec`, `check pinout` and `check drc` change. None is reachable without a corrupted build, so a test with a hook or a unit test of the one mapping function holds it. Name each path whose bytes move in FEEDBACK.
- **D4: exit `70` in both cases.** A `ledger::build` failure is an internal defect whether or not acknowledgements exist, so it is exit `70` with the error's own kind. It is never `UnwitnessedAcknowledgementStale`. Only a defect reaches it, so a unit test holds it.

## 1. Build

Items 1 to 4 in one stage, in this order, then the adversarial pass, the reduction pass and FEEDBACK. Merge main, and run `bash ci/prepush.sh`, before the one push.

## 2. Acceptance

- **Each fact has one source.** A search of the tree for each message and kind string finds it in one place outside tests.
- **No refusal's bytes change** except those D3-i, D3-ii and D4 move, each named in FEEDBACK with a test that fails on today's `main`.
- **The enumeration** (`tests/enumeration/mod.rs`) and `validate_cli` pass unchanged, apart from what D3-i moves.
- **The `RUL-23` ratchet** passes, and any baseline key it moves is named.
- **Item 4:** the measurement, and the build or the record, as ruled above.
- **The hash list holds:** every committed board is byte-identical.

## 5. Adversarial pass, full

- Plant a fifth copy of the no-pin message in the CLI. A test must catch the drift, or FEEDBACK says why none can.
- Plant the mapping function returning exit `2` for an internal kind. A test must fail.
- Plant a mutant of each new `pub` constant and function. Each is killed through a pinned site.
- Plant the radio-module branch dropped from `limits_loaded`. Item 1's new test must kill it.

Each is refused by name. Mutants go on every guard this work order adds.

## 7. Flag-and-stop conditions

- A refusal whose bytes would move beyond D3-i, D3-ii and D4.
- Two copies that turn out to disagree in a way step 0 didn't list.
- The stage passing about 1,500 changed lines of code and tests.
