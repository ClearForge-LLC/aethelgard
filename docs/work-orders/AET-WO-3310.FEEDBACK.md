# AET-WO-3310 FEEDBACK

One stage: the kit, `bor.sh`, the self-test, and this record. Builder `aet3310`, 2026-12-24. Branch base: `main` `08317d6b`.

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

## What was built

| Path | What |
|---|---|
| `spike/3310/rows.tsv`, `collect.sh`, `build-elfs.sh`, `ref-bench-rows-*.md`, `SHA256SUMS`, `README.md` | (1) the 202 rows, cut from the sheets by line before any script; the ELFs built from main in the pinned image |
| `bench/aet/run.sh`, `probe.sh`, `rows.tsv`, `SHA256SUMS`, `README.md` | (2) the kit: flash (`download --verify` when the help offers it), reset, settle, read, and one verdict line per row |
| `bench/aet/bor.sh`, `spike/3310/BOR-PREDICTIONS.md`, `BOR-DRY-RUN.md`, `m-lock.*`, `m-relock2.*`, `twin-bor-*.log` | (3) `BOR_LEV` by FAB-NOTES' procedure, guarded; its predictions (committed before the script) and its twin dry run |
| `bench/aet/selftest.sh`, `bench/aet/twin/probe-rs`, `spike/3310/selftest.log`, `twin-all-unattended.md`, `TWIN-DISAGREES.md` | (4) every script path against the twin on Furnace, no silicon |
| `spike/3310/mutants.py`, `mutants.sh`, `mutants.txt` | the adversarial pass |

**Delivered:** `/home/forge/aet-bench-kit/` at 20:16Z, `KIT-COMMIT` `2f7d3f98`, without `bor.sh` (F16). It holds run.sh, probe.sh, rows.tsv, SHA256SUMS, README.md and `elf/`, checked with `sha256sum -c`. The bus note was posted at 20:17Z.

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

In the kit: 3304 B1/B2, 49 rows (45 judged, 4 record), and all 153 reference rows (119 in-120 yes and REF-152 BOR, also in-120; 33 new). REF-152 is judged only after `bor.sh`.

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

**F16. `bor.sh` is not in the delivered kit yet.** The rows kit shipped at 20:16Z. `bor.sh` follows after its mutant pass and the architect's word on F6. The kickoff allows BOR_LEV to follow. Process; **decision: the architect's.**

**F17. Cost.** See the end of this file.

**F18. A defect in the delivered kit (`2f7d3f98`): the 153 reference rows were judged with no boot gate.** `bench/aet/run.sh`; defect, fixed; reported on the bus at 20:51Z, crossing the architect's 20:50Z results.
- The gate was a row: only 3304's ELF has one (B2-01), and for the reference ELF the gate defaulted to agree. My own README even said so ("not gated").
- That is a guess toward agree: if the reference firmware never booted, a register at its reset value would agree with a reset-valued prediction.
- Mutant R14 surviving exposed it.
- **Now:** each ELF's boot word comes from `run.sh`'s `BOOT`. Both firmwares link `.aethelgard_boot` first in RAM at `0x20000000` (generated `link.x`) and write `BOOT_MAGIC` `0x2100B007` (`aethelgard-svd-hal` `board/firmware.rs:62`). An ELF with no entry is never judged.
- The self-test now has cases for the reference's own gate (gate-ref) and a missing entry (noboot).
- **The 20:48Z silicon verdicts for the reference:** they were ungated, but many rows predict values only the firmware writes, and those agree: `SCB.CPACR` CP10/CP11 `0x00f00000`, `USART1.CR1.FIFOEN`, `RCC.CR.D2CKRDY` and the GPIO modes. So the firmware ran. A rerun with the fixed kit makes that explicit.

**F19. U5's four disagreements on silicon are a firmware (generator) defect that the twin cannot show.** `crates/aethelgard-svd-hal` (outside this WO's fence); defect; **decision: the architect's, for a WO.**
- **What the word is:** `0x22020005` is `STATUS_RXP`, the generated driver's bounded RXP timeout (`spi_frame`, 20,000 reads of `SR`), not a NACK.
- **The cause:** after each transfer the driver writes `SPI1.IFCR` `0x8` (`EOTC`) and never `TXTFC` (bit 4).
  - RM0433 Rev 9 (held text L85288–85289): "Any write to the TxFIFO is ignored … when TXTF is set or when the SPI is disabled". TXTF is "cleared by software write 1 to TXTFC bit at SPI_IFCR" (L87384).
  - So U5 identity, the first transfer, succeeds, and every later transfer moves no frame.
- **Silicon agrees:** `SPI1.SR` raw (3304-B2-28, 20:48Z) is `0x00070012`, with TXTF and TXP set and CTSIZE 7, the data transfer's full count, untouched.
- **The twin:** Renode 1.17.0's `STM32H7_SPI` has `TXTF` and `TXTFC` only as tagged flags (`STM32H7_SPI.cs` L232, L258), so S1 and S2 can only show OK.
- **It is pinned on main:** a generated Kani proof fails if `IFCR` is "cleared more than EOTC" (`crates/aethelgard-svd-hal/src/board.rs:8661`).
- The kit and the predictions stand. The four disagreements are true bench findings for the results docs PR.
- **Recommendation:** a WO for `IFCR <- EOTC | TXTFC` and its proof; and a twin backlog row for the TXTF gate (or a ledger class saying the twin cannot judge it).

**F20. The first silicon run** (architect, t9o777, 20:48Z, kit `2f7d3f98`, about 30 s for 202 rows): 193 agree, 4 disagree (F19), 4 record, 1 unclear (REF-152, waiting for `bor.sh`).
- Results: `~/bench-kit-results/aet-results-20261224T204839Z.md` on Furnace.
- The sheets take them in the later docs PR.

**F21. Process: I edited `selftest.sh` while a full self-test ran from it,** which voided that run (st13). Bash reads a script as it runs. I stopped my own task and reran after every edit was in. The rule was already in my notes. Process; none.

## Adversarial pass

**Mutants: 39, one per guard the kit adds. 37 killed, 2 survived.** Lists: `spike/3310/mutants.py` (each mutation, and the case meant to kill it) and `spike/3310/mutants.txt` (the results).
- Each mutant is a one-line change, checked by `diff`. It runs against the self-test cases named for it (`ONLY=…`), four at a time in the pinned image, under `~/bin/capped-run --mem 12G`.
- Reproduce: `python3 -I spike/3310/mutants.py bench/aet models/renode <dir>`, then `bash spike/3310/mutants.sh <dir> <elf dir> <held repl> <ref repl>` in the image.
- About 22 min wall time.

**Survivors:**
- **P01** (`read_word` without its `return 1` after "no word"): equivalent. The empty word then fails in `$((16#))`, so `read_word` still fails, with the same note. The explicit return stays.
- **P06** (`probe` without `</dev/null`): the self-test always runs the scripts with stdin `/dev/null`, so no case can tell. The no-tty property rests on reading the code and on F5's `PROBE_RS_NON_INTERACTIVE`. Backlog: a case that gives `run.sh` a live stdin and checks the stand-in's `/proc/self/fd/0`.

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

Reduction pass (diff): −2 lines net · 1 duplicate removed · 2 dead paths removed · 0 protected kept · 4 kept-on-purpose below.
- It was run by a fresh read-only subagent over `bench/aet/` and the spike scripts. I spot-checked each finding against the code.
- **Removed:**
  - `bor.sh`'s usage string, written twice: now one `case $#:${1:-}` line. The g8 case covers it.
  - `run.sh`'s `PICKED` filter in the judge loop: dead once `rows` holds only the rows asked for (the F18 fix). Mutant R14 now targets the one filter left.
  - `collect.sh`'s `exp=-` inside `[ "$exp" = - ]`. The output is byte-identical (`collect.sh … | cmp - spike/3310/rows.tsv`).
- **Rejected:** the subagent proposed dropping `selftest.sh`'s initial `K=… S=…` as dead. It is not: under `ONLY`, a skipped `fresh all` leaves both unset, and `set -u` would abort at the first `writes`.
- **Kept on purpose (not labelled, so listed here):**
  - `bench/aet/rows.tsv` copies `spike/3310/rows.tsv`, because the kit ships standalone.
  - `bor.sh`'s two pair checks, before and after the keys. They have separate mutants, B07 and B10.
  - The self-test's address prefetch list, because the stand-in's cache key includes the addresses.
  - The README restating `run.sh`'s header: one is the operator's copy and one is the code's.

## Cost

- **Lines:** 2,525 added over 29 files, none removed outside them (`git diff --shortstat origin/main...HEAD`, before this file). 809 are scripts: the kit, the twin stand-in, the self-test and the spike tooling. The rest is the row table, the dumps, the logs and the notes.
- **Wall time on Furnace:**
  - the full self-test, about 22 min (run beside the mutants), because each read with a new address starts Renode (about 3 s);
  - the mutant pass, about 22 min at four streams;
  - the ELF build from main, once.
- **Silicon:** about 30 s for all 202 rows (architect, 20:48Z).
- **Disk:** `/scratch/forge/aet-3310-work`, 3.3 GiB (the target, cargo home and the self-test runs), rebuildable and never committed.
- **CI:** no crate changed. `bench/` is classed as code by `ci/route.sh`, so this PR runs the full gate for nothing it can test. The self-test needs Renode and is run by hand, not by CI (backlog: a CI job, if the architect wants one).
- **Deferred:**
  - the `TXTFC` fix (F19, outside the fence);
  - the twin's TXTF gate (F19);
  - Renode's `OPTLOCK` note (F6);
  - P06's live-stdin case;
  - the results docs PR for both sheets (the WO's own deferral).
