# AET-WO-2316 predictions (step 0 item 1), committed and pushed before any run

Written before any 2316 run, and before the smoke. Each row has a range or a probability. Where a row depends on the smoke (S2 read back, S1's read-back working) or on a ruling (S3, S4), it says so.

**What they are drawn from:** `2315`'s runs on its branch at `d62ad887`:
- F1, F1b, S0, t1, t2 and the flush run;
- F2b (sample 4) and F3 (sample 5, to 14.0 s), which ran after this file's first draft. Their results are §0's last rows. They are read for p, and F3 also for the ranges of P3.1, P3.3 and P3.10, and for §4's split on the power stop.
- `4412`'s 23 dshot12 runs (`docs/work-orders/AET-WO-4412.FEEDBACK.md:37-50`).

## 0. The kit and the settings, as read before the predictions

| item | as read |
|---|---|
| the loop | `spike/2315/loop` at `d62ad887`, whose `main.rs` is the same as F1b's source (`git diff ca14d981 d62ad887 -- spike/2315/loop/src/main.rs` is empty), with `spike/2316/loop.patch`: each setup command's answer goes to `setup.out`, so a run reads its setting back. Nothing goes to Renode that did not before |
| S1 | `emulation SetGlobalSerialExecution true` (renode-infrastructure `cd4b002a`, `src/Emulator/Extensions/UserInterface/MonitorTimeExtensions.cs:58`). Its read-back is `machine SetSerialExecution true`, which returns the previous value (`:63-68`): `True` if the global call reached the machine's time source |
| S2 | `cpu PerformanceInMips` (`src/Emulator/Peripherals/Peripherals/CPU/BaseCPU.cs:299`). The platform never sets it (`crates/aethelgard-twin/src/boot.rs:144-147`), so it should read `0x64` (100), and S2 is in effect in the baseline |
| S3 | **no such setting at source.** A CPU always runs on its own thread (`BaseCPU.cs:414`). No `renode.config` key (all 17 the infrastructure reads are listed in the bus note), monitor command or CPU property selects one emulation thread. Proposed substitute **S3′**: Renode pinned to one host core (`taskset -c 0`), which puts every Renode thread on one CPU. Ruling asked |
| S4 | no Renode release after 1.17.0 is held on Furnace or named in either repository, so the candidate's version and sha256 can come only from a fetch. Proposal: the newest release tarball, sha256 measured at the fetch (from memory: Antmicro publishes portable `linux-portable-dotnet` tarballs). The fetch is this item's stop |
| source held | renode-infrastructure `cd4b002a`, extracted by `AET-WO-4400h` from the tarball checked against `83e6af97…` (`docs/work-orders/AET-WO-4400h.FEEDBACK.md:68`), at `~/.cache/aet-4400h/src/infra`; `~/.cache/aet-4202/renode-src/inf` is identical (`diff -rq`: 0 lines). The tarball itself is no longer held, so the tree is not re-checked here |
| sample 4 (F2b) | **identical to F1b**: 25 s, cores 0–1, load 10–20, 1,423 s. `trace_sha256` `76be2bdd…`, `state_hash` `4842d960…`, `end_reads` and 380,732 events equal F1b's; `state.tsv`, `usart1.bin` and `trace.cbor` byte-identical (`cmp`). Its 12 `Thread has been woken up` lines fall at none of F1b's 9 instants. n = 4 at this row |
| sample 5 (F3) | **identical to F1b to 14.0 s**: `flight25b`, 100 µs to 14.0 s, then 10 µs to 16.0 s, cores 0–5, load 8–24, 1,351 s. `trace.cbor` is byte-identical to F1b's through the 14.000000000 s events, and the filtered Renode log through line 671,235 (14.0003895 s, inside the window) (`spike/2315/out/determinism/F3-F1b.txt` on `wo/aet-2315-flight-spike`). It has 9 `woken up` lines before 14.0 s, at none of F1b's instants. So far: **n = 5** (F1, F1b, S0 to 9.0 s, F2b, F3 to 14.0 s), 1 divergent (F1, at 8.14 s); **p ≈ 0.2** per 10 s run |

## 1. The baseline: 11 runs of 10 s, 100 µs, cores 0–5, the unmodified capture

| # | prediction | range or probability |
|---|---|---|
| P1.1 | runs outside the largest identical class | 1–4. **Fewer than 3, the power stop (§8): p = 0.6** (Binomial(11, 0.2) gives 0.62 for 0–2) |
| P1.2 | the partition | one large class, and the rest in 1–3 small classes; p = 0.6 |
| P1.3 | the earliest first difference | after the first DShot transfer end (5.318 s) in every differing run, p = 0.8. Before 5.318 s in any run: p = 0.2 |
| P1.4 | the first difference's kind | a DShot transfer end shifted by a multiple of about 1,471 ns, as F1–F1b's (`spike/2315/out/determinism/F1-F1b.txt:2-6`): p = 0.7 |
| P1.5 | `end_reads` differing between runs whose traces agree | yes in at least one pair: p = 0.5. If so, ExecutedInstructions by a few instructions, as `4412`'s 6 |
| P1.6 | the Renode log, host lines filtered, first difference before the trace's | yes in every differing run (an SPI or timer instant, as F1–F1b's 3.9 ms before), p = 0.7 |
| P1.7 | `replay_ok` | true in every run, p = 0.95 |
| P1.8 | the landmarks in the largest class | first transfer end 5,318,301,842 ns and the arm at 8.814 s ± 1 ms, equal to F1b's: p = 0.9 |
| P1.9 | `Thread has been woken up` lines per 10 s run | 0–8, median 2–4 (2315: 0, 1, 2, 3, 5, 7) |
| P1.10 | a woken line within 10 ms before a run's first difference | p = 0.2: the lines do not mark the split |
| P1.11 | the trace against F1b's to 10 s (`tracediff`, F1b's prefix) | the largest class is F1b's prefix: p = 0.7 |

## 2. The settings

| # | prediction | probability |
|---|---|---|
| P2.1 | S1 reaches 11 identical runs | 0.15. With one machine and one CPU, `ExecuteInSerial` orders one sink, and the serial branch adds only a test phase (`TimeSourceBase.cs:400-419`) |
| P2.2 | S2 reads back 100 in the smoke, and so is in effect and not run | 0.9 |
| P2.3 | S3′ (one host core), if ruled in, reaches 11 identical runs | 0.2 |
| P2.4 | S4, if its fetch is ruled, reaches 11 identical runs | 0.15 |
| P2.5 | no setting tried closes | 0.6 |
| P2.6 | S1's first run against the baseline's largest class | identical to it to 10 s (same landmarks to the ns): p = 0.6 |
| P2.7 | S1's read-back prints `True` | 0.8. If not, S1 is not counted, and the bus says so |

## 3. Wall, F-GROW and memory

From F1b at load 19–27 (`spike/2315/out/runs/F1b/seconds.tsv`): 36.8 s per virtual second over 0–5 s, 51.6 over 5–10 s, 66.2 over 10–15 s, 68.0 over 15–20 s and 74.5 over 20–25 s. Renode's share over 5–10 s is 0.961.

| # | prediction | range |
|---|---|---|
| P3.1 | baseline, wall per virtual second, 0–5 s | 20–45 s (F3: 22.3 at load 9–11) |
| P3.2 | baseline, 5–10 s | 40–65 s |
| P3.3 | baseline, a 10 s run's whole wall, start-up included | 300–650 s (F3: 322 s to 10 s; F1b 442 s) |
| P3.4 | S1 against the baseline, same load | within ±15 % |
| P3.5 | S3′ (one core) against the baseline | 1.3–2.5× slower; a 10 s run 600–1,500 s, under the 25 min kill |
| P3.6 | Renode's share per virtual second | 0.94–0.98 in every run |
| P3.7 | F-GROW, slope of wall per virtual second over 5–10 s | rising, +1 to +5 s per virtual second per virtual second |
| P3.8 | F-GROW, the 25 s run, 5–25 s | rising the whole way: 20–25 s at 1.2–1.7× the 5–10 s figure (F1b 1.44×), on the ground and in the air alike |
| P3.9 | the 25 s run's trace against F1b's | `trace_sha256` equal to F1b's `76be2bdd…`: p = 0.6 |
| P3.10 | Renode's peak RSS, 10 s runs | 720–870 MiB, 70–85 % of the 1 GiB cap, under every setting (to 10 s: F3 739 MiB, F1b 805 MiB); the 25 s run 790–880 MiB |

## 4. Spend and size

| # | prediction | range |
|---|---|---|
| P4.1 | lock-held wall in all | **if the power stop fires (P1.1, p 0.6): 1–2 h**, the 11 baseline runs and step 0. Otherwise 3.5–7 h. Under the 10 h cap either way: p = 0.9 |
| P4.2 | runs | at the power stop, 11 counted. Otherwise 20–35 counted, plus the 25 s run. Killed runs: 0, p = 0.85 |
| P4.3 | batches | at the power stop, 3. Otherwise 7–11 |
| P4.4 | lines (code and tests, `docs/process.md:34`) | 140–260 of 500: six scripts and the patch |
| P4.5 | disk | 2–4 GB in `~/.cache/aet-2316/` before pruning |
