# AET-WO-5100: FEEDBACK. Where the engine outside the IR assumes the H7 (a measurement, STOPPED at the end)

**Branch:** `wo/aet-5100-family-audit` from `main` `6a74c0de` (the WO's base `2e92efa3` plus the WO itself; no code differs: `git diff --stat 2e92efa3 6a74c0de` touches `docs/` only).
**Builder:** Claude (`aet5100`, Opus 5.5 orchestrating).
**Workers:**
- **Lens 1:** six Sonnet classifiers, one per area.
- **Lens 2:** three Opus blind classifiers over every coupled row. Opus because the S/A boundary is judgement, not volume. A fourth classer, on the host default (Sonnet), classed the recall finds; those rows have one lens only.
- **Recall:** two Sonnet readers. Lens 1's workers read their own areas; a second reader read the small crates in full.
- **Step 0:** one Sonnet reader of Tviburi and Farfield.

Every claim a worker made that a count rests on was checked as `CLASSES.md` amendments 8 and 12b state. Amendment 12b also says where the check fell short of a full body read.

**Written 2026-12-24.**

**Status: STOPPED, as the WO orders.** No crate, specification, `fab/`, `ci/`, workflow or container file changes. The only changes are `spike/5100/` and this file.

## The answer

- **The count.** 892 places outside the IR's schema hold an ST token, or were found by reading. 444 of them (50 %) are coupled: 240 S and 204 A, about 27,800 lines of item bodies in 13 crates or trees, mostly `svd-hal`, the IR's solver and `twin`. The count is a lower bound: recall missed 11–17 % (`RESULTS.md` §5).
- **BUG: none.** Every path refuses a part other than the H753 before applying an H7 fact. Three readers traced it independently (`RESULTS.md` §4).
- **`INV-08`.** It moves in one way: the pinned Tviburi release enters every guarded header (F5). The other 16 risk rows are emitted text that a byte-identical extraction keeps.
- **The boundary.** One `Family` dispatcher and five modules (`BOUNDARY.md`). The part dispatch can land in `4500`, and the twin's identity in `4420`, for free. Clock and supply, the generator and the ecosystem wait for a work order that needs them.
- **The lean.** Adopt the rule for new work now (`BOUNDARY.md` §4), and extract nothing speculatively.
- **The predictions.** Of eleven rows (P5 is two), four held, five failed and two held partly (`RESULTS.md` §3). The total was twice the guess, and coupling is half of it, not two thirds.

**Files** (all under `spike/5100/`):
- `PRIOR.md` (Step 0) and `PREDICTIONS.md` (committed first);
- `CLASSES.md`: the rules, with amendments 1–12;
- `HELD.md`: what is held, by hash;
- `places.sh`: the scan;
- `places.tsv`: one row per place, rebuilt by `bash assemble.sh > places.tsv` from `lens1/`, `lens2/` and `overrides.tsv`;
- `RESULTS.md` and `BOUNDARY.md`.

## Findings (numbered across the work order)

- **F1 · A ruling recorded only in a PR body.**
  - **The finding:** `1219`'s one question was ruled 2026-11-23: "leave the two keys as they are" (`mcu.bor_level`, `mcu.core_supply`). That text is only in PR #335's body. Roadmap `:1735` says only that it was ruled, and §7.1 `:1494` still says the question "is Scotty's".
  - **Where:** `docs/roadmap.md:1494`.
  - **Type:** process (`docs/process.md` §3, §7).
  - **Recommendation:** the architect's docs PR quotes it into the row.
  - **Decision:** ruled 2026-12-24T19:19Z: the architect fixes the roadmap in the docs PR.
- **F2 · A spike-only PR cannot take the docs route.**
  - **The finding:** `ci/route.sh`'s `is_docs` (`:28-38`) tests `*/*` before `*.md`, so every path under `spike/` is code. The WO's "CI is the short docs path" does not hold for its own fence. Measured: `route.sh classify` on `72999842` against `origin/main` gives `class=code`.
  - **Type:** limit.
  - **Recommendation:** rule which local gate a spike-only PR runs (bus, 18:39Z), and whether `spike/**/*.md` joins the positive list in a CI work order.
  - **Decision:** ruled 19:19Z, (a): the code route, with only the route checks run locally.
- **F3 · `1219` is a month stale.**
  - **The finding:** it read the IR at `8225ebd1`. Since then the IR has grown by +18,635/−994 lines in 66 files (`git diff --stat 8225ebd1 2e92efa3 -- crates/aethelgard-ir`). Keys, kinds and tables added since are classed by neither audit; one is `data/ardupilot-h7-clock.tsv` (`4412`, 2026-11-27). This work order counts IR **functions** only (CLASSES amendment 3).
  - **Type:** limit.
  - **Recommendation:** a `1219` refresh, reusing its `reader.py`, before the second vendor's bump.
  - **Decision:** ruled 19:19Z: count only; the refresh is a later work order (Q2 gives its size).
- **F4 · `RUL-08`'s "the STM32H743 treated as the same target" is not built.**
  - **The finding:** the engine refuses an H743 by name everywhere: `pin_table` (`svd-hal/src/lib.rs:67`, `UnknownPart`), and the guard's package match (`twin/src/guard.rs:245-251`, C5). The refusal is safe (`INV-06`). But a cold-start user with an H743 board is refused at `validate`.
  - **Type:** limit (a ruling ahead of the code).
  - **Recommendation:** a row in §7.1, or a re-reading of `RUL-08` as "the same silicon, one part string held".
  - **Decision:** ruled 19:19Z: the architect fixes the roadmap; the ruling's sentence is Q3.
- **F5 · `INV-08` against one pinned Tviburi release.**
  - **The finding:** a campaign header hashes Tviburi's release and ledger (`cli/src/campaign.rs:1658-1664`), and `container/TVIBURI` pins one release. A family that needs a Tviburi release (Tviburi R17: scheduling the RP2350 starts Tviburi's Phase 5) therefore moves every guarded verdict's header on the H7, whatever the H7 path does.
  - **Type:** cost (an `INV-08` risk).
  - **Recommendation:** a BOUNDARY question.
  - **Decision:** the architect's (Q5).
- **F6 · The count is a lower bound.**
  - **The finding:** the token scan missed ST-specific items, at 11 % in lens 1's reading and 17 % in a full reading of the small crates (55 new leaf places). The big files were not read item by item for recall.
  - **Type:** limit.
  - **Recommendation:** read the counts as "at least". A refresh, if one is wanted, reads `board.rs`, `renode.rs` and `solve.rs` in full.
  - **Decision:** none.
- **F7 · The builder's own precedent, reversed.**
  - **The finding:** settling lens 2b, I ruled 13 header readers and plan methods A against lens 2's S ("header readers are A"). In twin, both blind lenses had independently called the same kind of function S (P713–P718, P172). Amendment 12a reverses my precedent: 16 rows moved at first, and the narrowed sweep (60 rulings in all) settled the rest. Its first wording was itself too broad; a review of the documents caught that before the push.
  - **Type:** process. The builder's ruling had drifted from the rule's own input test (amendment 9b).
  - **Recommendation:** none beyond what is done. It is why the sweep in `RESULTS.md` §5 exists.
  - **Decision:** none.
- **F8 · An unplanned cost.**
  - **The finding:** lens 2b started three Opus helpers of its own, against nothing in its brief. Their rows were blind and spot-checked, and they are kept. The recall classer was told not to start any.
  - **Type:** process.
  - **Recommendation:** a brief that hands a worker volume says "no sub-agents" in its first line.
  - **Decision:** none.
- **F9 · The held evidence ranks the F405 cheaper than the RP2350.**
  - **The finding:** for the RP2350, nothing is held (G1), and the held ArduPilot tree has no target for it (M5 refuses). The F405 shares the twin's GPIO and timer classes (HELD.md: `STM32_GPIOPort`, `STM32_Timer`), has an ArduPilot table, and needs no new Tviburi model for those two. `R5` and `RUL-08` put the RP2350 second, so this is data for that ruling, not a recommendation against it.
  - **Type:** cost.
  - **Recommendation:** hold G1 (the RP2350 datasheet) before any RP2350 work order.
  - **Decision:** the architect's (Q6).
- **F10 · A rule-for-new-work check, not built.**
  - **The finding:** `places.sh` could ratchet ST-token lines in the neutral modules once M1 exists (`BOUNDARY.md` §4).
  - **Type:** backlog (the scope test: it protects nothing yet).
  - **Recommendation:** a CI work order after M1.
  - **Decision:** the architect's.

## Gates

- **Fence:** `git diff --stat 6a74c0de` lists `spike/5100/` and this file only. No container, solver or CI ran.
- **Load:**
  - the token scan (rg and gawk) under `nice`;
  - no build.
- **Route:** `spike/` routes as code (F2). Ruled (a) at 19:19Z. `bash ci/route.sh check ci/docs-tests.tsv && bash ci/test-route.sh` passed before the push.
- **Adversarial pass:**
  - a blind second lens over every S, A and `?` row; 169 disagreements, each ruled in `overrides.tsv`;
  - three independent BUG traces, all reaching the same gates;
  - a seeded sample of 60 N/V rows (no class changed) and 39 agreements (3 changed);
  - an amendment sweep after assembly (60 class rulings: 41 changed, 19 kept), and a review of the documents' claims against the transcript. That review narrowed amendment 12a, made M2's `INV-08` a risk (`SolvedClock` is serialised), and corrected two citations.
- **Reduction pass (diff):** −2 lines net · 2 duplicates removed · 0 dead paths removed · 0 protected kept · 1 finding below.
  - **The two duplicates:** the three override files (`decisions.tsv`, `inv08.tsv`, `seams.tsv`) became one, `overrides.tsv`, with one handler. The separate count step folded into `assemble.sh`. The output is byte-identical (`cmp`).
  - **The finding, kept:** `assemble.sh`'s `twin()` restates HELD.md's twin-facts line citations, so one fact lives twice. Deriving them from the markdown would add more code than it removes. If HELD.md changes, `twin()` must change with it.

## Costs

| Worker | Model | Tokens | Wall time |
|---|---|---|---|
| Lens 2a (IR, eda, hwdef, pincheck, chaos, evolve) | Opus | 103,675 | 12.8 min |
| Lens 2b (svd-hal, container), plus its three helpers | Opus | 224,056 (own only) | 10.8 min |
| Lens 2c (twin, cli) | Opus | 336,321 | 12.1 min |
| Classer of the recall finds | Sonnet (host default) | 156,315 | 4.0 min |
| Recall reader (small crates) | Sonnet | 145,790 | 2.7 min |

Lens 1's six Sonnet workers and the Step 0 reader are not restated here; their costs are in the session transcript. The CPU used was rg and awk only.

## Questions for the architect (the stop)

1. **Route (F2): ruled** 2026-12-24T19:19Z, (a). The PR takes the code route on GitHub; only `route.sh check` and `test-route.sh` ran locally. Left open: whether `spike/**/*.md` joins the docs list in a CI work order.
2. **Q2 · `1219` refresh (F3), with its size.** Since `8225ebd1`, the IR's `src/` has grown by +9,960/−532 lines in 25 files (the whole crate: +18,635/−994 in 66). `1219` classed 1,433 units (keys, refusal kinds, table columns) with `reader.py`. A refresh re-runs `reader.py` and classes only the units it reports as new, plus `data/ardupilot-h7-clock.tsv`. That is one read-only work order with no solver, so it fits the load rule. Order it before any second-vendor work?
3. **Q3 · `RUL-08` and the H743 (F4).** Make it a §7.1 row, or re-read the ruling as "the same silicon, one part string held"?
4. **Q4 · `R11` against this work order.** `R11` says no seam is designed with no second chip held. This audit proposes a boundary derived only from the H7 side, and every RP2350 cell is "not held". Does `BOUNDARY.md` stay a proposal under `R11` until G1 is held, or does `R12a` (2026-12-24) supersede `R11` for the rule for new work?
5. **Q5 · Tviburi and `INV-08` (F5).** A family that needs a new Tviburi release moves every guarded H7 header. Should a guarded header name only the H7's Tviburi members, or should the release be per family? Either fits `4420`'s identity work.
6. **Q6 · Family order (F9).** The held evidence ranks the F405 cheaper than the RP2350. Keep `R5`'s order and hold G1 first, or reconsider?
7. **Q7 · Adoption.** Should `4500` take M1 (the `Family` dispatcher) and `4420` take the per-family `.repl` binding, as `BOUNDARY.md` §3 proposes? And should the rule for new work (§4) go into `docs/process.md` now?

**STOPPED.** This is the end of AET-WO-5100's work. Nothing more is pushed after the stop commit; the architect merges or rules.
