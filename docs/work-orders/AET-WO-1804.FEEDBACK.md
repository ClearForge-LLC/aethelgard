# AET-WO-1804 FEEDBACK: the ordered board's verdict, and a quickstart that reaches `verify` (audit D2, D4)

Builder `aet4415`. Branch `wo/aet-1804-d2-d4` from main `f02c8fc5`, moved to `b649e662` (#583) before the first commit. A measurement (step 0), then one build.

## Rulings

- **Bus, 2026-12-30T08:25Z (step 0 accepted):**
  - **D2: as proposed, without waiting for Scotty.**
    - `fab/sentinel-01-bench/as-ordered/` holds the two candidate verdicts and `3e0bc749…` (marked as ruled out), the ELF, and a statement that names the bound's source honestly.
    - Today's verdict goes beside `MANIFEST.json`, with a refresh rule tied to the manifest.
    - A CI workflow change is posted before it is built.
  - **D4:**
    - Block 2 gets its own assert set, with the scenario swapped beside SPEC on main's image test.
    - It makes its own `mkdir -m 700` directory, with one prose line on `ScratchUnsafe`.
    - The scenario is `pullup-2k2`.
    - The PR's quickstart job time is the CI figure; stop past 20 minutes.

## F1. Step 0 (posted 2026-12-30T08:07Z)

- **D2, recovered, byte for byte, from `bench-package` job logs.** The artifacts are gone (`retention-days: 7`).
  - Each logged verdict line, cut textually at the top-level `,"fab":{` (or `,"against_fab":`), hashes to a committed `verdict_sha256`.
  - The ordered ELF is git blob `aa266677`.
  - The order's time is not recorded. The rev-s01 brief's mtime (2026-11-19 15:16:47Z) bounds it, which leaves two candidates that differ only in five campaign hashes.
  - Scotty is asked for the time on his list.
- **D4:** `verify` with one scenario runs in the engine image alone, which is built `FROM` the tools image, with `--network none`.
  - It took 2:17.8 on Furnace pinned to 4 cores.
  - Calibrated against CI's bench run (274 s on CI, 2:57.4 here), that is about 3.5 minutes on CI, estimated.

## F2. The build

- **D2:**
  - `as-ordered/` holds the three verdicts (each named by its sha256), the ELF and the statement.
  - `fab/sentinel-01-bench/VERDICT.json` is the verdict `MANIFEST.json` names.
    - It sits beside `package/`, not in it: `--against-fab` compares the directory whole, and the ordered-name test names any other file.
    - Its bytes are the stripped line from main's own `bench-package` log. `b649e662`'s job 163130664569 printed the same bytes as `f02c8fc5`'s job 163063739575.
  - Two tier-1 tests in `bench_board_tier1.rs`:
    - `the_as_ordered_record_holds`: the file set, every byte, `pass`, and the ELF the verdicts name.
    - `the_committed_verdict_is_the_one_the_manifest_names`: the refresh rule.
  - One-line pointers in `ORDER.md` and `BENCH.md`.
  - `ORDERED.sha256` and every byte of `package/` are unchanged.
- **D4:**
  - `README.md` gains block 2 between `<!-- quickstart-verify:begin -->` and `<!-- quickstart-verify:end -->`. It fetches both files from the pinned commit, each checked against its hash, and lays them out so the scenario's `base` path resolves. It runs `verify` and asserts one line, `{"ok":true,"verdict":"pass",` and the scenario.
  - `quickstart.yml` extracts both blocks with one function. The pin check requires one commit across both blocks.
    - On main's image test, block 2's own step swaps IMAGE, SPEC, SCENARIO and the two checksum lines, each exactly once, and diffs the rest.
    - Block 2 also runs as written.
    - The provenance step requires both blocks to pin one image.
- **`ci/docs-tests.tsv`: two rows, so `bench_board_tier1` now runs on docs-only pull requests too.**
  - `README.md`, `cites`: the new test names `as-ordered/README.md` in the directory's file set and never reads it. The adversarial pass found the literal (`route.sh check` rc 1).
  - `fab/sentinel-01-bench/as-ordered`, `reads`: the test walks the directory, which holds a docs-only file, so a docs-only change there (an added `.md`) can turn it red. The gate's routing step found this once the files were tracked.

## F3. Evidence

- **Tier 1:** `bench_board_tier1`, 16 of 16 pass.
- **Mutants, one per new guard, all killed:**
  - On the data:
    - a byte of `VERDICT.json`;
    - a newline appended to it;
    - an extra file in `as-ordered/`;
    - a byte of a candidate verdict;
    - the ELF swapped for today's.
  - On the workflow, with a docker stub:
    - two SCENARIO lines;
    - the scenario's checksum path changed;
    - a second pinned commit;
    - a block that pins no commit;
    - another image;
    - no SPEC line.

  The unmutated control reached docker.
- **Every `quickstart.yml` step, run locally** from its YAML through a docker shim (rootless podman, capped, 4 cores, `--userns=keep-id`):
  - block 2 as written: 139 s;
  - block 2 on the main-image path, with 0.4.0's image standing in and `GITHUB_SHA` its revision: 138 s;
  - block 1 both ways: 3 s and 4 s;
  - provenance: green.
- **The PR's quickstart job** is the CI figure (the PR's post).

## F4. Adversarial pass

An independent read-only reviewer read the diff and checked the statement's claims against git. Found and fixed:
- **(1)** the `docs-tests.tsv` row above;
- **(2)** a rerun in the same directory failed on `mkdir`. The block now refuses with a message that says what to do, rather than removing anything of the reader's;
- **(3)** a workflow comment said the scenario names its spec "by path and hash"; it is by path, and `verify` holds the bytes.

The reviewer found nothing in the sed patterns, asserts or tests. It confirmed every git-checkable claim in `as-ordered/README.md` and the ten ordered hashes.

## F5. Reduction pass (diff)

**Reduction pass (diff): −3 net · 1 duplicate removed · 0 dead paths removed · 0 protected kept · 0 findings below.**
- **The duplicate:** block 2's main-image step re-checked the image digest, re-pulled it and re-read its revision label. The block 1 step just before it, in the same job and under the same `if`, already does all three and stops the job if one fails. The step's remaining mutants still fail.
- **The pins in both blocks stay.** Each block is self-contained for a reader, and CI holds them equal: one commit across both, one image.

## For the next release's notes

- **D2 closed:** `fab/sentinel-01-bench/as-ordered/` and `VERDICT.json` (this WO).
- **D4 closed:** the README's verify block, run by `quickstart.yml`.
- **Still open: whether `VERDICT.json` reaches the write dispatch's artifact.** It needs the `ci.yml` change posted 2026-12-30T08:40Z, which waits on its ruling. Until then a re-bind commits `VERDICT.json` by the tier-1 test's message: the verdict line from the dispatch's log, cut as `as-ordered/README.md` states.

## Worth keeping

- **A `bench-package` verdict outlives its artifact in the job log.** Cut the line at the top-level `,"fab":{` or `,"against_fab":`, textually, and its sha256 is `MANIFEST.json`'s `verdict_sha256`. That is how the order-date verdicts came back after their 7-day artifacts expired.
- **`verify` refuses group-writable scratch (`ScratchUnsafe`).** A run directory made under umask 002 is refused, so any block or script that runs `verify` makes its own directory with mode 700.
- **The engine image is the tools image plus two binaries,** so anything that runs in the tools image runs in the engine image.
