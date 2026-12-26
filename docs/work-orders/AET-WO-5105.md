# AET-WO-5105: every gate refuses a part it cannot model

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** live `main`, named in the kickoff.
**Branch:** `wo/aet-5105-refuse-unmodelled`.
**Author:** Claude (architect) · **Builder:** strong tier, with a full adversarial pass and a reduction pass.
**Phase:** P5's first build work order, ordered 2026-12-26. It comes before any second family arm, and it's a correctness fix with the H7 alone.
**Cadence:** a short step 0 (the gate list, predicted and confirmed), then one build stage and one PR.

**Why.** `AET-WO-5103` and `5104` found, independently, that `solve`, `emit` and `generate` accept a part they can't model and answer with H7 facts, with no refusal:
- **An F405** gets the H7's clock tree, VOS, `BRR` and `TIMINGR`, the H7's LQFP-144 symbol and footprint with the F405's pins wired onto it, and H7 firmware with `stm32h753.repl`.
- **An `RP2350A` power row** is enough for `solve` to exit 0 on ST words.

That is the confident wrong answer the roadmap names as the worst failure. Every gate must refuse a part outside what it models, by name, before it computes.

**Grounds.**
- `AET-WO-5102` (M1: `family::of`, every part gate through it; `Specification::validate` "does not check that a part exists");
- the interim findings of `5103` and `5104` on the bus, and their records when pushed (`spike/5103/`, `spike/5104/`);
- `5101`'s baseline;
- `architecture.md` `RUL-08`, `RUL-16` and `RUL-23`;
- roadmap §7.1's row "Every gate must refuse a part it cannot model".

> **What this is.**
> 1. **Step 0, the gate list:** every command and library entry that computes from a part (`validate`, `solve`, `generate` of each kind, `emit`, `check pinout`, `check speeds`, `generate hwdef`, `build`, `simulate`, `campaign`, `verify`, and the library's public `generate`/`board_tree`), each with `file:line` and what it reads of the part. Predict which accept a non-H7 part today, and confirm each with the probes' specifications: F405 with its own pin table; `RP2350A` with a copied power row; and an unknown string.
> 2. **The build:** one predicate, "this part is modelled by this gate", decided through `family::of` and each gate's own tables, which refuses with one kind (named in step 0) carrying the part and the gate. Every gate on the list calls it before any computation. A part with a pin table but no clock, supply or package model is refused by the gates that need those, not accepted on H7 defaults.
>    - No new chip fact is written (`RUL-23`).
>    - No H7 verdict, board or committed file changes a byte (`INV-08`, the hash list).
> 3. **Plants, one per gate:** the F405, the `RP2350A` row and an unknown part, each refused by name at each gate. Add the mutant that drops each call.
> 4. **The enumeration test** (`tests/enumeration`) lists the new kind, and `validate` and `verify` refuse it alike.
>
> It is NOT: an F4 or RP2350 arm; any new family data; a change to what the H7 accepts.

## Acceptance

Each gate on step 0's list refuses each plant by name, with its mutant killed. Every committed H7 verdict and board is byte-identical (the hash list, `ORDERED` 10 of 10). The enumeration, the `RUL-23` ratchet, `bash ci/prepush.sh` and the full CI pass. FEEDBACK has the gate table, every prediction scored, and the cost.

## Flag-and-stop

- A gate whose refusal would move an H7 verdict's bytes.
- A gate that needs a family table that doesn't exist to decide what it models: name it, and refuse conservatively.
- About 2,000 changed lines, generated fixtures apart.

## Amendment 1 (2026-12-26, the architect, on aet5100's step-0 stop)

Step 0 found that no CLI gate lies on unpatched `main`, though none refuses in one kind or names the gate. The library lies today, with no probe patch: `Specification::validate`, `aethelgard_ir::solve` (the H7 defaults at `solve.rs:53`, `:64` and `offboard.rs:401`) and `twin::platform::emit`. The proposed build is accepted: `family::modelled(part, gate)`, an exhaustive match per gate with no default arm, and one kind, `PartNotModelled { part, gate }`.

- **Q1 (a):** `PartNotModelled` comes first at the CLI, after the JSON parse and before `validate()`. For a non-H7 `mcu.part` it replaces `PowerPartUnknown` and `UnknownPart`.
  - This supersedes `AET-WO-5102` ruling (c), "no refusal's kind moves", for non-H7 parts only. Every H7 verdict, board and refusal stays byte-identical.
  - The moved plant (`refusal-plants.jsonl:6`), each moved test and `mcu_family`'s doc are listed in FEEDBACK, with this amendment cited.
  - `UnknownPart` stays for device parts.
- **Q2 (a):** `build` and `simulate --platform` read no part, so they leave the gate list. `generate` refuses upstream. FEEDBACK carries a row for a reader of generated text, if one is ever wanted.
- **Q3, yes:** the library's `Specification::validate` refuses a part that no gate models. Its doc contract changes to say so.
- **Q4, yes:** `EmitError::UnknownPart`, hwdef `UnknownMcu` and pincheck `UnsupportedPart` become `PartNotModelled` through the one predicate. Their dead arms go in the reduction pass.
