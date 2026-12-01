# AET-WO-4421 FEEDBACK: the DMA model's stream suspension

Builder: the 4417 builder, 2026-12-01.
- **Branch:** `wo/aet-4421-dma-suspend` from `main` `7a510862`, with `main` `4ff7fdea` (#454) merged in. One PR, #456: stage (1) was the stop, and stage (2) is on top of it.
- **The record:** `spike/4421/PREDICTIONS.md` (before any run) and `RESULTS.md` (stage (1)). Stage (2)'s runs are in `spike/4421/out/m6.txt`, `out/m7.txt`, `out/m8.txt` and `out/mutants.txt`. The kit is `spike/4421/sh/`.

## Stop condition 3, measured: host timing, which main shows too (ruling 18:31Z, its second outcome)

- **The stop** (`ae8335c4`, `spike/4421/out/m7.txt`): `s03-arm` projected as main's `2eed7756…` in 12 of 12 runs on main's CLI, but as `fdb02fd2…` in 5 of 14 on the fix's. The outlier is always the same projection and still passes (8,020 DShot transfers, the same arming). Replays of a normal and an outlier capture gave D1 0 and D2 0, and the outlier didn't reproduce from its own capture. Ruled at 18:31Z: condition 3 until a live measurement shows otherwise.
- **The live measurement** (`spike/4421/out/m8.txt`, kit `sh/m8.sh`, `sh/m8t.sh`, `sh/m8summ.py`), on `s03-arm` with CI's inputs, under the lock:
  - **Batch 1:** a scratch CLI embedding the logging copy (pin `ac8433a9`), interleaved with main's CLI (`2cdb7669`, main's model `a530046c` in each run's tool dir), 9 runs each, the first of each pair alternating.
    - **(i) Main's CLI produces the outlier: 2 of 9**, the same projection `fdb02fd2…` (`out/s03-arm-main-outlier-{2,6}.verdict.json`). The trace CLI: 2 of 9.
    - **My 0-of-12 baseline was wrong as a discriminator.** Unpooled: main 0 of 12 (M2 and M7), then 2 of 9 here. The fix 5 of 14 (M7), the tried reduction 1 of 3, the trace copy 2 of 9 and 2 of 7 (batch 2).
    - **(ii) Load at each run's start:** the four outliers began at 1-min loadavg 2.22, 3.17, 1.45 and 1.21. The normal runs began at 1.21 to 7.69, with MemAvailable about 42 GiB throughout. That shows no load pattern I can argue from.
    - **Its traces were lost (my miss).** The CLI removes its scratch, and the tool dir the logging copy writes to, at exit. The capture copied the scratch only as Renode started.
  - **Batch 2:** the trace CLI alone, each run's trace hard-linked out of the tool dir while it lived. 7 runs, 2 outliers.
    - **D1 0 and D2 0 in both outliers, and in every run,** on every stream. The count is of values written, so it over-counts (a rewrite of `EN` counts) and never under-counts.
    - **Where they diverge.** The five normal traces are byte-identical (130,797 `EN` writes), and so are the two outliers (130,813).
      - Normal against outlier, the first 70,869 writes are equal in time and every field.
      - The 70,870th is dma2 stream 4, request 39 (`spi2_rx_dma`): an `EN` rise at 8.582 s, 1,470 ns later in the outlier, with the same state (`NDT` 3, offset 0, `M0AR` `0x38002660`, `TCIF` 0).
      - The 16 extra writes are four more SPI exchanges. The verdict's first moved field, the SPI1 `u4` line at 8.599 s, comes after.
- **So the model takes the same branches in both modes, and only the firmware's write time moves.** That timing comes from outside the model's branches: the live CLI's side (the analog bridge, the reaper, the input feed) or the host. Which one isn't found, and it isn't this work order's cause.
- **By the 18:31Z ruling:** both 0, and main also produces the outlier, so this is host timing. It goes to the backlog (§6), and the fix merges.

## 0. What the measurement corrected

- **The premise was untrue for stock runs.** The work order said "Every unguarded foreign run on a DShot board uses this model today, so some committed foreign verdicts were judged against a broken receive path".
  - The model is loaded by Sentinel-03's three foreign runs alone.
  - In each of them, both changed branches are reached zero times on all 13 streams: D1, software clearing `EN` with `NDT` > 0 on an unpaced stream, and D2, `EN` rising with the offset kept.
  - A stock USART raises no IDLE, so ArduPilot never stops a receive stream early. Every usart1 RX clear is at `NDT` 0 (`RESULTS.md` M4).
  - The broken branch is reached only under Tviburi's USART guard, on 4417's (a): 934 D1, all on usart1 RX.
  - So the fix unblocks the guarded twin (4417 stage e) and moves no stock verdict through the receive path.
  - The architect corrects the roadmap's row (ruling 15:26Z).
- **P2 was half wrong.** A `main` Sentinel-03 verdict doesn't name the pin `a530046c`. The pin moves `/input/sha256` instead, by way of the platform header that names it.
- **The ruling expected "D1 still 934" on the hand run.** It is 8,320. With the link alive, ArduPilot ends a received frame at each IDLE, so there are about nine times as many early stops (§2).

## 1. What each ruled item came to (ruling 2026-12-01T15:26Z)

- **Q0, the restart address: built on the inferred reading, and marked as inferred where it's built.**
  - The model's header says the address isn't quoted. p. 654's resume procedure ("the peripheral and/or memory addresses have to be updated in order to adjust the address pointers") works only if `EN` restarts from the registers, which p. 666 calls the "Base address".
  - Both reset sites point to the header.
  - The bench row is §4, here and not in `fab/sentinel-01-bench/BENCH.md`. Every row there runs an ELF the sheet names, and none of the Sentinel-01 images runs a DMA stream. A register-poked row would be the sheet's first with no ELF.
- **Q1, the acceptance run: (a) by hand, on the R5 tree** (§2).
  - It was **not** run on Tviburi v0.2.0's tarball. v0.2.0 is still untagged: it exists only as release.yml run 46642942945's artifact.
  - The kit is a format-2 reader. It verifies the tarball by `consumer-verify.sh` at Tviburi 53478fa and takes the restatements from 53478fa's tree, because v0.1.0 ships none.
  - Format 3 (`RUL-09` (d)) ships them as tarball members bound by `file` lines. Reading that format means rewriting the kit's release path, so this run uses the same tree as M5: v0.1.0's tarball (`0b9fff7e…`) and 53478fa's restatements.
- **Q2, the moved field:** `/input/sha256` in the three S03 foreign verdicts (§3).
- **Q3, the pin:** `crates/aethelgard-twin/src/model.rs:83`, `a530046c…` → `99de0e55…`.
- **Q4: D3 and D4 not built.** Both are in the backlog (§6).
- **Q5, the tests:**
  - The planted test is flipped: `a_stream_stopped_early_sets_tcif_and_rearms_at_its_programmed_address`.
  - A second test covers the guards the fix adds: `a_configure_write_a_rewrite_of_en_and_a_clear_at_the_end_are_not_a_suspension`.
  - The paced-stream check is the hash list, §3: `/boot/dshot/*` (per-position frames, transfers, `first_ns`/`last_ns`, malformed) is in each projection.
  - Both tests have weight rows by REFIT RULE 5. They are Furnace estimates, 2.1 s alone × 2.8, rounded up to 6 s, to be replaced at the next refit. The shard plan and its guard pass in `ci/prepush.sh`.

## 2. The acceptance: (a) by hand on the built model

- **The run:** 4417's R5 capture, guarded, `SKIP="timer dma"`, HSE 16 MHz, enforcing (`sh/m6.sh`). It used the logging copy of the built model (`sh/mk-trace-built.py`), whose trace calls run before the fix acts.

| | (a) on `main`'s model (M5) | (a) on the built model |
|---|---|---|
| usart1 out | 523 B | **8,238 B** |
| DShot transfers | 0 | **7,360** |
| usart1 RX (dma1 s0, req 41): D1 / D2 | 934 / 934 | 8,320 / 8,320 |
| First item after a rise, at `M0AR` | — | **40,654 of 40,654** |
| Every other stream: D1 / D2 | 0 / 0 | 0 / 0 |
| Witnesses / ends / refusals | 30 / 30 / `MCO1` | 30 / 30 / `MCO1` |

- **These are TVI-WO-1300d's `both` figures exactly:** 8,238 B and 7,360 transfers.
- **D1 and D2 still count the same events.** Each software stop now sets `TCIF`, and each re-arm then starts at `M0AR`.

## 3. Every moved verdict, and the hash list

- **Moved, by its cause:** `/input/sha256` in `s03-arm`, `s03-dshot` and `s03-reboot` (`ci/foreign-judge.sh`): `96656715…` → `47889e60…`.
  - That field is the emitted foreign platform's sha256, and the platform's header names the model's pin.
  - These verdicts aren't committed: CI holds them by expression. `fab/sentinel-03/package` was withdrawn at `ef8c46f5`.
- **Otherwise equal to main.** `s03-dshot` (`fb742fd3…`) and `s03-reboot` (`61af0bd3…`) project as `main`'s in both M2 passes. So does `s03-arm` in 9 of 14 runs (`2eed7756…`).
  - **`s03-arm`'s other 5 are its timing outlier, `fdb02fd2…`, which main's CLI produces too** (2 of 9, interleaved; see condition 3 above). It is not a move by this work order.
- **What the projection leaves out:**
  - M2's measured noise.
  - `/input/sha256`, printed beside the hash.
  - `/input/path`, the directory the kit generated into (`gen` for M2, `gen6` here). Without `--no-path`, that path is the only other field that differs (`out/m6.txt`).
- **Nothing else loads the model** (M3): the other ten emitted platforms have none.
  - `verify` runs the generated platform.
  - The 67 committed spike foreign verdicts are records no test re-derives.
- **Committed files that move:**
  - the model;
  - its pin;
  - `models_tier2.rs`;
  - two rows of `ci/test-weights.tsv`;
  - `spike/4421/`.

## 4. The bench row for Q0 (for silicon, when a Nucleo H753ZI is on the bench)

- **Tests:** RM0433 Rev 9 §15.3.16, p. 654, as `AethelgardSTM32DMA` builds it.
  - **The flag:** a software clear of `EN` at `NDT` > 0 sets `TCIF` (quoted).
  - **The counter:** `NDTR` keeps the items left (quoted).
  - **The restart address:** the next `EN` starts at the programmed `M0AR`, not where the stream stopped (inferred).
- **Board and instrument:** a NUCLEO-H753ZI, SWD (`probe-rs` `read`/`write`), and any ELF that leaves `DMA1` and `USART3` (the ST-LINK VCP) unused.
  - Halt the core. The DMA runs with the core halted.
- **Procedure:**
  1. Enable `DMA1`, `GPIOD` and `USART3` in RCC. Put PD9 (USART3 RX) at AF7. Set USART3 to 115,200 8N1 with `RE` and `DMAR`.
  2. Set `DMAMUX1` channel 0 to USART3 RX (request 45).
  3. Arm stream 0: P2M, `MINC`, bytes, `PAR` = `USART3_RDR`, `M0AR` = A (`0x38000000`), `NDTR` = 64, `EN`.
  4. Send one byte, `0xA5`, from the host's VCP terminal.
  5. Clear `EN`, poll until it reads 0, then read `NDTR` and `DMA1_LISR`.
  6. Write `LIFCR.CTCIF0`. Set `M0AR` = B (`0x38000040`) and `NDTR` = 64, set `EN`, and send `0x5A`.
  7. Read the bytes at A, B and B + 1.
- **Pass:**
  - `NDTR` = 63;
  - `LISR.TCIF0` = 1;
  - A = `0xA5`, B = `0x5A`, and B + 1 is unchanged.
- **On a disagreement:**
  - **`0x5A` at B + 1:** the inference is wrong, and the stream resumes at its internal pointer. The fix's offset reset must then go: `if(!old) dataOffset = 0`, and the paced branch's reset with it.
  - **`TCIF0` = 0:** contradicts the quoted text. Stop for the architect.

## 5. The adversarial pass

A fresh reviewer read the diff with the code only. It found no defect in the stock change, and it spot-checked the pin, both `old` conditions, the M2P/M2M paths and both tests' traces. Its findings, as acted on:

- **A1. A stream the model refuses** (paced, then `AETHELGARD-DMA-UNBOUNDED` or `-UNMODELLED`, which sets `pacedActive` false while `EN` stays set) **now sets `TCIF` when software clears it early.** Before, nothing was set.
  - Kept. It is p. 654's behaviour on any stream, which is what the work order asks for. The judge already fails such a run by the refusal's name, and the two refusal tests in `boot_tier1` read a stub log, so they don't move.
- **A2. A stock stream refused for direction `Reserved`** gets `TCIF` on an early clear too. Kept, for the same reason.
- **A3. Neither test reads the IRQ line.** `TCIE` is set in every control word, and the clear calls `UpdateInterrupts()` as the paced path's `End` does.
  - The IRQ is shown end to end instead: (a)'s 8,238 B need ArduPilot's `rxbuff_full_irq` to run after each IDLE stop.
  - A monitor read of the line is in the backlog (§6).
- **A4 and A5 (nits).**
  - `dma_alone` leaks its temp directory on a panic, as the file's other benches do.
  - "Unlike [stock]" is vacuous for M2P/M2M, whose `NDT` is 0 after `EN`.
  - Left.
- **Mine:** M1's planted test runs only under `--features with-tools`. My first run without it ran 0 tests and passed: a run that passes while running nothing.

## 6. Backlog

- **D3, `EN` cleared by hardware at `NDT` 0 on an unpaced stream** (p. 654). It would move stock behaviour.
  - ArduPilot's `UARTDriver::_rx_timer_tick` (Copter-4.7.2 `fb773567`, `libraries/AP_HAL_ChibiOS/UARTDriver.cpp:1114-1167`, read at source) treats a receive stream it finds with `EN` clear as one whose interrupt was missed. It moves `64 − NDTR` bytes to the read buffer, then disables and re-arms the stream.
  - Today the model keeps `EN` set at `NDT` 0, so that branch is reached only after software has cleared `EN`.
  - With D3 it is reachable at every buffer-full end. The order of the timer tick and `rxbuff_full_irq` (`:606`) then decides which path delivers the 64 bytes.
  - The TX timeout path (`:925-940`) reads `NDTR` after its own disable, so it doesn't depend on D3.
  - **Measure:** M4's trace on a D3 variant, on the three S03 stock runs. Count the tick-path re-arms (a rise with no `TCIF` handled since the fall) and usart1's bytes in and out, against stock.
- **D4, `NDT` reloaded at `EN` after a completed transfer** (p. 665). ArduPilot writes `NDTR` before each enable, so a measurement would look for a stream enabled without one.
- **The IRQ line in a monitor test (A3).**
- **`s03-arm` has two modes on main** (condition 3 above): `2eed7756…`, and `fdb02fd2…` in 2 of 9 live runs. Both pass CI's expression. The first difference is a 1,470 ns later `EN` rise on SPI2 RX at 8.582 s, with identical model state.
  - **Measure:** which side of the live CLI moves that write. Record the bridge's and the input feed's host-side timing per run, and look for the mode in replays with each one pinned.
  - Until then, a hash of `s03-arm`'s full projection isn't a stable comparator. One run on each side isn't a byte-identity check.
- **The kit as a format-3 reader** (Q1). This goes with `AET-WO-4420`'s `twin: tviburi@` work, where `check-tviburi.sh` becomes one too.

## 7. Gates and the reduction pass

- **Mutants:** five, one per guard this work order adds, each killed by the assertion meant for it (`spike/4421/out/mutants.txt`).
  - The flag not set; the offset kept; the `old` condition dropped (a configure write sets `TCIF`); `ndt != 0` dropped (a clear at the end sets a second `TCIF`); `!old` dropped (a rewrite of `EN` loses the offset).
  - No mutant survives.
- **`bash ci/prepush.sh`** is green on `405b21bb` (the model, its pin, the tests and the weight rows as they stand at the head), including the shard plan and its guard and the touched tools-only targets. Every later commit touches only `spike/4421/` and this file, except the tried reduction and its revert (R1 below), which leave the model and its pin byte-identical to `405b21bb`'s.
- **Route checks:** `ci/route.sh check ci/docs-tests.tsv` and `ci/test-route.sh` pass before each push.
- **Reduction pass (diff): nothing to remove · 0 duplicates removed · 0 dead paths removed · 0 protected kept · 2 findings below.**
  - **R1, tried and reverted.** `TCIF` on an early clear is set in two branches, stock and paced, each with the p. 654 comment. They merge into one `old && ndt != 0` branch, since a paced stream runs only while `EN` is set (built at `1b17cfeb`, pin `3317a7aa`). Both tests and the five mutants passed on it.
    - But the merge rewrites the paced early-clear path, and nothing drives that path: `dma_alone` has no DMAMUX or paced request, and no S03 run or (a) clears a paced stream by software (req 15: 0 falls). A mutant there, such as dropping `End("disabled")`, would survive every suite run here. By the skill's guardrail 2 that makes it a finding, not an edit, so `99de0e55` is back. Its first `s03-arm` run is also the outlier in §3.
    - It's worth doing with a planted paced early-disable case, a monitor test with a DMAMUX and a timer request.
  - **R2.** The paced branch's own `dataOffset = 0` at `EN` repeats the new reset whenever `old` is false. It differs only when `EN` is written 1 again on a running unpaced stream whose request has become paced. Left.
