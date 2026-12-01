# AET-WO-4418 (1): results, and the stop

**Base** `main` 4ff7fdea. **Predictions** committed first at 26aa9687 (`PREDICTIONS.md`). Every row says **ran** (a command on Furnace, its `ANSWER` line in `out/`) or **read** (code at 4ff7fdea, `file:line`). The probes are in `probe/`; their raw output is under `out/`.

Changes to the probes after the predictions were committed, each before its result was used:
- `cost.py`'s I1 refusal threshold was 10³ too high (`t·10¹³` for `t·10¹⁰`); the printed rise times were right. The I1 cost below is from the corrected script.
- `host.sh`'s first run stopped at its own mutation check (a jq binding error) before any CLI ran.
- `image.sh`: `check erc` takes `--schematic` (the first E1 run was a usage error, exit 64); the first V5 run was refused `BridgeUnavailable` (exit 4: my build had not built `bridge/`), so `build` now builds it too; `t1` and `t1-sweep` were added for T1 when the `verify` verdict turned out to carry no device times.

## 1. Each high finding on `main`

| Id | How | Result | Against the prediction |
|---|---|---|---|
| **V5** | ran | `verify --spec examples/sentinel-02-bench.json`, no `--scenarios`, in the image (192 s): **`"verdict":"pass"`, exit 0**. Gates erc, drc, support, extract, prove (9), build, simulate all `pass`; the `ran` table says `campaign` off by `--scenarios` and `attribute` off. No fault campaign ran, and the top-level word is `pass` | as predicted |
| **V1** | read | `foreign.rs:588` and `:1673` build `Finding::info`; `verdict.rs:1141` `pass` = every finding `info`. No integration test, no CI run reaches either finding on a DShot board but `ci/foreign-judge.sh`'s three S03 cases, which assert their absence by hand | as predicted (read). No live PWM run: it needs an S03 ArduPilot built without `defaults.parm` |
| **V2** | read + 4421's captures | `foreign.rs:3685`: armed = the first `HEARTBEAT` with `SAFETY_ARMED`. In 4421's S03 runs at 7a510862: `s03-arm` and `s03-dshot` (armed by MAVLink) end with **throttle 248 on all four positions**; `s03-reboot` (MAVLink armed `null`) ends with **0 on all four**. The model-side signal exists and agrees on all three; nothing judges it | as predicted |
| **F1** | ran | decoy (680 bytes, one read-only section holding the real build's 308-byte `gpio_default_config`, no code, `e_entry` 0), no `hwdef.h`: **exit 0, `ok:true`, `"elf only"`, `identity: "not judged: no hwdef.h"`** on both kits (Sentinel-03 at 7a510862 with its `defaults.parm`; Sentinel-02 at 4400h). Control: each real ELF with its `hwdef.h` exits 0, `"elf and hwdef.h agree"`, `identity: "judged"`. The decoy **with** the real `hwdef.h`: exit 3, `SymbolMissing` | as predicted, both kits (the S03 alternative, a ROMFS refusal, did not happen) |
| **F2** | ran | Sentinel-03 with `hse.external` 16 MHz: `solve` and `generate hwdef` exit 0; with `core_supply.mode: bypass`: the same. **0 non-comment lines** differ from the crystal/LDO board's `hwdef.dat` in either case | as predicted |
| **I1** | ran | `sentinel-01-minimal`, `pull_up_ohms` 4,000,000,000: `validate` `{"ok":true}` exit 0; `solve` exit 0 | as predicted |
| **I2** | ran | Sentinel-03, U4's load deleted (21 of 22 loads left): `validate` exit 0. Every load at 1 mA (6 values moved): exit 0 | as predicted |
| **I3** | ran | Sentinel-03, load caps `[1, 1]` fF: exit 0. `startup_max_us: 1`: exit 0 | as predicted |
| **I4** | ran | Sentinel-03, U10's acknowledged junction loss 1170 → 1 mW: exit 0. Drift confirmed: `examples/sentinel-03.json:2682` says "U11's 550 mW"; U11 declares 570 | as predicted |
| **I10** | ran | **path-dependent.** `mcu.part` set to `BMP581`, `STM32H999XX` or `NOTAPART`: `sentinel-01-minimal` refuses `PowerPartUnknown` (id the part), Sentinel-03 refuses `PowerPartUnknown` (id `mcu`), but **`sentinel-02-bench` and `fixtures/spi-only.json` validate, exit 0, for all three names** | **differs**: I predicted exit 0 on `sentinel-01-minimal`; it refuses there. The finding holds on the boards with neither a power tree nor the path minimal takes |
| **T1** | read + ran | Read: `BMP581.cs:61-69` and `ICM42688P.cs:78-84` `Reset()` set `resetUntil = 0`; only soft reset sets a dead time (2 ms and 1 ms). Ran: our own generated firmware for sentinel-02-bench (`generate`, `build`, `simulate --for`), the window swept from 20 µs to 20 ms. The verdict carries no stamps, so each identity read is bracketed by the shortest window that witnesses it: **U7 (BMP581) before 20 µs, U5 (ICM-42688-P) between 20 and 50 µs** after reset release (`out/t1-sweep.txt`). The full 100 ms boot passes | as predicted, and sharper: both reads land in the first 50 µs |
| **T2** | read | `boot.rs:838-845` lists them unobservable; `renode.rs` `logged_sources` logs serial ports' GPIO, `rcc`, `pwr` only. Generated firmware writes `BDTR.MOE` (`svd-hal board.rs:4473`) and the whole `OTYPER` (`:3784`); `BKE` never | as predicted (read) |
| **E1** | ran | `emit` of `sentinel-01-minimal` (host), `check erc --schematic` in the image (KiCad 10.0.7). Control, the emitted bytes: **exit 0 `pass`**. One embedded pin retyped `bidirectional` → `passive` (a symbol that is no longer the pinned library's): **exit 0 `pass`**. Every embedded pin retyped `output` (185 changed): **exit 1 `fail`** (KiCad exit 5): KiCad judges the embedded types, and nothing compares them with the library | as predicted |

## 2. The twelve called fixed

| Id | At 4ff7fdea | How | Where it goes (lean) |
|---|---|---|---|
| D9 | present: `docs/architecture.md:495-508` still draws parasitics into a lock-stepped twin | read | protected: FEEDBACK, the architect's docs PR |
| T6 | present: `twin/src/platform.rs:884-967` emits the PWR as a `Python.PythonPeripheral` script; `RUL-06`/`RUL-12` say none is generated; four tracked `.py` outside `spike/` | read | protected (the rulings): FEEDBACK. A C# PWR model moves every platform golden: its own work order if ruled |
| D3 | present: `README.md:33` pins the spec at 10806528 | read | protected: FEEDBACK |
| E4 | present: `eda/src/rules.rs:166-167` writes two minimums, `"rule_severities": { }` | read | backlog row (DRC, outside "the ERC check" in the fence) unless ruled in |
| F6 | present: `svd-hal/src/board.rs:4760`, `:4917` (and more) `belt-and-suspenders: … restates` | read | svd-hal is outside the fence, and the label puts the code out of bounds for reduction: **ruling** |
| I6 | present: `ir/src/lib.rs:3397` `declared_radio_modules` documented "fenced as `declared_connectors` is"; no `clippy.toml` lists it; `rul16_fence.rs:41` asserts exactly five; the CLI calls it at `main.rs:999`, `:1077` | read | the fence's sixth path breaks the CLI's two callers; carrying radio modules in `SolvedTopology` bumps the solved version (20 → 21): its own stage or backlog, **ruling** |
| D6 | present: **six** read sites, as the audit says: `ir/tests/pin_devices.rs:86`, `cli/tests/hwdef_tier1.rs:40`, `cli/tests/ledger_tier1.rs:584`, `svd-hal/tests/kernel_scar.rs:104-105`, `svd-hal/tests/motor_outputs.rs:284` | ran (grep) | move the three fixture families under the crates; the svd-hal sites are outside the fence. (A reader of mine reported two; the full grep finds the audit's six) |
| T9 | **partly fixed**: `replay_is_linear_in_events` bounds hashed bytes since 7a510862 (#455); `two_emissions_are_byte_identical` (`twin/src/analog.rs:188`) still compares a pure function with itself; `ModelPinMismatch` (`cli/src/main.rs:3335-3345`) is still reached by no test and is labelled `belt-and-suspenders` | read | delete the vacuous test in the twin stage; `ModelPinMismatch`: **ruling** (test it or delete it; the label forbids the reduction pass touching it) |
| T5 | present: `chaos/src/replay.rs:118` caps `Event::Record` only | read | `aethelgard-chaos` is outside the fence: backlog row |
| C3 | present: `ci/shard.sh:386` `-ge` | read | `ci/` is outside the fence: backlog row for the CI owner |
| I10 | present, path-dependent (§1) | ran | the specification stage |
| V4 | present (§3) | read | stage 1 |

## 3. Cost of each proposed rule on the committed boards

`cost.py` over the 40 committed version-35 specifications (38 under `examples/` and `crates/`, 2 in `spike/4300j/open/`; `out/cost.txt`).

| Rule | Refuses | Near its bound |
|---|---|---|
| **I1** 0.8473·R·C_max ≤ t_rise, C_max and t_rise the declared SDA/SCL constraints | `examples/invalid-zero-domain.json` only (400 pF: 745.6 ns against 300), which `validate` already refuses earlier (`ZeroNominalVoltage`), so **no board moves** | `fixtures/d1-24-i2c.json`: 2.2 kΩ, 150 pF, 279.6 ns against 300 (ceiling 2,360 Ω). Every other bus: 186.4 ns (2.2 kΩ, 100 pF) or 847.3 ns against 1000 (the 10 kΩ `EXT` bus at 100 kHz) |
| **I2** a device on a regulated rail with no load naming it is refused (`supply_current_not_counted`, a screen today, made a refusal) | **`crates/aethelgard-ir/tests/fixtures/sentinel-02-power.json`**: U5 (ICM20948 on `VDD_1V8`) has no load naming it; the rail carries an **anonymous** 20 mA load (`reference: null`). Read by `verify.rs:3780`, `:4785`, `:4831`, `hot_plug_tier1.rs:24`, `load_references_tier1.rs:75`. **A committed board refused: stop** | Sentinel-03 and `sentinel-03-radio`: none missing |
| **I3** CL − S ≤ C1·C2/(C1+C2) ≤ CL | with S = 0: **Sentinel-03**, `hse-crystal-16`, `sentinel-03-radio` (ABM8AIG CL 12 pF; 18/18 pF caps give 9 pF series). With S ≥ 3 pF: none. **S is held nowhere: stop** | — |
| **I4** each acknowledgement carries its condition's text hash | every acknowledged file moves once: Sentinel-03 (103), `sentinel-03-radio` (75), `sentinel-01-ready` (3) = 181 hashes. Sentinel-03's U11 reason (550 mW against the declared 570) is **real drift the rule exists for** | — |
| **V1** both foreign DShot findings become errors | no committed run moves: the three S03 runs (12 s, DShot from about 5.3 s) already assert frames on TIM1 and no `motor_protocol_unmet`. `sentinel-02-own.json` declares **no motor output** (`motor_outputs: []`), so no rule keyed on a declared protocol ever fires on the CI foreign judge's other board. 8 committed specs declare DShot600; only Sentinel-03 runs foreign firmware | — |
| **F2** `generate hwdef` refuses `hse.external` and `core_supply.mode: bypass` | `examples/sentinel-02-bench-hse8.json` and `fixtures/hse-external-8.json` (external HSE; none in bypass). Readiness calls `aethelgard_hwdef::generate`, so neither can be packaged; neither is today (no package rests on either) | — |
| **F1** `ok` only with identity judged; no executable `PT_LOAD` refused | no CI run: `container/ardupilot-pinout.sh` passes `hwdef.h` and requires `"elf and hwdef.h agree"`. Tests that run without `hwdef.h` and expect 0 move (`pinout_tier1.rs`, `cli_backlog_tier1.rs:795`, MCP's `check_pinout`) | — |
| **E1** embedded `lib_symbols` must equal `library::symbol(lib_id)` | none: emitted schematics embed `library::symbol` verbatim (`schematic.rs:2412`, `:2486`); `container/fixtures/erc-*.kicad_sch` embed none | — |
| **V5**, **V4**, **V2**, **T2** | no board (§4) | — |
| **T1** a power-up dead time in both models' `Reset()` | **every committed board with either sensor, on our own firmware**: their identity reads land at under 20 µs and 20–50 µs. 11 committed specifications carry them: `examples/sentinel-01-ext-bmp581`, `sentinel-02-bench`, `sentinel-02-bench-hse8`, `sentinel-03`; fixtures `hse-crystal-16`, `hse-external-8`, `logger-4600`, `sentinel-02-own`, `sentinel-02-shaped`, `sentinel-03-radio`; the `i2c-spi-bench` template. **A stop** | whether the model's t = 0 is the sensor's power-on depends on how long the shared rail is up before the MCU leaves reset, which no specification declares: held nowhere |

## 4. The rules proposed, where each sits, and its planted input

| Finding | Rule | Where | Planted input (must fail) | Mutant it kills |
|---|---|---|---|---|
| **V5** | `verify` with no campaign is `not_verified`, reason `NoCampaign`, exit 7; on a board not drawn `DrawsNoBoard` keeps precedence (lean) | `verify.rs` `outcome`, `passes`, `conclude` (:2670-2737); the reason table `main.rs:3758` | `verify --spec examples/sentinel-02-bench.json` | `outcome` ignoring the campaign flag |
| **V4** | a fifth precondition row `fabrication_ready`: `met` when readiness ran and passed (`--fab-out`), `not_judged` under `--rebind` and `--against-fab`; the verdict carries the same field inside its hashed bytes | `verify.rs` `preconditions` (:203-242), `fab.rs`, `rebind.rs` | a `--rebind` package: its manifest says `not_judged` | a rebind writing `met` |
| **V1** | `foreign_motor_protocol_unmet` and `foreign_dshot_silent` are errors; a declared-DShot timer whose PSC or ARR was not read is a finding, not silence (the swallowed-refusal case) | `foreign.rs:565-598`, `:1607-1690` | unit: the judge on S03's motors with a PWM end state (`psc(1000)`, ARR 0x4E1F) and with no transfer; live: S03 ArduPilot built without `defaults.parm` (one ArduPilot image build) | `Finding::plain` → `info` on either |
| **V2** | armed witnessed model-side: the first DShot frame on a declared motor position with throttle 48–2047 (a throttle, not a command); the MAVLink heartbeat stays, labelled `self_report`; disagreement between the two is a finding | `foreign.rs` `dshot_report` (:651-780: keep the first throttle ≥ 48 per position, its time), `witness_report` (:3789-3913) | an input run whose heartbeat says armed while every frame is 0 (unit, from a captured transfer log) | the threshold 48 → 0; the cross-check removed |
| **F1** | `ok` is false unless `hwdef.h` was given and identity judged: a named finding `identity_not_judged`; an ELF with no executable `PT_LOAD` (no `PF_X`) refused `ElfHasNoCode` | `pincheck/src/lib.rs:739-757`, `pinout.rs:153`, `pincheck/src/elf.rs` | `probe/decoy.py`'s ELF | `ok: findings.is_empty()` restored; the `PF_X` test inverted |
| **F2** | `generate hwdef` refuses `hse.external` (`HseBypassNotGenerated`) and `core_supply.mode: bypass` (`CoreSupplyNotGenerated`, svd-hal's name) | `aethelgard-hwdef/src/lib.rs` near :475 | the two F2 specifications | either refusal removed |
| **I1** | 0.8473·R·C_max ≤ t_rise in integers (8473·R·C_fF ≤ t_ns·10¹⁰), per bus, C_max and t_rise the declared SDA/SCL constraints, after the floor | `ir/src/lib.rs` beside :3535 | 4 GΩ; and R = ceiling + 1 Ω on `d1-24-i2c` (2,361 Ω) beside R = ceiling (2,360 Ω) passing | `>` → `>=`; the factor's constant |
| **I2** | the `supply_current_not_counted` screen becomes a refusal `SupplyCurrentNotCounted` | `ir/src/power.rs:4984-5003` | U4's load deleted | screen restored |
| **I3** | CL − S ≤ series ≤ CL, S a declared, sourced stray allowance | `ir/src/clock.rs:550` | `[1, 1]` fF | lower bound removed |
| **I4** | `acknowledge_conditions[].condition_sha256`, the sha256 of the condition's rendered text; a mismatch refused by name at readiness and at `verify` | `ir/src/lib.rs:298`, `:4318`; `cli/src/readiness.rs:149-163`; `verify.rs:2325` | U10's loss at 1 mW with the 1170 mW hash | hash compared to itself |
| **I10** | an MCU part with no pin-table row refused in `validate` whatever the power path | `ir/src/power.rs:1604-1611` and validate step 2 (`lib.rs:4410`) | `sentinel-02-bench` with `mcu.part: NOTAPART` | the early `Ok(())` restored |
| **T2** | I2C pins' `OTYPER` must be open-drain and TIM1/TIM8 motor outputs must see `BDTR.MOE` written 1, judged from the write log as `judge_pwr` does; both leave `unobservable` | `cli/src/renode.rs:790-806` (`logged_sources`), `serial.rs`, `twin/src/boot.rs:838-1054` | a generated board crate with one I2C pin's OTYPER bit cleared; one without the MOE write | either judge's comparison inverted |
| **E1** | each embedded `lib_symbols` symbol equals `library::symbol(lib_id)`, structurally, else `SchematicSymbolNotLibrary` | `eda` (after `parity::flat`, `kicad.rs:166`) | `e1-retyped.kicad_sch` | the comparison skipped for one symbol |

## 5. The specification version

Only **I4** needs a new field (and **I3** if its stray is a declared field). `versions.rs`'s rows carry a `rules` column for "refusals this version added that judge content an older file could already hold" (version 30 lists 16), so every new specification refusal (I1, I2, I3, I10, I5's positional arrays, I8's constraint on a domain) belongs in the one bump's row. **One bump, 35 → 36, for the whole work order**, in one stage. Its mechanical part (40 `schema_version` lines, 181 acknowledgement hashes, the ui snapshot dirs that name the version, the ir README paragraph) is counted apart from the 600-line budget, as the bump's own commit.

## 6. V2 and T2: their size

- **V2:** about 150–200 lines with tests, inside `foreign.rs` (two regions outside 4417's guarded code, :1088-1095 and :6343-6409). The evidence exists in today's runs (§1). **Lean: a stage of this work order, not its own.**
- **T2, OTYPER and MOE:** about 150–250 lines (two more logged sources, two comparisons, the `unobservable` list and its verdict field). Needs no DMA model and no file 4421 holds. **Lean: a stage here.** **T2, `TIMINGR`:** judged against what? The solver's value is the generator's value (`INV-07`): **lean: backlog**, with a ruling on its independent source.

## 7. Staging (each green alone, each under about 600 lines but the bump's mechanical commit)

| Stage | Contents | Lines (est.) | Depends on |
|---|---|---|---|
| 1 | V5, V4 | 250 | the rebind ruling (Q2) |
| 2 | F1, F2 | 250 | — |
| 3 | E1 (+ E2's bound on every number the eda reader takes, `route/read.rs`) | 200 | — |
| 4 | V1 (+ V9's two stale rule rows) | 150 (+ an S03 PWM ELF if ruled) | merge `main` first (4417 owns the guarded path in `foreign.rs`) |
| 5 | V2 | 200 | stage 4 |
| 6 | T2 OTYPER + MOE; T9's vacuous test deleted | 250 | 4421 merged (the twin crate's tests) |
| 7 | I7 (silicon's own HSI budget), I9 (one constraint index): no refusal, no bump | 150 | — |
| 8 | the bump 35 → 36: I1, I2, I3 (if ruled), I4, I5, I8 (constraint on a domain), I10 | 450 + mechanical | Q4, Q5, Q7; last, after every stage that touches a fixture |

## 8. The stop: questions for the ruling

1. **T1 refuses committed boards, and is outside this fence.** Our own firmware reads the BMP581's identity under 20 µs and the ICM-42688-P's 20–50 µs after reset release (§1), so a datasheet dead time in `Reset()` fails all 11 committed specifications carrying either sensor. Whether the model's t = 0 is the sensor's power-on also depends on the rail-up-to-reset-release time, held nowhere. The fix is a power-up wait in the generator (`svd-hal/src/board/firmware.rs:1020-1040`, outside the fence), the two models' `Reset()` (inside), and their pins in `twin/src/model.rs` (`OWN`, beside 4421's `OWN_PERIPHERALS` line). Both datasheet power-up times are **held nowhere** (bench rows: BMP581 power-on to first register access; ICM-42688-P start-up to register read/write). **Lean: its own work order after 4421 merges, with svd-hal's firmware generator in its fence.**
2. **V4 and the ordered board.** A fifth precondition row moves `fab/sentinel-01-bench/package/MANIFEST.json`; `rebind.rs:11-12` refuses a moved precondition row, and `--fab-out` refuses Sentinel-01 on readiness (`board.stackup.fab_tolerances`). `ORDERED.sha256`'s ten files do not move. **Lean: `--rebind` admits exactly the addition of `fabrication_ready: not_judged`**, named in its doc, which is the truth about that package.
3. **V1's acceptance says `verify`.** `verify` takes no foreign firmware (`verify --help`); the foreign judge is `simulate --foreign`. **Lean: the acceptance reads `simulate --foreign`**; is a live planted PWM run (an S03 ArduPilot built without `defaults.parm`, one ArduPilot image build) wanted, or the unit-level planted input only?
4. **I2 refuses `crates/aethelgard-ir/tests/fixtures/sentinel-02-power.json`** (U5 counted only by an anonymous 20 mA load on `VDD_1V8`). The fixture is not edited. Options: (a) the fixture's anonymous load names U5, with its source, by ruling; (b) I2 stays a screen (readiness already requires it acknowledged, `extract` refuses `SupplySinkUncounted`) and only the 1 mA half is pursued. **The 1 mA half needs a per-part supply current `parts.json` does not hold** (a bench row per part, or a datasheet column). **Lean: (a), and the 1 mA half as a backlog row for the parts table.**
5. **I3's stray allowance is held nowhere.** With S = 0 the rule refuses Sentinel-03 (9 pF series against CL 12 pF). Options: (a) a declared, sourced `mcu.hse.crystal.stray_femtofarads` in the bump; (b) wait for `4240c`'s `extract` stray bound. Pull derived from the mismatch needs a pullability figure no held datasheet prints (`clock.rs:101`). **Lean: (a), with a bench row measuring Sentinel-03's HSE offset.**
6. **I4 moves Sentinel-03**, and its U11 reason says 550 mW against the declared 570. **Lean: the bump stage corrects that reason's number as a listed board move with its cause, never silently**; readiness's refusal names the expected hash so an author can copy it.
7. **Outside the fence, each a backlog row unless ruled in:** F3 (pincheck's own cited table), F4 and F5 (Kani harnesses, generated by svd-hal), F6 (svd-hal, labelled belt-and-suspenders), T4 (a pull-up tolerance: a field on every bus, every campaign moves), T5 (chaos), T7 (per-consumer VDD minimums: parts data), E3–E6 (DRC and extract, not ERC), C3 (`ci/`), D6's svd-hal sites, I6 (radio modules into `SolvedTopology`, a solved-version bump), V5's second half (a bench record for each unmodelled device), V11, I11.
8. **Belt-and-suspenders, out of bounds for reduction:** F6's oracles and `ModelPinMismatch` (T9). Test, delete or keep: a ruling.
9. **Protected files** (FEEDBACK, for the architect): D9, D3, T6's ruling text.
