# AET-WO-5100 — Audit: where does the engine outside the IR assume the H7? Each place classed, costed, and a chip boundary proposed, with no code changed

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** `main` `2e92efa3`.
**Branch:** `wo/aet-5100-family-audit`.
**Author:** Claude (architect) · **Builder:** strong tier, with a targeted adversarial pass.
**Phase:** P5's first work order. Roadmap §5 P5 "Shape" names it: "it only reads, so it can run before the trigger".
**Written and ordered 2026-12-24** (Scotty: "we've got to build in something into Aethelgard that begins making sure we aren't building everything around one set chip … Ethelgard itself needs to be able and capable of doing that"; "yes … start the audit").
**Cadence:** a measurement that stops. **No crate code, no committed output moves.**

**Why now:**
- P5 starts on a trigger: a Sentinel flies, or Scotty schedules a chip the H7 can't serve. Every work order merged before that trigger can bake the H7 deeper into the engine.
- `AET-WO-1219` (#333) audited only the IR. It found 93 % of specification keys and 85 % of refusal kinds vendor-neutral, with the depth in held tables, register constants and solver code.
- This work order reads what `1219` did not, so that later work orders can keep new H7 assumptions behind a named boundary while there are still few of them.

**Grounds:**
- `AET-WO-1219` and its FEEDBACK, whose class rule this reuses;
- northstar §3.1 and §6;
- `RUL-08` (the RP2350 is the planned second target, because it is a different vendor);
- roadmap §5 P5 (the family order, and Path B);
- Tviburi's `docs/reviews/2026-11-23-chip-families-research.md`.

> **What this is:**
> - **A list** of every place outside `crates/aethelgard-ir` whose meaning is specific to the STM32H7 or to ST, in:
>   - **the solver and the generators:**
>     - the pin solve;
>     - the clock tree;
>     - the firmware generator and its templates;
>     - `svd-hal`'s generator;
>     - `emit` (the KiCad project, the BOM and FAB-NOTES);
>   - **the twin:**
>     - the platform description and the `.repl` composition;
>     - the Tviburi binding (`aethelgard-twin`);
>     - the DShot and timer models;
>   - **the foreign judge, and the firmware ecosystems:** ArduPilot `hwdef`, ChibiOS assumptions, and the generated crate's HAL;
>   - **the held data the engine reads**, and the container image's tool set (Renode's platform, ST's tables);
>   - **CI**, where a job's meaning is H7-only.
> - **Each place classed** by `1219`'s rule, written in `spike/5100/` before the count, with one class added:
>   - **(V) vendor-neutral;**
>   - **(N) neutral meaning, ST name;**
>   - **(S) ST-only meaning;**
>   - **(D) data, not code;**
>   - **(A) an adapter:** code whose job is right but whose body is one vendor's. A second family adds a sibling, not a rewrite.
> - **For each (S) and (A),** what the RP2350 and the next-ranked Renode-hosted family (the nRF52840, or the STM32F405 as a same-vendor control) would need. Answer from a held document, or write "not held". **Never answer from memory.**
> - **Costs:** lines touched, crates, and whether `INV-08` (byte-identical committed verdicts) would move.
> - **A proposed chip boundary:** the smallest set of traits or modules that every (A) sits behind, where each would live, and the order to introduce them. Name which ones a work order *already in flight* could adopt for free: `4424`, `4420`, `4500`.
> - **A rule for new work, proposed for the architect:** for example, "a new H7 assumption outside the IR lands behind the boundary or is named in FEEDBACK as (S)". The architect rules it into `docs/process.md` or the architecture.
>
> **Then stop.** No trait is written and no file moves.

## Method, and its costs

- **Read the code, and search it.**
  - `rg` on Furnace is the authority.
  - Code Cartographer's `search_text`, `grep` and `search_semantic` (on the Precision) may help you find places. **Its symbol tools (`find_symbol`, `who_calls`, `impact`) have no Rust parser yet and return an empty list for Rust, which is not "no callers". Do not use them for this audit.**
  - Cite every place by `path:line` at `2e92efa3`.
- **No container, no solver run and no CI run** is needed. This is reading. Keep Furnace's load for the builders who build.
- **Spend:** this is a reading audit. If the list passes about 400 places, stop counting by hand, write a classifier for the mechanical ones in `spike/5100/`, and hand-check a stated sample.

## Deliverable

- **`spike/5100/`:**
  - `PREDICTIONS.md`, committed first: the class counts you expect per area;
  - `CLASSES.md`, the class rule;
  - `places.tsv`, one row per place: area, path:line, what, class, the RP2350 and second-family answer, and cost;
  - `BOUNDARY.md`, the proposed boundary and its order;
  - `RESULTS.md`, the counts against the predictions, and the lean.
- **`docs/work-orders/AET-WO-5100.FEEDBACK.md`**, ending in a stop with the questions for the architect.
- **One docs-only PR.** It moves no committed output, so CI is the short docs path.

## Fences

- **Fence:** `spike/5100/` and `docs/work-orders/AET-WO-5100*`. Nothing else is written.
- **Read anything.** Other builders' branches (`4424` stage 2, `4420` stage A) may be read on their remote branches, and never written.

## Flag-and-stop conditions

- The count crosses about 400 hand-classed places before half the areas are read (method change, as above).
- A place where the H7 assumption is a correctness bug today, not only a portability cost: name it, and stop for the architect.
