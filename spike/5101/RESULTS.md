# AET-WO-5101 results: the refreshed counts

The base is `main` at `675a8163`. The IR units are classed by `spike/1219/RULES.md`, and the places by `spike/5100/CLASSES.md`, both unchanged; the method choices are in `AMENDMENTS.md` A1–A10. The detail is in `NEW.md`, `COUNT.md`, `LIST.md` and `places-recall.tsv`.

## The answer

- **The IR:** it now has 1,844 units under 1,842 ids, against `1219`'s 1,433: 420 new ids (422 entries; A8), 4 changed ids and 11 gone.
  - **By the WO's definition** (a changed entry is the same id with a different `json`), `H:solve:RANGES` counts as changed. By entry, its `1219` entry is unchanged and a second `RANGES` is new.
  - **Two ids each name two source items** (§1, `AMENDMENTS.md` A8).
  - **The acceptance count** (K, R, H) is 993, with S at 95 (9.6 %), against `1219`'s 778, with S at 79 (10.2 %). The IR's schema stays shallowly coupled: of the 176 new or changed keys and refusal kinds, one is S.
  - **Where the new coupling went:** into the solved topology's types (T S 68 → 99) and into held ST tables in source (H S 33 → 48). Of the 48 new S units, 38 are in `kernel_clock.rs` and 4 in `clock.rs`.
- **The engine outside the IR:** 946 places, against `5100`'s 892.
  - **S+A:** 470, against 444, so 49.7 % of the places, as before. They hold about 28,400 item lines, against about 27,800.
  - **What made the difference:** 54 new places found by reading the five files in full, less 10 S+A places that `5100`'s single-lens recall rows lose on a second lens.
- **The recall gap, measured in the five largest files:**
  - **By `5100`'s own measure** (places found among the unflagged items read), it is 15 %: 54 of 359. That is inside `5100`'s 11–17 %.
  - **As a share of places,** it is larger: `5100`'s count held 184 of the 238 places in these files, so 23 % were missing (36 of 160 S+A, 22.5 %).
  - **These files were chosen, not sampled:** `5100` did not read them item by item. So the rate is a measurement of them, not an estimate for the crates not re-read.
- **No BUG and no stop condition.**
  - No new place is a correctness bug today.
  - No new unit needs an amendment that changes one of `1219`'s committed classes.
  - No committed class moved. `H:solve:RANGES` only looked changed: a second function's `const RANGES` (PLL1RGE codes, S) shares the id with `1219`'s unchanged one (D). `classes.tsv` keeps `1219`'s D for the id, so `COUNT.md` counts one H unit as D that is S (§1).
- **`BOUNDARY.md`:** its five modules and their order stand, and no new seam appears. M2 (clock and supply) grows the most, and its `INV-08` risk widens (§4). `BOUNDARY.md` is not edited.

## 1. IR units: `1219` against now

From `spike/1219/COUNT.md` and `spike/5101/COUNT.md`, which `reader.py` generates. The generated title still reads "AET-WO-1219", because a parsing-only copy may not change the reader's text (`FEEDBACK` F12).

**One hand correction:** `COUNT.md`'s H row reads S 47, D 43. The join gives one class row to every entry of an id. `H:solve:RANGES` names two units: `h1_words`'s range table (`solve.rs:1053`, `1219`'s, D) and `hsi_switch_words`'s (`solve.rs:1141`, new). The new one is S, because its third column is the PLL1RGE code, and both lenses agree. So the true H row is S 48, D 42, and the row below gives it. The other shared id, `H:supervisor:RULE` (two citation strings), is V either way (`NEW.md` §2).

| unit | 1219: V / N / S / D (total) | now: V / N / S / D (total) | change in S |
|---|---|---|---|
| K | 291 / 8 / 13 / 0 (312) | 378 / 10 / 13 / 0 (401) | 0 |
| R | 248 / 11 / 33 / 0 (292) | 327 / 15 / 34 / 0 (376) | +1 |
| H | 104 / 5 / 33 / 32 (174) | 121 / 5 / 48 / 42 (216) | +15 |
| **K + R + H, the acceptance count** | 643 / 24 / 79 / 32 (778) | 826 / 30 / 95 / 42 (993) | +16 |
| H columns (tallied) | 369 / 12 / 9 / 0 (390) | 513 / 12 / 10 / 0 (535) | +1 |
| T (tallied) | 163 / 34 / 68 / 0 (265) | 181 / 36 / 99 / 0 (316) | +31 |

- **The 92 new or changed specification keys:** 90 are V and 2 are N (`lib:McuWire.reset_supervisor` and `lib:ReservedPin.pin`). None is S.
- **The 84 new refusal kinds:** one is S, `R:ConnectorPinNotFt` (the FT pin structure). The rest are V or N.
- **The new S:** 48 units. 38 are in `kernel_clock.rs` (`AET-WO-4240e`): its RCC selector tables and VCO ranges (11 H), and its refusal and solved types (27 T). Four are in `clock.rs`: the register words that `SolvedClock`'s new fields hold. They are `SolvedKernelSwitch.pllckselr`, `.pllcfgr` and `.pll1divr`, and `SolvedAdcClock.ckmode`. The fields themselves are not S: `kernel_switch` is N and `adc` is V, as ruled.
- **Step 2, `ardupilot-h7-clock.tsv`:** six rows and eight columns. Its two neutral columns are V (`oscillator_hz` and `lines`), and its six PLL divider columns are S. The table is **D**, because its rows are data (RULES rule 1; the architect's Q2 ruling, `AMENDMENTS.md` A10) (`NEW.md` §5). It is tallied apart, because it is not a reader unit.
- **Lens agreement on IR units:**
  - **S and `?` rows:** lens 2 agreed with lens 1's class on 43 of 62. All 19 disagreements are ruled in `overrides.tsv`: 14 to N or V, and 5 to S `?`.
  - **The seeded sample:** lens 2 agreed on all 30 of lens 1's N, V and D rows, so lens 1 missed no S in the sample.
  - **The clock table:** the two lens-2 workers split with each other on the PLL dividers (N; S `?`). The architect ruled them S, with the table D (`FEEDBACK` F5, A10).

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
- **The leaf check:** no new place duplicates a `5100` row, sits inside a `5100` function, contains a `5100` leaf, or nests in another new place. This is `5100`'s leaf rule, with `renode.rs`'s rows moved by name to their item at the base. One `5100` `renode.rs` row could not be moved by name: P139 `commands`, a name two functions share. Neither of its two spans holds a new place (`AMENDMENTS.md` A9).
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

- **M2 grows the most,** by 18 places net, and by the IR's new clock surface, which is not counted as places: 31 new T S entries (`kernel_clock.rs` 27, `clock.rs` 4) and 15 new held-table S entries (`kernel_clock.rs` 11, `motor.rs` 2, `solve.rs` 2).
- **M2's `INV-08` risk widens.** `BOUNDARY.md` found it from `SolvedClock` being serialised into every topology (`ir/src/motor.rs:291-293`). `SolvedClock` has since gained the fields `kernel_switch` and `adc` (`motor.rs:328` and `:335`). They hold `clock::SolvedKernelSwitch`'s RCC register words (`pllckselr`, `pllcfgr`, `pll1divr`) and `SolvedAdcClock`'s `ckmode`, all four S. They are serialised at `clock.kernel_switch.*` and `clock.adc.ckmode`. So the bytes an M2 extraction must keep identical now include ST register words. The rule is unchanged: extract byte for byte. The surface it covers is larger.
- **The order stands:** M1 in `4500`, M4's identity in `4420`, then M2, M3 and M5. M2 stays the largest by places, and M3 stays the largest by lines. Nothing found here argues for moving M2 ahead of M1, which every later module needs.

## 5. Counts this audit does not change

`5100`'s `INV-08` reading (F5, the Tviburi hash) and its BUG trace both stand. No new place is a mover, and none is a BUG.

One `5100` row had a doubt raised against it on a second reading: `L2R-54` `adc_levels`, which sends ADC2 inputs to ADC1's guard by channel number (`twin/src/guard.rs:456-459`). It is recorded as a finding to test (`FEEDBACK` F9), not as a BUG, because no reachable wrong answer was shown.
