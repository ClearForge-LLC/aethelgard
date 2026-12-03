# AET-WO-4418 FEEDBACK

## Stage (1), 2026-12-01: measured, stopped

The table, the cost on the committed boards, the staging and the questions are in `spike/4418/RESULTS.md` (predictions first, `spike/4418/PREDICTIONS.md`, 26aa9687). This file holds what belongs to the architect.

**F1. Protected files (findings, never edited here).**
- D9: `docs/architecture.md:495-508` still draws parasitics flowing into a lock-stepped twin (`RUL-19`, `RUL-05` say otherwise).
- D3: `README.md:33` pins the quickstart's specification at commit 10806528.
- T6: `RUL-06` and `RUL-12` say no Python is generated; `aethelgard-twin/src/platform.rs:884-967` emits the PWR as a `Python.PythonPeripheral` script, and four `.py` files are tracked outside `spike/` (`ci/probe.py`, `ci/plant-s03-bound.py`, `container/debian-src.py`, `container/debian-gpl2.py`). Amend the rulings, or port the PWR stub to a pinned C# model (every platform golden moves).

**F2. This stage's own Python.** `spike/4418/probe/` holds three small Python probes (the decoy ELF, the ERC mutation, the rule-cost stand-in). They sit in `spike/`, as the audit's count of tracked Python excludes, and nothing outside `spike/` runs them.

**F3. A reader's claim, corrected by a full grep.** One of my read-only readers reported two `spike/` read sites for D6; a full grep finds the audit's six. Recorded so the D6 row is not read as half-fixed.

**F4. `verify`'s verdict carries no device times.** T1 had to be bracketed by sweeping `simulate --for` (a step witnessed in a run of window T happened before T). A stamp beside each witnessed step would make the next such question one run.

## The ruling, 2026-12-01T17:47Z: what it sends to FEEDBACK

**Held nowhere (Q1, T1; for T1's own work order).**
- BMP581: the time from power-on to the first register access it answers (datasheet, by revision and page).
- ICM-42688-P: the start-up time from power-on to register read and write.
- The interval from the shared rail's rise to the MCU's reset release on each board (a bench row: no specification declares it). Our own firmware reads the BMP581's identity under 20 µs and the ICM-42688-P's 20–50 µs after reset release, in twin time (`spike/4418/RESULTS.md` §1).

**Bench row (Q5, I3).** Sentinel-03's HSE frequency offset, measured, against the 30 ppm its crystal budget declares: it shows the load mismatch the stray allowance stands for.

**Backlog rows (Q7), each with its owner.**

| Finding | What | Owner |
|---|---|---|
| E2 | unchecked arithmetic on board coordinates in `eda/src/route/read.rs`; `overflow-checks` in the release profile | the router's work order (`AET-WO-4415`) |
| E3 | an `Edge.Cuts` slot inside a footprint, a footprint layer the reader does not model | eda extract |
| E4 | every DRC minimum and severity from the specification | eda DRC |
| E5 | one footprint reader, `extract`'s allowlist | eda |
| E6 | the decoupling rule's routed loop | eda support |
| F3 | pincheck's own cited table, not the IR's ordering functions | pincheck |
| F4 | Kani harnesses for USART `send` and `receive` | svd-hal proofs |
| F5 | the first scar's ordering for every CFG2 write | svd-hal proofs |
| F6 | the timer and USART oracles labelled `belt-and-suspenders` | svd-hal |
| T2 `TIMINGR` | judged against what: its independent source needs a ruling (`INV-07`) | the twin |
| T4 | a pull-up tolerance, the rise solved at R_max | ir (a field) and chaos |
| T5 | replay's raw events uncapped | chaos |
| T7 | each consumer's VDD minimum under droop | parts data and chaos |
| C3 | the tier-2 count a floor, not a set | CI |
| D6 | svd-hal's two `spike/4300j/open` read sites | svd-hal tests |
| I6 | radio modules into `SolvedTopology` (the fence's sixth accessor) | ir, cli |
| I11 | the legacy `SolvedTopology` compatibility arms, `mcu.hse_hz` | ir |
| V5, second half | a bench record or acknowledgement for each unmodelled device | cli verify |
| V11 | the panic hook located by the ELF's own symbol | cli foreign |
| I2, 1 mA half | a per-part supply current in `parts.json` | ir parts data |

**The architect's (Q9).** D9, D3 and T6's ruling text, listed in F1 above.

## Stage 1, 2026-12-01: the verdict's word (V5, V4)

Branch `wo/aet-4418-1-verdict` from `main` 54b2c769, ruled 2026-12-01T17:47Z.

**Built.**
- **V5.** `verify` with every gate passed but no campaign gate (no `--scenarios`) is `not_verified`, `reason` `NoCampaign`, exit 7 (`verify.rs` `outcome`, which now takes whether the campaign gate ran). On a board not drawn `DrawsNoBoard` is named first. A failed gate is still `fail`. The CLI README's exit-7 row and its `verify` line say so.
- **V4.** The package's fifth precondition, last, is `fabrication_ready`: `met`, or `unmet` naming readiness's first gap. Readiness is judged under every fab flag and refused on only under `--fab-out`, so `--against-fab` and `--rebind` derive the row honestly and a written package equals its own re-derivation. `--rebind` admits exactly that row, added once at the end, to a package that predates it (`rebind::without_new_ready`); the verdict's `fab.fabrication_ready` line says "judged, not refused on … met | unmet, first at <id>".
- **Q2 as built differs in one word from the ruling:** the row is `unmet` with its gap, not `not_judged`. `--against-fab` must say what `--fab-out` would, or every written package (`board_tier2`, `four_layer_fab_tier2`, `against_fab_tier2`, CI's s03-bound) differs from itself (bus, 2026-12-01T17:50Z).

**What moved.**
- `fab/sentinel-01-bench/package/MANIFEST.json`: the fifth row, `{"precondition":"fabrication_ready","state":"unmet","unmet":["board.stackup.fab_tolerances"]}`; nothing else. The committed bytes are the `write` dispatch's (run 46724355171 on ae476f4c). **`verdict_sha256` does not move** (b6097fae, as on `main`): the verdict line `verify` prints without the fab flags is unchanged.
- **The dispatch against my local re-bind (Furnace, the pinned image):** all 17 files identical but `MANIFEST.json`'s `verdict_sha256` line. Mine ran in rootless podman, where each gate's `sandbox.uid_boundary` is `false` (`uid_boundary_unmet: user_namespace`); CI's is `true`; the verdict line hashes it. A local re-bind's `verdict_sha256` is therefore never CI's: the dispatch is the source of the committed bytes, as ruled. `ORDERED.sha256` holds 10 of 10. Every other committed file is byte-identical, and so is every committed specification's `generate` output (the hash list taken from 4ff7fdea's binary at the stage's start).

**Mutants** (one per guard, against `verify::tests` and `rebind::`):
- M1 `outcome` passing a run with no campaign: killed.
- M2 the campaign read as always run: killed.
- M3 the readiness row ignoring its gap: killed (the planted `--against-fab` conclude).
- M4 any last row admitted, not only `fabrication_ready`: killed.
- M5 a committed `fabrication_ready` row ignored: killed.
- M6 the "after another entry" check removed: **equivalent** (no package has fewer than four rows; the text it would leave is refused by the comparison anyway). Kept for what it says.
- A mutant that refuses readiness under `--against-fab` too is killed only by CI's `bench-package` (Sentinel-01 is not ready), not by a unit test.

**Adversarial pass.**
- **A1: the row binds readiness's first gap.** A specification change that moves Sentinel-01's first gap moves the committed row, and `--rebind` then refuses it as it refuses any moved row. That is the rule working (the package was not re-judged), and it needs a ruling when it happens.
- **A2: a campaign that ran but judged nothing.** `NoCampaign` keys on the campaign gate being pushed; a campaign of one scenario is refused `CampaignCoverageShort` before any gate, and a pushed campaign that failed is `fail`. No path pushes a campaign gate with zero runs.
- **A3: `ci.yml:632`'s comment** still says the re-bind's "readiness not judged". `.github/` is outside the fence: a one-word fix for the architect.

**Reduction.** Two checks in `without_new_ready` that the writer's shape made redundant (M6's first form survived them) were removed.

## Stage 2, 2026-12-01: the firmware checks (F1, F2)

Branch `wo/aet-4418-2-firmware` from `main` ad7053b3, with `main` 11b12334 (stage 1, #460) merged in before its gate.

**Built.**
- **F1.** `check pinout` is never `ok` without `hwdef.h`: the identity judge cannot run, so the judgement carries `identity_not_judged` (under `check` `identity`) and exits 1 (`Judgement::without_identity`; the CLI calls it when no `--hwdef-h` is given). An ELF with no executable (`PF_X`) `PT_LOAD` whose file bytes hold `e_entry` is refused `ElfHasNoCode`, exit 3, before its table is read.
- **F2.** `generate hwdef` refuses an HSE declared `external` (`HseBypassNotGenerated`) and a core supply declared `bypass` (`CoreSupplyNotGenerated`) by name, after `OscillatorNotCited`. Readiness calls the generator, so neither can be packaged either.
- The pincheck tests' synthetic ELF's one segment is now read and execute (flags 5), as a firmware's text is; `no_code` and `entry` plant the two decoys. It is a generated test input, not a committed board.

**What moved.** Nothing committed: every committed specification's `generate` output, every `generate hwdef` file and every refusal's kind are byte-identical (hash lists from ad7053b3's binary and this head's). The two committed external-HSE boards (`sentinel-02-bench-hse8`, `hse-external-8`) keep `OscillatorNotCited`. CI's pinout step already passes `hwdef.h`.

**Mutants** (each killed): `PF_X` ignored; the entry point ignored (an executable segment that misses it); the code check skipped; `without_identity` leaving `ok` true; the CLI never calling it; either F2 refusal dropped.

**Adversarial pass.**
- **A1: the code check bounds the decoy, not the firmware.** A file with two executable bytes at its entry passes `ElfHasNoCode`. It still fails without `hwdef.h`, and with a real one the identity judge reads the ELF's serial and parameter tables, which a decoy must then forge too. What remains is the firmware's own word (F3, northstar §6): the foreign judge in the twin is what witnesses it.
- **A2: a `PT_LOAD` over the parameter-storage sectors** (the audit's third remedy) is not refused: it needs the storage pages `hwdef.dat` places, which pincheck does not read. **Backlog row, pincheck.**
- **A3: an external HSE at an uncited frequency** is refused `OscillatorNotCited`, not `HseBypassNotGenerated`: either names a declaration the file cannot state, and the first is kept so no committed board's kind moves.

**Reduction.** Nothing to remove: `loaded_offset`'s own program-header checks serve the other symbol reads (the identity judge's tables), which do not pass through `executes`.

**Held nowhere.** Whether ArduPilot and ChibiOS honour `STM32_HSE_BYPASS` and a bypassed core supply on this board is unverified on silicon (audit, "Unverified"); emitting them instead of refusing would need that, by bench row.

## Stage 3, 2026-12-01: the schematic's own symbols (E1)

Branch `wo/aet-4418-3-symbols` from `main` ad25df79, with `main` 33f8df4a (stage 2, #461) merged in before its gate.

**Built.**
- **E1.** `aethelgard_eda::parity::flat`, which `check erc`, `check drc --schematic`, `check support` and MCP's `check_erc` all read a caller's schematic through, now refuses a schematic whose `lib_symbols` holds anything but the vendored library's symbols exactly as `library::symbol` of their names gives them: `SchematicSymbolNotLibrary`, exit 3, `id` the embedded name, before any tool runs. This covers a retyped pin, an edited copy under a name the library lacks (KiCad's `lib_name`), and a list there that is not a symbol. The comparison is of the parsed tree, so spacing never matters; a quoted atom does.
- **The strict fence.** A gate module may not look into a raw tree (`strict_fence.rs`), so the comparison is `strict::Node::same`: equality of the whole list, which picks no child. `strict_fence.rs`'s pinned method list names it.
- The CLI README (the exit-3 kinds, the parity list, a paragraph under `check erc`) and the eda README's `parity` row say so.

**What moved.** Nothing committed. The hash list from ad25df79's binary and this head's (every committed specification's `generate` and `generate hwdef` output, every refusal's kind, every file under `fab/`) is byte-identical. All 30 schematics those specifications emit get past the new check (on the host they stop at `ToolMissing`, the step after it). Stage (1)'s two inputs are refused: one MCU pin retyped `passive` (`MCU_ST_STM32H7:STM32H753ZITx`) and every pin retyped `output`.

**Mutants** (one per guard, against `parity::tests` and `uid_boundary_tier1`; each confirmed to compile):
- M1 the comparison skipped: killed.
- M2 a name the library lacks passed: killed (the `lib_name` plant).
- M3 the check removed: killed (the unit plants and tier 1's retyped emitted sheet).

**Adversarial pass.**
- **A1: a placed symbol with no embedded copy** (measured; no backlog row). The rule judges what is embedded, so a deletion is not refused. In the pinned image (KiCad 10.0.7), the emitted Sentinel-01 sheet with the MCU's embedded copy removed fails ERC with 161 errors, and with `lib_symbols` emptied it fails with 467: the pins are gone and every wire to them dangles (`unconnected_wire_endpoint`, `pin_not_connected`). The control passes. `check erc` writes no `sym-lib-table`, so KiCad has no library to fall back to. A deletion fails safe. A sheet that also deletes every wire to the part is another circuit, which parity judges against its board.
- **A1b: pin alternates.** A placed symbol can choose a pin's alternate function, and that alternate's type, without touching `lib_symbols`. The vendored library has 995 alternates, all on `STM32H753ZITx` and all `bidirectional`, so choosing one cannot retype a pin.
- **A2: a schematic KiCad has saved.** KiCad 10 may rewrite an embedded symbol when it saves. A sheet edited and saved in KiCad is then refused, even if no pin moved. That is the rule as ruled (the gate judges the library's symbols), and the README says "each exactly as `emit` embeds it".
- **A3: the container fixtures** `erc-clean` and `erc-dangling-label` embed no symbols and are unaffected; `container/smoke.sh` runs `kicad-cli` directly, not the gate.

**Reduction.**
- **Kept, though no test reaches it:** an unusable vendored library is `LibraryCorrupt`, a tool error, not `SchematicSymbolNotLibrary`. `check erc` copies no library, so this is its first read of one, and folding the two (tried) would blame the caller's schematic for a corrupt build.
- A check for bare atoms in `lib_symbols` was removed: KiCad refuses to load such a file, so it cannot pass.
- A filter on the item's head was removed: `same` compares the head too.

## Stage 4, 2026-12-02: the foreign judge's DShot (V1, V9)

Branch `wo/aet-4418-4-dshot` from `main` 23f522c3, with `main` 92b65e04 (stage 3, #465, and #464) merged in before its gate.

**Built.** All in `simulate --foreign`, per Q3 (a) (2026-12-01T17:47Z) and case 3's ruling (c) (2026-12-02T02:52Z).
- **DshotNotReached.** A run that would pass on a board declaring DShot outputs, in which a DShot timer moved no paced transfer (`foreign_dshot_silent`), is `not_verified`, `reason` `DshotNotReached`, exit 7 (`foreign::not_reached`, `Verdict::not_verified`, `exit_of`). A failed run stays `fail`.
- **Saw DShot, ended at PWM.** `foreign_motor_protocol_unmet` is a failure when the timer moved frames and ended below a DShot bit rate. When it moved none, it stays `info`, and the verdict is `not_verified` as above.
- **An unread period.** A declared DShot timer whose `PSC` or `ARR` the image did not read, and which moved no frame, fails `foreign_dshot_period_unread`. A fed timer's unread `ARR` was already that finding, from `dshot_report`.
- **Case 3, (c).** On a run with a silent DShot timer, if the input read `MOT_PWM_TYPE` and the firmware's last answer is not the declared protocol's (`aethelgard_hwdef::mot_pwm_type`), the run fails `foreign_motor_protocol_unconfigured`, naming the value it gave. With no read, no answer, or the declared value, it stays `not_verified`. **A firmware's self-report may fail a run, never pass one** (northstar §6). The sentence sits beside the rule in `foreign::protocol_unconfigured`, in the rule table's row and in the CLI README.
- **Rule (a) alone could not fail case 3,** which was my error in stage (1)'s Q3. No witness separates "not yet" from "never" without a window floor, and the live runs showed it (bus, 02:4xZ).
- **The message** names what was seen ("it moved no DShot frame in the window and ended updating at 50 Hz …") and no longer asserts "this ELF was built without that file".
- **V9.** The rule table's two stale rows:
  - "motor outputs" is now `replaced` and says what is judged;
  - the bounds row states the 120 s hang guard, the scaled foreign guard (729.3 s at 12 s) and 1 GiB. A unit test holds that row to `BOOT_BOUNDS`, `HANG_GUARD_FACTOR`, `FOREIGN_WALL_MS_PER_VIRTUAL_S` and `foreign_boot_wall`.
- **Docs and CI.** The CLI README's exit-7 row and rule summary say so. `ci/foreign-judge.sh` gains two runs:
  - `s03-not-reached`: S03, 5 s, exit 7, `DshotNotReached`;
  - `s03-not-reached-answered`: the same window with `readearly5`, where the firmware answers the declared 6 before its DShot starts and the run stays exit 7.

  `crates/aethelgard-cli/tests/fixtures/4412/readearly5.json` is armread12's frames before 4.9 s, with its first `MOT_PWM_TYPE` read (`PARAM_REQUEST_READ`, 6.75 s) moved to 3.05 s. The bytes are armread12's own.

**What moved.** Nothing committed. The hash list from 23f522c3's binary and this head's is byte-identical. CI's other foreign runs are unchanged: S03's three 12 s runs reach DShot, and the S02 specifications declare no motor output.

**Live acceptance** (the pinned image, Sentinel-03's generated foreign platform):
- **Long window:** 4421's S03 ELF (7a510862, with `defaults.parm`), `armread12`, 12 s: `pass`, exit 0. TIM1 request 15, 8,020 frames on each of four positions, 0 malformed; `MOT_PWM_TYPE` 6; armed.
- **5 s window:** the same ELF: `not_verified`, `DshotNotReached`, exit 7, no failing finding.
- **Without `defaults.parm`** (one ArduPilot build, 23 s, from `main`'s S03 `hwdef.dat` alone):
  - `armread12`, 12 s: `fail`, exit 1, `foreign_motor_protocol_unconfigured` ("answered MOT_PWM_TYPE 0 (its own word), not 6, the declared dshot600's"). It armed, moved no paced transfer, and ended with TIM1 at 400 Hz PWM.
  - Under (a) alone, the same run was `not_verified`.
- **Self-report never passes:**
  - the correct ELF with `readearly5`, 5 s: `not_verified`, `DshotNotReached`, exit 7, answering `MOT_PWM_TYPE` 6;
  - the no-defaults ELF with `readearly5`, 5 s: `fail`, answering 0.

**Mutants** (one per guard, against the CLI binary's unit tests; `kit/mutants-s4.sh`):
- M1 `not_reached` never: killed.
- M2 a failed verdict made `not_verified`: killed.
- M3 `not_verified` exiting 1: killed.
- M4 a fed timer's PWM end as info: killed.
- M5 an unread silent timer not said: killed.
- M6 an unread fed timer said twice: killed.
- M7 `not_verified` written as `fail`: killed.
- M8 the read ignored: killed.
- M9 the comparison inverted: killed.
- M10 self-report allowed to pass (`main`'s call site skipping `not_verified` when the firmware answered the declared value): **survives the unit tests**. It is killed by CI's `s03-not-reached-answered` and by the live run above (exit 7). `main`'s call site, which applies `not_reached`, is held by CI's two runs, not by a unit test.

**Adversarial pass.**
- **A1: a run with no `MOT_PWM_TYPE` read** stays `not_verified` in any window, the no-defaults ELF included. That is the ruling: without the firmware's word, "not yet" and "never" stay apart.
- **A2: `foreign_dshot_silent` needs the DShot models.** A DShot-declared board on a platform that loads neither model is not judged for DShot at all (unchanged from 4412). Every generated foreign platform of a DShot board loads both. I found no path that builds one without them.
- **A3: mixed protocols.** `MOT_PWM_TYPE` is one value for every motor, and `generate hwdef` refuses a board whose motors mix protocols (4412), so the first DShot motor's protocol is the declared one.
- **A4: the answer's type.** `PARAM_VALUE` carries a float. 6.0 is exact in f32, so the comparison is exact.

**Backlog (ruled):** (b), the static read of the ELF's ROMFS `defaults.parm` on the foreign path, was declined for its false-fail risk (a parameter set over MAVLink and rebooted). Owner: the foreign judge's next work order.

**Reduction.** `motor_protocol_unmet` moved below `dshot_report`, so the fed timers are known in one place. The unread-period finding on a fed timer is left to `dshot_report` alone, not said twice (M6).

## Stage 7, 2026-12-02: silicon's own HSI copy, one constraint index (I7, I9)

Branch `wo/aet-4418-7-silicon` from `main` 23f522c3, with `main` 25b76f62 (stages 3 and 4, #465, #466, and #464) merged in before its gate. No refusal and no bump.

**Built.**
- **I7, ruled (a) (2026-12-02T02:52Z).** `silicon.rs` holds its own `HSI` budget, the 4230 contract's amendment-1 figures, +14,984 / −25,894 ppm. The DS12117 terms and their sum (+14,987.5 / −25,887.5, so 14,988 / 25,888) are written beside it.
  - Every silicon judgement on the HSI reads it: `fast_hz`, `slow_hz`, `check_timingr`, `check_i2c`, and the HSI arms of `spi_kernel_budget`.
  - `silicon::source_budget(clock)` gives the declared HSE's budget, else this copy. `spi_kernel_budget`'s `pll1_q`/`pclk` arm and the CLI's ledger (`check_i2c_on`) use it, in place of the solver's `SolvedClock::budget`.
  - The same value by ruling is not shared code (`RUL-20`). A unit test holds the copy at the ruled value, equal to the solver's.
- **I9.** `validate`'s three steps that look up net constraints (19, 21 and 14's unjudged-constraint check) build one `BTreeMap` index each (`Specification::constraint_index`), not a search of every constraint per net. Step 12 holds names unique before any of them.

**Measured.**
- **I7, the stop and the ruling.** A copy at the datasheet sum alone made `generate` refuse 27 committed specifications, `SiliconRuleFails` (bus, 2026-12-02T02:4xZ). The reason is that silicon re-derives the solver's `achieved_max_hz` exactly. The attempt is kept as `~/.cache/aet-4418/kit/i7-attempt.diff`.
- **I9.** A specification of 30,000 SPI buses and 60,004 constraints (13.1 MiB, under the cap; spi-only's bus copied with fresh nets) validates in 11.66 s on `main`'s debug CLI and 0.60 s here. At 3,000 buses: 0.17 s and 0.07 s. Both pass.

**What moved.** Nothing committed. The hash list from 23f522c3's binary and this head's is byte-identical (every `generate` and `generate hwdef` output, every refusal's kind, `fab/`).

**Mutants** (against `aethelgard-ir`'s tests; `kit/mutants-s7.sh`):
- M1 silicon's copy moved alone: killed.
- M2 `spi_kernel_budget`'s `pclk` arm back to the solver's budget: **equivalent by ruling** (the same value). The unit test holds the value, not where it is read.
- M3 the SPI lookup back to a linear search: **equivalent** (performance only). No test times `validate`, since a timing test would be flaky on CI's runners. The measurement above is the evidence.
- M4 the SPI constraint check skipped: killed.

**Adversarial pass.**
- **A1:** svd-hal's generator still passes `clock.budget()`, the solver's, into `check_i2c_on` (`board.rs:402`), and holds a third copy (`board.rs:297`). svd-hal is outside this fence. Both stay equal by ruling until the silicon-facts work order.
- **A2:** `vos.rs` (the solver's VOS check) calls `silicon::fast_hz`, so it now reads silicon's copy. The value is unchanged.
- **A3: other quadratic paths** for the same input: none measured in `validate` past the three steps (0.60 s at 60,004 constraints). `solve` and `generate` were not timed on it.

**Backlog (ruled):** one silicon-facts work order moves the solver's, silicon's and svd-hal's HSI copies to the datasheet sum together, with every HSI-derived solved value. Owner: the next silicon-facts work order (with `4240v` F5).

**Reduction.** The index keeps no first-wins logic, since step 12 already refuses a duplicate name.

## Stage 6, 2026-12-02: what Renode does not store (T2), and T9

Branch `wo/aet-4418-6-drives` from `main` 4344e8bd (drafted in a scratch export while stage 8's gate held the worktree). Ruled 2026-12-01T17:47Z: T2 is OTYPER plus MOE, `TIMINGR` goes to backlog; Q8 `ModelPinMismatch`, a test in about 30 lines, else delete it.

**Built.**
- **T2, `aethelgard_twin::drives`.** The rule of a generated topology:
  - each solved I2C pin, with its GPIO port's Renode name and `OTYPER`'s offset;
  - each advanced timer a motor output runs on (TIM1, TIM8, TIM15–17, `has_main_output_enable`), with `BDTR`'s offset and `MOE`, both from ST's header.

  `boot::Image` carries it (`drives`). A non-foreign boot (one given the PWR rule) logs those sources after the PWR's, and `judge` holds the judged boot:
  - the last `OTYPER` word written to an I2C pin's port must set its bit (open-drain; never written is push-pull at reset);
  - the last `BDTR` word must set `MOE`.

  A departure is one `drive_access` finding; a log not read whole fails closed. The boot report's `unobservable` drops each judged `TIMn.BDTR.MOE`, while `BKE`, `OCxPE`, `SMCR.ECE`, `TIMINGR` and the port's `OTYPER` (other pins) stay listed. A foreign boot logs and judges none of it.
- **T9.** `two_emissions_are_byte_identical` deleted: it compared two calls of a pure function, and the netlist line it also checked is asserted by `analog.rs`'s next test. `ModelPinMismatch`'s comparison is `copy_is_pinned`, and `a_model_copy_off_its_pin_is_refused` plants a wrong pin (about 20 lines).

**Tests.** `drives::tests` (push-pull, MOE never set or cleared, last boot and last word only, another pin, port or width). `renode::tests`: a generated boot logs the I2C pins' port, a foreign one does not; `judge_boot` passes the bring-up's drive writes and fails a later OTYPER word clearing the bits (`drive_access`). The tests' recorded logs carry the bring-up's drive writes first (`drive_lines`). The first gate failed `boot_tier1`'s 32 boots: its stand-in Renode transcript, and `campaign_tier1`'s, had no `GPIOB.OTYPER` write. Both now carry the bring-up's one word, `0xC0` (PB6, PB7 open-drain). The flood test now expects `drive_access` among the reads a dropped line leaves unwitnessed. The second gate failed svd-hal's `order_2203`: its "boot image" digest is that of the `Image`'s `Debug` text, which now holds `drives`. It is re-taken, `5b33b4ce…50ce` to `7f4e1dea…800d`. The new text with the `drives` field cut out hashes to the old digest (measured).

**Mutants** (`kit/mutants-s6.sh`): 6 of 6 killed (open-drain unjudged, MOE unjudged, the first boot judged, the sources not logged, the finding dropped, the pin unchecked).

**Adversarial pass.**
- **A1: a read-modify-write of `OTYPER`.** Renode reads `OT` back as 0, so a firmware that sets an I2C pin's bit by read-modify-write logs the bit set and passes, while one that clears it logs it clear and fails. The generated bring-up writes each port's `OTYPER` whole (`AET-WO-4230` B0).
- **A2:** a sub-word write to `OTYPER` or `BDTR` is not read as the word (the rule reads word writes only), so a firmware that sets `MOE` by a half-word write fails. None of ours does.
- **A3:** `MOE` set and later cleared by a fault is judged at the last word, as silicon would hold it.

**Backlog (ruled):** `TIMINGR` judged against an independent source (`INV-07`). Owner: the twin's next work order.

**CI on #468 (a6c7758f), the seeded P3 case `gpiob-clock-skipped`; ruled 2026-12-02T20:23Z (a).**
- **What failed.** That case's bring-up never enables GPIOB's clock. Renode refuses each write to the port as a `sysbus` warning ("Tried to write a locked peripheral: machine-0.gpioPortB…"), never as a `gpioPortB` access. So the drive judge saw `OTYPER` never written and added `drive_access` beside `locked_peripheral_access`. That broke the case's manifest and P3 clauses 1 and 2: `attribute` became indeterminate, and `propose` gave `no_proposal`.
- **The fix.** One cause, two findings. `drives::judge` now takes the sources the judged boot touched locked (`renode::locked_sources`, from that boot's own lines) and does not judge them: their words never reached the peripheral. The run still fails on `locked_peripheral_access`, so nothing that failed before passes.
  - The same holds for an advanced timer touched locked. The ruling names ports; a timer is the same case, so I applied it there too (accepted 21:16Z).
- **Tests:** `drives::tests` (a locked port, or port and timer, judges nothing there, while another locked source leaves both judged). `judge_boot_holds_the_pwr_writes_to_the_rule`: the cleared `OTYPER` word with its port locked gives `locked_peripheral_access` alone; with another port locked, it gives both. `a_locked_timer_s_moe_is_the_locked_access_s_alone` (asked for at 21:16Z): TIM1's `MOE` never set fails `drive_access`; with TIM1 touched locked, it gives `locked_peripheral_access` alone.
- **Mutants** (`kit/mutants-s6a.sh`): 4 of 4 killed (the port's locked filter, the timer's, no locked source passed, none parsed).
- **The case's manifest is unchanged.** `attribute_seeded` passes in the pinned image with `with-tools`: 11 of 11, P3 clauses 1 and 2 included.
- **Why my gate did not run it.** `attribute_seeded` is not in `ci/tools-only.tsv`. Its P3 tests are in a `#[cfg(feature = "with-tools")] mod tier2`. `prepush.sh` runs it on the host through `gates.sh`, without `with-tools`, where only its 5 tier-1 tests exist. The image step runs `cargo test` only for the tools-only rows (6 targets), and compiles `with-tools` only for clippy.
  - So no `with-tools` test body (P3's, `twin_tier2`'s, the other tier-2 modules) runs before CI's `tools` shards.
  - That gap is in `prepush.sh`'s design, not in a missing row. The architect carries it to the backlog (21:16Z); fixing `prepush.sh` is not in this WO.
  - Until then, before each push of this WO, I run in the image the `with-tools` tier of every test target the change could reach.

## Stage 8, 2026-12-02: the specification (I1, I2, I3, I4, I5, I8, I10) and the one bump, 35 → 36

Branch `wo/aet-4418-8-bump`, on stage 7 (#467, d77bc0fa: `main` 25b76f62 with stage 7), since both change `validate`'s step 21. Ruled 2026-12-01T17:47Z (Q4–Q7), 2026-12-02T02:57Z (Q4, Q5) and 09:36Z (I1, I10, I3).

**Built.**
- **I1.** `PullUpAboveRiseCeiling`: each I2C line must rise 30 % to 70 % (0.8473 R C, UM10204 Rev 7 §7.1) within its declared rise time at its declared capacitance, in exact integers (8473·R·C_fF ≤ t_ns·10¹⁰), after the floor. Ruled (a), narrowed:
  - the campaign's re-validation (`Specification::validate_admitting`, `solve_admitting`) admits it only on a line the scenario's overrides changed;
  - the base, and every other rule, still refuses;
  - the admission is a verdict condition: "PullUpAboveRiseCeiling on line `…` admitted: injected by the scenario (…)".
  - The five committed slow-pull-up scenarios are unchanged.
- **I2.** `SupplyCurrentNotCounted`, the A13 screen made a refusal. `sentinel-02-power`'s U5 (ICM-20948) gets its own row, last in `loads`: 4 mA, "TDK DS-000189 Rev 1.6 s3.4 p.13: 9-axis low-noise 3.11 mA typical; no maximum published. 4 mA is our margin over typical, not a datasheet bound". The anonymous 20 mA is unchanged (Q4).
- **I3.** `validate`'s line carries `hse_load` for a crystal board: series 9 pF, CL 12 pF, implied stray 3 pF, the arithmetic, `judged`: "not judged: no held source bounds Cs", and AN2867 Rev 25 §3.3 pp. 12–13's 5 pF as "an example, not a bound". Informational, exit 0 (ruled (a)).
- **I4.** `acknowledge_conditions[].condition_sha256`, the sha256 of the condition's rendered text, required at 36. `ConditionAcknowledgementDrifted` at `validate` and `verify` names every expected hash. 181 hashes: Sentinel-03 103, sentinel-03-radio 75, sentinel-01-ready 3.
  - **The two U11 reasons, corrected as listed moves:** Sentinel-03's says 570 mW (declared 570; was 550, Q6). **sentinel-03-radio's says 760 mW** (declared 760; also was 550): found here, not named by Q6, and corrected on the same cause.
- **I5.** `RadioModule`, `Enable` and `Capacitor` are `object_only!`: a positional array is refused (`SchemaViolation`).
- **I8.** `UnjudgedDomainConstraint`: a net constraint on a voltage domain.
- **I10.** At the CLI's `validate` (ruled 09:36Z): an `mcu.part` with no pin table is refused `UnknownPart`, as `solve` refuses it. The library's `validate` is unchanged, since `solve` and its synthetic-part tests run it. MCP's `validate` runs the CLI's own executable with `validate` (`mcp.rs` `argv`, pinned by its test), so it takes this path.
- **The bump.**
  - `SPECIFICATION_SCHEMA_VERSION` 36.
  - `versions.rs`'s row: requires `acknowledge_conditions[].condition_sha256`; rules `PullUpAboveRiseCeiling`, `UnjudgedDomainConstraint`, `SupplyCurrentNotCounted`.
  - The README prose, heading, example and rule 1; 40 specification files' version line (spike/4300j/open's two included, which svd-hal's tests read).
  - svd-hal's committed boards and UI fixtures blessed (`AETHELGARD_BLESS=1`): only their "Solved topology of specification sha256" header lines.
  - `order_2203`'s three pinned digests, by the specification sha line alone: with the specification-35 document's sha put back, each text hashes to the digest before (`spike/4418/order/order_back_36.rs`, `out_36.txt`); the boot image did not move.
  - Found after `main` d1b109b0 merged, by a no-fail-fast run of the gate's target set (`gates.sh` stops at its first failing target, so the earlier gates never reached them), the rest of the bump's mechanical list as `4415c` moved it:
    - `stackups_tier1`'s version lists to 36;
    - `solve_cli`'s two gate-clause-4 digests, each moved by its specification's sha256 alone (the test's own back-check to specification 24 still met);
    - the cli README's example hash prefix, `87269584…` → `e90f1516…`;
    - the seven hwdef fixtures' topology and `hwdef.dat`, and the three DShot boards' `defaults.parm`, regenerated with `solve` and `generate hwdef`: each moves its `specification_sha256` field or its header line, nothing else (compared). I first missed the three `defaults.parm`; the gate's `aethelgard-hwdef` `generate` test found them.

**What moved (listed).**
- Every specification's bytes (its version line), so every generated file's specification-hash header.
- Sentinel-03's and sentinel-03-radio's acknowledgements (hashes) and U11 reasons.
- sentinel-02-power's U5 row: U11's input 2,997 → 3,011 mW in `power.rs`'s battery-side test; the sinks' sum 14,642 → 14,656.
- `fab/sentinel-01-bench/package` binds `examples/sentinel-01.json`'s sha256, so its MANIFEST moves. **Its bytes come from CI's write dispatch**, as in stage 1, and `ORDERED.sha256` must still hold 10 of 10.

**Tests changed, each for a rule this stage adds (no committed board refused):**
- **I1:** ir's `valid()` base (400 → 100 pF; at 400 pF and 300 ns no pull-up above the floor can rise: ceiling 885 Ω, floor 1,022 Ω); `i2c_spec`'s pull-up (1.2 kΩ); four solver tests' values (`the_capacitance_limit_per_mode` now expects the ceiling where 400 pF and 550 pF "solved"); one floor case at 300 ns.
- **I8:** `a_constraint_may_name_a_voltage_domain` is now `…_is_refused`.
- **I2:** the crossing-less variants (`common/power.rs`, ir `power.rs`, `sense_pin.rs`, `offboard.rs`, `validate.rs`) drop U5's load with U5; `readiness_4300k`'s screen test now expects the refusal; the key-removal walk names three removals a rule refuses.
- **I4:** three hand-built acknowledgements carry a well-formed hash.
- **I1, two CLI tests the gate found.**
  - `boot_tier1::a_rise_unfinished_in_the_window_or_a_line_stuck_high_is_a_fault` declared 47 kΩ and 400 pF to reach the analog judge, but its slow rise comes from a stub bridge. It now solves the reference, as the same test did for the floor rule (`AET-WO-1203`). Accepted as mechanical, 2026-12-02T14:23Z.
  - `twin_tier2::p2_gate_clause_2_analog_half_47k_fails_and_2k2_passes`, the P2 gate's clause 2, ruled (a) with (b)'s refusal beside it, 14:23Z.
    - Its 2.2 kΩ half is unchanged.
    - Its 47 kΩ half asserts `solve`'s static refusal (`PullUpAboveRiseCeiling`, ceiling 3,540 Ω).
    - The dynamic failure runs as a one-scenario campaign (`scenarios/sentinel-01/pullup-47k.json`: the pull-up injected and admitted) on the real bridge: the line `fail` with `analog_rise_exceeds_ceiling` and `i2c_timeout`, both lines' admissions named, and the archive's two `RiseComputed` at 3,982.3 ns (±0.5) past the ceiling, with the bridge's `BusFault` on SENSORS.
- **I1, `campaign_tier1::the_floor_is_judged_at_the_buss_declared_speed_not_its_ceilings`** (adversarial B1 of the proposal's floor), found by the same no-fail-fast run. It declared a 120 ns rise ceiling on the reference, whose 2.2 kΩ pull-up I1 then refuses (ceiling 1,416 Ω at 100 pF). Its base now carries 1.2 kΩ, between the 1,022 Ω floor and that ceiling, and its scenario still injects 2.2 kΩ, admitted as injected. Every assertion is unchanged: the proposal's floor 1,022 Ω and target 422 Ω come from the run's effective pull-up, and `solve` takes 1,022 Ω and refuses 1,021 Ω. Mechanical, as `boot_tier1`'s.
- **I4: two `with-tools` test helpers, found by the image run before the gate (the 21:16Z rule).**
  - `common/ready.rs`'s `ready()` built its acknowledgements without a hash, so `four_layer_fab_tier2`'s two tests failed to parse.
  - `board_tier2::every_admitted_identifier_character_survives_every_output` renames references that its conditions' texts name, which I4 refuses as drift.
  - Each now acknowledges at its condition text's hash, computed by the CLI's own `readiness::condition_sha256`. What each test asserts is unchanged.
- **The roadmap, for the architect's docs PR** (protected; not edited here). P2's exit gate, clause 2 (`docs/roadmap.md` line 226): "With the specification's I2C pull-up changed to 47 kΩ, the campaign reports a bus failure whose trace shows the rise time exceeding the solved ceiling; with 2.2 kΩ, the same campaign passes."
  - Since I1 a specification cannot hold that pull-up: the 47 kΩ is a scenario's override, admitted by the campaign. "The specification's I2C pull-up changed" is now true only of the campaign's effective specification.

**Gate findings.**
- **A gate that hides its later failures (ruled 01:52Z: to the backlog, beside the `with-tools` gap).** `gates.sh run` stops at its first failing target: its `cargo test` has no `--no-fail-fast`.
  - So each of this stage's gates showed one failure and hid the ones after it.
  - Four targets' five failures surfaced only when I ran the same target set with `--no-fail-fast`, after `main` d1b109b0 merged in (01:10:59Z–01:24:42Z, a scratch copy of `gates.sh run`).
  - Fixing `gates.sh` is not in this WO. Until it is fixed, after any change to a rule I run the gate's target set that way before the gate.
- The B1 fixture above was accepted as mechanical (01:52Z).

**CI on #470 (6e76a193, run 47042994555): two reds, ruled 2026-12-03T05:52Z.**
- **`bench-package-s03-bound`: `SchemaViolation`, missing field `condition_sha256` (my miss, the same I4 class as `ready()`).**
  - `ci/plant-s03-bound.py` appended `monitor_tap_judged:U30` and `:U31.B` with no hash, and copied U32's `supervisor_hysteresis_typical` acknowledgement to U33 with U32's hash, which would be wrong even with the field present.
  - **The fix.** No hash is computed or copied in Python. The plant runs twice around the CLI:
    - The first pass gives each acknowledgement it adds a placeholder hash (64 zeros).
    - `aethelgard validate` refuses that as `ConditionAcknowledgementDrifted`, naming each expected hash (`readiness::condition_sha256` over `readiness::conditions`' text).
    - The second pass reads that refusal and fills in each hash.
    - A refusal that names any other acknowledgement, or misses one, is an error. The CI step runs the three steps, and fails if the placeholder is not refused.
  - **The plant also moves one committed condition's text.** Q1's `input_path_resistance_at_25c` quotes the input current, which U33's load and U13's extra 1 mA raise (1918 mA to 1919 mA; the drop stays 84 mV). The script names that acknowledgement (`REBOUND`) and binds it again from the same refusal.
    - An aside, not this WO's: Sentinel-03's committed reason for that condition says "the 80 mV drop", but the condition says 84 mV. I4 binds the condition's text, not the figures in a reason.
  - **Measured on this machine:** the job's own step in the pinned image, from the checkout as `ci.yml` runs it (`kit/s8-bound.sh`, under `flock -o`, 05:55:48–06:19:09Z, `verify` 1,400 s).
    - `validate` accepts the filled plant.
    - `verify --fab-out` gives `fail`, exit 1. One `extract` gate fails, with `monitor_untapped` twice (U30 binds U32, U31.B binds U33) and `supply_drop_over_limit` twice. No other gate is anything but `pass`, and no package is written.
    - The job's assertion, copied from `ci.yml`, passes.
- **`bench-package`: `against_fab: differs`.** `MANIFEST.json` alone differed. It is committed from the architect's write dispatch 47045725852 on 6e76a193.
  - One line moves: `verdict_sha256`, `d9c4fea5…3a5d` to `7dfbb5b2…1853`. The verdict it hashes carries the specification's sha and version, which spec 36 moves.
  - Every other file in the package is byte-identical, and `ORDERED.sha256` holds 10 of 10.
- **The write run's third red (06:42Z addendum): `gates` failed `aethelgard-pincheck --test defaults`.** `a_bomb_stating_a_size_in_the_version_window_inflates_no_further_than_the_window` panicked at `tests/defaults.rs:537`, "attempt to subtract with overflow". The same commit passed `gates` on the PR run.
  - **The cause (pre-existing since #412, the architect's reading, confirmed).** The test measured growth as `peak_kib() - before` in `u64`, from two `VmHWM` reads. The kernel reports `VmHWM` as the larger of the mm's high-water mark and the current RSS, and it updates the mark only at certain points, such as an unmap. So the figure is not monotonic.
    - Measured on this machine's kernel (7.0), in one thread: a touched 512 MiB mapping read 534,328 kB, and once unmapped it read 533,952 kB.
    - With the binary's other tests allocating and freeing in parallel, the second read can fall below the first, and the `u64` subtraction panics.
  - **The fix.** Each of the two bomb measurements runs `alone`: the test re-runs its own binary as a child with `--exact` and `--test-threads=1` (marked by `AET_PINCHECK_MEASURE_ALONE`). The parent passes only when the child ran exactly that one test and it passed.
    - I chose a child process over a static `Mutex` because a lock isolates only if every test in the binary takes it. A test added later without it would silently break the isolation. The child has no other test thread at all.
    - There is no subtraction left. `assert_grew_under` checks `after < before + 64 MiB` and names both reads and the signed growth, so a peak that fell is no growth.
    - The 64 MiB bound is unchanged, and nothing is `#[ignore]`d.
  - **Shown.**
    - Alone, each bomb grows the peak by 0 KiB (from about 4.5 MB).
    - A planted always-failing bound fails both parents, each naming its child's failure.
    - The binary run 20 times in a row under `flock -o`: 20 of 20 green, 10 tests each, about 1.7 s a run, 34.2 s in all (06:45:06–06:45:40Z, load 8.14 at start).
- **A gate finding: `prepush.sh` runs none of CI's bench jobs** (`bench-package`, `bench-package-s03`, `bench-package-s03-bound`). So a change to the specification's shape (a bump, a new required field) first meets the planted and packaged boards on CI.
  - **Proposal.** Split it by cost, in the image after its tools-only rows, when the diff touches `aethelgard-ir`, `examples/`, `fab/` or `ci/plant-*.py`:
    - **(a) Always:** `plant-s03-bound.py` plus `validate` on the plant, and `validate` on `examples/sentinel-01-bench.json`. That is seconds, and it would have caught this miss.
    - **(b) Left to CI, with this statement:** the plant's `verify --fab-out` (1,400 s here) and `bench-package`'s `--against-fab` (a Kani, KiCad and campaign run of the same order). Together they would add about half again to a gate that already runs 1 h 15–1 h 25, and CI runs both in parallel on every code PR.
  - Owner: the architect's backlog, beside the `with-tools` gap and `gates.sh`'s fail-fast.

**Mutants** (`kit/mutants-s8.sh`): 11 guards.
- Killed: M1 ceiling never, M3 admit everything, M4 admit nothing, M5 I2 a screen again, M6 domain constraint admitted, M8 drift ignored (killed once the validate plant was added), M9 hash format unchecked, M10 the pin-table check skipped, M11 the load reported judged.
- M2 (`>` to `>=`) is equivalent: 8473 = 37·229, so equality needs a rise time divisible by 8,473 ns, beyond every mode's bound.
- M7 (an `object_only!` dropped) does not compile: `remote = "Self"` makes the wrapper the type's only deserializer.

**Adversarial pass.**
- **A1:** I1's admission keys on the lines an override names. A capacitance override on one line admits that line only. A pull-up override admits both of its bus's lines, since the pull-up is the bus's.
- **A2:** I4's hash binds the rendered condition text, so a wording change to a condition (not its number) also needs re-acknowledging. That is the rule's intent, and the refusal names the hash.
- **A3:** I3's `hse_load` reads the crystal row's CL. A crystal whose series exceeds CL was already refused (`HseLoadCapsUnfit`), so `implied_stray` is never negative.

**Backlog rows (ruled):**
- "not judged" verdicts' weight on fabrication readiness: I3's `hse_load` and stage 4's `foreign_dshot_period_unread`, one later ruling.
- A held source that bounds PCB stray (Cs), from a crystal vendor's note or a board-house figure (Q5).
- The silicon-facts work order (stage 7).

## Stage 5, 2026-12-03: arming witnessed by the motors (V2)

Drafted from `main` 4344e8bd; applied unchanged to `wo/aet-4418-5-armed` from `main` d1b109b0, with `main` ff26ae8a (stage 8, specification 36) merged in. Ruled 2026-12-01T17:47Z (the eight stages).

**Built.**
- **The model's arming.** Each DShot position records `first_throttle_ns`, where the first transfer carrying a throttle (48 or more: 0 is disarmed, 1–47 are commands) ended. `motors_armed_ns` is the earliest on a timer of declared DShot outputs, and `None` when no declared timer moved a frame, in which case the run is `not_verified` (stage 4).
- **The heartbeat is labelled `"source": "self_report"`** in `witness.armed`: the firmware's own word (northstar §6).
- **`foreign_armed_disagrees`** fails a run with an input when the two disagree:
  - a declared output carried a throttle and the heartbeat never said armed;
  - the heartbeat said armed and every declared output carried none (the audit's input).

**Tests.** `arming_is_the_motors_and_the_heartbeat_must_agree` (both disagreements fail; agreement, a run with no declared DShot frame and an undeclared timer say nothing). `dshot_frames_are_judged_from_the_dma_models_lines`: a throttle of 0 sets no arming.

**Mutants** (`kit/mutants-s5b.sh`, on this branch before the merge): 4 of 4 killed (threshold to 0, the throttle-without-heartbeat case removed, the heartbeat trusted, an undeclared timer counted).

**Live** (pinned image, Sentinel-03, the generated job's ELF from stage 4 (`v1s4/s03-arducopter.elf`), `kit/s5-live.sh`, 2026-12-03 05:32–05:38Z, as `ci/foreign-judge.sh` runs them):
- `s03-arm` (armread12, 12 s): `pass`. The heartbeat is armed (`source: self_report`, base_mode 209), and all four TIM1 positions carried a throttle from 10,918,871,231 ns (the last is 248).
- `s03-dshot` (dshot12, 12 s): `pass`. The heartbeat is armed, and the first throttle is at 10,917,843,533 ns on all four.
- `s03-reboot` (reboot12, 12 s): `pass`. No armed heartbeat, and no throttle: every position's `first_throttle_ns` is `null` (the last is 0).
- `s03-not-reached` and `s03-not-reached-answered` (5 s): `not_verified` / `DshotNotReached`, exit 7, unchanged. No declared timer moved a frame, so the cross-check says nothing.
- No foreign firmware we hold arms with every frame 0, or spins with no armed heartbeat, so the two disagreements are held by the unit test alone. Live, both runs that armed agree.

**CI.** `ci/foreign-judge.sh`'s three S03 input runs now also hold `witness.armed.source == "self_report"` on the two armed runs, every position's `first_throttle_ns` set on those two, and `null` on the reboot run. These are names and presence, never stamps (4412's 15:27Z (ii)). Their `pass` holds no `foreign_armed_disagrees`.

**Hash list.** Unchanged by construction: the diff touches `simulate --foreign`'s verdict alone (`armed_disagrees` is called only from `simulate_with`'s input join, and `DshotPosition` and `ArmedReport` are serialized only into that verdict), so no `generate`, `solve` or `hwdef` output can move.

**Adversarial pass.**
- **A1:** a firmware that arms and sends a throttle on only one of four motors is armed by the model (the earliest position counts). Its other outputs are judged by DShot's frames, not by arming.
- **A2:** a heartbeat that arrives after the window's last frame, with throttle already sent, still agrees: the cross-check reads the run, not an order.
