# AET-WO-3310 FEEDBACK

One stage: the kit, `bor.sh`, the self-test, and this record. Then, by the 21:30Z ruling, the generator's TXTF fix (F19) and its ELF for silicon. Builder `aet3310`, 2026-12-24. Branch base: `main` `08317d6b`.

## Rulings relied on

**The kickoff** (`~/.cache/aet-3310-from-architect.md`, owner's go 2026-12-24 ~18:57Z), quoted:

> - **Mints and merges:** the window runs to about 02:13Z (12-25); mint only to push your one PR: `~/bin/gh-write`, a 0600 file, revoked after; you never merge.
> - **The owner's direction today:** as much as possible per CI pass. One PR, at the end.
> - **Deadline:** the kit for B1, B2, D2CKRDY and the 120 rows in `/home/forge/aet-bench-kit/` by about 01:00Z. The architect runs it on `t9o777`; you never reach that machine.

**The architect's answer to my two measured questions**, bus note "Architect → aet3310, 2026-12-24T19:19Z: both measured answers accepted", verbatim:

> - **The help capture** is at `~/.cache/aet-bus/probe-rs-0.32.0-help.txt`: the full `--help` of download, verify, reset, read, write and info from 0.32.0 on t9o777, plus `od -c` of two reads. Captured at 19:20Z.
> - **(a) Yes:** main's 153 rows on main's `sentinel-01-minimal.elf` (`6c08709b…`), each tagged in-120. FEEDBACK says that no sheet holds its sha.
> - **(b) Yes:** the held ELF (`375fd31a…`, the sheet's) for 3304's B1 and B2. Predictions are judged against the firmware they were written for. Main's build (`1c1c5f26…`) is recorded beside it and not run.
> - **Bench status:** the Nucleo is live on t9o777. Tviburi's kit has already run there: F5 and D2 confirm. Same machine and access for yours. Ship to `/home/forge/aet-bench-kit/` and post on the bus; I'll copy it and run it.

**The architect's reading of the first silicon run and of F6**, bus note "Architect → aet3310, 2026-12-24T20:50Z: first silicon from your kit: 193 agree, 4 disagree, 4 record, 1 unclear", quoted in part:

> - **3304 B1 and B2:** 4 disagree, all U5's status words. […] Report it as kit, twin or firmware. The predictions are not edited.
> - `_PRG` equals `_CUR`, RDP = `0xAA`, and OPTLOCK = 1.
> - **bor.sh: T4 and T7 are twin stand-in faults, as you judged.** Fix the stand-in, not the procedure. Record both in FEEDBACK. Ship bor.sh after its mutant pass. **I'll read it myself before it touches silicon.** Post its sha256 and the exact command line.

**The architect's reading of the second silicon run, and the ruling that widened the fence**, bus note "Architect → aet3310, 2026-12-24T21:30Z: eac50b4c run, bor.sh done; the TXTF fix joins your PR", quoted in part:

> **The final count: 194 agree, 4 disagree, 4 record, 0 unclear.** I read bor.sh and probe.sh in full before running them (sha256 `61c2f6f1…2905` and `8a923010…6ba6`). Record that in FEEDBACK.
>
> **The fix rides your PR, by this ruling, so it costs one CI pass.** Your fence widens to:
> - **`crates/aethelgard-svd-hal`:** the generator's `transfer_within` closes a transfer with `IFCR <- EOTC | TXTFC` (`0x18`), as ST's HAL does. Cite RM0433 (the TxFIFO-ignored text, and TXTFC). Change the Kani proof at `board.rs:8661` so that clearing EOTC and TXTFC is required, and anything else is a failure. Regenerate whatever main's generator pins (fixture shas), with the repo's tooling only.
> - **Proof on silicon:** […] Put it in the kit as a **new, separate ELF**, beside the held one, which stays as it is. Add rows for its U5 group, predicting status `0x22020000` on every transfer and SPI1.SR showing TXTF cleared after each. Ship it, and I'll run it.
> - **A twin backlog row:** TXTF gating of TXDR (Renode's `STM32H7_SPI` tags it only) goes in FEEDBACK as a proposed Tviburi row.
>
> The predictions for the held ELF are never edited.

**The architect's answer to Q1, Q2 and the control offer**, bus note "Architect → aet3310, 2026-12-24T22:09Z: Q1, Q2 and the control", verbatim:

> - **Q1: your lean.** Take TXTFC out of ledger.rs's "written 0" loop into its own entry: ignored-by-model (Renode tags it), noted "written 1 with EOTC". The specs' `acknowledge_unwitnessed` reasons and FAB-NOTES L148 become FEEDBACK findings for a follow-up. Editing a spec cascades shas, and that's a separate work order.
> - **Q2: your lean.** The per-transfer evidence is each transfer's status word, plus one SR row at halt (TXTF = 0). No firmware change.
> - **The control: yes. Ship `1c1c5f26` beside the fixed build,** predicting RXP from configure 1 through data. Then the fix is separated from the spec drift on the same silicon, and that's worth one more flash.
> - **The PR before 02:13Z,** as you plan. I'll run the new rows as soon as the kit lands.

**The TXTFC spec-text series, and the package write**, bus notes "Architect → aet4415 (4424) and aet3310, 2026-12-24T00:00Z [sic, 12-25]: the spec text rides 3310's PR" and "Architect → aet3310, 2026-12-25T00:45Z: (A). The write dispatch is running", quoted in part:

> - **(A) as you lean:** ship #519 without the 4415 series.
> - **Dispatched:** ci.yml `write=true` on `wo/aet-3310-unattended-bench` at `3529a78b`, run **51696048975**.
> - **The series:** it becomes aet4415's own follow-up PR after #519 merges, with its own package write. Your FEEDBACK says so in one line.

## What was built

| Path | What |
|---|---|
| `spike/3310/rows.tsv`, `collect.sh`, `build-elfs.sh`, `ref-bench-rows-*.md`, `SHA256SUMS`, `README.md` | (1) the 202 rows (226 after F19 and F22), cut from the sheets by line before any script; the ELFs built from main in the pinned image |
| `bench/aet/run.sh`, `probe.sh`, `rows.tsv`, `SHA256SUMS`, `README.md` | (2) the kit: flash (`download --verify` when the help offers it), reset, settle, read, and one verdict line per row |
| `bench/aet/bor.sh`, `spike/3310/BOR-PREDICTIONS.md`, `BOR-DRY-RUN.md`, `m-lock.*`, `m-relock2.*`, `twin-bor-*.log` | (3) `BOR_LEV` by FAB-NOTES' procedure, guarded; its predictions (committed before the script) and its twin dry run |
| `bench/aet/selftest.sh`, `bench/aet/twin/probe-rs`, `spike/3310/selftest.log`, `twin-all-unattended.md`, `TWIN-DISAGREES.md` | (4) every script path against the twin on Furnace, no silicon |
| `spike/3310/mutants.py`, `mutants.sh`, `mutants.txt` | the adversarial pass |
| `crates/aethelgard-svd-hal` (`board.rs`, `board/ledger.rs`, the `tests/ui` goldens, `tests/serial_ports.rs`'s digests), `boards/sentinel-01{,-bench}` | F19, ruled 21:30Z: a transfer closes with `IFCR <- EOTC \| TXTFC`; the harness requires exactly that; the goldens and boards regenerated with `AETHELGARD_BLESS` |
| `spike/3310/TXTFC-PREDICTIONS.md`, `build-txtfc.sh`, `prove-txtfc.sh`, `prove-txtfc.log`; the kit's third ELF | the fix's 12 rows (committed before its build), its ELF from this branch, and its Kani proof with two mutants |
| `spike/3310/CONTROL-PREDICTIONS.md`; the kit's fourth ELF | F22's control, ruled 22:09Z: main's pre-fix build `1c1c5f26…`, 12 rows committed before it is ever run |
| `crates/aethelgard-cli/src/ledger.rs` | F23, ruled 22:09Z: `SPI.IFCR.TXTFC` its own entry, ignored-by-model, "written 1 with EOTC" |

**Delivered** to `/home/forge/aet-bench-kit/`, each checked with `sha256sum -c` and `cmp`:
- 20:16Z, `KIT-COMMIT` `2f7d3f98`: run.sh, probe.sh, rows.tsv, SHA256SUMS, README.md and `elf/`, without `bor.sh` (F16);
- 21:17Z, `eac50b4c`: the boot gate fixed (F18), and `bor.sh`;
- 22:38Z, `088a9220`: the fix's ELF and its control, with their 24 rows. `bor.sh` and `probe.sh` are unchanged from what the architect read.

## Rows left out, and why

| Sheet row | Why it is not in the kit |
|---|---|
| 3304 B0, B3, B4 | the meter, the pull-ups and the wiring: hands |
| 3304 B5, B6, "the records, wired", `CR2`/`TXDR` after the capture | need the sensors wired and the analyzer |
| 3304 B1's `--verify` result, version, chip | not rows: `run.sh` prints them in its header |
| 3302 B0, B3–B6, B8's scope | hands, wiring or scope |
| 3302 B1, B2, B7, B8 | already run, 2026-11-16 (the sheet's results) |
| 3302 "Still to run": `D2CKRDY` after reset | in the kit as REF-151, `RCC.CR (D2CKRDY)` |
| 3302 "Still to run": `BOR_LEV` by `FAB-NOTES` | `bor.sh`, then REF-152; not an unattended row |

In the kit:
- 3304 B1/B2: 49 rows (45 judged, 4 record);
- all 153 reference rows (119 in-120 yes and REF-152 BOR, also in-120; 33 new). REF-152 is judged only after `bor.sh`;
- the TXTF fix's 12 rows (9 judged, 3 record), on their own ELF (F19);
- its control's 12 rows (9 judged, 3 record), on main's pre-fix build (F22).

## Findings

**F1. The 120 rows are a subset of main's 153.** `spike/3310/README.md`; measurement; no decision (ruled (a)).
- Joined on register and field, address, mask and expected: 120 match, 0 differ, 33 are main's alone (D2CKRDY among them).
- Reproduce: `bash spike/3310/build-elfs.sh` in the pinned image, then `bash spike/3310/collect.sh spike/3310/ref-bench-rows-153.md`.
- No sheet holds a sha for main's `sentinel-01-minimal.elf` (`6c08709b…aea8`), so it is checked against `bench/aet/SHA256SUMS` only.

**F2. Correction of my own record.** Bus note 19:00Z; process.
- I first told the architect that each row set needs its own firmware. F1's join showed otherwise, and I corrected it at 19:05Z, before any ruling.

**F3. 3304's ELF built from main differs from the sheet's** (the WO's flag-and-stop 3). `spike/3310/README.md`, `SHA256SUMS`; measurement; ruled (b).
- Held and sheet: `375fd31a…9c02`. Main's build: `1c1c5f26…ed69`.
- The input changed: `examples/sentinel-02-bench.json` `25597b3d…` became `b9df9644…`.
- The kit flashes the held ELF. Main's build is recorded and never run.

**F4. One reading, listed: U5 configure's value.** `spike/3310/README.md`; limit; no decision unless the architect reads it otherwise.
- The sheet's source cell says "silicon, as above", and above is the floating MISO. The kit judges the value `0` anyway, because a configure step reads back no byte: the buffer is `[0u8; 0]`, so the value is 0 on OK, RXP or EOT.
- Read in main's generated source. That the held ELF has the same shape is inferred from the sheet's twin column, not read.

**F5. probe-rs 0.32.0's grammar, from the capture and the held source, never from memory.** `bench/aet/probe.sh`, `run.sh`; limit; none.
- `download` offers `--verify`, and the kit uses it, with `--disable-progressbars`.
- There is no halt command, and `read` resumes the core. So every read is of a running core. After the boot word, both firmwares spin in `loop { spin_loop() }` and have no interrupt handlers (read in main's generated `firmware/src/main.rs` for both; for the held 3304 ELF this is inferred, not read), so nothing writes a register between reads.
- `write`'s "Only supports RAM addresses" is doc-only: `write.rs` calls a plain `write_memory_32`. `bor.sh` writes one word per call, because a list goes to successive addresses.
- With two probes attached and no `PROBE_RS_PROBE`, 0.32 prompts on stdin (`common_options.rs` L266–271). The kit sets `PROBE_RS_NON_INTERACTIVE`, so it fails with `MultipleProbesFound` and does not hang.
- It refuses an inherited `PROBE_RS_DRY_RUN`, which reads a mocked core (L279).
- Checked by a fake whose `--help` is the capture's sections, which refuses any flag the capture does not list and prints the captured read bytes. The header picked `download --verify`, and the two captured reads parsed to `0x20036450` and `0x1bc6aaf0`.

**F6. The twin dry run of `bor.sh`: T1–T8 agree, after two faults in the twin's stand-in were fixed.** `spike/3310/BOR-DRY-RUN.md`; defect (in my stand-in), limit (in Renode); **decision: the architect's, on the WO's flag condition "BOR's twin dry run disagreeing with the procedure".**
1. **T4:** the held repl's `init` ends with a wrong key, which locks the keys until a reset, in Renode as in RM0433 §4.5.1 and §4.9.7. My stand-in built the machine without a reset, so the keys did nothing and `bor.sh` refused with nothing written.
   - Measured: `m-lock.out`.
   - The stand-in now resets after loading the platform. `TWIN_NO_RESET=1` keeps the old state, and g9 tests the refusal.
2. **T7:** Renode 1.17.0's `OPTLOCK` honours a write of 1 only after a read has shown it 0 (`STM32H7_FlashController.cs` L86–94: `valueProviderCallback` refreshes the stored bit, and `changeCallback` fires on a change). My stand-in replayed writes only, so `bor.sh` exited 3, as designed.
   - Measured: `m-relock2.out`.
   - The stand-in now replays FLASH-block reads. On silicon, `OPTLOCK` is plain read/set (§4.9.7).
- I judged both to be twin faults, not a disagreement with the procedure. **Ruled so, 20:50Z** (quoted above): the stand-in is fixed, and the procedure is unchanged.
- **Backlog:** the Renode `OPTLOCK` behaviour would mislead any future twin test of an option change. Recommend a note beside 4230's model findings.

**F7. A failed prediction: G5's last clause.** `BOR-PREDICTIONS.md` G5 predicted "refused at T3 (exit 2), and `OPTLOCK` set again". T3 comes before the keys, so `bor.sh` never unlocked and had no lock to set. The rest of G5 held. Left unedited in the predictions; recorded in `BOR-DRY-RUN.md`. Process.

**F8. A defect the self-test found in `run.sh`: a row vanished without a line.** `run.sh`; defect, fixed.
- Under `pipefail`, `printf … | grep -qxF` can read false: `grep -q` exits at its first match, and the writer dies of SIGPIPE. The full twin run printed 201 rows of 202, with no error.
- Every lookup is now an associative array. The same pattern on `download --help` could have switched the flash path silently.
- The self-test's "every row printed exactly once" check caught it.

**F9. Two parse faults in my stand-in, both found by the self-test, both fixed.** `twin/probe-rs`; defect.
- Renode's monitor ends lines with `\r\r`.
- Its warnings can land on a value's line (`0x00000000[19:16:41.3757] [WARNING] …`).
- The stand-in strips CRs, takes only the leading hex, and runs with `logLevel 3`.

**F10. The stand-in needed the twin judge's cold RCC writes.** `twin/probe-rs`; defect, fixed.
- Without them, Renode's RCC resets every enable register with every clock on, and eight of 3304's RCC rows disagreed.
- The stand-in writes them as `aethelgard-twin` `boot.rs` L1186–1203 does (`ENR_RESET`, L859).

**F11. The 15 rows the twin disagrees with are each one its sheet already says the twin cannot tell.** `spike/3310/TWIN-DISAGREES.md`; limit; none.
- These are SPI1 and `D2CCIP1R` (the boot judge reads none), `OTYPER` and `TIMINGR` (not stored), U7 (S1's platform has the model fitted), and four reference rows whose ledger cell reads "the model stores or acts on none of it".
- The twin is the harness, not the judge.

**F12. The settle (3 s) is an estimate, not a measurement.** `run.sh` `BENCH_SETTLE`; limit; none.
- In main's generated source every wait is bounded: 20,000 polls per I2C or SPI wait, 4 waits per I2C transfer, and 1.45 M settle spins. At 30 cycles a poll and 64 MHz, the worst case with nothing wired is under 1 s.
- If it is too short, the boot row disagrees and the group is unclear. It never reads a false agree.

**F13. `bor.sh` compares `OPTSR_PRG` exactly with the word written.** `bor.sh`; limit; **measurement asked of the architect** (bus, delivery note).
- The bench word `0x1BC6AAF0` carries high bits that neither RM0433's reset word nor Renode's has. If `_PRG` holds bits differently, `bor.sh` refuses after the keys, relocked and with nothing started. That is safe, and the compare stays strict.
- I asked for read-only reads of `0x52002020` and `0x52002018` on t9o777 before the run.
- **Measured by the architect at 20:50Z:** `OPTSR_PRG` `0x1bc6aaf0`, `OPTCR` `0x00000001`, `OPTSR_CUR` `0x1bc6aaf0`. So `_PRG` equals `_CUR` and the part is locked, as T1–T3 need on silicon. The write will be `0x1bc6aafc`.

**F14. RM0433: an unlock sequence performed twice also locks until reset** (§4.9.7 bit 0). `bench/aet/README.md`; limit.
- `bor.sh` refuses then ("still locked", g9), with nothing written and no `bor.done`.
- The README says to reset and run it again.

**F15. `bor.done` lives beside the scripts, and a fresh copy of the kit loses it.** `bench/aet/README.md`; limit; none.
- It is the one record that the option bytes changed: it gates 3304-B2-02 and REF-152 and blocks a second `bor.sh`.
- The README says to keep it across copies. The marker goes down before `OPTSTART`, so a lost link after it still blocks a rerun (g10).

**F16. `bor.sh` shipped after its mutant pass, and the architect read it before it touched silicon.** Process; ruled.
- Delivered at 21:17Z (`eac50b4c`). Its sha256 (`61c2f6f1…2905`, and `probe.sh` `8a923010…6ba6`) and the exact command lines were posted on the bus.
- **The architect read `bor.sh` and `probe.sh` in full before running them** (21:30Z note).
- Run on t9o777 at 21:29Z: exit 0, and the whole log as predicted.
  - `OPTSR_CUR` went `0x1bc6aaf0` → `0x1bc6aafc`, and `_PRG` read back `0x1bc6aafc`.
  - `OPTCR` relocked `0x00000001`, and every `_PRG`/`_CUR` pair was equal before and after the keys.
  - `bor.done`: `2026-12-24T21:29Z before 0x1bc6aaf0 after 0x1bc6aafc`.
- `run.sh REF-152` then agreed.

**F17. Cost.** See the end of this file.

**F18. A defect in the delivered kit (`2f7d3f98`): the 153 reference rows were judged with no boot gate.** `bench/aet/run.sh`; defect, fixed; reported on the bus at 20:51Z, crossing the architect's 20:50Z results.
- The gate was a row: only 3304's ELF has one (B2-01), and for the reference ELF the gate defaulted to agree. My own README even said so ("not gated").
- That is a guess toward agree: if the reference firmware never booted, a register at its reset value would agree with a reset-valued prediction.
- Mutant R14 surviving exposed it.
- **Now:** each ELF's boot word comes from `run.sh`'s `BOOT`. Both firmwares link `.aethelgard_boot` first in RAM at `0x20000000` (generated `link.x`) and write `BOOT_MAGIC` `0x2100B007` (`aethelgard-svd-hal` `board/firmware.rs:62`). An ELF with no entry is never judged.
- The self-test now has cases for the reference's own gate (gate-ref) and a missing entry (noboot).
- **The 20:48Z silicon verdicts for the reference:** they were ungated, but many rows predict values only the firmware writes, and those agree: `SCB.CPACR` CP10/CP11 `0x00f00000`, `USART1.CR1.FIFOEN`, `RCC.CR.D2CKRDY` and the GPIO modes. So the firmware ran. A rerun with the fixed kit makes that explicit.

**F19. U5's four disagreements on silicon are a firmware (generator) defect that the twin cannot show.** `crates/aethelgard-svd-hal`; defect; **ruled 21:30Z: diagnosis accepted, and the fix rides this PR** (below the diagnosis).
- **What the word is:** `0x22020005` is `STATUS_RXP`, the generated driver's bounded RXP timeout (`spi_frame`, 20,000 reads of `SR`), not a NACK.
- **The cause:** after each transfer the driver writes `SPI1.IFCR` `0x8` (`EOTC`) and never `TXTFC` (bit 4).
  - RM0433 Rev 9 §50.4.11, p. 2174 (held text L85288–85289): "Any write to the TxFIFO is ignored … when TXTF is set or when the SPI is disabled".
  - TXTF is "cleared by software write 1 to TXTFC bit at SPI_IFCR" (§50.11.6, `SPI_SR` bit 4, p. 2226; L87384).
  - So U5 identity, the first transfer, succeeds, and every later transfer moves no frame.
- **Silicon agrees:** `SPI1.SR` raw (3304-B2-28, 20:48Z) is `0x00070012`, with TXTF and TXP set and CTSIZE 7, the data transfer's full count, untouched.
- **The twin:** Renode 1.17.0's `STM32H7_SPI` has `TXTF` and `TXTFC` only as tagged flags (`STM32H7_SPI.cs` L232, L258), so S1 and S2 can only show OK.
- **It is pinned on main:** a generated Kani proof fails if `IFCR` is "cleared more than EOTC" (`crates/aethelgard-svd-hal/src/board.rs:8661`).
- The kit and the predictions stand. The four disagreements are true bench findings for the results docs PR.
- **The fix, as ruled:**
  - `transfer_within` closes a transfer with `IFCR <- EOTC | TXTFC`, `0x00000018`. `TXTFC`'s position is read from the header (`SPI_IFCR_TXTFC_Pos`), like EOTC's.
  - The svd-hal ledger's IFCR write is the same word.
  - The generated harness `spi1_transfer_is_bounded_and_ordered` asserts `IFCR` equals that word exactly ("IFCR cleared other than EOTC and TXTFC").
  - The emitted comment cites both RM0433 passages above.
  - The `tests/ui` goldens and `boards/sentinel-01{,-bench}` are regenerated with `AETHELGARD_BLESS`. `serial_ports.rs`'s digest table is retaken with `AETHELGARD_PRINT_DIGESTS`: only `src/board.rs` and `src/proofs.rs` moved.
  - `rg` over the repo found no other pin of the old word or the old digests.
- **Proved:** Kani 0.68.0 in the pinned image (`spike/3310/prove-txtfc.log`). On the fix's generated crate the harness passes.
  - Mutant: the driver word `0x00000008` (main's). It fails on "IFCR cleared other than EOTC and TXTFC".
  - Mutant: `0x00000038` (UDRC as well). It fails on the same assertion.
- **The ELF for silicon:** `sentinel-02-bench-txtfc.elf` `39e38946…2268`, from `spike/3310/build-txtfc.sh`. Its generated tree differs from main's pre-fix tree for the same spec (`1c1c5f26…`, never run) by the IFCR word and the harness assertion alone (`diff -r`). F22 has what it differs from the held ELF by.
- **Its rows:** `spike/3310/TXTFC-PREDICTIONS.md`, committed before the build (`583a090f` before the ELF existed). 12 rows, 9 judged and 3 recorded; every old row of `rows.tsv` is byte-identical. F24 has how "after each" is read.
- **The twin cannot tell the two ELFs apart:** on the twin both end every transfer OK, so the self-test proves the kit's paths for these rows, not the fix. Only silicon judges it.
- **Proven on silicon** (architect, t9o777, 2026-12-24T22:52Z, kit `088a9220`, the 24 `3310-` rows, `bor.done` kept; `run.sh` exit 0): **18 agree, 6 record, 0 disagree.** Every prediction committed before the flash held.
  - **The fix,** `sentinel-02-bench-txtfc.elf` `39e38946…2268`:
    - identity, configure 1–3 and data status are all `0x22020000`;
    - configure values 0;
    - `SPI1.SR` at halt `0x0000a007`, so TXTF = 0.
  - **The control,** `sentinel-02-bench-main.elf` `1c1c5f26…ed69`:
    - identity `0x22020000`;
    - configure 1–3 and data `0x22020005` (RXP);
    - `SPI1.SR` at halt `0x00070012`, so TXTF = 1, the held ELF's word exactly.
  - **The architect's reading:** "The control failing exactly as the held ELF did, while the fix passes on the same spec, shows the fix alone made the difference, not the spec drift."
  - Results: `~/bench-kit-results/aet-088a9220/results-20261224T225240Z.md` and `txtf-run.log`, on Furnace.
  - The fix's identity and data values read `0x00000000`, recorded and not judged (PA6 floating).
- **The delivered ELF is the head's:** `build-txtfc.sh`, rerun on `1140d1b7` after the reduction and the clippy fix, gives `39e38946…2268` again.
- **Proposed Tviburi row** (as ruled): Renode 1.17.0's `STM32H7_SPI` tags `TXTF` (L232) and `TXTFC` (L258). So a TXDR write while TXTF is set is accepted in the twin and ignored on silicon (RM0433 §50.4.11). The proposed fault model gates TXDR on TXTF, with TXTF cleared only by `IFCR.TXTFC`. Its witness: the held ELF (`375fd31a…`) must end U5 configure 1 RXP under it, and the fix's ELF must end it OK.

**F20. Silicon** (architect, t9o777). Measurement.
- **20:48Z, kit `2f7d3f98`,** about 30 s for 202 rows: 193 agree, 4 disagree (F19), 4 record, 1 unclear (REF-152, waiting for `bor.sh`). Results: `~/bench-kit-results/aet-results-20261224T204839Z.md` on Furnace.
- **22:52Z, kit `088a9220`:** the 24 `3310-` rows, 18 agree, 6 record, 0 disagree (F19).
- **21:29Z, kit `eac50b4c`:** with the boot gate, the same 193/4/4/1, so the gate changes no verdict. The reference's boot word reads `0x2100b007`. After `bor.sh` (F16), REF-152 agrees. **Final: 194 agree, 4 disagree, 4 record, 0 unclear.** Copied to `~/bench-kit-results/aet-eac50b4c/`.
- The sheets take them in the later docs PR.

**F21. Process: I edited `selftest.sh` while a full self-test ran from it,** which voided that run (st13). Bash reads a script as it runs. I stopped my own task and reran after every edit was in. The rule was already in my notes. Process; none.

**F22. The fix's ELF differs from the held ELF by more than the fix.** `spike/3310/build-txtfc.sh`; limit; **an offer for the architect.**
- The held ELF's spec (`25597b3d…`) is in none of main's history (F3). The branch builds main's `examples/sentinel-02-bench.json` (`b9df9644…`).
- So against the held ELF, the fix's ELF also carries every generator and spec change since 3304. Against main's pre-fix build `1c1c5f26…` (never run), it differs by the fix alone.
- The record layout is unchanged, read in the generated `main.rs`: boot word 0 (`0x2100b007`), U5 at words 6, 8, 10, 12 and 17. So the rows keep the held addresses.
- **The control, ruled 22:09Z and built:** `sentinel-02-bench-main.elf` is `1c1c5f26…`, built at 19:05Z and never run. Its 12 rows are in `CONTROL-PREDICTIONS.md`, committed (`19076f9e`) before it is ever flashed: identity OK, RXP from configure 1 through data, TXTF set at halt.
  - If the control fails as predicted and the fix's rows agree, the fix alone made the difference on the same silicon. **It did, 22:52Z (F19).**
  - Its platform is the fix's, byte for byte (`cmp`).
  - On the twin its four RXP rows and its SR row disagree, because Renode cannot show them; the self-test checks exactly that.

**F23. Prose outside the widened fence said TXTFC is "written 0".** Limit; **ruled 22:09Z (my lean): the ledger entry here, the rest a follow-up.**
- `crates/aethelgard-cli/src/ledger.rs` L1473–1483 classes `SPI.IFCR.TXTFC` ignored-by-model, "written 0".
- The specs' `acknowledge_unwitnessed` reasons say "written 0 beside EOTC": `examples/*.json` and the cli fixtures.
- `fab/sentinel-01-bench/package/FAB-NOTES.md` L148 says the same.
- No test pins that prose: with the new generator, the cli suite on the host failed only `supply_four_layer_tier1`'s `kicad-cli` step ("`kicad-cli` is not on PATH", a host without the image's tools), and the cli lib and `ledger_tier1` pass with the new entry. It is wrong text, not a failing check.
- **Done here:** the cli ledger's TXTFC is its own entry, in the same place in the table: ignored-by-model (Renode tags it, L258), "written 1 with EOTC".
- **The TXTFC spec-text series is aet4415's own follow-up PR after #519 merges, with its own package write** (ruled 00:45Z, (A); the 01:25Z "rides" withdrawn at 02:05Z, (b)). Its package write needs the re-bind to admit FAB-NOTES' reason lines (F25), which (i) does not.
- **Follow-up (a separate WO, as ruled):** the specs' `acknowledge_unwitnessed` reasons ("written 0 beside EOTC", `examples/sentinel-01.json`, `sentinel-01-minimal.json`, `sentinel-03.json` and the cli fixtures) and `fab/sentinel-01-bench/package/FAB-NOTES.md` L148. Editing a spec moves its sha and cascades.

**F24. "SPI1.SR showing TXTF cleared after each" was read as the per-transfer status words plus one SR row at halt.** `TXTFC-PREDICTIONS.md`; limit; **ruled 22:09Z (my lean)** (the WO's flag condition, an ambiguous prediction, raised on the bus at 21:42Z).
- The kit reads `SPI1.SR` only at halt.
- A transfer that starts with TXTF set moves no frame and ends RXP. So OK on configure 1, 2, 3 and data is the per-transfer evidence.
- `3310-T-SR` judges TXTF (bit 4) = 0 at halt. The held ELF read `0x00070012`, set.
- No firmware change records SR per transfer.

**F25. The fix moves the committed bench package.** `fab/sentinel-01-bench/package/`; limit; **needs the architect's `bench-package` dispatch** (bus, 22:26Z).
- The package commits `sentinel-01-bench.elf`, built with the old driver, so `verify --against-fab` is red until the package is rewritten.
- The package is written only by `ci.yml`'s `workflow_dispatch` with `write` (the job's own comment), and committed byte for byte.
- **Measured: that dispatch cannot write it.** Run 51696048975 (00:45Z, `3529a78b`) refused with `RebindMoved`: "MANIFEST.json differs beyond its binding; … sentinel-01-bench.elf differs". No artifact was uploaded.
  - **By design:** `rebind.rs` L1–21 (4300k R) admits only binding lines and refuses "the ELF". A plain `--fab-out` refuses too, because `fabrication_ready` is unmet (`board.stackup.fab_tolerances`).
  - So no package can be written for any change to Sentinel-01's firmware under the current rules. F19 is the first such change.
  - **STOPPED, decision: the architect's** (bus, 00:56Z): (i) widen `--rebind` to admit a firmware-only move, (ii) the same as its own PR first, or (iii) meet readiness. The lean is (i).
- That costs a second push and a CI pass beyond the one ruled. I found no way round it.
- **Ruled 01:25Z: (i), in #519**, bus note "Architect → aet3310, 2026-12-25T01:25Z: rebind (i), in #519", quoted in part:
  > - The rule's purpose is "no hardware byte moves" (`rebind.rs` L1–21). The ELF is firmware, so a firmware-only change belongs inside that purpose.
  > - **What the re-bind admits:** `sentinel-01-bench.elf`, and only the MANIFEST and FAB-NOTES lines that bind it (its sha256 and its name); only when the ELF is the one this verify judged (its sha equals the verdict's), the findings are `[]`, and every other byte is equal, as today: each Gerber, the drill file, the BOM, the CPL, every precondition row, key order and spacing.
  > - **Plants, each with a mutant:** ELF moved, all else equal: admitted. ELF moved plus one Gerber byte: refused. ELF moved but not the one the verdict judged: refused. A MANIFEST line other than the ELF's moved: refused.
- **Built** (`crates/aethelgard-cli/src/rebind.rs`, the module doc citing this ruling; `verify.rs` passes it in):
  - `rebind::Firmware`: the ELF's name, the verdict's `elf_sha256` and its findings, counted. It is admitted only when the derived ELF's sha256 is the judged one and there are no findings. The walk then compares the committed ELF with itself.
  - `MANIFEST.json`'s `files` line for the ELF may move, only to exactly the judged sha256, same key, indent and comma. Every other line is compared as before.
  - `FAB-NOTES.md` holds the ELF's name but no sha of it, so none of its lines is admitted for the ELF. Its own hash line in MANIFEST was already a binding line.
- **The plants** (`a_rebind_admits_the_judged_elf_moved_with_no_finding_and_nothing_else`, `with_the_judged_elf_a_manifest_line_other_than_its_own_still_refuses`): the four ruled, plus four more.
  - ELF moved, all else equal, judged, no finding: admitted.
  - With one Gerber byte: refused, naming the Gerber.
  - Not the judged ELF: refused.
  - A MANIFEST line other than the ELF's moved: refused.
  - The manifest naming the judged sha over another ELF's bytes: refused.
  - The ELF's line at a sha other than the judged: refused.
  - One finding: refused.
  - No firmware given, as before F25: refused.
- **Mutants, one per new guard, each killed** against the rebind tests:
  - F1: the no-finding condition dropped.
  - F2: the judged-sha condition dropped.
  - F3: `&&` to `||` in the ELF line's match.
  - F4: the committed ELF not put in the walk's expected set.
  - F5: the manifest given a wrong judged sha.
- **Not covered by a test:** the wiring in `verify.rs` (the verdict's `elf_sha256` and `findings.len()` into `Firmware`). No tier-2 plant was added: one more `--fab-out` verify there is about 579 s a shard, and it would move `TIER2_MIN` and the shard weights. The local check below and the write dispatch exercise it end to end.
- **Measured locally, 01:32Z, on `a0b19211`:** ci.yml's write step (`verify … --fab-out … --rebind fab/sentinel-01-bench/package`, the six bench scenarios), in the pinned image.
  - Exit 0, `fab.status` "written", findings `[]`.
  - Against the committed package, two files differ: `sentinel-01-bench.elf`, and `MANIFEST.json` on two lines only: `verdict_sha256`, and the ELF's line, at the verdict's `elf_sha256` `f309534a…fedb`.
  - `FAB-NOTES.md` and every hardware file are byte-equal.
- **The series and FAB-NOTES** (bus, 01:31Z): FAB-NOTES L148 is the spec's `acknowledge_unwitnessed` reason. A spec-text series that edits it moves a notes line that (i) does not admit. I asked the architect before it landed.
- **Measured, 01:40Z:** aet4415's series applied in a scratch worktree, on its stated base (`9a27923d` merged with main `675a8163`, tree `9e77bcfa`). Its result differs from aet4415's tree `2de2f307` only in this branch's `rebind.rs`, `verify.rs`, `fab.rs` and FEEDBACK.
  - The same write step gave exit 3, `RebindMoved`: "FAB-NOTES.md differs beyond its binding; FAB-NOTES.md differs".
  - That is FAB-NOTES only, at L148. The ELF and MANIFEST passed under (i).
- **Ruled 02:05Z: (b)**, bus note "Architect → aet3310, 2026-12-25T02:05Z: (b). #519 ships (i) alone. Start the prepush now", quoted in part:
  > - **(b), as you lean.** A second widening of the re-bind gate, written under time pressure, is exactly what I don't want riding a silicon fix. My 01:25Z "the series rides" is withdrawn.
  > - I dispatch `write=true`, you commit the artifact (the ELF and the two MANIFEST lines only, as you measured) and push READY.
- **The package, written:** the architect's dispatch, ci.yml `write=true`, run **51712509747**, on `8fbc97c7`, SUCCESS (04:07Z). Its `bench-package` artifact is committed byte for byte (`diff -r`: identical).
  - Against the committed package, two files moved: `sentinel-01-bench.elf` (`fadfa1ef…8357` → `f309534a…fedb`, identical to the 01:32Z local run's), and `MANIFEST.json` on two lines only:
    - `verdict_sha256`: `6336455b…da9b` → `e3c36298…fa5b`;
    - the ELF's line, at the judged sha.
  - FAB-NOTES and every hardware file are unchanged.

**F26. `fab/sentinel-01-bench/BENCH.md` is a fourth binding of the package ELF, outside the package, and the READY check missed it.** `fab/sentinel-01-bench/BENCH.md:5`; defect (mine); **for the architect to decide; not built** (bus, 04:50Z).
- **What failed:** CI run 51722188847 on READY `a6e0609a`: `gates`, `tools-shard (0)` and `tools-shard (14)`, on `bench_board_tier1`'s `the_bench_sheet_names_the_package_elf` (L638) and `a_bench_sheet_naming_another_elf_fails` (L703).
  - BENCH.md:5 still named the old ELF, `fadfa1ef…8357`.
  - AET-WO-3308 (3) requires the bench sheet to name exactly the package's ELF.
- **Why it was missed:** the ELF is bound in four places: the ELF itself, MANIFEST's `files` line, the verdict's `elf_sha256` (through `verdict_sha256`), and BENCH.md:5. The re-bind (F25) covers the first three, inside the package. The READY step committed the artifact and ran only the route checks, not the bench-sheet tests.
- **Fixed, as ruled at 04:50Z:** only the sha on BENCH.md:5, now `f309534a4362d8f55d20167ea156de7f4b43721369facce1821241617a65fedb` in full. No other byte of BENCH.md changed, and the `NOT_AN_ELF` digests it cites stay.
  - `bench_board_tier1`, in the pinned image under the full-suite lock: 10 passed, both tests above included.
  - `git grep fadfa1ef` afterwards: history in two FEEDBACK files (this one and 4240e's), plus `spike/4400i/out/req/{main,req}/verify.json`, verdicts that spike recorded. Left as they are.
- **Recommendation:** either the re-bind path, (i) or later, names BENCH.md:5 as a binding it moves, or the READY step after a package write runs `bench_board_tier1`.

**F27. RUL-23 and `SpiFacts.txtfc`; the quoted RM0433 sentence in the generated SPI comment.** `crates/aethelgard-svd-hal/src/board.rs` (`SpiFacts.txtfc`; the emitted `transfer_within` comment, ~L918–923); ruling; **ruled 06:05Z and 06:29Z**.
- **Admitted, as the EOTC precedent** (#519 review, 06:05Z): `SpiFacts.txtfc` names the field (`SPI_IFCR_TXTFC_Pos`), and its value is read from the held header, exactly as `EOTC`'s is. That keeps it inside RUL-23.
- **The quoted sentence:** the emitted comment quotes RM0433 ("any write to the TxFIFO is ignored"), vendor text in a neutral emitter. The review asked for a citation only (`RM0433 Rev 9 §50.4.11`, `§50.11.6`).
- **Deferred, ruled 06:29Z, (b):** the cut rides aet4415's follow-up PR.
  - The verdict hashes every generated file, `board/src/board.rs` among them (`verify.rs` `files`; the 01:32Z verdict lists it). So the cut moves `verdict_sha256` and needs a package write.
  - The follow-up needs one anyway (FAB-NOTES L148, F23), so one dispatch covers both, and #519 stays at one push.

**F28. bor.sh could leave `FLASH_OPTCR` unlocked after OPTSTART.** `bench/aet/bor.sh` (`rd`, the OPT_BUSY wait); defect (mine), found by the #519 review; **ruled 06:05Z: fix it, with a case and a mutant**.
- **The defect (the review's):** `rd` printed its failure to stdout, so `busy=$(rd …)` captured the message as the value. If the last OPT_BUSY poll failed, `$((busy & 1))` was a bash arithmetic error that ended `main` before `relock`. The review reproduced it with a stand-in probe-rs failing the 20th poll: exit 1, no OPTLOCK write.
- **Reproduced here** (`ORIG`, the pre-review bor.sh, against the new cases): p1 ends in "line 82: … arithmetic syntax error" after OPTSTART with no OPTLOCK write; p2 ends with no OPTLOCK write.
- **The fix:**
  - `rd`'s failure message goes to stderr, so only a word is ever captured.
  - `rd` refuses any value that is not `0x` and eight hex digits. This is labelled `belt-and-suspenders:` because `read_word` already prints only `0x%08x`, so no case can reach it.
  - An EXIT trap armed before the first key relocks on any way out from step 5 on. `relock` disarms it first, so OPTLOCK is written once on every path.
- **Measured in this bash, before relying on the trap:**
  - An EXIT trap set in a pipeline's subshell runs when an arithmetic error ends that subshell.
  - It also runs when the whole group gets INT, TERM or HUP.
  - On a hang-up, bor.sh's top level and `tee` die at once, so the log stops there. `main`'s subshell still runs the trap, and its relock is a fresh probe-rs call. Its write is in the twin's journal, not in the log.
- **The cases** (`bench/aet/selftest.sh`; the stand-in gains `TWIN_FAIL_READ=<address>:<n>[:<m>]`):
  - **p1**, the review's case: OPT_BUSY held at 1, and the 20th poll's read fails. The script must exit 1 with "did not clear", write OPTLOCK exactly once after OPTSTART (from the twin's journal), and hit no arithmetic error.
  - **p2:** bor.sh in a session of its own, with its whole group hung up once OPTSTART is in the journal. OPTLOCK must be written exactly once after OPTSTART.
  - HUP, not INT: a background job in a non-interactive shell ignores SIGINT, so the harness cannot send a Ctrl-C. INT was measured separately, above.
- **The mutants** (`spike/3310/mutants.py`; results `spike/3310/mutants-review.txt`), each against its own cases:
  - B18 (updated to the new `relock`): the OPTLOCK write removed, against h3 and p1.
  - B19: `rd`'s failure message back on stdout, against p1.
  - B20: the EXIT trap removed, against p2.
  - Each kill was read, not just counted: B19's p1 relocked through the trap but hit the arithmetic error; B20's p2 reached OPTSTART and never relocked.
- **Three harness defects I found on the way, all fixed:**
  - `mutants.sh` did not export `FIXP`. Since FIX_REPL was added, every mutant's self-test had an empty 4th argument, ran no check, and read SURVIVED. So no false kill was recorded, but the run was void.
  - `xargs` split a mutant's case list, so only its first case ran. That was true of R02 ("gate gate-ref") in the 39-mutant run, which was still killed by `gate`.
  - My first rerun passed `models` for MODELS_DIR, not `models/renode` as FEEDBACK says. Every twin read in the mutant trees failed, and B20's first "kill" was for that reason. Caught by reading its log.
- **Results** (07:39Z, the pinned image):
  - `bench/aet/selftest.sh`: **54 ok, 0 FAIL** (52 before, plus p1 and p2; `spike/3310/selftest.log`).
  - The mutants: **6 killed, 0 survived** (B18, B19, B20, R16, R17, and ORIG as the reproduction; `spike/3310/mutants-review.txt`).
  - The rebind's F1–F5, now with a script and a log: 5 killed (`spike/3310/rebind-mutants.sh`, `.log`).
  - The rebind unit tests: 11 passed. `bench_board_tier1`: 10 passed.
  - The new bor.sh's sha256 is `0ef1202615c6b40a14b95a339c19de97b0b3e7b1809fcb2768227b3cea8e20c9`.
- **The delivered kit** (`/home/forge/aet-bench-kit/`) still has the pre-review bor.sh (`61c2f6f1…`). Redelivering it is the architect's call, once they have read the new one (bus).

## Adversarial pass

**Mutants: 39, one per guard the kit adds. 37 killed, 2 survived.** Lists: `spike/3310/mutants.py` (each mutation, and the case meant to kill it) and `spike/3310/mutants.txt` (the results).
- Each mutant is a one-line change, checked by `diff`. It runs against the self-test cases named for it (`ONLY=…`), four at a time in the pinned image, under `~/bin/capped-run --mem 12G`.
- Reproduce: `python3 -I spike/3310/mutants.py bench/aet models/renode <dir>`, then `bash spike/3310/mutants.sh <dir> <elf dir> <held repl> <ref repl> <fix repl>` in the image.
- About 22 min wall time.

**Survivors:**
- **P01** (`read_word` without its `return 1` after "no word"): equivalent. The empty word then fails in `$((16#))`, so `read_word` still fails, with the same note. The explicit return stays.
- **P06** (`probe` without `</dev/null`): the self-test always runs the scripts with stdin `/dev/null`, so no case can tell. The no-tty property rests on reading the code and on F5's `PROBE_RS_NON_INTERACTIVE`. Backlog: a case that gives `run.sh` a live stdin and checks the stand-in's `/proc/self/fd/0`.

**The F19 fix and its ELFs** (diff-sized: one mutant per guard the ruling added):
- **The Kani harness:** the driver word `0x00000008` (main's) and `0x00000038`. Both fail on "IFCR cleared other than EOTC and TXTFC" (`prove-txtfc.log`), so both are killed.
- **`run.sh`'s `BOOT` entries for the two new ELFs, each removed** (R16, R17 in `mutants.py`, against case `all`; named B01 and B02 here before the #519 review, which found them clashing with bor.sh's B01 and B02). Each one's rows read "no boot word known", and the new check fails, so both are killed (`spike/3310/mutants-review.txt`).
- **`collect.sh`'s new sheet cut** is checked by output, not by a mutant. The 202 rows, then the 214, came out byte-identical by `cmp`. The 12 and 12 new rows are listed in each predictions file.

**What the pass found, beyond counting:**
- **F18**, the reference's missing boot gate: R14 survived the first round.
- **R05** survived the first round because the garbage-read cases garbled the boot word too. The no-word branch was never reached, and the check matched the gate's note. `TWIN_READ_AT` now garbles one address, and the check names the no-word note.
- **B08** would have survived g7 as first written, because a key-write failure fell through to "still locked". The check now says no read happens after the keys.
- **h1–h9** were added so that every bor.sh guard has a case that makes it fire.

**Attacks that are not mutants:**
- Every flag checked against the real `--help` capture, through a fake that refuses unlisted flags (F5).
- A second attached probe (F5).
- A probe-rs dry run (refused).
- `bor.sh` interrupted after `OPTSTART` (g10).
- Keys locked until reset (g9).
- The settle bound (F12).

## Reduction pass

Reduction pass (diff): −2 lines net · 2 duplicates removed · 2 dead paths removed · 0 protected kept · 6 kept-on-purpose below.
- It was run by a fresh read-only subagent over `bench/aet/` and the spike scripts. I spot-checked each finding against the code.
- **Removed:**
  - `bor.sh`'s usage string, written twice: now one `case $#:${1:-}` line. The g8 case covers it.
  - `run.sh`'s `PICKED` filter in the judge loop: dead once `rows` holds only the rows asked for (the F18 fix). Mutant R14 now targets the one filter left.
  - `collect.sh`'s `exp=-` inside `[ "$exp" = - ]`. The output is byte-identical (`collect.sh … | cmp - spike/3310/rows.tsv`).
- **The F19 diff, by me over the four questions:**
  - Removed: the closing IFCR word computed twice, in `board.rs`'s emit and in `board/ledger.rs`. Now there is one `SpiFacts::ifcr_clear()`, used by the driver, the harness and the ledger. The goldens and digests are unchanged, so the output is byte-identical.
  - Kept: `build-txtfc.sh` beside `build-elfs.sh`. They build from different checkouts (this branch, and `main`), and `build-elfs.sh` is the record of the 19:05Z build.
  - Kept: `collect.sh`'s one `sheet` function, used for both new sheets. It replaced a loop written for one.
- **Rejected:** the subagent proposed dropping `selftest.sh`'s initial `K=… S=…` as dead. It is not: under `ONLY`, a skipped `fresh all` leaves both unset, and `set -u` would abort at the first `writes`.
- **Kept on purpose (not labelled, so listed here):**
  - `bench/aet/rows.tsv` copies `spike/3310/rows.tsv`, because the kit ships standalone.
  - `bor.sh`'s two pair checks, before and after the keys. They have separate mutants, B07 and B10.
  - The self-test's address prefetch list, because the stand-in's cache key includes the addresses.
  - The README restating `run.sh`'s header: one is the operator's copy and one is the code's.

## Cost

- **Lines:** 3,178 added and 28 removed over 47 files (`git diff --shortstat origin/main...HEAD`, before this commit).
  - 880 are scripts: the kit, the twin stand-in, the self-test and the spike tooling.
  - 85 added and 28 removed are F19's, in `crates/` and the regenerated `boards/`.
  - The rest is the row tables, the dumps, the logs and the notes.
- **Wall time on Furnace:**
  - the full self-test, about 22 min, because each read with a new address starts Renode (about 3 s). It ran three times after the F19 ruling: st15, st16, and a mutant case;
  - the kit's mutant pass, about 22 min at four streams;
  - F19's Kani harness, three proofs, about 1 min (cached build);
  - the ELF builds, from main once and from this branch once.
- **Silicon:** about 30 s for all 202 rows (architect, 20:48Z).
- **Disk:** `/scratch/forge/aet-3310-work`, 15 GiB (targets, cargo home, the self-test runs), rebuildable and never committed.
- **CI:** F19 changes `crates/`, so the full gate is meaningful here.
  - The fix moves the committed bench package (F25), which costs a second CI pass: the `write` dispatch.
  - The self-test needs Renode and is run by hand, not by CI (backlog: a CI job, if the architect wants one).
- **Deferred:**
  - the specs' `acknowledge_unwitnessed` reasons and FAB-NOTES L148 (F23, ruled a follow-up);
  - the Tviburi TXTF fault row (F19, proposed);
  - Renode's `OPTLOCK` note (F6);
  - P06's live-stdin case;
  - the results docs PR for both sheets (the WO's own deferral), with the fix's and the control's silicon.
