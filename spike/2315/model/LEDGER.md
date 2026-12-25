# R1 (b)'s stand-in: the ledger of what the model models

The model is shaped as Tviburi ships an overlay: one artifact the consumer pins by sha256, and a ledger beside it that states what it models and what it does not. Here the artifact is `target/aet2315/release/model`, built from `spike/2315/loop` (`src/physics.rs`, `src/bin/model.rs`). Its sha256 is recorded per run in `out/runs/B1/` and checked by the loop before it starts the model (`main.rs`: "the model is not the pinned artifact"). Its parameters are `params.tsv`, hashed into each trace's header. Ruled (i), architect, 2026-12-25T07:25Z.

## Modelled

| what | how | source |
|---|---|---|
| rigid body, 6 DOF | Newton–Euler in FRD body and NED world axes; semi-implicit Euler at a fixed 10 µs step; attitude by the quaternion exponential | `params.tsv` mass, inertia |
| four rotors | first-order lag on a normalised rotor command; thrust `thrust_max·s²`; reaction torque `yaw_coeff·T`, signed by spin | `params.tsv` (from memory) |
| motor geometry | X frame, the arm length, each output's angle and spin | `params.tsv` wiring rows (an R2 exception, declared) |
| drag | linear translational drag and rotational damping | `params.tsv` (from memory) |
| ground | rigid, flat, at height 0: the body is held level and still while the vertical force does not exceed the weight | declared simplification |
| IMU | specific force (g) and body rate (deg/s), in the chip's axes from the declared orientation (`x: right, z: up`) | `examples/sentinel-03.json` U5, `crates/aethelgard-twin/src/rest.rs` |
| barometer | ISA troposphere pressure at the height, plus the twin's declared rest alternation | ISO 2533 (from memory); `crates/aethelgard-twin/data/rest.tsv` |
| DShot input | throttle 48–2047 onto 0–1; 0–47 is stop | DShot's frame definition (from memory); `aethelgard-twin` `dshot.rs` decodes |

## Not modelled (each would be a later row)

- Wind, turbulence, ground effect, blade flapping, the rotors' induced drag, and the props' thrust falling with airspeed.
- Battery sag under load (no ESC is declared on Sentinel-03: `esc: none`), and the ESC's own response beyond one lag.
- Sensor noise, bias, scale error, misalignment, vibration and temperature drift. The IMU's temperature stays at the twin's witness value, and the barometer's temperature at its own.
- The magnetometer, GPS, rangefinder and optical flow: none is modelled on Sentinel-03's twin.
- Gear and contact dynamics: no bounce and no tip-over. The ground holds the body level.
- Anything ArduPilot reads that is not one of the seven values above.
