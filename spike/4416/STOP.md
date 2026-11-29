# AET-WO-4416 part (1): STOP, with the definition, the table, the options and my leans

2026-11-29, branch `wo/aet-4416-monitor-binding` from `6be7d1ee`. The predictions are `df00796d`, scored in `RESULTS.md`. Nothing in the engine is changed. The probe is `probe/tap.rs` (a scratch test, never committed in a crate), and its outputs are in `out/`.

## The answer first

- **The copper model can certify a Kelvin tap.** The test is a cut at the guarded pad, judged by overlap of the copper. It is written on `route`'s public types, with no change to `route.rs`, and it separates every planted case.
- **No placement rule is needed for the credit.** The test is independent of distance: an 83 mm tap is certified, and a branch that joins 1 mm from the pad is refused.
- **Two findings change the work:**
  1. **A tap cannot be judged by `route::connectivity`'s rule.** That rule joins tracks only at their ends, so a load's track crossing the sense trace mid-body is certified falsely (planted (m)). The test must join by overlap.
  2. **On every board that carries a thermal pad, a ground tap cannot be drawn without a pour keep-out.**
     - `4300k` (ii-a) pours GND on every outer layer no plane fills whenever `stack.thermal` is non-empty (`stack.rs:503`): a buck, or the radio module itself, whose pad 19 declares thermal vias.
     - So every baseline board carrying the module pours GND on F.Cu and B.Cu (`sentinel-03`, `sentinel-03-radio`), and every two-layer board has its B.Cu ground zone.
     - Same-net fill joins a ground sense trace into current-carrying ground. Planted (n) shows the test refusing a modelled pour; KiCad's own fill was not measured.
- **The credit cannot be read by readiness where it runs today.** `readiness::check` runs before any gate in `--fab-out` (`verify.rs:2516`, `4300k` (c)), so it never sees the copper.
- **Two stop conditions are near but do not fire:**
  - "the copper model can't certify a Kelvin tap": it can;
  - "a placement rule the placer can't express": none is needed.
- **What the board follow-up needs:** to *draw* a tap it needs router and pour work, both in 4415's fence. That is not this work order's, and it is named under Q5.

## 1. Today's credit

| check | reads | where |
|---|---|---|
| `supervisor::judged` (Pass / Floor / Named), via `held` | the declaration and the power-parts table | `supervisor.rs:73`, `:461-536` |
| a part a monitor drives | **named unconditionally**: "monitored by U32, but U32 does not sense at U30's pin" | `:520` (4413 A1 (i)) |
| the monitor itself | `floor(min, its own VIT− minimum)` | `:516` |
| `check_rail_monitors` (the window: `SupervisorAboveRail`, `SupervisorOutOfRange`) | the declaration and the solved tree (`power::check`), not a board | `:699-905` |
| `rail_minimum` | the solved minimum less the drop limit, "at its pin" | `:663` |
| `CrossingOeUnheld` | the declaration | `power.rs:1840` |
| `readiness::check` | the specification, the topology and the conditions; **no board** | `readiness.rs:169`; run before every gate (`verify.rs:2516`) |
| `extract`'s supply gate | the copper. Its load on `VDD_3V3_RF` is U30 (`supply.rs:1525`); no monitor pad is solved | `supply.rs` |

- **The gap this exposes, named:** the window reads the source-to-U30 limit as the drop to U32's pin. No copper bound reaches U32, so today's window figure is a claim (1 mV of margin: 3,303 − 145 = 3,158 against a release of 3,157).
- **The release floor** (`reset_min − drop`, the MCU's rail, the UART crossing lines) involves no rail monitor and does not change.

## 2. Binding, defined

### 2.1 In the specification (Q1)

| option | shape | can name a part it doesn't drive? | two parts on one monitor? |
|---|---|---|---|
| **(B), lean** | `monitor_bound: true` beside the `monitor` the part already names: `radio_modules[].enable.monitor_bound` and `power.{crossings,uart_crossings}[].controls[].monitor_bound`; absent when false, skipped when serialized | **no, by construction**: the row names its own monitor | refused by name (`RailMonitorInvalid`); one monitor cannot tap two parts (§2.2) |
| (A) | `power.rail_monitors[].bound_at: "<reference>"` | yes; needs a refusal | impossible, by the type |
| (C) | no field: bind at the radio module the monitor enables | no | no |

- **Against (C):** the planted "declared bound, copper doesn't tap" collapses into "far, no tap". The emitter also gets no declared instruction (`INV-01`), and the copper gate gets no expected value (`INV-07`).
- **(B) also requires `monitor`**, refused by name without it.

### 2.2 On the copper: the tap test

For each side, the side's net is read from the guarded part's own pad P on the routed board (never the literal `"GND"`, which 4415 is splitting). The rail side's P is the part's one pad on the monitor's rail. The ground side's P is one of the part's ground pads.

1. **The net.** The monitor's pin must be on P's net, else `WrongNet`.
2. **The cut.** Remove P's pad. Items join wherever their copper meets outside P's pad, by overlap, not by endpoints:
   - copper inside P is P;
   - a via or a drilled pad joins any plane of the net;
   - a zone of the net on an outer layer joins every item of the net on that layer.
3. **The piece.** The piece holding the monitor's pin may hold only the monitor's and its bypass's pads, no plane and no zone, and it must touch P.
4. **One pad.** A part with more than one pad on the rail is refused by name: a tap at one pad does not hold the others.

- **The geometry,** in part (2), is exact integers and an outer approximation, so it can only refuse more. The probe samples at 10 µm, grown 8 µm.
- **Why it proves the drop is gone.**
  - Every current into the piece enters through P, and the piece's only consumers are the monitor (IDD at most 500 nA, SBVS193D p. 7, plus RESET's source current) and its bypass (0 at DC).
  - By the maximum principle, every node of the rail piece is at or below V(P), and every node of the ground piece is at or above G(P).
  - So V(M) − G(M) ≤ V(P) − G(P): **the monitor never sees more than the part.** U30 is judged `floor(3000, 3003)`, at its own pins, with no residual and no new figure.
- **Under the existing "tied inside the load" convention** (`supply.rs`'s stated condition), any one of the part's ground pads serves.
- **The conditions to name (not figures):**
  - the bypass on the sense branch delays detection by R_tap · C (about 20 ns at 0.2 Ω and 100 nF);
  - for the window only, the residuals lower V(M) under the minimum at U30's pin. U30's EN input current is held at 25 °C only (50 nA, Table 6-3); over temperature it is held nowhere.

### 2.3 Where the credit is read (Q2)

- **Every consumer of the credit, checked:**
  - `readiness::check` runs in `--fab-out` only, before every gate.
  - `radio::not_judged` writes the verdict's `radio` lines (`verify.rs:2344`, `:4961`). They are text from the declaration, and part (2) words a bound part's line as the tap's, not as a credit.
  - A re-bind packages only on a passing run: `package` returns at `!report.ok` (`verify.rs:2817`), and `passes` needs every gate (`:2763`).
  - No MCP, campaign or chaos code reads `supervisor`.
  - **One edge for part (2):** on a board not drawn, `extract` may be `not_applicable` (`:2765`). A bound credit must not pass by that excuse.
- **(R1), lean.** `extract` judges every declared binding with the test of §2.2 and refuses an untapped one by name.
  - The finding names the side, the monitor, the part and what the copper shows: the pads its piece holds, its plane, or its zone.
  - Readiness credits a bound part as `floor(min, the monitor's VIT− minimum)`.
  - `--fab-out` writes nothing unless `extract` passed on the same hashes (`INV-03`). So no package carries a credit the copper refused, and `4300k` (c)'s ordering stands.
  - For every existing board, `extract`'s output and the verdict are unchanged: no binding means no tap row, skipped when empty.
- **(R2).** Readiness's monitor arm moves after the `extract` gate in `--fab-out` and consumes `extract`'s taps. Readiness itself then reads the copper, but `4300k` (c)'s "last refusal before any gate" is re-ordered.

**The cost of (R1):** a board declared bound but untapped is refused by `extract`, not by readiness. That refusal holds in a plain `verify` too.

### 2.4 Placement (Q5, the board follow-up's)

- **No placement rule is needed for the credit.** `Owner`/`Anchor` (`pcb.rs:1495`, `place_anchored`) can put U32 beside U30's pad 1 if routability wants it. Anchoring a second IC in the radio group is untested (4413's note), and `AET-WO-1325` is not a dependency.
- **Drawing a tap needs three things, none in this fence:**
  1. **The router:** the monitor's rail pin routed as its own branch that ends in P, joinable by no other pad except its bypass. Today `route_net` joins from any tree node, mid-track included.
  2. **The router again:** the monitor's ground pin joined to the part's ground pad with no via of its own. Today `route_ground` gives it one: U32.1's own via is at (73.75, 98.25).
  3. **The pours:** a keep-out around the monitor, its bypass and the ground tap on every outer layer the `4300k` pours fill.

## 3. The table

Planted copper, synthetic, judged by `probe/tap.rs` (`out/m2-planted-and-s03.txt`; the ends-only comparison is `out/m3-…`). "Declared" is the specification side, for part (2).

| case | copper | rail side | ground side | credit under (B) and (R1) |
|---|---|---|---|---|
| (a) bound, tapped at U30.1 and U30.9 | Kelvin on both | **tapped** | **tapped** | **credited**: U30 `floor(3000, 3003)` |
| (b) not bound, U32.3 joining mid-track 10 mm up, GND on its own via | as Sentinel-03 | refused: L3.2, X.1 | refused: U30.19, X.2, the plane | named, today's text, unchanged |
| (c) bound, the sense pin on `VDD_3V3` | Kelvin on the wrong net | refused `WrongNet` | tapped | refused by name |
| (d) bound, the copper as (b) | not tapped | refused | refused | refused by name: the declaration is not believed |
| (e) bound, the sense branch also feeding X.1 | Kelvin + a load | refused: X.1 | tapped | refused by name |
| (f) bound, the ground piece also reaching U30.19 | two of the part's pads | tapped | refused: U30.19, the plane | refused by name |
| (h) bound, the sense branch through two vias to B.Cu | Kelvin on two layers | **tapped** | tapped | credited |
| (i) bound, U32.1 also on its own via | the ground via | tapped | refused: the plane | refused by name |
| (k) bound, the sense trace joining the supply trace 1 mm from U30.1 | near, not Kelvin | refused: L3.2, X.1 | tapped | refused by name |
| (l) bound, an 83 mm Kelvin tap | far, Kelvin | **tapped** | tapped | credited |
| (m) bound, a load Y's track crossing the sense trace mid-body | joined by overlap | **refused**: L3.2, X.1, Y.1 (**tapped under ends-only: false**) | tapped | refused by name |
| (n) bound, (a) on a board with GND poured on F.Cu | flooded (the test's pour rule, not KiCad's fill) | tapped | refused: the pour | refused by name |
| (p) bound, (a) with a GND via in U32.1's pad and no track | the via-in-pad | tapped | refused: the plane | refused by name |
| (g) bound at a part the monitor doesn't drive | — | — | — | inexpressible under (B); a validation refusal under (A) |
| (o) two parts bound to one monitor | — | — | — | refused in validation (`RailMonitorInvalid`) |
| **Sentinel-03 at `6be7d1ee`**, U32.3 → U30.1 and U32.1 → U30.9 | as emitted | refused: 12 pads, L3.2 and U31.14 among them, 124 tracks, 24 vias | refused: 120 pads, the plane | not bound: named as today (acceptance: still refused for U30 and U31.B) |
| Sentinel-03, U32 → U31.14 and U31.7 | as emitted | refused: 12 pads, U30.1 among them | refused | — |

## 4. U31.B (Q6)

- **A tap at U30's pads says nothing about U31's VCCB.** One monitor cannot tap two parts, because the two cuts conflict. So with U32 bound at U30, U31.B stays named.
- **Options, all outside this fence:**
  - **(a)** a second monitor tapped at U31 (a board change);
  - **(b)** a drop-bounded credit, V(P) ≥ VIT− minimum − drop(source → P), since V(M) ≤ V(source) by the maximum principle.
    - U31.B's judged minimum is TXU0304's VCCB operating minimum of 1,080 mV, so any drop to U31.14 under 1,923 mV passes.
    - It needs `extract` to bound the drop to U31.14 (`supply.rs`, 4415's) and a readiness rule. U30 cannot use it: 2,858 < 3,000.
  - **(c)** U31.B stays named, and Sentinel-03 stays refused by it.
- **Lean: (b), as its own row** (roadmap §7.1): the sound and cheap credit for a part whose minimum is far under its monitor's threshold.

## 5. The version (Q4)

- **(V1), lean, the work order's text:** 32 → 33, one `versions::CHANGES` row, the 1802 and 4413 precedent. The version-derived bytes, after 4413's list:
  - the `schema_version` line of all 44 committed specifications;
  - each topology's `specification_sha256`;
  - `boards/sentinel-01` and `-bench`;
  - the hwdef fixtures and the svd-hal UI boards;
  - 4300j's spike specifications;
  - the solve digests;
  - the CLI README's example line.

  **Two items need you:**
  - **`examples/sentinel-03.json`'s version line** is outside my fence ("Not: `examples/sentinel-03.json`"). I ask leave to move that line alone.
  - **Sentinel-01-bench's FAB-NOTES.md and MANIFEST.json** carry the specification sha, so they need your write dispatch, as in 4413. `ORDERED.sha256`'s ten files carry no specification sha, so it should hold 10 of 10.
- **(V2):** the field folded into version 32's row, not a new version.
  - No published reader reads 32: 0.3.0 reads 31, and `main` is 0.4.0-dev (1802 (4)).
  - An old 32 reader refuses the new key by name (`deny_unknown_fields`), never misreads it.
  - **No byte moves at all, and no dispatch is needed.**
  - Against it: version 32's meaning changes after it merged.

## 6. Part (2) under the leans ((B), (R1), (V1))

| piece | where | estimate |
|---|---|---|
| the field, its validation (needs `monitor`; at most one bound part per monitor), the bump | `aethelgard-ir` | about 100 lines |
| `judged`: a bound part credited `floor(min, VIT− minimum)` | `supervisor.rs` | about 30 lines |
| the tap test: exact integer overlap, pours and planes, the named finding | a new module in `aethelgard-eda`, called by `extract` | about 300–400 lines |
| `extract`'s output: one tap row per declared binding, skipped when empty | `extract.rs`, the CLI's `extract` | about 60 lines |
| the planted cases as fixture boards; a mutant per branch; the INV-08 hash list against `out/inv08-base-6be7d1ee.tsv` | tests | about 500 lines |

- **The planted fixtures in part (2):**
  - the synthetic boards above, as unit tests of the tap module;
  - one `extract` end-to-end case on a planted `.kicad_pcb`, if a planted tap can pass `extract::read`'s clearance check on a small fixture. If not, I will say so.

## 7. Questions

- **Q1.** The field: (B), (A) or (C)? Lean **(B)**.
- **Q2.** The credit read by `extract`, readiness unmoved (R1), or readiness moved after `extract` (R2)? Lean **(R1)**.
- **Q3.** The tap test in a new `aethelgard-eda` module on `route`'s public types, with no `route.rs` change? Lean **yes**. No read-only tap check in 4415's files is then needed.
- **Q4.** (V1) with leave for `examples/sentinel-03.json`'s version line and your S01-bench dispatch, or (V2)? Lean **(V1)**.
- **Q5.** Drawing the tap (the router's two branches, the pour keep-out): the board follow-up's, or 4415's? I name it and build none of it.
- **Q6.** U31.B: lean **(b)** as its own row.
- **Q8.** The credited case cannot be real copper yet: every board with the radio module is poured (above). Is the evidence for it in part (2) acceptable as follows?
  - the tap module's synthetic boards;
  - one planted `.kicad_pcb` on a four-layer fixture with no thermal pad (only In1 is GND), with a monitor on a translator's `OE`, if such a planted tap passes `extract::read`.

  Lean **yes**.
- **Q7.** The window's unbound-monitor gap (§1): a row? Lean **yes**. For a bound monitor, the residual is named as a condition and the figure is unchanged.
