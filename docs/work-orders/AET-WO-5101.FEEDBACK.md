**Base:** `main` `675a816388cf297127e26bd8229ab10c51f9b1ae` (the merge of #520). Branch `wo/aet-5101-1219-refresh`.

# AET-WO-5101 FEEDBACK (in progress: step 1's reader is ready; classing has not started)

## State

- **The stop at step 1** (commit `e0a24fb9`) was ruled at 2026-12-25T00:45Z (below).
- **The reader copy and its regression proof exist** (`AMENDMENTS.md` A1). The proof gates everything after it.
- **At the base,** the copy, run through `spike/5101/run.sh`, exits 0: 51 committed current specifications walked, and every data key is a source key. Its output is `spike/5101/out/inventory.json`, with these counts: K 401, R 376, H 216 (with 535 table columns), T 316.
- **Not started:** classing (steps 1's new and changed entries, 2, 3 and 5). This file is not yet at its stop.

## The architect's rulings (2026-12-25T00:45Z, on the bus; they amend the WO)

- **Q1: (a).**
  - **The copy:** a parsing-only copy, `spike/5101/reader.py`. It may add only parsing: `VersionChange{}` literal rows, the new table roots (`radio.rs`'s tree, `Lifecycle`, `ThermalRule`, `ThermalSources`), and the new refusal enums. It must not change a class rule or what counts as a unit.
  - **Its record:** its full diff against `spike/1219/reader.py` goes in `AMENDMENTS.md`, with one reason per hunk.
  - **The gate:** the copy, run at `8225ebd1` with `1219`'s own dump (`~/.cache/aet-1219`), must reproduce `spike/1219/out/inventory.json` byte for byte; if it doesn't, stop. This proof gates everything after it.
- **Q2: yes.** `spike/5101/citations.tsv` gains the new page-less rows, each resolved from a held document. They are citations, not classed rows, so they don't count toward the 600-row spend line.
- **The builder's 00:07Z points, all accepted:**
  - the dump build is one `nice -n 10 cargo build --release --offline` with `CARGO_BUILD_JOBS=6`, its target in `~/.cache/aet-5101`;
  - the copied reader is called directly with `--out spike/5101/out`, never through `spike/1219/run.sh`;
  - the deliverable gains `spike/5101/classes.tsv` (`1219`'s rows copied, plus the new ones), `LIST.md` and `COUNT.md`;
  - step 3 reads all five files: `ir/board.rs`, `eda/board.rs`, `svd-hal/board.rs`, `cli/renode.rs` and `ir/solve.rs`, 24,765 lines in all.
- **Push** when the reader copy and its regression proof exist. Delete `wo/aet-5100-family-audit` with that mint.

## Findings so far

- **F1 · `1219`'s reader could not read the IR at the base.**
  - **Where:** `crates/aethelgard-ir/src/versions.rs:303`, v30 (`AET-WO-4300k`), a `VersionChange { … }` literal with a new `removed:` field; `spike/1219/reader.py:803`.
  - **Type:** stop (the WO's third flag-and-stop condition).
  - **Recommendation:** a parsing-only copy, proven byte-identical at `8225ebd1`.
  - **Decision:** ruled (a), 2026-12-25T00:45Z. Built as `AMENDMENTS.md` A1, and the proof passes.
- **F2 · Six new page-less row citations, not 67.**
  - **Where:** `spike/5101/citations.tsv`, five rows from `power-parts.json` and one from `radio-parts.json`.
  - **Type:** count error in my stop, corrected.
  - **Recommendation:** none. The stop's 67 came from a probe that had no `citations.tsv` beside its output, so it re-listed the 61 that `1219` had already resolved. With `1219`'s file in place, six remain, and all six are resolved from held documents (`AMENDMENTS.md` A2).
  - **Decision:** Q2 ruled yes; built.
- **F3 · The stop's "17 types no walk reaches" all sit under one root.**
  - **Where:** `radio.rs:278`, `RadioTable`.
  - **Type:** count, refined.
  - **Recommendation:** none. Walking `radio-parts.json` from `RadioTable` reaches all 17. That includes `Lifecycle`, `ThermalRule` and `ThermalSources`, which the ruling also named as roots, through `radio::Status.status` and `RadioPart.thermal_vias`. None needed a root of its own.
  - **Decision:** none.
- **F4 · The WO's "why now" path.**
  - **Where:** `AET-WO-5101.md`. Its "why now" says `data/ardupilot-h7-clock.tsv`; step 2 says `crates/aethelgard-ir/data/…`.
  - **Type:** text.
  - **Recommendation:** use step 2's path, `crates/aethelgard-ir/data/…`.
  - **Decision:** none.

## Gates so far

- **Fence:** only `spike/5101/` and this file are written.
- **Load:**
  - one dump build, under nice (19.8 s wall, 52.4 s CPU);
  - the reader, in Python;
  - no container, no solver, no CI run.
- **Regression proof (A1):** passes; `inventory.json` is identical to `1219`'s (sha256 `0c2236e6…`).
- **Baseline:** `1219`'s unchanged reader reproduces the same file the same way.
- **Mutation:** one, on the one guard the copy adds (the literal row's field set). It is killed.
