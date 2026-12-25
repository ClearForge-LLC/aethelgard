# AET-WO-5101 results: the refreshed counts

The base is `main` at `675a8163`. The IR units are classed by `spike/1219/RULES.md`, and the places by `spike/5100/CLASSES.md`, both unchanged; the method choices are in `AMENDMENTS.md` A1–A7. The detail is in `NEW.md`, `COUNT.md`, `LIST.md` and `places-recall.tsv`.

## The answer

- **The IR:** it now has 1,842 classed units, against `1219`'s 1,433: 420 new, 4 changed and 11 gone.
  - **The acceptance count** (K, R, H) is 993, with S at 96 (9.7 %), against `1219`'s 778, with S at 79 (10.2 %). The IR's schema stays shallowly coupled: the new keys and refusal kinds are almost all V.
  - **Where the new coupling went:** into the solved topology's types (T S 68 → 99) and into held ST tables in source (H S 33 → 49). Both are mostly `kernel_clock.rs`.
- **The engine outside the IR:** 946 places, against `5100`'s 892.
  - **S+A:** 470, against 444, so 49.7 % of the places, as before. They hold about 28,400 item lines, against about 27,800.
  - **What made the difference:** 54 new places found by reading the five files in full, less 10 S+A places that `5100`'s single-lens recall rows lose on a second lens.
- **The scan's miss rate is higher than `5100` estimated:** 23 % of the places in the five files (54 of 238), and 22.5 % of their S+A places (36 of 160), against `5100`'s 11–17 %. So `5100`'s "at least" was right to say "at least", and the gap was larger than it stated.
- **No BUG and no stop condition.**
  - No new place is a correctness bug today.
  - No new unit needs an amendment that changes one of `1219`'s committed classes.
  - One entry's class moved because its code changed: `H:solve:RANGES`, from D to S, because it gained the PLL1RGE register code as a column (`NEW.md` §2).
- **`BOUNDARY.md`:** its five modules and their order stand, and no new seam appears. M2 (clock and supply) grows the most, and its `INV-08` risk widens (§4). `BOUNDARY.md` is not edited.

## 1. IR units: `1219` against now

From `spike/1219/COUNT.md` and `spike/5101/COUNT.md`, which `reader.py` generates. The generated title still reads "AET-WO-1219", because a parsing-only copy may not change the reader's text (`FEEDBACK` F12).

| unit | 1219: V / N / S / D (total) | now: V / N / S / D (total) | change in S |
|---|---|---|---|
| K | 291 / 8 / 13 / 0 (312) | 378 / 10 / 13 / 0 (401) | 0 |
| R | 248 / 11 / 33 / 0 (292) | 327 / 15 / 34 / 0 (376) | +1 |
| H | 104 / 5 / 33 / 32 (174) | 121 / 5 / 49 / 41 (216) | +16 |
| **K + R + H, the acceptance count** | 643 / 24 / 79 / 32 (778) | 826 / 30 / 96 / 41 (993) | +17 |
| H columns (tallied) | 369 / 12 / 9 / 0 (390) | 513 / 12 / 10 / 0 (535) | +1 |
| T (tallied) | 163 / 34 / 68 / 0 (265) | 181 / 36 / 99 / 0 (316) | +31 |

- **The 92 new or changed specification keys:** 90 are V and 2 are N (`lib:McuWire.reset_supervisor` and `lib:ReservedPin.pin`). None is S.
- **The 84 new refusal kinds:** one is S, `R:ConnectorPinNotFt` (the FT pin structure). The rest are V or N.
- **The new S:** most of it is `kernel_clock.rs` (`AET-WO-4240e`):
  - its RCC selector tables and VCO ranges (H);
  - its refusal and solved types (T);
  - `SolvedClock`'s new `kernel_switch` and `adc` words (T).
- **Step 2, `ardupilot-h7-clock.tsv`:** six rows and eight columns. Its two neutral columns are V (`oscillator_hz` and `lines`), and its six PLL divider factors are N, so the table is **D** (`NEW.md` §5). It is tallied apart, because it is not a reader unit.
- **Lens agreement on IR units:**
  - **S and `?` rows:** lens 2 agreed with lens 1's class on 43 of 62. All 19 disagreements are ruled in `overrides.tsv`: 14 moved down a class, and 5 kept S with lens 2's doubt.
  - **The seeded sample:** lens 2 agreed on all 30 of lens 1's N, V and D rows, so lens 1 missed no S in the sample.
  - **The clock table:** the two lens-2 workers split with each other on the PLL dividers (N; S `?`). It is ruled N (`FEEDBACK` F5).

## 2. Places: `5100` against now

| | S | A | N | V | D | places | S+A | S+A item lines |
|---|---|---|---|---|---|---|---|---|
| `5100` | 240 | 204 | 225 | 142 | 81 | 892 | 444 (49.8 %) | 27,835 |
| `5100`'s single-lens rows, second-lensed (§3) | −3 | −7 | +9 | +2 | −1 | 0 | −10 | −42 |
| new from step 3 | +27 | +9 | +13 | 0 | +5 | +54 | +36 | +600 |
| **now** | **264** | **206** | **247** | **144** | **85** | **946** | **470 (49.7 %)** | **28,393** |

- **Where the 54 new places are:**
  - `svd-hal/src/board.rs`: 28, of which 24 S+A, mostly the oracle's RCC, FLASH and PWR register constants;
  - `ir/src/solve.rs`: 13, of which 8 S+A;
  - `cli/src/renode.rs`: 13, of which 4 S+A;
  - the two `board.rs` files in `ir` and `eda`: none, since both are entirely neutral.
- **The leaf check:** none of the new places is a duplicate of a `5100` row or inside one (`assemble.py`'s check). That check used `5100`'s leaf rule, with `renode.rs`'s rows moved by name to the base.
- **Every new place's `inv08` is `no`.**

## 3. `5100`'s 55 single-lens recall rows, second-lensed

`5100` F6 named these rows: one lens (Sonnet) found and classed each. A blind lens 2 (Opus) re-classed them:
- **Agreement:** it agreed with `5100`'s class on 34 of the 55.
- **The rulings:** all 21 disagreements are ruled in `overrides.tsv`, and 18 change class:
  - S → N 6 (the twin's status-word sentinels and the CSS boot word: engine values that only carry ST names);
  - A → N 4;
  - A → S 3;
  - N → S 1;
  - S → A 1;
  - N → V 1;
  - A → V 1;
  - D → N 1.
- **The effect:** these rows' S+A falls from 40 to 30. What leaves S+A is mostly ST names on neutral values: status words, flag-name maps and table lookups.

## 4. What this does to `BOUNDARY.md`

The modules and their order stand. Every new S or A place carries one of the eight seam tags already mapped to M1–M5, and no new kind of coupling appears.

| Module | `5100` S+A | new places | second lens | now | the new places |
|---|---|---|---|---|---|
| M1 Part | 99 | +7 | −5 | 101 | `solve.rs`'s AF-carrying types (`Channel`, `UartPlaced`, `Placed`, `Model`); `board.rs`'s `MODE_OUTPUT`, `MODE_AF`, `MODE_ANALOG` |
| M2 Clock and supply | 144 | +19 | −1 | 162 | the oracle's RCC, FLASH and PWR constants and `oracle_cr_words` (`svd-hal/src/board.rs` 5613–6103); `ADC_CKMODE_SCLK_DIV4`, `spi_controller`, `supply_mask` |
| M3 Register facts and firmware | 108 | +6 | −9 | 105 | `I2C_CR1`, `check_motors`, `I2C_SHARED`, `emit_transfer`, `pin_state`, `emit_usart_shared` |
| M4 Twin | 74 | +4 | +4 | 82 | `FLASH_LOG`, `timer_hooks`, `timer_witnesses`, `anchor_findings` |
| M5 Ecosystem | 19 | 0 | +1 | 20 | none |

- **M2 grows the most,** by 18 places net, and by the IR's new kernel-clock surface, which is not counted as places: 31 new T S entries and 15 new held-table S entries.
- **M2's `INV-08` risk widens.** `BOUNDARY.md` found it from `SolvedClock` being serialised into every topology (`ir/src/motor.rs:291-293`). `SolvedClock` has since gained `kernel_switch` (RCC register words) and `adc` (CKMODE), at `motor.rs:328` and `:335`. Both are serialised at `clock.kernel_switch` and `clock.adc`, so the bytes an M2 extraction must keep identical now include ST register words. The rule is unchanged: extract byte for byte. The surface it covers is larger.
- **The order stands:** M1 in `4500`, M4's identity in `4420`, then M2, M3 and M5. M2 stays the largest by places, and M3 stays the largest by lines. Nothing found here argues for moving M2 ahead of M1, which every later module needs.

## 5. Counts this audit does not change

`5100`'s `INV-08` reading (F5, the Tviburi hash) and its BUG trace both stand. No new place is a mover, and none is a BUG.

One `5100` row had a doubt raised against it on a second reading: `L2R-54` `adc_levels`, which sends ADC2 inputs to ADC1's guard by channel number (`twin/src/guard.rs:456-459`). It is recorded as a finding to test (`FEEDBACK` F9), not as a BUG, because no reachable wrong answer was shown.
