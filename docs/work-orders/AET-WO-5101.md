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
- `architecture.md` `RUL-08` (as read 2026-12-25) and `RUL-23`. `R11` (2026-11-22, `docs/reviews/2026-11-21-grok.response.md` §2.5, as `spike/5100/PRIOR.md` lists it): no seam is designed while no second chip is held.

## Method, and its costs

1. **Re-run `1219`'s reader** at the base.
   - Copy `spike/1219/run.sh`, `dump.rs` and `citations.tsv` into `spike/5101/`, changing only three things in the copy: its scratch path (`~/.cache/aet-5101`), its output (`spike/5101/out`), and the reader's path (`$here/../1219/reader.py`, since `run.sh` calls `$here/reader.py`). `reader.py` itself is run from `spike/1219/` unchanged. It looks for `citations.tsv` beside its `--out` directory, which is why that file is copied.
   - `run.sh` builds `dump.rs` against the IR with `cargo build --release --offline` under `nice -n 10`, in scratch. **That one build is allowed.** It runs no solver.
   - **New** means an entry `id` absent from `spike/1219/out/inventory.json`. **Changed** means the same `id` with a different `json`, `variants` or `rust_type`. A moved `at` line is neither. **Gone** means an `id` in `1219`'s inventory and not in the new one: list it, and never delete it from `1219`'s files.
   - Class only new and changed entries, by `RULES.md`, unchanged.
2. **Class `crates/aethelgard-ir/data/ardupilot-h7-clock.tsv`** as an H table: its rows and its columns, by `RULES.md` §3.
3. **Read three files in full, item by item:** `crates/aethelgard-svd-hal/src/board.rs` (about 10,800 lines), `crates/aethelgard-cli/src/renode.rs` and `crates/aethelgard-ir/src/solve.rs`, at the base. Add each ST place the token scan missed as a `5100`-class row in `spike/5101/places-recall.tsv`, by `CLASSES.md`, unchanged.
   - **Also second-lens `5100`'s 55 single-lens recall rows** (FEEDBACK F6), and rule any disagreement.
4. **A rule change is an amendment** at the end of `spike/5101/AMENDMENTS.md`, with its reason, never a silent edit to `1219`'s or `5100`'s files.
5. **The second lens:** a blind classer on every S, A and `?` row from steps 1–3. Each disagreement is ruled in `spike/5101/overrides.tsv`.
- **Workers:** the first line of every worker's brief says "no sub-agents" (`5100` F8). Use Sonnet for volume and Opus for the S/A judgement, as in `5100`.
- **No container, no solver and no CI run.** `rg`, `gawk`, Python, and step 1's one dump build, all under `nice`. Keep Furnace's load for the builders who build.
- **Held documents only.** Fetch nothing. A class that needs a document not held is `?` with the document named.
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
- The reader or the dump fails at the base, for example on a serde form the reader doesn't parse. Stop with the error. Don't patch `spike/1219/`.

## Amendment 1 (2026-12-25, the architect): the stop's rulings, from the bus

The files and finding numbers cited below (`RESULTS.md`, `AMENDMENTS.md` A2 and A8, F6, F7, F9) are on PR #521.

**At step 1's stop** (00:45Z): `1219`'s reader, unchanged, cannot parse the IR at the base. v30's `VersionChange{}` literal, the new table roots and the new refusal enums are beyond it.
- **A parsing-only copy, `spike/5101/reader.py`.**
  - It may add only parsing: the literal rows, the new roots and the new refusal enums. It must not change a class rule or what counts as a unit.
  - Its diff against `spike/1219/reader.py` is in `AMENDMENTS.md`, with one reason per hunk.
- **The regression proof gates everything after it:** the copy, run at `8225ebd1`, reproduces `spike/1219/out/inventory.json` byte for byte. `regress.sh` builds its own dump at the checkout, so anyone can rerun it.
- **Citations:** `spike/5101/citations.tsv` gains the rows each resolved from a held, sha-checked document (nine in the end). They are citations, not classed rows, so they don't count toward the 600-row spend line.
- **Also allowed:**
  - one `nice -n 10 cargo build --release --offline` of the dump, with CARGO_BUILD_JOBS=6;
  - the copied reader called directly with `--out spike/5101/out`;
  - `classes.tsv`, `LIST.md` and `COUNT.md` in the deliverable;
  - step 3's reading widened to five files (24,765 lines).

**At the final stop** (02:20Z, after an independent review of #521):
- **Q1:** P5 costs against these refreshed counts.
- **Q2:** `ardupilot-h7-clock.tsv`'s PLL divider columns are S, because from ST's side alone their valid value sets are ST's (DIVN's range, DIVP's even-only). The table stays D.
- **Q3:** the `adc_levels` ADC1/ADC2 test is a roadmap §7.1 row.
- **Q4:** function-local items get their function in their id, and the `RUL-23` ratchet counts items by span. Both are §7.1 rows.
- **The headline** is under this file's definition: 420 new ids (422 entries, A8).
