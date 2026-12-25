# AET-WO-2315 STOP: the closed loop flies; two runs give different traces

**The stop (WO §7, "two runs give different traces").** The closed loop works: unmodified ArduPilot Copter-4.7.2 flew Sentinel-03 in the twin in virtual time, with motors to physics to sensors. It armed, lifted off at 12.01 s, held 0.86–0.92 m within 0.027° of level, landed and disarmed (RESULTS, F1b). But Renode did not produce the same virtual timeline twice from the same input, so `INV-04` does not hold for the loop. The evidence is a prefix comparison, not WO §5's same-input re-run (F2b was not run): three runs share byte-identical input to 9.0 s, and one of them diverges inside it. The remaining runs (F2b, F3 at 10 µs, B1, A1, A2) were not started. What they would have measured is estimated below, labelled as estimates.

## 1. The divergence

- **The pair.** F1 and F1b ran the same loop binary, ELF, tool copy, setup and parameters. Their input is byte-identical before 9.63 s: 107 frames, checked. The two inputs differ only after that, where F1b's corrected climb begins.
- **The traces** agree for 19,899 events and split at event 19,900, a DShot transfer's end: **8,137,749,890 ns in F1 against 8,137,748,419 ns in F1b**, 1,471 ns apart. Before 9.63 s, 1,470 of 5,177 transfer ends differ, in steps of 1,471 ns (`out/determinism/F1-F1b.txt`).
- **Renode's own log,** with the host-side lines removed (`Including script`, `Machine paused/resumed`, `Thread has been woken up`), first differs at **8.1338385 s against 8.1338429 s**. There the firmware reconfigures SPI2 (`[ERROR] spi2: Attempted to set peripheral into SPI slave mode`), 4.41 µs later in F1b. The emulated CPU reached the same code at a different virtual instant.
- **Before that, only host-side lines differ.** `[WARNING] Thread has been woken up 2 times, verify your condition` appears at different virtual instants in the two runs before the split: in F1b alone at 0.9488 s and 2.8984 s, and in F1 alone at 5.8231, 6.4124, 7.0147 and 8.0219 s. That warning comes from a Renode host thread, so it depends on the host's scheduling. These lines alone do not shift the timeline: the traces stay identical through the first five of them. They show that host timing reaches Renode's run, not where it lands. The mechanism is not identified.
- **A third sample (S0).** S0 has the same input and setup to 9.0 s. It ran an earlier build (unflushed log, so its DCR/ARR monitor reads fell in other quanta) with the body kinematic, which is the same as F1's until 9.0 s. Its 4,421 transfer ends before 9.0 s equal **F1b's in all 4,421** and differ from F1's in 850. F1 is the outlier, and the monitor reads look inert. n = 3, one divergent.
- **Other pairs agree.** F1, F1b and the 6.5 s `flush` run are identical up to 6.5 s (1,418 transfers), and `t1`/`t2` (2 s) are identical. The divergence is intermittent, as `4412` §6 (3) found: 1 of 20 DShot runs on the stock models and 6 of 23 on ours, on the CLI's own path (corrected at the 10:15Z ruling; this line first said "5 of 19", which was my misreading; `AET-WO-2316`'s FEEDBACK carries the correction too). This spike adds that it happens **under lock-step**, and that once it happens it shifts every later DShot transfer.
- **Not the loop.** Every input the loop gives Renode is a function of virtual time and the trace alone. The quantum lines are a constant `include`; the byte schedule equals the CLI's (`smoke`); the DCR and ARR reads come only in quanta with transfers. Nothing the loop reads from the host (`/proc`, the wall clock for `seconds.tsv`) is written back. The first difference is inside Renode, 3.9 ms before any trace event differs.

**What it means for slice C.** A flight verdict needs a run that can be re-run (`INV-04`). Under lock-step every quantum is a pause and a resume, so there are 10,000 chances a second for a host-thread race to land. *That is a hypothesis, not measured here:* `4412` saw the divergence in the CLI's own runs too, so lock-step is not shown to make it more frequent. Either way, a loop built on today's Renode pin would pass or fail by chance. §7.1 row 1461 ("Renode re-simulation is not bit-stable", `4412` §6 (3)) is tagged *after P4* and given to Tviburi or the next Renode pin. **This stop asks for it to become slice C's first work order** (§5, C0).

## 2. R1: the model's home

| | (a) `bridge/`-shaped | (b) Tviburi-shaped (ruled (i)) |
|---|---|---|
| built | `loop/src/main.rs` with `loop/src/physics.rs` in-process | `loop/src/bin/model.rs`: the same physics as its own executable, pinned by sha256 and checked by the loop before start; `model/LEDGER.md` |
| measured | F1b: model 0.98 s of 1,486 s wall (0.066 %); loop 4,136 KiB | **not run (B1, the stop)** |
| wall, estimated | — | (a) + one pipe round trip a quantum: 10–40 µs × 10,000 a second = 0.1–0.4 s per virtual second, under 1 % of 70 s. *An estimate, not a measurement* |
| RSS | the loop 4 MiB | the loop plus the model, under 10 MiB (estimate) |
| trace bytes | 7,765,609 B (F1b) | identical by construction: the reply carries the same integers and f64 bits |
| without Tviburi | Aethelgard flies on its own | Aethelgard cannot fly without Tviburi's model present |
| `INV-08` | the physics is Aethelgard's data: an airframe in the specification, parameters with sources. Adding a family or ecosystem touches neither | a re-pin of Tviburi's model moves flight verdicts; that is declared (the hash is in the verdict), but it is a move |
| the in-Renode route | — | **not built**: §3 (`RUL-12`) puts the loop and the model in Rust. What it leaves unmeasured is Renode-clock stepping with no per-quantum monitor round trip. Estimate (PREDICTIONS §7, labelled): 9–25 s per virtual second, independent of the quantum |

**Ruled (a), architect, bus 2026-12-25 10:00Z, reversing the 07:25Z ruling (b)(i).** The 07:25Z ruling defined (b) as the Rust model packaged as Tviburi would ship it, and leaned to measuring it. At 10:00Z: "R1 is (a) … Your §2 argument decides it … A flight verdict whose physics lives in Tviburi can't be reached on the stock twin. The seam stays where §3.1 puts it: Tviburi may ship a richer model later, pinned by hash as one declared step." So B1 is dropped, and `bin/model.rs` stays unexercised.

**The proposal, as written before the ruling: (a).** The cost does not decide it: the model is 0.07 % of the wall either way, and the round trip to Renode is 95 %. What decides it is northstar §3.1: "Aethelgard runs without Tviburi, on the stock twin, and its verdict says so". A flight verdict whose physics lives in Tviburi could not be reached on the stock twin. Under (a) Tviburi can still ship a richer model later, pinned by hash as one declared step. The seam stays where §3.1 puts it, and nothing in (a) blocks it.

**The cost that would decide slice C is not the model's home but the round trip.** Measured: 3.7 ms a quantum at boot and 7 ms in the air, against 1.1 ms per 100 µs of virtual time for the CLI's own run of the same ELF (stepped by its input timeline, with its start-up included). The in-Renode route avoids it, and it is the only route estimated under 25 s per virtual second. That route is C#, so it needs a ruling on `RUL-12`. It is named here, not proposed.

## 3. R2 and R3

- **R2 (`INV-07`):** FEEDBACK §R2 states how the model is independent and what would disprove it. In short:
  - every parameter was committed before any run (`42ba5bcb`) with its source, and none has changed since;
  - nothing is read from ArduPilot's code, parameters or SITL frames, with one declared exception: the motor order and spin (`params.tsv` motor rows, ArduPilot's QUAD X from memory), which is the wiring, not the physics.
- **R3 at 100 µs: does not fire.** The 25 s flight is 7.77 MB, 2.9 % of 256 MiB, and about 300 s of air would fit.
- **R3 at 10 µs: not measured (F3, the stop).** *Estimate, labelled:* the air's sensor writes rise from about 32,000 a second to 140,000–350,000 (a value changes every 2–5 quanta of 10 µs rather than every 2 of 100 µs), or 3–8 MB/s. That fits 32–90 s of air in 256 MiB. This flight's 8.7 s of air would be 30–75 MB, so R3 would not fire for it.
- **The 10 µs wall, extrapolated:** today's 3.7–7 ms a quantum includes about 1.1 ms of emulation per 100 µs (the CLI's own run), which shrinks tenfold at 10 µs. Without it, the round trip alone is 2.6–6 ms. So 10 µs costs 270–700 s per virtual second, and the 25 s flight takes 1.9–4.9 h. That passes the 2 h spend, so F3 would have been cut to a window (PREDICTIONS §8).

## 4. SITL: refused, with its reason

- **Refused.** The pinned ArduPilot image (`e1809b90…`) has `gcc` and the Arm cross `g++`, but no native C++ compiler. `waf configure --board sitl`, offline in the image, stops at "could not configure a C++ compiler!" (`out/sitl/configure.log`). A compiler would be a fetch beyond the pinned images (WO §2).
- **What SITL would carry, and what it can't (`:1420`).** It carries flight behaviour: ArduPilot's controllers against SITL's own frame physics. It runs no H7 code, so it carries no silicon: no DMA, no DShot timing, no SPI or I²C, no clock tree. Those are what the twin judges.
- **Under `INV-07`:** SITL's physics ships in the same tree as the firmware under test (`libraries/SITL/`, in `/opt/ardupilot`). A gate whose expected flight came from SITL's frames would be computed from the artifact's own source, so SITL can be a comparison and never a gate's oracle.

## 5. Staging proposal for slice C's build work orders

Slice C (roadmap §5: "physics in virtual time, motors back to sensors, lock-step's DShot stop and its costs (`2304b` D1). A spike, then a build"; exit clause 4) takes three §7.1 rows: 1274, 1275 and 1420. This stop adds row 1461 as a prerequisite.

| WO | scope | §7.1 rows closed, by their text | fence | size | stops it keeps | beside |
|---|---|---|---|---|---|---|
| **C0** (a spike) | Make lock-step re-run stable, or show it can't be on this Renode pin. Measure divergence over N ≥ 10 pairs of 10 s runs from one input. Then try, one at a time: Renode's serial execution, a fixed CPU performance figure, a single emulation thread, and the next pin (`1605`'s line). Also F-GROW (wall rising with virtual time) | row 1461: "**Renode re-simulation is not bit-stable.** … A DShot foreign run names the instruction count and the end PC `not_rerun_stable` …" (re-tagged slice C if ruled). It closes the row only if a setting makes 10 of 10 pairs identical | `spike/` and its FEEDBACK; reads Tviburi | about 20 runs of 10 s at 100 µs: 6–10 h of compute under the suite lock, under 500 lines | two runs differ under every setting tried (then the owner rules on `INV-04` for lock-step: re-run against replay); RSS cap; a Renode change needed in Tviburi (a stop: Tviburi is written there, never here) | any builder: its fence touches nothing shared, but it holds the suite lock for long stretches |
| **C1** (a build, after C0 and the R1 ruling) | The flight loop as `bridge/`'s (R1 (a)): the per-quantum loop (constant include, sentinel, the log flushed per line, F-FLUSH), DShot from the DMA model's lines through `aethelgard_twin::dshot`, the rigid-body physics with an airframe declared in the specification (mass, inertia, arm, thrust curve, each with a source), sensors into the device models, the trace through `TraceWriter`, and `simulate --flight` in the CLI. The judge's DShot stop at the run's end under lock-step | row 1274: "Under lock-step, the judge's DShot stop moves to the run's end; the static judge keeps its +2 ms stop". Row 1420: "A flight model: GUIDED is refused for position, and GUIDED_NOGPS winds the outputs up with no dynamics. …" (the flight model; SITL refused by §4) | `bridge/`, `crates/aethelgard-cli/src/simulate*`, `crates/aethelgard-twin` (read; the DShot decoder exists), the schema (an optional `airframe` key, `RUL-14`), `examples/sentinel-03.json`, docs | 2,000–3,500 lines with tests; one CI tier-2 slot; Renode minutes on CI at 100 µs, about 25 min a flight (F1b) | determinism (C0's result as a test: two runs, one trace); RSS at 1 GiB (Renode at 802‰ in F1b; +1 MiB per virtual second after 10 s); R3; a parameter without a source; ArduPilot needing a twin-only parameter | not beside `2304b`'s build, whose D1 (b) ("lock-step at 100 µs, goes to the flight-loop work order") it absorbs. Not beside a work order in `simulate` or the schema. Beside slice D, E's layout work and F |
| **C2** (a build, after C1) | The costs of `:1275`, and the flight as a gate. Log volume: keep the DMA transfer lines but not the `Unhandled write` WARNINGs, from 12.9 MB to about 1.5 MB a second. The monitor's reply lines (1.14 M in F1b) and `ERROR`-level device lines kept off the protocol. A flight scenario with a verdict (hover held, a motor-fault response as WO §5's A1). The 10 µs measurements this spike could not make | row 1275: "Lock-step's costs, measured at 10 µs: Renode's log at about 10 MB per simulated second (two INFO lines per quantum); ngspice's `tran` memory at 70–79 MB per simulated second (save only the sampled nodes); a monitor protocol kept off noisy consoles" (ngspice: none on Sentinel-03, `esc: none`; it closes for Sentinel-02 in slice E) | `bridge/`, `scenarios/`, the CLI's judge, docs | 1,000–2,000 lines; CI minutes for one flight scenario | R3 at 10 µs; the spend; a verdict computed from the run it judges (`INV-07`) | as C1 |

**Not proposed:** the in-Renode C# route (§2). It is the one route estimated to cost 10× less a virtual second, and it needs a `RUL-12` ruling first. If ruled, it replaces C1's loop, and C0 still comes first.

## 6. Questions for the architect (all ruled at 10:00Z; §7)

1. **The stop:** is C0 the next work order, and is row 1461 re-tagged slice C?
2. **R1:** (a), as proposed in §2?
3. **arm12's parameters under §7's "a parameter that exists for the twin's sake".** The WO takes `arm12` as the base (§0 (2)), and F1b used it as written:
   - `COMPASS_USE` 0 and `FRAME_CLASS` 1 describe the airframe: no compass is declared on Sentinel-03, and it is a quad.
   - `FS_THR_ENABLE` 0 describes a craft flown over MAVLink with no RC receiver.
   - `INS_ACCOFFS_X` 0.001 and the accel-cal accept (241) stand in for the calibration a real craft performs once on the bench.

   I read none as existing only for the twin, but the last pair is closest. Is the WO's naming of `arm12` the ruling, or does it need one?
4. **Resume?** On the kept kit at 100 µs: F2b (25 s) about 25–35 min, B1 (to 16 s) about 15–20 min, A1 (to 19 s) about 20 min, A2 (15 s) about 15 min, or 1.3–1.5 h together. Is that worth running before C0, or only after it?
5. **F1's input defect** (F-MASK) was fixed after F1 and before F1b, with the predictions revised and committed first (`0482d55b`). Is that accepted as the flight's record?

## 7. The rulings (architect, bus 2026-12-25 09:30Z and 10:00Z)

1. **C0 is slice C's next work order, and row 1461 is re-tagged slice C.** C0's close condition is 10 of 10 identical pairs under one setting. Otherwise the owner rules on `INV-04` for lock-step.
2. **R1 is (a)** (§2), reversing 07:25Z's (b)(i).
3. **arm12.** `COMPASS_USE` 0, `FRAME_CLASS` 1 and `FS_THR_ENABLE` 0 describe the craft and are covered by the WO's naming of `arm12`. `INS_ACCOFFS_X` 0.001 and the accel-cal accept stand in for a bench calibration. They are accepted for this spike but are not covered by the naming: C1 declares each in the specification as a calibration stand-in, with its source, and a flight verdict names them.
4. **Resumed in part before C0:** F2b (sample 4) and F3 as a 2 s window at 10 µs. B1 is dropped. A1 and A2 wait for C0 (a motor-fault verdict needs a run that can be re-run).
5. **F1's input fix is accepted** as the flight's record. F1 stays in RESULTS as the defective run.

**09:30Z item 1, the settings probe, its cheap part.** The run sets no determinism setting: `setup.cmds` holds only `emulation SetSeed 2100` and `emulation SetGlobalQuantum "0.000100000"`, and `renode.config`'s only related key is `serialization-mode` (snapshots, not execution). Renode's help could not list the options here: the pinned 1.17.0 answers `help emulation` with "No such command: emulation." (`~/.cache/aet-2315/renode-help.txt`), because the monitor lists an object's members by naming the object. Read at source since (renode-infrastructure `cd4b002a`, as `AET-WO-4400h` extracted it from the checked tarball, `~/.cache/aet-4400h/src/infra`): serial execution is `emulation SetGlobalSerialExecution` (`src/Emulator/Extensions/UserInterface/MonitorTimeExtensions.cs:58`), off by default (`src/Emulator/Main/Time/TimeSourceBase.cs:203`, `:416`), and the warning is `MonitorCondition`'s, raised when a thread waiting in a `TimeHandle`, the hand-off between the time source and the CPU's thread, is woken more than once (`src/Emulator/Main/Utilities/MonitorCondition.cs:72`; `src/Emulator/Main/Time/TimeHandle.cs:119-121`). The pair with the settings set moved to `AET-WO-2316` (ruled 10:15Z), whose S1–S3 test them over 11 runs each instead of one pair.

**The conclusion asked for at 09:30Z** is §8, written when F2b and F3 are in.
