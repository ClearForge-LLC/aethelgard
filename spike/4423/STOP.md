# AET-WO-4423 (1): design and staging. STOPPED for the ruling

2026-12-14, base `main` `a4ff70a5`. Predictions: `PREDICTIONS.md`, `PREDICTIONS-2.md`. Measurements and scores: `RESULTS.md`, with evidence in `out/`.

**In short:**
- BOUNDS-S03's specification goes onto `main` as it is: **no version bump**, the board `b650df4d…` reproduced exactly, both drop limits passing (70.400 / 110 and 88.089 / 145 mV), joins 1, `check drc` clean.
- With it, `verify` passes every gate (1,032 s on Furnace).
- `--fab-out` is still refused by readiness, naming U30 and U31.B. Clearing that refusal is the bound monitor's copper (an engine change in four places) and then U31.B's credit.
- F20/F24 and F9 need no build. F39 needs none either: `BuckPourShort` after routing is enough, measured.
- The GH share can be declared today, but nothing judges it. Its values are a ruling.
- **Two stop items** (§4): the TXU0304 wording is held nowhere I can find, and U30's EN current is held at 25 °C only.

## 1. The table

The "change" column answers board (B), engine (E) or both. Every specification field named exists at specification 37 unless the column says otherwise.

| Item | Change | Predicted result | Stage |
|---|---|---|---|
| **The board** (split, R70 the tie, J5–J8 on `GND_PWR`, L-V1 `fanout_max_um` 1500 on `VDD_3V3`, L-RF2 the `SUPPLY_RF` class necked at U31, R91 the 0603) | **B.** Four keys differ from `main`: J5–J8's ground pins, `power.ground_split`, `VDD_3V3`'s `fanout_max_um`, the `SUPPLY_RF` class. R91 is already the 0603 on `main`. **No version bump** | measured (M2): board `b650df4d…`, 98.40 × 99.55 mm; `check drc` 0; `extract` 0 with `VDD_3V3` 70,400 µV / 110 mV and `VDD_3V3_RF` 88,089 µV / 145 mV; joins 1 (R70); U10's pour 1,589 / 1,913 / 1,758 mm² against 1,500. M7: `verify` passes every gate. Breaks 9 tier-1 targets (30 tests) and at least `board_tier2`'s S03 test, all of which pin today's board (T1) | **A1** |
| **Split ports' grounds** (F20, F24) | **B, none further.** Each GH port has one ground pin. The g2 rule (`schematic.rs:2121`) puts both `MP` pads on the port's ground net. Footprints: J5, J6, J7 `JST_GH_SM06B-GHS-TB_1x06-1MP_P1.25mm_Horizontal`; J8 `JST_GH_SM04B-GHS-TB_1x04-1MP_P1.25mm_Horizontal` (KiCad 10.0.7 library, in the pinned image). Each has two `MP` pads | measured (M2b): J5–J7 pin 6 + `MP` × 2, and J8 pin 4 + `MP` × 2, on `GND_PWR`; none on `GND`. R70 is the only part on both nets. A tier-1 assertion on the read board's pads keeps it so | **A1** (the assertion) |
| **Monitor copper (a): U32 placed by U30** | **E** (placer, `pcb.rs`). Today U32 is a plain IC with only its bypass anchored to it (`MONITOR_BYPASS_RULE`, 2 mm), and U30 sits in `radio_group` at the corner. Proposed: anchor U32 and its bypass to the bound device's supply pin, applied only where `monitor_bound` is declared (no other board moves). No specification key | the planted board places U32 within the tap's reach of U30.1/U30.9. Sentinel-03 does not move until A6 | **A2** |
| **Monitor copper (b): the pour keep-out** | **E** (pours and the reader). A keep-out rule area on F.Cu and B.Cu around U32, its bypass and the tap, written by the emitter. The reader today refuses a zone it does not expect (`PlanesDisagree`), so it must admit this keep-out | M3 shows why: U32.1's ground piece reaches `GND`'s fill on B.Cu, F.Cu and In1.Cu, and 99 other pads | **A3** |
| **Monitor copper (c): the router's two tap branches** | **E** (router). A dedicated trace from U30.1 to U32.3 (rail) and from U30.9 to U32.1 (ground), each carrying no other pad. `route::check` and connectivity must accept a net whose sense branch joins the rest only at the device's pad. The router has no sense/Kelvin mechanism today | M3's rail piece (12 other pads) and ground piece both become the tap alone | **A4** (the largest; may need a further split, see §2) |
| **Monitor copper (d): `tap.rs` reads keep-outs** | **E** (`aethelgard_eda::tap`). Today any same-net zone on a layer counts as joining everything on it. A keep-out must cut that. **Single-threaded**: it decides a credit | the planted board's tap is credited on both sides; `monitor_tap_tier1`'s refusals still refuse | **A5** |
| **Monitor copper (e): Sentinel-03 binds U30** | **B.** `monitor_bound: true` on U30's enable (spec 34 field) | `extract` credits U30 as `Conditional(monitor_tap_judged:U30)`. Readiness still refuses for U31.B alone | **A6** |
| **U31.B's credit** (4416 F5, Q6) | **E** (readiness + `extract`). A drop-bounded credit: U32 senses at U30.1 through the tap; `extract` bounds the drop from there to U31.14; U31.B passes when U30.1's minimum less that bound clears U31.B's held minimum of 1,080 mV (`power-parts.json` L1273). Derived, no new key | passes by a wide margin (the rail is about 3.2 V at U30.1 against 1.08 V). With it readiness passes and `--fab-out` writes the package for the first time | **A7** |
| **Supervisor window at U32's pin** (4416 F4, F6) | **E** (`extract`, beside `supervisor.rs`'s declared check, which stays). `rail_minimum` (`supervisor.rs:820`) is 3,303 − 145 = 3,158 mV against U32's 3,157 mV rising threshold: 1 mV. With the tap, U32's pin is U30.1 less the tap's residual (U32's supply current through the tap's copper, bounded from the read board), so the residual comes out of that 1 mV | the residual is in the µV range (predicted ≤ 10 µV), so the window holds, now judged at the pin. U30's EN current (50 nA, `radio-parts.json:44`) is held at 25 °C only: a named condition, or a stop (§4) | **A8** |
| **U30's window at both ends** (4413 G1) | **none proposed.** The top is U13's set point: 3,589 mV against U30's 3,600 mV absolute maximum (R30 100 k / R31 41.2 k, `power.rs:1743-1760`). The tap moves the bottom (A8), not the top | G1 stays named, restated with the tap. Lowering it is a divider change (B) and a ruling | — (FEEDBACK) |
| **GH ports' share** (F39 3) | **E + B.** Engine: the GH rows in `connectors.rs` (L104–134) gain the contact rating from eGH p. 1 ("Current rating: 1.0 A AC/DC (AWG #26)"), and a judge refuses a load referenced to a GH port above it. Because each port has **one ground pin**, the judge bounds the return contact too, not only the supply pin. The `MP` pads are not rated contacts and take no current credit. Board: `VDD_5V`'s 2,000 mA `loads[0]` split into loads referenced to J6, J7 and J8. The values are Scotty's: DS-009 states no share. A parts-table row, not a specification key: no specification bump | measured (G1): a 700 / 650 / 650 split validates and leaves the board and `extract` byte-identical, so it is judged nowhere today. With the judge, each share ≤ 1,000 mA passes, and the AWG #26 condition is carried as the rating's named condition | **A9** |
| **Strip sizing** (F39 1) | **none.** `BuckPourShort` after routing is enough | measured (E1, M5): the optimistic pre-route estimate for s024l's U10 is F.Cu 1,915 / In1 2,043 / B 2,043 mm², all over 1,500. The routed untrimmed board is refused at 1,218 / 1,288 / 1,407 after 74 s. A pre-route refusal would let F39's case through, and widening by the estimate would under-widen by 37–41 % on F.Cu (routing took 788 mm² on s024l and 918 on S03). Making the estimate a gate needs a routing discount, which is a fitted number (the WO's "bound re-derived toward the answer"). s024l's trim stays named (F39 2) | — (FEEDBACK) |
| **F9 under the cap** | **none.** No rung refuses at `/EXT_SDA` on the adopted board | measured (M4): at each step, rungs 0–3 refuse at `/FLASH_CS` and rungs 4–7 route; rung 7 is chosen at step 1. The hang F9 named is gone. Four dead rungs per step cost threads, not wall time, since rungs run in parallel | — (FEEDBACK) |
| **`RUL-22`: one source for S03's expectations** | **CI + tests**, §3 | a hand-written expectation file read by CI and by a tier-1 test. The test also checks each pinned figure against the specification's own limits. No bless path | **A0** (today's numbers), then **A1** (flipped by hand) |
| **The hwdef fixtures' spec sha** (found in T1) | **tests.** `crates/aethelgard-hwdef/tests/fixtures/sentinel-03.*` name `bb01baaf…` = `main`'s file, and nothing compares them with it (`RESULTS.md`) | a drift test fails as soon as `examples/sentinel-03.json` moves, until the fixtures are regenerated with it | **A0** |
| **Keeping today's refusals alive** | **tests.** After A1 no committed board trips `supply_drop_over_limit` on S03, and a 1.0 mm cap reaches `Unroutable` at `/FLASH_CS`, not `FanoutUnmet` | `main`'s specification frozen as `crates/aethelgard-cli/tests/fixtures/sentinel-03-unsplit.json`. The tests that pin a refusal move to it, so the refusal cases still fail when they should | **A1** |
| **CI cost** | **CI** (`ci.yml`) | `bench-package-s03` today: 45.7 min (verify 38.8, `--fab-out` refused 4.7). Once readiness passes (A7), `--fab-out` re-runs every gate: about 80 min against the 90-minute limit. Its two steps become one `verify --fab-out`, judged from the one report, **no later than A7** | **A7** |

## 2. Staging proposal

Each stage is one PR, green alone. Every board other than Sentinel-03 stays byte-identical, by a hash list. The engine stages (A2–A5, A7–A9) are proven on the planted board (`ci/plant-s03-bound.py`'s binding, rebased onto the adopted specification) and on fixtures. Sentinel-03 itself moves only at A1, A6 and A9, which change specification bytes. Line counts are non-test source, then tests, and are estimates.

| Stage | What | Moves | Lines (src + tests) |
|---|---|---|---|
| **A0** | `RUL-22` on today's board: the expectation file (§3), both s03 CI jobs read it, the tier-1 drift test, and the hwdef fixtures' sha test | nothing | ~80 + ~150 |
| **A1** | Adoption: `examples/sentinel-03.json` takes BOUNDS-S03's four keys. The expectation file is edited by hand to the new figures. The hwdef fixtures are regenerated. The 9 tier-1 targets and `board_tier2` are rebased, or moved to `sentinel-03-unsplit.json` where they pin a refusal (`fanout_tier1`'s 1.0 mm case, `supply_tier1`'s fail case, `board_tier2`'s drop-limit test). Add the port-pad assertion. `bench-package-s03-bound`'s plant is rebased (its kinds become `monitor_untapped` × 2, **predicted, not measured**: M3 ran U30 only) | S03's bytes | ~40 json + ~350 (rebases) |
| **A2** | U32 placed by its bound device | the planted board only | ~120 + ~120 |
| **A3** | The pour keep-out, its writer and the reader's admission | the planted board only | ~200 + ~150 |
| **A4** | The two tap branches in the router, with `route::check` and connectivity. If it exceeds about 600 lines, split it into A4a (the rail branch and the check) and A4b (the ground branch) | the planted board only | ~350 + ~200 |
| **A5** | `tap.rs` reads keep-outs. Single-threaded | none (a reader) | ~80 + ~120 |
| **A6** | Sentinel-03 binds U30. U30 is credited; readiness still names U31.B. The expectation file is edited by hand | S03's bytes | ~5 json + ~60 |
| **A7** | U31.B's drop-bounded credit. Readiness passes. `bench-package-s03`'s steps merge into one | S03's package, written for the first time | ~150 + ~150 (+ ~60 CI) |
| **A8** | The supervisor window at U32's pin, with the tap's residual; U30's EN current as a named condition (or as the §4 ruling says) | none (a judge) | ~120 + ~120 |
| **A9** | The GH contact rating and its judge, then S03's share (values ruled) | S03's specification bytes; its board is predicted unchanged (G1) | ~120 + ~150 |

**Order and dependencies:**
- A0 → A1 → A2…A5 (any order between A2 and A4; A5 after A3) → A6 → A7 → A8.
- A9 is independent after A1.
- A7 needs A6, because U31.B's credit hangs off the tap at U30.1.

**Rejected alternatives:**
- One monitor-copper stage, the predicted 400–600 lines: measured, it touches four subsystems.
- Pulling U32 into `radio_group`: it reorders that group's placement for every radio board.

## 3. `RUL-22`: one source for Sentinel-03's expectations

**The source** is `ci/expect/sentinel-03.json`, written and changed by hand only. It holds:
- the per-net drop bounds in µV, which are exact and pinned;
- the verdict of each gate;
- joins 1;
- the board's outline;
- readiness's refusal ids (U30 and U31.B until A7).

**Its readers:**
- **CI.** `ci.yml` L748–777 and L680–711 load the file instead of inline literals.
- **A tier-1 test.** It emits Sentinel-03 once (about 46 s debug on Furnace), runs `extract` and compares the result with the file field by field.

**What makes it not re-blessable:**
- **An independent derivation.** The same test also checks every pinned drop against the specification's own `drop_limits` and every pass/fail against them. It reads the limits from `examples/sentinel-03.json`, not from the file. A hand-edited figure over its limit, or a verdict that disagrees with the limit, fails whatever the board does.
- **No bless path.** No script, environment variable or flag writes the file, and the test's failure message names the difference without printing a replacement block.
- **Every change is a reviewed diff.** Each move of the numbers (A1, A6, A7) is a hand edit in its PR. `ci/docs-tests.tsv` routes the file to that test target, so editing it runs the test.

**Named common-mode inputs.** CI's `verify` and the tier-1 test use the same engine and the same KiCad, so a bug that moves both identically passes the equality. The spec-limit check is the part that does not share that mode.

**The hwdef fixtures.** A test that solves `examples/sentinel-03.json` and compares the result with `sentinel-03.topology.json` covers them. Sentinel-03 joins `hwdef_tier1.rs`'s `BOARDS`, so a stale fixture fails as Sentinel-01's would.

## 4. Stop items

1. **The TXU0304 wording is held nowhere I can find.** The only reference to it is `docs/work-orders/AET-WO-4415.md` L53: "Sentinel-03's board change (the board follow-up does that, with the TXU0304 wording)". I searched PRs #414, #417 and #426, the bus, `docs/`, `spike/`, `fab/` and every FEEDBACK. The candidates, quoted:
   - **(a)** `spike/4413/survey-ground.md` L282 (§5): "**U31 (TXU0304).** It has one GND, so both its sides, and U30 and U13 with them, must stay on logic `GND`. No translator reference crosses the split; I recommend it stays that way." The adopted board keeps it so: U31 has no pad on `GND_PWR` (M2b; R70 is the only part on both).
   - **(b)** `fab/sentinel-03/BENCH.md` B-9's source line: "U31: VT+ and VT- are inferred, not stated: TI TXU0304 datasheet SCES935A A (November 2021), p. 7, 7.5 VT+ data inputs, VCCI 3 V … an inference; a bench row (RUL-20 (3)) …". `fab/` is outside this fence.
   - **(c)** roadmap L295 (the `1310` correction): "the work order said the sub-grid pad was the TXU0304's; the spike measured it as the ICM-20948's". This is older, and probably not it.

   **Asked:** which text is "the TXU0304 wording", and where should it land: a condition, a comment, or FEEDBACK?
2. **U30's EN current over temperature.** A8's residual and F6 rest on 50 nA, which `radio-parts.json:44` holds at 25 °C only. **Asked:** carry it as a named condition, or hold a figure over temperature first?
3. **Not a stop: eGH is held, but outside `~/.cache/aet-held/`.** It is at `~/.cache/aet-4300f/ds/eGH.pdf`, sha256 = `JST_GH_SHA256`, p. 1 "Current rating: 1.0 A AC/DC (AWG #26)". A9 cites it there unless it is moved.

## 5. Rulings asked

- **R1:** the staging (§2) and its order.
- **R2:** `RUL-22` as in §3, the file's path and its routing.
- **R3:** the GH share's values for J6, J7 and J8 (G1's 700 / 650 / 650 was a trial, not a proposal), and whether the return contact's bound is judged as described.
- **R4:** F9, F39 (1) and G1 to FEEDBACK with no build.
- **R5:** the two stop items (§4).
- **R6:** `bench-package-s03-bound`'s purpose after A6, when the board binds U30 itself. Keep only the planted U33 for U31.B, or retire it into a tier-1 test.

## 6. Cost

- **Sentinel-03's emit**, debug, in the image on Furnace:
  - `main` 72 s;
  - adopted 46 s (36 % shorter);
  - adopted + bound 47 s;
  - s024l 16 s trimmed, 74 s to its refusal untrimmed.
- **`verify`** on the adopted specification: 1,032 s on Furnace. On `main`, CI took 38.8 min. Furnace runs about 2.1× faster than the runner, so the adopted board is predicted at about 36 min in CI.
- **CI today** (run 48222605661, `54b1c1a0`):
  - `bench-package-s03` 45.7 min (verify 38.8, `--fab-out` refused 4.7);
  - `bench-package-s03-bound` 38.7 min (main step 36.3);
  - both have 90-minute limits.
- **After A7** (predicted): `bench-package-s03` as one `verify --fab-out` step, about 40 min. Kept as two steps it would be about 80 min.
- **The tier-1 drift test (A0):** one S03 emit and extract, about 1 min debug on Furnace. CI's shard plan weights it by the REFIT RULE.

## 7. Disk (Furnace ledger)

- **Freed** (kickoff housekeeping):
  - `/scratch/forge/aet-4415-probe` 469 M;
  - `/scratch/forge/aet-4415-main` 468 M;
  - `/scratch/forge/aethelgard-4415h` 79 M;
  - `~/aethelgard-4415` 77 M: this session's working directory, so it is removed last, after the stop note; the bus note says whether it was.
- **Held by this work order:**
  - `/scratch/forge/aethelgard-4423` 1.6 G (the worktree and its target);
  - `/scratch/forge/aet-4423-cache` 206 M (the image kit, the cargo home, the boards and logs);
  - `/scratch/forge/aet-4423-probe` 3.0 G (the F9 probe tree: `a4ff70a5` plus one `eprintln` per rung, never committed);
  - `/scratch/forge/aet-4423-t1` 5.7 G (T1's tree with the adopted specification swapped in).

  The probe and T1 trees are pruned when the ruling lands.
- **Not named by the kickoff, left as is:** `/scratch/forge/aet-4415-cache` 2.3 G.
