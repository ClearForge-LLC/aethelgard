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

The replays are each one Renode invocation `aethelgard` made (`sh/capture.sh`), replayed stock and guarded (`sh/replay.sh`).
- `check` is `tviburi-check`'s exit: 0 pass, 1 fail, 3 refused. It names the instances this platform restates: every `restate` line the run applied, plus each `retype` instance the platform declares (`spi2` isn't declared on a board with one SPI, so it stays stock there).
- `witnessed` is `witnessed.sh` against the whole `MANIFEST`.
- Peaks are each process's `VmHWM`, except where a row says "sampled" (0.1 s `VmRSS` samples, which read low). The CLI's own `memory.peak_rss_kib` reads a little higher than the replay's stock figure: 552,872 KiB on R3 against 539,700, and 778,564 on R5 against 748,860. So **A4 is judged against the CLI's figure plus the replay's guarded-over-stock difference**. That difference is +46 to +103 MiB on the generated and unarmed-foreign runs, and −11 to +30 MiB on R5's guarded variants. The worst CLI-equivalent figure is R5's, about 0.77 GiB against 1.5 GiB.

| Run | Variant | Loads | Witness / end | Refusals (rule × count) | check | witnessed | VmHWM KiB (stock) | Wall s (stock, same batch) |
|---|---|---|---|---|---|---|---|---|
| R1 `sentinel-02-bench`, `verify`'s `simulate` boot (100 ms) | full map | yes | 33 / 33, enforcing | **none** | **0 PASS** | fails: `spi2`, not declared | 616,620 (514,644) | 4.73 (5.23) |
| R2 `sentinel-02-bench-hse8`, the same | full map; `hseFrequency` 8 MHz moved onto `tviburiRcc`; `optionBytes 0x0406AAF0` moved onto `tviburiFlash` | yes | 33 / 33 | **none** | **0 PASS** | fails: `spi2` | 616,220 (511,140) | 4.84 (4.14) |
| R3 `sentinel-02-own` foreign, 5 s, unarmed | full map | yes | **34 / 34** | **none** | **0 PASS** | passes | 590,076 (539,700) | 10.98 (9.40) |
| R4 the same, `arm5.json` (ArduPilot refuses the arm) | full map | yes | 34 / 34 | none | **0 PASS** | passes | 589,208 (542,384) | 13.81 (11.30) |
| R5 Sentinel-03 foreign, 12 s, `dshot12.json`, armed DShot600 | full map + `retype.rs` kept | **no**, E39: `tviburiTimer1` conflicts with `AethelgardSTM32Timer` at `0x40010000` | 16 / 16 before the error | — | 1 | — | 738,212 | 3.82 |
| R5 | `retype.rs` dropped, no `hseFrequency` | yes | 34 / 34 | `TVI-RCC-FIELD` (`MCO1`) 1, `TVI-RCC-HSE` 1; then timer1 and the USARTs read as clock-locked, and ArduPilot never reaches DShot | 3 | passes | 701,348 sampled | 204.69 (72.13) |
| R5 | `retype.rs` dropped, `hseFrequency` 16 MHz: **Tviburi's TIM1 guard takes DShot** | yes | 34 / 34 | `TVI-TIM-FIELD` `DIER.UDE` 1 (5.87 s, PC `0x08105CFC`) and `DCR.DBL` 6,056; `TVI-DMA-REQUEST` req 15 TIM1_UP 6,056, req 71 usart6_rx 10,678, req 72 usart6_tx 901; `TVI-DMA-FIELD` `DMDIS` 6,056; `TVI-ADC-LEVEL` ch 10 1; `TVI-RCC-FIELD` `MCO1` 1, `USART6EN` 1 | 3 | passes | 725,660 sampled | **496.48** (72.13) |
| R5 | **option (a)**: Tviburi without `timer1 timer8 dma1 dma2`, `retype.rs` kept, `hseFrequency` 16 MHz | yes | 30 / 30 | `TVI-ADC-LEVEL` ch 10 1; `TVI-RCC-FIELD` `MCO1` 1, `USART6EN` 1; **no DShot at all** (below) | 3 | fails: `dma1 dma2 timer1 timer8`; passes against its 30 | 737,608 (748,860) | 50.05 (62.31) |
| R5 bisect, **(a′)** | (a), and the USARTs left stock (`timer dma usart` unrestated) | yes | 22 / 22 | the same three | 3 | passes against its 22 | 737,292 | 88.65: **DShot transfers run**, the first at 5.874 s (stock 6.346 s), 7,355 in all (stock 6,788); usart1 out 8,238 B (stock 8,303). Frames and arming are not judged here (no CLI judge ran), and `check` is still 3 |
| R5 bisect | (a), and DMAMUX1 left stock | yes | 29 / 29 | the same three | 3 | — | 737,748 | 48.14: no DShot; usart1 out 523 B |
| R5 diagnostic | (a), with `pacedRequests "15,41"`, then `"15,41–46,71,72"` (every USART request) | yes | 30 / 30 | the same three | 3 | — | 736,108 / 779,856 | 50.56 / 55.61: no DShot; usart1 out 523 B, then 0 B |
| **The scar:** `sentinel-02-bench`'s generated firmware with SPI1 `CFG2` = `0x8040_0000` (`SSM` cleared, `board.rs:613`), `simulate --for 100000000ns` (`sh/modf.sh`) | stock | yes | — | — | — | — | 512,280 sampled | 4.12; **the CLI's `simulate`: `pass`, no finding** |
| the same | full map | yes | 33 / 33 | **`TVI-SPI-MODF` 5** (first at PC `0x08000C92`, the `CR1` write `0x1001` that sets `SPE`), then MODF's consequences: `TVI-SPI-ORDER` 5 (`CSTART` set while disabled) and 5 (`TXDR` written while disabled) | **3 REFUSED** | fails: `spi2` | 618,664 | 5.98 |

**Void and redone:**
- My first replays held Renode's stdin at `/dev/null`. The stock R5 then peaked at 3,812,724 KiB, against the CLI's 778,564. That is `4400j` D1's console queue, which the CLI's `HELD_STDIN` exists to avoid. Every row above is from replays with a held pipe carrying `quit\n`.
- A first `check` over R1, R2 and the scar named `spi2`, which those platforms never declare, and so read 1. Those rows were rerun with the instance rule above.

**Beyond the records, the same behaviour?** A clean record set is not the same behaviour: (a) had 30 of 30 witnesses and a dead link. So:
- **R1/R2:** the boot block (`AETHELGARD-BOOT-BEGIN`…`END`) differs stock against guarded in three words only: `GPIOA/B/D.MODER`, `0x00002800` against `0xABFFEBFF` and so on. The guard resets every unused pin to RM0433's analog `0b11`, where stock resets to 0. Every solved pin's two bits agree, and the judge reads `MODER` only under each solved pin's mask (`boot.rs:1100–1108`). The RCC read lines are identical, names included. **So B9 moved no judged value on these boots.**
- **R4:** ArduPilot's USART1 output, stock 2,888 B (96 frames) against guarded 3,036 B (99 frames). Both print "ArduPilot Ready", find the SPI flash, run AHRS, and refuse the arm with "Arm: System not initialised". The guarded run is a few frames further, as Tviburi `1306a`'s "about 0.46 s ahead" says. **The command link works under the full map.**

**Under option (a), DShot never starts, and the cause is narrowed to one pair.**
- **What happens:** the access log (`timer1`, `dmamux1` logged, a diagnostic run) shows ArduPilot set TIM1 up as plain PWM (`CR1` 0x85, `ARR` 0x4E1F, `CCR1–4` 0x6868, `DIER` 0). It never wrote request 15 into a DMAMUX channel. ArduPilot's own USART1 output is 523 bytes against stock's 8,303, so its MAVLink link is down in both directions. `dshot12.json` sets `MOT_PWM_TYPE` 6 over that link.
- **The bisect** (stock USART, stock DMAMUX), within the bound the review set: **Tviburi's USART guard serving `retype.rs`'s DMA model (`AethelgardSTM32DMA`) is the pair that fails.**
  - With the USARTs stock, the rest of (a) runs DShot (7,355 transfers).
  - With the DMAMUX stock, it doesn't.
  - With Tviburi's own DMA, the USART guard's link works: `DIER.UDE` is written at 5.87 s.
  - Pacing the USART requests in our model doesn't cure it, and pacing all of them silences USART1.
- **Not found:** which of the guard's DMA handshakes our model lacks. So option (a) as a 30-instance subset **does not work**. As a 22-instance subset (USART1–8 also unguarded), it does.

## 4. The timer and DMA seam, measured

**The questions, answered:**
- **Does DShot on a DShot board refuse under Tviburi's TIM1 guard?** **Yes.** It's measured on Sentinel-03, standing in for Sentinel-02, which has no specification yet. `TVI-TIM-FIELD` on `TIMx_DIER.UDE` comes at the first DShot frame (5.87 s, PC `0x08105CFC`). Then come `TIMx_DCR.DBL` and `TVI-DMA-REQUEST` (TIM1_UP is a request no model is acknowledged for), 6,056 times each. The run also costs **6.9× the stock wall** (496 s against 72 s), because the guard keeps stock's per-update cost.
- **Do `retype.rs`'s restatements and the class map's conflict?** **Yes, three ways, each measured:**
  1. **Two restatements of one name:** `timer1` (and `dma1`, `dma2`) are cancelled and restated by both, and the load fails with E39.
  2. **The RCC restatement un-cancels a name the platform cancelled.** Its untyped `timer1: @ { sysbus 0x40010000; tviburiRcc … }` declares the stock timer again over `retype.rs`'s model: E39 once the timer guard is left out. The emitter must drop the RCC registration of any name the platform restates itself.
  3. **The GPIO restatement names the timer guards' variables:** 24 routes to `tviburiTimer1` and 23 to `tviburiTimer8`. Under a subset, the emitter repoints them onto the platform's own timer.
  - Also measured: `retype.rs`'s `UpdateDmaRequest -> dmamux1@15` and its models' `dmamux: dmamux1` are B7's trap. Both must be repointed onto `tviburiDmamux1`.
- **Is a subset admissible?** **By the reference check, yes.** `tviburi-check` takes the instances by name and passes a run that names the ones it restated. **By the release's own whole-manifest check, no:** `witnessed.sh` names the missing ones. So a subset is the consumer's declaration, and the verdict must name every unguarded instance (§7).

**The options, with their cost:**

| | What | Measured | Cost |
|---|---|---|---|
| **(a)** | Leave `timer1 timer8 dma1 dma2` unrestated on a DShot board, with `retype.rs` kept | Loads, 30 witnessed, but **ArduPilot's MAVLink link fails** under Tviburi's USART guard with our DMA model, so no DShot (§3). Cause not found | Doesn't work as stated |
| **(a′)** | (a), with USART1–8 also unrestated (22 guarded) | **Works:** DShot runs (7,355 transfers), 22 witnessed, wall 1.4× stock | About 60 lines in the emitter (a declared exclusion list per class). The verdict names 12 instances unguarded on a DShot board, **the command link among them**, which is one of `OQ-03`'s four flight paths |
| **(b)** | Port the timer guard onto `AethelgardSTM32Timer` (the roadmap row: refusal records, §38.4 allow-list, BDTR.LOCK, MOE/OSSI/OISx, CCxP, CCxNE/CCxNP, width; the CCRx reset conflict), and have Tviburi's DMA guard acknowledge our timer's paced TIM1_UP. Coordinated with a Tviburi work order | Not runnable today | A Tviburi work order (its guard is 778 lines; ours is 1,242). A new release, and a re-pin here. Every DShot instance guarded |
| **(c)** | What the measurement suggests: **Tviburi's DMA guard learns paced requests** (its `TVI-DMA-REQUEST` names TIM1_UP as "no model is acknowledged for"), and **Tviburi's timer guard takes `retype.rs`'s burst semantics** (`UDE`, `DCR`, `DMAR`, paced by the update request). `retype.rs`'s two models then retire in favour of the guards. That's (b) done from Tviburi's side, so our models stop being a second implementation | Not runnable today | One Tviburi work order. Here: `retype.rs`'s block removed for guarded boards. It stays for stock boards, so their bytes don't move (`INV-08`) |

**My lean:** **(a′) for this slice, with (c) as the Tviburi work order that ends it.**
- **(a′)** is the only form measured to run DShot under any guard today. Its unguarded list is explicit and goes in the verdict.
- **Sentinel-02's generated-firmware runs and its unarmed foreign run don't need (a′) at all.** R1–R4 restate everything except the undeclared `spi2`, and pass.

## 5. Refusals seen, and whose they are

| Refusal | Where | Whose | Why |
|---|---|---|---|
| `TVI-RCC-HSE` | R5, foreign, HSE board | **ours (C1)** | `platform.rs:1107` `emit_hse` writes `hseFrequency` only on generated platforms. Sentinel-03's foreign platform declares none, so on the **stock** twin ArduPilot's 16 MHz HSE silently runs at Renode's 8 MHz default. The crystal is held (`mcu.hse.crystal`, 16 MHz). The guarded emitter declares it on `tviburiRcc`; the stock platform's bytes stay |
| `TVI-ADC-LEVEL` ch 10 | R5 (VBAT_SENSE, ADC1 INP10) | **ours (C3), and a ruling** | On the stock twin ArduPilot reads 0 V. The divider is held (`power.sense`: R50 100 kΩ over R51 10 kΩ, so 1/11), and so is the pack's range (3S–4S, 3.000–4.350 V a cell, so 0.818–1.582 V at the pin). **Which level a run presents is held nowhere.** That's a §7 condition: the run needs a declared level, never a default (`INV-06`) |
| `TVI-RCC-FIELD` `RCC_CFGR.MCO1` = 010 (HSE) | R5, PC `0x081088B8` | **Tviburi** | The guard's table allows 000 only (`GuardedSTM32H7_RCC.cs:1569`, "its reset value (stock tag)"). ArduPilot's own `libraries/AP_HAL_ChibiOS/hwdef/common/stm32h7_mcuconf.h`, in the pinned ArduPilot image, sets `STM32_MCO1SEL` to `HSI_CK` only under `#if STM32_HSECLK == 0U` (lines 113–121), and otherwise defaults to `HSE_CK` (300–301). **So every ArduPilot H7 build with an HSE refuses at 0 s under v0.1.0.** FEEDBACK, for a Tviburi work order |
| `TVI-RCC-FIELD` `RCC_APB2ENR.USART6EN` | R5 | **Tviburi** | Allowed 0 only (`GuardedSTM32H7_RCC.cs:2035`): "a kernel-clocked peripheral the query does not cover (`TVI-WO-1300` (4))". USART6 behaves as disabled under the guard, and Sentinel-03 carries its WIFI MAVLink port there (`SERIAL_ORDER … USART6`). FEEDBACK |
| `TVI-DMA-REQUEST` req 71/72 (usart6) | R5, Tviburi's DMA | **Tviburi** | "which no model raises": USART6's guard raises no DMA request, as `replay-1301.sh`'s `ACCEPT_USART_DMA` note says |
| `TVI-TIM-*`, `TVI-DMA-*` on TIM1_UP | R5, Tviburi's timer | **the seam** (§4) | DShot under the timer guard |
| `TVI-SPI-MODF` | the planted scar | **the gate working** | The first scar, refused by name where stock passes it |

**Reconciled with Tviburi's own verdict.** `TVI-WO-1205.verdict.md` says the armed Sentinel-03 run "arms at 9.3 s with no record". That run (`spike/1205/harness/replay-armed.sh`) had:
- every guard in **recorded** mode;
- a stand-in battery level (`ACCEPT_ADC_LEVELS="adcM1S2:10:1.40"`, "a test value: no consumer property declares it");
- **4400h's Sentinel-03 ELF `dbf598d8`**, an HSI build (`STM32_HSECLK 0U`, read from its `hwdef.h`) with no USART6.

Today's Sentinel-03 ELF (`ffec68c5`, CI run 46270076486) runs a 16 MHz HSE (`OSCILLATOR_HZ 16000000`) and adds USART6. So `MCO1` and `USART6EN` are new with the board, not missed by Tviburi, and the two results agree.

**What this means for the stop (§7):**
- **A refusal-free guarded pass on a Sentinel-02 that carries an HSE crystal and DShot is blocked today** by two Tviburi rows (`MCO1`, `USART6EN` if it uses USART6), one ruling of ours (the VBAT level), and the seam.
- `sentinel-02-own` shows none of them: HSI, no USART6, no ADC read, no motors. So whether `4500`'s board passes guarded depends on its crystal and USART choices. `4500` should know that before it fixes them.

## 6. The item table

**Slice** = needed for this slice's witnessed pass. **Phase 2** = needed only for text or correctness, so it follows in Phase 2 proper. **Not** = not needed, with the reason. "Held today" means the code already does it (§2).

| # | Class | Why, measured or read |
|---|---|---|
| A1 | **Slice** | The pin in the image (binding check at build), and the release and ledger hashes in the verdict and trace header. Acceptance names it |
| A2 | **Slice** (the hash half) | The overlay's bytes hashed against the `MANIFEST` before `include`. The cache half is **held today** (`renode.rs:77`); a test pins it |
| A3 | **Slice** | Missing witness or end, wrong release constant, recorded mode: each a named failure. `tviburi-check` is the reference |
| A4 | **Slice**, held today | `BOOT_BOUNDS.rss_kib` is 1,572,864 KiB. Every guarded run peaked at 589,208–779,856 KiB `VmHWM` (§3); the worst CLI-equivalent figure is about 0.77 GiB |
| B1 | **Slice** | Cancel and restate, with the three consumer rules §4 measured: the RCC registrations of names the platform restates itself, the GPIO restatement's timer variables, and `rcc RegistrationPeripheralAlias` repointed in our own declarations (`retype.rs`'s too) |
| B2 | **Slice** | spi1/spi2 only. A `retype` instance is guarded only where the platform declares it (`spi2` on R1/R2) |
| B3 | **Slice** | R2's 8 MHz and R5's 16 MHz on `tviburiRcc`. Left on `rcc:`, R5 refused `TVI-RCC-HSE` |
| B4 | **Slice** | Comes with B1: the USART restatement registers on `tviburiRcc` |
| B5 | **Slice** | `@ i2cN` repointed: R1–R5's sensors (BMP581 on i2c1) |
| B6 | **Slice** | `renode.rs:2915` and `foreign.rs:2299` hold each solved instance to its stock kind. A guarded `spi1` is `Tviburi.GuardedSTM32H7_SPI`, so the class map supplies the plan's kinds |
| B7 | **Slice** | Every `-> dmamux1@N`: SPI `DMARecieve`, USART `ReceiveDmaRequest` (`4400i`, already emitted), and `retype.rs`'s `UpdateDmaRequest` and `dmamux:` |
| B8 | **Slice** | R1/R2 drop our `pwr:` script, and the PWR guard ran with no refusal |
| B9 | **Phase 2** | No guarded generated run refused, and the clock judge (`hse::judge_clock`) reads values, not register names. Whether the restored RCC names change a judged line is checked when the readers are built (stage 3's tests); a moved judgement is a stop there |
| C1 | **Slice** | Generated: held (`clock.hse_hz`). Foreign: **not emitted** (`emit_hse`), found by `TVI-RCC-HSE` (§5) |
| C2 | **Slice**, and a stop item | The ADC and PWR guards refuse without `revision`. Held for the Nucleo (revision V, `DBGMCU_IDC` `0x20036450`, `AET-WO-3302`). **Held nowhere for a fabricated Sentinel-02** (§7) |
| C3 | **Slice** for a board whose firmware reads an ADC; **not** for R1–R4 | R5 refuses `TVI-ADC-LEVEL` on ch 10. The level is a ruling (§5). No generated bench firmware reads an ADC |
| C4 | **Phase 2** | `external` is optional: without it a pin takes `PUPDR`'s pull. R1–R4 passed without it. Declaring pulls from the solved topology is correctness, not a pass |
| C5 | **Slice** | `package: "LQFP144"`, derived from `mcu.part` `STM32H753ZITx` (`ZI` is LQFP144). One line, and the unbonded-pin rule then runs |
| C6 | **Slice** | R1/R2's `optionBytes` moved from our `flashController:` block. The untyped block left in place is E29 |
| D1 | **Slice**, held today | `use-synchronous-logging = true` (`renode.rs:76`); a test pins it |
| D2 | **Slice** | The records reader |
| D3 | **Slice** | Witness, end, no refusal, each refusal a named gate failure |
| D4 | **Slice** | A refusal logs at `[ERROR]`. Today it becomes `renode_error_log` with no code (`renode.rs:2976`, `foreign.rs:2341`) |
| D5 | **Slice** | `access_boots` fails closed on a guard's `[INFO]` record line (`renode.rs:3918`, `serial.rs:510`). Every generated boot logs guarded sources |
| D6 | **Slice** | The end records are the console's last lines. R5's stock console is 139 MB against the 8 MiB budget, so the record shape becomes a `keep` of both log filters |
| E1 | **Slice** (as a refusal, never excused) | Every refusal seen had a CPU PC. The slice excuses none: a `pc: "none"` refusal fails like any other, naming the access. A harness-caused one is named and ruled, never dropped by a rule |
| E2 | **Phase 2** | Attribution of DMA-moved accesses is correctness. No slice judge attributes a DMA access to an instruction |
| E3 | **Phase 2** | Non-`[cpu:]` writes: correctness of the access readers |
| E4 | **Not** for the slice | Under (a′) the DMA on a DShot board is ours, with our names. On R1–R4 no judge compares DMA access lines. It returns with (c) |
| E5 | **Not** | No Aethelgard judge compares stamps across runs. `4412` already names DShot runs `not_rerun_stable` |
| E6 | **Not** | `renode.rs:2339` reads "Unknown slave", and the guard keeps the line |
| F1 | **Phase 2** | NACK prose; text |
| F2 | **Phase 2** | Ledger rows; text |
| F3 | **Phase 2** | The switchable pull-down; text |
| F4 | **Phase 2** | Pin data from ST's open files; no committed board uses either pin |
| F5 | **Phase 2** | Ledger rows; text |
| F6 | **Not** | "None is parsed today" holds here too |
| G | **Not** (carried) | Timer period and first edge, floating inputs, B4 sensor models under the contract, the ELF source, the post-`include` collect: none gates the slice |

**Count:** 24 slice (four held today in whole or half: A2's cache half, A4, D1, and C1 on generated platforms), 9 Phase 2, 4 not; 37 in all, and G carried.

## 7. Which boards opt in, and the gap list

**Lean: a board opts in by a declaration in its specification, and Sentinel-02's three fixtures opt in first.** Those are `sentinel-02-bench`, `sentinel-02-bench-hse8` and `sentinel-02-own`.
- **What a board declares** (an `aethelgard-ir` field, a specification bump): `twin.tviburi` = the release hash it's judged against, and `mcu.revision` ("V" or "Y") with its source.
- **What is refused if it's absent** (`INV-06`):
  - an opted-in board without `mcu.revision` → `TwinPropertyUndeclared` naming it;
  - a release hash that isn't the image's → `TviburiReleaseMismatch`;
  - a firmware that reads an ADC channel with no declared level → the guard's own `TVI-ADC-LEVEL`, carried by name.
- **A board without the field** takes the stock twin. Its bytes don't move (`INV-08`): every non-opted board's verdict and package stay byte-identical, checked by a hash list over every committed board, and `fab/sentinel-01-bench/ORDERED.sha256` holds 10 of 10.
  - **Byte-identity has a cost:** a specification bump moves the version lines. `4416` ruled that form ("byte-identical but version lines").
  - **The alternative**, a CLI flag (`verify --twin guarded`), moves no byte at all. But the board then doesn't carry its own claim. Northstar §3.1 asks for "a declaration the verdict names", which a board field is.

**The gap list the verdict carries:**
- **Guarded:** the 34 instances of the `MANIFEST`'s `restate` and `retype` lines, less those this platform doesn't restate:
  - `spi2` where undeclared;
  - under (a′), `timer1 timer8 dma1 dma2 usart1 usart2 usart3 uart4 uart5 usart6 uart7 uart8`.
- **Unguarded, from the release:** the ledger's 27 `model` rows without `guarded_by`: fdcan1/2, cpu, crc, dma2d, bdma, i2c4, nvic, exti, the memories, nvicInput*, crypto, dwt, hsem, rng, syscfg, ethernet, sdmmc, qspi, spi4, rtc, lptimer1–5, watchdog, timer2–7/12–17, lpuart1, usb1/2, ltdc.
- **Unguarded, ours:** every instance our platform adds that no ledger row names, by our own `own_models` list: `Sensors.BMP581`, `Sensors.ICM42688P`, `AethelgardSTM32Timer`, `AethelgardSTM32DMA`, the SPI multiplexers, and the motor observers (`Miscellaneous.LED`).

## 8. The cost

| | Measured or estimated |
|---|---|
| **Image size** | +1,904,640 B (the tarball) + 26,384 B (the ten restate files) + one check script, about 1.9 MB against about 4.96 GB (0.04 %) |
| **CI time** | **On an opted-in board, the guarded run replaces its stock boot**, so the verdict is the guarded twin's. Per boot: R1 −0.5 s, R2 +0.7 s, R3 +0.7 s, R4 +5.3 s under load, (a′) R5 1.4× its 62 s stock. New planted tests: about 12 short boots (A3 ×3, D3, D4, D5, D6, the scar, B6, C2, the release mismatch, the absent field) at about 5 s each, so +1–2 min of runner time spread over the shards, weighted by the REFIT RULE. The image's binding check is under 1 s at build. **Tviburi's timer on DShot is 6.9× stock (496 s)**, so it can't be a CI run before (c) |
| **Lines** (Rust and tests, by stage) | Stage 1 (pin) about 150 · stage 2 (class map emitter) about 450 · stage 3 (records reader and gate) about 500 · stage 4 (opt-in field, fixtures, CI, scar) about 350. About 1,450 in all |
| **Peak memory** | Guarded over stock: +46 to +103 MiB on the generated and unarmed-foreign runs, and −11 to +30 MiB on R5's guarded variants. Worst about 0.77 GiB CLI-equivalent, against 1.5 GiB |

## 9. Predictions, graded

| # | Prediction | Result |
|---|---|---|
| P1.1–P1.3 | binding, no restate files in the tarball, the build lines | **right** |
| P2.1 | the generated platform loads under the full map | **right** (33 of 34, `spi2` undeclared) |
| P2.2 | 60 % that R1 has a refusal | **wrong:** none |
| P2.3 | R2 needs `hseFrequency` on the guard | **right** (and R5 refused without it) |
| P2.4 | `optionBytes` from our block | **right** |
| P2.5 | revision held for the Nucleo, nowhere for Sentinel-02 | **right** |
| P2.6 | under 400 MiB; wall within 1.5× | **wrong on memory** (602 MiB `VmHWM`; the 400 was a guess with no basis), right on wall |
| P3.1–P3.3 | R3/R4 load, witness, no refusal | **right** |
| P3.4 | peak 0.7–1.1 GiB | **wrong:** about 0.6 GiB (my range came from the void `/dev/null` figures' scale) |
| P4.1 | full map + `retype.rs` fails to load | **right** (E39) |
| P4.2 | DShot refuses under Tviburi's TIM1 guard | **right** (`DIER.UDE`, `DCR.DBL`, `TVI-DMA-REQUEST`); it first needed the HSE declared |
| P4.3 | (a) loads and, repointed, DShot passes | **half wrong:** it loads; DShot doesn't run (the USART guard pairs badly with our DMA) |
| P4.4 | `witnessed.sh` fails, naming the four; `tviburi-check` admits the subset by name | **right** |
| P4.5 | `TVI-ADC-LEVEL` floods and Renode aborts | **wrong:** one refusal, no abort |
| P4.6 | peak 0.8–1.3 GiB | **wrong:** about 0.70 GiB |
| P5.1–P5.4 | where Tviburi enters | 3 right, P5.3 wrong (the cache is already off) |
| P6.1–P6.3 | cost | **right** in kind (about 1.9 MB; minutes of CI; over 600 lines) |

**Not measured in part (1), named as entry points:**
- **The campaign's boots and the analog bridge's boot** (`platform.rs:701` `emit_faulted`, `main.rs:3075` `analog_pass`, `main.rs:2655`). The bench boards have no scenarios, so `verify` ran neither. Both take the same emitted platform plus faults, so the class map pass must run after `emit_faulted` too. Stage 4 runs one campaign guarded on a fixture that has scenarios.
- **The scar through `verify` itself.** `verify` builds its own firmware from the generated crate, and the generator no longer emits the MODF shape (`AET-WO-4230`). So the scar was planted through `simulate --firmware` on `verify`'s own `simulate` arguments (`verify.rs:3035`), the same path the `simulate` gate runs. **How the acceptance test plants it is a question for the ruling (Q5).**

## 10. Staging proposal (each stage green on its own, each its own PR, under about 600 lines)

| Stage | PR | What | Green on its own because |
|---|---|---|---|
| **1. The pin** | `4417a` | The image fetches the tarball and the ten restate files by sha256 and runs the binding check at build (`container/check-tviburi.sh`, a port of `consumer-verify.sh`). A one-byte change fails the build (a fixture test). `aethelgard-twin` holds the release and ledger hashes as constants. `doctor` reports the pin. A new tools image, and `container/IMAGE` bumped. A4/D1/A2-cache pinned by test | No verdict reads the pin yet. Every board is byte-identical |
| **2. The class map** | `4417b` | `aethelgard-twin::tviburi`: one pass over an emitted platform text, from the `MANIFEST`'s `class`/`restate`/`retype`/`property` lines and the board's properties. B1–B8, C1, C2, C3 (refused when undeclared), C5, C6, and §4's three consumer rules. Tier-1 tests: no untyped update left on a cancelled name (`retype.rs`'s rule, extended), each property on the guard, the `as "<stock name>"` trap planted | Called by nothing in the CLI yet. Byte-identical |
| **3. The run and the gate** | `4417c` | The CLI includes the hashed `Tviburi.cs` for an opted-in board. The records reader (D2), and D4, D5, D6 `keep`s, B6's kinds. The named failures (A3, D3): `tviburi_refusal` with code, register and PC; `tviburi_witness_missing`, `tviburi_end_missing`, `tviburi_release_mismatch`, `tviburi_recorded`. The verdict's twin field and two trace-header rows (A1). Each failure is planted, with a mutant | Only an opted-in board takes the path, and none is opted in yet |
| **4. Opt-in** | `4417d` | The `twin.tviburi` and `mcu.revision` fields (a specification bump). The three Sentinel-02 fixtures opt in. Their verdicts move to the guarded twin; every other board's hash list holds. CI runs them, weighted by the REFIT RULE. The scar test. One guarded campaign. `ci/shard.sh plan` passes | The acceptance's whole list |
| **5. DShot boards** | `4417e`, after the ruling on §4 | (a′) for Sentinel-03 and Sentinel-02's DShot shape, with the C3 level ruled. Or nothing, if (c) is ruled first | Blocked on rulings Q1–Q3 and two Tviburi rows |

## 11. Leans, and what I need ruled

**Leans:**
1. **The seam:** (a′) for this slice, with (c) as the Tviburi work order that retires it. (a) as written doesn't run (§3).
2. **Opt-in:** a specification field, Sentinel-02's three fixtures first. Every other board byte-identical, with version lines moved by the bump.
3. **The verdict is the guarded twin's on an opted-in board,** replacing its stock boot rather than adding one (CI cost about zero, §8).
4. **Stages 1–4 in that order now.** Stage 5 waits on Q1–Q3.

**Questions:**
- **Q1 (§4):** (a′), which leaves USART1–8 unguarded on a DShot board, the command link among them, or hold DShot boards on the stock twin until (c)?
- **Q2 (§5, a §7 condition):** which battery level does a guarded run present at VBAT_SENSE? The spec holds the divider and the pack's range, and no run level. Choices: a declared run condition in the specification; the declared full charge (cells.max × cell_max_millivolts, through the divider); or the campaign's battery profile when one runs.
- **Q3 (§5, Tviburi):** `MCO1` = HSE and `USART6EN` refuse on every ArduPilot HSE board, and `E1` forbids excusing them. Both go to Tviburi FEEDBACK. Until a release models them, an HSE Sentinel-02 with ArduPilot can't pass guarded. Is that `4500`'s constraint to know now?
- **Q4 (C2, a §7 condition):** Sentinel-02's silicon revision is held nowhere until a part is bought. Declare "V" with the Nucleo's measurement as its source, or refuse until the purchased part's marking is read?
- **Q5:** how does the acceptance plant the MODF scar through `verify`, when `verify` builds the firmware? A test-only planted crate through the `simulate` gate's own arguments, as measured here, or a hidden `verify` input?
- **Q6 (answered by the architect, 18:02Z):** the WO landed on `main` in #432 (`8f4a6eee`); `main` is merged into this branch, and its WO is byte-identical to the copy I worked from.
- **Q7: where the restatement comes from.** Stage 1 as proposed fetches Tviburi's ten restate files by sha256 (each a `MANIFEST` `source` line). That's a second fetch from Tviburi's repository at `53478fa`, beside the release asset. Is it inside "the Tviburi release is the one new input, by its hash"? The alternative is to emit the restatement in `aethelgard-twin` from the stock file and the class map, as Tviburi's `*.awk` generators do. That moves about 200 lines into stage 2 and fetches nothing more.
- **Q8: opt-in under `INV-06`.**
  - An opted-in board in a tool environment with no release (a crates.io install, no image) must refuse by name, never fall back to stock.
  - A board without the field takes the stock twin, so its bytes don't move. But northstar §3.1 asks that stock be "a declaration the verdict names". The verdict's existing twin field could name `stock` with no new byte only if that field is already in every verdict; it isn't today.
  - So: name stock in the verdict (every board's verdict bytes move, against `INV-08`'s hash list), or leave the absent field as today's unnamed stock until the README's guarded/unguarded line?
- **Q5, sharpened:** my plant (`sh/modf.sh`) also rewrote the generated `proofs.rs` asserts. An honest plant would fail `verify` at `prove` on either twin, so the scar can only show at the `simulate` gate. That argues for the plant through the `simulate` gate's own arguments, as measured here.

## 12. Findings for Tviburi (FEEDBACK, for a Tviburi work order; nothing is changed there)

1. `RCC_CFGR.MCO1` = 010 (HSE) is refused, and ChibiOS writes it on every HSE board (R5, PC `0x081088B8`).
2. `RCC_APB2ENR.USART6EN` is "a kernel-clocked peripheral the query does not cover". USART6 is dead under the guard.
3. The tarball ships no restate files. Each consumer emits or fetches them, bound only by the `MANIFEST`'s `source` lines.
4. The restate files are not independent:
   - the GPIO restatement names `tviburiTimer1`/`8`;
   - the RCC restatement re-registers every stock name, so a consumer's own cancel is undone;
   - the DMAMUX restatement names `tviburiDma1`/`2`.
   A consumer restating a subset rewrites three of the ten.
5. `witnessed.sh` admits no subset, while `tviburi-check` does by name. The release should say which is the consumer's contract.
6. The DMA guard names TIM1_UP "no model is acknowledged for". A paced-request acknowledgement is what (c) needs.
