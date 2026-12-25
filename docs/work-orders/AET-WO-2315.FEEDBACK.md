# AET-WO-2315 FEEDBACK — slice C's flight spike (a record; it ends in a stop)

**Base:** `main` `2d9f8337` (#524). **Images (R4), read at kickoff:** `container/IMAGE` = `ghcr.io/clearforge-llc/aethelgard-tools@sha256:5072d92ffbb36a08554d6ea6cd97f66f71cfe1bd262f2dabd5ccb91d8994ea38`; `container/ARDUPILOT-IMAGE` = `ghcr.io/clearforge-llc/aethelgard-ardupilot@sha256:e1809b909b02c7fd01b593a65f32d191169a5027ef61ceeae8e74cc08117c2b6`. Every step ran on these digests.

**Builder:** `aetslc`, worktree `/scratch/forge/aethelgard-2315`, branch `wo/aet-2315-flight-spike`, no PR (WO §6). **Predictions:** `spike/2315/PREDICTIONS.md`, pushed at `42ba5bcb` before any run, with the physics table `spike/2315/model/params.tsv` in the same commit. The ordering, from commit times and run files (UTC):
- `42ba5bcb`, predictions and `params.tsv`: 07:11:28, **pushed**.
- `9572bca8`, addendum §7: 07:22:37, before the first loop run (smoke, 07:26:59).
- `ca14d981`, the loop: 07:50:35. F1 ran 07:50:40–08:23:49.
- F1b started at 08:25:58.
- `0482d55b`, addendum §8: 08:30:09, **while F1b was running**, before any of its output was read (its telemetry was decoded after it finished at 08:50:49).
- The stop was posted at 08:53Z.

**Neither addendum was pushed before its runs;** they reach the remote only with this record.

**After the stop was posted,** I ran one container that is not a flight run: X1, the SITL configure, 08:54Z, to show its refusal reason. I also ran the trace diffs and the telemetry re-decode. I disclose them for the architect to accept or not.

**After the 10:00Z ruling (1.5 h in all, under the suite lock),** four containers ran:
- the settings probe (`help emulation`), 10:50Z;
- the build of `8d72e0e9`, 14:13Z, 24 s;
- F2b, 16:08:41–16:32:50Z, 1,423 s;
- F3, 21:00:42–21:23Z, 1,351 s.

That is about 47 min of lock-held wall. The queue for the lock was the rest: F3 waited 4.5 h. `8d72e0e9` (PREDICTIONS §9) was committed before either run. One more container, a `tracediff` of F3 against F1b, was queued and withdrawn before it took the lock. The same comparison was made on the host instead, with `cmp` and `od` reading the trace bytes and a filtered diff of the logs (`out/determinism/F3-F1b.txt`).

**R4 at the stop:** main at `1d0a6d39` carries the same two digests (read through the API at the stop). No re-pin happened during the spike.

**Caps, read back (WO §2):** all 40 container runs (36 to the stop; then the settings probe, the build, F2b and F3) read `memory.max=8589934592 memory.swap.max=0 pids.max=8192` inside their scope (`spike/2315/out/caps.log`: each line has the run's load average and MemAvailable at start, and no start below 16 GiB). Every run was at nice 10, under `flock -o ~/.cache/aet-architect/full-suite.lock`, one at a time. F1 and F1b were pinned to cores 0–5. F2b was pinned to cores 0–1 and F3 to 0–5.

**Outcome:** a stop (WO §7, "two runs give different traces"), after the closed loop flew. The table is `spike/2315/RESULTS.md` and the stop is `spike/2315/STOP.md`.

## Findings

Each is finding · where · type · recommendation · decision.

| id | finding | where | type | recommendation | decision |
|---|---|---|---|---|---|
| F-DET | **Two runs give different traces.** F1 and F1b, with byte-identical input to 9.63 s (a prefix pair, not the same-input re-run), split at 8.137749890 s against 8.137748419 s. Renode's own timeline first differs at 8.1338385 s against 8.1338429 s (the firmware's SPI2 reconfiguration, 4.41 µs later). Before that, only host-thread lines (`Thread has been woken up 2 times`) differ. Up to 6.5 s, three runs agree. A third sample to 9.0 s (S0, another build) equals F1b in all 4,421 transfer ends: n = 3, one divergent. **After the stop:** F2b (the same-input re-run, sample 4) is identical to F1b, and F3 is identical to 14.0 s, with `woken up` warnings at instants F1b does not share: n = 5, one divergent (RESULTS P9.1, P9.4) | Renode 1.17.0 under lock-step; `out/determinism/F1-F1b.txt`; §7.1 row 1461 (`4412` §6 (3)) | **stop** | C0 (STOP §5) before any slice C build; re-tag row 1461 slice C | **ruled 10:00Z:** C0 next, row 1461 re-tagged slice C; C0 closes on 10 of 10 identical pairs under one setting |
| F-MASK | My flight script sent `SET_ATTITUDE_TARGET` with `type_mask 0b011`. ArduCopter takes all three body rates or none, otherwise `hold_position()` (`GCS_MAVLink_Copter.cpp`, `handle_message_set_attitude_target`), so F1 never climbed | `spike/2315/py/flight.py` (first version) | my defect | fixed: `0b111`, read at source | fixed before F1b. PREDICTIONS §8 committed first (`0482d55b`); F1 is kept as its evidence. **Ruled 10:00Z:** accepted as the flight's record; F1 stays in RESULTS as the defective run |
| F-DELAY | `ARMING_DELAY_SEC` 2.0 (`ArduCopter/config.h:45`) and the spool were missing from my flight predictions. The motors leave idle 2.1 s after the arm | PREDICTIONS §3 | a failed prediction | — | graded in §8 and RESULTS |
| F-FLUSH | Renode's `logFile @path` buffers. 701 of 818 DShot lines were read one or more quanta late (S0); with `logFile @path true`, 0 of 23,621 were (F1, F1b). The command's timing depended on log volume until the log was flushed per line | `loop/src/main.rs` `Renode::start` | a failed prediction (P2.1's "by construction"), posted at the time | any lock-step loop that reads Renode's log flushes it per line; C1 carries it | adopted in the loop before F1 |
| F-COST | Wall at 100 µs was 1.5–2.6× the predicted ranges' upper bounds (36.8 / 52.9 / 70.2 s per virtual second, against 7–14 / 20–35 / 25–45). 95 % of it is Renode's side of the per-quantum round trip: 3.7 ms a quantum at boot and 7 ms in the air, against 1.1 ms per 100 µs of virtual time for the CLI's own run of the same ELF. I predicted from idle-host probes | RESULTS P1.1–P1.4 | a failed prediction | a lock-step flight verdict costs about 25 min a flight on Furnace at 100 µs; the in-Renode route (STOP §2) is the lever. At 10 µs (F3): 397 s per virtual second, 3.97 ms a quantum (RESULTS P9.5) | recorded |
| F-GROW | Wall per virtual second **rises with virtual time at falling load**. Renode's share goes from 50.7 s (5–12 s) to 69.8 s (21–25 s, landed, load 11–14) in F1b, and F1 shows the same | `out/runs/F1b/seconds.tsv` | a measured value the predictions did not state (they had no slope for wall) | F3 rises too, at load 9–13 to 12 s and 21–24 after: 22.3, 42.0 and 58.6 s per virtual second for 0–5, 5–10 and 10–14 s, against F1b's 36.8, 51.6 and 67.3. C0 measures it over a longer run. Candidate causes, unverified: Renode's log file (synchronous, flushed per line, 270 MB by 25 s); something in Renode growing per `RunFor` | open |
| F-LOG | Renode's log was 12.87 MB per virtual second with DShot, against my 1.2–2.0. It is dominated by the DMA and SPI models' `Unhandled write` WARNINGs (about 8,000 a second each kind) | RESULTS P2.6 | a failed prediction | C2: keep the transfer lines and drop the WARNINGs (the DMA models are logged at `-1` for their transfer lines, so per-peripheral levels cannot separate them; a filter or a model-side change in `models/`) | open |
| F-ZOH | My zero-order-hold metric counts the barometer's declared ±80 mPa rest flip as a 160 mPa step, so pressure read 161 mPa against ≤ 2 mPa. The motion's own part is under 1 mPa | `loop/src/main.rs` (zoh) | my metric's defect | C1's metric subtracts the declared alternation. F3 reads the same 160 mPa at 10 µs, where the motion's part is at most 0.024 mPa (derived; RESULTS P9.8) | recorded; not changed after the runs (the source must stay what ran) |
| F-STATE | The loop's state row has no horizontal position, so P8.7 (drift) is bounded from the attitude (≤ 0.17 m), not measured | `loop/src/main.rs` `state_row` | my omission | add x and y in C1 | recorded |
| F-ARM12 | F1b flew with `arm12`'s parameters as written: `COMPASS_USE` 0, `FRAME_CLASS` 1, `FS_THR_ENABLE` 0, `INS_ACCOFFS_X` 0.001, and the accel-cal accept (241). §7 stops on "a parameter that exists for the twin's sake". The first three describe the airframe and how it is flown; the last two stand in for a bench calibration | `py/flight.py`; WO §0 (2) ("`arm12`'s input as the base") | a §7 condition that may be met | C1 declares `INS_ACCOFFS_X` and the accel-cal accept in the specification as calibration stand-ins, with their source, and a flight verdict names them | **ruled 10:00Z:** the first three are covered by the WO's naming of `arm12`; the calibration pair is accepted for this spike only |
| F-R1 | **R1 ruled (a) at 10:00Z, reversing 07:25Z's (b)(i).** The reason (STOP §2): northstar §3.1, "Aethelgard runs without Tviburi, on the stock twin"; a flight verdict whose physics lives in Tviburi can't be reached on the stock twin. B1 is dropped; `loop/src/bin/model.rs` and `model/LEDGER.md` stay as the unexercised stand-in | STOP §2 | a ruling | C1 builds the physics in `bridge/` | ruled |
| F-RUNNER | `sh/img.sh` takes the suite lock (`:20`) before its 16 GiB memory wait (`:21-23`), so it could hold the lock while it waits. It never waited in these runs: the lowest MemAvailable at a start was 37 GiB (`out/caps.log`). It logs a start line but no end line per container | `spike/2315/sh/img.sh:19-24` | a runner defect (the architect's review of `AET-WO-2316`) | wait for the floor first, then take the lock; log an end line. `2316`'s own runner does both | recorded; not changed here, because the runs used this script |
| F-PWM | The kickoff survey's "no `MOT_PWM_TYPE` default" was stale: main's `sentinel-03.defaults.parm` sets `MOT_PWM_TYPE 6`, embedded in the ELF, so DShot runs from boot (5.318 s) | the survey; `examples/` fixture | a correction (architect: "goes in the record") | — | recorded |
| F-FETCH | I ran `git fetch` in the shared `~/tviburi` clone | process | a process slip | read Tviburi through `git -C ~/tviburi show origin/main:<path>` | ruled 07:25Z: recorded, no harm; not repeated. This worktree's own git directory is `~/aethelgard/.git`, so main's pins were read through the API at the stop, not fetched |
| F-RUL13 | `BOOT_BOUNDS.rss_kib` is 1,048,576 (`crates/aethelgard-cli/src/renode.rs:242`), while `RUL-13`'s text was amended on 2026-11-23 to "Renode's resident cap is 1.5 GiB". The WO and this spike measure against the code's 1 GiB | `docs/architecture.md` `RUL-13` against the code | a document discrepancy | the steering text or the code, whichever was ruled last (outside this fence) | open: the architect |
| F-LOCK | The loop's lockfile resolves five versions that are not in the root `Cargo.lock`: `errno` 0.3.15, `rustix` 1.1.6, `const-oid` 0.10.3, `itoa` 1.0.19, `syn` 3.0.10. Each is in a committed lockfile at the base (`bridge/Cargo.lock`, `spike/2307/probe`, `spike/2309/census`, `spike/1211d/draw`), so WO §3's "not already in a committed `Cargo.lock` of this repository" is met, and the build was offline | `spike/2315/loop/Cargo.lock` | a check | — | recorded; not a stop |
| F-SPI | The stock SPI model logs `[ERROR] spi2: Attempted to set peripheral into SPI slave mode` on every IMU reconfiguration: 81,995 lines in F1b, which `logLevel 3 console` sends to the monitor's console | Renode's STM32H7 SPI | a twin-fidelity note | none here (the CLI's witness hooks I dropped only log; the model behaves the same with or without them) | recorded |
| F-SETUP | The loop's Renode setup is the CLI's own (`argv` captured from `/proc`), minus the witness hooks, the access logs, the devices' NOISY logging and the motion stimuli; the list is in `out/runs/F1b/setup.cmds`. The byte schedule equals the CLI's `input.resc` | `loop/src/main.rs` `setup` | a declared deviation | C1 drives Renode through the CLI's own setup code, not a re-parse of its argv | recorded |

## R2 (`INV-07`): the model is independent of the code under test

**How it is met:**
- **The equations** are textbook rigid-body mechanics, written from first principles in `loop/src/physics.rs`: Newton–Euler in FRD and NED, a quaternion exponential, a first-order rotor lag, thrust ∝ s², reaction torque ∝ thrust, linear drag, a rigid flat ground, and ISA pressure.
- **The parameters** are in `model/params.tsv`, each with a source. The airframe values are marked "from memory" (a 5-inch, 650 g quad), the constants are cited (g, ISA, the DShot range), and the sensor mapping comes from the specification (`examples/sentinel-03.json` U5's orientation) and the twin's declared rest alternation (`rest.tsv`).
- **When they were fixed:** committed in `42ba5bcb` before any run, and unchanged since (`git log -- spike/2315/model/params.tsv` shows one commit).
- **Nothing is read from ArduPilot's code, its parameters or its SITL frames, with one exception, declared:** the motor order and spin (`params.tsv` rows `motor1`–`motor4`: ArduPilot's QUAD X layout, from memory). That is the wiring between the firmware's outputs and the airframe, not physics, and a real airframe is wired to it the same way.
- **No value was tuned.** F1b flew on the frozen table. The one change between F1 and F1b was the flight script's mask (F-MASK), an input defect read at source, and no row of `params.tsv` changed.

**What would disprove it:**
- a row of `params.tsv` whose value matches an ArduPilot parameter or SITL frame file and has no other source;
- a commit that changes `params.tsv` after a run;
- a sensor value computed from anything but the body's state (for example, from the decoded commands or ArduPilot's telemetry);
- A1 (not run, the stop) showing no attitude response to a halved motor.

The independent check that remains open is A1.

## The reduction pass over the spike's files

1,314 lines of code: `loop/src` 4 files, `py` 2, `sh` 3. Constraint: **the Rust source must stay what produced F1 and F1b**, so no change to `loop/src/main.rs`, `physics.rs` or `bin/model.rs` after the runs. Candidates in them are listed, not applied.

| item | decision | why |
|---|---|---|
| `py/telemetry.py`: the unused `rows` | **removed** | dead. Re-running it on F1b gives a byte-identical `telemetry.txt` (checked) |
| `bin/model.rs`'s state row, which duplicates `main.rs`'s `state_row` | candidate, not applied | the fix is to move `state_row` into `physics.rs`, which changes the binaries after the runs |
| `main.rs`'s `a1=`, `a2` and `model=` paths, unexercised (A1, A2 and B1 were not run) | kept, marked unexercised here | they are WO §5's attacks and R1 (b)'s measurement, needed if C0 lets the spike resume. Unexercised code proves nothing, so none of it is cited as a result |
| `main.rs`'s `AET_LOG_FLUSH` switch | kept | it reproduces F-FLUSH |
| `main.rs`'s `check=` | kept | it is the smoke run's evidence that the byte schedule equals the CLI's |
| `sh/capture.sh` | kept | it captured the CLI's setup the loop reuses (`cap/cli12`) |
| `bin/tracediff.rs` | kept | F-DET's evidence |
| RESULTS, STOP, this file | read for repetition: the divergence's detail lives in STOP §1 and only its summary is here; the per-row figures live in RESULTS | — |

## Not done, because of the stop

At the stop: F2b (the second load), F3 (10 µs), B1 (R1 (b)), A1 (a motor halved), A2 (the +2 ms stop). STOP §2–§3 give labelled estimates for what they would have measured. **Resumed at 10:00Z:** F2b and F3 ran (RESULTS, §"After the stop"). B1 was dropped, since R1 is (a). A1 and A2 wait for C0 (`AET-WO-2316`). The kit is kept in `~/.cache/aet-2315/` (CLI, bridge, ELF, captured setup, runs).

## Stop

STOPPED on WO §7, "two runs give different traces" (F-DET). The closed loop flew first (F1b). Questions are in STOP §6: the next work order (C0), R1 (a), `arm12`'s parameters, whether to resume the unrun runs, and F1's input fix. Push is the branch as a record, with no PR; the architect rules.

**After the rulings:** F2b and F3 ran within the 10:00Z ruling's 1.5 h. STOP §8 holds the conclusion asked for at 09:30Z: a flight in the twin can be gated today on an outcome envelope, not on a byte-identical trace, unless the cause is removed. The cause sits inside Renode and is not identified. A run costs 1,486 s, 95 % of it the monitor round trip. C0 is `AET-WO-2316`. This record is pushed as the branch, with no PR.
