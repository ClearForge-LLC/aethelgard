# AET-WO-4415 part (1): the design

2026-11-29, against `main` `e661f775`. This is a design, not a build. Line numbers are `main`'s. Predictions are in `PREDICTIONS.md` (`757925f1`, committed before any probe).

## 1. The specification (`aethelgard-ir`)

### 1.1 The block

```json
"power": {
  "ground_split": {
    "net": "GND_PWR",
    "members": { "input": true, "regulators": ["U10"] },
    "tie": { "reference": "R70", "part": "CRCW0402_Z_0" },
    "source": "AET-WO-4415: the 5 V ports' return and U10's input loop off logic ground"
  }
}
```

- **`net`** is the power ground's name. It is refused if it folds to `gnd`, if it shadows a domain or a declared signal net, or if it is a name the engine already claims.
  - The refusals are `GroundSplitNetName` and the existing `NetShadowsDomain` and spelled-net collision (`names.rs:311`), with `own_nets` (`names.rs:195`) gaining it.
- **`members`** name parts, never pads. Each member's ground pins go to `net`:
  - **`input: true`:** `power.input`'s connector minus pin, its hot-plug bulk, and the protection's ground side (R60's return, `schematic_power.rs:480`).
  - **`regulators`:** each regulator's PGND, EP, CIN, CIN_HF and output capacitors, through the one `g` at `schematic_power.rs:811`. The feedback divider's ground side follows, because it is referred to the IC's AGND (the EP).
- **Connector pins name the net themselves.** J6's pin 6 says `"net": "GND_PWR"` in `connectors[]`, so the specification states each pin's net once (`INV-01`).
  - DS-009 admits `power.ground_split.net` on a ground-role pin (`ds009.rs:71`, `:236`; `connectors.rs:330` gains it as `NetKind::Ground`).
  - A DS-009 port that names it while no block declares it is refused, `GroundSplitUndeclared`.
- **`tie`** is a held jumper row (`Kind::Jumper`, `power_parts.rs:563`). Anything else is refused, `GroundSplitTieUnheld`.
  - **Its rated current must cover the DC current that crosses:** each battery-fed regulator *not* a member, at its input current at the pack's minimum (`battery_side`), plus each domain sourced by a member regulator and drawn by a non-member consumer.
  - Below that is `GroundSplitTieOverRated`. On Sentinel-03 the crossing current is U11 + U13 = 613 mA, against CRCW0402_Z_0's 1,500 mA.
  - J5's ESC current is off the board: the named condition in §2.4, never a number.

### 1.2 Validation, by name

| Refusal | When |
|---|---|
| `GroundSplitNetName` | `net` folds to `gnd`, or is empty or not a net name |
| `GroundSplitMemberUnknown` | a regulator member is not a declared regulator |
| `GroundSplitGateReturn` | a member regulator sources a domain with a `drop_limits` row: its return pin is a gate's (U11, U13). The survey's §3.2 conflict, refused rather than moved |
| `GroundSplitNoMembers` | no member is declared |
| `GroundSplitTieUnheld` | the tie is not a held jumper row |
| `GroundSplitTieOverRated` | the crossing current is over the tie's held rating |
| `GroundSplitUndeclared` | a connector pin names a ground-like net that no block declares |
| `GroundSplitPlaneNet` | a `board.layers[]` plane names the power ground (the region carries it; §3) |
| `GroundSplitTwoLayers` | declared on a 2-layer board, where `GND` is not read as a plane (`GroundReturnUnread`) |

### 1.3 The version

- **The bump is 32 → 33, with a `CHANGES` row:** optional `power.ground_split`; rules `GroundSplit*`. It is not a no-bump case, since `4310`'s 08:55Z precedent was a refusal, not a key.
- **The bump moves bytes in committed boards.** Every example's `schema_version` moves to 33. That moves the specification sha recorded in `boards/sentinel-01` (8 files) and `boards/sentinel-01-bench` (10 files), and in Sentinel-01-bench's package `MANIFEST.json`, which needs a write dispatch, as 4413's bump did.
- **No copper, schematic or Gerber byte moves.** `ORDERED.sha256` lists none of those files, so it holds 10 of 10.
- **Q7 asks whether this falls under §7's "any existing board moves a byte".**

## 2. The charge (`supply.rs`): credit from the copper only

### 2.1 What the gate reads from the board, and from nowhere else

- **N0** is `GND`. **N1** is the declared `net`. The declaration names *which* net to read, nothing more.
- **The joins J** are every part on the read board with at least one pad on N0 and one on N1, of any kind: the tie, a capacitor, U10 with its EP on N0. A capacitor carries no DC, so counting it is conservative, and it is named.
  - Copper of N0 touching N1 is already refused: `NetLabelsDisagree` by `route::connectivity` (`extract.rs:1010`), and by clearance.
  - The declared `tie` is never consulted for the count. The declaration can only refuse a mismatch, never grant a credit (`INV-07`).
- **Each modelled current's entry pads E and exit pads X,** read from pad nets:

| Current | Entry | Exit |
|---|---|---|
| domain k's load | its consumers' ground pads (as `supply.rs:1825`, now on N0 *or* N1) | k's regulator's ground pin (PGND or GND), on whichever net it is |
| battery-fed regulator q's input | q's ground pin | `power.input`'s connector ground pads (J4) |

### 2.2 The rule, per current, with J the join count

| Case | Charge | Condition named |
|---|---|---|
| No N1 on the board (every existing specification) | **exactly today's code path**, byte for byte | none new |
| J = 1, E ⊆ N1 and X ⊆ N1 | **0** | `supply: {what} enters and leaves on {N1}, which joins GND at {tie} alone on the board as read, and at nothing off it (named below)` |
| J = 1, E ⊆ N1 and X meets N0 | I · min(R11, R(t0, b)) | enters GND at the join's pad t0 |
| J = 1, E meets N0 | I · min(R11, max over (E∩N0) ∪ {t0 if E meets N1}) | as today, with the join pad added when part enters beyond |
| J = 0 and N1 present | refused `GroundSplitUnjoined` | — |
| J ≥ 2 | §2.3 | `{N1} joins GND at {list}: no single-join credit` |

**Why the zero is exact.** At DC, with J = 1 the join is a cut edge between the N1 network and the N0 network. A current whose source and sink are both in N1 puts zero net current through a cut edge (KCL). So no part of it flows in N0, and it raises no potential there. The victim's load pins and its return pin b are on N0. This is a property of the copper as read, not a model choice.

### 2.3 Two or more joins: the join pads, scaled

- **The setup.** Let G0(a, j) be N0's transfer resistance with b as reference, so 0 ≤ G0(a, j) ≤ min(R(a, b), R(j, b)). With joins j1…jJ, a current I that enters beyond the cut appears in N0 only as injections i_j at the join pads.
- **The bound.** V(a) − V(b) = Σ i_j · G0(a, j) ≤ F · max_j G0(a, j), where F is the total current flowing *into* N0 across the joins.
- **Bounding F.** Decompose the flow into simple paths of falling potential. Each join is one edge, used at most once per path.
  - A path that starts and ends beyond the cut enters N0 at most ⌊J/2⌋ times.
  - A path that ends in N0 enters at most ⌈J/2⌉ times.
- **The charge:**
  - **Both ends beyond:** I · min(R11, ⌊J/2⌋ · max_j R(j0, b)).
  - **Exit on N0:** I · min(R11, ⌈J/2⌉ · max_j R(j0, b)).
  - **Entry on N0:** I · min(R11, today's entry bound + k · max_j R(j0, b)). Here k counts how often a path can re-enter N0 through the joins: k = ⌊(J−1)/2⌋ when it exits beyond, and ⌊J/2⌋ when it exits on N0. An entry split across both nets takes the larger case.
  - At J = 2 the first reduces to the work order's "charged at the join pads", F ≤ I. I · R11 always bounds the charge, by the maximum principle on the whole network and Rayleigh's monotonicity, so the min never loosens it.
- **Simpler alternative (Q4):** J ≥ 2 is charged at R11, today's `unread` rule. It is sound, and it needs no join-pad solve.

### 2.4 What the gate cannot see: off-board joins (named, and one known false)

- **The zero needs N1 joined to N0 nowhere off the board.** On Sentinel-03 that is **false through J5**.
  - The ESC's signal ground is pin 6, which stays on `GND`. The ESC is grounded at the battery through its power lead, and so is J4.
  - So some of the 5 V and U10 currents can return J4 → battery lead → ESC → J5 → `GND` → tie.
  - The share is set by the leads' resistance, which nothing holds.
- **The engine names the condition in every verdict that takes the credit:** `supply: no off-board path joins {N1} to GND (a port whose peer is grounded elsewhere, such as an ESC on the battery, is such a path)`.
- **For the board follow-up (Q6):** put J5's ground on N1, so MOTOR1–4 cross the split, or a tie near J5. Either is the follow-up's change, not this work order's.
- **The same holds for any J6–J8 peripheral grounded elsewhere** (FEEDBACK F11's off-board peers).

### 2.5 Shape of the change

- **`supplies()`** gains `n1 = spec.power.ground_split.net` (an `Option`).
- **Two helpers.** `joins(board, n0, n1)` returns the parts. `exits` returns each current's exit pads from the board.
- **`charge()`** gains the case table. With `n1` `None`, no line of today's path runs differently.
- **Proof.** Planted synthetic `Board`s in unit tests, as `supply.rs`'s own tests build them (`:2125-`): one tie, two joins (a capacitor), a member pad on N0, no tie, U10's EP on N0, a ⌊J/2⌋ case at J = 3. No IR or emitter is needed for this stage.

## 3. The regions (stack, emitter, router, readers, pour)

**The cost driver: a zone is `(net, layer)` with the outline implied** (`Routed.zones`, `route.rs:343`). The reader refuses any other polygon (`route/read.rs:496`, `:1110`). Every reader of `zones` assumes the outline: `connectivity`'s flood (`route.rs:4783`), `copper()`'s plane inset (`supply.rs:818-823`, `:886-891`), `pour::joined`'s raster (`pour.rs:211-231`) and the keep-out test (`route.rs:4402-4435`).

- **`Routed.zones` becomes `(net, layer, Region)`.** A `Region` is a union of rectangles, the outline being one rectangle. Every reader takes the rectangle union from the board file, never from the specification, so the gate reads what was drawn.
- **Stack.**
  - `Stack::of` derives N1's zones from the block: In1.Cu plus every outer pour layer. It does this the way pours are derived today (`stack.rs:500-510`), never through `board.layers[]`, where `PlaneNet` would refuse it.
  - `plane_of_layer` (`:590`) and fab's stackup text (`fab.rs:672`) list both nets on In1.Cu.
- **Emitter** (`pcb.rs:2876-2902`).
  - `GND`'s polygon is the outline less the region grown by the zone clearance. It is rectilinear, at most 8 points when the region touches an edge.
  - N1's polygon is the region.
  - No `priority` is relied on: KiCad 10.0.7's fill against a higher-priority zone of another net is unmeasured. A gap by construction needs no measurement.
- **Router.**
  - `zone_core` (`route.rs:2306`, `:2511`) gains a per-net region mask. For N1 the core is the region eroded by `EDGE_NM`. For N0 it is the outline less the grown region.
  - `route_ground`'s goal follows the core, so **a net's stitching vias land only inside its own region.**
  - The judge's copy in `connectivity` (`:4751-4783`) takes the masks from the *read* rectangles, so a via of one ground net inside the other's region is refused (§5's third question).
  - The keep-out test uses the zone's region.
  - None of this is in `Router::rip` or `remap` (`4414`'s fence): the mask is new state on `Board.stack`.
- **Readers.**
  - `route/read.rs:1110` accepts a polygon only when it is the outline or a union of axis-aligned rectangles inside it, and puts the rectangles in `Routed.zones`.
  - `copper()`'s plane branch replaces the outline inset by the zone's region inset, and the witness bound with it.
  - `pour::joined` starts each raster's `free` from its zone's region instead of the outline.
- **Junction.**
  - `junction_screen` (`aethelgard-ir/src/power.rs:4405`) is unchanged. It reads `pour::joined`, which then counts U10's N1 copper per layer.
  - The region must hold U10's 15 cm² point per layer after knockouts (`PREDICTIONS` P6). The placer sizes it from `junction_need_cm2` (`power.rs:4380`) plus a knockout allowance, never from the members' bounding box alone.

## 4. The placer

- **A power group, like the radio group.** It holds J4, C1, the protection's ground-side parts, U10 with its owned parts, and the ports whose ground pins name N1 (J6–J8). It is placed as a rigid group on one edge segment and held out of `compact`, like the radio group (`pcb.rs:774-776`, `:2316`).
- **Edges.**
  - `connector_edges` (`:827`) and `place_connectors` (`:1577`) put the group's connectors on that segment, in order, beside U10's block.
  - Under a bound, the `Sides` plan reserves the segment first.
- **The region** is computed after placement: the group's keep rectangles, grown until U10's need is met, snapped to the grid and clipped to the outline. It is returned in `Layout` and drawn by the emitter.
- **Keep-clear.** Non-members placed later must not overlap the region (a keep-clear rectangle in `taken`). Otherwise a `GND` pad inside it is `Unroutable`.
- **The least certain piece** (250–520 lines), and the one most likely to need its own stop.

## 5. The levers

- **L-V1, `VDD_3V3`: a fan-out rule for the load's power pins.**
  - Each of the gate's load pins (the MCU's VDD and VSS) gets its own plane via within a declared routed distance of its pad, placed and routed before any other net.
  - **It is gated on a declared key,** for example `net_classes[].fanout_max_um`, so no existing board moves.
  - It serves the *true* return path as well as the bound, since a short exit is what good layout asks for.
  - Not in the work order's list (Q1).
- **L-RF2, the neck-down.**
  - A segment's width may fall to the board's default within a declared distance of a pad whose pitch refuses the class width.
  - `Segment` gains a width, and every per-net width reader (route.rs's 23 sites, pcb, read, supply, pour, extract and fab) reads it per segment.
  - The class is gated on a declared key.
- **L-RF3, U13 beside U30.** The radio group already owns U13 (`schematic_power.rs:845-855`). The change is where `radio_group` puts it: at U30's supply pin rather than the group's foot.
- **L-RF1, the wider class.** It needs no engine change and cannot be drawn: L-RF2 is what makes it drawable.

## 6. Cost

| Piece | Lines, code + tests (estimate) |
|---|---|
| `supply.rs` charge, joins, exits, conditions, planted boards | 200–320 |
| `aethelgard-ir` block, validation, DS-009, names, version 33 | 300–570 |
| Schematic: second rail, members, tie (copying `motor_pulls`' link), loops.rs | 170–280 |
| Stack + emitter + readers (`zones` with a region) | 330–640 |
| Router region masks + judge | 140–280 |
| `pour.rs` per region | 70–140 |
| Placer: power group, region sizing, keep-clear | 250–520 |
| **The split, total** | **1,460–2,750** (survey 900–1,850) |
| L-V1 fan-out rule | 150–300 |
| L-RF2 neck-down | 270–540 |
| L-RF3 U13 at U30's pin | 100–250 |
