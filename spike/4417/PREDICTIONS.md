# AET-WO-4417 predictions (part 1)

Committed before any Renode run of the Tviburi release, guarded or stock, smoke runs included. Graded in `RESULTS.md`.

**Already read when these were written, said plainly:**
- the release tarball (downloaded from the v0.1.0 GitHub Release, sha256 `f364ecc7…76c1`, checked) and its `MANIFEST` (sha256 `0b9fff7e…6003`, the pinned release hash);
- Tviburi `9fbd1c0`: `TVI-WO-1205.consumer.md`, `.verdict.md`, `docs/releases/v0.1.0.md`, `tests/1301/replay-1301.sh`, `tests/1301/witnessed.sh`, the head of `tools/tviburi-check`, the five restate `.repl` files for timer, DMA, DMAMUX, RCC and PWR, and the refusal codes in `model/*.cs`;
- this repository's `crates/aethelgard-twin/src/retype.rs`, `ci/foreign-judge.sh`, and the four specifications below.

So the seam predictions (P5) rest on text I've read, not on a run. That reading isn't a measurement, and P5 says what would falsify each one.

## Inputs, named

- **The release:** Tviburi v0.1.0. The tarball is `f364ecc7…`, the release hash `sha256:0b9fff7e499374d5687b98da1546cdd5c563608cc9c1a6f590aaf0e689676003`, and the ledger `sha256:6275b2c6…8f5b`.
- **The restate files:** `model/stm32h7-*-restate.repl` at Tviburi `53478fa` (the release commit), each held to its `MANIFEST` `source` line. The tarball doesn't ship them (P1.2).
- **The runs** (the ones `4500`'s gates take, as the work order names them):
  - **R1:** `verify` on `examples/sentinel-02-bench.json` (HSI, `hse_hz` 0), the generated firmware;
  - **R2:** `verify` on `examples/sentinel-02-bench-hse8.json` (an 8 MHz external HSE), the generated firmware;
  - **R3:** the `4400e` run, `simulate --foreign 5000ms`, with unmodified ArduPilot on `crates/aethelgard-cli/tests/fixtures/sentinel-02-own.json`'s foreign platform, unarmed (CI's `positive`);
  - **R4:** the same platform with `4400i`'s `arm5.json` (CI's `input-arm`; ArduPilot refuses the arm there, "System not initialised");
  - **R5:** **armed with DShot set.** Sentinel-02 has no specification yet (`4500` writes it), and `sentinel-02-own` declares no motor outputs. So the armed DShot run is Sentinel-03's `s03-dshot` (`examples/sentinel-03.json`, `dshot12.json`, 12 s, `MOT_PWM_TYPE` 6, TIM1 with DMA request 15), the one committed board that runs DShot. **This stands in for Sentinel-02's DShot, and says so wherever it's used.**
- **ELFs:** CI's `ardupilot-image` run 46270076486 on `main` `294e1071`: `generated-sentinel-02` (`5eace4ca…`) and `generated-sentinel-03` (`ffec68c5…`).
- **The CLI:** `main` `e31be4f9`, unpatched, built in the pinned tools image `1e0ab105…`.
- **The method:** `replay-1301.sh`'s. The Renode invocation `aethelgard` makes is captured from `/proc/<pid>/cmdline` with the CLI's scratch. It's then replayed twice: stock, and with the guarded platform plus `include @Tviburi.cs` and the compiler cache off. Both run in the image, `--network none`, under `capped-run`. Modes are `enforcing`, not the replay's default `recorded`, because a pass needs enforcing witnesses (A3).

## P1. The release and its binding

| # | prediction |
|---|---|
| P1.1 | `spike/2100/consumer-verify.sh` (Tviburi `53478fa`) passes on the downloaded tarball against the pinned hash and the image's Renode root, and fails with one byte of the tarball changed |
| P1.2 | The tarball holds four files (`MANIFEST`, `Tviburi.cs`, `LEDGER.jsonl`, the template) and **no restate `.repl`**. A consumer has to write the class map's restatement itself, or take Tviburi's committed `.repl` files and hold each one to its `MANIFEST` `source` hash. The `source` lines name all ten, so the hash still binds them (RUL-10 (c) holds) |
| P1.3 | The image's `/opt/renode` `Renode.dll` and `Infrastructure.dll` match the `MANIFEST`'s two `build` lines (`5734eb0c…`, `ddb19d7b…`) |

## P2. Generated firmware, R1 and R2 (`verify`'s boots)

| # | prediction |
|---|---|
| P2.1 | The generated platform loads under the full class map (all 34 instances restated), once `B3` (RCC properties on `tviburiRcc`), `B7` (`-> dmamux1@N` repointed) and `B8` (Aethelgard's `pwr:` script dropped) are applied |
| P2.2 | **R1 (HSI):** each restated instance gives its witness and end. The refusals are **at least one** of: `TVI-PWR-*` (our PWR judge models `PWR_CR3`'s single write, and the guard may refuse a bit our firmware writes), `TVI-RCC-*` on a clock the generated firmware sets that silicon would refuse, or `TVI-GPIO-*`. I give 60 % to R1 having at least one refusal. A refusal here is a stop by §7 when it's our firmware's fault |
| P2.3 | **R2 (HSE 8 MHz):** with `hseFrequency: 8000000` moved onto `tviburiRcc`, no `TVI-RCC-HSE`. Left on the cancelled `rcc:`, it refuses `TVI-RCC-HSE` at the HSE start (the `hse16-trap`) |
| P2.4 | The flash guard needs `optionBytes` from Aethelgard's `flashController:` block (C6), or the load fails with E29 if the untyped block stays |
| P2.5 | The ADC guards need `revision`. Nothing in the specification holds one: the twin hard-codes revision V (`serial.rs` `PWR_CR3_POR`, measured on the Nucleo, `AET-WO-3302`). For the bench boards (a Nucleo), V is a held, measured fact. For Sentinel-02 it's held nowhere: a §7 condition for `4500`, not for this slice's bench runs |
| P2.6 | Peak RSS for each guarded generated boot is under 400 MiB, well inside 1.5 GiB. Wall time is within 1.5× the stock replay's |

## P3. Foreign, R3 and R4 (`sentinel-02-own`, unarmed and arm-refused)

| # | prediction |
|---|---|
| P3.1 | It loads under the full class map with no `retype.rs` block (no motor outputs, so `retyped()` is empty) |
| P3.2 | Every restated instance witnesses and ends. Tviburi's own fixture is this board (its `argv.bin` is `sentinel-02-own --foreign 5000ms` at `1c32c8ea`), and it passes there, so **R3 has no refusal** with the replay's stand-ins (`ACCEPT_EXTERNAL`, `ACCEPT_USART_DMA`, revision V). Without `usart1 ReceiveDmaRequest` on the guard, USART1's DMA refuses (B7) |
| P3.3 | R4's arm frames give no new refusal. ArduPilot refuses the arm itself, so no motor path runs |
| P3.4 | Peak RSS 0.7–1.1 GiB for R3 and R4 (Tviburi's budget medians are about 0.72 GiB on this board), under 1.5 GiB. Wall within 1.3× stock |

## P4. Armed DShot, R5 (Sentinel-03 standing in)

| # | prediction |
|---|---|
| P4.1 | **With the full class map plus `retype.rs`:** the load **fails**. Both restate `timer1`, `dma1` and `dma2` (`timer1: @none`, then two peripherals declared `as "timer1"`), and both restate `dmamux1`'s routes. Renode refuses a second peripheral under a name already in use |
| P4.2 | **With Tviburi's TIM1/TIM8 and DMA1/DMA2 restated and `retype.rs`'s block dropped:** the run loads. The first DShot frame refuses: `TVI-TIM-FIELD` on `TIMx_DIER.UDE` = 1 (the allow-list holds UDE at 0) or on `TIMx_DCR`, then `TVI-TIM-DMAR` at the first burst. **DShot can't run under Tviburi's TIM1 guard**, as the roadmap row says |
| P4.3 | **Option (a), the subset:** Tviburi's restatement without `timer1`, `timer8`, `dma1` and `dma2` (the instances `retype.rs` owns), with `retype.rs`'s block kept and its `dmamux1` lines repointed onto `tviburiDmamux1`. It loads. Two parts of `retype.rs`'s block are left on cancelled names until they're repointed: `UpdateDmaRequest -> dmamux1@15` and the DMA models' `dmamux: dmamux1`. Bound to the cancelled stock DMAMUX, they give no load error and **no DShot frame** (B7's trap). Repointed, DShot frames pass as on stock |
| P4.4 | Under (a), `witnessed.sh` against the whole `MANIFEST` **fails**, naming `dma1 dma2 timer1 timer8`. `tviburi-check`, given the restated instances by name, passes them. So the release's own check admits a subset only when the consumer names it. The verdict then has to name those four as unguarded (the gap list) |
| P4.5 | Under (a), the armed run with no ADC level declared logs `TVI-ADC-LEVEL` records in the hundreds of thousands and Renode aborts or the run's console overflows (C3). Sentinel-03 reads `VBAT_SENSE` on ADC1 INP10. With a declared level, it doesn't |
| P4.6 | Peak RSS under (a) 0.8–1.3 GiB for 12 s armed, under 1.5 GiB. Wall within 1.5× stock |

## P5. Where Tviburi enters (read, not run; graded against the code)

| # | prediction |
|---|---|
| P5.1 | No code in `crates/`, `container/`, `ci/` or `models/` names Tviburi today. Every entry point is new |
| P5.2 | The generated and foreign platforms are written in `aethelgard-twin`'s `platform.rs`, with the foreign additions there or in `cli/src/renode/foreign.rs`. The RCC's `hseFrequency` is written on `rcc:` (`platform.rs` ~L1111), which is the `hse16-trap` form (B3) |
| P5.3 | The Renode invocation is built in `cli/src/renode.rs`, which writes `renode.config` into the scratch. That config is synchronous, with virtual stamps (D1 holds already), and sets nothing on the compiler cache. So the cache is Renode's default (on) and has to be turned off (A2) |
| P5.4 | The clean-load judgement in `renode.rs` fails on any `[ERROR]` line (D4). So a guarded run's first refusal reads as a failed load, not as a refusal, until the records reader is added |

## P6. Cost

| # | prediction |
|---|---|
| P6.1 | Image size: plus 1.9 MB (the tarball) plus the restate files, under 3 MB, against about 4.96 GB |
| P6.2 | CI: the guarded runs are R1–R5 again. Measured on CI the stock runs are about 1–3 min each for the generated boots and up to 2.5 min for the 12 s armed run. So plus 6–12 min of runner time, spread over the shards |
| P6.3 | Lines: the platform emitter's class map about 250, the records reader about 200, the gate and verdict about 150, the image pin and check about 60, tests about 400. Over 600 in total, so more than one stage |
