# AET-WO-1803 FEEDBACK — the 0.4.0 release

**Builder:** `aet4415` (Claude Opus 5.5), worktree `/scratch/forge/aethelgard-1803`, branch `wo/aet-1803-release-0.4.0` from `main` `5d835ea4` (#579). The measurement was taken on `70a56517`, and §4 of it shows `5d835ea4` moves no version byte and no dependency.
**State at this PR:** steps 1 to 3: the measurement, the release notes and `RELEASE-0.4.0.md`, `docs/releasing.md`, and `RELEASE-0.3.0.md`'s pointer. **The bump (step 4) is not in it.** It waits for the architect's window, after `serde` 1.0.230 (`wo/aet-1803-serde`) merges.

Labels: **[read]** read at source; **[measured]** run on Furnace; **[derived]** neither.

## 1. Rulings

| When (2026-12-29) | Question | Ruling | Where it went |
|---|---|---|---|
| 15:55Z | Start | #574 merges on green. Do step 1 now, read-only plus dry runs, then steps 2–3; the bump waits | this branch |
| 16:30Z, Q1 | Is a ruled backlog remainder of an audit false pass "still open" (the stop)? | No. A remainder with a backlog row the architect ruled earlier is a known limit. The release notes list each by finding id, with its row, under "Known limits", right after 0.3.0's known issue. Trace V6, I9 and E2: fixed, ruled remainder, or open with no row (a stop) | `measure.md` §7; `RELEASE-0.4.0.md` "Known limits" |
| 16:30Z, Q2 | `serde` 1.0.229 is yanked | Move to 1.0.230 before the release, in its own small PR. Proof: tier 1, `final` against `main` with no hash moved, and the bench write's bytes equal to `main`'s. It lands before the bump | `wo/aet-1803-serde`; `measure.md` §6; `docs/releasing.md` step 5 |
| 16:30Z | The work order says 0.3.0 read specification 32 | "My WO was wrong": use the measured value. **0.3.0 read 31** (`ec440f71`, `aethelgard-ir/src/lib.rs:163`); 32 is `AET-WO-4310`/`4413`'s slice D (#414), merged after the snapshot | `measure.md` §8; the notes say 31 → 37 |
| 16:55Z | V6 had no owner (posted as a stop, 16:23Z) | V6 does not block 0.4.0: 0.3.0 shipped the same bytes unjudged, and 0.4.0 makes no new claim. The notes name it as a known limit, owned by `AET-WO-4434` (#578). E2 is a known limit on its 4418 Q7 row; I9 is fixed by #467 | `RELEASE-0.4.0.md`; `measure.md` §7 |

## 2. What was done

- **Step 1, the measurement** (`AET-WO-1803.measure.md`). No stop fired:
  - no crate is new, so the token needs `publish-update` only;
  - the publish order satisfies today's graph;
  - the hermetic dry run of all eleven exits 0 on a trial bump;
  - the bump moves no `ORDERED.sha256` byte (10 OK on `main` and on the trial);
  - the audit's open items are ruled known limits.
- **Step 2, the release notes,** in `RELEASE-0.4.0.md`, as 0.3.0's were in `RELEASE-0.3.0.md`. They lead with 0.3.0's known issue and its fix, then the known limits, each by finding id and row. Every capability is cited to its work order, and the specification goes 31 → 37.
- **Step 3:**
  - `RELEASE-0.4.0.md` in `RELEASE-0.3.0.md`'s form: the snapshot and how to check it, the token, the fresh-home dry run, the eleven publishes in order with what each prints, and the install and `validate` check. **The snapshot's hash is `<snapshot>`** until the bump's PR merges: the checklist says so, and is not ready to run before then;
  - `docs/releasing.md`: the token line (0.4.0 brings no new crate), and a new step 5, that the dry run's warnings name no yanked crate;
  - `RELEASE-0.3.0.md`'s notice gains one line pointing to 0.4.0.

## 3. Findings

- **F1. V6 had no owner** [read]. The review response routed V4–V8 to `AET-WO-4418`, and 4418 never named V6. Posted as a stop at 16:23Z; ruled at 16:55Z; `AET-WO-4434` now owns it.
- **F2. `serde`, `serde_core` and `serde_derive` 1.0.229 are yanked** [measured]. The dry run warns about them. 0.3.0, installed today with `--locked`, still installs with the same warnings (and `pin-project-lite` 0.2.17's), so it would not have broken the release check. Ruled Q2: 1.0.230 first. `docs/releasing.md` step 5 makes reading the warnings part of every release.
- **F3. The bump moves two files 0.3.0's did not** [measured]. They are `tests/fixtures/s024l-split.kicad_pcb`'s `generator_version` (`AET-WO-4415e`), and three DShot `defaults.parm` fixtures besides the seven `hwdef.dat` (`AET-WO-4412`). 0.3.0's `fab/sentinel-03/package` is gone. `measure.md` §4 has the full list.
- **F4. A guard the bump must pass** [read, measured]. `a_release_admits_no_previous_set` (`AET-WO-5108`) fails a release while `run::PREVIOUS_SETS` admits an earlier tool set. It is empty today. An image PR merged before the bump would have to leave it empty.
- **F5. My own trial script checked `ORDERED.sha256` from the wrong directory** (inside `package/`, so "0 of 20"). Re-run by hand from the right one: 10 OK on both. The kit's `trial2.sh` is fixed. The measure doc says so.
- **F6. A subagent's survey was a claim, and three of its lines were wrong.** It said that off the image only `validate` and `solve` run. In fact every tool subcommand is refused there, and a command that runs no tool works (`aethelgard-cli/README.md:357`). It also gave F4 the wrong description, and its list of the Q7 rows still open missed E4, F3, F6, T5, C3, D6, I6 and I11. I checked each row against `main`: all eight are open, and the notes list all sixteen. The spec table and the refusal names it gave were checked and right.
- **F7. Stale, not mine to edit:** `docs/handoff.md:31` still lists 4419 and 4420 as next.

## 4. Gates

- **This PR is documents only:** the measurement, `RELEASE-0.4.0.md`, `docs/releasing.md`, one line of `RELEASE-0.3.0.md`, and this file. No source, test, fixture or CI file. Tier 1 on the trial bump is in `measure.md` §4.
- **Reduction pass (diff):** nothing to remove. `RELEASE-0.4.0.md` restates `docs/releasing.md`'s publish order, as `RELEASE-0.3.0.md` does, because the work order asks for a checklist in that form. Each row says which crates it needs, and `docs/releasing.md` stays the procedure.

## 5. Still to do

1. **`wo/aet-1803-serde`** (`3a725f90`, `Cargo.lock` only: 3 entries, 6 lines): its gates are running. It is pushed when they pass, and lands before the bump.
2. **The bump, in the window** (step 4): the files in `measure.md` §4 in one commit, tier 1 again, then the architect's write dispatch on its head, its package committed unchanged. Then `RELEASE-0.4.0.md` names the snapshot once the bump merges.
3. **After the publish** (step 5): `main` to `0.5.0-dev`, from this branch.
4. **The architect's:** D2, D3 and D4 (`measure.md` §7).
