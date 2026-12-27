# AET-WO-5104: predictions

Written and committed 2026-12-26 at about 17:40Z, before the solver walk, the probe or any Renode run. No RP2350 document is held yet. Each line is scored in `FEEDBACK` as hit, miss or partial, with the measurement that scores it.

**Classes** (5103's reading, as 5100 does): a place that broke or lied is **D** (data: a second family adds rows or a file), **A** (adapter: a sibling with the same job), or **R** (rewrite: the neutral caller or schema itself must change).

## P1. The pin model (item 2)

- **P1.1** The RP2350's per-pin function table (`FUNCSEL`: each GPIO has a fixed list of functions, one selector value each) maps onto the IR's pin-to-signal table **as data (D)**. A function selector per (pin, signal) pair has the same shape as an ST alternate-function number per (pin, signal) pair. The solver's search over candidate pins needs no rewrite.
- **P1.2** The places that break are the ones that **name** the AF, not the ones that search: the field or type called `af` (or similar) and the emitters that write it. Predicted: 2–5 places, A (rename or sibling), 0 R.
- **P1.3** The **pin name** is ST-shaped: a `P<port><n>` parse or regex refuses `GPIO0`/`GP0`. Predicted to be the first ST fact a gate answers with, **A** (a family arm in the parse), at 1–3 places.
- **P1.4** Electrical pin facts (`OSPEEDR` grade, 5 V tolerance, the FT/TT pin classes) are ST's and sit on the pin path. The RP2350 has drive strength (2/4/8/12 mA), slew and a different 5 V story. Predicted: 2–4 places, A; 0–1 R if a neutral type carries an ST-only enum.
- **P1.5** The neutral keys `1219` classed as neutral hold for the RP2350: at most **3** of the pin-solve keys need anything beyond D.

## P2. The probe (item 3)

- **P2.1** Adding `Family::Rp2350` to `aethelgard-ir`'s `family.rs` breaks the build at **8–15** match sites (no default arm). This is the gate inventory.
- **P2.2** Routed through `validate`, a minimal RP2350 specification (one MCU, one UART, one I²C sensor, power) is refused first at the **part gate** by name. Once that arm exists, the next gate to answer does so with an **ST fact**: the clock (HSE, PLL, VOS) or the pin name, before UART or I²C.
- **P2.3** At least **one** gate gives a wrong answer that looks like a right one (a "lie"): it accepts the RP2350 specification with an H7 value, a VOS scale, a BOR level, an I²C `TIMINGR`, or a USART kernel clock. This is the finding the WO ranks first.
- **P2.4** `solve` does not complete for the RP2350 without placeholder H7 arms. Every arm I stub to get further is itself an ST answer, and is recorded as such.

## P3. The twin, measured (item 4)

- **P3.1** The pinned image's Renode has a `cortex-m33` CPU type (with TrustZone support, Renode 1.15 or later). It has **no** RP2350 or RP2040 file.
- **P3.2** The RP2350's UARTs are Arm PL011, so Renode's `UART.PL011` model serves `stdio_uart`, address-mapped by hand.
- **P3.3** `hello_uart` reaches its first UART byte without the bootrom **if** the ELF is loaded at `0x10000000` (XIP as plain memory) and VTOR, SP and PC are set from its vector table.
  - The SDK's runtime init then blocks on 3–6 status bits that must be tagged or stubbed: `RESETS.RESET_DONE`, `XOSC.STATUS.STABLE`, `PLL_SYS/PLL_USB.CS.LOCK`, `CLOCKS.CLK_*_SELECTED`, and possibly `TICKS` or `TIMER`.
- **P3.4** Hand-written platform size: **40–90 lines** of `.repl`, plus 5–20 lines of `.resc`.
- **P3.5** Boot within the 90-minute platform budget: **60 %**.
  - The likeliest blocker is a clock or reset status poll not covered by a tag.
  - The second is an SDK call into the bootrom's ROM table (`rom_func_lookup`) before `main`, which a bootless load cannot answer.
- **P3.6** The bootrom is needed on the path to `main` for: **nothing** in a flash-linked `hello_uart` loaded directly. It is needed for real boot: the `IMAGE_DEF` block scan, flash QMI setup and Arm/RISC-V core selection.
  - That makes "no bootrom" a twin refusal Tviburi must name, not a gap to paper over.

## P4. Farfield (item 5)

- **P4.1** The Pico 2 W's radio (an Infineon CYW43439 module) is reached over a PIO-driven SPI bus, not a hardware SPI peripheral.
  - So it changes Aethelgard's pin solve: a PIO function on four pins.
  - It does not change Farfield's RF seam (a 2.4 GHz module with its own antenna and certification).
  - Predicted Farfield change: **none at the seam**; one note that the module's bus is PIO.

## P5. The table and order (item 6)

- **P5.1** Places that broke or lied: **25–60**, of which **R ≤ 5**. The rest are A, then D.
- **P5.2** The proposed first work order is Aethelgard's pin-name and pin-table arm (`Family::Rp2350` with a held function table).
  - Second: the clock or power arm.
  - Tviburi's first: a hand-written RP2350 `.repl` with named refusals for every unmodeled block, and the bootrom as one of them.

## P6. Size (the record, counted as in 3311's FEEDBACK)

| Part | Predicted lines |
|---|---|
| `PREDICTIONS.md` | 70–110 |
| `WALK.md` (the solver and key walk, a row per key or step) | 60–140 |
| `pins.tsv` (the held pin table) | 30–50 data rows (RP2350A: GPIO0–29) |
| `probe.patch` | 30–120 |
| `PROBE.md` (each gate's answer) | 40–90 |
| `rp2350-min.repl` + `.resc` | 45–110 |
| Renode logs | not counted |
| `TABLE.md` | 50–120 |
| `FEEDBACK.md` | 90–160 |
