# AET-WO-4420 FEEDBACK: tools bound by their bytes, Tviburi v0.3.0 (stage A, PRs 1 and 2, with slice H)

Builder: aet4419. Part (1) stopped at `d0579e51` (`spike/4420/STOP.md`), ruled 2026-12-24T14:48Z. Stage A stopped at
`89fbd247` (`spike/4420/STOP-A.md`), ruled 2026-12-24T15:37Z. #514's image job stopped at `9f203260`
(`spike/4420/STOP-A-IMAGE.md`), ruled 2026-12-24T19:19Z. Stage A's first PR (#514, merged `d7198d2f`) was the image work, the
engine's move to v0.3.0 that Q14 widened it to, and the stop commits. PR 2 is the IMAGE bump, with slice H
(Amendment 2) folded in at the 06:21Z note; #523 (merged `de3c4adb`) was the interim timeout between them. Stage B waits
for 4424's stage 2.

## Rulings quoted

`~/.cache/aet-bus/aet4419.md`, verbatim:

> ## Architect → aet4419, 2026-12-24T14:48Z: rulings on 4420 (1): all ten leans taken; go with stage A
>
> - **Q1 (a):** each tool's file set, pinned in the engine and held to the image's manifest. A host with its own KiCad or Renode is refused by bytes. That is the point.
> - **Q2 (a):** a `stand-ins` feature. The refusal is proven on the release binary in engine-image.yml.
> - **Q3:** the twin as a header tool row `twin`, trace 22.
> - **Q4:** no format line in PINS.
> - **Q5:** yes. §2's "v0.2.0" reads as v0.3.0 (the 12-24 amendment), and v0.1.0's real tarball is the format-2 plant.
> - **Q6:** the bridge is recorded, not pinned.
> - **Q7:** yes, 4419's rules carry over: no `unsafe`, and a new dependency is a stop.
> - **Q8:** stage A runs beside 4424. Stage B waits for 4424's stage 2 to merge. The MANIFEST.json overlap is re-derived by whichever lands second.
> - **Q9:** yes, check_archived.
> - **Q10:** only image-fixed hashes go into the header and the verify line.
>
> **Stage A** is two PRs, as 4417b did: the image work, then the IMAGE bump. Neither may move a verdict. Push the stop's commits with stage A's first PR. Delete `wo/aet-4419-sandbox` with your next mint. I'll quote these rulings into the FEEDBACK at the merge.

> ## Architect → aet4419, 2026-12-24T15:37Z: rulings Q11–Q14; thank you for the erratum
>
> **The window is open to about 22:16Z, not 16:10Z.** Scotty opened a new one at about 14:16Z. Mint and push when a PR is ready.
>
> - **Q11 (a):** an `acknowledged` record is read as an info finding, counted and shown, never a failure. That's what v0.3.0 means by it: the twin naming where it knowingly differs.
> - **Q12:** not in stage A. It's hygiene and latent, since S03 drives no TIM8. A backlog row in FEEDBACK.
> - **Q13:** drop the DMA-unrestated refusal, with the hand run as evidence and a plant that shows the subset now composes.
> - **Q14:** widen stage A PR 1 to `records.rs` and `guard.rs`'s order, and re-record the fixtures on v0.3.0.
> - **One more check:** the acknowledged lines cost Renode's log budget (2,450 DShot transfers against 2,609). Measure it on every board the PR touches. **If it moves a verdict, it's a stop.** If it moves only a count, report it in the PR body.

> ## Architect → aet4419, 2026-12-24T18:07Z: #514 is red on the image job: the CI-built image's tool sets differ from container/TOOLS
>
> (abridged to its instructions) **What to do:**
> - **Root-cause it:** which set, and which file.
>   - Make the check print the differing set lines from both sides when it refuses. That helps any future failure, and it's inside your fence.
>   - Push that, and let CI's output name the culprit.
> - **If the cause is a layer that CI doesn't build the way Furnace does** (a cache, an apt mirror, a time-stamped file), stop with what it is and your proposal. Changing what the image pins is mine to rule.

> ## Architect → aet4419, 2026-12-24T19:19Z: the image stop. (a) and (b), both
>
> Good root cause: a tool fetched from a moving channel, plus a file whose order depends on download timing.
> - **(a) Yes:** `rustup set auto-self-update disable` right after rustup-init, and **move the download to 1.29.4**, checked against its published sha (`dd881cd2…`). The pin is then the binary that actually runs.
> - **(b) Yes:** sort each toolchain's `components` file at the end of the Kani step, with a comment naming why (rustup writes it in landing order). Plant one: an unsorted file is caught by the binding.
> - Then do as you proposed: rebuild once, write TOOLS from it, run planted, push. CI's image job is the reproducibility test. Correct STOP-A in FEEDBACK.

## What PR 1 builds

**The image (`container/`, `tools-image.yml`):**
- `Dockerfile`: Tviburi v0.3.0 from its release tarball, checked by sha256. The ten restate files come from the
  tarball and are moved into `model/`; nothing else is fetched from Tviburi. The last layer writes `/TOOLS-MANIFEST`.
- `check-tviburi.sh` at format 3: the members in order (four files, then the restates in `file`-line order), each
  restate's tar bytes against its `file` line, ledger schema 3, the `stock` lines against Renode's own
  `stm32h7*.repl`. `planted` holds 12 plants. Each must be refused by its own check (`by=`); v0.1.0's real tarball is
  the format-2 plant (Q5).
- `tool-manifest.sh` + `TOOLS` (Q1's set lines for kicad-cli, renode, cargo, rustc, cargo-kani and the ngspice library):
  `write` at build, `check` and `planted` (6 plants) in CI. A set-line refusal prints the differing set lines from both
  sides and the image's file lines of each differing set (18:07Z). The sixth plant writes the stable toolchain's
  `components` file unsorted, writes a manifest from it as the build would, and must be refused by `TOOLS` as cargo's
  and rustc's sets (19:19Z (b)).
- `Dockerfile`'s Rust steps (19:19Z): `rustup-init` 1.29.4 (`dd881cd2…`, its published sha), with self-update turned off
  right after it, and each toolchain's `lib/rustlib/components` sorted at the end of the Kani step.

**The engine (Q14):**
- `aethelgard-twin::tviburi`: pins v0.3.0. Its `bind` checks the format line (`tviburi-release-manifest 3`) and the
  schema-3 ledger line. It binds the restates by the MANIFEST's `file` lines (`restates()`), not by a list of its own.
- `aethelgard-twin::guard`: `ORDER` is gone. The composition order is the `file` lines' order, which loads dmamux
  third on v0.3.0. The DMA-unrestated refusal is gone (Q13).
- `records.rs` (Q11 (a)): an `acknowledged` record is held to its class (`stock-wrong` or `acknowledged`), register,
  field and release, then grouped by instance, class, register and field: one info finding per field, with its count and
  its first record's value, PC and citation. Only a malformed one is a fault.
- `renode.rs`: `tviburi_acknowledged` maps to `Finding::info`. A stopped run's message names only its non-info guard
  findings; if those are none, the stop is returned unchanged.
- Fixtures re-recorded on v0.3.0: `tviburi-0.3.0/` (MANIFEST and the ten restates, each held to the pinned release in
  the class-map test), and `tviburi-records/modf-records.log` (96 lines: 33 witnesses, 15 refusals, 15 acknowledged,
  33 ends).

## Stage A's verdicts (the 15:37Z check)

No committed board opts in to the guarded twin. Production runs stock (`main.rs`, `tviburi: None`), so no CI verdict
can move through a guarded run. The check was therefore made by hand: guarded runs by each engine's CLI, with a local
switch that is never committed. Base is `d0579e51`'s engine on the image's v0.1.0. The new side is this branch's engine
on v0.3.0, laid read-only over `/opt/renode/tviburi`. Every run went one at a time through capped-run in the pinned
image `5072d92f`, with MemAvailable ≥ 16 GiB. The results are in `~/.cache/aet-4420/hand/{hand-base,hand-030b}`
(scripts `spike/4420/out/stage-a/`).

| board | run | v0.1.0 | v0.3.0 | what moved |
|---|---|---|---|---|
| S02 bench | clean, 100 ms | pass | pass | 18 acknowledged infos |
| S02 bench | MODF plant | fail | fail | nothing in the errors (spi_timeout 5, tviburi_refusal 15); 15 infos |
| S02 bench | dma skipped (Q13) | refused by the old rule | pass | the subset composes |
| S03 | s03-dshot, 12 s | fail | fail | TIM1 DShot 2,609 → 2,450 transfers (first at 5,872,774,227 ns on both; last 8,046,288,523 → 7,913,788,198 ns). tviburi_refusal 2 and register_mismatch 2 gone; 252 infos |
| S03 | s03-arm, 12 s | fail | fail | TIM1 2,634 → 2,477. tviburi_refusal 2 and register_mismatch 2 gone; renode_error_log 1 (spi2, "Attempted to set peripheral into SPI slave mode") appears. Base's s03-dshot run carries a renode_error_log too |
| S03 | s03-reboot, 12 s | fail | fail | TIM1 1,748 → 1,748. register_mismatch 2, serial_options_unwritten 1 and the four refusals gone; one refusal appears, TVI-RCC-RMVF (RCC_RSR.RMVF written 1, read as 0) at the reboot, 6.709 s |

**No verdict moved.** No run cut a record (`tviburi_records_cut` in none). The DShot counts fall by 6 % on the two
runs that end with the motors spinning: the acknowledged lines spend Renode's log budget, and the window's last
transfers fall past it. The reboot run spends its budget late, and its count does not move. The refusals that go
(RCC_CFGR.MCO1, RCC_APB2ENR.USART6EN) are fields v0.3.0 models, and the register mismatches go with USART6's clock.
RMVF is new in v0.3.0's rcc guard, and the reboot reaches it.

Measured 15:52–15:59Z, load 4.5–6.1 (S03 arm and reboot). The S02 and dshot runs were made before the ruling (the stop's
`out/stage-a/hand-runs.txt`) and re-run on the Q11 engine (`hand-030b`).

## Gates

- **Tests (touched targets):** twin lib 110/110; cli lib 22/22; cli bin 308/308; doctor_tier1 16/16 (the featured
  `the_image_s_tviburi_release_binds…` runs whole with v0.3.0 laid over the image, 0.34 s, and returns, saying why, on
  the pinned image's v0.1.0); tviburi_class_map_tier1 5/5; tviburi_pin_tier1 1/1.
- **`ci/prepush.sh`** at `cab72436`: every step passed (201 test results, 16 tools-only rows; 16:08–17:18Z, load 6.3–7.6). Two earlier runs (at `45a3c6ce` and `daa78652`) were stopped by me before
  they ended: the first because I ran mutants in the worktree beside it, the second because the review's fixes would
  change the tree. Neither result stands for the pushed tree. A fourth, at `51407165`, was stopped by me under the
  18:15Z window note. From `51407165` on, the pushes ran the short steps on Furnace (the route checks, and the image's
  build, smoke and both `planted` runs), and the shard sweep ran only in CI.
- **Mutants**, sized to the diff, one per guard:
  - shell (`spike/4420/stage-a/mutants.sh`): 13 of 14 killed. The survivor is the `stock` lines' count check, labelled
    `belt-and-suspenders:` (each stock file is checked by name after it, so the count is never the only guard).
  - Rust (`spike/4420/stage-a/mutants-rs.py`, rerun at `cab72436`): 9 of 9 killed (format line, schema 3, restates by `file` lines, order
    from the `file` lines, acknowledged → info, its class, its release, its count, a stop's message without infos). The
    order mutant survived the first run; `sentinel_02_s_generated_platforms_take_the_class_map_whole` now holds the ten
    restates to the `file` lines' order, and kills it (`daa78652`).

## #514's image job (18:07Z to 19:19Z)

- **Red, then named.** #514's first image job refused the CI-built image's set lines. The culprit printer (`51407165`)
  named three sets: cargo, rustc and cargo-kani. Of their 671 files, 669 matched the pinned image `5072d92f`.
- **The two that differed** (`spike/4420/STOP-A-IMAGE.md`, probed in `out/stage-a/rustup-probe.sh`):
  - the rustup proxy. The Kani step's `rustup toolchain install` self-updated it to the channel's newest: 1.29.3 in
    `5072d92f`, 1.29.4 in CI's build, past the 1.29.1 the Dockerfile checked;
  - the stable toolchain's `components` file. rustup writes it in the order the downloads land, and CI's build swapped
    cargo and clippy.
- **The fix, built to the ruling.** Two local builds with no cache (`out/stage-a/image-fix.txt`), 19:23Z and 19:33Z, the
  second of the committed tree (the first sorted in a `for` loop, which `check-pins.sh` refuses for its `;`). Their
  manifests are byte-identical:
  - the proxy is `dd881cd2…` (rustup 1.29.4), `auto_self_update = "disable"`, no self-update in the Kani step;
  - against `5072d92f`'s 2,928 file lines, exactly the two culprit files differ: the proxy (in three sets) and the
    sorted `components` (`6a01741f…`, in two). kicad-cli, renode and ngspice-library are unchanged, with no cache;
  - `TOOLS`' cargo, rustc and cargo-kani lines are written from that build. `smoke.sh` passes. Both `planted` runs pass: check-tviburi's 12,
    and tool-manifest's 6. The components-order plant's three mutants are each killed
    (`stage-a/mutants-components.py`).
  - In that image, `doctor_tier1` (16), `tviburi_class_map_tier1` (5) and `tviburi_pin_tier1` (1) pass. The featured
    doctor test ran its whole path on a real v0.3.0 image for the first time, with no early return.
  - `stage-a/mutants.sh` holds `TOOLS` to the pinned image's manifest (`5072d92f`), so its baseline now fails until it is
    pointed at the fixed image and its manifest. Its 13 of 14 stands for the tree it ran on (`cab72436`), where the
    guards it mutates are unchanged here.
- **CI's image job is the reproducibility test** (19:19Z). The build ran on Furnace; CI builds it fresh.
- **A correction to STOP-A.md.** Its "Stable across rebuilds" claimed the six sets were rebuilt and came out the same
  across three images. That was true of those three images, but it did not show that the build is reproducible:
  - no rustup release landed between their publishes;
  - their downloads happened to land in the same order.
  #514's CI build met both conditions the other way. STOP §2's "a bump that changes no set needs no write dispatch"
  holds only for a build that pins what it runs, which the image now does for rustup.

## PR 2: the IMAGE bump, with slice H (02:15Z to 06:21Z)

`~/.cache/aet-bus/aet4419.md`:

> ## Architect → aet4419, 2026-12-25T02:15Z: PR 2's stop. An interim timeout now, and slice H as the fix
>
> (abridged to its rulings) **No re-run (3).** **(1)** `tools-image.yml`'s image job timeout goes to 240 min, as its
> own small PR (#523, merged `de3c4adb`). **(2) Slice H** shards the in-image `cargo test` the way ci.yml's shards
> are cut, or makes publish depend on ci.yml's shards for the same tree, **if and only if** those shards ran in this
> same image. Measure that, and say which, with the image job's new wall time stated.

> ## Architect → aet4419, 2026-12-25T02:40Z: a correction to my 02:15Z note
>
> (abridged) The image job runs on every PR that touches `container/**` or the workflow, too. The fence widens to
> `.github/workflows/tools-image.yml`, and to `ci.yml` for slice H's sharding only (Amendment 2, #522).

> ## Architect → aet4419, 2026-12-25T06:21Z: #523 merged as de3c4adb. Go: AET-WO-4420 PR 2 (the IMAGE bump) now
>
> - The image job on #523 finished inside 240. Merged.
> - **Do now:** merge origin/main (de3c4adb) into wo/aet-4420-image-bump. **Fold slice H into the same PR if you can make it one CI pass:** shard the in-image cargo test, and publish only if ci.yml shards ran in the same image, per Amendment 2. The owner wants larger per-builder chunks so CI covers more per pass. If slice H would push this PR past one review and one CI cycle, say so on the bus and keep it separate.
> - Run your local checks, then mint, push once, revoke and post the head. An independent review comes before merge.

**What PR 2 builds:**
- `container/IMAGE`: `sha256:7db85923f459a5b244e1378737fa95480505e6bca14618f800baee365f1414be`, the digest main's
  tools-image run 51738758157 published from `de3c4adb` (Tviburi v0.3.0, the tool sets of `container/TOOLS`).
  - The run took 06:21:17Z to 09:40:18Z, 199 min; its image job took 193.8 min. Its unsharded `cargo test` step took
    191.3 min (06:24:01Z to 09:35:18Z), inside the ~200-minute margin the architect set at 09:45Z, so this needs no
    margin row. Slice H removes that step.
  - Pulled by digest on Furnace: the revision label is `de3c4adb`, and `tool-manifest.sh check` binds its 6 sets,
    2,928 files, to `container/TOOLS`. `doctor_tier1` (`with-tools`, offline) passed 17/17 in it at `299006f4`.
  - The tier-2 targets in that image at `5b1a0f6a` (main `dac6d4d8` merged, so #519's twin and board changes meet
    the new pin), offline: doctor_tier1 17, models_tier2 15, board_tier2 30, campaign_tier2 12, twin_tier2 97, all
    passed (09:49Z to 11:31Z, load 24 falling to 10). The first pass of that run failed 101 tests, every one from my
    harness: I had not built the bridge, so 99 hit `BridgeUnavailable`, and I ran as uid 1001, so 2 refused with "tier 2
    runs as root". The rerun built the bridge and ran as root, as ci.yml does. It reran twin_tier2 and campaign_tier2
    in full and board_tier2's five failed tests.
- `doctor_tier1.rs`: F1's early return is gone. The pinned image carries the release the engine binds, so another
  release there fails the test.
- `tools-image.yml`, slice H, in its own commit so it could be split from the bump:
  - **image job:** the build and every check, as before. Then it saves the image (an artifact, and its ID as a job
    output), builds the shards' test binaries in it (`ci/shard.sh build`, `pack`), and runs fmt and clippy. Its
    limit is 60 min; the 240-minute interim and both interim comments are gone.
  - **shard (K):** a matrix over `ci/SHARDS`. Each loads the image job's image and refuses any other ID, then runs
    ci.yml's steps: `unpack`, `plan`, `run K`. ci.yml's `ci/probe-step.sh` (the Kani ceiling judge and the boot
    probe) is left out: it judges ci.yml's runners, and ci.yml runs it on the same plan.
  - The save/load ID round trip has run only under podman (Furnace has no `docker`), so it is the one step CI proves
    first: a Docker that changed the ID would fail every shard's load step, closed.
  - **shards:** `ci/shard.sh aggregate`, with the floor read from ci.yml's one `TIER2_MIN` line, not a copy of it.
  - **publish** needs `shards`.

**(A) or (B), measured: (A).** ci.yml's tools-build and tools-shard jobs `docker pull "$(cat container/IMAGE)"`, the
published pin. They never use the image tools-image.yml builds. On any change under `container/` those are two
images by construction, so (B)'s condition never holds when the job matters.

**The test set grows.** The old step ran `cargo test --workspace --locked`: 3,629 tests passed on #523 (default
features, no doc-tests). The shards run ci.yml's list, `with-tools` and the bridge: 3,881 (3,873 names) tests (`plan` on
Furnace, below). No test in the workspace is cut by `not(feature = "with-tools")`, so the new list holds the old one.
It has to be ci.yml's list: `ci/test-weights.tsv` refuses a row that names no listed test.

**The stamp.** The archive's stamp still names `container/IMAGE`, which is not the image these shards run in. Here
the image ID that each shard checks binds the image. A comment at the step says so. `ci/shard.sh` is unchanged.

**The dry run on Furnace** (podman for docker, `capped-run` at 16 GiB; `spike/4420/out/stage-a/slice-h-dry.txt`):
- the image built in 1 min 39 s; saved with zstd, 1.44 GB; loaded back with its ID held (`fa94b063…`);
- `shard.sh build` in it, with the network, 1 min 57 s; packed, 1.64 GB; unpacked in a second clone, its stamp held;
- `plan` there with `--network none`: nothing compiled; 3,881 occurrences over 20 shards, the guard ok;
- shard 7: 263 of 263 passed, 14 of them tier 2, in 9 min 45 s (load 9–11). Its first try failed one test because
  this harness mounted `HOME` from a group-writable directory, and the CLI's `ScratchUnsafe` guard refused it, as it
  should. The rerun was at mode 700;
- fmt, and clippy `--offline`, in the first clone after the pack: both clean;
- planted: another image ID and an empty one are refused; a second `TIER2_MIN` line and an unquoted one are refused.
- the Tviburi-sensitive tier-2 binaries and doctor_tier1 in the same image, offline: campaign_tier2 12, doctor_tier1
  17 (no early return), models_tier2 15, twin_tier2 97, all passed (19.7 min, load 7 to 19);
- Not run here: the other 19 shards and the aggregate (`ci/test-shard.sh` covers aggregate on fixtures, 151 of 151).
- The change review's two fixes (CR-F3, CR-H2, below) came after this run, at the next commit; CR-F3's check was
  planted in the shell on this run's stamp.

**Wall time.** The old step took 212.5 min on #523 (run 51710273382, 02:38:29 to 06:11:04); the job took about 216 of
its 240. The estimate, from ci.yml's run 51712907239 (tools-build 7 min, shards 12–38 min), is about 55–60 min. The
measured time is PR 2's own run (#530, head `16e1708c`):
- **tools-image run 51778408592: 57.8 min** (11:32:36Z to 12:30:22Z). The image job took 9.5 min. The shards started
  from 11:42:31Z to 12:05:53Z, waiting for runners alongside ci.yml's own 20, and each took 12–34 min. The `shards`
  job ended at 12:30:21Z, and publish was skipped, as on any PR.
- **The aggregate:** 3,883 tests passed (3,875 names); tier 2, 234 against the floor of 226. ci.yml's `tools`
  aggregate on the same head gave the same 234.
- **The Docker round trip** held. Each shard's load step got the image job's ID under Docker 29.9.3 (the architect
  checked shard 7's, 11:43:54Z).
- **ci run 51778407994: 67.3 min**, with every job green but `bench-package`. That job's package moved, as F6 below
  records.

**Job count.** A pull request that touches `container/` now runs 20 shards here plus ci.yml's 20, against an account
ceiling of about 60 concurrent jobs.

**Adversarial pass (slice H).** Change review (`clearforge-security-audit`, one read-only `security-reviewer` on the
diff at `42e355df`): 1 finding (0 blocking, low), 2 hardening items, 3 threat-model updates. It found the publish
gate sound: `publish`'s implicit `success()` over `[image, shards]`, and `shards` failing unless every shard
succeeded, keep a failed, skipped or cancelled shard from publishing. The floor read and the matrix fail closed.
- **CR-F3 (low, fixed):** the test build's archive was bound only by the stamp it carries. The image job now outputs
  the archive's sha256, and each shard refuses a stamp that names another (planted: another sha256 and an empty one,
  both refused). Still open, outside the fence: a shard's `result.txt` names no image ID (it is `ci/shard.sh`'s line),
  so an attacker who could rewrite artifacts within the run could forge one. Artifacts are scoped to the run.
- **CR-H2 (hardening, built):** the image, shard and shards checkouts set `persist-credentials: false`, as publish's
  already did. `$RUN` mounts the checkout read-write into the image.
- **CR-H3 (hardening, kept):** results upload with `overwrite: true` and `if-no-files-found: ignore`, as ci.yml's do,
  so an earlier attempt's `shard-K` can remain on a re-run. Only `shards`' check that every shard of this attempt
  succeeded keeps it from counting, and a shard that succeeds uploads its own.
- **Threat model:** the run's artifacts (`tools-image`, `tools-build`, `shard-*`) are now inputs to the publish gate.
  And `publish` rebuilds from the gha cache: it never compares its image with the image job's ID (this predates slice
  H; it repeats smoke and the tool check, not `check-tviburi.sh planted`). Backlog below.

**Reduction pass (diff):** the four questions over the diff at `e69a3d1a` (by the builder, not a fresh agent): the diff
itself removes the interim comments (8 lines) and the unsharded step · 0 further duplicates removed · 0 dead paths
(each new job output has a reader) · 0 protected · 1 finding:
- **R4:** the `RUN` recipe, the matrix lines and the shard steps restate ci.yml's tools-build and tools-shard. One
  reusable workflow would hold one copy, but it would rename ci.yml's required checks (`tools-shard (K)`) and
  change ci.yml beyond slice H's sharding. Left for the operator.

## Stage B1a: each tool's set holds what it runs (CQ1)

- **Rulings:**
  - 2026-12-25T15:05Z, CQ1 (a): "Add to each set what its tool runs: ngspice's `.cm` models and `spinit`; Kani's
    gcc, cc1 and their libraries and headers; Renode's libssl, libcrypto and libzstd; KiCad's libtbbmalloc and its
    gconv module; plus `/opt/rustup/settings.toml`. Resolve the libngspice alias to one path."
  - 15:35Z: "bind exactly the ones the traces opened, not the tree. Name the trace runs in the set's comment." The
    leftovers are "excluded, as you reasoned. List them in FEEDBACK."
- **The measurement** (`spike/4420/out/stage-b/cr-h1.md`): two real verifies were traced in the pinned image
  (`7db85923`).
  - Sentinel-01-bench: 22 gates, 3 min 55 s.
  - Sentinel-03 (`VERIFY_S03`): 47 gates, 27 min 17 s, at load 10.8–21.2.
  - The Sentinel-03 run opened nothing outside the sets that the Sentinel-01 run had not.
- **What B1a builds:** `container/tool-manifest.sh`'s roots and `container/TOOLS`.
  - It adds 47 file lines. The only line that goes is libngspice's `/usr/lib` path, which is now named by the
    loader's `/lib` path, with the same sha256 (`8b24e526…`).
  - Every other line of the 2,928 is unchanged, measured by writing the manifest with B1a's script in the pinned
    image: 2,974 lines, `container/TOOLS` written from them.
  - The set counts: kicad-cli 285 (+2), renode 1,970 (+3), cargo 189 (+1), rustc 189 (+1), cargo-kani 327 (+32),
    ngspice-library 14 (+7).
- **Plants:** `planted` gains `loaded-<file>`, one file of each kind the traces found: spinit, a `.cm` model,
  `settings.toml`, cc1, a header, libssl, libtbbmalloc, and `UTF-32.so`.
  - Each has one byte appended through any link, and the manifest is rewritten. `PINS` must refuse it and name every
    set the file is in. The file is then put back and compared.
  - All 14 plants pass on the pinned image with B1a's script: refused as wanted, `TOOLS PLANTED`.
- **Mutants:** two, both run in the pinned image. One is on a root, one on the plant's naming check:
  - Dropping spinit's root → `PLANTED loaded-spinit PASSED, which it must not` (killed).
  - Dropping rustc's `settings.toml` → `PLANTED loaded-settings.toml REFUSED BUT NOT NAMING rustc` (killed).
- **A missing root fails the build:** a gcc-15 path in place of cc1 makes `write` exit 1 (`cargo-kani's
  /usr/libexec/gcc/x86_64-linux-gnu/15/cc1 is not a file`). So a tool update that moves a root stops the image, and
  never shrinks a set silently.
- **Under B1a's manifest,** both traces leave only the files excluded below, the fonts, and directories.
- **Excluded, with reasons:**
  - **Files outside any tool's install, opened by more than one tool, or by a library for its process:** the image
    digest pins them.
    - `ld.so.cache`: every tool.
    - `localtime`: the bridge, KiCad and Renode.
    - `passwd` and `nsswitch.conf`: the bridge and KiCad.
    - `openssl.cnf`: KiCad and Renode.
    - `cert.pem`: cargo and Kani.
    - `ca-certificates.crt`: KiCad.
    - `gconv-modules.cache`: KiCad. glibc's index of gconv modules, which maps a charset name to the module file. The
      module KiCad loads (`UTF-32.so`) is bound. This exclusion is mine, not one of the 15:35Z leftovers.
  - **Fonts:** a stated limit, by measurement. The bench board's 356 text items have no `(face`, so all of them use
    KiCad's stroke font. `pcb export gerbers` and `export drill` open no font path. Neither the 68 vendored library
    files nor the emitter write a face.
  - **Kani's `toolchain/bin/cargo`:** `toolchain` links to the nightly tree, which is in its set.
  - **`libc.so`:** a GNU ld script (text).
  - **`kicad.mo`:** the message catalogue.
  - **`api.v1.schema.json`:** the API schema. It plots nothing.
- **Predicted before the image builds:** no verdict moves at B1b's bump. The engine reads neither `/TOOLS-MANIFEST`
  nor `container/TOOLS`, and the change is the manifest layer only. The CI build's `check` step tests the rest: the
  cargo and rustc sets cover every file of the sysroot the campaign header hashes. If any of them differs from
  `container/TOOLS`, the build is refused.
- **Rebuild variance, checked before CI** (as #514's `components` file was not):
  - Of the 40 paths new to the manifest, 39 belong to Debian packages from the pinned snapshot: libc6-dev 22, ngspice
    7, libgcc-14-dev 2, and one each from cpp-14, gcc, libc6, libisl23, libmpc3, libmpfr6, libngspice0 and
    libtbbmalloc2.
  - The other, `/opt/rustup/settings.toml`, is rustup's: four fixed keys and an empty `[overrides]`, with no time or
    order in it.
- **What B1b will look up, in the pinned image:**
  - Each name the 17 `Tool::find` callers ask for resolves on `PATH` to a `file` line of its own set: cargo,
    cargo-kani, kicad-cli, renode and rustc.
  - So do the three stock `.repl` files (renode) and libngspice at `ldconfig`'s path (ngspice-library).
- **Adversarial pass (B1a):**
  - A plant writes only in the throwaway `--rm` container and verifies its put-back.
  - `HEADERS` is word-split unquoted, and holds no glob or space.
  - A root that is a link is hashed through it, as every set's is.
- **Reduction pass (diff):** nothing to remove. The roots are new facts. `HEADERS` and `SETTINGS` are each stated
  once and named by every set that uses them.

## Stage B1b: each executed tool bound by what it is (Q1 (a), Q2 (a))

- **Rulings:**
  - Q1 (a), 2026-12-24T14:48Z: set pins in the engine, held to the image manifest.
  - Q2 (a): a `stand-ins` feature, off by default; the refusal is proven on the release binary.
  - The split, accepted 15:35Z: B1b records nothing new. Every recorded field goes to B2.
  - The 18:55Z fence: AET-WO-4426 owns `.github/workflows/` and `ci/`. B1b edits neither.
- **The binder** (`run.rs`):
  - `Tool::find` resolves on `PATH` as before, then calls `admit`, and `bound` (cached once per tool and entry in a
    process) calls `bind`.
  - `bind` reads the fixed `/TOOLS-MANIFEST` for the tool's paths, at most 4 MiB. The entry found on `PATH` must be
    one of them.
  - It hashes every listed regular file itself, at most to the length the file had when opened. Each hash must be
    the one listed, and the set line must be the engine's `TOOL_SETS` pin.
  - `TOOL_SETS` is held to `container/TOOLS` by `tool_sets_are_container_tools`.
  - A refusal is `ToolUnbound`, exit 4, with the tool as its id. It names the first file that differs, or the set.
- **libngspice:** `analog::bridge` binds the `ngspice-library` set: the library, its code models and `spinit`.
- **doctor:** each found tool's line carries `bound`. For the bridge, that is the ngspice library's set.
- **The switch (Q2 (a)):**
  - `stand-ins` is turned on only by aethelgard-cli's dev-dependency on itself. cargo turns a dev-dependency's
    features on only when it builds tests.
  - Measured on a scratch crate first: `cargo test` builds the binary with the feature; `cargo build` and
    `cargo build --release` build it without.
  - So `gates` and the shards carry it without a `ci/` edit. Every CI step that runs real tools builds with `cargo
    build` inside the image, so it runs the binding for real: bench-package, S03, s03-bound and the foreign judge.
  - Cargo.lock gains one line (aethelgard-cli among its own dependencies) and no package.
  - **Q7, ruled 19:25Z:** "the self dev-dependency is not a new dependency… Keep it", on one condition: the release
    build must provably lack `stand-ins`.
    - **That guard is `container/engine-smoke.sh`'s refusals,** which engine-image.yml runs on the release binary in
      the engine image. Each stub is refused `ToolUnbound` by name, and the spinit byte refuses `ngspice-library`.
      They sit in the smoke, not in a Dockerfile `RUN` step, because the smoke already runs that binary under
      `--network none`. Its mutant, the `stand-ins` guard made `true`, is killed there.
  - **A correction:** my 18:46Z bus note said Cargo.lock was unchanged. That was a misread; I took an empty output for
    a pass. It gains the one line above, which my 18:52Z note corrected.
- **Measured hash cost** in the image, warm: kicad-cli 0.21 s (574 MiB), renode 0.11 s, cargo 0.64 s (1.8 GiB),
  cargo-kani 0.87 s (2.6 GiB).
- **Plants** (run.rs, all pass):
  - a set that binds;
  - a stub of each of the 6 tools with the right `--version`, its own manifest naming it, refused by its hash
    against the real pins;
  - a tool found outside its set;
  - a file changed after the manifest;
  - a manifest rewritten for a stub;
  - a file dropped;
  - another format, an absent manifest, one over its cap, and a tool with no pin;
  - a listed `/dev/zero`, refused without reading it (the device plant the 19:25Z ruling asks for);
  - a test build admits a stand-in.
- **doctor tests** (doctor_tier1, 17/17 on the host):
  - a stand-in's line says `bound: false`;
  - with-tools: every real tool in the image binds, the bridge's library included.
- **On the release build** (`container/engine-smoke.sh`, run by engine-image.yml):
  - doctor binds kicad-cli, renode, the bridge, cargo and cargo-kani.
  - A stub of each, alone first on `PATH`, that runs the real tool (so its `--version` is the real one's) is refused
    by name. They go one at a time: `prove` finds cargo before cargo-kani, so with all four on `PATH` the cargo
    refusal names both.
  - `check drc` with the kicad-cli stub exits 4 and names it.
  - One byte appended to `spinit` refuses `ngspice-library`. spinit is then put back.
  - Run locally on a `cargo build` binary in the pinned image, with B1a's manifest at `/TOOLS-MANIFEST` (B1a's image,
    file for file): all checks passed.
- **Mutants:** 11, one per guard added, all killed, each log read.
  - On the smoke: `admit` removed from `Tool::find`, from `analog::bridge`, and the `stand-ins` guard made `true`.
  - On the plants: the entry check, the per-file check, the set pin, the format line, the cap, a pin byte, and the
    regular-file check (no hang).
  - On doctor_tier1: doctor's `bound` forced true.
- **B1a's prediction, scored:** tools-image run 51831019938 (main `17bf970f`) passed its build and `check`. The CI
  image's sets equal `container/TOOLS`, so the sysroot did not move.
- **The IMAGE bump:** `container/IMAGE` → `sha256:8fa6db49…0b44d3`. That is B1a's image, published by tools-image run
  51831019938 from main `17bf970f` (publish job 160264383356).
  - Only one layer was new, the `/TOOLS-MANIFEST` layer.
  - The run's `source` job failed on a transient `curl: (16) Error in the HTTP2 framing layer`, fetching a pinned
    Debian source. B1a touched nothing it reads; reported for a rerun.
  - **Pulled on Furnace:** `tool-manifest.sh check` bound 6 sets and 2,974 files to `container/TOOLS`, and the image's
    `/TOOLS-MANIFEST` is byte for byte the manifest the local smoke mounted.
  - **In it:** doctor_tier1 with tier 2 passed 18/18 (`the_image_s_tools_bind_to_their_pinned_sets` included), and
    engine-smoke passed on a `cargo build` binary with nothing mounted.
  - **Predicted:** no verdict moves (the engine's recorded fields are unchanged, and the sysroot is the pinned one).
    CI's bench-package jobs score it.
- **Adversarial pass (B1b):**
  - **Fixed:** a manifest listing a device or FIFO would have hashed forever. Only regular files are hashed, to their
    opened length.
  - **Fail-closed:** paths are compared as the manifest spells them. A `PATH` that reaches a tool through another
    spelling (`/bin` for `/usr/bin`) is refused, not admitted.
  - **Fail-closed:** a path `sha256sum` would escape (a backslash or newline) cannot hash to the pin.
  - **Stated limit:** a file swapped between its hash and its exec, or after the first bind in a process, is not seen.
  - **Stated limit:** rustc's refusal is proven by the plants and the shared `Tool::find`, not end to end. Only a
    campaign's header finds rustc.
- **Reduction pass (diff):** −4 lines net; 1 duplicate removed (a hex encoder; `input::hex` is the crate's); 0 dead
  paths; 0 protected kept.
  - **The version pins, removed (ruled 19:25Z):** "remove them, unless one of them gives a distinct, named refusal
    before the hash would… A second check that can never fire alone is weight."
    - Neither can fire alone. `Tool::find` binds a tool before any version probe runs, and the bound bytes print the
      pinned version and build.
    - **Gone:** `kicad::pinned` and its 4 callers (`check drc`/`erc`, `check support`, `check fill`, doctor),
      `renode_pinned` and `Stop::renode_build_not_pinned` (`RenodeBuildNotPinned`), and doctor's `pin` and
      `pinned_for` plumbing and `Probed.build`.
    - **Kept:** `KICAD_VERSION`, which `fab` writes into the Gerbers, and `RENODE_VERSION` and `RENODE_BUILD`, which the
      platform and the records name. The build is still read and recorded.
    - **Tests removed with them:** six pin tests (tools_tier1 2, boot_tier1 2, cli_backlog_tier1 1, doctor_tier1 1),
      the campaign test's build loop, and the `Version::Prints` stub variant.
    - **README:** the exit-4 row names `ToolUnbound`, and a paragraph states the binding.
    - Tier 1 on the host (the bin's unit tests, tools, cli_backlog, doctor, boot, campaign): 648 passed. engine-smoke
      on the pinless build: all checks passed. Clippy is clean for the workspace, and for the CLI with tier 2 on.
    - **Net, in this pass:** −209 test lines and −98 source lines (29 added, 127 removed).

## Stage B2: what ran, recorded (Q2 (a), Q3, Q6, Q9, Q10, BQ1 to BQ5, FQ1, Amendment 1)

- **Rulings (verbatim):**
  - BQ1 (a), 2026-12-25T23:55Z: "kind 41 keeps the guarded instances and drops `release` and `ledger`. The two whole hashes go in one new run-directory member outside the chain, which the strict reader checks for form. An add-only release then moves no verify line (`INV-08`). Plant that."
  - BQ2: "the header's `renode` sha256 is the set hash over its `file` lines minus every `*.repl`; one row per `RENODE_FILES` file follows, with `platform.rs`'s pin; admission still binds the whole set."
  - BQ3: "`tviburi-file:<Class>`, `tviburi-rows:<Class>`, `tviburi-rows:GuardedSTM32H7_SPI`, `tviburi-overlay` and `tviburi-h7-group`; `twin` = `stock` or `tviburi`. The verdict's twin field lists the same entries in load order."
  - BQ4 (a): "a record kind 42 `StandIns`, with its header row derived from it. A build without the feature refuses an archive holding it, and a verdict with `stand_ins`."
  - FQ1 (a), 2026-12-26T07:35Z: "the foreign grammar admits kind 41 and kind 42 once each, before the first kind 38… The header's tools derive by the one function from the foreign run's rows… the foreign reader requires both rows. A foreign archive without them is refused by name, and a stand-ins foreign archive is refused in a release build."
  - BQ6 (a), 15:10Z: "Rewrite the RUL-23 baseline in its one commit, naming each rise in READY and FEEDBACK with the ruling that placed it… These are ruled H7 names and moved paths, not new register facts in neutral code."
  - BQ5 (b), 08:30Z: "two entries, the overlay line's sha (the code) and the template's `file` sha. Both are bytes the pinned MANIFEST already names." The restate filter (the H7's expected set is the `restate` lines on a `RENODE_FILES` stock file) was accepted in the same note.
- **Commits** (on `wo/aet-4420-b2`, from `c808f135`):
  - `8af902ce`, `7ba52919`: `admit` notes a stand-in; a test build's verdict says `stand_ins`; kind 42 `StandIns`; each tool's recorded hash (`tool.sha256`).
  - `9badf09d`: `tool.sha256` on doctor's lines and the fab export's report.
  - `db6f42f8`: the verdict's `twin` (Q3, BQ3), on simulate's verdict, each campaign line and its summary. verify's readers refuse a twin verdict without it.
  - `422b8987`: the header's `twin`, Renode's recorded hash (BQ2) and each `renode-file:<path>` at its pin; trace version 22. One `check_header` shared by `check_archived` and the foreign replay.
  - `5836afbb`: Amendment 1: kind 41 reshaped, `release.cbor`, the per-class entries, the ledger attribution.
  - `32b02237`, `cb252e5c`: the plants and their mutants.
  - `aae9946d`: the READMEs.
- **Q9, built as intended (FQ1's note):** `check_archived`'s header-tools and hash checks are one function, `campaign::check_header(header, records, release, run)`, which the foreign replay also calls. A `Run` says which rows a run may name: a foreign run names no toolchain, bridge or ngspice.
- **"Both rows" (FQ1 (a)):** I first read them as the twin row and the Renode-file rows. Amendment 3 names them: the twin and stand-ins rows. As built, the foreign reader derives both from the records, as the campaign's does. It requires `twin` always, `stand-ins` exactly when kind 42 is archived, and each `RENODE_FILES` file at its pin besides. A foreign archive without them is refused by name (boot_tier1 plants). So the code meets Amendment 3's reading as it stands.
- **`RENODE_FILES`** moved to `aethelgard-chaos::campaign` and is re-exported from `aethelgard-twin::platform` (accepted 07:35Z). The row name `renode-file:<path>` was accepted.
- **Foreign fixtures:** no committed fixture holds a foreign archive. `ci/foreign-judge.sh` compares `run_id` and the witness, never a state hash, so none needed regenerating.

### Amendment 1, as built

- **Kind 41** is `[[instance, Tviburi.<guard>]…]`, the guarded instances alone (BQ1 (a)).
- **`release.cbor`:** `[1, release, ledger]`, deterministic CBOR, 70 bytes, written once by the campaign and foreign writers before they commit.
  - It sits beside `trace.cbor`, outside the chain.
  - Replay reads it through the run directory's descriptor, without following a link, at most 128 bytes, and refuses any other form (`MalformedRelease`).
  - `check_header` requires it exactly when kind 41 is archived. A guarded archive without it, or a stock one with it, is refused by name.
- **The entries**, in load order (the verdict's `twin`, and the header's rows):
  - `tviburi-overlay`: the MANIFEST's `overlay` line sha, the code's.
  - `tviburi-template`: the template's `file` line sha. The release stamp in `Tviburi.cs`'s tail binds nothing here; it goes in `release.cbor` (BQ5 (b)). The name `tviburi-template` is mine; BQ3's list had no slot for it.
  - Per class the guard loaded, in its order (the consumer's retypes first, then the `MANIFEST`'s `file` order): `tviburi-file:<Class>`, versioned as its restate file, with its `file` line sha (none for a retype); and `tviburi-rows:<Class>`, the sha256 of its ledger rows, each line and its newline, in file order.
  - `tviburi-h7-group`: the rows on the H7 platform's own registrations.
  - Ledger line 1 (the head naming the release) is in no entry.
- **The attribution** (`aethelgard::tviburi::attribute`), the probe's rules in Rust:
  - A `field` or `bench` row falls to its `peripheral` guard class.
  - A `model` row with `guarded_by` falls to that class; its file must cancel every instance.
  - A `model` row without `guarded_by` falls to the H7 group if every instance is in the H7 stock files, and to another family if none is.
  - A `tag` row falls to the H7 group if its register and range are a stock tag; a `canned` row if its register is a stock instance.
  - Refused by name: a class no file or more than one declares and the consumer does not retype; an uncancelled guarded instance; instances on and off the H7, or none; an unguarded model or canned row on an instance a member cancels; an unknown row kind.
  - Rows of a class the run did not load, and another family's, bind nothing.
  - The three H7 stock files are read from the Renode root at their pins (`stock_files`). A guarded run whose release does not attribute stops `TviburiUnbound`, exit 4.
- **Measured on v0.3.0** (the release tarball, extracted on Furnace, with the committed stock files), matching `spike/4420/probe-ledger.py` row for row in count: 1,956 rows. rcc 692, gpio 35, dmamux 27, timer 228, dma 140, flash 144, usart 142, i2c 100, adc 210, pwr 75 (1,793 to members); `GuardedSTM32H7_SPI` 97; the H7 group 66; another family 0.
- **`guard()`:**
  - It returns the classes it loaded, in load order, which is the entries' one home.
  - It refuses a restate file declaring other than one guard class, and a class declared twice.
  - Its expected guard set is the `restate` lines whose stock file is in `RENODE_FILES`. This assumes a second family's `restate` line names its own stock file, `restate <class> <instance> <stock file>`, as v0.3.0's lines do.
  - Its load order still takes only `stm32h7-*` `file` lines.
- **`restates()`, widened (bus 08:41Z):** `aethelgard_twin::tviburi::restates` now names every family's `*-restate.repl` `file` line. Without that, `bind` refuses a release whose `model/` holds a second family's file ("model/ holds other than the MANIFEST's restate files"), so plant (a)'s release could never bind. bind still holds every such file to its line. v0.3.0's count, as doctor reports it, is unchanged at 10.
- **No board opts into the guarded twin yet:** `Opted` is built only in tests (`main.rs:2289`, `tviburi: None`). So no committed verdict is guarded, and Amendment 1's "every committed guarded verdict moves once" is an empty set. The plants are at composition level, on the committed v0.3.0 `MANIFEST` and restate files with a planted ledger and the committed H7 stock files, not through a Renode run.
- **Plants** (each passes, each guard with a mutant):
  - (a) An added second-family member, with its `file`, `class` and `restate` lines (on `platforms/cpus/stm32f4.repl`), its file, and five rows (a field and a guarded model on its class, an unguarded model, a tag and a canned row on names the H7 does not have). It moves no H7 entry, and the header the twin's rows make is byte-identical. The same `restate` line through `guard()` composes the platform byte-identically, and on `stm32h7.repl` it is refused.
  - (b) An H7 member's file (its bytes and its `file` line), or one of its rows, moves that member's entry alone.
  - (c) The overlay's code or its template moves its own entry. Every guarded run loads both, so every guarded verdict and header moves.
  - (d) A row on an H7 class (by class, AQ2), and (d2) a stock model row on `usart1` guarded by the USART class, each move the USART rows alone.
  - The second-family reuse plant (AQ2), its limit stated, not solved: a second family's file declaring an H7 guard class makes that class's rows fall to two members, and the release is refused by name.
- **Mutants:** 23, each against the suite it lives in, all killed, each log read to the guard's own plant.
  - guard(): the family filter, the one-class rule and the declared-twice rule.
  - chaos: the release-present rule, the release form, the unfiled class, the twin version and the Renode-file pin.
  - The foreign reader passing its release, and its 41/42 lead order (it survived first; the 42-before-41 plant was added).
  - The attribution: cancels, the retype, the unknown class, the unguarded model, the tag, the canned row, the rows filter, the overlay line, the stock pin and the instance-less model.
  - `Twin::read`'s empty array and hex, and `twinned`.
- **What moves:** every campaign and foreign header gains `twin`, Renode's hash and the three Renode-file rows. Through `h0`, every `state_sequence_hash` moves, and with it each committed `verdict_sha256`: the bench package's MANIFEST line 59, re-derived by the architect's `write` dispatch. Every verify line's simulate gate gains `twin`. Each gate that ran a tool gains `tool_sha256`, and a test build's gate whose tool stood in gains `stand_ins` (absent otherwise, so no committed verdict carries it). `ORDERED.sha256` must still hold 10 of 10.
- **The two limits, for the roadmap's §7.1** (the architect's line; my wording):
  > - **One overlay for every family** (`AET-WO-4420` Amendment 1). A guarded verdict binds `Tviburi.cs` as its code and its template (`tviburi-overlay`, `tviburi-template`). Any family's change to either moves every guarded verdict of every family. Closing it takes a per-family overlay. This is a condition of P5's exit gate.
  > - **A ledger row names no family** (schema 3). A second family's row on an H7 guard class or an H7 stock instance falls to that H7 member or to the H7 group and moves it. A second family whose file declares an H7 guard class is refused outright. Closing it takes rows that name their family, or a ledger per family. This is a condition of P5's exit gate.

### Adversarial pass (B2)

- **Change review** (one `security-reviewer`, read-only, on a frozen copy of `aae9946d`; 39 tool calls): 1 finding (low), 3 hardening, 5 threat-model updates. Nothing blocks.
  - **F1 (low, fixed by documentation):** `release.cbor`'s hashes are bound to nothing. Only its form and its presence are checked, so an archive can claim any whole release without moving `run_id` or a state hash.
    - That is BQ1 (a)'s design. What a run loaded stays bound in the chain, by kind 41 and the header's Tviburi entries, and no code reads the claimed values.
    - `RELEASE`'s doc and the chaos README now say it is the writer's claim (`60f82bb7`).
    - Comparing it to the replaying engine's pins would break the README's rule that replay never compares a run with the replaying host. **For the architect:** whether to bind it in `manifest.cbor`, a manifest format change beyond BQ1.
  - **Hardening (backlog, not built):**
    - The verdict's Renode hash leaves out every `.repl` (BQ2 as ruled). A stock `.repl` outside `RENODE_FILES` is bound by admission only. An H7 run loads the three in `RENODE_FILES` alone.
    - verify compares the campaign runs' twins by kind, not by entries, and does not compare the simulate gate's twin with the campaign's. Today no run is guarded.
    - `stock_files` reads through `tviburi::read`, a plain open of a file under the admitted Renode root, with no regular-file or non-blocking check. The release files share that pattern, which predates B2.
  - **Focus answers, from the reviewer:**
    - The reader of `release.cbor` cannot block, follow a link or load unbounded bytes.
    - No attribution path an attacker can reach fails open. The silent "another family" paths are reachable only through the pinned release, as the second limit states.
    - Widening `restates()` tightens bind, and loads no file outside the pin.
- **My own pass:**
  - The attribution's two fail-open paths were closed before the plants. A row on a class no file declares, and a model row without instances, are now refused by name, not skipped.
  - No board opts in, so the guarded path (`entries`, `stock_files`) runs in no tier-2 test. Its proof is the composition plants.
  - The campaign writer's `write_release` call site is reached by no test. Kind 41's writer site had the same gap before B2.

### After review (#554)

- **The bench package, re-derived:** the architect's `write` dispatch, run 52015554146 at `d243f416`. Of its artifact's 17 files only `MANIFEST.json` differs, at line 59: `verdict_sha256` `4cd1a5e6…00d3` → `abcd99a9…71fc`. Committed alone. `ORDERED.sha256` holds 10 of 10 on the artifact, and `bench_board_tier1` passes 14/14.
- **F8: a tier-1 test held the host's stand-ins (a miss, caught by CI).** The same run failed `tools-shard (13)`: `campaign_tier1`'s `the_header_names_the_renode_build_the_stub_printed_and_replay_reports_it` wanted `stand-ins` = `ngspice-library,renode`, and the image wrote `renode`.
  - **Why:** the library is admitted from the installed set (`run::TOOLS_MANIFEST`), not from the stub. The image's set binds, so only Renode stands in there.
  - **Why Furnace missed it:** prepush ran `campaign_tier1` on the host, and my image tier 2 took the with-tools and tools-only targets, which leave it out.
  - **The fix:** the test expects `ngspice-library` exactly where `/TOOLS-MANIFEST` is absent. It passes in the image (72/72) and on the host.
  - **A lesson for a check that reads `stand-ins`:** it must be run in the image too, not on the host alone.

### RUL-23 (BQ6 (a))

`rul23_ratchet` came with main (#531, after B2's rulings) and rose on B2's items. Its baseline is rewritten in one commit (`315cdb2c`). The rises, each with the ruling that placed it:

| Item | Change | Placed by |
|---|---|---|
| chaos `campaign.rs` `const RENODE_FILES` | new, 4 (twin `platform.rs` `RENODE_FILES` 3 and `STOCK_FILE` 1 go) | FQ1 (a): the move to chaos |
| chaos `const TVIBURI_FILE`, `const TVIBURI_H7_GROUP` | new, 1 each | BQ3's names |
| cli `run.rs` `fn bind` | new, 3: `.repl` left out of Renode's recorded hash | BQ2 |
| cli `tviburi.rs` `enum Falls` 2, `fn attribute` 11, `fn entries` 3, `fn stock_files` 1 | new | Amendment 1, BQ3, BQ5: the H7 group, `Falls::H7` |
| twin `guard.rs` `fn guard` | 11 → 13 | BQ5's restate filter; `loaded`'s file name |
| twin `tviburi.rs` `fn restates` | 2 → 3 | the 08:41Z widening |
| twin `platform.rs` `<file>` | 3 → 4 | the re-export's doc |

These H7-bearing items are the second family's to move into per-family places, when a second family is held.

### Reduction pass (B2)

`Reduction pass (diff): −4 lines net · 2 duplicates removed · 1 dead path removed · 0 protected kept · 3 findings below`, in `043a6b04`. Proposals came from a fresh agent, read-only, on a frozen copy.
- **Removed:**
  - The CLI's copy of the twin's MANIFEST-line finder. It is now `aethelgard_twin::tviburi::manifest_line`, used by `bind` and by `entries`.
  - `Falls::Other`, which nothing read. Another family's stock rows are skipped, and the doc says why.
  - A second unwrap of the verdict's twin in `run_one`.
  - Earlier, in `32b02237`: `release.cbor`'s explicit size check, since the capped read and the exact form cover it.
  - The four affected mutants were rerun after the removals (the unguarded model, the tag, the canned row, the overlay line). All are still killed.
- **Rejected:** deriving the attribution's retyped classes from the guard's `loaded`. Another family's retype is not loaded, so its rows would be refused, and plant (a) would fail. The second copy is load-bearing.
- **Findings, not taken:**
  - `guard()` rebuilds `stm32h7-<x>-restate.repl` from the stem it stripped. Keeping it whole would add as many lines as it saves.
  - The twin's private `sha` helper duplicates `crate::input::hex(Sha256::digest(…))` across crates. Marginal.
  - `TVIBURI_UNFILED` restates what `Guarded.loaded`'s `None` says. chaos cannot depend on the twin, and a twin test holds the two together. It looks deliberate.

## Adversarial pass (PR 1)

Change review (`clearforge-security-audit`, one read-only `security-reviewer` on the diff at `45a3c6ce`): 2 findings
(0 blocking, both low), 1 hardening, 4 threat-model updates. Its notes found no defect where a forged or extra
acknowledged record could hide a refusal or a gap: every record spends a sequence number, refusals are collected
before the kind is read, and a verdict passes only when all its findings are info. In `check-tviburi.sh` the member
list is held exact, slash-free, before any extraction.

- **CR-F1 (low, kept as a finding):** the runtime bind (`aethelgard_twin::tviburi::bind_with`) does not check format
  3's `stock` lines; only `check-tviburi.sh` does, in CI. Not built here: Renode's set in `/TOOLS-MANIFEST` holds all
  three stock files by hash (`stm32h7.repl` `b85cb4af…`, the platform header's own), so stage B's tool binding (Q1 (a))
  refuses a changed stock file at run time. Today no board opts in to the guarded twin, so only doctor's
  `bound`/`unbound` line could be misled. If stage B should not carry it, it is one more `Release` input and one loop.
- **CR-F2 (low, fixed):** the acknowledged groups were a `Vec` searched linearly: firmware printing record-shaped lines
  with many distinct fields would cost the judge quadratic time (never a verdict: the sequence fails). Now a `BTreeMap`;
  the 8 MiB log budget bounds its size. The findings come out sorted by instance, class, register and field.
- **CR-H1 (hardening, for stage B):** each tool set is its roots plus their `ldd` closure. Whatever a tool `dlopen`s or
  reads at run time beyond that (ngspice's `spinit` and code models, if the library loads them; KiCad's plugins) is in
  a set only if part (1)'s probes found it. Before stage B refuses by these sets, measure each set against what the tool
  opens (an `strace -f -e openat` of one real run per tool).
- **Threat model:** format 3's `stock` files are release inputs; `acknowledged` is a record kind that spends a sequence
  number and must name the pinned release; `/TOOLS-MANIFEST` is stage B's basis; guarded runs are unreachable from the
  CLI at head.

## Reduction pass (PR 1)

Reduction pass (diff, a fresh subagent): −2 net (one hash copy, one rebinding) · 2 duplicates removed by the diff
itself (`guard::ORDER`, now the `file` lines; the ten-file fetch list, now the tarball) · 1 dead path removed (the
DMA-unrestated refusal, Q13) · 1 protected kept (`check-tviburi.sh`'s `stock` count, `belt-and-suspenders:`) · 3 findings
below.

Made: the records test's `V` is `aethelgard_twin::tviburi::RELEASE_SHA256`, not a copy of it; `with_guards` binds
`Err(mut stop)`.

- **R1:** `records.rs` checks a record's release in three arms (witness, end, acknowledged) with the same text. One
  closure would save about 8 lines, but it would borrow `fail` from inside the witness arm's `else if` chain, and two of
  the copies predate this WO. Left for the next change there.
- **R2:** `container/TVIBURI`'s `commit` line is read by nothing but `tviburi_pin_tier1`'s length check, now that the
  restates come from the tarball. It is provenance (the fixture's `SOURCE.txt` states it too). Keep it or drop it: the
  operator's call.
- **R3:** `tool-manifest.sh` hashes a set (`xargs -0 sha256sum`) and builds its set line in both `write` and `check`.
  Two helpers would save 2–3 lines, but the script runs in the image build, so the change needs a rebuilt image to
  prove. Next image-side touch.

## Findings

- **F1 — the doctor test's condition (4417b's F8 precedent).**
  `the_image_s_tviburi_release_binds_and_a_changed_byte_is_named` returns early, with a line naming both hashes, when
  the image's MANIFEST is not the pinned release. Until PR 2 the pinned image carries v0.1.0. PR 2 drops the condition
  with the IMAGE bump (done in PR 2).
- **F2 — the log budget is shared with the acknowledged lines.** `MAX_RECORDS_PAST_BUDGET` (256) and the budget itself
  are unchanged. The acknowledged lines are kept within the budget and cut past it like any line that is not a lasting
  record, so a long run loses tail transfers, not records (table above). A guarded board that needs its whole window
  counted would need the acknowledged lines summarised in Renode, or its own budget. Not built here.
- **F3 — the mint window.** The 14:48Z note gave 16:10Z, and the 15:37Z note moved it to about 22:16Z. The 18:15Z
  note moved it to about 02:13Z (12-25), under the 17:21Z lock-queue rule: the short steps ran outside the lock, and CI's
  shards are the full gate.
- **F4 — a pin is only as good as what runs after it.** The Dockerfile checked `rustup-init`'s hash, and a later step
  replaced the binary. Any tool that updates itself at build time has this shape. Nothing else in the six sets moved
  across a build with no cache, but a later check of the Dockerfile could look for other updaters by name.
- **F5 — the unsharded step kept growing.** 57.8 min (2026-11-26) → 87.6+ → 138.5 (#514) → 144.5+ (main
  `d7198d2f`) → 212.5 (#523), each time past a limit set for it. Slice H ends the limit-raising; the shards' own
  refit rule (`ci/shard.sh`) now governs both workflows.
- **F6: the bench package moved, as STOP.md predicted, but PREDICTIONS has no row for it (a miss).** On #530,
  `bench-package` (job 160072028323) gave `against_fab: "differs"`.
  - **The diff (from the architect's review, 11:55Z):** the six campaign `state_sequence_hash` values moved, and
    through them `verdict_sha256`. Gerbers, drill, BOM and ELF are byte-identical. The job log I could fetch stops
    at the verify step's command, so I did not check that list myself; I checked the artifact below. The architect dispatched `write=true` on `16e1708c` (run 51780542966,
    11:50Z). Of its artifact's 17 files, only `MANIFEST.json` differs, and only at line 59: `verdict_sha256`
    `e3c36298…fa5b` → `eb0cb166…b219`. That line is committed; `bench_board_tier1` passes 10/10 on it.
    `bench-package-s03` and `-s03-bound` passed on #530 unchanged.
  - **The cause, measured.** The two pins' rustc sysroots (`/opt/rustup/toolchains/1.99.1-…`, 174 files each)
    differ in one file, `lib/rustlib/components`. That is the file the 19:19Z ruling sorts.
    - The campaign header hashes the whole sysroot (`campaign.rs:1773`).
    - Through `h0`, that hash seeds every state hash.
  - **The score.** `spike/4420/STOP.md:96-97` says an IMAGE bump that changes a tool set moves `verdict_sha256`, and
    that stage A's bump changes none.
    - The 19:19Z ruling then changed the cargo and rustc sets: it sorted `components` and moved rustup to 1.29.4.
    - I did not carry that to PR 2, and `PREDICTIONS.md` (P9) predicted only stage B's new field.
    - So the move was predicted in the stop, missed for this PR, and caught by CI.
- **F7: a correction.** My #530 body and bus notes said that no merge of main touched `tools-image.yml`. Merge
  `95fce901` (main `de3c4adb`) brought #523's change to it, the 240-minute timeout, which slice H then replaced.
  Only the later merges (`67c22bcb`, `dac6d4d8`, `6d32730b`) leave `container/`, `ci.yml` and `tools-image.yml`
  alone.

## Backlog

- **Q12 (ruled not in stage A):** on a subset that skips the timer unit, v0.3.0's TIM1 and TIM8 port routes live in the
  timer file, so TIM8's outputs are left unrouted (TIM1's are restated by the platform's own later lines, measured inert
  on S03). It is latent, since S03 drives no TIM8. Hygiene row: route a skipped unit's ports from the platform, or refuse
  a subset whose skipped unit carries routes a driven pin needs.
- **B2: `release.cbor` bound outside the chain?** Today it is the writer's claim (change review F1). It could be bound by `manifest.cbor`, which is a manifest format change. The architect's call.
- **B2: verify's twin comparison by entries (the architect's review, 22:07Z).** verify takes each campaign run's `twin` from the campaign's own line and checks only its form (`verify.rs:3413`). `campaign_renode` never compares the header's `twin` row, and verify compares the runs' twins by kind, not with the simulate gate's. Latent, because no board is guarded today. Compare the header's row and the entries once a board opts in.
- **B2: `release.cbor` bound in `manifest.cbor`:** ruled a backlog row (22:07Z); the architect writes it.
- **B2: `tviburi::read`'s opens.** The release and stock files under the admitted Renode root are opened without a regular-file or non-blocking check. `archive::open_entry` has both.
- **B2: no test reaches the campaign writer's guarded path** (`write_release`, and kind 41's writer before it), because no board opts in. Once one does, add a tier-2 guarded campaign test.
- **The published image is a rebuild (from slice H's change review):** `publish` rebuilds from the gha cache and
  pushes that, without comparing it with the image job's ID. It could compare the two, or push the image the shards
  tested (the `tools-image` artifact). Predates this WO.
