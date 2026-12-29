# AET-WO-5108 FEEDBACK: the tools image carries ST's STM32F405 SVD

**The answer: built to Amendment 1, with R1 (b). This is PR 1 of 2.**
- **The image:** the tools image fetches ST's `Keil.STM32F4xx_DFP` 3.1.1 pack, checks it, and takes only
  `STM32F405.svd` v1.7 (Apache-2.0) and the pack's `LICENSE-Apache-2.0`, each checked. It places them in Renode's
  tree, at `/opt/renode/platforms/cpus/STM32F405.svd` and `…/STM32F405.svd.LICENSE-Apache-2.0`.
- **The pins:** Renode's pinned set goes from **1970 files to 1972** (`9b527137…` → `15f74329…`). The engine pins the
  new set and, for one cycle, still admits the old one (`run::PREVIOUS_SETS`). So `ci.yml` on `container/IMAGE`
  (`8fa6db49`) and `tools-image.yml` on the new image are both green.
- **The recorded hash:** the SVD and its licence are inside Renode's recorded hash, as ruled. It moves from
  `9244a0af…` to `e27da62c…`.
- **PR 2** follows `main`'s publish. It moves `container/IMAGE`, empties `PREVIOUS_SETS` (a tier-1 test makes it),
  and carries the bench package's CI-written `MANIFEST.json`, whose state-sequence hashes move with the recorded hash.
  It also does the published-image run.
- **One deviation from the WO's wording:** the engine proves the load, not the hello. `simulate --firmware` needs
  `--spec`, the platform must be the one emitted for that spec, and `AET-WO-5105` refuses an F405 spec. So the hello
  prints through Renode run directly in the same image, as in 5106. Posted 2026-12-28 23:0xZ, accepted 23:10Z, with
  the PR 1 / PR 2 split and the two `/opt/renode/platforms/cpus/` paths.

## PR 2, 2026-12-29: the IMAGE bump

- **`container/IMAGE`:** `8fa6db49…` → `b8420021…`, `main`'s publish from `18f66fcd` (#569's merge), in
  `tools-image.yml` run 52439473025, read back from ghcr (tag `18f66fcd…`, 26 layers to `8fa6db49`'s 25, revision label `18f66fcd`). The publish job's log shows only `03cf1db8…`, which is the corresponding-source artifact, not the image.
- **`run::PREVIOUS_SETS` is empty.** `previous_sets_are_exactly_the_pinned_image_s` demands it once IMAGE names
  another image, and `a_release_admits_no_previous_set` lets a release through again.
- **The bench package:** `fab/sentinel-01-bench/package/MANIFEST.json` is CI's dispatch `write` (`ci.yml` run
  52447875874, dispatched by the architect on `cd9ee56c`), committed unchanged. Only `verdict_sha256` moves, `abcd99a9…`
  → `54a57df7…`: the state-sequence hashes it binds move with Renode's recorded hash, `9244a0af…` → `e27da62c…`.
- **#569's branch** was deleted at its tip `2154bfb7`.
- **P3, CI cost: right in kind, wrong in size.**
  - The image job took 14.0 min in #569's first PR run, against 11.2 min at the previous `main` push. That
    includes a 98 s build step. The two later PR runs took 10.1 min.
  - The whole `tools-image.yml` run with its 20 shards took 59–65 min on each PR head.
  - The image grows by 2,028,390 bytes, not 74 KB, because Amendment 1's file is the uncompressed v1.7 SVD plus
    its licence.
- **P5: right.** The IMAGE digest moves to `main`'s publish, as above.

Base: main `64622f5e` (Amendment 1, #568).

## Architect, 2026-12-28: Amendment 1 and R1

- **21:25Z:** the owner ruled R3: ship the SVD if ST's terms allow it. ST's own current copy is Apache-2.0, so
  Amendment 1 (#568) replaces the unlicensed v1.5 mirror with ST's `STM32F405.svd` v1.7. Step 0 compares the two
  first.
- **21:50Z, "go".** R1 is (b): a one-cycle transition pin, **with the SVD and its licence inside the recorded hash.**
  Leaving the file that sets every untagged reset value out of the record would be a silent hole. The PR names both
  counts. Extracting with `python3 -I` is fine, if it's present and pinned. Only the two members are extracted, and
  each is checked.

## Amendment 1 step 0 (`spike/5108/STEP0.md`)

- **The diff:**
  - USART1 SR, DR and CR1, the only registers the hello touches, are the same in v1.5 and v1.7;
  - at the 1,228 addresses both files hold, 0 reset values and 0 sizes differ;
  - 41 addresses are only in v1.5 (37 of them NVIC, which Renode models), and 161 only in v1.7.
- **The hello, with Renode run directly** (pinned image, `--network none`):
  - it prints `AET-5103 F405 HELLO` (`edfc7d18…`) on both files, plain and with every peripheral access logged;
  - the logs are the same apart from the SVD-load lines;
  - none of its 44 accesses is answered by the SVD.
- **No stop condition held.**

## Item 2: what changed

- **`container/Dockerfile`:**
  - one `RUN`, after Kani so every layer above stays cached: the pack by `curl` and sha256; the two members by
    `python3 -I` (python3.13 3.13.5-2+deb13u5, from the KiCad base image pinned by digest); each member by sha256;
    `install -o root -g root -m 0644`; the pack and the extraction removed;
  - the first form used `;` inside the Python. `check-pins.sh` refused it ("';' … would let a failed check pass"),
    so it is one expression instead; the check was not loosened.
- **`container/TOOLS` and `run::TOOL_SETS`:** Renode at `15f74329e280f4af198313f6e3adb2e8198dab706af00431e329c6d8ce35951b` 1972.
- **`run::PREVIOUS_SETS` and `run::admitted()`:**
  - `PREVIOUS_SETS` holds `8fa6db49`'s Renode pin (`9b527137…` 1970). `bound` binds against `admitted()`, which is
    `TOOL_SETS` then `PREVIOUS_SETS`.
  - `bind` admits a set equal to any of its tool's pins. A refusal names each pin, and with one pin its text is
    unchanged.
  - The recorded hash is unchanged: it leaves out only `*.repl`.
- **Three tier-1 tests:**
  - `a_set_binds_to_any_of_its_tool_s_pins`;
  - `the_engine_admits_its_pins_and_the_previous_image_s`;
  - `previous_sets_are_exactly_the_pinned_image_s`, under which `PREVIOUS_SETS` is non-empty exactly while
    `container/IMAGE` is `8fa6db49`, so PR 2 must empty it.
- **`container/TOOLS-SOURCES.md`:** the SVD, its licence and the pack, in the list of parts not under the GPL or LGPL.
- **Wording:** `run.rs` and the CLI README say the engine admits the previous image's set until the IMAGE bump.
- **`spike/5108/`:** `STEP0.md` and its files; `rehearse-a.sh`, `rehearse-b.sh`, `plant-licence.sh` and `rehearse/`.

## The rehearsal (`spike/5108/rehearse/`, one hold of the suite lock, 2026-12-28 22:58Z)

All three containers ran the pinned image (`8fa6db49`) through `capped-run` (16 GiB, swap 0, read back).

| Container | Network | What | Result |
|---|---|---|---|
| A | pasta | the Dockerfile's own new `RUN`, read from the file (`run.txt` `aead817a…`), run as Docker runs it | rc 0. Both files land, root 0644, with their hashes. The pack and `/tmp/dfp` are gone |
| A | | the same text with the pack's hash wrong | rc 1: `/tmp/stm32f4xx-dfp.pack: FAILED` |
| A | | the same text with the SVD's hash wrong | rc 1: `/tmp/dfp/CMSIS/SVD/STM32F405.svd: FAILED` |
| A′ | pasta | the same text with the licence's hash wrong (`plant-licence.sh`, 12-29, same `run.txt` `aead817a…`) | rc 1: the pack and SVD `OK`, `/tmp/dfp/LICENSE-Apache-2.0: FAILED`; neither file installed |
| A | | `tool-manifest.sh write`, then `check` against the new `container/TOOLS` | `set renode 15f74329… 1972`, every other set unchanged. `TOOLS BOUND: 6 sets, 2976 files` |
| A | | the CLI, `cargo build --locked --offline -p aethelgard-cli` (no `stand-ins`) | `d6ce728b…` |
| B | none | the two files and A's manifest at their image paths, as the new image holds them: `doctor` | Renode bound (the new pin) |
| B | | `simulate --platform spike/5108/stm32f4-st-v17.repl` | pass, no `[ERROR]`. 1 CPU, 58 peripherals. `tool.sha256` `e27da62c…`, the recorded hash computed from the manifest |
| B | | the hello, Renode run directly on the same wrapper | "Loaded SVD … STM32F405". UART `AET-5103 F405 HELLO`, `edfc7d18…` |
| C | none | the pinned image as it is: `doctor` | Renode bound (the previous pin) |

- `doctor` exited 1 in B and C only because the bridge wasn't built for the rehearsal (`BridgeUnavailable`). Every
  tool it judged was bound.
- The wrong-hash plant for the licence line wasn't run. That line has the same `sha256sum -c` shape.
- After the rehearsal, only comments in `run.rs` and the README's wording changed. The code A built is the code
  pushed.

## Gates

- **Mutants, one per new guard, against `run::tests`; every kill read:**
  - M1, `bind` takes the first pin only: killed by `a_set_binds_to_any_of_its_tool_s_pins`, whose `Err` names both pins;
  - M2, `admitted()` drops `PREVIOUS_SETS`: killed by `the_engine_admits_its_pins_and_the_previous_image_s`;
  - M3, `PREVIOUS_SETS` emptied: killed by `previous_sets_are_exactly_the_pinned_image_s`, which names
    `container/IMAGE`'s `8fa6db49`.
- **The architect's review (2026-12-29T01:35Z): `PREVIOUS_SETS` was unbounded.** A scratch copy with
  `("renode","1111…",7)` and `("kicad-cli","2222…",3)` added passed all three tests, and `bind(&admitted())` admitted
  a third Renode pin. Fixed:
  - `previous_sets_are_exactly_the_pinned_image_s` now asserts `PREVIOUS_SETS` equals exactly
    `[("renode","9b527137…",1970)]` while `container/IMAGE` is `8fa6db49`, and is empty otherwise;
  - `the_engine_refuses_a_set_it_does_not_admit`: for every tool in `admitted()`, `bind(…, &admitted())` refuses an
    unknown planted set;
  - `a_release_admits_no_previous_set`, the release check. A release's bump takes `-dev` off the version
    (`docs/releasing.md`), so this fails on the bump's pull request while `PREVIOUS_SETS` is non-empty. It does not
    stop a tag pushed by hand on a commit with no CI run; tags are the operator's. F4's rule stands beside it.
  - Mutants, each kill read:
    - M4, the reviewer's two entries added: killed by `previous_sets_are_exactly_the_pinned_image_s`, whose `left`
      lists the three entries;
    - M5, `bind` skips the match when a tool has more than one pin: killed by
      `the_engine_refuses_a_set_it_does_not_admit` and `a_set_binds_to_any_of_its_tool_s_pins` (`unwrap_err` on `Ok`);
    - M6, a planted release bump (`version = "0.4.0"`): killed by `a_release_admits_no_previous_set`.
  - Nits: the test plant's `STM32F405.svd` file and the "ST's SVD" test text are now neutral. The licence plant is
    run (row A′).
  - `run::tests` 37/37, `rul23_ratchet` 10/10, `cargo fmt --check` clean.
- **The adversarial pass** (a fresh agent; read-only; Opus, since this is admission logic). Nothing blocks. It
  recomputed `15f74329…` 1972 itself, and it expects both workflows green. Its findings:
  - F1, comments and the README still described one pin per tool: fixed.
  - F2, the 21:50Z ruling wasn't in the repository: recorded above.
  - F3, test gaps:
    - nothing in tier 1 holds `bound()`'s wiring to `admitted()`. Engine-smoke and `ci.yml`'s tier 2 hold it on the
      old image, and container C did here;
    - `the_engine_admits…` is close to a tautology, but it is the test that kills M2;
    - the licence plant wasn't run: run on 12-29 (row A′);
    - tier 1 now holds `bind` through `admitted()` (`the_engine_refuses_a_set_it_does_not_admit`).
  - F4, a release cut while `PREVIOUS_SETS` is non-empty would keep both pins: **no release tag until PR 2 merges**; CI now refuses a release bump (above).
  - F5:
    - the first draft put the SVD in the GPL/LGPL table: moved to the list of other licences;
    - the hashes stand in both the Dockerfile and `TOOLS-SOURCES.md`, with no check that ties them, as for the
      Renode asset: reported, not changed.
  - F6, a long doc line: rewrapped.
- **Reduction pass (diff): nothing to remove · 0 duplicates removed · 0 dead paths removed · 0 protected kept · 1
  finding below.** The pack, SVD and licence hashes are in both the Dockerfile and `TOOLS-SOURCES.md` (F5).
- `check-pins.sh` and `test-check-pins.sh` pass.
- `ci/prepush.sh` at `26713d19` ran every stage. One target failed: `rul23_ratchet`. The doc comment on
  `PREVIOUS_SETS` named the chip and the file kind in `run.rs`, a neutral module (RUL-23). The line now cites the WO
  instead; the baseline is unchanged. That target, rerun, passes 10/10, and `cargo fmt --check` passes. The rest of
  the gate is green at `26713d19`, and the fix changes one comment line, which nothing else reads.

## Predictions, scored

The predictions were made at the 12-27 step 0, for the v1.5 file. Amendment 1 changed the file.
- **P1, the change: right, with two differences.**
  - One `RUN` after Kani, as predicted.
  - The count is 1972, not 1971, because Amendment 1 adds the licence beside the SVD.
  - `check-pins.sh` needed no change, but it refused the first Python form, which used `;`.
- **P2, a wrong hash fails naming the file: right.** It failed for the pack and for the SVD.
- **P3, CI cost:** scored when CI runs. The image grows by 2,028,390 bytes (the SVD plus the licence), not 74 KB.
- **P4, the engine loads offline with no `[ERROR]`, and the hello prints: right in the rehearsal** (58 peripherals,
  1 CPU). The published-image run is PR 2's.
- **P5:**
  - Renode's recorded hash moves from `9244a0af…` to `e27da62c…`: right, as computed and as `simulate` recorded it;
  - the IMAGE digest goes from `8fa6db49…` before to `main`'s publish after, which comes in PR 2.

---

# The 2026-12-27 stop (history)

## Architect, 2026-12-27T08:40Z: the stop accepted

- **R1:** (a), a red `main`, is refused. (b) and (c) both wait on R3, because R3 can remove the cycle altogether.
- **R3** goes to the owner, since a published image with an SVD that carries no licence text is redistribution. The
  architect recommends R3-alt: no SVD in the image. The engine would read one SVD the user passes by path, checked
  by sha256, with a Landlock read grant for that one named file. That is a crate change and would amend 5108.
  Nothing would be redistributed, no pinned set would move, and H7's recorded Renode hash would stay.
- **R2:** the path lean stands if the image route is chosen.
- This record merges on green. The builder stays idle until the ruling.

## Step 0: how the image pins its inputs today

- **Downloads:** every one is `curl -fsSLo PATH https://URL`, then `&& echo "<sha256>  PATH" | sha256sum -c -`, and
  `container/check-pins.sh` refuses any other shape. Tviburi's release already lands inside `/opt/renode` this way
  (`Dockerfile`, the Tviburi `RUN`).
- **Publishing (`RUL-15`):** only `tools-image.yml`'s `publish` job on a push to `main` publishes. A later PR moves
  `container/IMAGE` to the published digest.
- **The tools are bound by their bytes (`AET-WO-4420` Q1 (a)):**
  - `tool-manifest.sh` writes `/TOOLS-MANIFEST` at build. Renode's set is every file under `/opt/renode` (only
    `tviburi/` is pruned), plus `/usr/local/bin/renode` and three dlopened libraries.
  - `container/TOOLS` pins each set's sha256 and file count. `tools-image.yml` holds the built image to it (`planted`
    on the PR, `check` before publish).
  - `run::TOOL_SETS` (`run.rs:269`) is the engine's copy, held to `TOOLS` by `tool_sets_are_container_tools`.
  - `run::bind` refuses an image whose set differs (`ToolUnbound`, exit 4) in a build without `stand-ins`. A test
    build runs the tool as a stand-in, and `doctor_tier1::the_image_s_tools_bind_to_their_pinned_sets` (with-tools)
    is where tier 2 shows the image's tools are the pinned ones.
- **Measured from the pinned image** (`8fa6db49…`, manifest copied out with `podman create` + `podman cp`, no
  container run; copy at `/scratch/forge/aet-5108-runs/step0/TOOLS-MANIFEST-8fa6db49`, sha256 `1eb33d5f…a2df0`):
  - Renode's set is `9b527137…a0b1e0`, 1970 files, equal to `TOOLS`. No `.svd` file is in it.
  - Renode's recorded hash (the set less every `*.repl`, what a verdict and an archive header name; BQ2) is
    `9244a0af9633901958badf81901fd38952f1d2b2ef18ca605481f34e9d8d2831`. No committed file holds it (`git grep`).
- **No image change has landed since `TOOL_SETS` arrived** (#537, B1b). `container/Dockerfile`'s last change is #514.
  So no route has been ruled for this case: 4420 moved `TOOLS` (#532) before the engine had `TOOL_SETS`.

## The stop: the pins form a cycle

Putting `STM32F40x.svd.gz` under `/opt/renode` makes Renode's set 1971 files with a new hash. Every combination of
pins in one PR is red somewhere:

| `TOOLS` and `TOOL_SETS` in the PR | `tools-image.yml` (the image the PR builds) | `ci.yml` (`container/IMAGE`, still `8fa6db49`) |
|---|---|---|
| left old | red: "the tools, bound by their bytes" refuses the 1971-file set. `publish` runs the same check and needs `image`, so **nothing is ever published** | green |
| `TOOLS` new, `TOOL_SETS` old | red: `tool_sets_are_container_tools` | red: the same unit test |
| both new | green | red: `doctor_tier1::the_image_s_tools_bind_to_their_pinned_sets` (Renode unbound in the old image); `bench-package*`'s `verify` runs a plain `cargo build -p aethelgard-cli` (no `stand-ins`), so it should stop with `ToolUnbound` at Renode. Both are from reading the code, not measured |

**In the third row, `main` stays red on `ci.yml`, for every builder,** from the merge until the IMAGE-bump PR merges.
That PR can only start after `main`'s publish run. This window is what needs a ruling.

**A second engine effect, either way.** The SVD isn't a `*.repl` file, so `bind` keeps it in Renode's recorded hash.
Every H7 verdict and archive header would then name a new Renode hash for a file no H7 run loads. That works against
BQ2's aim ("another family's file moves no H7 verdict"). No committed fixture moves, because nothing committed holds
`9244a0af…`.

## For the ruling

**R1: how the pins move** (the architect's call: (b) and (c) touch admission, which is gate logic).
- **(a) Accept the red window.** PR 1: the Dockerfile, `TOOLS` and `TOOL_SETS`. Merge with `ci.yml` red on the rows
  above, publish, then PR 2 moves `IMAGE`. No engine logic changes, but `main` is red for one publish cycle plus a
  review.
- **(b) A transition pin. My lean.** For one cycle, `TOOL_SETS` holds two Renode pins, the old set and the new.
  PR 1 is then green against both images. PR 2 moves `IMAGE` and removes the old pin. This is a small, temporary
  widening of `bind`, with a test that holds the old pin to the old `IMAGE`, and `main` stays green throughout. In
  the same change, `bind` would leave `*.svd.gz` out of the recorded hash, as it does `*.repl`, which keeps BQ2's aim.
- **(c) Keep the SVD out of Renode's set.** Prune it in `tool-manifest.sh` and bind it some other way at run time,
  for example as a pinned file `simulate` hashes and records. `TOOLS` and `TOOL_SETS` stay as they are, and PR 2 is a
  plain IMAGE bump. But this departs from Q1 (a) ("every file each executed tool runs or loads"), and the engine
  would gain a pin for an F4 file.
- **Not proposed:** placing it at `/opt/renode/tviburi/`. That tree is pruned from the set, and `check-tviburi.sh`
  checks only `model/` for extra files, so it would pass. But the tree is Tviburi's release, and nothing would bind
  the file at run time.

**R2: the path.** The WO says "the path the stock `stm32f4.repl` expects", but the stock file names a URL
(`stm32f4.repl:394`, `ApplySVD @https://dl.antmicro.com/projects/renode/svd/STM32F40x.svd.gz`), not a path.
5106 passed only through its wrapper `spike/5106/stm32f4-offline-tree.repl`, which applies
`/opt/renode/platforms/cpus/STM32F40x.svd.gz`. That file is the gzip as fetched: `d71b3e11…`, 74,195 bytes, is the
`.gz`. **My lean:** that path and name, with the wrapper staying a user file. Patching the stock `stm32f4.repl` would
move a stock file's pin (`RENODE_FILES`).

**R3: the licence.** The file has no licence or copyright text (`<version>1.5</version>`, no comment naming ST or
terms). `TOOLS-SOURCES.md` needs a row with a licence, and the image is published. Since the 22:05Z ruling kept
ST's files out of the repository, redistributing this one in the image may be the owner's call. I've not put it on
his list; say if it belongs there.

## Predictions (to score once built)

- **P1, the change:**
  - one `RUN` after the Kani step, before `COPY KICAD-LICENSE.md`, so every cached layer above it stays cached:
    `curl -fsSLo /opt/renode/platforms/cpus/STM32F40x.svd.gz https://dl.antmicro.com/projects/renode/svd/STM32F40x.svd.gz`,
    `&& echo "d71b3e11…  /opt/renode/platforms/cpus/STM32F40x.svd.gz" | sha256sum -c -`, `&& chmod 0644 …`;
  - `TOOLS`' and `TOOL_SETS`' Renode row becomes 1971 files;
  - a row in `TOOLS-SOURCES.md`;
  - no `check-pins.sh` change.
- **P2, a wrong hash:** `sha256sum -c` prints `/opt/renode/platforms/cpus/STM32F40x.svd.gz: FAILED`, and the build
  fails at that step, naming the file.
- **P3, CI cost:**
  - the image build is warm through the Kani layer, then reruns the new step, the source offer and the manifest
    (under 2 min more than a cached build);
  - the image grows by about 74 KB;
  - the rest is what any `container/` change costs, the whole `tools-image.yml` run with its shards, and PR 2 runs
    `ci.yml`'s tier 2 again.
- **P4, the engine in the published image:** `simulate --platform spike/5106/stm32f4-offline-tree.repl` passes
  offline with no `[ERROR]` line, 58 peripherals and 1 CPU. The F405 hello prints `AET-5103 F405 HELLO`. 5106's run 2
  showed this with the same file bind-mounted at that path (`spike/5106/run2/`).
- **P5:** the IMAGE digest moves from `8fa6db49…` to the digest of `main`'s publish. Renode's recorded hash moves
  from `9244a0af…` unless R1 leaves the SVD out of it.

## Housekeeping

- `wo/aet-5106-f4-twin` (merged as `0bcd9a3b`) is deleted at my next push.
- 5106's scratch is cleaned to what its records cite: `aet-5106-runs/{inputs,src,w}`. Its target was moved to
  `/scratch/forge/aet-5108-target` for this WO.
