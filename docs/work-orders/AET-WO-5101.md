# AET-WO-5101 — The `1219` refresh: class the IR units added since `8225ebd1`, and close `5100`'s recall gap in three files, with no code changed

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** `main` at the merge of the docs PR that adds this file. Pin its sha in the FEEDBACK's first line.
**Branch:** `wo/aet-5101-1219-refresh`.
**Author:** Claude (architect) · **Builder:** `aet5100` (it holds `5100`'s classes and tools), with a blind second lens on every S, A and `?` row.
**Phase:** P5, read-only. It can run before P5's trigger, as `5100` did.
**Written and ordered 2026-12-25,** on `AET-WO-5100` Q2 ("order it before any second-vendor work?": yes).
**Cadence:** a measurement that stops. **No crate code and no committed output moves.**

**Why now:**
- `1219` classed the IR at `8225ebd1`. Since then the IR has grown by +18,635/−994 lines in 66 files (`5100` F3). Keys, refusal kinds and tables added since are classed by neither audit, among them `data/ardupilot-h7-clock.tsv` (`4412`).
- `5100`'s count is a lower bound: its token scan missed 11–17 % (F6), and `board.rs`, `renode.rs` and `solve.rs` were not read item by item.
- P5's first build will be costed against these two counts. A lower bound is the wrong thing to cost against.

**Grounds:**
- `spike/1219/RULES.md` (the class rule for IR units) and `spike/1219/reader.py`.
- `spike/5100/CLASSES.md` (amendments 1–12) and `spike/5100/places.sh`, `assemble.sh`.
- `architecture.md` `RUL-08` (as read 2026-12-25) and `RUL-23`. The roadmap's `R11`: no seam is designed while no second chip is held.

## Method, and its costs

1. **Re-run `spike/1219/reader.py`** at the base, into `spike/5101/out/`. Class only the units the reader reports as **new or changed** against `1219`'s `out/inventory.json`, by `RULES.md`, unchanged. A unit that left the code is listed as gone, never deleted from `1219`'s files.
2. **Class `data/ardupilot-h7-clock.tsv`** as an H table: its rows and its columns, by `RULES.md` §3.
3. **Read `crates/aethelgard-*/src/board.rs`, `renode.rs` and `solve.rs` in full, item by item** (whichever exist at the base; name the paths). Add each ST place the token scan missed as a `5100`-class row, in `spike/5101/places-recall.tsv`, by `CLASSES.md`, unchanged.
4. **A rule change is an amendment** at the end of `spike/5101/AMENDMENTS.md`, with its reason, never a silent edit to `1219`'s or `5100`'s files.
5. **The second lens:** a blind classer on every S, A and `?` row from steps 1–3. Each disagreement is ruled in `spike/5101/overrides.tsv`.
- **Workers:** the first line of every worker's brief says "no sub-agents" (`5100` F8). Use Sonnet for volume and Opus for the S/A judgement, as in `5100`.
- **No container, no solver and no CI run.** `rg`, `gawk` and Python, under `nice`. Keep Furnace's load for the builders who build.
- **Spend:** if steps 1–3 pass about 600 new rows, stop counting by hand and write a classifier for the mechanical ones, with a stated hand-checked sample.

## Deliverable

- **`spike/5101/`:**
  - `out/` (the reader's output);
  - `NEW.md` (the new and changed IR units, classed, with counts by class);
  - `places-recall.tsv` (step 3's rows);
  - `AMENDMENTS.md` and `overrides.tsv`;
  - `RESULTS.md`: the refreshed totals next to `1219`'s and `5100`'s, and whether any new place changes `BOUNDARY.md`'s modules or order. Report it; don't edit `BOUNDARY.md`.
- **`docs/work-orders/AET-WO-5101.FEEDBACK.md`**, ending in a stop, with its findings as `finding · where · type · recommendation · decision`.
- **One PR.** `spike/` routes as code (`5100` F2, ruled 2026-12-24 (a)): run only the route checks locally (`bash ci/route.sh check ci/docs-tests.tsv && bash ci/test-route.sh`).

## Fences

- **Fence:** `spike/5101/` and `docs/work-orders/AET-WO-5101*`. Nothing else is written, including `spike/1219/` and `spike/5100/`.
- **Read anything,** other builders' remote branches included. Never write them.

## Flag-and-stop conditions

- A new place where the H7 assumption is a correctness bug today, not only a portability cost: name it, and stop for the architect.
- A new unit that `RULES.md` cannot class without an amendment that would change one of `1219`'s committed classes: stop, because that is the architect's call.
