# AET-WO-2315 predictions: slice C's flight spike

Committed and pushed before any run of the loop, of Renode, of the ELF or of SITL. Graded in `RESULTS.md`.

**What ran before this commit,** and only this:
- read-only container commands in the pinned images: `grep` of ArduPilot's source for the flight script's semantics, `ls` for a host C++ compiler and for the tools image's crate cache, and `renode --version`;
- no build and no simulation.

The physics parameters are frozen in `model/params.tsv` in this same commit (R2: the commit order is the proof that nothing was tuned after a run).

**Base:** `main` `2d9f8337`. **Images (R4):** `container/IMAGE` = `aethelgard-tools@sha256:5072d92f…ea38` (Renode 1.17.0+20260907gitf1dd1b4af.aet1605); `container/ARDUPILOT-IMAGE` = `aethelgard-ardupilot@sha256:e1809b90…c2b6` (Copter-4.7.2, `fb773567`).

## 0. The design these predictions are about

### The loop: R1 (a), `bridge/`-shaped

A Rust program (`spike/2315/loop/`), outside the workspace as `bridge/` is (`RUL-17`), with its own Renode child, built on `2304`'s probe shape.
- **The platform and setup** are the CLI's own: `generate` on main's `examples/sentinel-03.json`, then the commands of `foreign::commands()` (the `.foreign.repl`, the four models of our own, `LoadELF`, the cold writes, `VectorTableOffset`, the reset macro, `logLevel -1` on `dma1`/`dma2`), captured from one CLI `simulate --foreign` run.
- **Left out, as deviations:** the witness hooks and access logs, and the rest stimuli (the physics replaces them, except the barometer's alternation, which is kept).
- **The monitor** is on Renode's stdin. The log goes to a file (`logFile`), with the console at `logLevel 3`, so the console carries only the monitor's replies and the sentinel (`2303` F10).
- **Each quantum k** (100 µs or 10 µs):
  1. Write the sensor values computed for the physics state at t_k: the IMU's `AccelerationX/Y/Z`, `AngularRateX/Y/Z` and the barometer's `Pressure`. Only values that changed are written.
  2. Write any MAVLink input byte due in [t_k, t_k+q) (`WriteChar`, by `aethelgard-twin` `mavlink::schedule`).
  3. `emulation RunFor q`, then `echo` a constant sentinel.
  4. Read the log file's new lines. Decode each DMA transfer line with `aethelgard-twin` `dshot::transfer` and the frame decode (the judge's own parser).
  5. Integrate the physics over [t_k, t_k+q] in 10 µs steps, **applying each motor command at its transfer's own end stamp** (virtual ns).
- **Motors out come from DShot frames,** not from TIM1 `CCR1`–`CCR4`. Main's Sentinel-03 `defaults.parm` sets `MOT_PWM_TYPE 6`, so DShot600 runs from motor init. A `CCR` read at a boundary would hold only the last bit slot's compare value.
- **So a command is never late** in the physics. The loop's only error is the sensors' zero-order hold: values set at t_k are read by the models until t_{k+1}.
- **No wall clock is in the loop.** The schedule is virtual time only. Wall time and RSS are sampled for the record only, outside the trace.

### The model

A rigid-body X quad in FRD body axes and an NED world, with the 12-state rigid body plus four first-order rotor lags. The parameters are `model/params.tsv`:
- thrust `T = thrust_max·u²`;
- yaw reaction `Q = yaw_coeff·T`, signed by spin;
- linear and rotational drag;
- a held-ground contact.

**The sensors:**
- **Accel:** specific force `Rᵀ(a − g)` in g.
- **Gyro:** body rates in deg/s.
- **Both mapped to the chip's axes** by the declared orientation (`x: right, z: up`, so the chip's y is forward). That gives chip = (b_y, b_x, −b_z), as `rest.rs` derives (0, 0, +1) g at rest.
- **Barometer:** ISA pressure at the height, plus `rest.tsv`'s 80 mPa alternation.

### The flight: GUIDED_NOGPS, attitude and climb rate

**Why this mode:** Sentinel-03's twin models two sensors, the ICM-42688-P and the BMP581. It has no magnetometer, rangefinder, optical flow or GPS (parts table and spec). So no position source exists to fly a position mode, and `4400h` (4) measured GUIDED refused for position. Sentinel-02's flow-and-rangefinder ruling is slice E's specification, not this board's.

**The script** is a precomputed input file (`py/flight.py`, pymavlink in the pinned ArduPilot image, as `4412`'s `input.py`):
- `arm12`'s frames unchanged to 9.4 s: the four parameters, the accel-cal accept, prearm, and the ARMs. ARM attempts stop at 9.4 s.
- Then:
  - `MAV_CMD_SET_MESSAGE_INTERVAL` for `ATTITUDE` at 10 Hz, at 2.0 s;
  - mode 20 (GUIDED_NOGPS) at 9.5 s;
  - `SET_ATTITUDE_TARGET` (level, yaw held) every 100 ms from 9.6 s:
    - thrust 0.6 (0.5 m/s up, read at source: `GCS_MAVLink_Copter.cpp:983-990`, `WP_SPD_UP_DEFAULT` 2.5 m/s, `AC_WPNav.cpp:12`) to 12.0 s;
    - then 0.5 (hold) to 17.0 s;
  - mode 9 (LAND) at 17.0 s;
  - heartbeats every 1 s throughout.
- The window is 25 s.
- No byte depends on anything the firmware sent. The script flies and never judges (`NG-04`).

**Parameters beyond `arm12`'s four:** none.

### R1 (b): Tviburi-shaped

**Tviburi ships C# overlays loaded into Renode** (Tviburi `docs/architecture.md` §1, §4, main `9f18fee1`). WO §3 says the model is in Rust. That collision is on the bus (06:58Z+).
- **Measured here:** the same Rust model, built as its own executable and pinned by sha256 with a ledger file of what it models. The loop runs it as a child and exchanges one line a quantum over pipes.
- **Not built:** a C# in-Renode stand-in.

### The trace

The real `aethelgard-chaos` `TraceWriter`, with stand-in kinds (no per-quantum kind exists, `2303` F1):
- every sensor value written, as kind 3 (`AnalogSample`, the value as an integer in its declared resolution: µg, 10⁻⁴ deg/s, mPa);
- every MAVLink byte injected, as kind 0;
- every decoded motor command, as kind 3.

It holds every input the twin received, so a replay needs no solver. Recording only changes is exact, not sampling: a value is written to Renode only when it changes.

### The runs

All at `nice -n 10` through `capped-run --mem 8G`, one container at a time, under `flock -o ~/.cache/aet-architect/full-suite.lock`, with the caps read back.

| id | run |
|---|---|
| S0 | The sensor frame, open-loop: 12 s at 100 µs. The body is set kinematically (+10° roll at 9 s, +10° pitch at 10 s, +20 deg/s yaw at 11 s) and the motors are ignored. ArduPilot's `ATTITUDE` must read the same signs and axes |
| F1 | The flight at 100 µs, 6 cores |
| F2 | F1 again on 2 cores (different host load and speed): the wall-clock attack |
| F3 | The flight at 10 µs |
| B1 | The flight at 100 µs under R1 (b) |
| A1 | F1 with motor 1's thrust halved from 14.0 s (hover) |
| A2 | The `+2 ms` stop: F1's input, with TIM1 `CEN` cleared 2 ms after DShot's first transfer, as the static judge does. 15 s |
| X1 | SITL: `./waf configure --board sitl` in the pinned ArduPilot image, offline |

## 1. Per configuration (the flight, 25 s window)

The phases:
- **boot:** 0 to about 6.2 s, before DShot;
- **ground:** DShot on the ground, about 6.2 to 10.0 s;
- **air:** lift-off to touch-down, about 10.0 to 19.5 s;
- **after:** landed, to 25 s.

| # | quantity | 100 µs, (a) | 10 µs, (a) | 100 µs, (b) |
|---|---|---|---|---|
| P1.1 | wall per virtual second: boot | 7–14 s | 45–80 s | as (a) +0–5 % |
| P1.2 | wall per virtual second: ground (DShot) | 20–35 s | 60–110 s | as (a) +0–5 % |
| P1.3 | wall per virtual second: air | 25–45 s | 110–190 s | as (a) +0–5 % |
| P1.4 | the run's whole wall | 8–18 min | 30–80 min (under the 2 h spend) | as (a) +0–5 % |
| P1.5 | Renode's peak RSS | 650–900 MB (620–860 MiB) | the same ±5 % | the same |
| P1.6 | Renode's RSS slope after 10 s | under 5 MiB per virtual second; no `4400j`-style growth (the monitor's stdin is read) | the same | the same |
| P1.7 | the loop's peak RSS | under 64 MiB, flat | under 64 MiB, flat | the loop plus the model under 80 MiB |
| P1.8 | the bridge's 1 GiB (the loop is the bridge-shaped process) | not met | not met | not met |
| P1.9 | trace bytes: boot and ground | under 0.2 MB/s (barometer alternation, motors, MAVLink bytes) | the same | as (a) |
| P1.10 | trace bytes: air | 1.2–2.0 MB/s (6–7 values a quantum, about 21 B each past 4.29 s) | 9–17 MB/s | identical to (a) |
| P1.11 | trace bytes, the whole flight | 15–30 MB | 100–200 MB | identical to (a) |
| P1.12 | virtual seconds of air that fit in 256 MiB | 130–220 s | 16–30 s | as (a) |
| P1.13 | **R3** (the flight crosses 256 MiB) | no | **no, p = 0.8**; if yes, stop | no |

**Pre-arm against armed** (P1.1–P1.3) are predicted apart, because the costs differ:
- the boot has no DShot;
- the ground has DShot and constant sensors;
- the air has DShot and every sensor changing.

## 2. The loop's error and costs

| # | quantity | prediction |
|---|---|---|
| P2.1 | a command seen late | 0 by construction: each frame is applied at its own end stamp. Checked by counting the decoded frames against the DMA lines: equal, at both quanta |
| P2.2 | a sensor a quantum late: the zero-order hold's worst error, in the air | at 100 µs: accel ≤ 0.05 g, gyro ≤ 3 deg/s, pressure ≤ 2 mPa. At 10 µs: a tenth of each |
| P2.3 | the flight at 100 µs against 10 µs | the same shape (lift-off, hold, land). Hover height means within 5 cm, attitude RMS within 1° |
| P2.4 | DShot transfers (DMA lines) per virtual second, with DShot on | 1,100–1,700 (`4412`: 8,003 over about 5.8 s) |
| P2.5 | DShot frames shorter than the quantum | every frame is 16 bits × 1.667 µs ≈ 26.7 µs, under both quanta, and none is missed (P2.1) |
| P2.6 | Renode's log bytes per virtual second | 100 µs: 1.2–2.0 MB/s (two INFO lines a quantum, `2303` F6, about 1.0 MB/s, plus the DMA lines, about 0.4–0.6 MB/s). 10 µs: 10.5–12 MB/s |
| P2.7 | Renode's timer wakes per virtual second | **not measured, because** the frozen `AethelgardSTM32Timer.cs` has no wake counter and `models/` is fenced. Stated as `4412`'s 4.8 M (inferred), and the timer's cost is read from P1.1 against P1.2 |
| P2.8 | DMA lines against `4412`'s 145.85 s arm run on CI | our ground phase per virtual second, P1.2, against `4412`'s DShot cost on CI (about 20 s per virtual second, inferred from 145.85 s over 12 s with DShot from 6.18 s) |
| P2.9 | ngspice in the loop | **no.** Sentinel-03 declares `esc: none` on every motor output, so no firmware-dependent analog load exists here. `2303` F7's 70–79 MB/s does not apply. Stated, not measured |
| P2.10 | the monitor protocol off the console | holds. 0 sentinel misses and 0 split replies over every run |

## 3. The flight

| # | quantity | prediction |
|---|---|---|
| P3.1 | S0: `ATTITUDE`'s signs and axes match the kinematic body | yes, p = 0.8. If not, the sensor map is corrected once, recorded as a correction, and never touched again |
| P3.2 | it arms | yes, at 8.7–8.9 s, in STABILIZE (`arm12`'s; `4412` 8.75 s) |
| P3.3 | GUIDED_NOGPS is accepted at 9.5 s | yes |
| P3.4 | lift-off | 9.8–10.6 s |
| P3.5 | it climbs to and holds a hover | **yes, p = 0.6.** Height 0.7–1.4 m from 12 to 17 s, roll and pitch within ±5°, no flip. ArduPilot's default gains on a 5-inch airframe are the risk: an oscillation or a slow drift, never a tune here |
| P3.6 | it lands and disarms in LAND | touch-down by 21 s, disarmed by 25 s (p = 0.6) |
| P3.7 | horizontal drift by 19 s | under 2 m (no position source; the symmetric model has no wind) |
| P3.8 | **A1** (motor 1 halved at 14.0 s) | roll and pitch deviate 3–20°. ArduPilot raises motor 1's command within 0.3 s and holds attitude within ±5° after 1 s. Height lost under 0.5 m. Yaw drifts (lost CCW torque). If the hover never held (P3.5 false), A1 is run on the ground's lift-off instead and says so |
| P3.9 | **A2** (the `+2 ms` stop) | DShot transfers end within 2.5 ms of the first. ArduPilot never sets `CEN` again. It still arms, and no motor command ever leaves zero, so the craft never lifts (height 0 to 15 s). **So the closed loop needs the stop at the run's end** (`:1274`), as `2303` D5 leaned; the static judge keeps its `+2 ms` stop |

## 4. Determinism and the attacks (WO §5)

| # | quantity | prediction |
|---|---|---|
| P4.1 | F1 against F2 (6 cores against 2): byte-identical traces | **yes, p = 0.7.** The risk is `4412` §6 (3): Renode's CPU position at a DShot-rate event flips in about 1 of 4–5 runs, and once (`r4-quiet` rep5) it cascaded into the frames' timing. If they differ, it is a stop (§7): the first differing event and its instant are reported |
| P4.2 | F1 against F1's trace replayed by `replay_dir` | `ok`, the same state-sequence hash |
| P4.3 | a sensor that echoes the setpoint | absent by construction (the sensors are a function of the physics state alone). A1 is its proof |
| P4.4 | a parameter whose only source is "it flew" | none: every row of `model/params.tsv` has a source written before any run |
| P4.5 | memory that grows with virtual time | Renode's RSS sampled every virtual second across the flight: flat after DShot's start (P1.6). The loop's flat (P1.7) |
| P4.6 | the three likely stops | RSS at Renode's 1 GiB: p = 0.15. Traces differ: p = 0.3. The 2 h spend at 10 µs: p = 0.1 |

## 5. SITL

| # | quantity | prediction |
|---|---|---|
| P5.1 | X1: SITL builds in the pinned ArduPilot image, offline | **no.** `waf configure --board sitl` fails on the host C++ compiler. The image installs `gcc` and `libc6-dev` only (`container/ardupilot.Dockerfile`), and no `cc1plus` exists in it (read). Fetching one is forbidden (WO §2). **Refused, with the configure log as the reason** |
| P5.2 | so SITL's wall and RSS | not measured, because of P5.1 |
| P5.3 | what SITL carries | flight behaviour, from ArduPilot's own physics (`libraries/SITL`). No H7 code runs, so it carries no silicon (`:1420`) |
| P5.4 | SITL under `INV-07` | its physics ships in the same tree, and by the same authors, as the firmware under test, so it judges the firmware with the firmware's own model of the world. It fails `INV-07`'s independence as a gate, and could serve only as a reference beside one |

## 6. R1–R3, leaning before measurement

| # | prediction |
|---|---|
| P6.1 | (a) and (b) cost the same within 5 % (P1), with byte-identical traces. So R1 is decided by ownership and `INV-08`, not by cost |
| P6.2 | Without Tviburi, (a) runs on Aethelgard alone, on the stock twin (northstar §3.1). (b) needs Tviburi's release to run at all, unless Aethelgard keeps a stock fallback, which §3.1 forbids as a silent fallback |
| P6.3 | Under `INV-08`: (a)'s model change moves every flight verdict in Aethelgard. (b)'s moves them only through a re-pin, one declared step |
| P6.4 | The lean at the stop: **(a)**, because a flight verdict must exist without Tviburi and the model is not a silicon model (Tviburi's scope is guarded silicon) |
| P6.5 | R3: at 100 µs a gate's flight fits with an order of magnitude to spare. At 10 µs it fits (P1.13), with about 1.3–2.5× margin |

## 7. Addendum: R1 (b) ruled (i) (architect, bus 07:25Z), committed before any loop run

**(b) is built as ruled:** the Rust model, packaged as Tviburi would ship it, as §0 describes. A C# in-Renode stand-in is **not built**, because WO §3 (`RUL-12`) puts the loop and the model in Rust.

**What that leaves unmeasured:** a model stepped on Renode's own clock, with no per-quantum monitor round trip. The estimate below is labelled an estimate, not a prediction to be graded by a run.

| # | estimate (not measured) |
|---|---|
| P7.1 | Wall per virtual second, in the air: about the CLI's own free-running foreign rate plus the model's step, at either quantum. The model costs about 0.1 s per virtual second (100,000 steps of 10 µs at about 1 µs each in C#, from memory). The CLI's rate was measured before this addendum, on the 12 s capture run `cap/cli12` (130.5 s of wall for 12 s at load 22–31, about 11 s per virtual second on average, with DShot from 5.32 s). So 9–25 s per virtual second. |
| P7.2 | It does not depend on the coupling quantum, because no round trip remains. The quantum's cost in P1 is lock-step's monitor overhead, which this route would remove. Against P1.3, that is about 1.5–2.5× at 100 µs and 5–10× at 10 µs. |
| P7.3 | What it would add: the model's code inside Renode's process, under the consumer's sandbox (Tviburi §4.1), and the model's state outside the loop's trace unless it emits records (`TVI-RUL-11`'s shape). |

## 8. Addendum after F1, committed before any of F1b's output was read

F1 (`out/runs/F1/`) ran the flight as first written and the craft never lifted. Two causes, read at source in the pinned tree (`/opt/ardupilot`, Copter-4.7.2): FEEDBACK F-MASK and F-DELAY.

- **F-MASK, my input's defect.** `SET_ATTITUDE_TARGET` went with `type_mask 0b011` (yaw rate used). `handle_message_set_attitude_target` takes all three body rates or none; otherwise it calls `hold_position()` and returns. No climb rate arrived, so `angle_control_run` stayed in `make_safe_ground_handling`: the motors held at arm idle (DShot 248, `MOT_SPIN_ARM` 0.10) from 10.9 s until LAND.
- **F-DELAY, a miss in §3.** `ARMING_DELAY_SEC` 2.0 (`ArduCopter/config.h:45`, `motors.cpp:78`) keeps the motors off for 2 s after the arm, and the spool (`MOT_SPOOL_TIME` 0.5 s) follows. P3.4's 9.8–10.6 s could not happen.

**The first-version rows are graded as written.** P3.2 holds (armed at 8.814 s). P3.3 holds (mode 20 at 9.514 s). P3.4–P3.7 fail, from F-MASK and F-DELAY. They are not rewritten.

**The input, revised** (`py/flight.py`; `flight25b.json`, sha256 `72ad3732e2028172ed7bfad700a04383724766e545c58f763225b1e2edff7a1e`, 227 frames): `type_mask 0b111`, thrust 0.6 to 13.5 s, 0.5 to 18.5 s, LAND at 18.55 s, the same 25 s end. Bytes before 9.63 s are unchanged.

| id | for `flight25b` | predicted |
|---|---|---|
| P8.1 | the motors leave arm idle | 10.80–10.95 s (the arm at about 8.81 s, plus 2 s) |
| P8.2 | lift-off (the model's ground flag clears) | 11.3–11.9 s (the spool's 0.5 s, then the vertical controller's rise from zero to the hover throttle) |
| P8.3 | the hover | **yes, p = 0.55.** Height 0.7–1.4 m from 14.5 to 18.5 s; roll and pitch within ±5°; no flip. Lower than P3.5's 0.6, because nothing yet has proved the actuator side in closed loop (S0 proved the sensor frame only) |
| P8.4 | the command at hover | the four motors' mean 0.40–0.45 (the model's hover 0.4208, `physics.rs` test) |
| P8.5 | touch-down | 20.6–21.8 s: LAND from about 1.1 m at `LAND_SPD_MS_DEFAULT` 0.5 m/s (`config.h:322`), with its ramp |
| P8.6 | disarm in LAND | 22.3–24.5 s: the land detector's 1.0 s at the throttle's lower limit (`LAND_DETECTOR_TRIGGER_SEC`, `config.h:346`), then the spool down to `GROUND_IDLE` (`mode_land.cpp:127`). Before 25 s: p = 0.75 |
| P8.7 | horizontal drift by 18.5 s | under 2 m (as P3.7) |
| P8.8 | **A1** moves to **15.0 s** (1.5 s into the hold), and its run ends at 19.0 s | as P3.8, shifted by 1.0 s |
| P8.9 | if it does not hover | one of two signatures. (i) Tilt grows monotonically from the first airborne quanta while ArduPilot's correction grows: a wiring or sign error on the actuator side (the burst slot to the motor, or a torque sign). It is fixed once as S0's map would have been, and recorded. (ii) A growing oscillation: the tune. That is a stop (WO §7): no row of `params.tsv` and no ArduPilot gain is changed |

**The runs, resized to the 2 h spend** (measured: F1 cost about 4 ms a quantum all-in at boot and 8–13 ms with DShot, at load 20–37):
- F3 starts with a 1 s probe at 10 µs from boot. Its window at 10 µs is then cut to fit about 75 min: from the ground at 100 µs, to lift-off plus a few seconds of hover at 10 µs.
- R3 at 10 µs is answered from the window as a rate times the airborne seconds, and labelled extrapolated.
- B1 ends at 16 s. (a) and (b) are compared on the loop's own model time (`model_s`), not on wall.
- The prefixes of A1, B1 and A2 are diffed against F1b as further determinism samples beside F2b, with n stated in RESULTS. Any difference is a stop.

## 9. Addendum after the stop's rulings (architect, bus 09:30Z and 10:00Z), committed before F2b or F3 runs

**Ruled at 10:00Z:**
- **F2b now:** WO §5's same-input re-run, sample 4 for C0.
- **F3 as a 2 s window from the hover at 10 µs.**
- **B1 dropped:** R1 is ruled (a), so (b) is not measured.
- **A1 and A2 wait for C0.**

Both runs use the loop at the commit that holds this addendum. Its only change from `ca14d981` is `window=FROM:TO:Q`, which runs quantum Q inside the window and the base quantum elsewhere. With no window the path is unchanged.

**The 09:30Z settings probe, its cheap part only:** `help emulation` and `help machine`, read from the pinned Renode, say which determinism settings exist. I compare them against `setup.cmds` to see whether the run sets them. The pair run with them set goes to C0, because 10:00Z gives the resume 1.5 h in all and lists only F2b and F3.

| id | quantity | predicted |
|---|---|---|
| P9.1 | F2b (`flight25b`, 25 s, 100 µs, cores 0–1) against F1b: the trace | **identical, p = 0.6** (n = 3 so far, with 1 divergent) |
| P9.2 | F2b's outcome | lift-off 12.00–12.05 s; hover 0.85–0.93 m from 14.5 to 18.5 s; roll and pitch within 0.05°; touch-down 20.6–20.8 s; disarm 24.1–24.4 s; 0 late transfers; Renode peak 740–880 MB |
| P9.3 | F2b's wall | 1,800–3,000 s (two cores against six; F1b 1,486 s on six) |
| P9.4 | F3 (`flight25b`, 100 µs to 14.0 s, then **10 µs from 14.0 to 16.0 s**, ending at 16.0 s): its prefix to 14.0 s against F1b | identical, p = 0.6, for the same reason as P9.1 |
| P9.5 | F3's wall per virtual second at 10 µs, in the hover | **270–700 s** (STOP §3's estimate). The run is 20–35 min |
| P9.6 | F3's trace at 10 µs | **3–8 MB per virtual second** (STOP §3's estimate). R3 does not fire: 32–90 s of air fit in 256 MiB |
| P9.7 | F3's log at 10 µs | 22–25 MB per virtual second (12.9 MB/s with DShot, plus `2303` F6's two INFO lines a quantum, about 10 MB/s at 10 µs) |
| P9.8 | F3's zero-order-hold step at 10 µs, in the hover | accel ≤ 10 µg; gyro ≤ 3 × 10⁻⁴ deg/s; pressure, motion only, ≤ 0.1 mPa (the rest flip still counts 160 mPa, F-ZOH) |
| P9.9 | F3's outcome in the window | the hover holds: 0.85–0.93 m, roll and pitch within 0.05°, 0 late transfers, Renode peak within ±5 % of F1b's |
