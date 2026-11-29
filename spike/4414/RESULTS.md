# AET-WO-4414 (1): results, scored against PREDICTIONS.md

Measured on Furnace, 2026-11-28T23:45Z to 2026-11-29T00:31Z. `PREDICTIONS.md` was committed first (`c3ae9ae5`).

## How it was measured

- **Trees:** `git archive` of `main` `c7b975bd` (specification 32) and of `86a1f280` (4310's head, specification 31), in `~/.cache/aet-4414/w32` and `w31`, each with its own target.
  - The CLI is built in the `dev` profile, the binary `gates`' tests spawn (`aethelgard-eda` at `opt-level = 2`).
  - `route.rs`, `pcb.rs`, `schematic.rs`, `extract.rs` and `pour.rs` are byte-identical in the two commits, so one patch instruments both.
- **The emit:** `aethelgard emit --file examples/sentinel-03.json --out D`, run from the tree, under `nice -n 10`. `/usr/bin/time` gives wall, user, sys and max RSS. The three output files are hashed per run (`tools/time-emit.sh`).
- **Instrumentation:** `proto/proto.patch` (`tools/apply-prof.py`, `apply-spans.py` and `apply-proto.py` build it in layers).
  - It is inert unless `AET4414_PROF` names a file.
  - It logs each stage of `PREDICTIONS.md`, the router's counts, and function-level time inside the router (`search`, `remap`, `rip`, `commit` and others).
  - It carries two env-gated prototypes, `AET4414_BATCH` (R1) and `AET4414_CLONEFROM` (R1b), which are off unless set.
  - It is never on the branch. The patch applies cleanly to both commits.
- **A sampling profiler is not available to `forge`:** `perf_event_paranoid` is 4, and there is no gdb or valgrind. So the hot spots come from function spans.
- **The host:** 20 cores and 60 GiB, with 41–42 GiB available during the runs and swap already full (7 of 7 GiB) before they began.
  - Load average was 1.9–4.4. No container ran (`podman ps` was empty), and far1102 had posted READY at 23:35Z, before the first run.
  - Other agents' sessions were idle. Each pair of timed runs alternated the two builds back to back.
- **Raw data:** `data/*.tsv` holds one emit's lines per file. `data/runs.tsv` is the run log: each run's wall, CPU, RSS, load before and after, output hash and pinned CPUs. `data/profile-p3?-1.md` are the per-rung tables.

## The emit, uninstrumented and instrumented (Furnace, 20 cores)

| run | spec 31 wall / CPU s | spec 32 wall / CPU s | outputs hash |
|---|---|---|---|
| plain, three each | 90.99, 89.34, 89.20 / 304, 301, 301 | 124.66, 124.25, 125.78 / 503, 501, 504 | `c9228c0d…` and `43068383…` every run |
| instrumented, two each | 90.45, 89.90 | 126.66, 124.28 | the same |
| function spans, one each | 89.44 | 123.82 | the same |
| proto, switches off | 89.50 | 124.01 | the same |

On average, spec 31 takes 89.8 s and 302 s of CPU, and spec 32 takes 124.9 s and 502 s: **+35.1 s of wall (+39 %) and +200 s of CPU (+66 %)**. That matches the 4310a builder's +39 %, on a quieter host. The instrumentation costs under 1.5 % and moves no byte.

## Scoring

| id | prediction | measured | verdict |
|---|---|---|---|
| P1.1 | spec 32 reaches one more pour step | both builds stop at step 1, rung 7: 16 routings each | **wrong** |
| P1.2 | the same steps, each rung heavier | +64 % router work (1,686 M → 2,768 M units), +60 % rip-ups (2,210 → 3,543) across the 16 rungs | **right** |
| P1.3 | outside the ladder | S1–S3 and S13 are under 0.2 s on both | right (it is not) |
| P2.1 | 135–155 s uninstrumented | 124.9 s | wrong (low); within 3 %: right |
| P2.2 | the router, S7–S9, at least 60 % of wall | S7 alone is 91 % of wall (the slowest rung per step) | right |
| P2.3 | S9 is 10–25 % of a rung | S9 is about 0.05 s of 13–65 s per rung, under 1 % | **wrong** |
| P2.4 | S11 0.5–2 s per rung, 10–25 % of the emit | S11 (`extract::read`) is 0.05–0.06 s per rung. Serial judging is 4.6–5.4 s per step, almost all of it S12 (`bound` and `pour::joined`, about 0.55–0.66 s per rung): 7.6 % of wall | wrong in where; the serial share is under the range |
| P2.5 | S2 5–20 s | 0.06–0.18 s | **wrong** |
| P2.6 | S1, S3, S4, S10, S12 and S13 each under 2 % | S12 is about 3.8 % of wall per step on its own (serial); the rest are each under 0.2 % | mostly right (S12 wrong) |
| P2.7 | the step and rung as committed | rung 7, step 1, as the ladder records | right |
| P3.1 | 95–115 s | 89.8 s | wrong (low) |
| P3.2 | S1, S2, S3 and S13 within ±15 % | all under 0.2 s on both; S2 0.18 against 0.06 s | right in substance |
| P3.3 | (conditional on P1.1) | P1.1 was wrong | n/a |
| P4.1 | `radio_tier1` emits Sentinel-03 once | once; 124.3 s of the binary's 124.4 s | right |
| P4.2 | `emit_tier1` once or twice | once (124.0 of 126.3 s), and 19 small boards (0.6–3.2 s each, in parallel) | right |
| P4.3 | `battery_sag_tier1` once or twice | once (124.6 of 125.4 s), and `sentinel-02-power`, 5.7 s, in parallel | right (once) |
| P4.4 | at least 70 % of each binary | 98–99.9 % on Furnace (4 test threads) | right |
| P5 O1 | judging in the rungs' threads saves 10–20 % | the serial judging is 9.3–9.8 s of 124.9 s, 7.6 % of wall and 2 % of CPU | wrong (smaller) |
| P5 O2 | hoisting S4 and S5 saves under 3 % | S4 + S5 together are 1.1 s of 502 s CPU | right |
| P5 O3 | the router's inner loop | **the lever is not in the search loop but in `remap`**, which the router's work count does not see | not foreseen |
| P6 | 4 cores: the cost is closer to the sum of the rungs | CI's runners have 4 CPUs (4413's job logs); pinned to 4 cores: 166.4 s (CPU 503 s), and with R1 115.7 s, one run each. On CI the three binaries grew +45 % to +70 %, normalized, between Furnace's wall and CPU growth | right |

## Where the 40 s goes

| | spec 31 | spec 32 | Δ |
|---|---|---|---|
| step 0, threads' wall (its slowest rung) | 22.1 s (rung 3) | 50.9 s (rung 0) | **+28.8 s** |
| step 0, serial judging | 4.6 s | 4.6 s | 0 |
| step 1, threads' wall | 57.1 s (rung 6) | 63.4 s (rung 3) | **+6.3 s** |
| step 1, serial judging | 5.3 s | 4.7 s | −0.6 s |
| everything outside the ladder | 0.2 s | 0.1 s | 0 |
| **emit** | **89.4 s** | **123.8 s** | **+34.4 s** |

**Rung 0 at step 0 is the new long pole.** On spec 31 it did 92 M units of work and 112 rip-ups in 15.2 s. On spec 32 it does 292 M units and 384 rip-ups in 51.7 s. The board's new U32, C95 and `/U32_RESET` are the only input that changed. Which nets' rip-ups cascade was not logged, so the mechanism is inferred, not measured.

By function, CPU summed over the 16 rungs (`data/f31.tsv`, `data/f32.tsv`):

| | spec 31 | spec 32 | Δ | share of Δ |
|---|---|---|---|---|
| S7, the net queue | 290.6 s | 490.2 s | +199.6 s | 100 % |
| `remap`, all from `rip` | 140.2 s | 250.3 s | **+110.1 s** | **55 %** |
| `search` (`route_ground`'s included) | 134.7 s | 213.0 s | +78.3 s | 39 % |
| `commit` | 6.2 s | 9.7 s | +3.5 s | 2 % |

- **`remap` is about half of every heavy rung,** and the router's work count does not see it:
  - 27.5 of 51.7 s on step 0 rung 0;
  - 33.5 of 64.8 s on step 1 rung 3.
- **Each `rip()` rebuilds every map from scratch** (`Router::remap`): it clones the bare maps and re-claims every net's copper. A rip-up event rips the net and each of its blockers, so it remaps once per net: 644 remaps for 260 events on step 0 rung 0.
- **The rest of the increase is honest new work:** the search does 64 % more of it for the new board.

## A finding beside the profile: a rung refused by 1.3 %

On spec 32, step 1 rung 3 routes every net and is then refused at the work bound:
- S7 ends at 347.35 M units and S8 adds 0.98 M.
- The final check's charge (`judge_work`, `AET-WO-1324` Q4) adds 6.22 M, which makes 354.55 M against `WORK` = 350 M.

It is the slowest rung of its step (63 s plain, 42 s with R1), and its board is discarded. Any future change to the work count, or to the board, can flip it between routed and refused. This work order does not change it: `WORK` is the router's bound, and changing it would change which rungs route. It belongs in the FEEDBACK as a row.
