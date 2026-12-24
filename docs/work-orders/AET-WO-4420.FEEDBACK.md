# AET-WO-4420 FEEDBACK: tools bound by their bytes, Tviburi v0.3.0 (stage A, PR 1)

Builder: aet4419. Part (1) stopped at `d0579e51` (`spike/4420/STOP.md`), ruled 2026-12-24T14:48Z. Stage A stopped at
`89fbd247` (`spike/4420/STOP-A.md`), ruled 2026-12-24T15:37Z. #514's image job stopped at `9f203260`
(`spike/4420/STOP-A-IMAGE.md`), ruled 2026-12-24T19:19Z. This is stage A's first PR: the image work, the engine's
move to v0.3.0 that Q14 widened it to, and the stop commits. PR 2 (the IMAGE bump) follows the publish. Stage B waits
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

## Adversarial pass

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

## Reduction pass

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
  with the IMAGE bump.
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

## Backlog

- **Q12 (ruled not in stage A):** on a subset that skips the timer unit, v0.3.0's TIM1 and TIM8 port routes live in the
  timer file, so TIM8's outputs are left unrouted (TIM1's are restated by the platform's own later lines, measured inert
  on S03). It is latent, since S03 drives no TIM8. Hygiene row: route a skipped unit's ports from the platform, or refuse
  a subset whose skipped unit carries routes a driven pin needs.
