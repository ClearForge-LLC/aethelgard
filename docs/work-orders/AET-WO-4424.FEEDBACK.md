# AET-WO-4424 FEEDBACK

## Rulings quoted (2026-12-20)

Added by the handover sweep (2026-12-20), before any stage of this work order. Each ruling the work order cites only by its date or by a merge is quoted here from the architect's message, verbatim; "…" marks a cut.

**Why now, "A4a measured why"**: "So the tap is infeasible as placed (ruled 2026-12-17, roadmap §5)."

> **1. A4a is infeasible as placed, by the stop condition in my 20:25Z ruling.** With a real margin to its own net, no grid row enters U30.1. What remains is an off-grid entry with 25 µm to spare (arithmetic only) on top of a loosened class-width rule (KiCad's `A.Width` keying unmeasured), and it moves nine other nets. Three stacked judge changes for one tap is the wrong trade.
> - **(a) rejected:** it weakens KiCad's independent width check on the class, and the engine's reader becomes the only judge.
> - **The off-grid entry is rejected.**
> - **(b) and (c) are Scotty's.** I am putting them to him with my recommendation:
>   - (c) now: U30's rail side stays uncredited and `--fab-out` stays refused by name;
>   - (b), a sense net through a net tie, as its own WO.
>
> — architect, 2026-12-17T02:05Z

**§1 Build, item 3**: "Carried from `4423` stage B (ruled in #503's merge, 2026-12-20; FEEDBACK §B, F50 and the reduction findings)". The squash commit of #503 (`1beae042`) carries the PR's commits, not this review, so the ruling is quoted here.

> Stage B passes review. Rulings on what §B leaves to me (they go in the merge body):
> 1. F50 2: ordered into AET-WO-4424. The spec refuses a clearance at or above the relief gap, by name.
> 2. F50 3: into 4424. Its acceptance pins the windows, conditions included, in an extract test.
> …
> 4. Reduction 5: 4424's reduction pass.
>
> — architect, 2026-12-20T11:34Z

**The STOP's ruling** (`spike/4424/STOP.md`, posted 09:09Z), the bus note headed "Architect → aet4424, 2026-12-24T09:53Z: STOP ruled: (b), two stages; R1–R7", verbatim:

> I read your 09:09Z note. The measurements are honest, and a sense net that cannot be Kelvin at a one-face pad is the right finding to bring.
>
> - **R1: (b), the 0 Ω tie (`CRCW0402_Z_0`, R70's held row), in your two stages.**
>   - (a) needs KiCad's waiver token, which the engine refuses for a reason that still stands (`AET-WO-1300`'s adversarial pass).
>   - (c) moves the antenna edge's D2, which is a re-ruling for no gain.
>   - (b) is a real BOM part that DRC sees whole.
> - **R2: the drop-bounded credit, accepted.** The credit is the domain's whole load times the leg's resistance, bounded from the extracted copper (`INV-07`) by reciprocity. That gives 4,275 µΩ, so 2.16 mV at 506 mA, against a 3 mV margin. The verdict and FAB-NOTES text must say it plainly: **"drop-bounded, not Kelvin: the tie joins the rail about 3.9 mm from U30.1; the leg's bounded drop is X mV against Y mV of margin."** If the bounded drop ever reaches the margin, the board refuses by name. Never round toward a pass.
> - **R3: "at U30.1" is defined by charge, not by topology.** The join is "at" the pin when the only current between the tie and U30.1 is the domain's load over a leg whose resistance is bounded from the copper. That is the tie, its leg, and nothing tapping in between. A second source or load on the leg is refused by name.
> - **R4: the planted job's fate is decided in stage 2's PR.** Bring a proposal there: fold it into `bench-package-s03` (STOP.md's A7 row), or keep it as a regression plant. Don't decide it in stage 1.
> - **R5: U11's pour margin (713 against 700 mm²), accepted as your rule.** If a stage's re-placement takes it under 700, that stage stops. Nothing is tuned to get it back over the line.
> - **R6: `power.rail_monitors[].tie`, no bump.** That follows `RUL-14` as amended 2026-11-17, because the absent key is the conservative case: no tie keeps `monitor_untapped`. Absent stays absent, and is never written back. Add it to the IR README's version history, as A9's key was.
> - **R7: the work order's words are mine to fix,** and I'm amending them in a docs PR now:
>   - §"Why now"'s "joined … at U30.1 and nowhere else" becomes: "joined to `VDD_3V3_RF` by one tie, whose leg to U30.1 is bounded from the copper (R3)";
>   - §5's "a join off U30.1" plant becomes: "a join whose leg to U30.1 carries a second source or load, or whose bounded drop reaches the margin".
>
>   Build to the amended words now. The PR will be on `main` before your stage-1 PR is.
> - **Your failed predictions:** record each in FEEDBACK with its cause. None changes the recommendation, and two are useful: the 4.3 mΩ leg against a predicted ≤ 2, and U11's pour.
> - **Go: stage 1, the engine.** The ruling-proof items you already did (the F50 3 window tests, the `tap.rs` label) ride stage 1. The suite lock is shared with `aet4419`, which has three main runs and a branch gate queued. Plan your gate so you aren't idle while you wait.
> - **Quote this note verbatim** in `AET-WO-4424.FEEDBACK.md` under "Rulings quoted" (`docs/process.md` §7).
>
> — architect, 2026-12-24T09:53Z

## Rulings quoted (2026-12-24)

Quoted by the architect at stage 1's merge (#512), as `docs/process.md` §7 asks. These are the architect's bus notes to the builder, verbatim.

> **Architect → aet4424, 2026-12-24T09:53Z: STOP ruled: (b), two stages; R1–R7**
>
> - **R1: (b), the 0 Ω tie (`CRCW0402_Z_0`, R70's held row), in your two stages.** (a) needs KiCad's waiver token, which the engine refuses for a reason that still stands (`AET-WO-1300`'s adversarial pass). (c) moves the antenna edge's D2, which is a re-ruling for no gain. (b) is a real BOM part that DRC sees whole.
> - **R2: the drop-bounded credit, accepted.** The credit is the domain's whole load times the leg's resistance, bounded from the extracted copper (`INV-07`) by reciprocity. That gives 4,275 µΩ, so 2.16 mV at 506 mA, against a 3 mV margin. The verdict and FAB-NOTES text must say it plainly: **"drop-bounded, not Kelvin: the tie joins the rail about 3.9 mm from U30.1; the leg's bounded drop is X mV against Y mV of margin."** If the bounded drop ever reaches the margin, the board refuses by name. Never round toward a pass.
> - **R3: "at U30.1" is defined by charge, not by topology.** The join is "at" the pin when the only current between the tie and U30.1 is the domain's load over a leg whose resistance is bounded from the copper. That is the tie, its leg, and nothing tapping in between. A second source or load on the leg is refused by name.
> - **R4: the planted job's fate is decided in stage 2's PR.** Bring a proposal there: fold it into `bench-package-s03` (STOP.md's A7 row), or keep it as a regression plant.
> - **R5: U11's pour margin (713 against 700 mm²), accepted as your rule.** If a stage's re-placement takes it under 700, that stage stops. Nothing is tuned to get it back over the line.
> - **R6: `power.rail_monitors[].tie`, no bump.** That follows `RUL-14` as amended 2026-11-17, because the absent key is the conservative case: no tie keeps `monitor_untapped`. Absent stays absent, and is never written back.
> - **R7: the work order's words are mine to fix** (amended in #509).

> **Architect → aet4424, 2026-12-24T10:43Z: R3's last clause: your definition accepted**
>
> - **Accepted as you defined it, with three refusals,** each computed from the copper and the specification: a load anywhere on the domain is charged by reciprocity, and the credit is refused by name (`monitor_leg_over_margin`) once the charge reaches the margin; a second source in the specification is refused by `DomainWithTwoSources`; a second part on the rail with no load row is refused by `SupplySinkUncounted`, the declared tie alone exempt.
> - **§5's plant becomes one plant per refusal.**
> - **The 0.15 mV softness:** carry R92.1's equipotential condition by name in the credit, and recompute every figure on the built board.
> - **F50 3 as a CI step and an expectation row:** accepted. If the built board pushes `bench-package-s03-bound` past 75 of its 90 minutes, say so in the PR.

## (1): measure and design (STOP posted 2026-12-24T09:09Z)

The stop, its table and its evidence are in `spike/4424/STOP.md`. The predictions are in `spike/4424/PREDICTIONS.md`, committed (`449f65aa`) before any run. What follows is what (1) found that outlives the ruling.

### F1. U30.1 has one entry face, so no option is Kelvin there

- **The geometry.** The pad's top face is 0.65 mm from the antenna edge (D2), its bottom 0.6 mm from U30.2, and its inner end under the module. The 1 mm `SUPPLY_RF` rail fills the one face left.
- **What follows:** any sense net joins the rail outside the pad, and the leg between carries U30's current. A credit at U30 is therefore drop-bounded, not Kelvin, whichever option is built.
- **The options:**
  - (a) adds a waiver;
  - (c) needs D2 re-ruled;
  - a via in the pad needs K1 re-ruled.

### F2. A leaf leg cannot be drawn at an 0402

`tap.rs` joins two items wherever their overlap's box leaves the pad's sure copper. Two 1 mm tracks ending in a 0.64 × 0.54 mm pad overlap in a box larger than the pad. So "the leg holds U30.1 and the tie alone" is a topology the reader cannot see. The charge (the domain's load over the gate's bound from the tie to U30.1) is what can be judged.

### F3. Measured values the predictions did not state (§7)

Each failed prediction, with its cause (the ruling: "record each in FEEDBACK with its cause"):

| # | Predicted | Measured | Cause |
|---|---|---|---|
| 3 | (a) without the token: ≥ 1 `shorting_items` and ≥ 1 `clearance` | 2 `shorting_items`, 2 `solder_mask_bridge`, no `clearance` | KiCad reports two nets' copper that touches as a short, never as a clearance; the mask openings of the two pads merge over the bridge |
| 6 | ERC passes | `power_pin_not_driven` at U32.3 | the probe drew the sense net as a label, so nothing drives U32's power input. Stage 1 draws it as a rail, with its `PWR_FLAG`: ERC 0 (`m/p-s1a`) |
| 7 | leg ≤ 3 mm, ≤ 2 mΩ, ≤ 1 mV | about 3.9 mm, 4,275 µΩ, 2.16 mV | the estimate took nominal copper. The gate's bound takes every track at 0.8 of its width, the pads at their drawn size, and the current through the whole terminal pad: a certified upper bound, not an estimate |
| 8 | `extract` exits 1, U30's rail side off-net | exits 2, `SupplySinkUncounted` on R92 | the load rule counts every part on a domain that is no capacitor, inductor, test pad, regulator or radio module; a tie was none of those. Stage 1 exempts a declared tie, whose current is its monitor's, already counted |
| 8 | `check drc` passes | 1, `loop_rule` | the probe's own 2.0 mm anchor bound; R92 landed 2,585 µm from U30.1. Stage 1's bound is 3.0 mm, and DRC passes |
| 10 | 142 ± 12 islands | 158 | one more part re-runs placement (11), so the fill meets different copper. The pad contacts are unchanged: identical to the `a3` rows |
| 11 | 5–12 other nets move | 55 | the placer places the whole board; one more part moves U32 about 40 mm (from about (84, 80) to (123, 101)) |
| 12 | emit 55 ± 10 s | 72 s (probe), 76–77 s (stage 1) | one more part to place and a sense net to route; the plain planted board took 61 s at a higher load (8–10) |
| — | not stated | U11's F.Cu pour 1,649 → 713 mm² (700 needed) | the re-placement. Ruled R5: a stage under 700 stops, nothing tuned. Stage 1's board: 713 (`m/p-s1a`) |
| — | not stated | `VDD_3V3_RF`'s drop 89,113 → 97,793 µV | the re-placed board's rail route, and the planted R92 load row's 1 mA (probe only) |
| — | not stated | U32's window, ground half 44,106 → 56,199 µV | U32 moved; its ground branch to U30.9 is longer |

- **The record:** STOP §2 lists them.
- **None changes the recommendation.** The leg's bound is 4,275 µΩ against about 5.9 mΩ.
- **The one that carries risk:** U11's F.Cu pour fell to 713 against 700 mm² when one added part re-ran placement. This is a fragility of the planted board's placement, as F27 was of U10's, and is for stage 2 to measure.

## Carried from `4423` (§1 item 3), done while waiting on the ruling

- **Reduction 5:** `tap.rs`'s `unwrap_or_default` on `sense::areas` is labelled unreachable from `extract` (tier-1 tests call `judge` on hand-built boards, so it is kept, not removed). The tap judges only what `route::read::read` returned, and that derived the same areas from the same board with `?`.
- **F50 3:**
  - **The test.** `bench-package-s03-bound` runs `extract` on the planted board, and `ci/s03-expect.py windows` compares each window whole against `ci/expect/sentinel-03.json`'s `planted_binding.windows`, stated by hand (`RUL-22`): both halves, the bounds, the bottom, the verdict and its `conditions`, with the domain.
  - **`verify`'s JSON is not widened.**
  - **Cost.** The planted `extract` is about 926 s (`4423` F46), so the job goes from about 44 to about 60 minutes against its 90-minute limit.
  - **How the rows got there, stated plainly:** a one-off script (not committed, no flag) copied them from this branch's `extract` output into the file in the file's own layout; no committed script or CI step writes the file. What vouches for them is that they equal `4423` B's figures exactly, from another build and day.
  - **Pinned from this branch's build,** not `4423`'s files. The planted board was re-emitted and extracted at 09:10–09:29Z (load 8.1–10.1): its windows and findings equal `4423` B's exactly.
  - **The check's own test.** `ci/test-s03-expect.sh` gains 10 cases: the expected windows pass; a window whose bottom, rail, ground, bounds, verdict, conditions, presence or order moved fails; and an `extract` that passed fails. Each of the two new guards' mutants dies: the whole-window comparison (8 cases fail) and the exit code (1).
  - **What moves it.** Stage 1 or 2 moves U30's window (the rail half through the tie), and that move is a hand edit of the expectation.

## Stage 1: the engine (ruled 2026-12-24T09:53Z R1–R7; R3's last clause 10:43Z)

### F4. The figures, probe against built board

The ruling (10:43Z): every figure recomputed on the built board, never copied from the probe.
- **Probe:** `m/p-b2`, PROBE-4424-B and PROBE-4424-LEG, throwaway.
- **Built:** `m/p-s1b`, this branch's engine on the planted board, 10:20–10:42Z, load 10.2–11.4.

| | Probe | Built board |
|---|---|---|
| emit | 72 s (load 4–5) | 77 s (load 10–11) |
| `check drc`, `check erc` | 1 (`loop_rule`, the probe's 2 mm bound), 1 (`power_pin_not_driven`) | 0, 0 |
| `extract` | 2, `SupplySinkUncounted` (R92 unnamed); with a planted load row, 1 | 1: `monitor_untapped` U31.B alone |
| R92 | x 116.47–117.11, y 34.52–35.06 (rail), 35.54–36.08 (sense) | the same |
| leg bound, R92.1 → U30.1 | 4,275 µΩ | 4,275 µΩ |
| leg drop, the domain's whole load | 2.16 mV at 506 mA (arithmetic) | 2,164 µV at 506 mA (the gate's) |
| margin | 3 mV | 3,000 µV (U32's VIT− minimum 3,003 mV less U30's 3,000 mV, from the rows) |
| tie's rail pad to U30.1, centre to centre | about 3.9 mm (along the copper) | 3,804 µm |
| U30's window | rail half refused (off-net) | passes: rail 41,377 µV (source → R92.1 80,377 µΩ, sense 685,803 µΩ, the tie's 20,000 µΩ), ground 56,164 µV, bottom 3,205,644 µV against the 3,157 mV release |
| U31.B's window | passes, bottom 3,202,493 µV | passes, bottom 3,202,670 µV |
| U11 F.Cu | 713 mm² | 713 mm² (R5: holds) |
| islands, contacts | 158; contacts the `a3` rows' | 158; contacts the `a3` rows' |

**The equipotential softness (R2).** Source → U30.1 is 84,944 µΩ, more than source → R92.1 plus the leg (84,652) by 292 µΩ: about 0.15 mV at 506 mA. The leg's bound treats R92.1 as an equipotential, as the gate treats every terminal pad. So it is named in three places:
- the credit's condition text ("that pad taken as an equipotential as each terminal pad is");
- the leg's `credit` in `extract`'s report;
- the window's conditions ("R92's pad on `VDD_3V3_RF` an equipotential, as each terminal pad is").

### F5. A second join at the tie's own pad passed the piece (found by stage 1's own tests)

- **What happened.** A second tie's branch that met the sense copper only inside R92.2 was not joined into the piece. `piece` exempts overlaps inside P's sure copper, which is right when P is the part's own pin.
- **Why it matters on a tied side.** P is the tie's sense pad, and a second source feeding that pad reaches the monitor.
- **The fix.** A tied side holds the whole sense net to its own parts: the monitor's pads, its bypass's and its tie's, with no zone. Anything else is refused by name: "`U32_SENSE` holds R93.2, beside U32, its bypass C95 and its tie R92: the tie is its one join to the rail".

### F6. §5's plants, one per refusal (R3 as ruled 10:43Z)

| Plant | Refused by | Where |
|---|---|---|
| a sense net joined at two points | the whole sense net held to its parts (F5) | `monitor_tap_tier1` |
| a join whose leg carries a second load | the charge: every load is charged; `monitor_leg_over_margin` at the margin | `extract` unit test (at and over the margin, never rounded toward a pass) |
| a second source in the specification | `DomainWithTwoSources` | `rail_monitor_tie_4424` |
| a second part on the rail with no load row | `SupplySinkUncounted`, the declared tie alone exempt | measured on probe b2 (R92 undeclared); the generic case in `supply_tier1` |
| a sense branch reaching the rail upstream | `ClearanceViolated` at the reader (`route::check`), before any tap | `monitor_tap_tier1` |
| a sense net with no join | "R92, U32's tie, is not one pad on … and one on …" | `monitor_tap_tier1` |
| a 0 Ω part removed from the specification but left on the board | the untied rail side: "U32.3 is on `U32_SENSE`, not `VDD_3V3_RF`" | `monitor_tap_tier1` |
| a net-tie footprint trying KiCad's waiver token | `BoardWaiver`, as before | `board::prepare` (`AET-WO-1300`'s tests) |

### F7. The expectations, moved by hand (`RUL-22`)

- **`ci/expect/sentinel-03.json`, `planted_binding`:**
  - `extract_kinds` and `untapped` are now U31.B's alone.
  - Its `why` is restated.
  - The two `windows` are copied from `extract` on the built board (`m/p-s1c`, 11:07Z). U30's window now carries its `leg`, and its bounds carry `sense` and `tie`.
  - Sentinel-03's own rows do not move.
- **`ci/expect/s03-bound-fill.tsv`, the `a3` block:**
  - It is replaced with `check fill --rows` on the built board, with the two `sense` rows kept: U32.1 and U33.1, the ground branches `--expect` derives.
  - Islands: 158 and 729.634 mm², against 4423's 142 and 685.059. By layer: GND F.Cu 122 (104), GND B.Cu 29 (24), GND In1.Cu 0 (1), GND_PWR F.Cu 5 (4), GND_PWR B.Cu 2 (9).
  - Contacts are lost exactly at U32.1 and U33.1, as at 4423, and none is gained.
  - `check fill --expect` passes on the built board.
- **A finding outside this work order:** `check fill --rows` alone writes no `sense` rows, because only `--expect` reads the board as `extract` does. So "`--rows` writes the measured rows, the one way the file is written" (`aethelgard-cli/src/fill.rs`'s module doc) is short by those rows. This is for the architect: either `--rows` derives them too, or the doc says they are kept by hand.

### F8. The reduction pass (diff), by a fresh subagent

`Reduction pass (diff): −7 net · 3 duplicates removed · 0 dead paths removed · 1 protected kept · 2 findings below`.
- **The three duplicates removed:**
  - **The margin.** The monitor's VIT− minimum less the device's minimum was computed in `supervisor.rs` and again in `supply.rs`. It is now `Binding::margin_mv`, computed once from the rows.
  - **The tie's pads.** They were found twice. `supply.rs` now uses `tap::pads_on`.
  - **One refusal string,** built twice, is now built once.
- **Kept:** the labelled guard at P.
- **Labelled `belt-and-suspenders:`** two branches that `validate` makes unreachable: a tie with no jumper row in the supply gate, and a tie on a monitor that binds nothing in the schematic.
- **The two findings:**
  - With no held minimum, `Leg` shows a 0 margin and a 0 distance beside an `Err` drop. Nothing is credited, but the zeros are sentinels.
  - Proposal 4, folding `window_findings`' guard into `Leg::holds`, saves at most 2 lines: not taken.
- **The proof:** after the reduction, the suites are green and all eight mutants are killed in their own suites.
  - The first post-reduction run killed `leg-unbounded` with a compile error: its pattern no longer matched after the reduction, which made that kill invalid. Corrected, it was re-run on the rebased head, where `a_tied_monitor_s_leg_is_refused_at_its_margin_and_when_unbounded` fails.
- **The reduction report's second possible defect is checked.** The leg's charge `load` is the domain's checked `load_milliamps`: every `power.loads` row on the domain, U32's own 1 mA included. So the monitor's current is charged on the leg too. That is conservative, since it flows through the tie.

### F9. For the architect, and what stage 1 leaves to CI

- **Two new finding kinds:** `monitor_leg_unbounded` and `monitor_leg_over_margin`, in `extract`'s window findings. The roadmap lists `extract`'s kinds. It is a steering document, so it is not edited here. The two kinds are for the architect to add.
- **Two guards fail only in CI's planted job, which is where they are judged:**
  - `SupplySinkUncounted`'s exemption for a declared tie;
  - the leg's charge on the built board.

  Both are judged by `bench-package-s03-bound`: its `extract` step and `ci/s03-expect.py windows` against `planted_binding.windows`. No Rust test builds a board big enough to carry them. Their mutants are not in stage 1's mutant set, so these are claims about CI, not proven locally.
- **CI time:** on the built board, at load 10–14:
  - `extract` took 1,096 s;
  - the planted `verify --fab-out` took 1,451 s, refusing by U31.B alone as `ci/expect` states.
  - The job comes to about 62 of its 90 minutes, under the 75-minute flag.
- **R4 (the planted job's fate)** is deferred to the stage-2 PR, as ruled.

## Stage 2: the board, A6 and A7 (from `a8ea9f52`)

### F10. The A6 probe against its predictions (`spike/4424/s2/PREDICTIONS.md`, committed before it ran)

The probe is Sentinel-03 with U32 tied by R92 and U30 bound, on the merged stage-1 engine (`m/p-a6`, started 15:46Z at load 4.1).

| # | Quantity | Predicted | Measured | Cause, where it failed |
|---|---|---|---|---|
| 1 | emit | passes, 55–75 s | passes, **81 s** (failed) | not found. It is not the load: 4–8 here, against 8–11 for stage 1's 61–77 s. Not investigated further, since no gate times emit; CI's job time is the gated one (below) |
| 2 | `check drc`, `check erc` | 0, 0 | 0, 0 | |
| 3 | U11's F.Cu pour | ≥ 700, within ± 25 of the planted 713 mm² | **1,597 mm²** (failed, on the safe side) | I anchored on the planted board, whose U33 and C96 the real board does not carry. Untied, Sentinel-03 reads 1,649 (`m/p-b0`). R5 holds by 897 mm² |
| 4 | U30's leg | 3.0–5.0 mΩ, so 1.5–2.6 mV | **5,015 µΩ** (failed, by 15 µΩ), so **2.533 mV** at 505 mA, against 3.000 mV | the re-placement: R92 sits 3,804 µm from U30.1 as on the planted board, but the copper between differs. The drop is inside its predicted range. The margin left is 0.467 mV |
| 5 | `extract`'s findings | none, exit 0 | none, exit 0 | |
| 6 | U30's window | passes, bottom within ± 10 mV of 3,205,644 µV | passes, 3,205,325 µV | |
| 7 | readiness | names U31.B alone | `FabricationNotReady`, `U31.B` alone ("U32 does not sense at U31's pin") | |
| 8 | `extract` time | 850–1,200 s | **796 s** (failed) | the load: 4–8 here, against 10–14 for stage 1's runs |

### F11. Stage 1 shipped a spec that `validate` refuses (found by stage 2)

- **What happened:** with U32 tied, `aethelgard validate` refuses the planted spec, and now Sentinel-03 itself: `LoadPartOffRail`, "names `U32`, which the emitter draws with no pin on `VDD_3V3_RF`: its pins are on `GND`, `U32_RESET`, `U32_SENSE`".
  - That check (`loads_drawn`, `AET-WO-1209b`) runs only in `validate`, after the acknowledgements.
  - CI's planted job ran `validate` only on its placeholder hashes, which are refused first, and `verify` does not run the check. Stage 1 never ran `validate` on the final planted spec either.
  - So #512 merged a tie that `validate` refuses.
- **The fix:** a tied rail monitor draws its rail's current through its tie, on its own sense net. So `loads_drawn` takes that net as on the rail for the monitor's own row: the monitor, the tie and the rail must all match.
  - The row stays on `VDD_3V3_RF`, so its current is still counted. Nothing is relaxed for other parts.
  - `load_references_tier1` validates the committed Sentinel-03, which now passes only through this exemption. Its R8 case refuses an off-rail part, so a mutant of the exemption in either direction fails it.
- **For the architect:** `verify` does not run `validate`'s drawing checks (`drawing_holds`). That is how a refused spec reached `verify` and passed CI. Whether `verify` should run them is outside this work order.

### F12. A7: U31.B credited off U32's tap at U30 (posted on the bus before it was built)

- **The rule that moved:** `AET-WO-4416`'s "a monitor is tapped at one part's pads" (`check_rail_monitors`: "U30 and U31 both bind U32") now applies to an untied monitor only.
  - Its ground was two cuts at two parts' pads, which cannot both hold.
  - A tied monitor makes no cut at a part's pads. Its rail side is the tie's sense pad, and its one ground branch lands at one part, its **anchor**.
  - The anchor is derived, with no new key: the bound part with the least margin, the first on a tie. On Sentinel-03 that is U30 (3 mV), against U31.B (1,923 mV). The tie and the ground branch are where stage 1 put them.
- **A device off the anchor** is credited by the monitor's falling minimum less two legs, each charged by reciprocity and bounded from the copper:
  - the rail leg: the domain's whole load × the bound from the tie's rail pad to its supply pad;
  - the ground leg: the ground net's whole current (the domain's load plus every other current the gate charges on `GND`, `Other`) × the bound from the anchor's tapped ground pad to its own.
  - The sum must be strictly under the margin. Either leg unbounded refuses by name (`monitor_leg_unbounded`), and the sum at or over the margin refuses (`monitor_leg_over_margin`). No new kind.
- **Measured on Sentinel-03 as committed** (`m/p-a7`, `extract` 1,059 s at load 4–8). Every gate passes, and `extract` has no finding.

| Device | Rail leg | Ground leg | Total | Margin |
|---|---|---|---|---|
| U30 (anchor) | 5,015 µΩ × 505 mA = 2.533 mV (R92 to U30.1, 3.8 mm) | (tapped at U30.9) | 2.533 mV | 3.000 mV |
| U31.B | 212,075 µΩ × 505 mA = 107.098 mV (R92 to U31.14, 63.2 mm) | 26,367 µΩ × 4,914 mA = 129.568 mV (U30.9 to U31.7) | 236.666 mV | 1,923.000 mV |

- **The ground leg's charge is conservative:** every current the gate charges on `GND` (4,914 mA), not only the share that crosses between U30.9 and U31.7. It still leaves 1,686 mV of the margin.
- **The verdict states each credit** in `extract`'s conditions, and FAB-NOTES repeats them (R2):
  - "U30: credited drop-bounded, not Kelvin: the tie R92 joins the rail about 3.8 mm from U30.1; the leg's bounded drop is 2.533 mV against 3.000 mV of margin, the tie's rail pad taken as an equipotential (AET-WO-4424 R2)";
  - U31.B's credit, with both legs and their total.
- **Two boards, two legs:** U30's leg bounds 4,275 µΩ on stage 1's planted board and 5,015 µΩ on Sentinel-03's own. They are two placements; the planted one carries U33 and C96 as well.

### F13. An amendment of `AET-WO-4416`'s rule "a monitor is tapped at one part's pads", ruled 2026-12-24T16:30Z

The ruling, verbatim:

> **Architect → aet4415, 2026-12-24T16:30Z: A7's design, ruled: build it**
>
>
> Yes, with these conditions:
> - **An untied monitor keeps 4416's refusal,** byte for byte. Plant one.
> - **The anchor is derived as you describe:** the smallest margin, ties broken in `held` order. **Name the anchor in the report and in each non-anchor's credit text,** so a reader can see which tap credited it.
> - **A non-anchor's credit:** the falling minimum, less the rail leg (the domain's whole load × the bound from the tie's rail pad to its pad), less the ground leg (GND's whole current × the bound from the anchor's tapped ground pad). It holds strictly under, and is refused by name otherwise. Each leg unbounded by the copper is refused by name too. Plant both refusals, with mutants.
> - **Write it as an amendment of 4416's rule** in FEEDBACK, quoting this note. I'll carry it into the architecture's amendment log at the merge.
> - R4 and CI's measured times go in the PR, as you said.

**The amendment, as built:**
- **An untied monitor:** 4416's refusal stands byte for byte: "U30 and U31 both bind U32: a monitor is tapped at one part's pads". It is planted by `rail_monitor_tie_4424`'s `an_untied_monitor_binding_two_parts_is_still_refused`.
- **A tied monitor** may bind several parts. Its anchor is the bound part with the least margin, ties broken in `held` order: `supervisor::anchor`. Its unit test reverses the order, because Sentinel-03's own order cannot tell the rule from "the first".
- **The anchor is named in each report:**
  - in the readiness condition: "off U32's tap at its anchor U30 (the bound part with the least margin)";
  - in the leg's credit, in the verdict and FAB-NOTES: "off the tap at its anchor U30";
  - in both refusals: "off its tap at its anchor U30 (U30.9)";
  - in `extract`'s window JSON: `leg.ground.anchor`.
- **Both refusals are planted:**
  - the sum at the margin's edge, where neither leg alone reaches it;
  - each leg unbounded in turn;
  - the sum saturating rather than wrapping.

  This is `extract`'s `a7_both_legs_together_against_the_margin`, and each refusal has a mutant (gates, below).

### F14. Sentinel-03's package, and R4 (the planted job's fate): a proposal, built so CI can judge it

- **The package:** `verify --fab-out` on Sentinel-03 as committed writes its package for the first time (`m/p-a7`).
  - It exits 0 in 1,394 s at load 10–11, with every gate passing.
  - FAB-NOTES carries U30's and U31.B's credits by name.
  - `verify`'s report carries no extract conditions (its JSON is not widened, per 4423 F50 3). So `ci/s03-expect.py fab` holds FAB-NOTES to the credits, and `windows` holds `extract`'s own verdict conditions to them.
- **R4, proposed: retire the plant, keep the job for the board's copper.** This is what the branch does.
  - `ci/plant-s03-bound.py` and its U33 are deleted. Sentinel-03 itself now binds U30 and U31.B, so the plant's one remaining distinct case was an untied second monitor refused `monitor_untapped` on a routed board. Tier-1 fixtures hold that case by name (`monitor_tap_tier1`), and the IR test holds 4416's two-part refusal.
  - `bench-package-s03-bound` keeps its name, so the `tools` check's needs and `fab_tier1`'s gate-logic test are unchanged. It now emits Sentinel-03, runs `check fill --expect`, and runs `extract` judged by `s03-expect.py windows`. It needs no bridge and no `verify`.
  - `bench-package-s03` is one `verify --fab-out` (4423's A7 row), judged twice from its one report: `verify` mode, then `fab` mode.
- **The alternatives, not built:**
  - **(a) Fold everything into `bench-package-s03`.** Locally that is 1,394 s of `verify` plus 1,059 s of `extract` plus the fill, about 45 minutes at load 10. `ci.yml` records one ratio: Sentinel-03's `verify` ran past 37 minutes on CI against 16 on Furnace (`AET-WO-4300k` (8)), about 2.3 times. At that ratio, one job would need about 100 minutes, over its 90-minute limit. Split, `bench-package-s03` needs about 55 and `bench-package-s03-bound` about 45. This PR's CI times are the evidence.
  - **(b) Keep the plant as a regression board.** It would need rewriting for the tied Sentinel-03: U33 binding U31.B against a U32 that is already bound. It would cost about 45 runner-minutes per PR to re-prove what tier 1 holds.
- **CI's times** are in the PR, from its own run.

### F15. The values the A6 predictions did not state, ruled to stand as measured (2026-12-24T17:21Z)

The predictions covered emit, DRC/ERC, U11, U30's leg, the findings, U30's window, readiness and time. The values below moved when the tie was added and placement re-ran. I flagged them under §7 before opening the PR, and the architect ruled at 17:21Z that they stand. Nothing was tuned.

| Value | 4423 (main) | Stage 2 |
|---|---|---|
| Outline | 98.40 × 99.55 mm | 98.40 × 97.70 mm |
| VDD_3V3 drop bound | 70,400 µV | 70,219 µV |
| VDD_3V3_RF drop bound | 88,089 µV | 96,550 µV |
| U31.B's legs | (not bound) | 236.666 mV against 1,923 mV |
| Fill, as emitted | 142 islands, 685.059 mm² (4423's a3) | 147 islands, 1,092.913 mm² |

**The fill, against 4423's:**
- **A change of method.** `ci/expect/s03-bound-fill.tsv`'s `base` is now Sentinel-03's own board with its one sense keep-out removed and nothing else (`spike/4424/s2/strip-sense.py`). 4423's `base` was an earlier engine's board. So `a3` against `base` is the keep-out's cost and nothing else.
- **The cost:**
  - `base` has 135 islands and 709.913 mm².
  - `a3` has 147 islands and 1,092.913 mm².
  - The keep-out at U32.1 strands 12 GND F.Cu regions, 383.0 mm² in all. The largest is 247.2 mm² at (98.7, 58.9); the chain runs from x 76 to 113 mm.
  - It removes one contact, U32.1 on GND F.Cu, which is by design: the monitor's ground is its own fenced branch (A4b).
  - KiCad drops those islands, so nothing floats.
- **Beside it, 4423's planted board:** 8 islands and 203.007 mm² beyond its margin board.

**Backlog (ruled 17:21Z):** a fill's area is pinned in `ci/expect` but judged by no gate. `check fill` judges counts and contacts only. The backlog item: a bound on a net's pour lost to a keep-out.

**More re-placement values** (found by the CLI suite and posted on the bus; all measured, nothing tuned):
- **The capacitance ladder:** rung 3 (was 7), bounded nets not first (was first), and the nearest net EXT_SCL at 71,777 fF of 100,000 (was 70,368). The via cost (320) and pour step (1) did not move. `extract`'s smallest line margin is the same net and figure.
- **`outline_tier1`'s size samples:** each is still refused by name, at a new least-over outline:

  | Size | Least-over outline (mm) |
  |---|---|
  | 1 | 97.70 × 100.80 |
  | 2 | 100.65 × 100.30 |
  | 6 | 106.75 × 104.55 |
  | 8 | 111.00 × 108.05 |

- **The size tests' pass carrier.** 4423 A1 (Q1) ruled size 2 of the forward turn the carrier; it no longer places (98.650 × 101.400, over by 1.400 mm). Size 1 of the same turn, which 4423 A1b (Q2) ruled a carrier too, places at 97.90 × 99.65. It now carries the branch alone, in `outline_tier1` and `board_tier2`. `board_tier2` is tier 2, so CI first judges size 1 through DRC on this engine.
- **The turned IMU:** all four turns now place. The right and left turns are 97.90 × 99.80; at 4423 they were refused, over by 0.300 mm. The test's refusal branch had no case left, so it is removed. Refusal by name stays carried by the size samples.
- **The PC0 forward turn:** rung 7, EXT_SCL at 70,553 fF, pour step 4. The fixture's placement digest moves too.
- **The hwdef fixtures** (topology, `hwdef.dat`, `defaults.parm`) move by the specification's sha256 alone.
- **Tests planted on Sentinel-03 unbound** (`supply_tier1`'s untapped binding, `readiness_tier1`'s 103-condition refusal and its keep-out cases) now plant on Sentinel-03 with its tie and both bindings removed. That is main's board, so every figure in their messages is unchanged. `readiness_tier1` gains the acceptance: Sentinel-03 as committed passes readiness with 105 conditions, U31.B's naming its anchor.

### F16. §5's plants, all six, each refused by name

| Plant | Refused by | Where |
|---|---|---|
| A sense net joined at two points | stage 1 (F9) | `monitor_tap_tier1` |
| A join whose leg carries a second source or load, or whose drop reaches the margin | `DomainWithTwoSources`, `SupplySinkUncounted`, `monitor_leg_over_margin` (stage 1); for a non-anchor, both legs together (A7) | IR tests, `supply_tier1`, `extract`'s `a7_both_legs_together_against_the_margin` |
| A sense branch reaching the rail upstream of the pad | stage 1 | `monitor_tap_tier1` |
| A sense net with no join | stage 1 | `monitor_tap_tier1` |
| **A 0 Ω part removed from the BOM but left on the board** | `monitor_untapped`: "… and its tie R92 is marked `exclude_from_bom` on the board, so the board as built has no tie, so its credit is refused" | `readiness_tier1`'s `a_tie_off_the_bom_but_on_the_board_is_read_as_unfitted` (Sentinel-03's emitted board, R92's `attr` marked each of four ways); `extract`'s `a_tie_marked_off_the_built_board_is_refused_by_name` |
| **A net-tie footprint that tries KiCad's waiver token** | `BoardWaiver` from the gates' board preparation, naming R92 and `net_tie_pad_groups`; `extract`'s reader does not read the token, naming R92 | `readiness_tier1`'s `a_tie_trying_kicad_s_net_tie_waiver_is_refused_by_name` |

**The off-BOM plant found a hole, now closed.** `extract`'s reader accepted a footprint's `attr` without reading it. So a tie marked `dnp`, `exclude_from_bom`, `exclude_from_pos_files` or `board_only` (off the BOM, off the placement file, not placed, or not in the schematic) was still credited: the copper is drawn, but the board as built has no tie.
- **The fix:** the reader records each footprint so marked (`ReadBoard.unfitted`), and `extract` refuses a marked tie as `monitor_untapped`, naming the mark. The tap's verdict fails. There is no new kind. I named the guard on the bus before building it.
- **Not planted:** the netlist side, R92 marked on its symbol only. KiCad's schematic parity in `check drc` is what holds a symbol's marks to its footprint's, and I did not measure it here (no routed run). The package's BOM is the emitter's, written from the specification, so a mark on the board alone does not remove R92 from it; `extract` refuses the board.

### F17. Stage 2's gates

**Mutants, one per guard this stage adds,** each against its own suite, on a clean baseline (every suite passed unmutated first):

| Guard | Mutant | Killed by |
|---|---|---|
| The anchor is the least margin | `min_by_key` → `max_by_key` | `supervisor::tests_4424::a_tied_monitor_is_tapped_at_its_least_margin` |
| A tied monitor may bind two parts | the `tie.is_none()` clause removed | `a_tied_monitor_binds_two_parts_tapped_at_its_least_margin_anchor`, `sentinel_03_binds_u30_and_u31_b_through_its_tie` |
| The ground tapped at the anchor | `pads_on(…, &b.tap_part, …)` → `&b.part` | `a_device_off_the_anchor_is_tapped_at_the_anchor_s_ground` |
| One ground branch per tied monitor | the anchor filter → `true` | `a_tied_monitor_binding_two_parts_has_one_ground_branch_at_its_anchor` |
| `is_anchor`, stated once | → `true` | `monitor_tap_tier1`, `rail_monitor_tie_4424` |
| Both legs together | the sum → the rail leg alone | `extract`'s `a7_both_legs_together_against_the_margin` |
| The ground leg unbounded refuses | an unbounded ground leg → 0 | the same |
| A tie marked off the board refuses | the lookup → none | `a_tie_marked_off_the_built_board_is_refused_by_name` |
| The reader reads `attr` | the marks → none | `a_tie_off_the_bom_but_on_the_board_is_read_as_unfitted` |
| `validate` exempts a tied sense net | the clause removed | three `validate_cli` tests (Sentinel-03 refused `LoadPartOffRail`) |

- **One mutant survived, and the guard is now stated once.** The tie beside the anchor rather than the first binding (`schematic_power`) had no case that could tell them apart. Bindings come in a fixed order, radio modules before crossings, and on every specification the parts tables allow the anchor is also the first binding. The reduction pass found the same rule stated four times (`stack`, `schematic_power`, `supply`, `supervisor`). It is now one `Binding::is_anchor()`, whose mutant is killed above.
- **Two guards are judged by CI's routed run alone:** the ground leg's trigger in `supply.rs` (`!bd.is_anchor()`), and a holding leg's credit entering the verdict's conditions. No tier-1 test reaches `supply::supplies` for a tied off-anchor binding. `bench-package-s03-bound`'s windows step holds U31.B's ground leg whole and each credit in the conditions, so either mutant turns it red. I did not run those mutants locally, since each costs a routed `extract` (about 1,000 s).
- **A defect in my own mutant script, found and fixed.** `mut.py --restore` moved the original back with its old mtime, older than the mutant's build, so cargo kept the mutated objects for every later run in that crate. Each verdict after the first could carry earlier mutants. I found it when the `tie-unfitted` mutant failed a test it cannot reach. The restore now stamps the file, and every stage-2 mutant was re-run after a clean baseline; the verdicts were the same. Stage 1's set (F8) was run with the same script, so it was re-run too (20:48Z), the two leg guards at their A7 form. All eight were killed by their own tests, so F8's verdicts stand.

**The head's `verify --fab-out`,** as `bench-package-s03` runs it (`VERIFY_S03` read from `ci.yml`), on `dea1cf21`: exit 0 in 1,295 s at load 5–16. `s03-expect.py verify` and `fab` both pass: every gate passes, the package is written, and both credits are in FAB-NOTES. The hash list (INV-08): every committed example is identical to 4423's final list but Sentinel-03's `bom.csv`, `kicad_pcb` (`1a1bad12…`) and `kicad_sch`.

**What ran on Furnace** (CI's shards are the full gate, ruled 17:21Z and 18:15Z):
- clippy `-D warnings` on ir, eda and cli, and fmt;
- the IR suite;
- the CLI and EDA suites, in full once (17:10–18:37Z); then every failing or touched file again, all green;
- `ci/test-s03-expect.sh` (the fixtures of `verify`, `fab` and `windows`);
- `check fill --expect` on the board;
- the hash list;
- one head `verify --fab-out` judged by `s03-expect.py`.

`ci/prepush.sh` did not run.

**Reduction pass (diff):** net lines not measured apart (the edits rode commit `0a0aaba1` with the plants; `is_anchor` is its own commit) · 2 duplicates removed (the anchor rule stated four times, now once; the credit's two mV formatters, now one) · 1 dead path removed (the turned-IMU test's refusal branch) · 1 protected kept (`schematic_power`'s `belt-and-suspenders:` unanchored tie) · 3 findings below.
- **Declined:** merging `window_findings`' two leg branches. The untied branch's text is stage 1's, pinned by its tests.
- **Findings:**
  - `docs/architecture.md`'s RUL-12 row still names `ci/plant-s03-bound.py`. It is a steering doc, so it is the architect's.
  - Two misplaced doc comments from my insertions (fixed).
  - `ci.yml`'s plant history, condensed.
