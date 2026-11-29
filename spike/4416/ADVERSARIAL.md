# AET-WO-4416 (2): the adversarial pass (full)

2026-11-29, on `wo/aet-4416-monitor-binding` at `f4868122` (the build to the 08:02Z ruling). It covers the work order's four attacks (§5) first, then what the build turned up.

## The work order's four attacks

### A1. A credit taken from the declaration: "bound", and the copper doesn't tap

- **Held.**
  - `extract` judges every declared binding on the read board and refuses an untapped one by name (`monitor_untapped`).
  - On Sentinel-03's own copper, declared bound at U30, it is refused on both sides (`supply_tier1::a_binding_the_copper_does_not_tap_is_refused_by_name`, planted case (d)).
- **Every path that could carry the credit without `extract`:**
  - `readiness::check` credits a bound part before any gate, and `--fab-out` writes only when every gate passed (`passes`, `verify.rs:2763`; `package` returns at `!report.ok`).
  - A re-bind and `--against-fab` package or compare only on a passing run.
  - `extract`'s only excuse, `not_applicable`, needs `board.drawn: false`, and `validate` refuses a binding on such a board (`a_binding_on_a_board_not_drawn_is_refused_by_name`).
  - The verdict's radio line names the binding as the tap's, never as a pass.
- **Mutants:** C1 (the finding) killed; M7 (the drawn check) killed.

### A2. A tap that carries current

- **Held, by the cut's definition.** The piece behind the pad may hold no pad but the monitor's and its bypass's: (e) a load on the sense branch, (k) a join 1 mm from the pad, (f) a second pad of the part.
- **Joins are by overlap:**
  - (m), a load's track crossing the sense trace mid-body, is refused. It is certified under the endpoint-only rule (F1).
  - (q), copper crossing on another layer with no via, is not joined. Mutant T10 (layers) is killed by it.
- **Fills:**
  - planes join vias and drilled pads ((i) a ground via, (p) a via in the monitor's pad);
  - outer zones flood their layer ((n)).
- **Found by this pass and fixed: a ground tap at an input tied to ground (A5).**

### A3. A monitor credited for a part it doesn't drive

- **Held, by construction (Q1 (B)).**
  - `monitor_bound` sits beside the `monitor` the part itself names, so `held` pairs it only with a part the monitor drives.
  - A translator's side is credited only on the monitor's rail (U31.B, never U31.A).
- **Two parts binding one monitor are refused** (M6 killed). One monitor cannot be tapped at two parts' pads.
- **A binding with no `monitor` is refused** on an enable (M4) and on a regulator's or translator's control (M5).

### A4. An existing board moving a byte by a default where the field is absent

- **Held.** `monitor_bound` is skipped when `false` (M10 and M11 killed: written back, they move every specification's serialization).
- **INV-08:** all 44 committed specifications emit and solve byte-identical but for their version-derived lines (`out/inv08-p2-compare.txt`).
- **`extract`'s report** gains `taps` and its `extract.taps` row only where a part binds (C3 killed against the reference's plain report).

## What the build turned up

### A5. A ground tap at an input tied to ground was certified (fixed)

- **What it was:** the first build took the ground side's candidates as every pad of the part on the ground net.
  - U31 has three: pin 7 (GND), and pins 3 and 4, inputs it ties to ground.
  - A monitor tapped at pin 3's pad, with pin 3 removed, isolates cleanly, so it was certified at U31.3. But pin 3 is not U31's return: its ground floats with pin 7's current.
- **The fix:**
  - `Binding` carries the part's supply pin and ground pins from its row (a radio module's `supply.number` and `ground_pins`; a translator side's `VCCA`/`VCCB` and `GND`).
  - The cut is taken only at those pads.
  - Planted (r) is refused; it would have been tapped before the fix.
- **Mutants:** G1–G6 killed, one per guard the fix adds.

### A6. The supply pin is the row's, and must be on the rail

- A part whose supply pin is on another net, or which has no such pad, is refused by name (G2, G6).
- A part with a second pad on the rail is refused (G3). That is conservative: an input strapped to the rail would also refuse, never credit.

### A7. The geometry is an outer approximation

Each choice can only join more, so the tap can refuse a true tap and never pass a false one:
- a track is its two ends' box grown by half its rule's width, exact for the axis tracks `route::check` admits;
- a via is a disc of its rule's diameter;
- a pad is its whole box;
- an overlap is excused only when the box of the two items' boxes' intersection lies inside P's sure copper;
- an outer zone floods every same-net item on its layer, its outline and keep-outs unread.

The cost: two tracks entering a small pad from adjacent sides within a track width of its corner may join outside the sure box and refuse. That is a refusal, named.

### A8. The residuals are in the safe direction for the floor (STOP §2.2); for the window they are not

- The window's gap stays a backlog row (ruled Q7), owned by the board follow-up.
- U30's EN current over temperature is held nowhere (F6).

### A9. The ground tap cannot be drawn under a thermal pad's outer pours

- `4300k` (ii-a) pours GND on every outer layer of a board with a thermal pad, so the credited case is synthetic only (ruled Q8).
- The pour keep-out is the Sentinel-03 board follow-up's, inside 4415's fence (ruled Q5, F2).

### A10. CI cost

- `supply_tier1` gains one `extract` of Sentinel-03. Its board is the binary's shared `OnceLock` emit, so the test adds no emit.
  - The whole binary took 1,182 s on Furnace with the new test.
  - Alone, the test took 1,002 s, almost all of it the emit it shares.
  - Its own cost was not measured apart.
- The binary is weighed as a block in `ci/colocate.tsv` (1,350 s, an estimate). The first CI run measures it, and a refit is the architect's.
- **Ruled 12:52Z:** `bench-package-s03-bound` adds one full planted Sentinel-03 `verify --fab-out` in a job of its own. That is about 40 runner minutes in parallel, with no added wall time.

## A11. Readiness's credit read alone (ruled 12:52Z, fixed)

- **What it was:** readiness credited a bound part before `extract` ran, as an unconditional `Pass`. Anything reading the judgement alone saw a credit no copper had certified.
- **The fix:** the credit is `Judgement::Conditional(monitor_tap_judged:<device>)`, and its condition is stated for a package to acknowledge (mutants K1 and K2 killed).
- **The proof:** the plant shows end to end that the copper then refuses it.
