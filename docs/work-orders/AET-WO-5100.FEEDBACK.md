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
  - **Decision:** ruled 19:19Z: count only; the refresh is a later work order (Q2 gives its size). Ordered 2026-12-25 as `AET-WO-5101` (Q2).
- **F4 · `RUL-08`'s "the STM32H743 treated as the same target" is not built.**
  - **The finding:** the engine refuses an H743 by name everywhere: `pin_table` (`svd-hal/src/lib.rs:67`, `UnknownPart`), and the guard's package match (`twin/src/guard.rs:245-251`, C5). The refusal is safe (`INV-06`). But a cold-start user with an H743 board is refused at `validate`.
  - **Type:** limit (a ruling ahead of the code).
  - **Recommendation:** a row in §7.1, or a re-reading of `RUL-08` as "the same silicon, one part string held".
  - **Decision:** ruled 19:19Z: the architect fixes the roadmap; the ruling's sentence is Q3.
- **F5 · `INV-08` against one pinned Tviburi release.**
  - **The finding:** a campaign header hashes Tviburi's release and ledger (`cli/src/campaign.rs:1658-1664`), and `container/TVIBURI` pins one release. A family that needs a Tviburi release (Tviburi R17: scheduling the RP2350 starts Tviburi's Phase 5) therefore moves every guarded verdict's header on the H7, whatever the H7 path does.
  - **Type:** cost (an `INV-08` risk).
  - **Recommendation:** a BOUNDARY question.
  - **Decision:** ruled 2026-12-25 (Q5): a guarded header names only the Tviburi members the verdict used. Into `4420`, before P5's baseline.
- **F6 · The count is a lower bound.**
  - **The finding:** the token scan missed ST-specific items, at 11 % in lens 1's reading and 17 % in a full reading of the small crates (55 new leaf places). The big files were not read item by item for recall.
  - **Type:** limit.
  - **Recommendation:** read the counts as "at least". A refresh, if one is wanted, reads `board.rs`, `renode.rs` and `solve.rs` in full.
  - **Decision:** ruled 2026-12-25 (Q2): `AET-WO-5101` reads the three files in full.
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
  - **Decision:** ruled 2026-12-25 (Q6): the order stands, as it is Scotty's. F9 is put to him as data. G1 is held before any RP2350 work order.
- **F10 · A rule-for-new-work check, not built.**
  - **The finding:** `places.sh` could ratchet ST-token lines in the neutral modules once M1 exists (`BOUNDARY.md` §4).
  - **Type:** backlog (the scope test: it protects nothing yet).
  - **Recommendation:** a CI work order after M1.
  - **Decision:** ruled 2026-12-25 (Q7): a CI work order after M1, as a §7.1 row. Until then, review checks `RUL-23`.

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

## The architect's rulings at the stop (2026-12-25)

Answered from this file, `spike/5100/BOUNDARY.md` and `PRIOR.md` (R5, R11, R12a, R13). An independent review of this PR's first draft corrected its citations, the refresh's method and Q4's wording. Each ruling is recorded where it binds: the roadmap rows and log, and `architecture.md` `RUL-08` and `RUL-23`.

- **Q2 · the `1219` refresh: yes, now, as `AET-WO-5101`.** It reads only and runs no solver, so it fits the load rule. It also turns a known lower bound into a count before any P5 work order spends against it.
  - It re-runs `spike/1219/reader.py` at a pinned `main` and classes only the units that are new or changed since `1219`'s inventory, plus `crates/aethelgard-ir/data/ardupilot-h7-clock.tsv`.
  - It also reads `svd-hal`'s `board.rs`, the CLI's `renode.rs` and the IR's `solve.rs` in full, for this audit's recall gap (F6), and second-lenses this audit's single-lens recall rows.
  - The rules are `1219`'s `RULES.md` and this audit's `CLASSES.md`, unchanged. Any amendment is written down with its reason.
- **Q3 · `RUL-08` and the H743: re-read the ruling, and add a row.**
  - `RUL-08` now reads: **the same silicon, one part string held.** ST describes the H743 as the H753's silicon minus the crypto block, so no IR fact is expected to differ, though this audit did not measure that. The engine holds one part string, `STM32H753ZITx`, and refuses every other by name (`pin_table`'s `UnknownPart`, the guard's package match). That refusal is correct (`INV-06`), not a defect.
  - Accepting an H743 part string is a §7.1 row. It means the H743's pin data, taken from ST's open pin data as the H753's is (`architecture.md` §2.8), and a test that each H743 verdict matches the H753's in every field but the part string. That test is what measures "no fact differs". It has no owner until a user or a board asks for it.
- **Q4 · `R11` stands, narrowed by one case. `R12a` does not supersede it.**
  - `BOUNDARY.md` stays a **proposal**: no module is extracted, and no seam is designed, until G1 (the RP2350 datasheet) is held, or another second family's document is.
  - What `R12a` asked for exists: the audit, the proposal, and a rule for new work. The rule for new work designs no seam. It only says where a new ST fact may be written. So it is adopted now (Q7), under `R11`.
  - **The narrowing, said plainly:** `CLASSES.md` tie-break j calls a dispatcher the seam itself, so M1 *is* a seam. `R11` is narrowed to allow **a dispatcher with one arm, the H7's**, because every gate already refuses a part other than the H753 and the dispatcher only moves where that refusal is decided. Nothing on the second family's side is designed: no trait, no second arm, no neutral type. M4's identity (Q5, Q7) needs no narrowing, since it binds files and designs no interface.
  - This also amends the roadmap's `1219` F2 row (`R13`, "with the second vendor, not before"): M1's one arm lands in `4500`, and the rest stays with the second vendor.
- **Q5 · a guarded header names only the Tviburi members the verdict used, and each one's own ledger rows.** It names neither the whole release nor the whole ledger (both are hashed whole today, `campaign.rs:1658-1664`), and the release is not per family.
  - Per-family releases would multiply Tviburi's release work for every family, and still move every H7 header on any shared fix.
  - Naming the members keeps `INV-08`'s promise in the only form it can hold: an H7 verdict moves when something it judged with moves, and never because another family's model was added.
  - **When:** this changes the header's shape once. It must land **before P5's first build work order merges**, so that P5's exit gate (every committed verdict byte-identical before and after, `INV-08`) compares against verdicts committed after the change. That makes it P4 work. It goes into `4420`'s identity work, with M4's per-family binding (Q7): one header change, not two. `AET-WO-4420` carries the amendment. If stage B cannot take it at no extra cost, it is `4420`'s next stage, still ahead of any P5 build work order.
- **Q6 · the family order stands: the RP2350 next, with G1 held first.**
  - The order is Scotty's (2026-11-24), and reordering it is reserved to him. F9 is real data, so it goes to him as data, not as a ruling: the F405 is cheaper on the twin, the ArduPilot table and Tviburi; the RP2350 is the stronger test of the IR's neutrality.
  - The architect's recommendation to him is to keep the RP2350. Its cost is the point: a second ST family would pass through the H7's seams without testing them.
  - Holding G1 is a precondition of any RP2350 work order, and a §7.1 row.
- **Q7 · adoption.**
  - **M1 (the `Family` dispatcher): yes, into `4500`**, when the architect writes it. That is its scope line, and it moves no verdict.
  - **M4's per-family `.repl` binding: yes, into `4420`**, together with Q5's header members, on the terms in Q5.
  - **The rule for new work: yes, now, as `architecture.md` `RUL-23`**, not as `docs/process.md`. It is a rule about the code's shape in this repository. `docs/process.md` is the same text in all three repositories, and is about how work moves. Reviews check `RUL-23` from today.
  - **F10's ratchet: a CI work order after M1 lands**, as a §7.1 row. Until then the check is review.

**After this PR merges:** `aet5100` deletes `wo/aet-5100-family-audit` at its next mint, and takes `AET-WO-5101`.
