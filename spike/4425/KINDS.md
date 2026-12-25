# AET-WO-4425 (0): what `verify` refuses of what `validate` refuses, measured

**Base:** `main` `2d9f8337`, debug build on Furnace's host (`target-4425-host`), predictions committed first (`a91625d5`, `PREDICTIONS.md`). Load average 21–33 throughout (`/proc/loadavg`, stated per figure below).

**Reproduce:**
- `plants/all.jsonl` holds every plant, one per line: a committed base and RFC 6902 edits, or an `unplanted` reason.
- `AETHELGARD=<binary> bash plants/run.sh plants/all.jsonl both` plants each one and runs `validate --file` and plain `verify --spec` on it. It prints `want · validate kind · id · path · exit · verify kind · id · path · exit · same`, where `same` means the two stdouts and the two exit codes are byte-equal.
- It needs `jq`, and resolves the repository from its own path.
- A line with `"file":"dir"` is run on its scratch directory (`UnreadableInput`). `InputTooLarge` was run by hand on a 16 MiB + 1 byte file.

**The full table:** `kinds.tsv` has 356 rows and 351 distinct kinds. Every kind `validate` can emit is there: the 295 planted rows, then the 61 unplantable kinds with the reason for each.

## The answer

- **Every kind before the five checks is refused identically.** That covers 2 `read_input` kinds, 4 `parse_spec` kinds and 279 planted IR kinds. Kind, id, path, message and exit code are byte-equal, at the read or the parse, before any gate.
  - That is by construction. `verify.rs:2265` and `:2269` call the same `crate::read_input` and `crate::parse_spec` as `validate` (`main.rs:4136`).
  - Measured: 285 of 285 `same: yes`, in 11 s for 233 plants (load 33).
- **Of the five checks' seven kinds, two match and five do not.**

| `validate`'s check | kind | `verify` refuses | kind, id, path, exit there | same |
|---|---|---|---|---|
| `mcu_pin_table` | `UnknownPart` | at `solve_spec`, before any gate | `UnknownPart`, `NOTAPART`, none, 2 | **yes** |
| `drawable` | `PartNotDrawable` (`i2c_devices[1].part`) | in `generated` (the emitter's arms), before any gate | `UnknownPart`, `U6`, none, 2 | no: kind, path |
| `acknowledgements_current` | `UnwitnessedAcknowledgementStale` (`acknowledge_unwitnessed[6].fields`) | at `ledger::stale`, after `generated`, before any gate | same kind and id, **no path**, 2 | no: path |
| the same, no ledger (does not solve) | `UnwitnessedAcknowledgementStale` (`[0].fields`) | at `solve_spec` | `PinClaimedTwice`, `PA9`, none, 2 | no: kind, id, path |
| `conditions_current` | `ConditionAcknowledgementDrifted` | at `readiness::drifted`, after `generated`, before any gate | byte-equal | **yes** |
| `drawing_holds` | `OutlineTooSmall` (`board.max_outline_um`) | in `generated` (the emitter's `bound_holds`), before any gate | same kind and id, **no path**, 2 | no: path |
| `drawing_holds` | `LoadNamesUndrawnPart` | **not before any gate**: after a gate (`extract`, `SupplySinkUncounted`) when a part goes uncounted, else never | host: `ToolMissing kicad-cli` exit 4 at ERC | no |
| `drawing_holds` | `LoadPartOffRail` | **not before any gate**: as above; #512's case passed CI (`4424` F11) | host: `ToolMissing kicad-cli` exit 4 | no |
| the same, `board.drawn: false` | `LoadPartOffRail` | never: plain `verify` reaches the proofs | host: `ToolMissing cargo-kani` exit 4 | no |
| two at once (stale ack + `LoadPartOffRail`) | `UnwitnessedAcknowledgementStale` | at `ledger::stale` | same kind and id, no path | no: path |

- **Where the two drawing kinds end, measured.** On the host, `verify` passes every refusal point before the gates: the solve, `generated`, the ledger, and `readiness::stale` and `drifted`. It stops at the first tool it lacks. What happens next depends on the plant:
  - **When the bad reference leaves a drawn part on a limited rail uncounted, a gate refuses it by another kind.**
    - I planted Sentinel-03 with `power.loads[1].reference` `R1` → `R999` (`LoadNamesUndrawnPart`), and → `SW1` (`LoadPartOffRail`).
    - The emitted board is byte-identical to main's (`1a1bad12…`, 97 s).
    - `extract` refuses both in 0.2 s, at load 20.7: `SupplySinkUncounted`, "R1 (Device:R) is on `VDD_3V3`, and no `power.loads` entry names it", exit 2.
    - In `verify` that is the `extract` gate, so these rows are "after a gate, by another kind".
    - The sentinel-02-power plants above refuse at `extract` earlier still, on the base's own `TranslatorPinUnbounded`. So they show nothing about the end.
  - **When every drawn part stays counted, no gate refuses it.** #512's Sentinel-03 is that case: the load named the tied monitor, a drawn part, off its rail. It passed `bench-package-s03` end to end on CI (`AET-WO-4424.FEEDBACK.md:236-241`). That is the false pass.
  - **The cells below read "never" for the second case.** I did not spend a full plain `verify` in the image (Kani's ~15 GiB) to show either case to the end again.
- **The reverse direction, recorded and not built.** `verify` refuses `ConditionAcknowledgementStale` (`readiness::stale`, `verify.rs:2327`), which `validate` never checks.

## Kinds no specification can plant (61), named

The match in step 1 covers them, but no plant reaches them. Because both commands share `parse_spec`, a later table that makes one reachable is refused identically. Each is a row of `kinds.tsv` with its construction site.

- **33 only from `SolvedTopology::validate`** (`lib.rs:4855`), for example `UnsupportedClock`, `TimerShared`, `DuplicatePin`, `PinSpeedMismatch`, the `SpiDevice*`/`I2cDevice*`/`Analog*` kinds, `LoadAboveSpeedTable`, `RateAbovePinSpeed` and `RiseTimeBelowPinSpeed`.
- **2 only from `ardupilot_clock::hold`** (`main.rs:2212`, not `validate`): `ForeignClockNotArduPilots`, `ForeignClockOscillatorUnsupported`.
- **4 only from a malformed compiled-in table:** `PartsTableInvalid`, `PowerPartsTableInvalid`, `OutputSpeedTableInvalid`, `RadioTableMalformed`.
- **22 reachable from `Specification::validate`, but only through a table row no committed table holds, or through words `solve` derives itself.** Each has a reason line in `plants/all.jsonl` (`"unplanted"`):
  - parts-table rows: `AdcOutputCurrentExceeded`, `BridgeForbiddenState`, `DcBiasBeyondCurve`, `HseGmCritExceeded`, `ImuAxesNotCited`, `OnTimeTooShort`, `SpiModeNotDriven`, `SupervisorBelowDeviceFloor`, `UnheldDuringReset`, and `ThermalViasZero`, `ThermalViasUnsourced`, `ThermalViaPitch`, `ThermalViaRingUnderRules`, `ThermalViaLayers`;
  - other guards: `BatterySideUnmodelled`, which an earlier refusal always shadows;
  - words the solver derives itself: `HseClockMismatch`, `VosLimitExceeded`, `PllOutputDisabled`, `PllReferenceNotInsideRange`, `PllVcoOutOfRange`, `PllVcoSelectMismatch`, `PllWordsUndecodable`.
- So the 342 IR kind strings are 279 planted + 2 planted another way (`VariantMissing` at the parse, `PartNotDrawable` at the `drawable` check) + 22 + 33 + 2 + 4.

## `roadmap.md:1446`, the two late refusals

- **`bench-package-s03-bound` runs no `verify`** (`ci.yml:671-727`: build, `emit`, `check fill --expect`, `extract` with `s03-expect.py windows`). The 42-minute `verify` is `bench-package-s03`'s. Neither reaches `monitor_untapped` on Sentinel-03, which has bound U30 and U31.B through R92 since `4424`.
- **Main's last three green runs, by step** (`gh api …/runs/<id>/jobs`; seconds):

| run (main) | `-bound`: pull | build | `emit` | `check fill` | `extract` + windows | total | `bench-package-s03`: `verify --fab-out` | total |
|---|---|---|---|---|---|---|---|---|
| 51738758231 (`de3c4adb`) | 28 | 73 | 206 | 7 | 1,548 | 31.2 min | 1,993 | 35.1 min |
| 51712907239 (`c453e18f`) | 41 | 94 | 279 | 10 | 1,713 | 35.7 min | 1,774 | 31.4 min |
| 51708509341 (`a8a4c415`) | 37 | 89 | 304 | 10 | 1,621 | 34.5 min | 1,943 | 34.3 min |

- **`monitor_untapped` cannot be judged from the specification.** `tap::judge` (`tap.rs:485`) reads the routed copper, and `tie_unfitted` (`extract.rs:492`) reads the drawn footprints. Its message carries per-side copper reasons. **It stays late, named** (`AET-WO-1920.md:101-102`).
- **`SupplyTerminalMissing`** (read in `crates/aethelgard-eda/src/supply.rs`; ten sites):
  - **From the specification and the tables only:**
    - no regulator outputs the limited domain (`:2037`, `:2047`, and `:1706` in `fanout`);
    - the regulator's part is not in the power parts table (`:1796`), or has no pin of that name (`:1803`);
    - a part kind the gate does not model (`:1857`).
    These are almost surely shadowed by `Specification::validate`'s power checks (`DomainWithoutSource`, `PowerPartUnknown`; planted above), so they never fire after a `validate` that passes. Not measured case by case.
  - **From the drawn design, which `validate` already draws** (`schematic::design`'s parts, `:1928`):
    - no MCU in the design (`:1934`);
    - the limited domain's load has no pin on `side` (`:1976`), read from `pads_of(board, &mcu)`. The same nets are in `Drawing::drawn_nets()`, which `loads_drawn` reads at `validate`. Equal for an emitted board by construction, since the board's nets are the design's conns, but not proved here.
    The second is the case `supply_tier1.rs:241` (`a_limit_on_a_domain_the_load_does_not_use_is_refused`) holds. It could be judged in the shared check from the drawing it already builds, with the same kind and message.
  - **From the read board only:**
    - the SW pad has no net (`:1820`);
    - no inductor joins SW to the domain (`:1836`);
    - `pad`/`to_refused` (`:2049-2050`).
    These stay late, named.
  - **The test the row names** no longer pays a full extract since `1920` O3. It pays the shared emit of the unsplit board (`supply_tier1.rs:66-69`). Moving its case to `validate` lets it run on the specification alone.
  - **The code that would move is in `aethelgard-eda`'s `supply.rs`, outside this work order's fence.** The check that would replace it at `validate` is in the fence, in `main.rs`. Q5.
- **So the time saved on `bench-package-s03-bound` will be about 0.** Nothing in it is a refusal the specification can judge: it is the passing Sentinel-03 path. The acceptance line ("measured, on this PR's CI against main's last three runs") will be reported against the table above.

## `roadmap.md:1570`, rails below 3.3 V

- **No committed specification or fixture puts a part with a nonzero `power_up_us` on a rail below 3,300 mV** (read across `examples/`, the tests' fixtures, `spike/`, `ci/`, `fab/`).
  - The two with devices below 3.3 V carry only zero-wait parts: `imu-baro-1v8.json` (BME280, ICP10111, ICM20948 × 2 on `VDD_1V8`, `board.drawn: false`) and `sentinel-02-power.json` (U5 ICM20948 on `VDD_1V8`, behind crossing U13).
  - So a refusal keyed on "nonzero wait and nominal below 3,300 mV" changes no committed test's outcome.
- **Where the under-wait is reachable today, measured:**
  - **On the MCU's rail:** `sentinel-01-ext-bmp581.json` with its one domain at 2,850 mV validates (exit 0).
    - The flash's 2.7 V floor and the MCU's 2,680 mV floor stop it lower: at 2,800 mV the flash refuses with `SupplyOutsidePart`, and at 1,900 mV the MCU with `DomainOutsideConsumer`.
    - Step 5a holds every I2C device on `mcu.supply`.
    - At 3,299 mV it validates too.
  - **Behind a crossing, both wait parts are already refused:** BMP581 by `PartOnWrongBus` (it is I2C only), and ICM42688P by `OutputDelayMissing`.
  - So the live window is a power-up part on the MCU's own rail from about 2.83 to 3.299 V nominal.
- **Commands that reach `power_up_us`:**
  - `generate --spec`, **measured**: the 2,850 mV board's firmware writes the same 2,341 µs wait as the 3.3 V board's (`main.rs:238` of the generated crate). The two trees differ only in the specification's sha256.
  - `verify` in every mode, **read**: `generated` at `verify.rs:2297`, then `ledger::twin_limits` at `:2310`. That is its only caller (`ledger.rs:2166` → `wait_rows` → `:1926`).
  - `prove --spec`, **read**: `generated_board` (`main.rs:1841`) → `generate::board_tree`.
  - **Not** `validate`, `solve` or `emit` (measured: exit 0 and no wait on the 2,850 mV board). Not `extract`, `simulate`, `campaign` or `generate hwdef` either (read).
  - The MCP surface spawns these same subcommands.
- **`firmware.rs:489`/`:525` cannot see a device's rail.**
  - The solved devices carry no supply (`solve.rs:1503`, `:1531` drop it).
  - `SolvedPower`'s consumers carry a name string and the part's floor, not the rail.
  - With `power: null` there is no device-to-rail fact at all, except per line.
    - `analog_lines[net].domain_millivolts` is the I2C bus's domain's **nominal** (`solve.rs:1494`), and each `analog_lines` entry names its `bus`. So an I2C device's nominal rail is `analog_lines[l].domain_millivolts` for the lines whose `bus` is the device's `bus` (`SolvedI2cDevice.bus`, `lib.rs:1007`). This is in the topology now, with no plumbing.
    - `spi_lines[net].vdd_min_millivolts` is a **minimum**, not a nominal (`solve.rs:1590`). An SPI device's nominal rail is not in the topology.
  - svd-hal may not read `Specification` (`RUL-16`).
- **Q1 on the bus.**

## `AET-WO-4424.FEEDBACK.md:183`, `--rows`

- **Measured in the pinned image** (`capped-run`, 8 GiB, swap 0; load 21.8). `check fill --rows` on `main`'s Sentinel-03 board (emitted on the host in 87 s; sha256 `1a1bad124c07bcf3`, the one the TSV names) takes 7.1 s.
- It writes 289 rows. The `a3` block holds 290. `diff` is exactly one line, its 8th: `sense	U32.1	GND	F.Cu`.
- **The fix needs no new input.** `fill.rs:115-125` already holds the prepared tree and the stack, and reads the board as `extract` does only under `--expect`.
- **Q3 on the bus** (the TSV's header lines 8–9).

## Wall time of the checks

On `examples/sentinel-03.json`, over three runs at load 33: `validate`, all five checks included, takes **0.12–0.13 s**, and `solve` 0.03–0.04 s. A second solve before `verify`'s own costs nothing measurable.

## Predictions that failed

- **P1 1** (count): I predicted 301 planted IR rows; 279 were. **22 IR kinds are reachable from `Specification::validate` but not plantable** from any specification with the committed tables. This is a measured value the predictions did not state (§7).
- **P3 21** (the plant): I predicted a BMP581 on a 1.8 V rail. `validate` refuses one with `DomainOutsideConsumer` (the MCU's floor), and behind a crossing with `PartOnWrongBus`. The live window, about 2.83 to 3.299 V on the MCU's own rail, is a measured value the predictions did not state (§7). The row's own 1.8 V example is already refused today.
- **P1 11:** I predicted `validate` on Sentinel-03 at 3–15 s, with `drawing_holds` under 10 s. It measured 0.13 s in all. `Drawing::of` places nothing.
- **P2 14:** the `-bound` job's steps.

  | step | predicted | measured |
  |---|---|---|
  | total | 38–46 min | 31.2–35.7 min |
  | build | 4–8 min | 1.2–1.6 min |
  | `emit` | 1–2.5 min | 3.4–5.1 min |
  | `check fill` | 8–15 min | 7–10 s |
  | `extract` + windows | 20–28 min | 25.8–28.6 min, within the range |

  `bench-package-s03`: predicted 38–50 min, measured 31.4–35.1 min.
- **P1 10** (stated as unsure in the prediction): `drawing_holds` does judge a `board.drawn: false` board. `validate` refuses `LoadPartOffRail` on it; plain `verify` does not.
- **Held:**
  - P1 1 (every planted row `same: yes`) and P1 2–9 and 12, as predicted, including the two `same: yes` check rows and the no-ledger case's kind (solve's own);
  - P2 13 and 15;
  - P2 16, in part: the split is restated above from my own reading;
  - P3 18–20 and 22;
  - P3 21's command list (generate measured, verify and prove read);
  - P4 23–24.
