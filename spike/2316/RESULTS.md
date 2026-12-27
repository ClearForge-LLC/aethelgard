# AET-WO-2316 RESULTS: predicted, measured, cause

Every run is `flight25b` at 100 µs, mode (a), from 2315's CLI capture `cli12/2`, with the loop built from `d62ad887` plus `loop.patch` (`out/binaries.txt`). Runs are 10 s unless marked. The host is Furnace, shared with other builders, and every run went through `capped-run` (8 GiB, swap 0, 8,192 tasks, read back in `out/caps.log`) at nice 10 under the suite lock. Per-run files are in `out/runs/<setting>/<run>/`. Files kept only in scratch (`trace.cbor`, `state.tsv`, `renode.log`, `usart1.bin`) are named with their sha256 in `out/digests.txt`. The tally of every run started is `out/tally.tsv`: 18 runs, none killed, none errored.

## The runs

| setting | what | runs | batches | `cd94775a` | `1427ae02` (F1b's) | verdict |
|---|---|---|---|---|---|---|
| base | today's settings, cores 0–5 | 11 (r01–r11) | 3 | 7 | 4 | **power holds** (4 ≥ 3) |
| S1 | `emulation SetGlobalSerialExecution true; machine SetSerialExecution true`, read back `True` in each run | 3 | 1 | 1 (r03) | 2 (r01, r02) | **out**: r03 differs |
| S2 | `cpu PerformanceInMips`, read back `0x64` | 0 | — | — | — | **in effect in the baseline**, so not run |
| S3′ | Renode on host core 0 (`CPUS=0`; ruled 15:10Z), affinity `0` read on r01's Renode | 3 | 1 | 2 (r01, r02) | 1 (r03) | **out**: r03 differs |
| S4 | the next Renode pin | 0 | — | — | — | **not run** (ruled 15:10Z) |
| grow | F-GROW: one 25 s run, today's settings | 1 | 1 | — | 1 (`76be2bdd`, F1b's whole trace) | — |
| smokes | 0.5 s each of base, s1 and s2 (step 0 item 5), not counted | 3 | step 0 | — | — | `replay_ok` in each; setup and read-backs checked (`out/step0.txt`, `out/smoke/`) |

**Every run lands on one of two traces to 10 s, byte for byte,** whatever the setting:
- `cd94775a…` / `4d25995a…`: 10 runs;
- `1427ae02…` / `b90c2745…`: 8 runs, counting the 25 s run, whose first 10 s are this class.

They split at event 19,900, a DShot transfer end on `m1`: **8,137,749,890 ns against 8,137,748,419 ns**, 1,471 ns apart (`out/classes.txt`).
- **The `1427ae02` class is F1b's branch:** a byte prefix of F1b's trace, `usart1.bin` and `state.tsv` (`out/compare.txt`).
- **The `cd94775a` class is F1's branch:** `tracediff` against F1 is identical through event 27,741 and first differs at 9.6348 s, where F1's input changes (F-MASK, `spike/2315`).

So 2315's F1/F1b split is the same two-way choice, seen again in every setting.

**S1's and S3′'s "1 of 3" are where a batch stopped, not rates:** a setting is out at its first differing run (WO §3). The rate is the baseline's, 4 of 11 (p ≈ 0.36). The pooled figures are counts, not a rate, because S1 and S3′ stop at their first change: 10 against 8 over 2316's 18 runs, and 11 against 12 with 2315's five (F1 on one branch; F1b, F2b, S0 and F3 on the other), which share the input up to the split.

## The baseline (PREDICTIONS §1)

| id | predicted | measured | cause |
|---|---|---|---|
| P1.1 | 1–4 outside the largest class; fewer than 3 (the power stop) p 0.6 | **4** ✓ for the range; the power stop **did not fire** ✗ | the branch is close to even, not rare (above) |
| P1.2 | one large class and 1–3 small ones, p 0.6 | **two classes, 7 and 4** ✓ | — |
| P1.3 | every first difference after the first transfer end (5.318 s), p 0.8 | ✓: all at event 19,900, 8.137 s | — |
| P1.4 | a DShot transfer end shifted by about 1,471 ns, p 0.7 | ✓: exactly 1,471 ns | — |
| P1.5 | `end_reads` differ between runs whose traces agree, p 0.5 | **no** ✗. ExecutedInstructions is 338,484,186 in every `cd94775a` run and 338,462,660 in every `1427ae02` run. Its partition is the traces' | the branch accounts for the whole count difference to 10 s |
| P1.6 | the filtered Renode log differs before the trace, p 0.7 | ✓: every `1427ae02` run first differs from r01 at log line 258,831, the firmware's SPI2 reconfiguration, **8.133838510 s against 8.133842920 s** (4.41 µs), 3.9 ms before the trace. The 7 `cd94775a` runs' filtered logs are identical to each other | the same instant as 2315's F1/F1b (`spike/2315/STOP.md` §1) |
| P1.7 | `replay_ok` true in every run, p 0.95 | ✓ in all 18 | — |
| P1.8 | landmarks: first transfer end 5,318,301,842 ns and the arm at 8.814 s ± 1 ms, p 0.9 | first transfer end **5,318,301,842 ns in all 18** ✓. **The arm is not measured here.** 2315 read it from telemetry decoded in the ArduPilot image, and no 2316 run decoded telemetry. For the `1427ae02` class it is F1b's by byte identity: `usart1.bin` is a prefix of F1b's, past the arm. For the `cd94775a` class it is not shown | — |
| P1.9 | woken lines per run 0–8, median 2–4 | 0–6, median 2 ✓ | — |
| P1.10 | a woken line within 10 ms before a split, p 0.2 | **none** ✓. The nearest is 195 ms before (r03 at 7.939 s, which did not split), and two `1427ae02` runs had no lines at all | the warning does not mark the branch |
| P1.11 | the largest class is F1b's prefix, p 0.7 | ✗: the largest is F1's | — |

## The settings (PREDICTIONS §2)

| id | predicted | measured |
|---|---|---|
| P2.1 | S1 reaches 11 identical runs: 0.15 | **no** ✓ (r03 differs) |
| P2.2 | S2 reads 100, so it is in effect and not run: 0.9 | ✓: `0x00000064` (`out/smoke/s2/setup.out`) |
| P2.3 | S3′ reaches 11 identical runs: 0.2 | **no** ✓ (r03 differs) |
| P2.4 | S4: 0.15 | not run (ruled) |
| P2.5 | no setting tried closes: 0.6 | ✓ |
| P2.6 | S1's first run identical to the baseline's largest class, p 0.6 | ✗: S1's r01 is the other class. It equals base r04 by `trace_sha256` and `state_hash`, and so the largest class to event 19,899 (`out/compare.txt`). The landmarks are unmoved |
| P2.7 | S1's read-back prints `True`: 0.8 | ✓ in all three runs (`out/runs/s1/*/setup.out`) |

**Adversarial (WO §6):**
- **The comparator** passed its plants: F1/F1b at 19,900, t1/t2 identical, the flipped byte found (`out/step0.txt`).
- **Each setting was applied.**
  - S1 read back `True` in every run.
  - S3′ was read on r01's Renode, pid 3,731,955: `taskset -pc` gives `0`, and all 12 thread lines read `Cpus_allowed_list: 0` (`out/s3p/affinity.txt`). The listing counted 13 threads against 12 status lines; *inferred, not checked:* one thread ended between the two reads. r02 and r03 ran in the same pinned container (`cpus=0` in `out/caps.log`). The loop shared core 0 with Renode.
- **No setting tried moved the firmware:** S1's and S3′'s runs equal a baseline class byte for byte.
- **S3′'s and grow's captures** are links to `cli12/2`, not `setting.sh` copies, because neither adds a monitor line. Their `setup.cmds` equal base's once paths are normalised.
- **Host conditions:** the baseline spans 3 batches at load 8–15 and MemAvailable 40–43 GiB.

## Wall, F-GROW and memory (PREDICTIONS §3)

| id | predicted | measured |
|---|---|---|
| P3.1 | baseline 0–5 s: 20–45 s per virtual second | 19.2–30.7 ✗ (r04 under the range) |
| P3.2 | baseline 5–10 s: 40–65 | 34.4–47.8 ✗ (4 of 11 under) |
| P3.3 | a 10 s run's whole wall: 300–650 s | 280–383 s ✗ (3 under) |
| P3.4 | S1 within ±15 % of the baseline | 287–349 s against a mean of 325 ✓ |
| P3.5 | S3′ 1.3–2.5× slower, 600–1,500 s | **397–405 s, 1.24×** ✗. Also the steadiest setting: 0–5 s at 33.1–33.3 in all three runs |
| P3.6 | Renode's share 0.94–0.98 | over 5–10 s, 0.942–0.964 in every run ✓. Outside it elsewhere: 0.99 over 0–5 s, and 0.93 after 15 s in the 25 s run ✗ |
| P3.7 | slope over 5–10 s +1 to +5 s per virtual second per second | −0.3 to +4.1; 9 of 11 in range ✗ (one-second differences are noisy) |
| P3.8 | the 25 s run rises the whole way, 20–25 s at 1.2–1.7× the 5–10 s figure | 27.7, 47.3, 58.1, 61.7, 79.5 ✓; 1.68× ✓, at load 7–17 |
| P3.9 | the 25 s run's `trace_sha256` equals F1b's, p 0.6 | ✓ `76be2bdd…`, and `state.tsv` identical |
| P3.10 | Renode's peak 720–870 MiB; the 25 s run 790–880 MiB | 723–834 MiB ✓; the 25 s run 831 MiB ✓ |

**F-GROW stays open:** wall per virtual second rises 2.9× over 25 s at flat load. The cause is not identified here.

## Spend and size (PREDICTIONS §4)

| id | predicted | measured |
|---|---|---|
| P4.1 | 3.5–7 h if the power held | **2.0 h** (7,285 s, 7 containers) ✗: the settings went out early |
| P4.2 | 20–35 runs plus the 25 s run; 0 killed | 17 + the 25 s run ✗; 0 killed ✓ |
| P4.3 | 7–11 batches | 6, plus step 0's container ✗ |
| P4.4 | 140–260 lines of 500 | 214 (eight scripts, 171 lines, and the 43-line patch) ✓ |
| P4.5 | 2–4 GB in the cache | 1.8 GB ✗ |

## The commands behind the claims

On the record branch, from `spike/2316/`:
- **The classes:** `awk -F'\t' 'NR>1{print substr($9,1,8)}' out/tally.tsv | sort | uniq -c`.
- **The flight outcome** (lift-off is the first row with h > 0.01 m; hover is 14.5–18.5 s; touch-down is the first ground contact more than 1 s after lift-off): `awk -F'\t' 'NR>1{t=$1/1e9; if(!lo && $2>0.01){lo=t} if(t>=14.5&&t<=18.5){if(mn==""||$2<mn)mn=$2; if($2>mx)mx=$2; r=($4<0?-$4:$4); p=($5<0?-$5:$5); if(r>ra)ra=r; if(p>pa)pa=p} if(lo && t>lo+1 && $15==1 && !td){td=t}} END{print lo, mn, mx, ra, pa, td}' state.tsv` on the Furnace copy.
- **Wall per virtual second over a span** (here 5–10 s, with Renode's share): `awk -F'\t' 'NR>1{w[$1]=$2; r[$1]=$3} END{print (w[10]-w[5])/5, (r[10]-r[5])/(w[10]-w[5])}' out/runs/base/r01/seconds.tsv`.
- **Replay and `end_reads`:** `jq -r '.replay_ok, .end_reads' out/runs/*/*/summary.json`.
- **The woken instants:** `cat out/runs/*/*/woken.txt`.

On Furnace, from `~/.cache/aet-2316/` (each file is named with its sha256 in `out/digests.txt`):
- **The split instant:** `od -A n -t u1 -j 299267 -N 8 runs/base/r01/trace/trace.cbor`, which reads m1's 8-byte big-endian timestamp.
- **The log's first difference:** `grep -v -e 'Including script' -e 'Machine paused' -e 'Machine resumed' -e 'Thread has been woken up' runs/base/r01/renode.log`, with the run path replaced by `RUN/`, then `cmp` against the same for r04.
- **`tracediff`:** `/scratch/forge/aethelgard-2316-loop/target/aet2316/release/tracediff runs/base/r01/trace plants/F1/trace`, with the sha256 from `out/binaries.txt`.

**The 2315 files that `out/compare.txt` reads:**

| file | sha256 |
|---|---|
| `~/.cache/aet-2316/plants/F1/trace/trace.cbor` | `917f64f6ad22b6182dada1da7edcf58038c3faaca35300bdc87a99e1ca3ae654` |
| `~/.cache/aet-2316/plants/F1b/trace/trace.cbor` | `76be2bdd10f27cdfb85b42734367481068291b263d88a91e6ee4ebe7517039ac` |
| `~/.cache/aet-2315/runs/F1/usart1.bin` | `a23e2ce4168cdbb9cf7ba61985b2ff865bb3446af31869cc94106e9521f76ab8` |
| `~/.cache/aet-2315/runs/F1b/usart1.bin` | `d320284f2a2ec66cf93d7e382186ff021bba60cd81ae506999c661e1e0a35d28` |
| `~/.cache/aet-2315/runs/F1/state.tsv` | `976ac08c06c2b8a0ee0250f4ad1ba9e9854f37189491ca90577de548c851c8d9` |
| `~/.cache/aet-2315/runs/F1b/state.tsv` | `14bd837a94159a5f07998b76c2f08358a3366cd224a9afd3dc69e910de9042db` |

## The 25 s measurement asked at 16:55Z (`sh/branch.sh`, after the stop)

The aim was a 25 s run on the `cd94775a` branch, with a start on the other branch stopped at the SPI2 instant (8.133842920 s). **No start took `cd94775a`:** 0 of 4. These runs are not in `out/tally.tsv`, because `branch.sh` writes none; they are listed here.

| run | branch at SPI2 | what | wall | load at start |
|---|---|---|---|---|
| cdb r01 | 1427ae02 | **ran 25 s by a script slip:** the stop check kept the stamp's closing bracket, so it never matched. Byte-identical to F1b (`76be2bdd…`): first transfer 5,318,301,842 ns, 0 late, `replay_ok`. Lift-off at 12.18 s by the 1 cm measure (F1b the same), hover 0.862–0.916 m, ≤ 0.019° and ≤ 0.027°, touch-down 20.68 s | 566 s | 8.1 |
| cdb r02 | 1427ae02 | stopped at 8.13 s | 84 s to 8 s | 16.6 |
| cdb r03 | 1427ae02 | stopped at 8.13 s | 89 s to 8 s | 16.6 |
| cdb r04 | 1427ae02 | stopped at 8.13 s | 98 s to 8 s | 16.6 |

- **The long run's checks** (landmarks, 0 late, `replay_ok`) hold on `1427ae02` in every 25 s run: F1b, F2b, grow and cdb r01. On `cd94775a` they were not yet measured; the next section measures them.
- **Against the baseline's rate,** 4 starts in a row on `1427ae02` had a probability of 0.36⁴ ≈ 1.7 %.
- **A hint, not a finding:** these runs were fast (cdb r01's 25 s took 566 s, against grow's 1,372 s), and in the baseline the three fastest runs (r04, r09, r10, 280–282 s) all took `1427ae02`. Whether host speed chooses the branch is not measured.
- **Spend:** 872 s lock-held in 2 containers. A third (r05–r08) waited 69 min for the lock and was withdrawn before it started, so the report would not wait on the queue.

## The throttled starts asked at 23:55Z (E-cores, as ruled at 01:00Z)

- **Podman can't throttle here** (`out/kit/cpuprobe.out`, under the lock and through `capped-run`): `--cpus 1` and `--cpu-quota 50000` are accepted (rc 0), but the container's scope has no `cpu.max`. `capped-run` runs podman with `--cgroups=disabled`, and `app.slice` delegates only `memory pids`, so no limit applies.
- **Level 1 ran instead:** `CPUS=8-19`, the twelve E-cores. Affinity read back in the container: `Cpus_allowed_list: 8-19` (`out/kit/e12.out`). Its first start, e12 r01, took `cd94775a`, so `branch.sh` ran it to 25 s and stopped. Level 2 (`CPUS=8-9`) was not needed.
- **The branch, from the trace:** m1 is at 8,137,749,890 ns (`od` at 299267), and base r01's 10 s `cd94775a` trace is a byte prefix of e12 r01's (`tracediff`: "one is a prefix of the other").

**The long run's checks on both branches** (n = 1 on `cd94775a`; the four 25 s runs on `1427ae02` are byte-identical to one another, so a further split after 10 s on `cd94775a` is untested). Graded against 2315's P9.2 bands where they exist:

| check | `1427ae02` (grow r01, = F1b) | `cd94775a` (e12 r01) |
|---|---|---|
| trace_sha256 | `76be2bdd…`, 380,732 events | `d19fe195…`, 381,203 events |
| first transfer | 5,318,301,842 ns | 5,318,301,842 ns |
| late transfers | 0 | 0 |
| `replay_ok` | true | true |
| lift-off (1 cm measure; not 2315's definition, so not graded on P9.2) | 12.18 s | 12.18 s, same |
| hover, 14.5–18.5 s (P9.2: 0.85–0.93 m) | 0.862–0.916 m | 0.862–0.916 m ✓ |
| max roll, pitch in the hover (P9.2: within 0.05°) | 0.019°, 0.027° | 0.027°, 0.032° ✓ |
| touch-down (P9.2: 20.6–20.8 s) | 20.68 s | 20.69 s ✓ |
| `end_reads` | [135302412, 1021436672, 133] | [135302412, 1021623208, 133] |

- **Where the flights differ:** `state.tsv` first differs at 10.92 s (line 1093). The largest height difference is 0.3 mm, at 20.26 s.
- **The arm** is not among these checks; it is not decoded on `cd94775a` (F-ARM).
- **The throttle did not throttle.** e12 r01 ran 16.1 s of wall per virtual second over 5–10 s (530 s to 25 s, load at start 0.95). That is faster than cdb r01 on P-cores (18.0 s, 566 s, load 8.1) and grow unpinned (47.3 s, 1,371 s). Pinning to a subset of cores and host load are confounded here: no unpinned low-load run exists. So which one set the speed is not measured.
- **So the selector was not tested.** One start on `cd94775a` is the base-rate outcome (p ≈ 0.64), and nothing was slowed; the branch was reached by chance, not by throttle. Speed does not separate the branches in the data held: s1 r03 took `cd94775a` at 207 s to 8 s and base r05 took `1427ae02` at 255 s; e12 r01 took `cd94775a` at 93 s and the cdb starts took `1427ae02` at 84–102 s. What selects the branch is not identified.
- **Deviation from the 01:00Z wording:** the probe's "no throttle" was read from the absent `cpu.max` (and `nproc` 20), not from wall time per virtual second. Of the 8 starts allowed, 1 ran; level 2 (`CPUS=8-9`) was not run.
- **Spend:** 535 s lock-held, 1 container, plus the probe (under 1 s).
