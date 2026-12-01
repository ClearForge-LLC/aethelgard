# AET-WO-4421 (1): the source, what loads the model, and predictions

Written 2026-12-01 on `main` `7a510862`. **It was committed before any run.** `RESULTS.md` grades it.

## 1. The source: RM0433 Rev 9, read at source

The copy is `rm0433-rev9.pdf`, sha256 `672a9433…26b6a0`, through its text layer. The page is the printed footer number, `654/3329`.

**§15.3.16 "DMA transfer suspension", p. 654, verbatim:**

> At any time, a DMA transfer can be suspended to be restarted later on or to be definitively disabled before the end of the DMA transfer.
> There are two cases:
> • The stream disables the transfer with no later-on restart from the point where it was stopped. There is no particular action to do, except to clear the EN bit in the DMA_SxCR register to disable the stream. The stream may take time to be disabled (ongoing transfer is completed first). The transfer complete interrupt flag (TCIF in the DMA_LISR or DMA_HISR register) is set in order to indicate the end of transfer. The value of the EN bit in DMA_SxCR is now 0 to confirm the stream interruption. The DMA_SxNDTR register contains the number of remaining data items at the moment when the stream was stopped so that the software can determine how many data items have been transferred before the stream was interrupted.
> • The stream suspends the transfer before the number of remaining data items to be transferred in the DMA_SxNDTR register reaches 0. The aim is to restart the transfer later by re-enabling the stream. In order to restart from the point where the transfer was stopped, the software has to read the DMA_SxNDTR register after disabling the stream by writing the EN bit in DMA_SxCR register (and then checking that it is at 0) to know the number of data items already collected. Then:
> – The peripheral and/or memory addresses have to be updated in order to adjust the address pointers
> – The SxNDTR register has to be updated with the remaining number of data items to be transferred (the value read when the stream was disabled)
> – The stream may then be re-enabled to restart the transfer from the point it was stopped
>
> Note: A transfer complete interrupt flag (TCIF in DMA_LISR or DMA_HISR) is set to indicate the end of transfer due to the stream interruption.

**On the same page, just above §15.3.16:**

> If the stream is configured in non-circular mode, after the end of the transfer (that is when the number of data to be transferred reaches zero), the DMA is stopped (EN bit in DMA_SxCR register is cleared by Hardware) and no DMA request is served unless the software reprograms the stream and re-enables it (by setting the EN bit in the DMA_SxCR register).

**Read with it:**
- **p. 666, `DMA_SxM0AR`:** "Base address of memory area 0 from/to which the data is read/written." It can be written only with `EN` = 0 (outside double-buffer mode).
- **p. 665–666, `DMA_SxPAR`:** "Base address of the peripheral data register". The same write rule applies.
- **p. 646, §15.3.9:** "If the increment mode is enabled, the address of the next transfer is the address of the previous one incremented by 1 (for bytes), 2 (for half-words) or 4 (for words)".
- **p. 665, `DMA_SxNDTR`:** "Once the transfer is completed, this bitfield can either stay at zero (when the stream is in normal mode), or be reloaded automatically with the previously programmed value in the following cases: – when the stream is configured in circular mode – when the stream is enabled again by setting EN bit to 1".

**What p. 654 prescribes.** It makes no distinction between paced and unpaced streams, or between the request that drives a stream and none.

| | prescribed | how p. 654 says it |
|---|---|---|
| **The flag** | `TCIF` set when software clears `EN` before `NDT` reaches 0 | **Verbatim**, in both cases and in the Note |
| **The counter** | `NDTR` keeps the items left at the stop | **Verbatim** ("contains the number of remaining data items") |
| **The restart address** | The next enable moves its first item at the programmed `M0AR` and `PAR`, not where the last transfer left off | **Inferred.** p. 654 says software must update the addresses "in order to adjust the address pointers" to resume where the transfer stopped. That's needed only if the pointers restart from the registers, which p. 666 calls the "Base address". No sentence states it outright |

## 2. `AethelgardSTM32DMA` today, against those pages

The model is `models/renode/AethelgardSTM32DMA.cs`, sha256 `a530046c…27efe`, pinned at `crates/aethelgard-twin/src/model.rs:83`.

| # | silicon | paced stream (a timer's request) | unpaced ("stock") stream |
|---|---|---|---|
| D1 | `TCIF` on a software clear with `NDT` > 0 (p. 654) | **Set** (L281–289) | **Not set.** L279–291 return without touching it |
| D2 | The restart at the programmed addresses (p. 654, inferred; p. 666) | **`dataOffset` = 0 at `EN`** (L303) | **`dataOffset` kept** across the clear. The next item lands at `M0AR` + offset (L403–404, L419) |
| D3 | `EN` cleared by hardware at `NDT` 0, non-circular (p. 654) | **Cleared** (L339) | **Stays set** (L440–445; the header's "EN stays set") |
| D4 | `NDT` reloaded at `EN` after a completed transfer (p. 665) | Not modelled | Not modelled |

- The work order and Tviburi's scratch patch address **D1 and D2 only.**
- **D3 and D4 are not in the work order.** They go to the ruling (§6), and I won't build them unless ruled.

## 3. What loads the model at all

- **The rule** (`crates/aethelgard-twin/src/retype.rs:81-93`): the model is declared only on a **foreign** platform (`mcu.foreign_clock` declared) whose motor outputs include a DShot protocol. A generated platform never has it (`platform.rs:788-797`).
- **On `main`, the only specification with both** is `examples/sentinel-03.json` (`dshot600`). A survey of every committed `.json` with `foreign_clock`:
  - `sentinel-02-own`, `four-port` and the S01 topologies have no motor outputs;
  - `serial-dshot-9600.json` has DShot but no `foreign_clock`, so it has no foreign platform. CI builds it for `pinout` only, and it's never simulated.
- **So the runs that can move** are Sentinel-03's foreign runs: `ci/foreign-judge.sh` `s03-arm`, `s03-dshot` and `s03-reboot` (L453–477), each 12 s.
- **None of their verdict bytes is committed.** Each is held by a check expression: DShot transfers on (TIM1, 15), every frame well-formed, and armed where the input arms.
- **Runs that can't move, by construction:**
  - `bench-package-s03` and `bench-package-s03-bound`: `verify` runs the generated firmware on the generated platform;
  - S01-bench's package and its `MANIFEST.json`;
  - every Sentinel-02, four-port and generated run.
  - M3 below confirms this by grepping each emitted platform for `AethelgardSTM32DMA`.
- **The 67 committed foreign verdicts under `spike/`** (`git grep -l '"judge": "foreign"'`) are records of past CLIs and ELFs. No test or CI job re-derives them. They are partitioned in `RESULTS.md` by whether their platform carried the model, and none is re-run.

## 4. What binds the model's bytes

- **The pin.** `model.rs:83`, with `model.rs`'s own test that every pin matches its file (L965–972).
- **The foreign platform's header** names it: `// - Model of our own (AET-WO-4220): \`models/renode/AethelgardSTM32DMA.cs\` sha256 \`…\`` (`platform.rs:801`). The committed copies under `spike/4417/out/*/platform-booted.repl` are records.
- **The verdict.** `AET-WO-4412` FEEDBACK L83: "The DMA model's pin (a530046c) is one of the verdict's tool identities". When 4412 changed the model, S03's then-committed package `MANIFEST.json` moved in `verdict_sha256` alone.
  - So **any change to the model moves every verdict that loads it, by its pin, whatever the receive path does.**
  - That is derived from the model's bytes, as a `TRACE_VERSION` bump's moves derive from the version. It is not a receive-path cause, and I ask about it in §6.

## 5. Measurements, in this order

| # | what | how |
|---|---|---|
| M1 | **The planted re-arm**, on `main`'s model | Real Renode, with no firmware, driven from the monitor (`models_tier2.rs`'s pattern), with Renode's stdin held on a pipe. A minimal platform: memory, a `dma1` of this model, a peripheral data register. Tviburi's trace in four rows: arm a peripheral-to-memory stream at `M0AR` A with `NDT` 64; one request moves one byte to A; software clears `EN` at `NDT` 63; re-arm at `M0AR` B, `NDT` 64; one request. Read where the byte landed, and `TCIF` |
| M2 | **Run-to-run noise** | `main`'s CLI runs `s03-arm`, `s03-dshot` and `s03-reboot` twice each, with CI's inputs and CI's Sentinel-03 ELF (ardupilot-image run 46605491593 on `ef6febf8`, `d48c0090…`). The fields that differ between two identical runs are the noise. The rest is the stable projection the hash list compares |
| M3 | **What loads the model** | Every specification's emitted platforms, grepped for `AethelgardSTM32DMA`. Each `main` verdict of a loading run, grepped for `a530046c` |
| M4 | **The two events, counted** | A logging copy of the model, in a scratch tree only, with its pin changed there. It appends to a file, never Renode's log, so no judge or log budget sees it. Per stream and DMAMUX request, it counts: software clears of `EN` with `NDT` > 0 on an unpaced stream (D1); `EN` rising with `dataOffset` ≠ 0 (D2). It runs on the same three runs. **Control:** each verdict equals M2's projection, apart from the pin |
| M5 | **The failing pair, reproduced** | 4417's (a): the Tviburi USART guard with our DMA, by the committed `spike/4417/sh/replay.sh` on the R5 capture (`SKIP="timer dma"`, `HSE=16000000`), as Tviburi's M1. It counts usart1's output, the DShot transfers, and M4's two events per stream |

## 6. Predictions

| # | prediction | confidence |
|---|---|---|
| P1 | M1 on `main`: after the re-arm, the byte lands at `M0AR` B + 1 (the kept offset), not B, and `TCIF` reads 0 after the clear at `NDT` 63 | 95 % |
| P2 | M3: only the three S03 foreign runs' platforms carry the model. Each of their verdicts names `a530046c`. No `verify` platform carries it | 90 % |
| P3 | M4 on the three stock S03 runs: **zero** D1 events on the USART RX streams (dma1 0, 1, 2, 3; requests 41, 43, 45, 71). Renode's stock USART raises no IDLE (Tviburi 1300d §1), so ArduPilot's `rx_irq_cb` never stops a stream early | 80 % |
| P4 | M4 on the same runs: zero D1 events on SPI1/SPI2 RX (dma2 5, dma2 4) and on ADC1 (dma1 4). Every SPI exchange ends at `NDT` 0, and ChibiOS's `dmaStreamDisable` follows the end. The TX streams are moved whole at `EN`, so their `NDT` is 0 before any clear | 65 % |
| P5 | So **on `main` the fix moves no stock verdict through the receive path**. The three S03 verdicts move by the model's pin alone (§4), and every other field matches M2's projection. The work order's "some committed foreign verdicts were judged against a broken receive path" would then be untrue for stock runs: the broken path is reached only with a USART that raises IDLE | 70 % |
| P6 | M5 reproduces Tviburi's M1: 523 B on usart1, no DShot, with D1 and D2 events on dma1 stream 0 (request 41) only | 85 % |
| P7 | The acceptance's "(a′)" is 4417's R5 bisect row, with the USARTs left stock. It already carries 8,238 B on `main` (spike/4417/RESULTS.md L67), so it can't show the fix. The run the fix changes is (a), on the guarded path, which the fence excludes and production can't reach until 4417 stage e | 85 % |

## 7. For the stop (questions the measurements will sharpen)

- **The acceptance run:** (a) instead of (a′), and how it is to be made. It's a hand run on the guarded path, like 4417 d2b's, or a committed test in 4417 stage e.
- **D3 and D4:** build them with D1 and D2, or leave them.
- **The pin:** the three S03 verdicts move by it alone. Is that a listed, derived move, or stop condition 3?
- **The test's tier:** a model's behaviour needs real Renode, so M1's test is `with-tools` (tier 2 in this repo, where tier 1 runs against a stub `renode`). It goes into `models_tier2.rs`, with no new target and no new weight row.
