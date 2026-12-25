# AET-WO-2315 RESULTS: the table (predicted, measured, cause)

**The stop came first (WO §7, "two runs give different traces"),** so this table holds what was measured before it: S0, F1 and F1b at 100 µs in configuration (a), and X1. F2b and F3 ran after the stop, as ruled at 10:00Z: §"After the stop". B1 ((b)) was dropped by that ruling, and A1 and A2 wait for C0. Each cell they would fill says so. Every figure is read from `out/` and carries the host's 1-minute load. **S0, smoke, flush, t1 and t2 ran on loop source before `ca14d981`, which no commit holds:** before the log-flush switch, the tmpfs `q.resc` and the wall breakdown. F1 and F1b ran on `ca14d981`'s source, unchanged since. The host is Furnace, 20 threads, shared with the builders in WO §4. Every run went through `capped-run` (8 GiB, swap 0, 8,192 tasks; read back in `out/caps.log`) at nice 10, under the suite lock.

## The runs

| run | input | quantum | what | wall | load | result |
|---|---|---|---|---|---|---|
| smoke | `flight25` | 100 µs | 0.5 s; the byte schedule against the CLI's own `input.resc` | 6.4 s | 17 | **equal** (8,640 bytes before 12 s); replay ok |
| S0 | `flight25` | 100 µs | 13 s, the body kinematic (WO §2's frame check) | 723 s | 15–43 | **pass, no correction**: `ATTITUDE` +10.0° roll at 10 s, +9.8° pitch at 11 s, +21.5° yaw at 12 s (`out/runs/S0/telemetry.tsv`) |
| flush | `flight25` | 100 µs | 6.5 s, Renode's log flushed per line | 252 s | 29–32 | 0 late of 1,418 (S0, unflushed: 701 late of 818) |
| t1 / t2 | `flight25` | 100 µs | 2 s, flushed / unflushed | 65 / 62 s | 25–29 | traces identical to each other |
| F1 | `flight25` | 100 µs | 25 s, the flight as first written: **the defective run** (its input's mask, F-MASK; ruled 10:00Z) | 1,982 s | 20–37 | ran clean; **never lifted** (F-MASK, F-DELAY) |
| F1b | `flight25b` | 100 µs | 25 s, the input corrected (PREDICTIONS §8) | 1,486 s | 11–30 | **flew**: lift-off, hover, land, disarm |
| F2b | `flight25b` | 100 µs | 25 s, F1b again on cores 0–1, after the stop (10:00Z; PREDICTIONS §9) | 1,423 s | 10–20 | **identical to F1b**: trace, state, telemetry bytes and filtered Renode log |
| F3 | `flight25b` | 100 µs, then **10 µs from 14.0 to 16.0 s** | 16 s, the hover window on cores 0–5, after the stop (10:00Z; PREDICTIONS §9) | 1,351 s | 8–24 | the hover holds at 10 µs: 397 s of wall per virtual second; **identical to F1b to 14.0 s** (trace and filtered Renode log) |
| X1 | — | — | SITL: `waf configure --board sitl` offline in the pinned ArduPilot image | 1 min | — | **refused**: no C++ compiler (`out/sitl/configure.log`) |

## The flight (F1b; PREDICTIONS §8, graded; §3's first-version rows graded in §8)

| id | quantity | predicted | measured (F1b) | cause, where it failed |
|---|---|---|---|---|
| P3.1 | S0's signs and axes | match, p 0.8 | **match** | — |
| P3.2 | arm | 8.7–8.9 s | **8.814 s** (`COMMAND_ACK 400 0`) | — |
| P3.3 | GUIDED_NOGPS | accepted at 9.5 s | **9.514 s** | — |
| P8.1 | the motors leave arm idle | 10.80–10.95 s | **10.92 s** | — |
| P8.2 | lift-off | 11.3–11.9 s | **12.01 s** ✗ | *Inferred from the ramp, not read at source:* the spool's ramp from idle to the hover throttle took 1.09 s (0.025 at 11.0 s, 0.163 at 11.5 s, 0.429 at 12.0 s), against the 0.5 s `MOT_SPOOL_TIME` I took for the whole rise. In 4.7.2 the spool reaches full range at 0.5 s, then the vertical controller's own rise follows |
| P8.3 | the hover | 0.7–1.4 m, ±5°, p 0.55 | **yes**: 0.862–0.916 m from 14.5 to 18.5 s; roll and pitch within **0.027°** | — |
| P8.4 | the command at hover | mean 0.40–0.45 | **0.418–0.422** (the model's hover 0.4208) | — |
| P8.5 | touch-down | 20.6–21.8 s | **20.68 s** | — |
| P8.6 | disarm in LAND | 22.3–24.5 s | **24.25 s** (the motors to 0; heartbeat disarmed by 24.814 s) | — |
| P8.7 | horizontal drift | under 2 m | **not measured**: the state row has no horizontal position. Bound from the attitude: tilt ≤ 0.027° over the 8.67 s airborne gives at most 0.5·g·sin(0.027°)·8.67² ≈ 0.17 m | the loop's state row, my omission |
| P8.8 | A1 (motor 1 halved at 15.0 s) | as P3.8 | **not run** (the stop) | — |
| P3.9 | A2 (the +2 ms stop) | frames end, it never lifts | **not run**. Answered from F1b without it: DShot runs from 5.318 s to the run's end at 1,200 transfers a second; arm is at 8.81 s and lift-off at 12.01 s. A stop 2 ms after the first transfer precedes both | — |
| P2.3 | 100 µs against 10 µs | the same shape | **not run** (the stop) | — |

## Per configuration: 100 µs, (a) (F1b, with F1 beside it)

| id | quantity | predicted | measured | cause, where it failed |
|---|---|---|---|---|
| P1.1 | wall per virtual second: boot (0–5 s) | 7–14 s | **36.8 s** at load 20–23 (F1: 40.7 s at 27–29) ✗ | One monitor round trip a quantum costs 3.7 ms at boot. 95 % of wall is Renode's side of it (`renode_s`); the loop's log tail with the DCR/ARR monitor read (`tail_s`, partly Renode's side) costs 4.5 % and the model 0.07 %. I predicted from `2303`'s and `2304`'s probes on an idle Precision, not from a shared Furnace at load 20–30 |
| P1.2 | wall per virtual second: ground with DShot (5–12 s) | 20–35 s | **52.9 s** at load 19–27 (F1: 77 s at 27–37) ✗ | As P1.1, plus the DMA model's transfer lines and the 13 MB/s log (P2.6) |
| P1.3 | wall per virtual second: air (12–21 s) | 25–45 s | **70.2 s** at load 12–30 ✗ | As P1.2. The cost also **grows with virtual time at falling load**: Renode's own share rises from 50.7 s per virtual second (5–12 s) to 69.8 s (21–25 s, landed, load 11–14), and F1 shows the same rise. F-GROW: cause not known |
| P1.4 | the run's whole wall | 8–18 min | **24.8 min** (F1: 33.0 min) ✗ | P1.1–P1.3 |
| P1.5 | Renode's peak RSS (the process tree) | 650–900 MB | **840,524 KiB = 860.7 MB** (802‰ of 1 GiB); F1 761,112 KiB (726‰), S0 773,292 KiB. Spread on identical input: at 5 s F1b read 754,468 KiB and F1 679,724, 73 MiB apart, against C1's 1 GiB stop | — |
| P1.6 | Renode's RSS slope after 10 s | under 5 MiB per virtual second, flat | **+1.0 MiB per virtual second** from 10 to 25 s in F1b (824,828 → 840,524 KiB); F1 falls (719,480 → 687,384). Bounded, not flat. From 5 s: 4.2 MiB/s in F1b | — |
| P1.7 | the loop's peak RSS | under 64 MiB, flat | **4,136 KiB**, flat | — |
| P1.8 | the bridge's 1 GiB | not met | not met: the loop is 0.4 % of it | — |
| P1.9 | trace bytes: boot and ground | under 0.2 MB/s | **0.005–0.103 MB/s** | — |
| P1.10 | trace bytes: air | 1.2–2.0 MB/s | **0.69–0.90 MB/s** ✗ (low) | 27,700–37,100 sensor writes a second in the air, against my 60,000–70,000: a value is written only when it changes, and at 100 µs about half of the seven do not change in a quantum (the integers are µg, 10⁻⁴ deg/s and mPa) |
| P1.11 | trace bytes, the whole flight | 15–30 MB | **7,765,609 B** (the manifest; 380,732 events) ✗ (low) | P1.10 |
| P1.12 | air that fits in 256 MiB | 130–220 s | **about 300 s** (268,435,456 B less 1.14 MB of boot and ground, at 0.90 MB/s) ✗ (more) | P1.10 |
| P1.13 | R3 at 100 µs | no | **no**: 7.77 MB is 2.9 % of 256 MiB | — |

**10 µs** (P1.1–P1.13's middle column) and **(b)** (the right column): **not measured**, because of the stop. STOP.md §R1 and §R3 give labelled estimates instead.

## The loop's error and costs (100 µs)

| id | quantity | predicted | measured | cause, where it failed |
|---|---|---|---|---|
| P2.1 | a command seen late | 0 by construction; frames counted against DMA lines | **0 of 23,621** transfers in F1 and in F1b; transfers decoded = TIM1 DMA lines in the log (23,621 = 23,621). **Only with the log flushed per line**: S0, unflushed, read 701 of 818 late | **F-FLUSH**, a measured value the predictions did not state: Renode's `logFile` buffers unless its second argument is `true`. The prediction's "by construction" assumed the log was on disk when `RunFor` returned |
| P2.2 | a sensor a quantum late (the zero-order hold's worst step), in the air | accel ≤ 0.05 g, gyro ≤ 3 deg/s, pressure ≤ 2 mPa | accel **202 µg**, gyro **0.0021 deg/s**, pressure **161 mPa** ✗ | The pressure figure is the declared rest alternation's ±80 mPa flip (a 160 mPa step every 83.3 ms), which my metric counts; the motion's own part is under 1 mPa (a 0.6 m/s climb moves 0.06 mm in a quantum, 0.7 mPa). My metric's definition, not the loop |
| P2.4 | DShot transfers per virtual second | 1,100–1,700 | **1,200** (every second from 6 s to 25 s) | — |
| P2.5 | a DShot frame shorter than the quantum | about 26.7 µs, none missed | a transfer spans **26.48 µs** (`EN` to `end`); none missed (P2.1). The 8 frames that are not packets are the first two transfers at 5.318 and 5.319 s: all 76 words zero, before the firmware filled its buffer (2 × 4 motors) | — |
| P2.6 | Renode's log bytes per virtual second | 1.2–2.0 MB/s | **1.4 MB/s at boot; 12.87 MB/s with DShot** (269,194,172 B over 25 s) ✗ | With DShot on, the log is dominated by `Unhandled write` WARNINGs from the DMA and SPI models (each about 8,000 a second) beside the transfer lines and the two INFO lines a quantum. I counted only the INFO and transfer lines (`2303` F6) |
| P2.7 | the timer's wakes | not measured (no counter; `models/` fenced) | not measured, as stated | — |
| P2.8 | DMA lines against `4412`'s 145.85 s | the ground phase's wall against about 20 s per virtual second on CI | **52.9 s per virtual second** in the loop, against the CLI's own run of the same ELF at **10.9 s per virtual second** (`cap/cli12`: 130.5 s over 12 s with its start-up, load 22–31; stepped by its input timeline, not lock-step). Over the same 12 s, F1b took 554 s, 4.2× the CLI. In the DShot phase alone the ratio is 4.85× | the round trip (P1.1) |
| P2.9 | ngspice in the loop | no (`esc: none`) | no | — |
| P2.10 | the monitor protocol off the console | 0 sentinel misses, 0 split replies | **0 and 0** over every run. The console still carries 1,137,997 lines that are not the sentinel in F1b, among them the 81,995 `[ERROR] spi2: … SPI slave mode` lines of the log, which `logLevel 3 console` lets through | — |

## Determinism and the attacks (WO §5)

| id | quantity | predicted | measured | cause |
|---|---|---|---|---|
| P4.1 | two runs, byte-identical traces | yes, p 0.7 | **no: the stop.** F1 and F1b, with byte-identical input to 9.63 s, split at **8.137749890 s against 8.137748419 s** (event 19,900) | `out/determinism/F1-F1b.txt`, and STOP.md §1 |
| P4.2 | the trace replayed by `replay_dir` | ok, the same state hash | **ok** in every run: `replay_ok` true in each `summary.json` (S0, smoke, flush, t1, t2, F1, F1b), read at the stop; F2b and F3 too, after it | — |
| P4.3 | sensors that echo the setpoint | absent by construction; A1 is the proof | absent by construction (`physics.rs`: the sensors are a function of the body's state alone). **A1 not run** | — |
| P4.4 | a parameter whose only source is "it flew" | none | **none.** `model/params.tsv` was committed in `42ba5bcb`, before any run, and is unchanged since (`git log -- spike/2315/model/params.tsv`) | — |
| P4.5 | memory that grows with virtual time | sampled every virtual second; flat | sampled every 0.1 virtual second (`summary.json` `renode_rss_samples`, 250 a run): bounded (P1.6) | — |
| P4.6 | the likely stops | RSS p 0.15, traces p 0.3, spend p 0.1 | **traces differ** | — |

## After the stop: F2b and F3 (rulings 09:30Z and 10:00Z; PREDICTIONS §9, graded)

F2b and F3 ran on the loop at `8d72e0e9`: `ca14d981`'s source plus the `window=` option, which F2b does not give. They ran after the stop, under the 10:00Z ruling's 1.5 h. They are judged on outcome, as 09:30Z asks, and F2b on its trace as well (sample 4).

| id | quantity | predicted | measured | cause |
|---|---|---|---|---|
| P9.1 | F2b against F1b: the trace | identical, p 0.6 | **identical**. `trace_sha256` `76be2bdd…`, `state_hash` `4842d960…`, 380,732 events and `end_reads` equal. `trace.cbor`, `state.tsv` and `usart1.bin` byte-identical (`cmp`), and Renode's log identical once host lines and run paths are filtered (`out/determinism/F2b-F1b.txt`) | — |
| P9.2 | F2b's outcome | lift-off 12.00–12.05 s; hover 0.85–0.93 m; ≤ 0.05°; touch-down 20.6–20.8 s; disarm 24.1–24.4 s; 0 late; Renode 740–880 MB | **F1b's, exactly**, because `state.tsv` and `usart1.bin` are byte-identical: lift-off 12.01 s; hover 0.862–0.916 m; 0.027°; touch-down 20.68 s; disarm 24.25 s; 0 late of 23,621. Renode peak **854,388 KiB** (875 MB, 815‰ of 1 GiB), 1.6 % above F1b's 840,524 KiB for the same trace | the peak is host-side: same emulation, different resident memory |
| P9.3 | F2b's wall | 1,800–3,000 s | **1,423 s** ✗, faster than F1b's 1,486 s on three times the cores | *Inferred, not measured apart:* the load was lower (10–20 against 11–30), and Renode's work is about two busy threads (the CPU's and the monitor's), so two cores do not bind it. My prediction scaled with cores |
| — | `Thread has been woken up` | — | F1b 9 lines, F2b 12, at **no common instant**, with identical traces (`out/determinism/F2b-F1b.txt`) | the warning's host-thread races do not by themselves move the emulation |

**Sample 4, so n = 4 for the same input at 100 µs:** F1, F1b, S0 (to 9.0 s) and F2b. Only F1 split (at 8.14 s) from the others, so the share is 1 in 4.

**F3** ran `flight25b` at 100 µs to 14.0 s, then at 10 µs to 16.0 s, where it ended. It used cores 0–5, at load 8–24, and finished rc 0 in 1,351 s with `replay_ok`. Its trace is 7,759,333 B and 374,183 events, `trace_sha256` `09278909…`. Figures are from `out/runs/F3/` (`seconds.tsv`, `state.tsv`, `summary.json`), with F1b's same seconds beside them.

| id | quantity | predicted | measured | cause |
|---|---|---|---|---|
| P9.4 | F3's prefix to 14.0 s against F1b | identical, p 0.6 | **identical** ✓. `trace.cbor` is byte-identical to F1b's for its first 2,002,851 bytes, which run through the 14.000000000 s events. The first differing byte is the timestamp of the next event: 14.000010000 s in F3, the window's first 10 µs quantum, against 14.000100000 s in F1b. Renode's log, with the F2b filter, is identical for 671,235 lines and first differs at 14.0003900 s against 14.0003895 s, inside the window. `seconds.tsv` agrees too: trace bytes and writes equal F1b's at 13 and 14 s (`out/determinism/F3-F1b.txt`) | the window starts at 14.0 s, so the first difference is where it should be. F3 had 9 `woken up` lines before 14.0 s, at instants F1b does not share |
| P9.5 | wall per virtual second at 10 µs, in the hover | 270–700 s; the run 20–35 min | **397 s** ✓: 398.2 s for 14–15 s and 396.4 s for 15–16 s, at load 8–21. Renode's share of the window is 98.0 % (778.7 of 794.6 s). The run took 22.5 min ✓. F1b's same 2 s at 100 µs took 129.1 s (64.5 s each), so a tenth of the quantum costs **6.2×** per virtual second, not 10× (6.0× within F3 itself, against its own 13–14 s at 100 µs, 66.4 s): 3.97 ms a quantum at 10 µs against 6.45 ms at 100 µs in the air | each quantum is a monitor round trip, and its emulated share shrinks with the quantum. STOP §3 estimated the round trip alone at 2.6–6 ms, and 3.97 ms falls inside that range |
| P9.6 | trace at 10 µs | 3–8 MB per virtual second | **2.88 MB/s** ✗, just under: 3,048,159 B for 14–15 s and 2,708,418 B for 15–16 s. Sensor writes 134,929 and 123,696 a second, against F1b's 30,402 and 30,457 at 100 µs. R3 does not fire: 256 MiB holds about 93 s of air at this rate the writes, 124,000–135,000 a second, fall just under the 140,000–350,000 estimated: each of the 7 channels changes about every 5.4 quanta of 10 µs, at the slow end of the estimated 2–5 (F1b: every 2.3 quanta of 100 µs) |
| P9.7 | log at 10 µs | 22–25 MB per virtual second | **23.05 MB/s** ✓ (23,045,512 and 23,051,648 B) | — |
| P9.8 | zero-order-hold step at 10 µs, in the hover | accel ≤ 10 µg; gyro ≤ 3 × 10⁻⁴ deg/s; pressure from motion ≤ 0.1 mPa | accel **6 µg** (14–15 s) and **1 µg** (15–16 s) ✓; gyro **2 × 10⁻⁴ deg/s** in both seconds ✓. Pressure: the column reads 160 mPa, the rest flip (F-ZOH), the same as F1b's at 100 µs. It does not separate motion. The motion part is *derived, not measured*: ρg·\|v_z\|·Δt with \|v_z\| ≤ 0.197 m/s in the window (`state.tsv`) is ≤ **0.024 mPa**: **not measured**, since the column cannot separate it (F-ZOH), and a bound from the model's own physics cannot fail | the hold's step falls with the quantum for the inertial sensors (F1b at 100 µs: 6–64 µg, 16–17 × 10⁻⁴ deg/s) |
| P9.9 | outcome in the window | 0.85–0.93 m; roll and pitch within 0.05°; 0 late; Renode peak within ±5 % of F1b's | hover **0.872–0.916 m** from 14.5 to 16 s ✓ (F1b, same span: 0.872–0.916 m). Roll ≤ **0.013°**, pitch ≤ **0.023°** ✓ (F1b: 0.019°, 0.027°). **0 late** of 12,821 ✓. Renode peak **771,272 KiB** ✗, 8.2 % under F1b's 840,524 KiB | the peak is host-side: F3 sat about 60 MB under F1b from its first second (682,188 against 741,172 KiB at 1 s), long before the window. Over F1b, F2b and F3 the peak spans 790–875 MB (771,272–854,388 KiB) for the same emulation |
| — | the outcome, 10 µs against 100 µs | — | at 16.0 s: height 0.871908 against 0.871835 m (73 µm); roll −0.0027° against +0.0111°; pitch +0.0057° against +0.0247° | the quantum moves the hover by tens of micrometres and hundredths of a degree, inside every band above |
| — | `Thread has been woken up` | — | F3 15 lines, 9 of them before 14.0 s, at instants F1b does not share (F1b: 9 in 25 s) | — |

**Sample 5, so n = 5 for the same input at 100 µs, to 14.0 s for F3 and 9.0 s for S0.** F1 is still the only divergent run: 1 in 5. In F2b and F3, the `woken up` warnings moved and the trace did not.

## SITL (§5)

| quantity | predicted | measured |
|---|---|---|
| SITL in the pinned ArduPilot image, offline | refused, with the configure log | **refused.** `gcc`, `arm-none-eabi-g++` present; `g++`, `c++`, `clang++` absent. `waf configure --board sitl`: "Checking for 'g++' (C++ compiler): not found … could not configure a C++ compiler!" A compiler is a fetch beyond the pinned images (WO §2) |
