# AET-WO-5104 FEEDBACK: spike the RP2350, the second vendor

Builder aet3310, 2026-12-26, kickoff 17:05Z. Branch `wo/aet-5104-rp2350-spike` from main `10f9e72e`. Records only: everything is under `spike/5104/` plus this file. The probe's code lives on a local branch that is never pushed, and its diff is `spike/5104/probe/probe.patch`.

## Rulings relied on

- **Kickoff, 17:05Z:** "A measurement that stops: predictions first; the pin model walk; a throwaway `Family::Rp2350` probe; a measured Renode boot attempt of a pico-sdk `hello_uart` on a minimal hand-written platform; the D/A/R table and a proposed order of first work orders across Aethelgard and Tviburi."
- **17:55Z, inputs (c):** "fetch the pico-sdk at a 2.x tag with RP2350 support, pico-examples at the same tag, Arm's official GNU toolchain tarball, and `raspberrypi/pico-bootrom-rp2350` at a tag … Commit only the built `hello_uart.elf`'s sha256 and the build log, not the binaries."
- **17:55Z, D/A/R:** "Every place that broke or lied in the walk or the probe, against `5101`'s baseline, not a re-class of all 946."
- **17:55Z, the headline:** "a power row copied as `RP2350A` makes `solve` exit 0 on ST words … Keep it first in the table." It is first. The adversarial pass corrected what it rests on (below).
- **18:50Z:** "Carry on at full pace with your ruled work."
- **19:55Z, the documents:** "Cite them by file name and sha256 … never commit the PDFs or their text."

## The answer

**Aethelgard, as it stands, can solve an RP2350 board into ST register words without a single refusal that knows it is not an ST part.**
- The probe opened six gates to get there. Each one refused on an ST name: the power row, the one-MCU guard, the `P[A-K]n` rule, the UART list, the RCC mux and the I²C kernel clock.
- None of them asks for the family. So a contributor who teaches those gates the RP2350's names reaches `solve` exit 0, with:
  - the H7's reset clock (HSI 64 MHz, `vos: scale2`), from code that never asks the family;
  - `BRR` and `TIMINGR` words from ST's synthesis;
  - `bor_level` and `core_supply` echoed unjudged.
- PROBE.md has steps 1–10. TABLE.md has 22 places: **D 2, A 13, R 7**.
- The first proposed work order is the refusal: every ST-meaning solved field produced only on an `H7` arm, and `unwrap_or(Family::H7)` replaced. It needs no RP2350 data, and it closes aet1325's F405 case too.

## The records

| File | What |
|---|---|
| `spike/5104/PREDICTIONS.md` | committed `4d11abd8`, before the walk, the probe or any run |
| `WALK.md` | 21 rows: 8 fit, 7 adapter, 4 rewrite, 2 split; the 13 non-test readers of `serial::PERIPHERALS` |
| `PROBE.md`, `probe/` | the probe's gates and answers; the specs, their outputs, and `probe.patch` (178 lines; the throwaway branch's diff, without `power-parts.json`) |
| `TABLE.md` | the headline, 22 places by class, Farfield, the proposed order |
| `pins.tsv`, `pins.py` | the held pin table: 48 GPIOs, both packages; datasheet Tables 1674 and 677, checked against `RP2350.svd` by column (F1–F3 in order, F11 last; three column mutants each fail it) |
| `INPUTS.md` | every fetched input and relayed document, by URL, tag and sha256; `hello_uart.elf`'s sha256 |
| `pdftext.py` | a minimal PDF text reader, because no PDF tool is installed on Furnace. Text goes to `/scratch` and is never committed |
| `TWIN.md`, `twin/` | the twin: run, did not boot; both runs' logs and drivers |

## Predictions, scored

| # | Prediction | Score | Measured |
|---|---|---|---|
| P1.1 | FUNCSEL maps onto the pin table as data | **hit** | the probe's synthetic table solved through the unchanged search; `pins.tsv` has the same (pin, signal, number) shape |
| P1.2 | 2–5 places that name the AF, A, 0 R | **miss** | none broke: `alternate_function` carried FUNCSEL 2 and 3 through unchanged. The breaks were in names and meanings, not in the AF field |
| P1.3 | the pin name is the first ST fact, A, 1–3 places | **partial** | A, at 2 places (TABLE 8 and 9). It was step 6, not first: the power row and the UART list answered before it |
| P1.4 | electrical pin facts are ST's, 2–4 A, 0–1 R | **partial** | 2 places, 1 A and 1 R: `is_ft` (TABLE 10, A) and `pin_speeds` (TABLE 16, R, not reached) |
| P1.5 | at most 3 pin-solve keys beyond D | **partial** | On the spec keys, it holds: 1 (`Signal.pin`, WALK row 9; rows 13–14 fit). But the pin-solve code around them has 7 rows that do not fit (rows 5–11) |
| P2.1 | 8–15 match sites break | **miss** | 4 (E0004 at `solve.rs:31`, `svd-hal lib.rs:68`, `pincheck:483`, `hwdef:483`); 5 other sites compile without a word |
| P2.2 | refused first at the part gate, then an ST fact | **partial** | first refused by a data table (`PowerPartUnknown`), then by ST facts |
| P2.3 | at least one lie | **hit** | step 10, exit 0 on ST words |
| P2.4 | every stubbed arm is itself an ST answer | **hit** | PROBE.md; aet1325's F405 needed fewer |
| P3.1 | `cortex-m33`, no RP2 file | **hit** | Renode 1.17.0 accepts `cortex-m33` (TrustZone off by default); no RP2 platform file |
| P3.2 | PL011 serves `stdio_uart` | **partial** | `UART.PL011` exists and enforces `UARTEN`; no byte reached it |
| P3.3 | bootless boot needs 3–6 tagged status bits | **miss** | the first blocker is SIO `CPUID`, then a fault; no status poll was reached |
| P3.4 | 40–90 lines of `.repl` | **miss** | 22 lines, plus 1 for TrustZone. It did not boot, so its final size is unknown |
| P3.5 | boots within 90 min, 60 % | **miss** | no boot |
| P3.6 | the bootrom is needed for nothing before `main` | **miss, before any run** | `hello_uart` links `rom_func_lookup`, called from three `__preinit_array` entries (INPUTS.md). So a bootless load must answer the ROM table |
| P4.1 | the radio is a CYW43439 module on a PIO bus; no Farfield change | **partial** | PIO and no change at the seam: hit (pico-sdk `cyw43_bus_pio_spi.c`). Not a certified module: the CYW43439 is chip-down with a licensed antenna (Pico 2 W datasheet p. 5) |
| P5.1 | 25–60 places, R ≤ 5 | **miss** | 22 places, R 7 |
| P5.2 | first WO: the pin-name and pin-table arm | **miss** | first is the refusal of ST meanings for other families, then the schema. The pin arm is third, because the headline comes before any RP2350 data |
| P6 | sizes | see below | |

**P6, measured** (`wc -l`, at the READY commit):

| Part | Predicted | Measured | Score |
|---|---|---|---|
| `PREDICTIONS.md` | 70–110 | 61 | miss |
| `WALK.md` | 60–140 | 95 | hit |
| `pins.tsv` | 30–50 data rows | 48 | hit |
| `probe.patch` | 30–120 | 178 | miss |
| `PROBE.md` | 40–90 | 99 | miss |
| `.repl` + `.resc` | 45–110 | 23 (no boot) | miss |
| `TABLE.md` | 50–120 | 99 | hit |
| `FEEDBACK.md` | 90–160 | 132 | hit |

**Tally:**
- P1–P5: 4 hits, 6 partials, 8 misses.
- P6: 4 hits and 4 misses.

Two misses are structural:
- R 7, not ≤ 5: ST's meanings sit in the solved schema itself, not only in name-keyed functions.
- The first WO moved ahead of the pin table.

## The twin (item 4)

**Run, did not boot** (`spike/5104/TWIN.md`; logs in `twin/run1/` and `twin/run2/`).
- **When:** the lock reached run 1 at 20:26Z, after the 20:12Z ruling and before the 21:15Z cut-off. Pass 2 waited again and ran at 22:13Z.
- **Result:** no case printed a byte.
- **The first blocker is the CPU model, not a status poll:**
  - every path reads SIO `CPUID` first;
  - the bootrom then needs Arm v8-M TrustZone (off by default in Renode's `cortex-m33`) and the non-secure SCB alias at `0xE002xxxx`, which is unmapped;
  - with CPUID answered as 0, each case faults, with the cause not yet diagnosed.
- **The platform clock** ran 20:26Z to 22:14Z, past the 90-minute stop. The overrun is lock wait between the passes; working time was minutes.
- **Pass 2's tagger had a bug** (it re-tagged CPUID). So only its first iterations count.
- **Next:** read `CFSR` and trace to the fault, then model SIO and the NS alias.

## Adversarial pass

One fresh subagent, given the records and main's code, not my conclusions. I checked each finding I applied against the code first (commit `d4f3832a`). The ones that changed a claim:
- **The headline overstated what reaches it.** It is six gates opened, each on an ST name, not "a power row and nothing else". aet1325's F405 needs only the row and the guard.
- **What each lie rests on:**
  - the clock is the engine alone;
  - `brr` and `TIMINGR` ran on the probe's injected kernel clock;
  - `bor_level` and `core_supply` are echoed;
  - `pin_speeds` was a default, so it is unreached.
- **Counts:** the `PERIPHERALS` readers are 13 non-test, not 16. TABLE is A 13 and R 7, not A 14 and R 6.
- **Nine wrong line cites** (`bor_level`, `core_supply`, `hse`, `RawMcu`, `SerialClock`, and four in the reader list).
- **The SPI path, `pincheck`, `hwdef`, `board.rs` and `simulate` were not probed.** That caveat is now in PROBE.md.

A second check, by the advisor, covered the claims added with `pins.tsv` (commit `af764390`):
- pin positions *are* read (`solve.rs:717`, `pin_devices.rs:2209`), just not on the probe's path;
- the IR already holds ST's FT as supply-relative data. A row of 3630 above the supply with a 5500 ceiling reproduces the RP2350's two stated points, so FT is data plus an `is_ft` sibling. This corrects my own first reading, which said a field was missing;
- the radio bus is PIO, per the SDK.

## Reduction pass (diff)

`Reduction pass (diff): −1 line net (the FT fact restated in PROBE.md reduced to a cite of WALK row 10) · 1 duplicate removed · 0 dead paths · 0 protected kept · 1 finding below`

- **Finding:** the headline is in both TABLE.md and PROBE.md. TABLE's copy is kept where the 17:55Z ruling puts it, and it cites PROBE.md.

## Gates

- `bash ci/route.sh check ci/docs-tests.tsv` and `bash ci/test-route.sh` pass. `route.sh classify` on `git diff --raw -z origin/main...HEAD` gives `class=code`: 41 of 42 paths, because `spike/` is not on the docs-only list. So CI runs the full suite on a records-only diff.
- **The hash list holds.**
  - `fab/sentinel-01-bench/ORDERED.sha256` passes `sha256sum -c` at this head.
  - `git diff origin/main...HEAD -- fab/ '*verdict*'` is empty.
  - `hello_uart.elf` and `RP2350.svd` re-hash to their INPUTS.md values.
  - The five relayed documents pass their own `SHA256SUMS`.
- The WO on main (`docs/work-orders/AET-WO-5104.md`, after #546) is byte-identical to the copy I worked from.
- The `RUL-23` ratchet scans only `crates/*/src`, so `probe.patch` is outside it.
- `git diff --stat origin/main...HEAD`: only `spike/5104/` and this file.
- No crate code changed.

## Findings for the next work orders

- **F1, the headline:** propose the refusal of ST meanings for families other than the H7 as the first WO (TABLE.md, order 1).
- **F2:** the RP2350's FT fits `io.families` as a data row (3630 above the supply, 5500 ceiling). But between IOVDD 0 V and 3.3 V the row extrapolates values the datasheet never states. Whether a limit stated only at certain supplies may be interpolated is a ruling for the pin-table WO (TABLE place 10). Its pad erratum (datasheet PDF page 1360) says errata will need to be data too.
- **F3:** the probe's `GPIO<n>` arm took n ≤ 47, the QFN-80 range. A real arm takes the range from the package (0–29 on QFN-60, `pins.tsv`).
- **F4:** the full-suite lock queue held this WO's two short Renode runs for 2 h 32 min (17:54Z to 20:26Z) and 1 h 46 min (20:27Z to 22:13Z). A spike's short capped container has no lane of its own.
- **Not held:** the Pico 2 (non-W) schematic (no PDF at its URL). *Hardware design with RP2350*, the Pico 2 datasheet and the Pico 2 W schematic were relayed and not needed.
