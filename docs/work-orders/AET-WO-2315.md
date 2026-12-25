# AET-WO-2315 — Slice C's spike: unmodified ArduPilot flown in the twin, motors to sensors in virtual time, its costs measured, and the build staged. It ends in a stop

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** `main` at kickoff. Pin its sha in the FEEDBACK's first line.
**Branch:** `wo/aet-2315-flight-spike`. Pushed as a record, with **no PR** (below).
**Author:** Claude (architect) · **Builder:** `aetslc`, strong tier, with a targeted adversarial pass and a reduction pass.
**Phase:** P4 slice C (`docs/roadmap.md:858`). Written 2026-12-25. **Cadence:** a spike that ends in a stop. **No crate code and no committed output moves.**
**Why 23xx:** this continues the twin's dynamics line: `2303` (lock-step's cost) and `2304` (D1: "(b) waits for the flight loop").

**The owner's direction (Scotty, 2026-12-25):** more builders at once, and larger chunks per builder, each ending in one PR, or one record for a spike. Quality is not traded for it: this spike keeps its adversarial pass and its reduction pass. It adds no guard and no crate code, so no mutants and no CI run apply to it. It answers every slice C question in one record, and its stop stages the whole build. **Its results reach `main` through the architect's stop-ruling docs PR, which quotes `RESULTS.md` and `STOP.md`, as with `AET-WO-1920`.**

**Why now:**
- **Slice C has no work order.** The slice table (`roadmap.md:858`) says "a spike, then a build". The order line under it says "C starts as a spike beside B", and B is done (`4412`, #410). P4's fourth exit clause (the board flies) needs C.
- **`roadmap.md:832`:** after `4400c`, "a flight-loop work order (physics in virtual time, closing motors to sensors), so that unmodified ArduPilot flies a simulated Sentinel-02".
- **`roadmap.md:1420`** (`4400h` (4)): GUIDED is refused for position, and GUIDED_NOGPS winds the outputs up with no dynamics. A bridge to ArduPilot's SITL would carry flight behaviour, and the twin carries silicon.
- **`roadmap.md:1274`** (`2303` F5, D5): under lock-step, the judge's DShot stop moves to the run's end. The static judge keeps its +2 ms stop.
- **`roadmap.md:1275`** (`2303` F6, F7, F10): lock-step's costs at 10 µs. Renode logs about 10 MB per simulated second (two INFO lines a quantum). ngspice's `tran` memory grows 70–79 MB per simulated second. A monitor protocol must stay off noisy consoles.
- **`roadmap.md:1464`** (slice H's row, measured here only): the eager DShot timer, about 4.8 M wakes per virtual second at DShot600, and about 8,000 DMA log lines per 12 s armed run. The arm run's 145.85 s on CI is the figure to beat.

**Grounds:**
- **Read in full first:** `AET-WO-2303.md` and its FEEDBACK (F5, F6, F7, F10, D5); `AET-WO-2304.FEEDBACK.md` D1; `AET-WO-4400h.FEEDBACK.md` (4); `AET-WO-4412.FEEDBACK.md` §6 (7).
- **Prior code:** `spike/2303/lockstep/`, `spike/2304/lockstep/`, and `spike/4412/` (the `arm12` input, written by the pinned ArduPilot image's pymavlink).
- **The measured lock-step figures:** `docs/architecture.md` §2.26 (`:446-453`).
- **The bounds:**
  - Renode's boot, 1 GiB resident (`BOOT_BOUNDS`, `crates/aethelgard-cli/src/renode.rs:244`; ruled 2026-12-01, `roadmap.md:706`);
  - the bridge's own 1 GiB (`crates/aethelgard-cli/src/analog.rs:259`);
  - the reader's 256 MiB (`MAX_TRACE_BYTES`, `crates/aethelgard-chaos/src/archive.rs:27`);
  - the twin's quantum, 100 µs (`QUANTUM_NS`, `crates/aethelgard-twin/src/boot.rs:155`).
- **Invariants and rulings:** `INV-04`, `INV-07`, `INV-08`; `RUL-05`, `RUL-12`, `RUL-13`, `RUL-17`; `OQ-03` (architecture §8); northstar §3.1 (the agent-flown drone, and the seam with Tviburi: each stands alone, and with both, one declared step).

> **What this is.**
> - **(1) Predictions first.** Commit and push `spike/2315/PREDICTIONS.md` before any run. Predict, for each quantum you will run:
>   - wall time per simulated second;
>   - peak RSS;
>   - trace bytes per simulated second, and how many simulated seconds fit in 256 MiB;
>   - whether the craft holds a hover;
>   - where the judge's DShot stop lands, and what the +2 ms stop does to a closed loop.
> - **(2) The closed loop, in virtual time.** Fly Sentinel-03 running unmodified ArduPilot, as `4412` ran it: the pinned ArduPilot image, `arm12`'s input as the base. Sentinel-02's specification is slice E's, so it is not used here.
>   - **Motors out:** read the four motor commands each quantum from the twin. Say whether they come from DShot frames or TIM1 `CCR1`–`CCR4`.
>   - **The physics:** a rigid-body quad. Each parameter is declared in `spike/2315/`, with its source. A value from memory is marked "from memory".
>   - **Sensors in:** write the IMU, the barometer and the position source the flight needs back into the twin's device models each quantum. Say which mode you fly (GUIDED_NOGPS attitude only, or position from flow and a rangefinder, as Sentinel-02 is ruled), and why.
>   - **No wall clock in the loop.** Two runs give byte-identical traces (`INV-04`).
>   - **The flight:** arm, climb to 1 m, hold, land, commanded over MAVLink by a script. The script flies and never judges (`NG-04`).
>   - **Measure, at 100 µs and at 10 µs at least:**
>     - wall time per simulated second;
>     - peak RSS, against Renode's 1 GiB and the bridge's 1 GiB;
>     - trace bytes, against 256 MiB, and the simulated seconds that fit;
>     - the loop's error at each quantum (a sensor a quantum late, a command seen a quantum late);
>     - `:1274`: where the DShot stop must go;
>     - `:1275`: Renode's log bytes, ngspice's memory if the bridge is in the loop, and the monitor protocol off the console;
>     - `:1464`: the timer's wakes and the DMA model's lines per virtual second, against `4412`'s 145.85 s.
> - **(3) SITL: measure it, or refuse it with its reason.**
>   - **Measure:** SITL built from the pinned ArduPilot image's source tree, flying the same flight with its own physics. Wall per simulated second and RSS.
>   - **Say what it carries and what it can't:** it carries flight behaviour, and it runs no H7 code, so it carries no silicon (`:1420`).
>   - **Say where it stands under `INV-07`:** SITL's physics ships in the same tree as the firmware under test.
>   - **Refuse it** only with a reason you can show, such as the pinned image cannot build it offline.
> - **(4) The stop.** One table: quantity, predicted, measured, and the cause where a prediction failed. Then the rulings' answers (R1–R3 below), and a staging proposal for slice C's build work orders. For each:
>   - its scope, and the §7.1 rows it closes, by their text;
>   - its fence, its predicted size, and the stops it keeps;
>   - which builders it can run beside.
>
> It is NOT:
> - crate code, a test, `ci/`, `container/`, or any committed output;
> - a gate, a finding kind or a verdict on flight. That is the build;
> - a choice of the model's home (R1), or any sampling (R3);
> - a write to Tviburi;
> - Sentinel-02's specification (slice E), or the faster DShot models (`:1464` is slice H's; measured only).

## 1. The architect's rulings (2026-12-25), written in

- **R1, the model's home is not decided here.** It is either Aethelgard's `bridge/` (outside the workspace, `RUL-17`) or Tviburi. Measure both:
  - **(a) `bridge/`:** stepped by the lock-step bridge.
  - **(b) Tviburi:** a model Tviburi would ship, which Aethelgard pins by hash. Build it as a stand-in in `spike/2315/`, shaped as Tviburi would ship it. Read Tviburi; write nothing there.
  - **For each:** wall, RSS, trace bytes; what Aethelgard can still do without Tviburi (northstar §3.1); and what moves under `INV-08`. Propose one at the stop, with your reason.
- **R2, `INV-07`: the physics model is independent of the code under test.** State in FEEDBACK how your model meets that, and what observation would disprove it. At least:
  - its equations and parameters come from declared airframe data and held sources;
  - nothing is read from ArduPilot's code, its parameters or its SITL frames;
  - no value is tuned until ArduPilot flies.
- **R3, trace volume.** If the flight a gate would need crosses 256 MiB at the chosen quantum, stop and say so, with the figure. **Do not sample, drop or thin anything.** Sampling is the owner's call (`INV-04`, `OQ-03`).
- **R4, the images are pinned at kickoff.** Record main's `container/IMAGE` and `container/ARDUPILOT-IMAGE` in the FEEDBACK's first lines, and run every step on those digests. A re-pin on main during the spike is noted, not followed.

## 2. Compute

- **Every Renode and container run** goes through `~/bin/capped-run` at `nice -n 10`, one at a time, under `flock -o ~/.cache/aet-architect/full-suite.lock`. Read the caps back into the FEEDBACK each run.
- **Furnace's floor:** start no container while the host has less than 16 GiB available.
- **Scratch** is `~/.cache/aet-2315/`. Fetch nothing beyond the pinned images. Held sources are pinned by sha256.
- **Spend:** if one run passes 2 hours of wall time, stop it and propose a shorter flight.

## 3. Fences

- **Fence:** `spike/2315/` and `docs/work-orders/AET-WO-2315.FEEDBACK.md`. Nothing else is written.
- **Not:** `crates/`, `bridge/`, `models/`, `ci/`, `container/`, `examples/`, `fab/`, `scenarios/`, other spikes, the steering documents, and Tviburi.
- **Language follows the layer** (`RUL-12`): the loop and the model in Rust, scripts in bash. Python only as `4412` used it, through the pinned ArduPilot image's pymavlink.
- **A dependency** not already in a committed `Cargo.lock` of this repository is a stop.
- **Read anything,** other builders' remote branches included. Never write them.

## 4. Running beside it

- **Aethelgard:**
  - `aet3310` (#519);
  - `aet4415`;
  - `aet4419` (`4420`);
  - `aet5100` (the M1 ratchet);
  - `aet1325` (the envelope);
  - `aetver` (`4425`).
- **Tviburi:** `tvi1300d`, `tvi1311`, `tvi1312`, `tvi1313`.
- **Farfield:** `far1107`, `far2100`, `far1111`.
- They share Furnace's memory and the suite lock. Your fence touches none of theirs.

## 5. Adversarial pass, targeted

Each attack is a run that now behaves as claimed, or a finding in FEEDBACK.
- **A loop that reads the wall clock:** run the flight twice under different host load and diff the traces.
- **A loop that is not closed:** a hover that holds because the sensors echo the setpoint. Cut one motor's thrust by half mid-hover, and show the attitude respond and ArduPilot correct it.
- **A model tuned to the firmware:** a parameter whose only source is "it flew". The parameter table shows a source for each.
- **A command missed between quanta:** a DShot frame shorter than the quantum.
- **Memory that grows with simulated time,** as `4400j`'s heap did: RSS sampled across the flight, not only its peak.

## 6. Deliverable

- **`spike/2315/`:**
  - `PREDICTIONS.md`, committed and pushed first;
  - the loop and the model, with their build and run scripts;
  - `out/`: logs, digests, and the caps read back;
  - `RESULTS.md` (the table) and `STOP.md` (R1–R3 answered, SITL measured or refused, and the staging).
- **`docs/work-orders/AET-WO-2315.FEEDBACK.md`,** ending in a stop. Each finding as `finding · where · type · recommendation · decision`. Include the reduction pass over the spike's own files.
- **No PR.** Push the branch as a record, as `AET-WO-1920`'s stop was. `spike/` routes as code (`5100` F2), so a PR would cost a full CI run for files no gate reads. Before the push, run `bash ci/route.sh check ci/docs-tests.tsv && bash ci/test-route.sh`.
- **Push:** mint a token, keep it in a 0600 file, push with `~/bin/gh-write`, then revoke it. Never merge. Post the stop on `~/.cache/aet-bus/aetslc.md`, with a note to `~/.cache/aet-bus/architect.md`.

## 7. Flag-and-stop conditions

- **After (4),** with the table and the staging.
- **A measured value the predictions did not state.**
- **R3 fires:** the flight a gate needs crosses 256 MiB.
- **RSS reaches a cap.** Caps are rulings; never raise one in the spike.
- **ArduPilot flies only if modified,** or only with a parameter that exists for the twin's sake.
- **Two runs give different traces.**
- **The model would need a write to Tviburi,** or a dependency not in a committed lockfile.
