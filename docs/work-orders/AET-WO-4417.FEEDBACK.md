# AET-WO-4417 FEEDBACK: the guarded twin before Sentinel-02

Builder: the 4417 builder, 2026-11-29. Branch `wo/aet-4417-tviburi-gate` from `main` `e31be4f9`, with `main` `8f4a6eee` (#432, this WO) merged in. This file opens at part (1) and is finished at the work order's close. The record is `spike/4417/RESULTS.md`.

## Findings

**F1. Our foreign platforms never declare the HSE, so the stock twin runs a foreign HSE board's crystal at Renode's 8 MHz default** (ours, C1).
- `aethelgard-twin` `platform.rs:1107` `emit_hse` writes `rcc: hseFrequency` only when `foreign_clock` is absent.
- Sentinel-03's 16 MHz crystal (`mcu.hse.crystal`) is therefore not on its foreign platform. Tviburi's RCC guard refuses `TVI-RCC-HSE` at the HSE start (R5, PC `0x081088C0`), and the stock RCC silently takes 8 MHz.
- No verdict reads the derived clocks today: the foreign timers' rates are declared in `foreign_clock`. **But the stock twin's HSE is not the board's.**
- The guarded emitter declares it on `tviburiRcc`. The stock foreign platform's bytes stay unless a ruling moves them.

**F2. On the stock twin, ArduPilot reads 0 V at VBAT_SENSE** (ours, C3, a ruling).
- The guard refuses `TVI-ADC-LEVEL` (channel 10, PC `0x08107244`). The specification holds the divider (`power.sense`, 100 kΩ over 10 kΩ) and the pack's range, and no run level.
- Which level a run presents is `RESULTS.md` §11 Q2.

**F3. Tviburi's USART guard and our `AethelgardSTM32DMA` lose ArduPilot's MAVLink link together** (the seam).
- Bisected on Sentinel-03 (§3): with the USARTs stock, the rest of option (a) runs DShot. With the DMAMUX stock, it doesn't. Pacing the USART requests in our model doesn't cure it.
- The cause is not found in part (1).

**F4. `ci/shard.sh plan` must run inside the tools image after `shard.sh build`.** On the host it fails linking ngspice, and alone in the image it refuses the stale build. The route-guard memory's "before every push" recipe should say so. It passed here (3,653 names, 20 shards).

## For Tviburi (each a candidate Tviburi work order; nothing in Tviburi was changed)

- **T1. `RCC_CFGR.MCO1` = HSE refuses on every ArduPilot H7 build with an HSE.** The guard allows 000 only (`GuardedSTM32H7_RCC.cs:1569`). ArduPilot's `stm32h7_mcuconf.h` defaults `STM32_MCO1SEL` to `HSE_CK` whenever `STM32_HSECLK` isn't 0 (lines 113–121, 300–301, in Aethelgard's pinned ArduPilot image). Refused at 0 s on Sentinel-03 (PC `0x081088B8`).
- **T2. `RCC_APB2ENR.USART6EN` is allowed 0 only** ("a kernel-clocked peripheral the query does not cover", `:2035`). So USART6, Sentinel-03's WIFI MAVLink port, behaves as disabled under the guard. Its DMA requests (71, 72) refuse in the DMA guard as "no model raises".
- **T3. The release tarball ships no restate files.** A consumer fetches them by their `MANIFEST` `source` lines or emits them. Either is a second input beside the asset.
- **T4. The ten restate files are interdependent.**
  - The GPIO file names `tviburiTimer1`/`8` (47 routes).
  - The RCC file re-registers every stock name, so a consumer's own `@none` for that name is undone (E39 on Sentinel-03).
  - The DMAMUX file names `tviburiDma1`/`2`.
  - A consumer restating a subset rewrites three of the ten.
- **T5. The subset contract is undefined.** `witnessed.sh` demands every `MANIFEST` instance; `tviburi-check` admits a subset by name.
- **T6. For option (c), the DMA guard would acknowledge a paced request.** It refuses TIM1_UP (request 15) as "no model is acknowledged for". The timer guard would also take the `UDE`/`DCR`/`DMAR` burst that `retype.rs`'s models implement.
- **T7. Tviburi's armed verdict ("arms at 9.3 s with no record") is on 4400h's HSI Sentinel-03 ELF (`dbf598d8`), in recorded mode, with a stand-in battery level.** Today's Sentinel-03 (HSE, USART6) refuses T1 and T2 at 0 s. Both are true of their own ELF.

## Part (1): the ruling (2026-11-29T18:59Z)

Q1–Q8 are ruled on the bus.
- **F3,** option (a)'s MAVLink loss under Tviburi's USART guard plus `AethelgardSTM32DMA`, stays **an open finding**, for the Tviburi work order that builds (c). The cause is still not found.
- **T1–T6 go to that work order.**

## Stage a (`4417a`, PR #435): the foreign HSE

**F5. One file moved, and no judgement flipped** (the ruling's stop condition did not fire).
- `emit_hse` now writes `rcc:` / `hseFrequency` on a foreign platform too.
- **The sweep:** `generate` over all 40 committed specifications (`examples/`, every crate's `tests/fixtures/`), `main`'s CLI against this one, each file by sha256. One file moved: Sentinel-03's `board/sentinel-03.foreign.repl`, +5 lines, `908200505dae7651…` → `5af6e049760ce97b…`. The other 39 are byte-identical.
- **The runs:** Sentinel-03's three 12 s foreign runs are `pass` → `pass` with the same findings. `ci/foreign-judge.sh` passes whole on the new CLI (41 answers).

**F6. `s03-arm`'s instruction count, end PC and one serial option's `judged_ns` differ run to run on the same CLI.**
- A second run of `main`'s CLI gave exactly the new CLI's values: 427,391,260 instructions, PC `0x0806a5c4`, and 11,226,340,930 ns against 11,227,363,280.
- So these are re-simulation noise, not the HSE. They match `4412`'s `not_rerun_stable` for the first two. The `judged_ns` is new to that list: one serial option's judged instant moved 1.02 ms between two runs of one CLI.
- No committed check binds it. It's recorded for the backlog row that `4412` FEEDBACK §6 (3) owns.

**Adversarial pass, done:**
- **The mutant:** the foreign exclusion restored fails the new tier-1 test, and passes once restored from git, with a new mtime.
- **A stale foreign platform** (emitted before this change) is refused by name: `PlatformNotEmitted`, exit 3.
- **A foreign board with no HSE** (`sentinel-02-own`) emits no `rcc:` on either platform. The tier-1 test holds it.
- **An external (bypass) HSE under a foreign clock** writes the same block with `clock.hse_hz`. Generated platforms are held by `hse_clock.rs`; the foreign path shares the one function.

**Reduction pass:** the two tier-1 tests that solved a specification now share one `solved()` (−3 lines). Nothing else in the diff can go: the block is 4240b's, unchanged.

## Stage b (`4417b`): the pin

**F7. The release lives beside the Renode build it is made for: `<renode root>/tviburi/` (`/opt/renode/tviburi` in the image).**
- The `MANIFEST`'s `build` lines name that Renode's two assemblies.
- The CLI already resolves the root (`renode_tool`) and grants it read-only to Renode, so stage d needs no new sandbox grant.
- A test can plant a release beside a fake Renode.
- The location is only where to look. The pin is the hash, never the path (Tviburi `RUL-10` (c)).

**F8. One `doctor` test binds the real release only where `/opt/renode/tviburi` exists.**
- That is `tools-image.yml`'s `cargo test` inside the newly built image, and a local run with the release mounted (`the_image_s_tviburi_release_binds_and_a_changed_byte_is_named`).
- In the image `container/IMAGE` pins today, it prints that there is nothing to bind and returns.
- **Closed by the `container/IMAGE` bump PR** after this image publishes: there the test drops its condition (ruled 2026-11-29T20:31Z).
- The pure binding (`aethelgard_twin::tviburi::bind_with`) is unit-tested everywhere on a synthetic release of the same shape, one planted change per part.

**F9. `check-tviburi.sh` needs no check of the tarball's own sha256.** The Dockerfile checks it at build. The member list, the content checks and the byte compare of the four extracted files bind what a run reads. So it was cut in the reduction pass.

**F10. Git does not work inside the tools container here** (the worktree's `.git` points to a path on the host). My first mutant run restored files with `git checkout`, so the restores failed and the mutants accumulated. That run is void. The rerun restores by `cp` and `touch`, and every file's sha256 is checked after.

**Adversarial pass, done:** one mutant per guard this stage adds, 17 of 17 killed. That covers nine checks in `bind`, `doctor`'s unbound verdict, the 16 MiB read cap, the twin's release constant, and five checks in `check-tviburi.sh`.
- My first plant of an overlay change was caught by the byte compare, not by the overlay's own check (the mutant survived).
- The plant now changes the tarball and the extracted file alike, so only the overlay check catches it.

**Reduction pass, done:**
- `TARBALL_SHA256` and `COMMIT` left the twin (only a test read them); `container/TVIBURI` holds them alone.
- The tarball's own hash check left `check-tviburi.sh` (F9).
- **Not cut:** the shell and Rust checks overlap by design. One binds the image at build; the other binds what the CLI reads at run time.

**Byte identity:** all 40 committed specifications generate byte-identical output against stage a's CLI. Stage b changes no emitter.

**F15. #436 went red on `98a3aaf4`, and the miss is mine (ci run 46309004435).**
- `strict_fence.rs`'s `every_module_is_known_and_reads_kicad_files_only_as_its_role_allows` (run by `gates` and by `tools-shard (18)`) refused the new `aethelgard-cli/src/tviburi.rs`, which had no role. It is `Role::Other`: it reads the Tviburi release's files as bytes and no KiCad file, as `rebind.rs` reads a package.
- My gates ran named tests, not `cargo test --workspace`, so a fence over every module never ran. **From here on the gate before a push is the whole workspace in the image.**
- **Shard 18's memory:** its combined peak was 1,570,816 KiB at 99 s. That is Kani's `spi2_transfer_is_bounded_and_ordered` (`kani-driver` 1,519,192 KiB) and its `cbmc`, the shard's own prove tests; none of stage b's tests is in that shard's list. The shard's ceiling, `ci/kani-ceiling`'s 12 GiB a harness, held. The 1,572,864 KiB figure is Renode's boot cap (`RUL-13`), which binds a Renode process, not a shard.

## Stage c (`4417c`): the class map

**F11. Where an untyped block sits relative to its guard's declaration matters, and I nearly cut the move that places it.**
- Renode applies an update wherever it stands. My measurement on `sentinel-02-bench-hse8` with `tviburiRcc:` ahead of its declaration witnessed 33/33 and took the 8 MHz.
- So I removed the move as redundant in the reduction pass. That was wrong. A guard's declaration carries routes (the GPIO guards' `[0-15] -> syscfg#0@[0-15]`), and a declaration's routes replace earlier ones.
- On Sentinel-03 under (a′), with our observer and TIM1 input blocks ahead of the GPIO restatement, ArduPilot ran **no DShot frame** and sent 4,578 bytes, not 8,238. R3's console grew from 3,268 to 38,907 error lines.
- Restored, both are as the spike measured. A tier-1 assertion now holds the order (TIM1's PA8 route after `tviburiGpioA`'s declaration), and its mutant is killed.
- **The lesson:** a measurement that exercises one class of update (properties) doesn't show another (routes) is order-free.

**F12. The class-map test reads the release's own `MANIFEST` and ten restate files**, vendored in `crates/aethelgard-cli/tests/fixtures/tviburi-0.1.0/` (1,021 lines, Tviburi's, MIT OR Apache-2.0). The test holds them to the pinned release hash and their `source` lines, so they're the release's bytes or the test fails. Ruled (21:52Z) admitted as test fixtures only: `.repl` text and a `MANIFEST`, no Tviburi model code (no C#), so Tviburi's Phase 2 exit clause 5 holds.

**F13. C3's level is computed by the caller.** `guard::full_charge_level` takes the held divider and the pack's declared full charge (Q2). The pack's figures are in the specification, not the solved topology, so stage d passes them in. A sense input with no level is refused (`TviburiPropertyUndeclared`). A pin device's input keeps the twin's own `SetVoltage`, which the guard honours.

**F14. Measured in Renode, beyond the tier-1 test:** the pass's output on the platforms the spike captured, replayed with the release.
- **R1** `sentinel-02-bench`: 33/33, `tviburi-check` PASS.
- **R3** `sentinel-02-own`: 34/34, PASS.
- **R5** Sentinel-03 under (a′) with the ruled level: 22/22, DShot 7,355 transfers, usart1 out 8,238 B. Only `MCO1` and `USART6EN` refuse (T1, T2), and the battery level no longer does.
- The R5 platform captured before stage a is refused by the pass's C1 check (no `hseFrequency`), as it should be.

**For Tviburi: T8.** A restate file's guard declaration carries whole route sets, so a consumer's own routes for that guard must follow it in the file. Nothing in the release says so. The order a consumer must keep is worth a line in its notes.

**Adversarial pass, done:** one mutant per guard of the pass, **20 of 20 killed** after the B8 and order assertions were added.
- **Guards covered:** C1, C2 (refusal and property), C3, C5 (refusal and property), C6; B1 (the move), B2, B8; the rename; the three consumer rules; the double-restate refusal; the DMA-subset refusal; the guard-set check; the modes; the checker; the level arithmetic.
- **The planted traps:** an untyped `rcc:` update, a `-> dmamux1@N` route, a sensor `@ i2c1`, a `dmamux: dmamux1`, and a release whose files declare other than its `MANIFEST`. Each is named.

**Reduction pass:**
- The retype lookup is computed once, and the property match lost its unused instance.
- The move was cut and restored (F11). Nothing else can go without losing a ruled item.

**Byte identity:** all 40 committed specifications generate byte-identical output against stage b. The pass has no caller yet.

## Stage d1 (`4417d1`): the records reader

Stage d was over 600 lines before it was written, so I proposed two PRs (bus, 2026-11-30): d1 (this one) and d2 (the run).

**F16. The reader holds a run to `tviburi-check`'s contract, each failure under its own name.**
- The reader is `aethelgard_cli::records::judge`. It ports the contract of Tviburi's reference check (`tools/tviburi-check`, `53478fa`).
- It names six kinds: `tviburi_refusal` (rule, kind, register, bit, value, offset, PC, virtual time), `tviburi_witness_missing`, `tviburi_end_missing`, `tviburi_release_mismatch`, `tviburi_recorded`, and `tviburi_record_invalid`.
- A refusal with `pc: "none"` fails like any other (E1).
- **The guarded set is the class map's output, never the sources the run logged.** A guard that never loaded is missed, and an empty set is refused, so "no guard ran" cannot pass.
- **Checked against the reference on all 25 of the spike's guarded replays.** Verdict, refusal count and problem count are the same on each (`spike/4417/out/d1-records-vs-check.txt`): 11 PASS, 12 REFUSED (from 2 to 29,751 refusals), 2 FAIL.

**F17. D4 moved to d2.** Taking record lines out of the stock `[ERROR]` judgements (`renode_error_log`, foreign's `error_lines`) needs the guarded switch that d2 brings. In d1 it would be a branch nothing can reach.

**Adversarial pass, done:** one mutant per guard of the reader, **19 of 19 killed**, each restored by copy and checked by sha256.
- **Guards covered:** framing (record, stamp, level); the empty set; the unframed record; the unguarded source; the malformed record; a missing kind; the refusal and its kind; the sequence; after the end; a second witness; the release; enforcing; would-refuse; an unknown kind; a missing witness; a missing end.
- The level guard first survived, because no test framed a record under an unknown level. The test now has one.

**Reduction pass:** the not-an-object branch went. A message that opens with `{` reads as an object or as an error, so that branch couldn't be reached. Its mutant was the other survivor. Nothing else can go without losing a named failure.

**Byte identity:** the reader has no caller, and no emitter or judge changed.

**F18. #439's `tools-shard (8)` went red on a log race, not a test (ci run 46351692270, backlog).**
- `attribute_seeded.rs`'s `every_committed_proposal_is_pull_up_changes_named_for_its_scenario` (`AET-WO-1909`) writes `ANSWER 3200` straight to `/dev/stderr`, past libtest's capture. `ci/shard.sh` runs `cargo test … 2>&1`.
- The write landed between another test's `ok` and its newline, so the shard's parser refused its own log.
- On `main`'s last green run, the same two tests sat side by side in one shard, with the line whole.
- Any shard holding those tests can race this way. The fix is `1909`'s or `ci/`'s, outside this work order: whole-line writes the parser skips, or a parser that tolerates the glued line.

## Stage d2a (`4417d2a`): the judges read a guarded boot's records

d2 was also over 600 lines, so I proposed two PRs (bus, 2026-11-30): d2a (this one, the judges) and d2b (the run). Everything here keys off one `BootPlan` field, `tviburi`. Production sets it to `None` until stage e.

**F19. The reader gained the two checks the Tviburi audit named (its F25), each named.** Ruled 09:37Z and 10:08Z.
- An end naming another release is `tviburi_release_mismatch`.
- A witness from a guard other than the class map's is `tviburi_guard_mismatch`. So is a type that is not exactly `Tviburi.` plus one plain name.
- `judge` now takes `Guarded.guarded` itself, instance to type.
- On all 25 replays it still matches `tviburi-check` (`spike/4417/out/d2-records-vs-check.txt`). No honest run trips either check.

**F20. A guarded run's records go around the log filter, not just past its budget.**
- `admit` keeps only the first match of each `keep` pattern past the budget.
- The foreign summary's SPI-cycle logic holds and releases `[ERROR] spi1:` lines, and a refusal from `spi1` is exactly such a line.
- So with `LogFilter::records`, a record bypasses `discard`, the summary and the budget. Every witness and end is kept. Refusals are kept under the budget, plus the first one past it.
- The rest are dropped and counted, because keeping them all can overflow `MAX_CAPTURE`. One replay had 29,751 refusals, about 27 MB against 16 MiB, and an overflow loses the whole output.

**F21. No stop hides a refusal.** `judge_boot` and `foreign::judge` stop on many paths before they return findings. The records are judged over the whole output first.
- If the judgement stops, the stop's message carries the refusal count and the first fault.
- If it reaches a verdict, each record fault is a finding.
- A unit test drives the real MODF scar's records (fixture `tests/fixtures/tviburi-records/`) through `judge_boot`'s stop.

**F22. For d2b: the droop's undisturbed boot is a second Renode run of the booted platform** (`main.rs`, `undisturbed_boot_word_ns`). It reads only the boot word's time. d2b must judge its records, or not guard it, and say which. Every Renode invocation that loads the guarded platform must pass through `records::judge`.

**F23. Two pre-push steps can't run in the tools image** (2026-11-30).
- `ci/gates.sh run` needs `jq`, and `ci/test-shard.sh` needs `zstd`. CI runs both on the bare runner.
- On Furnace they run on the host, in a capped scope, with inherited descriptors closed. The architect ruled that for every builder (08:51Z).

**Adversarial pass, done:** one mutant per guard d2 adds, **23 of 23 killed**. That's the first 19, with three re-sited on `record` after D6's bound, plus four: the bound, and the cut counted, carried and named.
- **Guards covered:** the type's namespace and name, the witness's guard, the end's release, `lasting`, the filter's record path, the record path keeping witnesses and ends and the first refusal past the budget, the plan's two filters, both overlay includes, both judges' stock lines, the records judged, the stop named, and the verdict carrying them.
- **The survivors:**
  - The foreign judge's stock lines: no unit test drove `foreign::judge`. A test now does, sharing `renode`'s test helpers.
  - The cut count carried into `Output`: only a real run reached that line. `Output` is now built by one function, `Captured::into_output`, which a test drives from the filter.

**Reduction pass:** `main.rs`'s judgement moved inside one closure, so its stops can be named. That re-indents 67 unchanged lines. A labelled block or a separate function would not have been smaller, so I kept it.

**F24. The D6 bound refuses by name** (ruled 11:37Z).
- Past the log budget, a guarded run keeps up to 256 record lines (`MAX_RECORDS_PAST_BUDGET`): its witnesses and ends, and the first refusal. Under v0.1.0 that's 34 instances × 2, plus one, with room.
- Every record past that is cut and counted, and the boot fails as `tviburi_records_cut` ("N of the guards' record lines past the log budget were cut, unread"). A flood of refusals is a fail with its count, never a silent drop.

**Byte identity, on real stock runs** (`spike/4417/out/d2a-stock.txt`), in the pinned image, `main`'s CLI against d2a's:
- **`verify --against-fab fab/sentinel-01-bench/package`** (six scenarios through `judge_boot`): every gate passes on both, and the 17 derived package files are byte-identical between the two CLIs.
  - Both report `differs` against the committed package. On Furnace both derive the same `MANIFEST.json` (`537a1a3e…`), so the difference is this host's, not d2a's. CI's bench-package job holds the committed one.
- **`s03.sh`, Sentinel-03's three foreign runs:** `main` twice, to find what moves run to run, and d2a once. d2a's verdicts differ from `main`'s in nothing beyond the fields `main`'s own two runs disagree on.
  - Those fields are 3 on reboot, 4 on DShot and 1,677 on arm. Arm's are the DShot transfer stamps, instructions, PC and kept log bytes that `4412` names `not_rerun_stable`. So on the arm run the comparison is weaker, and that rests on the code instead: every new path keys off a field that is `None`.

## Stage d2b (`4417d2b`): the run

d2b plus Q1's header rows came to over 600 lines again, so I proposed one more split (bus, 2026-11-30, about 13:55Z): d2b (this one, the run) and d2c (Q1's trace header rows and `aethelgard-chaos`'s verifier). d2c waits on one question, F31.

**F25. One switch.** `Ready.tviburi: Option<Opted>` holds the board's properties for the guards and a subset's skipped restate files. It's `None` until stage e sets it from the specification (ruled 05:41Z), and every guarded step keys off it.
- `BootPlan.tviburi` now comes from what the analog pass built, so the judges see exactly the run that was rewritten.
- Only a guarded run looks up Renode's root before the analog pass. A stock run's first refusal doesn't move.

**F26. The release, refused by name (Q8).** `tviburi::find` now returns the bound bytes: the `MANIFEST`, the overlay and the restate files.
- A guarded run with no release stops as `TviburiAbsent`. One whose release doesn't bind stops as `TviburiUnbound`.
- Each is exit 4 with id `tviburi`, an unusable tool, as `RenodeBuildNotPinned` is. A guarded run never runs stock in its place.
- `doctor`'s report is unchanged.

**F27. One text, two readers.** `booted_text` builds what the boot loads. `analog_pass` writes it, and `booted_is_emitted` rebuilds it just before Renode starts, so the two can't disagree.
- On a guarded run it applies `guard()` and then `left_on_cancelled`.
- A line of ours left on a cancelled name is refused as **`TviburiLeftOnCancelled`**, which names the count and the first line. It's exit 2, as the class map's own refusals are.

**F28. B6.** A guarded instance is listed by its guard's short type (`spi1 (GuardedSTM32H7_SPI)`). The listing check reads that.
- `records::guard_name` is the one place that strips `Tviburi.`. The reader's form check uses it too.

**F29. The overlay (A2).** It's written into the tool's scratch beside the booted platform, read back, and held to the bytes `bind` checked against the `MANIFEST`. Any difference is `TviburiUnbound`, naming both hashes.

**F30. F22 closed: the undisturbed boot is judged, not unguarded.** It loads the guarded platform, so `renode::undisturbed` judges its records as the boot's are.
- Each finding is prefixed "the undisturbed boot: " and joins the run's verdict. A stop names them.
- So every Renode run of the guarded platform passes through `records::judge`.

**F31. Q2 and A1, and the question that holds d2c.**
- **Q2:** a guarded run's foreign archive names the loaded guarded text's sha256 as `platform`. A stock archive names its input, as before, and I didn't keep a stock-hash row.
- **A1:** the verdict carries `tviburi: {release, ledger}` on a guarded run and has no such key on stock.
- **The question for the trace header's rows:** `check_archived` sees only the header and the records, and **no record kind says a run was guarded**. Kind 14 carries findings only, and a passing guarded run has none. So "the rows exactly when the run was guarded" has nothing to key on. The options are on the bus:
  - (a) a new record kind, at the cost of trace version 21;
  - (b) a header-only pair check;
  - (c) waiting for stage e's opt-in.

**F32. The new refusal names aren't in the CLI's README yet.** Nothing in production reaches them until stage e, which documents them: `TviburiAbsent`, `TviburiUnbound`, `TviburiLeftOnCancelled`, `TviburiClassMap` and `TviburiPropertyUndeclared`.

**F33. The work order's run acceptance on the compiler cache and the logger is already held.** `renode::config` sets `compiler-cache-enabled = False` and `use-synchronous-logging = true` on every run, and `tviburi_s_items_a2_d1_and_a4_hold_on_every_run` holds both. No stage owes them.

**F34. The hand run (Q3).** The record is `spike/4417/out/d2b-hand.txt` and the script `spike/4417/sh/hand-d2b.sh`.
- **Setup:** d2b's CLI with the switch set locally, never committed: the full map, revision V, no battery level. It ran in the pinned image, against release `sha256:0b9fff7e…9676003` and ledger `sha256:6275b2c6…8f5b`.
- **Command:** `simulate --platform <generated sentinel-02-bench.repl> --firmware <elf> --spec examples/sentinel-02-bench.json --for 100000000ns`.
- **The generated firmware, guarded:** `pass`, with no finding above info, `tviburi` naming the release and ledger, and a peak of 781,872 KiB.
- **The same firmware with SPI1's `CFG2.SSM` cleared (`modf.sh`'s plant), guarded:** `fail`, with 15 `tviburi_refusal` and 5 `spi_timeout`. The first refusal is `spi1: TVI-SPI-MODF … pc 0x08000C92`. The peak was 783,696 KiB.
- **That MODF firmware on d2a's stock CLI:** `pass`.
- So the scar fails on the guarded twin where stock passes it, as the work order's acceptance asks. Stage e makes this a committed end-to-end test.

**Adversarial pass, done:** one mutant per guard d2b adds, **15 of 15 killed**.
- **11 by unit tests:** `guard_name`'s form, each Q8 name, `none_left`, the overlay compared and written, B6's kinds, Q2's `archived`, A1 absent on stock, and F22's judgement and its prefix.
- **Four call sites no unit test reaches, killed by the hand run itself** (`hand-mutants-d2b.sh`, run on the MODF firmware):
  - the plan's switch: a fail with no refusals read;
  - the writer's guard and `booted_is_emitted`'s guard: each `PlatformNotEmitted`;
  - A1's assignment: no `tviburi` key.
- **Not mutated here:** Q2's and F22's call sites need a foreign archive and a droop under the guards. Stage e's end-to-end fixtures reach them.

**Reduction pass:** nothing was cut. `booted_text`, `listed`, `none_left`, `same_overlay` and `Booted::archived` each carry a guard that a test or a mutant reaches. `records::guard_name` replaced the reader's own copy of the strip.

**Byte identity, on real stock runs**, in the pinned image: d2b's CLI against `main`'s (`6b065f47`, d2a's base), by the same sweep as d2a's.
- **`verify --against-fab fab/sentinel-01-bench/package`:** the whole JSON verdict is byte-identical to `main`'s CLI's.
- **`s03.sh`:** each of the three foreign verdicts equals `main`'s beyond the fields `main`'s own two runs disagree on (3, 4 and 1,677).
- **The generated foreign platform** hashes the same.

## Stage d2c (`4417d2c`): the header (Q1)

Built to Q1 (a), ruled 2026-11-30T14:0xZ: a record kind written only on a guarded run, with `TRACE_VERSION` measured before the bump (bus, 14:03Z). It's against `main`, with d2b (#448, `4463cf3c`) and 4415d (`011aef57`) merged in. `main`'s copies of the three files d2b and d2c share are exactly d2b's head, so the merge took d2c's side of each.

**F35. `aethelgard-chaos` is outside the work order's fence.** The Q1 ruling authorises it: kind 41, trace 21, `tools_of` and `check_archived`. Nothing else in the crate changed.

**F36. Kind 41, `TviburiGuarded`.** It carries the release's and ledger's sha256 (32 bytes each), and each guarded instance by its stock name, sorted, with its guard's type `Tviburi.<guard>`.
- It's written only on a guarded campaign run, from the verdict's `tviburi`. A stock run archives none.
- It sits at `check_run`'s rank 3, with the solved buses and the declared pins, at most once ("a run names its Tviburi release more than once"). It's before the boot, at virtual time 0.
- The reader refuses it empty, unsorted or repeated, or with a malformed instance or a type that isn't `Tviburi.<plain name>`.
- `TRACE_VERSION` is 21, and `TRACE_CHANGES` row 21 names it.

**F37. The header's rows.** `tools_of` names `tviburi` and `tviburi-ledger` exactly when kind 41 is archived. `check_archived` wants both in `tool_sha256`, and holds their bytes to the release and ledger kind 41 names.
- A stock archive whose header names either is refused, as is a guarded one naming another release or another ledger.
- On the CLI's side, a guarded verdict's `tools` gains both rows (`sha256:…`), and the campaign's header hashes them from those versions. A stock verdict's `tools` doesn't change.

**F38. What moved with trace 21: exactly the measured list (bus, 14:03Z), plus two text lines.**
- **Version-derived:** `tests/golden.rs`'s `GOLDEN_TRACE_SHA256` (to `5814a320…0891`) and `GOLDEN_STATE_HASH` (to `a7ba9c73…3e49`). The test also sets the version back to 20 and gets version 20's `78853df7…8eb6` again, so the version byte is the only change. `tests/archive.rs`'s version assertions also moved.
- **Committed and derived, outside the fence:** `fab/sentinel-01-bench/package/MANIFEST.json`'s `verdict_sha256`, through the campaign runs' `state_sequence_hash`, as in 4400i's F16. The architect's bench-package `write` dispatch (run 46520131603) re-derived it, `b2ebc101…` to `b6097fae…`, and it's committed unchanged. Nothing else in the package moved, and `ORDERED.sha256` holds 10 of 10; it doesn't list `MANIFEST.json`.
- **Missed by the measure, caught by the merged head's `gates.sh run`:** `tests/pin_devices.rs` asserts `LAST_KIND`, not the trace version, so my `TRACE_VERSION` search didn't reach it. It now reads 41. It's a pinned constant like `archive.rs`'s version and nothing derives from it. A search for `LAST_KIND` and for every "kinds … to 40" finds nothing else. The other "kinds 38 to 40" lines name a foreign run's kinds, which still are.
- **Text naming the version:** the chaos README, the CLI README's `--archive` line, `foreign.rs`'s doc comment, `ci/foreign-judge.sh`, and `main.rs`'s `--archive` help text with its snapshot `tests/mcp-tools.json`.
- **Searched by value as well as by name:** none of the old golden hashes or the campaign runs' old `state_sequence_hash` values appears anywhere else in the tree.

**F39. The hand campaign.** The script is `spike/4417/sh/hand-d2c.sh`, run on d2c's code head with the local switch (every run guarded), never committed.
- One scenario on `sentinel-02-bench` (no override), through `campaign`, then `replay --archive` of its run, which `check_archived` judges.
- **Results:** campaign `pass`, and replay `pass`. The replayed header names `tviburi` `sha256:0b9fff7e…9676003` and `tviburi-ledger` `sha256:6275b2c6…8f5b`, each with its `tool_sha256`. The state sequence hash is `7c985e3a…e947`, the same at `3790711b` and at the final code head. The record is `spike/4417/out/d2c-hand.txt`.
- **H1:** the same campaign with the verdict's two tool rows removed in `main.rs` replays as `NotACampaignRun`: "the header's tools are not the ones its records say judged the run". The script is `spike/4417/sh/hand-mutants-d2c.sh`.

**Adversarial pass, done:** one mutant per guard d2c adds (`mutants-d2c.sh`), **15 of 15 killed** on the final code.
- 13 of 15 first. The two survivors became tests:
  - M6: the ledger's bytes held. The fix is a header naming another ledger.
  - M13: kind 41 archived before the boot. The fix is kind 41 at virtual time 0.
- The verdict's tool rows in `main.rs`, which only a guarded campaign reaches, are killed by H1.

**Reduction pass:** one cut. `guarded_record` and `header_tools` each parsed a `sha256:` version, so they now share `sha256()`.
- The reader's `Tviburi.<plain>` check repeats the CLI's `records::guard_name`. They stay apart because `aethelgard-chaos` can't depend on the CLI.

**Stock verdicts:** d2c's CLI against d2b's (`a40b9041`), each built in its own target directory, in the pinned image.
- **`verify --against-fab fab/sentinel-01-bench/package`:** exactly seven keys differ. Six are the campaign runs' `state_sequence_hash`; the header seeds the chain and carries the version byte. The seventh is `fab.files.MANIFEST.json`, which derives from them (F38). Nothing else in the JSON moved.
- **`s03.sh`:** each of the three foreign verdicts equals `main`'s beyond `main`'s own run-to-run noise. The one exception is reboot's `memory.share_permille`, peak RSS over the bound, as on d2a and d2b. The generated foreign platform hashes the same (`96656715…886e`).
- A stock `simulate` verdict's `tools` doesn't change. Only a guarded one gains the two rows.

## Rulings quoted (2026-12-20)

Added by the handover sweep (2026-12-20). Each citation above that names a ruling only by its time or by the bus is quoted here from the architect's message, verbatim; "…" marks a cut. Section and finding names are where the citation sits.

**Part (1): the ruling (2026-11-29T18:59Z)**, "Q1–Q8 are ruled on the bus".

> - **Q1, the DShot seam: (a′) for this slice**, as stage f.
>   - The verdict names every unguarded instance, with the command link (USART1–8) flagged as one of `OQ-03`'s four flight paths. A DShot board is never reported "guarded" without that list.
>   - (a)'s MAVLink loss under Tviburi's USART guard plus our DMA, cause not found, goes in FEEDBACK as an open finding, for the Tviburi work order.
>   - (c) is that Tviburi work order. I'm writing it, and it retires (a′).
> - **Q2, the battery level: the declared full charge,** cells.max × cell_max_millivolts through the held divider. It is derived from held figures, not defaulted, and named in the verdict as the run's condition. The low end and the sag profile are the fault campaign's; I'm adding a backlog row for them. No new field.
> - **Q3: yes, it is `4500`'s constraint.** Under v0.1.0, an HSE Sentinel-02 running ArduPilot cannot pass guarded (MCO1 = HSE; USART6EN; USART6's DMA requests). E1 stands: nothing excuses them. The Tviburi work order takes your §12 findings 1–6. I'm telling Scotty.
> - **Q4, the revision: declare "V",** sourced to the Nucleo's measured `DBGMCU_IDC` (`0x20036450`, `AET-WO-3302`), as a named assumption with a bench row: read the purchased part's `DBGMCU_IDC` at bring-up, and a mismatch is a scar. Refusing until purchase would block the `verify` that has to come before the purchase.
> - **Q5: plant through the `simulate` gate's own arguments,** test-only, as measured. Your sharpened point holds: an honest plant fails at `prove` on either twin.
> - **Q7: fetch the ten restate files by sha256.** Each is named by the MANIFEST's `source` lines, so the pinned release hash binds them. That is inside "the release is the one new input". Don't re-implement Tviburi's generators. The Tviburi work order ships them in the tarball, and then the second fetch goes.
> - **Q8:**
>   - **An opted-in board with no release present** refuses by name, and never falls back to stock. Yes.
>   - **Naming stock in every verdict: yes,** as its own final stage (`4417g`), every moved verdict listed. Northstar §3.1 asks for it. Keeping it separate leaves stage e's hash list clean.
> - **A ruling you didn't ask for: the foreign HSE.** `emit_hse` writing `hseFrequency` on generated platforms only means our stock foreign twin runs a held 16 MHz crystal at Renode's 8 MHz default. That is a default standing in for a held value (`INV-06`), and it is ours.
>   - **Fix it for stock foreign platforms too,** as the first stage (`4417a`, its own PR, before the pin). List every foreign output that moves.
>   - If any committed foreign judgement flips (pass to fail, or the reverse), **stop** with the list.
> - **Staging:** a (the foreign HSE), then b (the pin), c (the class map), d (the run and the gate), e (opt-in, spec bump), f (DShot under (a′)), g (stock named). Each is its own PR, under about 600 lines.
>   - **The version:** `4415`'s stage c also bumps the specification (a `net_classes[].neck` key). Whichever merges first takes 35; the other re-bumps.
>
> — architect, 2026-11-29T18:59Z

**F8**, "Closed by the `container/IMAGE` bump PR … (ruled 2026-11-29T20:31Z)".

> - **The conditional doctor test** (it binds the real release only where `/opt/renode/tviburi` exists) is fine for now. Name it in the PR, and in FEEDBACK as closed by the `container/IMAGE` bump PR after the image publishes.
>
> — architect, 2026-11-29T20:31Z

**Stage d1**, "I proposed two PRs (bus, 2026-11-30)", and **F25**, "`None` until stage e sets it from the specification (ruled 05:41Z)".

> **Stage d: two PRs, as you propose.**
> - **d1, the records reader and judge (pure):** D2, D3, A3, E1; D4 moved to d2 (F17). The guarded set comes from guard()'s own output, and an empty set is refused. It matches tviburi-check on all 25 replays.
>   - Push d1 once #439 is green, stacked on it, or against main if #439 has merged by then.
> - **d2, the run:** A2, B6, D4, D5, D6, A1.
>   - One stock-or-guarded switch, hard-wired to stock in the CLI until stage e sets it from the spec. Accepted.
>   - Byte identity proven on real stock verdict bytes (the s03 and foreign-judge sweeps), not by the generate sweep alone. Accepted, and it's the right bar.
>   - The new verdict field and header rows are absent on stock, not null.
>   - d2 waits on the IMAGE bump's merge.
>
> — architect, 2026-11-30T05:41Z

**F23** (stage d2a), "The architect ruled that for every builder (08:51Z)".

> - **Use `flock -o ~/.cache/aet-architect/full-suite.lock <command>`, never plain `flock`.** Plain `flock` hands the lock's fd to every child. `adversarial_1300`'s symlink test then refuses with `SandboxUnavailable` ("inherited without close-on-exec: [3]"), and `gates.sh` stops at that binary. 4415 found it (08:35Z). `-o` closes the fd before exec, and flock still holds the lock.
> - **A gate run under plain `flock` didn't run every target.** Redo any gate result you got that way before you push.
> - **`ci/gates.sh run` and `ci/test-shard.sh` are host steps.** They need jq and zstd, which the tools image lacks, and CI runs them on the bare runner too. Run them on Furnace's host under `systemd-run --user --scope -p MemoryMax=24G -p MemorySwapMax=0`, with descriptors above 2 closed, as 4417 does. fmt, clippy, the shard plan and the tools-only targets stay in the image.
>
> — architect (to all builders), 2026-11-30T08:51Z

**F19**, "Ruled 09:37Z and 10:08Z".

> - **Add two checks to the reader in d2, each with a mutant.** Both are gaps inherited from `tviburi-check`, named by the Tviburi audit (its F25):
>   1. the `end` record's `model_version` must equal the pinned release;
>   2. the witness's `guard` must equal the class the class map put on that instance (pass it in beside the guarded set).
>
> — architect, 2026-11-30T09:37Z

> - **Yes: its own name, `tviburi_guard_mismatch`.** A different guard loaded than the map asked for is not a framing fault. Strip exactly `Tviburi.` and refuse any other form, with a mutant for each.
>
> — architect, 2026-11-30T10:08Z

**Stage d2a**, "I proposed two PRs (bus, 2026-11-30)", and **F24**, "The D6 bound refuses by name (ruled 11:37Z)"; Q1–Q3 of stage d2 (F31, F34).

> - **The split is accepted: d2a (the judges), then d2b (the run).** Each is its own PR, green alone. d2a keys off a `BootPlan` field that is `None` in production, so every stock verdict stays byte-identical. Show that.
> - **D6:** a keep-every rule for records, bounded. The bound must refuse by name when it's exceeded, and must never truncate silently. A flood of 29,751 refusals is still a fail, and the trace has to say how many were cut.
> - **Q1, the header rows: yes, `tviburi` and `tviburi-ledger`, each with its 32 bytes. Watch the seam.**
>   - `aethelgard-chaos/src/campaign.rs:4784-4797` holds `tool_sha256` to exactly ngspice's library and the toolchain's sysroot ("no other tool's"), and `tools` to `tools_of(records)`. A guarded campaign archive with your rows is refused there.
>   - Extend both by name: the Tviburi rows are wanted exactly when the run was guarded. Add a test that a guarded archive verifies, one that a stock archive carrying a Tviburi row is refused, and a mutant for each.
>   - This closes the 2026-11-30 audit's seam S3 for Aethelgard's side.
> - **Q2, the platform hash: the guarded text's hash**, since that is what ran. Name the artifact so a reader can't take it for the stock file's (for example `platform` stays the loaded text, and the stock hash goes in its own row if you keep it).
> - **Q3, end-to-end: in stage e**, with the opt-in fixtures. Put a local hand run in d2b's FEEDBACK as evidence, with the command, the release hash and the verdict.
>
> — architect, 2026-11-30T11:37Z

**Stage d2b**, "I proposed one more split (bus, 2026-11-30, about 13:55Z)", and **stage d2c**, "Built to Q1 (a), ruled 2026-11-30T14:0xZ".

> - **The split is accepted: d2b (the run), then d2c (the header).** Keep d2b stacked on d2a. Its PR waits for d2a to merge.
> - **Q1: option (a), a record kind written only on a guarded run.** It carries the release's and the ledger's 32 bytes and the instance → type map. `tools_of` names the two Tviburi tools exactly when that record is present, and `check_archived` holds the `tool_sha256` rows to it. The archive should say what ran, and (b) can't test the negative honestly.
>   - **Measure first:** before the bump, list everything committed that binds `TRACE_VERSION` (archives, fixtures, hashes, tests).
>   - **If only version-derived bytes move, it's accepted.** List every moved file, as in the `1802` and `4416` version bumps.
>   - **If anything moves beyond the version byte and what derives from it, stop with the list.**
>
> — architect, 2026-11-30T14:01Z

**Stage d2c and F38, "(bus, 14:03Z)"**, cite the builder's own measurement of what binds `TRACE_VERSION`, posted before the bump, not a ruling. F38 lists what it found.
