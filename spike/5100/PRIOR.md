# AET-WO-5100 — Step 0: what is already known and decided about a second chip family

Written 2026-12-24 by `aet5100`, before any audit place was read. Aethelgard document citations are `path:line` at `main` `6a74c0de`. Between the WO's base `2e92efa3` and `6a74c0de` only `docs/roadmap.md` (+3 lines) and the WO itself changed (`git diff --stat 2e92efa3 6a74c0de`), so every code citation in the audit holds at `2e92efa3` too. Tviburi citations are at `origin/main` `ac68070` (the local checkout of `main` is 104 commits behind, at `963238f`, and has neither file). Farfield at `origin/main` `97f706e`.

**Classes.**
- **R**: a ruling, Scotty's or the architect's. Binding. The audit builds on it and never re-decides it.
- **F**: a finding, measured or read at source.
- **L**: a lean, proposed and not ruled.

## 1. Rulings (binding)

| # | What | Source | Date, by |
|---|---|---|---|
| R1 | The STM32H753ZI on the Nucleo-H753ZI is the first reference target. The STM32H743 is the same target. **The RP2350 is the planned second target, because it is a different vendor.** It gets a hand-written Renode platform description, since Renode ships none | `docs/architecture.md:553` (`RUL-08`) | 2026-10-19, architect under Scotty's delegation |
| R2 | The RP2350 comes **after Sentinel-01's scar**, not after a drone | `docs/roadmap.md:886`; `docs/reviews/2026-11-16-grok.response.md:57`, `:79` | 2026-11-16, Scotty |
| R3 | Northstar §3.1: the combination (chip, board, firmware) is the unit. **Families are added as data and adapters behind the one specification**; the IR never becomes one vendor's register map | `docs/northstar.md:57-66` | 2026-11-24, Scotty's merge |
| R4 | **`INV-08`: adding a family never moves a verdict.** Every verdict on an existing specification and firmware is byte-identical before and after | `docs/northstar.md:96`; failure modes `:116`, `:117` | 2026-11-24, Scotty's merge |
| R5 | **The family order:** RP2350 next; then the 2026-11-23 research's ranking (nRF52840, STM32F405/F407, LiteX, i.MX RT1062; then G4, U5/H5, nRF54L15, H723/F7, RP2040, ESP32-S3, AT32F435; then C2000, dsPIC33, ESP32-C6, RT1176, nRF54H20; SAM E70 audit only). The dsPIC33 may be pulled forward if the ESC is co-designed | `docs/roadmap.md:897-907`; §7.1 `:1368`; Tviburi `docs/roadmap.md:272-279` (the same order) | 2026-11-24, Scotty |
| R6 | **Reprioritization is reserved:** the whole list or any entry may be reordered at Scotty's discretion. The ESP32 family keeps its place for its own build-out | `docs/roadmap.md:909` | 2026-11-24, Scotty |
| R7 | **P5 is trigger-started:** P4's gate passes (a Sentinel flies), or Scotty schedules a chip the current family cannot serve. It is co-scoped with Tviburi's Phase 5; the two phases add a family together | `docs/roadmap.md:891`; exit gate `:895`, `:58` | 2026-11-24, Scotty |
| R8 | **Path B** (two processors on one board, each with its own pin solve, a declared link, two firmwares, two Renode machines on a virtual UART) is later. **v1 has one microcontroller family and no second processor**; a radio is refused by name and bench-tested | `docs/roadmap.md:911-914`; `:272`; `docs/architecture.md:693` | 2026-11-24, Scotty |
| R9 | **Path A** (`AET-WO-4411`): a certified radio module (ESP32-C3-WROOM-02-N4, U30) is a *part* on a declared serial port, its firmware named as not judged. It is not a second family | `docs/work-orders/AET-WO-4411.md:10`, `:39`; `AET-WO-4411.FEEDBACK.md:3` | 2026-11-24, Scotty |
| R10 | **`1219`'s one question ruled**, verbatim: "`1219`'s question is ruled: leave the two keys as they are." (`mcu.bor_level`, `mcu.core_supply`.) *Inference, not ruled text:* so they are not tagged at the epoch, and a second vendor's bump would be the place to tag them | **PR #335's body only**. The repository records only that it was ruled (`docs/roadmap.md:1735`); §7.1 `:1494` still reads "is Scotty's". See G6 | 2026-11-23, Scotty |
| R11 | The second-vendor **seam is not designed with no second chip held**; an audit instead | `docs/reviews/2026-11-21-grok.response.md` §2.5; `docs/reviews/2026-11-30-fable-audit.md:324` | 2026-11-22, architect |
| R12a | **The owner's direction for this audit:** "we've got to build in something into Aethelgard that begins making sure we aren't building everything around one set chip … Ethelgard itself needs to be able and capable of doing that"; "yes … start the audit". The audit proposes a chip boundary and a rule for new work, and builds neither | `docs/work-orders/AET-WO-5100.md:7`; kickoff | 2026-12-24, Scotty |
| R12b | `AET-WO-4600` holds the MCU fixed as ruled scope: "a second MCU. `RUL-08` anchors one; more families are 'later, not yet a phase'" | `docs/work-orders/AET-WO-4600.md:43` | 2026-11-19, architect |
| R12 | A second family **earlier**: partly taken, "the read-only audit now, the family on its trigger". That audit is this work order | `docs/reviews/2026-11-29-grok.response.md:24`; `docs/roadmap.md:916-922`. (The only December review, `2026-12-14-cx.md`, says nothing on families: `rg -i 'famil\|vendor\|rp2350\|H7'`) | 2026-11-29/30, architect |
| R13 | `1219` F2 (the coupling outside the IR is total: `pin_table` knows `STM32H753ZITx` alone; `hwdef` refuses any series but `STM32H7xx`; the twin runs Renode's STM32H753 platform) is fixed **with the second vendor, not before** | `docs/roadmap.md:1353` | 2026-11-22, architect |
| R14 | **The schema epoch:** once `4500` settles Sentinel-02's shape, that version is the P4 baseline and later additions are additive. An optional key is allowed only when leaving it out makes the engine stricter | `docs/roadmap.md:836`; `docs/reviews/2026-11-21-grok.response.md:17` | 2026-11-17, Scotty; 2026-11-22, architect |
| R15 | Tviburi: the H7 is the first family; others arrive by Tviburi Phase 5 "as a register-truth layer per vendor rather than a new emulator"; each family is held to Tviburi's invariants 1–8 in full | Tviburi `docs/northstar.md:44-53`, failure mode `:89` | 2026-11-24, Scotty's merge |
| R16 | Tviburi `RUL-16`: the refusal table is **generated data keyed by the vendor's register names** (SVD or equivalent), not hand-written code, for what a cross-vendor twin needs | Tviburi `docs/architecture.md:117` | 2026-11-23, Scotty's merge (#7, `92ff304`) |
| R17 | Tviburi Phase 5's trigger: a target Renode cannot host is scheduled (RP2350 among them), so **scheduling the RP2350 starts Tviburi's Phase 5**. Whether it needs its own repository is decided then | Tviburi `docs/roadmap.md:266`, `:272-281` | 2026-11-23/24, Scotty |

## 2. Findings (measured or read at source)

| # | What | Source | Date |
|---|---|---|---|
| F1 | **`1219`, the IR audit:** 1,433 entries. Keys V 291 · N 8 · S 13 (93 % V); refusal kinds V 248 · N 11 · S 33 (85 % V); H source items S 33 of 174; T fields S 68 of 265; 3 of 4 held tables S. 37 solver and judge functions carry ST vocabulary in literals, **listed, not classed** (its RULES amendment 2) | `docs/work-orders/AET-WO-1219.FEEDBACK.md:16-27`; `spike/1219/COUNT.md`; `spike/1219/RULES.md` §6 | 2026-11-22 |
| F2 | `1219`: the 13 S keys (`mcu.bor_level`, `core_supply`/`.mode`, `foreign_clock.vos`/`.vos.value`/`.usarts`, the APB timer clocks, the I2C/SPI/serial `peripheral` keys, `acknowledge_unwitnessed[].register`/`.fields`). The instance-to-clock mapping is code (`solve.rs:962`, `:1034`; `serial.rs:201`) | `AET-WO-1219.FEEDBACK.md:21-24`, `:202-207` | 2026-11-22 |
| F3 | `1219`'s class rule (V/N/S/D, tie-breaks a–g, amendments 1–4). Its F3: a second audit should start from RULES §6, not §2 alone | `spike/1219/RULES.md`; `AET-WO-1219.FEEDBACK.md:285-290` | 2026-11-22 |
| F4 | `1219`: **no RP2350 datasheet on Furnace** (227 PDFs byte-scanned with a positive control; nothing fetched). All 227 RP2350 cells "not held" | `spike/1219/RP2350.md` | 2026-11-22 |
| F5 | `aethelgard-svd-hal::pin_table("STM32F407VGTx")` refuses with `UnknownPart` by design (a test the WO ordered) | `docs/work-orders/AET-WO-1101.md:137` | 2026-11-07 |
| F6 | The pin table comes from ST's BSD-3 `STM32_open_pin_data` (`mcu/STM32H753ZITx.xml`); CMSIS-SVD has no package element | `docs/architecture.md:49`, `:160-164` | 2026-11-07 |
| F7 | Renode 1.17.0 ships no RP2040/RP2350/ESP32 platform (changelog read in full); `hilt` 0.2.0 has a built-in `rp2040()` with its own `.repl` | `docs/architecture.md:28`, `:62`, `:64` | 2026-10-19 |
| F8 | The twin emits the `.repl` from a `SolvedTopology`, including Renode's `stm32h753.repl` and adding only the SPI instances Renode lacks | `docs/architecture.md:292` | 2026-11-08 |
| F9 | ArduPilot's `MCU STM32H7xx STM32H753xx` line; `hwdef` takes the series and table name as an MCU-row column (`ardupilot_mcu`) | `AET-WO-4400.FEEDBACK.md:206`, `:216`; `AET-WO-4400b.FEEDBACK.md:95`, `:245` | 2026-11-15; 2026-11-17 |
| F10 | **Tviburi chip research:** 19 targets ranked by "new failure class per unit of Renode work". nRF52840 official, hand-written platform (#2); STM32F405/F407 via `stm32f4.repl` (#3, "few new" classes); RP2350 #16, "nothing anywhere" (Scotty's R5 ranks it first regardless). Renode facts read from master `c38ac3b`, **not** the pinned 1.17.0 tag | Tviburi `docs/reviews/2026-11-23-chip-families-research.md:15-39`, `:43`, `:75` | 2026-11-23 |
| F11 | Tviburi is an overlay on Renode's STM32H7 platform; its guards subclass H7 models (`STM32H7_SPI`, `STM32H7_RCC`) | Tviburi `docs/architecture.md:11`, `:38`, `:60-61`, `:85` | 2026-11-23 and earlier |
| F12 | Farfield says nothing about other MCU or radio families. Its only chip is the ESP32-C3 module of `AET-WO-4411` | Farfield `origin/main` `97f706e`, `rg -i` over `docs/` and `README.md` | 2026-12-24 |

## 3. Leans (not ruled)

| # | What | Source |
|---|---|---|
| L1 | Tviburi research: split a chipset-agnostic "register-truth layer" out when the first Renode-absent target is scheduled. (Partly adopted by R17 as the trigger; the repo question is deferred) | Tviburi research `:83-89` |
| L2 | Roadmap: a second vendor with an official Renode platform (nRF52840, i.MX RT1062) is the cheaper first test of the IR's neutrality; "`1219`'s audit decides". **Superseded by R5** (RP2350 next) | `docs/roadmap.md:783` |
| L3 | Roadmap: other STM32 families are cheaper, since ST's open pin data covers them and Renode models several | `docs/roadmap.md:887` |
| L4 | `1219`'s own tagging proposal (`mcu.family.stm32h7 { bor_level, core_supply }`, externally tagged like `mcu.hse`). **Ruled against for the epoch by R10**; it stands as the shape for the second vendor's bump | `AET-WO-1219.FEEDBACK.md:213-223` |
| L5 | ArduPilot has no RP2350 port "as far as the architect knows (*unverified*)", so an RP2350 firmware is the generated crate or the user's own | `docs/roadmap.md:901` |

## 4. Research gaps

What the audit needs that is not held. Searched on Furnace 2026-12-24: `find / -xdev` for `*rp2350*`, `*nrf52840*`, `*rp2040*`, `*stm32f4*`, `rm0090*`; `~/.cache/aet-ds/` listed.

| # | Gap | Held instead | Blocks |
|---|---|---|---|
| G1 | **RP2350 datasheet** (Raspberry Pi Ltd) | Nothing. RP2040 material only: KiCad demo symbols and the ChibiOS `RT-RP2040-PICO` demo in the ArduPilot image | **The RP2350 column only.** Every cell reads "not held", as in `1219` |
| G2 | **nRF52840 product specification** (Nordic) | Renode's `platforms/cpus/nrf52840.repl` and `boards/nrf52840dk_nrf52840.repl`, with `NRF52840_GPIO.robot`, in the pinned tools image's layers | **Electrical, pin and clock cells of the second-family column.** Twin cells can be answered from the held `.repl` |
| G3 | **STM32F405 RM0090 and DS8626** (ST); its `STM32_open_pin_data` XML is not vendored (only `STM32H753ZITx`) | Renode `platforms/cpus/stm32f4.repl` and the F4-Discovery boards; ArduPilot `hwdef/scripts/STM32F405xx.py` and `STM32F407xx.py` and `common/stm32f47_mcuconf.h`; ChibiOS's STM32F4xx port | Every F405 cell **except** twin cells (from `stm32f4.repl`) and hwdef/ChibiOS cells (from ArduPilot's own tables). ArduPilot's `STM32F405xx.py` is ArduPilot's table, not ST's pin data, so solver and pin-table cells read "not held" (the same ground on which `1219` refused a KiCad symbol) |
| G4 | **Which image layer is the pinned one.** The Renode and ArduPilot files in G2/G3 sit in several container layers; they count as held only once read from the layer the pinned image (`container/IMAGE`, `container/ARDUPILOT-IMAGE`) resolves to, with sha256 | — | Nothing yet: checked before the first cell cites one |
| G5 | Whether ArduPilot has an RP2350 or nRF52840 board port (L5 is unverified) | The pinned ArduPilot tree in the image | One cell (the hwdef row's RP2350/nRF answer); answerable by `rg` over the held tree, not the web |
| G6 | **R10 is recorded only in a PR body**, against `docs/process.md` §3 and §7. Roadmap §7.1 `:1494` still says the question "is Scotty's" | — | Nothing in the audit. A process finding for FEEDBACK; the architect's docs PR fixes the row |

**Nothing is fetched.** No gap blocks the whole audit: G1 empties one column, as in `1219`; G2 and G3 thin the second-family columns to what Renode, ArduPilot and ChibiOS hold. A datasheet fetch (G1, G2, G3) is the owner's or the architect's call, posted on the bus first, never done here.

## 5. What the audit takes from this

- **R11 against this work order.** R11 says no seam is designed with no second chip held; R12a orders a boundary proposal with the RP2350 still not held. The audit meets both by deriving the boundary only from where the (A) places sit on the H7 side (`1219`'s "judged from ST's side alone"), never from a guess at the RP2350. The tension goes to the stop as a question.
- **Builds on, never re-decides:** R1 and R5 (the RP2350 is the first column), R3/R4 (`INV-08` is the cost axis), R8/R9 (a second processor and a radio module are out of the boundary's v1), R10 and R14 (the two `mcu` keys stay), R13 (no fix before the second vendor: this work order proposes, builds nothing), R16 (Tviburi's refusal table is data keyed by register names, the shape a twin boundary should meet).
- **Second-family column:** the nRF52840 (R5's first after the RP2350, and a different vendor), with the STM32F405 named only where a held file answers it as a same-vendor control.
- **Reuses** `1219`'s RULES §2 and §6 (F3), adding class (A).
