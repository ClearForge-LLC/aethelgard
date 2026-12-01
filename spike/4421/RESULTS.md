# AET-WO-4421 (1): results, the table, and the stop

Measured on Furnace, 2026-12-01, against `PREDICTIONS.md` (committed at `6ecf88e3`, before any run).

**Setup:**
- Every run was in `main`'s pinned tools image under `~/bin/capped-run`, with `--network none`, one container at a time, `nice -n 10`. Heavy runs were under the full-suite lock.
- **The kit** is in `sh/`: `img.sh` uses a per-tag target, never a shared one. `capture.sh` and `replay.sh` are 4417's, with the changes named in each header.
- **Inputs, by hash** (`out/inputs.sha256`):
  - the CLI: `main`'s tree, `2cdb7669…`;
  - CI's Sentinel-03 ELF: ardupilot-image run 46605491593 on `ef6febf8`, `d48c0090…`. Run 46648856521 on `7a510862` built the same bytes;
  - Sentinel-03's emitted foreign platform: `96656715…`;
  - the 4417 R5 capture, for M5.

## 1. The table

| # | measured | result | prediction |
|---|---|---|---|
| M1 | The planted re-arm, on `main`'s model: `NDTR` at the clear, `TCIF0`, then the byte at the first `M0AR`, at the new `M0AR`, and at the new `M0AR` + 1 | `0x3F`, **`TCIF0` 0**, `0xA5`, **`0x00`**, **`0x5A`**: the re-armed byte at `M0AR` + 1. Under TVI-WO-1300d's `both` patch: `0x3F`, `0x20`, `0xA5`, `0x5A`, `0x00` (`out/m1.txt`) | P1 **right** |
| M3 | Which emitted platforms declare the DMA model: every spec under `examples/`, plus `sentinel-02-own`, `four-port` and `serial-dshot-9600` | **`sentinel-03.foreign.repl` alone**: the model 3 times, its pin once in the header. The other 10 platforms have 0, and `invalid-zero-domain` emits none, by design (`out/m23.txt`) | P2 **right** in this half |
| M3 | Whether a `main` Sentinel-03 verdict names the pin `a530046c` | **No.** But `/input/sha256` is the platform's sha256, and the platform's header names the pin, so a model change moves that one field | P2 **wrong** in this half: the move is in `/input/sha256`, by way of the header |
| M2 | `s03-arm`, `s03-dshot` and `s03-reboot`, twice each, with CI's inputs | All six `pass`. DShot (TIM1, 15) frames are the same in both passes: 32,080, 27,144 and 7,640. Arming is the same (`base_mode` 209, `s03-reboot` none) | — |
| M2 | Noise between the two passes | `/boot/log_kept_bytes` and `/memory/*` in all three; `/boot/instructions` and 118 `/boot/summarised/*/count` and `last_ns` in `s03-dshot`. With those left out, each pair's projection is equal (`out/projections.txt`) | — |
| M4 | The two events the fix changes, in a stock replay of each run with the logging copy (`sh/trace.diff`): **D1**, software clearing `EN` with `NDT` > 0 on an unpaced stream; **D2**, `EN` rising with the offset kept | **0 and 0 on every stream of all three runs**: 13 streams: USART RX 41/43/45/71, SPI 37–40, ADC 9, USART TX 42/46/72, and DShot 15. usart1 RX cleared 124, 130 and 119 times, each at `NDT` 0 (`out/m45.txt`) | P3 **right**, P4 **right** |
| M4 | Control: s03-arm replayed with `main`'s model unchanged | usart1 out 8,248 B, 8,020 DShot transfers, equal to the logging copy's | — |
| M5 | 4417's (a): the Tviburi USART guard with our DMA, R5, `SKIP="timer dma"`, HSE 16 MHz, enforcing | **usart1 out 523 B, no DShot.** **D1 934, D2 934, all on dma1 stream 0, request 41** (usart1 RX). Every other stream 0. 30 witnesses and 30 ends; one refusal, `MCO1` at `0x081088B8` | P6 **right**: Tviburi's M1, exactly |
| — | The acceptance's (a′) (4417 R5 bisect, USARTs stock) | Not re-run. 4417's `RESULTS.md` L67 records 8,238 B on usart1 and 7,355 DShot transfers with this model. M4 shows why: a stock USART never makes ArduPilot stop a stream early | P7 stands |

- **The 67 committed foreign verdicts under `spike/`** are records of past CLIs. One of them, `spike/4412/out/armread12`, ran on this model. The others predate `AET-WO-4412`, or ran with no DShot output. None is re-derived by any test or CI job, and none moves.
- **`verify` verdicts don't name the model on `main`.**
  - `OWN_PERIPHERALS` is read only where the twin writes the foreign platform's header (`platform.rs:788-797`, when `retyped` isn't empty).
  - `verify.rs` has no foreign path, and S01-bench's `--against-fab` verdict (4417 kit, `d2cm`) names neither the model nor `a530046c`.
  - 4412's FEEDBACK L83 records S03's package `verdict_sha256` moving with a model change, "the pin as a tool identity". That predates `AET-WO-1802`, which took the engine's commit out of every committed byte. No code path on `main` puts the pin in a `verify` verdict.
  - I didn't re-run S03's `verify` here: it takes 34 minutes, and no committed package holds it, since `fab/sentinel-03/package` was withdrawn at `ef8c46f5`. Stage (2)'s CI runs it.
- **Units counted:**
  - usart1 out is its `TDR` writes in the access log. That counter gives 523 and 8,238 on TVI-WO-1300d's own consoles.
  - DShot transfers are the model's request-15 lines.

## 2. What this says about the fix

- **On `main`, the fix moves no stock verdict through the receive path.** No stock run reaches either changed branch.
- **It moves one verdict field, `/input/sha256`, in the three Sentinel-03 foreign runs.** That is derived from the model's bytes through the platform's header, not from the receive path.
- No committed byte holds those verdicts: CI holds them by expression in `ci/foreign-judge.sh`. So the committed files that move are:
  - the model;
  - its pin (`crates/aethelgard-twin/src/model.rs:83`);
  - the planted test.
- **The work order's premise doesn't hold for stock runs.** It says "Every unguarded foreign run on a DShot board uses this model today, so some committed foreign verdicts were judged against a broken receive path".
  - The model is used, but in the three stock runs measured the broken branch is never reached. The only run measured to reach it is (a), whose USART guard raises IDLE (TVI-WO-1300d §1).
  - So it's the guarded twin, `4417` stage e, that the fix unblocks.
  - It's still the right fix: silicon behaves as p. 654 says on every stream.

## 3. Questions for the ruling

- **Q0, the restart address (stop condition 2).** p. 654 states the flag and the counter. It doesn't say in so many words that the next `EN` starts at `M0AR`, as the scratch patch assumes. It says software must update "the peripheral and/or memory addresses … in order to adjust the address pointers" to resume where the stream stopped (quoted in PREDICTIONS §1). That's needed only if the pointers restart from the registers, which p. 666 calls the "Base address". **Lean:** that reading is sound enough to build. It is the only one under which p. 654's resume procedure works.
- **Q1, the acceptance run.** (a′) already carries about 8,238 B on `main`, so it can't show the fix. The run the fix changes is (a), on the guarded path, which the fence excludes and production can't reach. **Lean:** in 4421 (2), M5 re-run with the built model as a hand run (523 B expected to become about 8,238 B, with DShot), recorded in FEEDBACK, as 4417 d2b's was. The committed end-to-end test belongs to 4417 stage e.
- **Q2, the moved field.** `/input/sha256` in the three S03 verdicts moves by the pin, through the platform header, and the projections hold. **Lean:** a listed derived move, like a `TRACE_VERSION` bump's, not stop condition 3.
- **Q3, the pin.** `crates/aethelgard-twin/src/model.rs:83` has to move with the model, and it's outside the named fence. **Lean:** it's derived, so admit it.
- **Q4, D3 and D4** (PREDICTIONS §2).
  - **D3:** hardware clears `EN` at `NDT` 0 on an unpaced stream. ArduPilot's `_rx_timer_tick` acts on a stream it finds disabled (per TVI-WO-1300d §1; I haven't read it at source here), so D3 would likely change what stock runs do. Today every usart1 RX clear happens at `NDT` 0, by software.
  - **D4:** `NDT` reloaded at `EN`.
  - **Lean: neither in 4421.** Each moves stock behaviour beyond p. 654's suspension, so each goes to FEEDBACK's backlog. Say if D3 should be measured.
- **Q5, the test.** It's monitor-driven with no ELF, `with-tools` (tier 2 here; tier 1 runs a stub), in `models_tier2.rs`, and takes 2.2 s. There's no new target, and `models_tier2`'s weight grows by about 2 s; I'm leaving that row to you and 1920. In (2) the asserts flip to p. 654's values, with two mutants: the flag not set, and the offset kept.
- **Size of (2):** about 10 lines of the model, 1 pin line, the test's asserts, and a paced-stream check (paced behaviour unchanged). With FEEDBACK, about 120 lines.
