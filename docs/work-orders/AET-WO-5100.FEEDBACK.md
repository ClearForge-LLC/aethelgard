# AET-WO-5100: FEEDBACK. Where the engine outside the IR assumes the H7 (a measurement, STOPPED at the end)

**Branch:** `wo/aet-5100-family-audit` from `main` `6a74c0de` (the WO's base `2e92efa3` plus the WO itself; no code differs: `git diff --stat 2e92efa3 6a74c0de` touches `docs/` only).
**Builder:** Claude (`aet5100`, Opus 5.5 orchestrating).
**Workers:**
- **Lens 1:** six Sonnet classifiers, one per area.
- **Lens 2:** three Opus blind classifiers over every coupled row. Opus because the S/A boundary is judgement, not volume.
- **Recall:** one Sonnet reader.
- **Step 0:** one Sonnet reader of Tviburi and Farfield.

Every claim a worker made that a count rests on was checked as §2 states.

**Written 2026-12-24.**

**Status: STOPPED, as the WO orders.** No crate, specification, `fab/`, `ci/`, workflow or container file changes. The only changes are `spike/5100/` and this file.

*(The answer in six lines, the count, the boundary and the questions follow in §1–§7; this section is filled at the stop.)*

## Findings so far (numbered across the work order)

- **F1 · A ruling recorded only in a PR body.**
  - **The finding:** `1219`'s one question was ruled 2026-11-23: "leave the two keys as they are" (`mcu.bor_level`, `mcu.core_supply`). That text is only in PR #335's body. Roadmap `:1735` says only that it was ruled, and §7.1 `:1494` still says the question "is Scotty's".
  - **Where:** `docs/roadmap.md:1494`.
  - **Type:** process (`docs/process.md` §3, §7).
  - **Recommendation:** the architect's docs PR quotes it into the row.
  - **Decision:** none; a record fix.
- **F2 · A spike-only PR cannot take the docs route.**
  - **The finding:** `ci/route.sh`'s `is_docs` (`:28-38`) tests `*/*` before `*.md`, so every path under `spike/` is code. The WO's "CI is the short docs path" does not hold for its own fence. Measured: `route.sh classify` on `72999842` against `origin/main` gives `class=code`.
  - **Type:** limit.
  - **Recommendation:** rule which local gate a spike-only PR runs (bus, 18:5xZ), and whether `spike/**/*.md` joins the positive list in a CI work order.
  - **Decision:** the architect's.
- **F3 · `1219` is a month stale.**
  - **The finding:** it read the IR at `8225ebd1`. Since then the IR has grown by +18,635/−994 lines in 66 files (`git diff --stat 8225ebd1 2e92efa3 -- crates/aethelgard-ir`). Keys, kinds and tables added since are classed by neither audit; one is `data/ardupilot-h7-clock.tsv` (`4412`, 2026-11-27). This work order counts IR **functions** only (CLASSES amendment 3).
  - **Type:** limit.
  - **Recommendation:** a `1219` refresh, reusing its `reader.py`, before the second vendor's bump.
  - **Decision:** the architect's.
- **F4 · `RUL-08`'s "the STM32H743 treated as the same target" is not built.**
  - **The finding:** the engine refuses an H743 by name everywhere: `pin_table` (`svd-hal/src/lib.rs:67`, `UnknownPart`), and the guard's package match (`twin/src/guard.rs:245-251`, C5). The refusal is safe (`INV-06`). But a cold-start user with an H743 board is refused at `validate`.
  - **Type:** limit (a ruling ahead of the code).
  - **Recommendation:** a row in §7.1, or a re-reading of `RUL-08` as "the same silicon, one part string held".
  - **Decision:** the architect's.
- **F5 · `INV-08` against one pinned Tviburi release.**
  - **The finding:** a campaign header hashes Tviburi's release and ledger (`cli/src/campaign.rs:1658-1664`), and `container/TVIBURI` pins one release. A family that needs a Tviburi release (Tviburi R17: scheduling the RP2350 starts Tviburi's Phase 5) therefore moves every guarded verdict's header on the H7, whatever the H7 path does.
  - **Type:** cost (an `INV-08` risk).
  - **Recommendation:** a BOUNDARY question.
  - **Decision:** the architect's.
