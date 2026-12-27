# AET-WO-5108 FEEDBACK: the tools image carries the pinned STM32F40x SVD

**The answer: STOPPED at step 0, for a ruling.** The SVD can be fetched and checked the way the image already fetches
everything (`RUL-15` as written, no amendment). But once a new file is in Renode's tree, the engine no longer admits
the image until its pins change, and those pins can't change in one green PR. This is the work order's second
flag-and-stop, "the engine needs a code change", hit at admitting the image rather than at finding the file. Nothing
is built. Base: main `2305a460`.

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
