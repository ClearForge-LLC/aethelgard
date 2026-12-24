# AET-WO-4424 (1): predictions (written 2026-12-24, before any measurement)

**Base:** `main` `11f5e5d2`. Its engine source equals `AET-WO-4423` stage B's final (`4e4596bf`). `git diff 4e4596bf 11f5e5d2 -- crates ci examples .github` touches only two test helpers (`tests/common/rename.rs`, `outline_tier1.rs`). So stage B's planted board (`m/b-p-final`, `/scratch/forge/aet-4423-cache/m/`) is `main`'s, and its figures are the baseline here, quoted from `4423` FEEDBACK §B, not re-run:
- emit 55 s;
- `extract` 1: `monitor_untapped` × 2, rail only;
- U32's window: rail half 46,733 µV, ground half 44,106 µV, bottom 3,212,346 µV, margin 55.3 mV over 3,157 mV;
- U10's pour F/B/In1: 1,532 / 1,707 / 1,848 mm² (F.Cu margin 32 mm²);
- `check fill --expect`: 142 islands, contact lost at exactly U32.1 and U33.1.

**Read before predicting** (code, not run):
- **`tap::judge` refuses a side whose monitor pin is not on the rail's net, by name** ("`U32.3` is on `X`, not `VDD_3V3_RF`"). So with a separate sense net, today's engine refuses U30's rail side by that message, whatever the copper. Every separate-net option needs a new tap rule.
- **A held 0 Ω jumper row exists.** `CRCW0402_Z_0` is held at ≤ 20 mΩ and 1.5 A (VISHAY_20035 p. 2). The ground split's tie R70 already joins two nets (`GND`, `GND_PWR`) through it, and `supply::Split` reads that join from the board, never from the declaration. No new parts row is needed for (b).
- **The geometry is from A4a** (architect.md 2026-12-17T01:20Z–01:31Z):
  - U30.1 is 1.5 × 0.9 mm, SMD, with no via in pad, at x 119.54–121.04 and y 32.85–33.75.
  - The board's top edge (y 32.2) is the antenna edge (`radio_corner`, ruled D2).
  - Pad 2 is 0.6 mm below U30.1, and the inner end lies in the module's pad field.
  - The 1 mm `SUPPLY_RF` rail enters the 0.9 mm left face with copper from y 33.125.
  - Copper must stand ≥ 0.5 mm from the edge (y ≥ 32.7).
- **Every committed specification's `board.rules.clearance_um` is 200** (39 of 39, read). So F50 2's refusal at ≥ 500 µm moves no board.

## The one fact every option meets

U30.1 has one entry face, and the 1 mm rail fills it. **Copper of any other net cannot touch U30.1** (a short). **Copper of the rail cannot be narrower than 1 mm** (the class rule, A4a (a) rejected). So:

1. **No option joins a separate sense net *inside* U30.1.** The join is a part's pad J.1 on the rail, outside U30.1. The rail's copper between J.1 and U30.1 (the *leg*) carries U30's current. The monitor sees V(J.1), which is *higher* than V(U30.1) by that leg's drop: the adverse direction for a supervisor.
2. **So a separate-net credit is drop-bounded, not Kelvin.** It is a credit only if the window charges U30's current times the leg's bound, read from the copper. "At U30.1" is then defined by the copper: the leg holds no pad but J.1 and U30.1, and no fill. A join whose leg holds another pad, or a fill, is "a join off U30.1", refused by name.

## (a) A net-tie footprint, without `net_tie_pad_groups`

3. **KiCad 10.0.7's DRC, on a minimal board:** a footprint whose copper joins a pad on net A to a pad on net B, with no waiver token, reports at least one `shorting_items` and at least one `clearance` finding for the tie's own copper. `check drc` exits 1. With the token, those findings are gone (as `adversarial_1300` measured the token waiving more).
4. **So (a) needs a waiver** (§7's flag-and-stop condition): either KiCad's token, which `board::prepare` refuses (`BoardWaiver`, unchanged), or an engine rule accepting a named short, which is the same thing in another place. **Not proposed.** Its copper geometry is otherwise (b)'s, with no BOM line.

## (b) A 0 Ω part at U30.1 (`CRCW0402_Z_0`)

5. **Specification:** one optional key on a rail monitor, naming the join part (reference, held part), under `RUL-14`'s 2026-11-17 terms.
   - Absent: the monitor's pin stays on the rail and the rail side is refused by name, as today. That is the conservative case.
   - No version bump, by the precedent of the IR README's "added at version 16 with no bump" line and `power.port_budgets` (`4423` F49).
   - The sense net's name is derived from the rail, not declared.
6. **Schematic and BOM:** +1 part (J, the 0402 jumper), +1 net (the sense net, default class, 0.2 mm). U32.3 and C95.1 move to the sense net. The BOM gains one line. `check erc` passes.
7. **Placement:** J is anchored beside U30.1, on the rail's entry side (left of x 119.54, below the edge rule).
   - It fits, and the emit passes. The leg J.1 → U30.1 is ≤ 3 mm of 1 mm copper.
   - Its bound is ≤ 2 mΩ, so U30's 506 mA drops ≤ 1 mV over it.
   - J's 20 mΩ carries only U32's 1 mA: ≤ 20 µV.
8. **The probe board** (planted, U30 bound, today's `tap.rs`):
   - emit 0;
   - `check drc` 0 (no short, no clearance finding);
   - the sense route U32.3 → C95.1 → J.2 is 60–90 mm, F.Cu and B.Cu, with vias (not a filled net, so A4b's no-via rule does not apply);
   - `extract` 1, with U30's rail side refused by the off-net message of the second bullet in "Read before predicting", and U30's ground side still credited.
9. **A8's window on the probe board:** its rail half cannot bound the monitor through a pin that is off the domain's net. Predicted: the rail half is refused by name, or `extract` errs. Either way it is an engine change, not a board one.
   - **With the engine change:** the rail half charges U30's current over the leg, plus U32's 1 mA over J and the sense copper. U32's margin stays within 2 mV of 55.3 mV.
10. **Fill and pours:**
    - The sense net is foreign copper to the `GND` fill. So it needs no A3 keep-out: a rail `Sense` draws none.
    - Islands stay within 142 ± 12. The pad contacts lost stay exactly U32.1 and U33.1.
    - U10's F.Cu stays 1,532 ± 40 mm². A route across U10's region could tip it into `BuckPourShort` (F27's fragility). If the probe meets that, it is a measured stop item, not tuned.
11. **Other nets moved:** 5–12, as A4a's rail probe moved 9.
12. **Emit time:** 55 ± 10 s.

## (c) A placement change giving U30.1 a second face, on the same net

13. **No placement within the ruled rules gives a second face:**
    - **The top face:** 0.65 mm below the antenna edge. The edge rule leaves 0.15 mm, and a `SUPPLY_RF` track needs 1 mm plus the edge's 0.5 mm. So U30 would have to sit ≥ 0.85 mm lower against the edge, which puts its antenna area on the board. D2 (antenna wholly off the board, HDG-C3 position 3) forbids that.
    - **The bottom face:** 0.6 mm to pad 2, under a 1 mm track.
    - **The inner face:** lies under the module.
14. **What would move:** U30 and its anchored group (`radio_group`), and with them the outline's top edge (`radio_corner` sets it on the antenna edge). So (c) is a D2 ruling change, not a placement change. **Not proposed.** If it were taken, the branch would be a 1 mm `SUPPLY_RF` track for about 80 mm, and the U10 margin (32 mm²) is the first casualty.

## A6 and A7 (under (b))

15. **A6:** Sentinel-03 sets `monitor_bound` on U30's enable and declares the join.
    - Its board bytes move: the ground branch, its keep-out, J and the sense net.
    - `extract` credits U30 as `Conditional(monitor_tap_judged:U30)`, both sides.
    - Readiness still refuses for U31.B alone.
    - `check drc` 0; inside 100 × 100 mm.
    - Both drop limits still pass (70.400 / 110 and 88.089 / 145 mV, each ± 5 mV).
16. **A7:** U31.B's drop-bounded credit.
    - U31.14 is reached from the rail. Its bound from J.1 (the sense point) times the rail's load passes U31.B's held 1,080 mV minimum by > 1.5 V.
    - Readiness passes, and `verify --fab-out` writes the package for the first time.
    - `bench-package-s03`'s two steps become one. It runs about 40 min in CI against the 90-minute limit.
17. **The planted job:** R6 kept it "through A7, since it is A2–A5's proof surface". At the end of A7, the real board carries the binding, so the planted U33 proves only the second-monitor path. That is a ruling item.

## §1 item 3, carried

18. **F50 2:** a clearance ≥ `THERMAL_GAP_NM` (0.5 mm) is refused by `validate`, by name.
    - The constant moves to `aethelgard-ir`, with `aethelgard-eda` reading it from there: one source.
    - No committed board moves (all at 200 µm).
    - The refusal's mutant dies.
    - `tap.rs`'s guard at P then becomes unreachable past `validate`, and is labelled so (F31's pattern), not removed.
19. **F50 3:** an `extract` test pins each window on the bound board. Today's figures, before any build:
    - U32 rail half 46,733 µV, ground half 44,106 µV, bottom 3,212,346 µV, verdict pass, two conditions;
    - U33 47,182 / 45,472 / 3,210,531.
    - They move with U30's rail side in stage 1, by hand.
20. **Reduction 5:** `unwrap_or_default` on `sense::areas` is unreachable past the reader, and is labelled `unreachable: …` with the reader's guarantee.

## Cost

21. **Lines:**
    - stage 1 (key, schematic, placement, router sense net, tap rule, window, F50 2/3, reduction 5): 900–1,400 source plus tests;
    - stage 2 (A6, A7, CI): 400–800.
    - Both under 2,500.
22. **Sentinel-03's emit:** 50–65 s, bound and with J (`main` 47 s unbound).
23. **Recommendation, predicted: (b),** in two stages: the engine (1), then the board and A7 (2).
