# AET-WO-4417 part (1): results

Measured on Furnace, 2026-11-29, against `spike/4417/PREDICTIONS.md` (commit `335f50dc`, before any run). Every Renode run here was in the pinned tools image (`1e0ab105…`), `--network none`, under `capped-run`, one container at a time, `nice -n 10`. The scripts are in `sh/`. Host load was 6–22 from other builders, so a wall time here is only comparable to the other half of its pair, run back to back.

**The method:**
- `sh/capture.sh` runs the unpatched CLI and copies each ELF-loading Renode's argv and the CLI's scratch as Renode starts (Tviburi `spike/1150`'s method).
- `sh/replay.sh` replays one captured Renode run twice, stock and guarded, outside the CLI's sandbox, reaper and judge.
  - The guarded half applies the release the way `tests/1301/replay-1301.sh` does, with the differences its header lists:
    - enforcing modes;
    - the downloaded overlay, after `consumer-verify.sh`;
    - each restate file held to its `MANIFEST` line;
    - spi1/spi2 only;
    - the subset switch.
  - The replay holds Renode's stdin on a pipe carrying `quit\n`, as `run.rs` `HELD_STDIN` does. My first replays used `/dev/null` and are void (P2 below).
- **A replay judges the records, not the run.** `tviburi-check` (Tviburi `53478fa`) names each instance this run restated; `witnessed.sh` runs against the whole `MANIFEST` and against that list. The CLI's own judge never ran on a guarded console, because none can be made today (§2, D4–D6).

## 1. The release and its binding

| # | result | prediction |
|---|---|---|
| P1.1 | `consumer-verify.sh` (Tviburi `53478fa`) passes on the downloaded tarball against `sha256:0b9fff7e…6003` and `/opt/renode`. With one byte of the tarball flipped, it fails: `the MANIFEST is sha256:615ffa00…, not the pinned sha256:0b9fff7e…` | **right** |
| P1.2 | The tarball holds `MANIFEST`, `Tviburi.cs`, `TviburiRelease.cs.template` and `LEDGER.jsonl`, and **no restate `.repl`**. All ten of Tviburi `53478fa`'s `model/stm32h7-*-restate.repl` match their `MANIFEST` `source` lines byte for byte. So the hash binds them even though the tarball doesn't carry them | **right** |
| P1.3 | `/opt/renode/Renode.dll` is `5734eb0c…` and `Infrastructure.dll` is `ddb19d7b…`, the `MANIFEST`'s two `build` lines | **right** |

## 2. Where Tviburi enters (read at `e31be4f9`)

The map was first drawn by a read-only worker. Each line below I checked at the line it names: `renode.rs:73–98`, `verify.rs:1275–1299` and `:3035`, `serial.rs:347–391`, `renode.rs:2840–2930` and `:2965–2985`, `platform.rs:1107–1117`, `foreign.rs:1088–1106`.

| Seam | Where today | What Tviburi needs there |
|---|---|---|
| **The tools image** | `container/Dockerfile:164–175`: stock Renode by `curl` plus `sha256sum -c`, then our rebuilt `Renode.dll`/`Infrastructure.dll`. `container/check-pins.sh` admits a `curl` only with its sha256 on the next line. `container/smoke.sh:41–50` holds Renode's build string | **A1:** the tarball by `curl` plus sha256 (`f364ecc7…`). The binding check runs at build: a port of `consumer-verify.sh` into `container/`, since a Tviburi script would be a second new input. The ten restate files are fetched the same way, or emitted (§5). `check-pins.sh` already refuses an unhashed download |
| **Renode's config** | `renode.rs:73–98` `config()`, written per call into the scratch (`main.rs:2417`). It **already sets `compiler-cache-enabled = False` and `use-synchronous-logging = true`** | **A2's cache half and D1 hold today**, for every run. A test pins both keys |
| **The platform emitter** | One emitter for both kinds, `aethelgard-twin` `platform.rs:648` `emit` → `emit_opened` (`:712`). A foreign platform is the same text plus `foreign_clock` (`generate.rs:272–275`). Untyped updates come from: `emit_clock` (`:1051`, every `timerN:`/`usartN:` `frequency`, and `ReceiveDmaRequest -> dmamux1@N` at `:1089`); `emit_hse` (`:1107`, `rcc: hseFrequency`, **generated platforms only**); `brown_out().presentation()` (`boot.rs:351`, the `flashController:` block); `pwr_override` (`:920`, generated only); `emit_observers` (`:1124`, `gpioPortX:` routes); SPI at `:839–855` (`DMARecieve -> dmamux1@N`); sensors `@ i2cN` at `:864`; `retype::emit` (`:878`) | **B1–B8, C1–C6:** a pass after `emit` that applies the class map to the text, in a new `aethelgard-twin` module. `retype.rs` is the precedent: it already cancels and restates by name, and a tier-1 test holds its no-untyped-update rule |
| **The Renode invocation** | `main.rs:2461` `simulate_with`. Models are written into the scratch and re-hashed, then `include @…` before `mach create` (`main.rs:3105` `own_models`; `renode.rs:111` `commands`; `foreign.rs:1365`). The memory cap is `renode.rs:234` `BOOT_BOUNDS.rss_kib` = 1,572,864 KiB | **A2:** `Tviburi.cs` goes the same way as `own_models`: from the image's pinned copy, re-hashed against the `MANIFEST`'s `overlay` line and template, written into the scratch, `include`d first. **A4 holds today:** the cap is already 1.5 GiB |
| **The records reader** | None exists. `renode.rs:2456` `log_stamped` parses the 21-byte console stamp. `foreign.rs:2059` `log_source` parses `<source>: ` | **D2:** a reader of `{"tviburi":…}` records in `RUL-11`'s grammar, built on `log_stamped`/`log_source` |
| **`[ERROR]` judgement** | Generated: `renode.rs:2976`, the first `[ERROR]` in the run log is the finding `renode_error_log`. Foreign: `foreign.rs:1892` `error_lines` (the SPI slave-mode lines exempt) and `:2341`. Load: `renode.rs:159` `judge` → `platform_load_error` | **D4:** a refusal logs at `[ERROR]`, so today it reads as `renode_error_log` with no code. The reader takes record lines out before these, and maps each refusal to its own finding |
| **Access readers** | `renode.rs:3918` `access_boots` returns `None` for the whole boot when one `[INFO] <logged source>: ` line isn't an access (`serial.rs:347` `access`, `:510` `logged_by`). It's used for serial, flash (`:2855`) and the clock/PWR accesses (`:2860`) | **D5:** a guard's `[INFO] usart1: {"tviburi":"witness"…}` line is `logged_by` `usart1`, so every generated boot that logs a guarded source fails closed, today |
| **The log budget** | `renode.rs:309` `LOG_FILTER` (8 MiB, `keep` = abort, load error, `[ERROR]`, locked, model error) and `foreign.rs:1090`. Past the budget, a line is kept only if it matches a `keep` | **D6:** a witness is at 0 ns, but an **end** is the console's last line. The stock R5 console is 139 MB (§4), so its ends would be dropped unless the record shape is a `keep` |
| **The listing check** | `renode.rs:2915`: each solved `(name, model)` must appear in Renode's `peripherals` listing, or the `untrusted` stop fires. `foreign.rs:2299` is the same | **B6:** `spi1` is `SPI.STM32H7_SPI` in the plan and `Tviburi.GuardedSTM32H7_SPI` on the guarded twin. The class map has to give the plan each guard's kind |
| **`verify`'s gate** | `verify.rs:1275` `GATES`, the `simulate` gate (`:3035`, `--firmware --for`), `campaign`. A gate's failure is its subcommand's findings (`{kind, severity, message}`, `:484`) | **D3, A3:** named findings (`tviburi_refusal` with the code, `tviburi_witness_missing`, `tviburi_end_missing`, `tviburi_release_mismatch`, `tviburi_recorded`), raised by `simulate` and `campaign` and carried by `verify` |
| **Verdict and trace header** | `verdict.rs:9` `Verdict` (`ToolReport` `:943`); trace `Header` `aethelgard-chaos` `event.rs:378` (`artifacts`, `tools`, `tool_sha256`); campaign `campaign.rs:1496`; foreign archive `foreign.rs:3935`. No model hash appears in either today, only in the platform's header comment | **A1:** the release hash and the ledger hash in the verdict's twin field and as two `tool_sha256` rows of the header |
| **`doctor`** | `doctor.rs:373` reports Renode's version and build | The pin: the release hash found in the image, its `consumer-verify` result |

**P5 graded:**
- **P5.1 right.** The only mentions of Tviburi in `crates/` are comments: `retype.rs:18`, `renode.rs:218`, `pincheck/src/lib.rs:42`, two tests, and four fixtures' text. There are none in `container/`, `ci/`, `models/` or `.github/`.
- **P5.2 right:** `hseFrequency` is written on the untyped `rcc:` (`platform.rs:1113`), and only for generated platforms.
- **P5.3 wrong.** The compiler cache is already off (`renode.rs:77`). A2 needs only the overlay's hash and a test pinning the key.
- **P5.4 right.**

## 3. The guarded runs by hand

The replays are each one Renode invocation `aethelgard` made (`sh/capture.sh`), replayed stock and guarded (`sh/replay.sh`). `check` is `tviburi-check`'s exit: 0 pass, 1 fail, 3 refused. `witnessed` is `witnessed.sh` against the whole `MANIFEST`. Peaks are the sum of every Renode process's `VmRSS` in the container, sampled every 0.1 s. They read higher than the CLI's own `memory.peak_rss_kib`, which was 552,872 KiB on R3 against the replay's 514,864.

| Run | Variant | Loads | Witness / end | Refusals (rule × count) | check | witnessed | Peak KiB | Wall s (stock, same batch) |
|---|---|---|---|---|---|---|---|---|
| R1 `sentinel-02-bench`, `verify`'s `simulate` boot (100 ms) | full map | yes | 33 / 33, enforcing | **none** | 1 | fails: `spi2` | 616,808 (stock 514,644) | 5.27 (5.23) |
| R2 `sentinel-02-bench-hse8`, the same | full map, `hseFrequency` 8 MHz moved onto `tviburiRcc`, `optionBytes 0x0406AAF0` moved onto `tviburiFlash` | yes | 33 / 33 | **none** | 1 | fails: `spi2` | 629,284 (511,140) | 5.10 (4.14) |
| R3 `sentinel-02-own` foreign, 5 s, unarmed | full map | yes | **34 / 34** | **none** | **0 PASS** | passes | 608,356 (514,864) | 25.53 (24.85) |
| R4 the same, `arm5.json` (ArduPilot refuses the arm) | full map | yes | 34 / 34 | none | **0 PASS** | passes | 588,412 (514,716) | 18.51 (13.20) |
| R5 Sentinel-03 foreign, 12 s, `dshot12.json`, armed DShot600 | full map + `retype.rs` kept | **no**, E39: `tviburiTimer1` conflicts with `AethelgardSTM32Timer` at `0x40010000` | 16 / 16 before the error | — | 1 | — | — | 4.59 |
| R5 | `retype.rs` dropped, no `hseFrequency` | yes | 34 / 34 | `TVI-RCC-FIELD` (`MCO1`) 1, `TVI-RCC-HSE` 1; then timer1 and the USARTs read as clock-locked, and ArduPilot never reaches DShot | 3 | passes | 701,348 | 204.69 (72.13) |
| R5 | `retype.rs` dropped, `hseFrequency` 16 MHz | yes | 34 / 34 | `TVI-DMA-REQUEST` 10,678 (req 71 usart6_rx) + 6,056 (req 15 TIM1_UP) + 901 (req 72 usart6_tx); `TVI-TIM-FIELD` `DCR.DBL` 6,056 and `DIER.UDE` 1; `TVI-DMA-FIELD` `DMDIS` 6,056; `TVI-ADC-LEVEL` ch 10 1; `TVI-RCC-FIELD` `MCO1` 1, `USART6EN` 1 | 3 | passes | 725,660 | **496.48** (72.13) |
| R5 | option (a): Tviburi without `timer1 timer8 dma1 dma2`, `retype.rs` kept, `hseFrequency` 16 MHz | yes | 30 / 30 | `TVI-ADC-LEVEL` ch 10 1, `TVI-RCC-FIELD` `MCO1` 1, `TVI-RCC-FIELD` `USART6EN` 1 | 3 | fails: `dma1 dma2 timer1 timer8`; passes against the 30 it restated | 701,440 | 50.59 (72.13) |
| R5 stock | — | yes | — | — | — | — | 711,528 | 72.13; the CLI's run 68.66, peak 778,564 |

**Void and redone:** my first replays held Renode's stdin at `/dev/null`. The stock R5 then peaked at 3,812,724 KiB, against the CLI's 778,564. That is `4400j` D1's console queue, which the CLI's `HELD_STDIN` exists to avoid. Every row above is from the redone replays with a held pipe carrying `quit\n`.
| **The scar:** `sentinel-02-bench`'s generated firmware with SPI1 `CFG2` = `0x8040_0000` (`SSM` cleared, `board.rs:613`), `simulate --for 100000000ns` (`sh/modf.sh`) | stock | yes | — | — | — | — | 512,280 | 4.12; **the CLI's `simulate`: `pass`, no finding** |
| the same | full map | yes | 33 / 33 | **`TVI-SPI-MODF` 5** (first at PC `0x08000C92`, the `CR1` write `0x1001` that sets `SPE`), then its consequences: `TVI-SPI-ORDER` 5 (`CSTART` set while disabled) and 5 (`TXDR` written while disabled) | **3 REFUSED** | fails: `spi2` | 621,660 | 5.35 |
| R5 diagnostic, option (a) with `timer1`/`dmamux1` access logs | (a) | yes | 30 / 30 | as (a) | 3 | — | 717,664 | 52.13 |
| R5 diagnostic, option (a) with `pacedRequests "15,41"` | (a) | yes | 30 / 30 | as (a) | 3 | — | 736,108 | 50.56: **still no DShot transfer** |

**Under option (a), DShot never starts.** The access log shows ArduPilot set TIM1 up as plain PWM (`CR1` 0x85, `ARR` 0x4E1F, `CCR1–4` 0x6868, `DIER` 0) and never wrote request 15 into a DMAMUX channel. In the stock run, `MOT_PWM_TYPE` 6 arrives over MAVLink (`dshot12.json`, `sysbus.usart1 WriteChar` ×8,320) and DShot's first TIM1 transfer is at 6.35 s (6,788 transfers). Under Tviburi's own timer and DMA (`retype.rs` dropped), `DIER.UDE` is written at 5.87 s. So the input reaches ArduPilot when Tviburi's DMA serves the guarded USART1, and not when `retype.rs`'s DMA does. The input is on DMAMUX channel 0, request 41.
- **My first guess was wrong:** pacing request 41 in our DMA model changes nothing.
- **The cause is not found in part (1).** Two seams meet here: the guarded USART's receive DMA request and our DMA model. Option (a) is not demonstrated until it is found (§5).
