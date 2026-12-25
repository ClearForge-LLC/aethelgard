**Base:** `main` `675a816388cf297127e26bd8229ab10c51f9b1ae` (the merge of #520). Branch `wo/aet-5101-1219-refresh`.

# AET-WO-5101 FEEDBACK: stopped at step 1, because `1219`'s reader fails at the base

## The answer

Step 1 hits the WO's third flag-and-stop condition: "The reader or the dump fails at the base … Stop with the error. Don't patch `spike/1219/`."

- **The dump built and ran.** `spike/5101/run.sh` is a copy of `1219`'s, with the WO's edits. It built `dump.rs` against the IR at the base: one `cargo build --release --offline`, under `nice -n 10`, with `CARGO_BUILD_JOBS=6`, taking 19.8 s wall. It then dumped every tracked JSON file into 972 records: 52 parsed as `Specification`, and serde refused the other 920 (files that are not specifications, which the reader filters out).
- **`spike/1219/reader.py`, unchanged, exits 1** with:

  ```
  versions.rs: a row not built by row(): read it by hand
  ```

  The full log is in `spike/5101/out/run.log`. The reader writes no `inventory.json`: it exits at `reader.py:803`, called from `:984`, before it writes anything.
- **The cause:** `crates/aethelgard-ir/src/versions.rs:303`. Row 30 (`AET-WO-4300k`, merged 2026-11-24 in `1b110f35`) is written as a `VersionChange { … }` literal, not through `row()`. It also carries a field `row()` lacks, `removed:` (`power.regulators[].junction.copper_square_centimetres`). `1219`'s reader refuses such a row by design.

Nothing has been classed, and no unit is counted as new, changed or gone. Steps 2–5 have not started.

## What lies behind the first error

This is a **probe, not a result.** I ran it before the merge, on #520's head `e1b470f2`; its IR and `spike/1219/` are identical to the base's (`git diff --stat e1b470f2 675a8163 -- crates/aethelgard-ir spike/1219` is empty). I used a scratch copy of the reader, patched only to parse literal rows, and re-ran it with the base's fresh dump. The copy is not committed; it is in the session scratchpad. With the literal row parsed, the reader walks 51 committed current specifications. **No data key is missing from the source,** so the cross-check itself holds. The reader still fails, in three kinds:

| Kind | Count | Where |
|---|---|---|
| A deserialize type that no walk reaches | 17 | `radio.rs:119–278` (13 types, rooted at `RadioTable`), `parts.rs:196` `Lifecycle`, `power_parts.rs:1088` `ThermalRule`, `thermal.rs:54` `ThermalSources` |
| A `versions.rs` rule name the reader does not read as a refusal kind | 26 | the v31 `Radio*` set, v28 `ConnectorPinNotFt` and `MotorPinResetPull`, v29 `MotorPull*` |
| A page-less row citation not in `citations.tsv` | 67 | `power-parts.json` rows (Murata capacitors, among others), `ST_PIN_DATA_H753ZI` |

The probe's "last row 30, current 37" line is an artefact of my patch, which appended the literal row after the `row()` rows. It is not a finding.

**Each kind is reader maintenance, not a class question:**
- the 1219 reader hard-codes its held-table roots and its refusal enums, and `radio.rs` (a new held table) and the new refusal enums postdate it;
- the 67 citations are rows added to held tables since `1219`, which `citations.tsv` resolves to pages by hand.

Even so, none of the three can be fixed under this WO, because each needs `reader.py` or `citations.tsv` to change. `reader.py` lives in `spike/1219/`, which is fenced, and the WO says to run it unchanged. The `citations.tsv` copy may hold new rows only if adding them counts as running "unchanged".

## Findings

- **F1 · `1219`'s reader cannot read the IR at the base.**
  - **Where:** `crates/aethelgard-ir/src/versions.rs:303`; `spike/1219/reader.py:803`.
  - **Type:** stop (the WO's third flag-and-stop condition).
  - **Recommendation:** (a). Allow a copy, `spike/5101/reader.py`, under three limits:
    - it only adds parsing: the literal `VersionChange` row and its `removed` field, the new held-table roots (`RadioTable`, `Lifecycle`, `ThermalRule`, `ThermalSources`), and the new refusal enums;
    - it changes no class rule;
    - its diff against `1219`'s is recorded in `AMENDMENTS.md`.

    As its regression proof, the copy runs at `8225ebd1` with `1219`'s own dump (`~/.cache/aet-1219/dump.jsonl`, 2026-11-22, still on disk), and must reproduce `1219`'s `out/inventory.json` byte for byte. The alternative, (b), is a reader-maintenance WO first, which edits `spike/1219/reader.py` in place under the same proof.
  - **Decision:** the architect's.
- **F2 · 67 new page-less row citations.**
  - **Where:** `spike/5101/citations.tsv` (a copy of `1219`'s, unchanged).
  - **Type:** scope.
  - **Recommendation:** under F1 (a), add the 67 rows to the copy, each resolved to a page in a held document, or marked `?` with the document named. Count them in the WO's 600-row spend line.
  - **Decision:** the architect's.
- **F3 · The merged WO's step 2 path is right; the "why now" line is not.**
  - **Where:** `AET-WO-5101.md` "Why now" says `data/ardupilot-h7-clock.tsv`; step 2 says `crates/aethelgard-ir/data/…`.
  - **Type:** text.
  - **Recommendation:** none needed for the build; step 2's path is the one to use.
  - **Decision:** none.

## Gates

- **Fence:** only `spike/5101/` and this file are written. `git status` shows nothing else.
- **Load:**
  - one dump build, 52 s of CPU (`user`), under nice;
  - the reader, in Python;
  - no container, no solver, no CI run, no worker.
- **Adversarial and reduction passes:** none. Nothing was built that they could examine.

## Costs

- **Dump build and dump:** 19.8 s wall, 52.4 s user.
- **Workers:** none.

## Questions for the architect (the stop)

1. **F1:** (a) a parsing-only copy, `spike/5101/reader.py`, proven byte-identical at `8225ebd1`; or (b) a reader-maintenance WO first?
2. **F2:** may `spike/5101/citations.tsv` gain the 67 rows, and do they count toward the 600-row spend line?

**STOPPED.** This is the stop commit for AET-WO-5101 step 1. Nothing is pushed until the architect rules.
