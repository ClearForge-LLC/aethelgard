# AET-WO-4415d: the split's charge in `supply.rs`, read from the copper. Plan and predictions, before any build

2026-11-30, to the architect's 10:08Z ruling ("stage d, the split, as ruled"). The branch is `wo/aet-4415d-split-charge`, from `main` `a972a614`. c2 (#444) does not touch `supply.rs`, so d does not wait on it.

Stage d is the staging table's 4415d (`STOP.md` §4, 200–320 lines; ruled order 06:53Z: d–h after c). It builds `DESIGN.md` §2 in `supply.rs` alone, on planted boards. It has no IR key, schematic, region or placer: those are e–h.

## What d builds

- **The joins, counted from the read board** (`joins`): every part with a pad on `GND` (N0) and a pad on the power ground (N1), of any kind. Each part counts **min(its N0 pads, its N1 pads)**, so J = Σ over parts. The declared tie is never consulted (`INV-07`).
  - **Why the minimum:** a part with two pads on each side (a resistor array, a choke, a multi-pin jumper) is two bridges. A simple path visits each pad once, and each crossing through the part spends one pad of each side, so a part carries at most min(m, n) crossings. With one part of one pad on a side, that pad is a cut vertex, and the zero below holds.
  - The count is complete only because `extract::read` runs `route::check`, which refuses N0 copper within clearance of N1 copper by full geometry (4416's F1 scan, F1a). So a join can only be a part. A note at `joins` says so, and a planted crossing is shown refused by `check`.
- **Each current's entry and exit, read from pad nets** (`DESIGN.md` §2.1):

  | Current | Entry | Exit |
  |---|---|---|
  | domain k's load | its consumers' ground pads, on N0 **or N1** (today: N0 only, so pads on N1 are dropped and the current is charged at R11), **and each child regulator's ground pin**: its input current is part of k's load and enters there | k's regulator's ground pin (PGND or GND) |
  | battery-fed regulator q's input | q's ground pin | `power.input`'s connector ground pads |

- **The charge per current.** J is the join count, M = max over the joins' N0 pads t of R(t, b) on N0's copper, and b is the gate's return pin. Exits matter only for entries on N1.

  | Case | Charge, always `min` with I · R11 |
  |---|---|
  | no power ground declared | today's code path, unchanged byte for byte |
  | J = 0 | refused `GroundSplitUnjoined`, naming N1 |
  | no entry pad, or an entry on N1 with no exit pad | I · R11, named, as today's "no ground pad on the board". An empty set never counts as "on N1" |
  | entry and exit both on N1 | I · ⌊J/2⌋ · M. At J = 1 that is **0**, under the named condition below |
  | entry on N1, exit meets N0 | I · ⌈J/2⌉ · M. At J = 1: I · R(t_0, b) |
  | entry meets N0 | I · max(today's entry bound over the entry's N0 pads, the N1 row above if any entry pad is on N1) |

  - **Why J = 1 is zero:** at DC the single join is a cut edge between N1 and N0, so a current whose source and sink are both in N1 puts no net current through it (KCL). This is a property of the read copper.
  - **J ≥ 2:** decompose the flow into simple paths. Each join is used at most once per path, so a path that starts and ends on N1 enters N0 at most ⌊J/2⌋ times, and one that ends on N0 at most ⌈J/2⌉ times. Then V(a) − V(b) is at most the inflow at the joins times M. Transfer resistances are non-negative, and outflows only lower it.
  - **An entry on N0 keeps today's bound at any J and any exit.** V(a) − V(b) ≤ I · G(a, e) ≤ I · R_full(e, b) ≤ I · R_N0(e, b): adding N1 and its joins only lowers a driving-point resistance (Rayleigh). A mixed entry splits into pairs: N0 → anywhere is today's term, N1 → N1 or N0 is the N1 row. Hence the row's maximum.
  - **The `min` with R11** is today's bound. It holds whatever the network, by the maximum principle and Rayleigh's monotonicity: adding N1 and its joins only lowers the driving-point resistance.
- **The named condition,** on every verdict that takes a credit below today's: `` supply: `{what}` enters and leaves on `{N1}`, which joins GND at {joins} alone on the board as read; no off-board path joins `{N1}` to GND (a port whose peer is grounded elsewhere, such as an ESC on the battery, is such a path), and no chain of parts through another net does ``.
- **A new refusal, `GroundSplitLoadPin`:** the load, or a shared radio module, with a ground pad on N1. Today's `load_pads(…, "GND")` would silently read fewer return pins.
- **The read-out:**
  - `Gate` gains the power ground's net and its joins, the bridge count the acceptance asks for.
  - `Other` gains its condition.
  - The CLI writes each only when present, so no existing JSON byte moves.
- **The seam the planted tests call,** so that the reading of pad nets is tested, not only the arithmetic:
  - `joins(board, n0, n1)`: the count and the N0 pads.
  - `ends(board, references, n0, n1)`: the named parts' ground pads on either net.
  - `split_charge(what, ma, entry, exit, ret, r11, joins, solve)`: the table above, with `solve` the real `entry_bounds` on `GND`'s copper where a case needs it.
  - `supplies()` keeps only the choice of references (the consumers, the children, the regulator, `power.input`'s connector), as it does today.
- **Where N1 comes from in d:** one private function that returns `None` until stage e adds `power.ground_split` (Q-d4). That one line is d's only unreached code. The references' choice in `supplies()` is proven again at e and at h's fixture.

## Predictions

**D1. INV-08.** Every committed specification gives byte-identical emit and extract rows against `main` `a972a614`, from fresh release builds of both: 225 of 225 on the 195-file list. The stored rows are `3ac0c729`'s, so `main` is rebuilt rather than trusted. No N1 means no new line runs.

**D2. The planted cases.** The board: 4 layers, a `GND` plane on In1.Cu, a load L with its return pin b, the tie R70 (pad 1 on `GND`, pad 2 on `GND_PWR`), a buck U10 with PGND on `GND_PWR`, J4's ground on `GND_PWR`, and a port J6 on `VDD_5V` with its ground on `GND_PWR`. Bounds come from `copper()` where a case reads `GND`'s copper, and from a stub where it only tests the rule.

| # | Plant | Predicted |
|---|---|---|
| 1 | one tie; `VDD_5V`'s load, J6 → U10 PGND | **0**, the condition naming R70; bridge count 1 |
| 2 | one tie; U10's input, PGND → J4 | **0**, the same condition |
| 3 | a logic part on `VDD_5V` with its ground on `GND` | charged at its entry, as today (crosses; the exit is unused) |
| 4 | a part on a logic domain (regulator on `GND`) with its ground on `GND_PWR` | I · R(R70.1, b), named "enters GND at R70" |
| 5 | J6.6 left on `GND` | `VDD_5V` charged I · R(J6.6, b): its N0 entry keeps today's bound, and its N1 entries exit on N1 at ⌊1/2⌋ = 0. No zero |
| 6 | the tie removed | `GroundSplitUnjoined`, naming `GND_PWR` |
| 7 | a capacitor between the nets beside the tie (J = 2) | cases 1–2 charged I · max(R(R70.1, b), R(C.gnd, b)), both joins named; no zero |
| 8 | three joins (J = 3) | both on N1: ⌊3/2⌋ = 1 × the largest; entry on N1 and exit on N0: ⌈3/2⌉ = 2 × |
| 9 | the load's VSS pad on `GND_PWR` | `GroundSplitLoadPin`, naming the pad |
| 9a | a 4-pad part, two pads on each net, as the only join | J = 2, not 1: cases 1–2 charged I · M, no zero |
| 9b | J4 with no ground pad on either net | U10's input (entry on N1, no exit) charged I · R11, named. No zero |
| 9c | a child regulator C fed from a logic domain k (k's regulator's ground on `GND`), with C's ground on `GND_PWR` | k's load includes C's ground pin (on N1) with its exit on N0, so it is charged I · R(R70.1, b) or more, never 0 |
| 10 | `GND` copper crossing `GND_PWR` copper mid-track | refused by `route::check` (a different net within clearance), so it never reaches the count |
| 11 | every case's charge | ≤ I · R11 |

**D3. Time.** No emit change: d touches no router, placer or emitter. `extract`'s time is unchanged on every committed board (D1's path). With a split, a zero case solves no entry pads, so it is cheaper, not dearer.

**D4. Size.** 190–270 code lines (`supply.rs`, and the CLI's writer at about 10) and 190–270 test lines: **380–540 in all**, under about 600. The staging table said 200–320 for code and tests together. The J ≥ 2 rule, the per-part minimum, the children's pins and `GroundSplitLoadPin` are the excess.

**D5. Mutants:** one per new guard, all killed by the planted tests. They cover:
- the join count and its per-part minimum, and the N1 entries in `ends`;
- the empty-set row, the three case rows, ⌊J/2⌋ and ⌈J/2⌉, and the `min` with R11;
- `GroundSplitUnjoined` and `GroundSplitLoadPin`.

The choice of references in `supplies()` (the children among them) has no planted reach until e. Its mutants are listed for e to kill, not counted here.

**D6. A finding on today's model, to check in d:**
- `supplies()` leaves a child regulator out of its parent domain's consumers. The child's input current, part of the parent's load, is then charged at the other consumers' pads, not at the child's ground pin.
- With the exit unused, that can undercharge on today's boards. I expect no committed board with a drop limit to have a child regulator under a limited domain; Sentinel-03's three bucks are all battery-fed.
- I'll check every committed specification. If one has a child under a limited domain, that is a FEEDBACK finding, not a d change (`INV-08`). d's split path includes the children either way.

## Questions (each with my lean)

- **Q-d1 (`DESIGN.md` Q4), two or more joins:**
  - **Lean: the join-pad rule above.** It is the work order's "charged at the join pads", and it keeps a credit for a board with a second join, at about 30 more lines.
  - The alternative is charging J ≥ 2 at R11, today's `unread` rule, which is sound and simpler.
- **Q-d2 (`DESIGN.md` Q5), capacitors as joins:**
  - **Lean: count them, named.** A capacitor carries no DC, so counting it is conservative, and it needs no reading of part kinds from the board.
  - **The cost:** a stitching capacitor across the split, which RF practice often asks for, loses the zero (case 7).
- **Q-d3 (new), a chain of parts through another net:**
  - Example: N1, a resistor, a signal net, a resistor, N0. It conducts some DC beside the tie.
  - **Lean: not counted, and named in the condition above.**
  - **Why:** counted, every IC chain would join (U10's PGND on N1, VIN on `VBAT`, U11's PGND on N0). Those paths are the modelled currents themselves. Today's gate likewise models no current through parts within N0.
  - A resistive chain shares the current in the ratio of the tie's 20 mΩ to the chain's resistance, at most about 10⁻⁵ for kilohms. The condition states it rather than pretending it is zero.
- **Q-d4 (new), N1's source in d:**
  - **Lean: a private `None` until e,** so d lands on its own as the staging ruled, with its wiring proven at e.
  - The alternative is landing d with e in one PR, at about 650–1,050 lines, over the stop.
- **Q-d5 (new), `GroundSplitLoadPin`:**
  - **Lean: refuse by name.** The load's or shared module's return on N1 would otherwise be read on fewer pins.
  - Stage e's validation can refuse it earlier, from the declaration. d refuses it from the copper either way (`INV-07`).
