# AET-WO-2316 — Slice C's C0: make lock-step re-runs of the flight loop stable, or show they cannot be on today's Renode pin. A spike that ends in a stop

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** `main` at the merge of the docs PR that adds this file (written against `dac6d4d8`). Pin its sha in the FEEDBACK's first line.
**Branch:** `wo/aet-2316-rerun-spike`. Pushed as a record, with **no PR**, as `2315`'s was (`docs/work-orders/AET-WO-2315.md:126`).
**Author:** Claude (architect) · **Builder:** `aetslc`, who built the kit this reuses. Strong tier, with a targeted adversarial pass and a reduction pass.
**Phase:** P4 slice C (`docs/roadmap.md:858`), §7.1 row `docs/roadmap.md:1461`, re-tagged slice C by the architect's roadmap edit (ruled 2026-12-25 10:00Z). Written 2026-12-25. **Cadence:** a spike that ends in a stop. **No crate code and no committed output moves.**
**Why 2316:** it continues the twin's dynamics line (`2303`, `2304`, `2315`; `docs/work-orders/AET-WO-2315.md:7`). `2315` is the highest 23xx; no work order, branch or PR names `2316`. "C0" is its name in `2315`'s staging (STOP §5), not its id.

**The owner's direction (Scotty, 2026-12-25):** larger chunks per builder, each ending in one PR, or one record for a spike; quality is not traded (`docs/work-orders/AET-WO-2315.md:9`). This spike keeps its adversarial and reduction passes. It adds no guard and no crate code, so no mutants and no CI run apply. **Its results reach `main` through the architect's stop-ruling docs PR, which quotes `RESULTS.md` and `STOP.md`.**

**Why now:**
- **`2315` stopped on "two runs give different traces"** (`docs/work-orders/AET-WO-2315.md:136`). F1 and F1b, byte-identical input to 9.63 s, split at event 19,900: 8,137,749,890 ns against 8,137,748,419 ns (`spike/2315/STOP.md:7-8`; `spike/2315/out/determinism/F1-F1b.txt:2-6`, both on the 2315 branch at `d62ad887`).
- **The first difference is inside Renode,** 3.9 ms before any trace event: the SPI2 reconfiguration, 4.41 µs later in F1b (`spike/2315/STOP.md:9`). Before it, only host-thread lines differ (`:10`). The loop feeds Renode nothing host-derived (`:13`).
- **n = 3, one divergent** (S0 = F1b to 9.0 s, `spike/2315/STOP.md:11`). Shorter pairs agree (`:12`).
- **A flight verdict on today's pin would pass or fail by chance** (`spike/2315/STOP.md:15`). C1, the flight-loop build, keeps "two runs, one trace" as its stop (`spike/2315/STOP.md:56`), so C0 comes first.
- **Row 1461** ("Renode re-simulation is not bit-stable", `4412` §6 (3); `docs/roadmap.md:1461`; `docs/work-orders/AET-WO-4412.FEEDBACK.md:124`) was owned by "Tviburi, or the next Renode pin work order" *after P4*. The architect re-tagged it slice C.
- **F-GROW** (wall per virtual second rising at falling load) was left for C0 to measure (`docs/work-orders/AET-WO-2315.FEEDBACK.md:34`; `spike/2315/RESULTS.md:41`).

**Grounds:**
- **Read in full first:** `spike/2315/STOP.md`, `spike/2315/RESULTS.md`, `docs/work-orders/AET-WO-2315.md` and its FEEDBACK, on `d62ad887`. `docs/work-orders/AET-WO-4412.FEEDBACK.md:37` and `:41-50` (the `not_rerun_stable` fields, and what stayed identical across 23 runs).
- **The kit** (`docs/work-orders/AET-WO-2315.FEEDBACK.md:80`, in `~/.cache/aet-2315/`):
  - the loop: `spike/2315/loop/src/main.rs`. Its setup is the CLI's captured script (`:59`). It clears Renode's environment (`:107`), flushes the log per line (`:129`, F-FLUSH), reads `params.tsv` at a fixed `/repo` path (`:371`), and ends with `cpu PC; cpu ExecutedInstructions` (`:603`);
  - the comparator `spike/2315/loop/src/bin/tracediff.rs`, and the runner `spike/2315/sh/img.sh:19-27` (read only: it hard-codes `~/.cache/aet-2315` and `/scratch/forge/aethelgard-2315` at `:10-11`, so step 0 item 2 makes 2316's own copy);
  - the input `flight25b.json` (`72ad3732…7a1e`), the ELF (`cec4b0a5…7ff7`) and the platform (`46d5fde9…3b`), at `spike/2315/out/digests.txt:3`, `:5`, `:6`;
  - F1b's per-second wall: 184.0 s at 5 s and 442.2 s at 10 s (`spike/2315/out/runs/F1b/seconds.tsv:6`, `:11`). F1's at 10 s: 601.3 s (`spike/2315/out/runs/F1/seconds.tsv:11`).
- **The pin:** Renode 1.17.0's two assemblies, rebuilt with three upstream commits (`container/Dockerfile:7-12`, `:23-24`; `docs/roadmap.md:404`). Tviburi's release binds `Renode.dll` and `Infrastructure.dll` by sha256 (`container/check-tviburi.sh:20`; `container/TVIBURI:6`).
- **The platform's speed:** `cpu PerformanceInMips` is Renode's default 100, and the emitted platform never changes it (`crates/aethelgard-twin/src/boot.rs:144-147`; `docs/work-orders/AET-WO-2100.FEEDBACK.md:164`). The quantum is 100 µs (`crates/aethelgard-cli/src/renode.rs:104`; `crates/aethelgard-twin/src/boot.rs:155`).
- **The bounds:** Renode's 1 GiB resident cap (`BOOT_BOUNDS`, `crates/aethelgard-cli/src/renode.rs:242-244`). F1b peaked at 802‰ of it (`spike/2315/RESULTS.md:43`).
- **Invariants and rulings:** `INV-04` (`docs/northstar.md:92`), northstar §3.1 (`docs/northstar.md:57`), `RUL-12` (`docs/architecture.md:562`), `RUL-13` (`docs/architecture.md:563`; its 1.5 GiB was re-ruled to 1 GiB on 2026-12-01, `crates/aethelgard-cli/src/renode.rs:217-218`).

> **What this is.**
> - **(1) Predictions first.** Commit and push `spike/2316/PREDICTIONS.md` before any run (step 0).
> - **(2) The baseline.** On today's settings: 11 runs of 10 s virtual time at 100 µs, from one input. Measure how often a run differs from the others, and where.
> - **(3) The settings, one at a time,** each against the same input and binary:
>   - S1: Renode's serial execution;
>   - S2: a fixed CPU performance figure;
>   - S3: a single emulation thread;
>   - S4: the next Renode pin (`1605`'s line).
> - **(4) F-GROW:** wall per virtual second against virtual time, in every run, and over one 25 s run.
> - **(5) The stop,** with the table, the close or the INV-04 question, and what C1 inherits.
>
> It is NOT:
> - crate code, a test, `ci/`, `container/`, `bridge/`, `models/` or any committed output;
> - a write to Tviburi, or to `spike/2315/`;
> - the CLI's `not_rerun_stable` list (`docs/work-orders/AET-WO-4412.FEEDBACK.md:37`). Changing it is a build;
> - a ruling on `INV-04`, which is the owner's;
> - R1 (b): the flight model stays in Aethelgard, `bridge/`-shaped. Every run is mode (a), never `model=`;
> - 10 µs, sampling, `2315`'s unrun F2b, B1, A1 and A2 (STOP §6 Q4 stays unruled), or the in-Renode route (`spike/2315/STOP.md:59`).

## 1. The architect's rulings (2026-12-25, 10:00Z), written in

- **C0 is slice C's next work order.** Row 1461 is re-tagged slice C. The architect edits the roadmap separately; this file cites the row.
- **The close condition:** under one setting, from one input, 10 of 10 pairs of runs give identical traces. **As built (ruled 10:15Z):** 11 runs under the setting, every one identical to every other (so 10 of 10 against the first, and every other pair too), spread over at least 3 batches.
- **The baseline must have power (ruled 10:25Z, correcting 10:15Z).** 11 runs is a weaker test than 10 disjoint pairs: a setting that changes nothing passes 11 runs with probability about (1−p)^10, where p is the baseline's share of differing runs (p = 1/3, 1.7 %; p = 1/11, 39 %). So **if fewer than 3 of the 11 baseline runs differ, STOP** before any setting runs: propose longer runs or more baseline runs, with their cost. With 3 or more, 11 identical runs leave a no-op under about 3 %. STOP states that chance from the measured p.
- **The close counts traces** (C1's stop is trace-only, `spike/2315/STOP.md:56`): `tracediff` identical, with `trace_sha256` and `state_hash` equal. `end_reads` are reported as their own partition. A trace-only close with differing `end_reads` still closes for C1, and leaves row 1461's CLI part open (ruled 10:25Z).
- **If nothing closes:** STOP. The owner rules whether a lock-step flight verdict needs re-run stability, or whether replay is enough. `INV-04`'s text is replay from the run's own trace (`docs/northstar.md:92`), and replay held in every `2315` run (`spike/2315/RESULTS.md:74`), so a failed C0 does not falsify `INV-04` by its own test (ruled 10:15Z).
- **R1 is (a).** The flight model stays in Aethelgard. C0 does not depend on Tviburi's model.
- **The settings, one at a time:** S1–S4 above (`spike/2315/STOP.md:55`). **A Renode change that would need Tviburi is a stop.** Tviburi is written in Tviburi, never here.
- **The measure:** 11 runs of 10 s virtual time at 100 µs from one input, today's settings first, as the baseline (ruled 10:15Z, replacing "N ≥ 10 pairs").
- **The fence:** a new `spike/2316/` and this work order's docs. It reads Tviburi and the `2315` kit. Under 500 lines. It holds the suite lock for long stretches, so it runs in batches (§3).
- **Compute:** a cap of 10 h under the lock (§3). Expected 4–6 h. `2315` STOP §5's "about 20 runs" undercounts the close condition; this design is the ruled fix.

## 2. Step 0: predict, then check the kit (no flight run before the predictions are pushed)

1. **Predictions,** committed and pushed first, each with a range or a probability:
   - **the baseline:** how many of 11 runs differ from the largest identical class; where the first difference lands (the earliest instant, and whether it is a DShot transfer end in 1,471 ns steps, as F1–F1b); whether `end_reads` differ when the traces agree, as `4412`'s ExecutedInstructions did (`docs/work-orders/AET-WO-4412.FEEDBACK.md:41-50`);
   - **which setting, if any, reaches 11 identical runs (§1),** with a probability for each;
   - **wall per virtual second,** for each setting: boot (0–5 s), ground with DShot (5–10 s), and one 10 s run's whole wall;
   - **F-GROW:** Renode's share per virtual second, its slope over 5–10 s and over 5–25 s;
   - **Renode's peak RSS** per setting, against 1 GiB;
   - **whether a setting moves the firmware's landmarks:** the first DShot transfer end (5,318,301,842 ns, `spike/2315/out/runs/F1b/summary.json:14`) and the arm (8.814 s, `spike/2315/RESULTS.md:22`);
   - **how often** the `Thread has been woken up` warning appears per run (`spike/2315/STOP.md:10`), and whether its instants line up with a split;
   - **the spend,** against the cap; **the lines,** counted as `docs/process.md:34` says.
2. **The kit, checked.**
   - Copy it into `~/.cache/aet-2316/`. Never write `~/.cache/aet-2315/` or another builder's worktree.
   - **The runner:** commit `spike/2316/sh/img.sh`, a copy of `spike/2315/sh/img.sh` with `CACHE` and `REPO` pointing at 2316's paths. It waits for the 16 GiB floor **before** it takes the lock (2315's takes the lock first, `:20-23`). It writes an end line with wall and exit to `caps.log` for each container, so §3's cap can be summed. Each batch compares each run's `trace_sha256` with the setting's first run, and ends the batch at the first difference. It counts toward the 500 lines.
   - Check every input's sha256 against `spike/2315/out/digests.txt`.
   - Build the loop and `tracediff` from `d62ad887`, offline and `--locked`, in a detached worktree of your own mounted at `/repo` (the loop reads `/repo/spike/2315/model/params.tsv`, `spike/2315/loop/src/main.rs:371`). Record both binaries' sha256.
   - **The comparator's plants,** before any run: `tracediff` on the kit's F1 and F1b must report event 19,900, and on t1 and t2 "identical" (`spike/2315/out/determinism/F1-F1b.txt:2-6`, `:14-16`). A copy of one trace with one byte changed must differ.
3. **Each setting, named at its source.**
   - Name the Renode 1.17.0 source line that implements it, and how it is set: a monitor command, a `renode.config` key or an environment variable. Read the source where Furnace already holds it, checked against the sha256s at `container/Dockerfile:23-29`. It may not be held: it lives only in the `renode-nvic` build stage (`container/Dockerfile:13`, `:25`), and `aet-2301`'s copy was deleted (`docs/work-orders/AET-WO-4300b.FEEDBACK.md:268`). Then say so, and mark each setting "from memory" with how its read-back proves it applied. **Anything from memory is marked "from memory"** (`docs/process.md:88`).
   - A monitor command goes into a copy of the capture's script, and a config key into a copy of its `renode.config`. The script that makes each copy is committed, never a hand edit.
   - If a setting needs a loop change (the loop clears the environment, `spike/2315/loop/src/main.rs:107`), make it **once, before the baseline,** so every run uses one binary. The change counts toward the 500 lines.
   - **S2 may already be in effect:** the platform runs at a fixed 100 MIPS (`crates/aethelgard-twin/src/boot.rs:144-147`). Read `cpu PerformanceInMips` in the smoke (item 5). If it reads 100, and the source read in item 3 names no other performance setting, record S2 as in effect in the baseline. It is then not run, and the bus says so. Not a stop.
4. **S4, the next pin.** Propose the candidate: a Renode **release tarball** after 1.17.0 (an upstream commit would need a dotnet and nuget build, which is a further fetch; propose it only as a ruled alternative). Give its source, its sha256, and whether it carries `1605`'s three commits (`container/Dockerfile:99-101`); without them the comparison changes two things. It runs in the pinned tools image with only Renode's directory replaced.
   - **Any fetch is a stop for this item alone** (`docs/work-orders/AET-WO-2315.md:85`: fetch nothing beyond the pinned images). Post it, with its sha256, and run the baseline and S1–S3 while the architect rules.
   - **Say what landing it would need:** Tviburi's release binds the two assemblies (`container/check-tviburi.sh:20`). So if S4 is the only setting that reaches 11 identical runs, C0 ends in the Tviburi stop by construction (§7). Running S4 in scratch, once its fetch is ruled, is not that stop.
5. **The smoke:** a 0.5 s run of the baseline and of each setting. Each run's `setup.cmds` must equal F1b's, apart from run paths and the setting's own line. Each run reads its setting back.
6. **Post on the bus:** the predictions' commit, the settings table, S4's proposal, and the batch plan (§3).

## 3. The runs, the lock and the spend

**The runs.** One input (`flight25b.json`, F1b's; identical to F1's before 9.63 s), 100 µs, mode (a), CPUs pinned as F1b's were (cores 0–5; `docs/work-orders/AET-WO-2315.FEEDBACK.md:19`). The same pinning for every run.
- **Baseline:** 11 runs of 10 s, in at least 3 batches, all of them run whatever the early runs show.
- **S1–S4, in that order:** runs until one differs from the setting's first, when the setting is out, or until 11 runs are all identical, when it closes. After a setting closes, each untried setting is screened with up to 4 runs while the spend allows. A screen is labelled a screen, never a close.
- **F-GROW:** one 25 s baseline run. Its trace is compared with F1b's by `trace_sha256` (`spike/2315/out/runs/F1b/summary.json:23`), which costs nothing (this is not `2315`'s F2b). If the spend allows after S1–S4, run one more with the run directory on tmpfs, to test the log-file cause (`docs/work-orders/AET-WO-2315.FEEDBACK.md:34`).
- **Across batches:** each setting's runs span at least 3 batches, so they see different host load. Report the full partition of each setting's runs into identical classes.
- **Identical** means: `tracediff` says "identical", and `trace_sha256` and `state_hash` are equal (§1). `end_reads` (`cpu PC`, `cpu ExecutedInstructions` and `sysbus ReadDoubleWord 0x40010000`, `spike/2315/loop/src/main.rs:603`) are reported as their own partition. Report beside them the Renode log with the host lines filtered out, as `F1-F1b.txt` did.
- **A killed run** is not counted, as identical or as differing. Two kills under one setting put it out.

**The cost, from `2315`.** A 10 s run took 442 s (F1b) to 601 s (F1) of wall, plus start-up. That is 8–11 min, so the 11 baseline runs take 1.5–2.0 h. A setting that holds costs 11 more runs. One that fails usually costs 2–6. Expected: 25–35 runs plus the 25 s run, about 4–6.5 h. The worst case (about 55 runs) is 8–11 h, which reaches the cap. A slower setting near the 25 min kill costs about 4.6 h for 11 runs; the per-batch prediction rule below covers it.

**The lock: `flock -o ~/.cache/aet-architect/full-suite.lock`** (`AGENTS.md:28`; `docs/process.md:87`).
- **A batch is one container:** at most 4 runs of 10 s (about 45 min), or the 25 s run alone. Take the lock once for the batch; the container does not take it again.
- **Release between batches,** and wait 15 min before taking it again, so another builder's `ci/prepush.sh` can run. Never hold the lock while you read results, write records or wait for a ruling.
- **Post on the bus** at each batch's start and end, with its runs and the lock time used so far.

**The spend cap: 10 h of lock-held wall, summed from the caps log.**
- No batch starts if its predicted wall would take the total past 10 h.
- A 10 s run past 25 min of wall, or the 25 s run past 60 min, is killed and kept in the tally as killed.
- **At the cap:** no further run. Write up what was measured. List each unfinished setting as "not finished (cap)", with its runs so far, and propose the cost of finishing. Nothing runs past the cap without a ruling.

**Furnace:**
- **Every container** goes through `~/bin/capped-run` (8 GiB, swap 0), at `nice -n 10`, one at a time. Read the caps back per batch (`docs/work-orders/AET-WO-2315.md:83`).
- **No container starts** while the host has less than 16 GiB available (`docs/process.md:78`).
- **`df -h /scratch` before each batch,** logged. A 10 s run writes about 76 MB of Renode log (S0 at 10 s: `log_bytes` 76,073,821, `spike/2315/out/runs/S0/seconds.tsv:11`). Keep the logs of every run outside a setting's largest identical class, and of each setting's first run. For the rest, keep the sha256 and the host-line extract. **Stop if `/scratch` has less than 10 GiB free** before a batch.
- **No `sudo`, no system packages** (`AGENTS.md:30`). Scratch is `~/.cache/aet-2316/`.

## 4. Fences

- **Fence:** `spike/2316/` and `docs/work-orders/AET-WO-2316.FEEDBACK.md`. Nothing else is written.
- **Not:** `crates/`, `bridge/`, `models/`, `ci/`, `container/`, `examples/`, `fab/`, `scenarios/`, other spikes (`spike/2315/` included), the steering documents, and Tviburi.
- **Read:** the 2315 branch at `d62ad887`, the 2315 kit, and Tviburi through `git -C ~/tviburi show origin/main:<path>`, never a fetch in the shared clone (`docs/work-orders/AET-WO-2315.FEEDBACK.md:40`). Read anything, including other builders' branches. Never write them.
- **Size:** under 500 lines of code and tests (`docs/process.md:34`). The loop built from `d62ad887` is reused, not copied, so it does not count. A patch to it does.
- **Language** (`RUL-12`; `docs/work-orders/AET-WO-2315.md:92`): scripts in bash, a loop change in Rust. Python only as `2315` used it, through the pinned ArduPilot image's pymavlink.
- **A dependency** not already in a committed `Cargo.lock` is a stop (`docs/work-orders/AET-WO-2315.md:93`).

## 5. Running beside it

Any builder can run beside it. Its fence touches nothing shared (`spike/2315/STOP.md:55`), but it holds the suite lock in long batches (§3). The builders running at kickoff are on the bus. They share Furnace's memory and the lock.

## 6. Adversarial pass, targeted

Each attack is a run that now behaves as claimed, or a finding in FEEDBACK.
- **A comparator that calls different traces identical:** the plants in step 0 item 2.
- **A setting that is not applied:** each run reads its setting back (step 0 item 5). A run with no read-back is not counted.
- **A setting that is stable because it changed what the firmware does:** `tracediff` of the setting's first run against the baseline's largest class, with where they first differ. The two landmarks (step 0 item 1) must match to the ns, or sit inside the baseline's own spread. If not, that is a finding, and the close waits for the architect.
- **Stability from one host condition:** each setting's runs span at least 3 batches, with each run's load and MemAvailable recorded.
- **The wall clock in the loop:** re-check `spike/2315/STOP.md:13` for any loop change you make.
- **A tally that drops a run:** every run started is in RESULTS, killed ones included.

## 7. Deliverable and close

- **`spike/2316/`:**
  - `PREDICTIONS.md`, pushed first;
  - the scripts and any loop patch;
  - `out/`: per run, `summary.json`, `seconds.tsv`, `setup.cmds` and the host-line extract; the comparisons; `digests.txt` for every file kept only in scratch; the caps log;
  - `RESULTS.md` (predicted, measured, cause) and `STOP.md`.
- **Every claim in RESULTS has a command someone else can run:**
  - on the record branch for committed files (`tracediff`, `sha256sum`, `awk` over `seconds.tsv`);
  - on Furnace for scratch files, each named with its sha256.
- **The close:** a setting gives 11 identical runs (§1), with its landmarks unmoved, and needs nothing in Tviburi. STOP then says:
  - how C1 states the setting;
  - that C1's determinism stop becomes "C0's result as a test" (`spike/2315/STOP.md:56`);
  - what removing `not_rerun_stable` needs in the CLI. That is a build, not this work order.
- **Otherwise STOP:**
  - the divergence rate under each setting tried, with replay (`replay_ok`) per run, so the owner can rule whether a lock-step verdict needs re-run stability or replay is enough. `INV-04`'s text is replay from the run's own trace (`docs/northstar.md:92`), and replay held in every `2315` run (`spike/2315/RESULTS.md:74`);
  - if only S4 holds, the Tviburi stop.
- **`docs/work-orders/AET-WO-2316.FEEDBACK.md`,** ending in the stop. Each finding as `finding · where · type · recommendation · decision`. It includes:
  - the reduction pass over the spike's own files;
  - a correction to `spike/2315/STOP.md:12`, which reads "5 of 19 runs" for `4412`: `4412` itself (`docs/work-orders/AET-WO-4412.FEEDBACK.md:124`) and row 1461 say 1 of 20 (stock) and 6 of 23 (ours). `spike/2315/` is outside this fence, so the correction lives here;
  - what row 1461 still needs after a close. Identical traces don't close it by its text: the CLI's foreign run still names `not_rerun_stable`, and only a build removes it;
  - each ruling quoted;
  - the cost: lines, runs, lock hours, and disk.
- **No PR.** Before the push, run `bash ci/route.sh check ci/docs-tests.tsv && bash ci/test-route.sh` (`docs/work-orders/AET-WO-2315.md:126`).
- **Push** only with `~/bin/gh-write`: mint a token, keep it in a 0600 file, push, then revoke it (`docs/work-orders/AET-WO-2315.md:127`). Never merge. Post the stop on your bus file, with a note to `~/.cache/aet-bus/architect.md`.

## 8. Flag-and-stop conditions

- **After the runs,** with the table and the close or the `INV-04` question.
- **The baseline shows fewer than 3 differing runs in 11** (§1). Then no setting can be shown to fix it with power. Propose longer runs, more runs, or `2315`'s load, with their cost.
- **A measured value the predictions did not state.**
- **RSS reaches a cap:** Renode's 1 GiB, or `capped-run`'s 8 GiB. Never raise one.
- **The spend cap** (§3).
- **Landing a setting needs a Renode change that Tviburi would have to make or re-bind** (running S4 in scratch once ruled is not this stop) (`container/check-tviburi.sh:20`), a fetch that has not been ruled, a dependency outside a committed lockfile, or a write outside the fence.
- **Two runs differ under every setting tried.**
