# AET-WO-4416 part (1): predictions, committed before any probe

Written 2026-11-29, on `wo/aet-4416-monitor-binding` at `6be7d1ee` (origin/main).
- **The work order** is not on `main` yet. It is in docs PR #428 (`7b4d204e`), byte-identical to the kickoff's copy `~/.cache/aet-4416-wo.md`, sha256 `afaa5423…b844`.
- **Sources:**
  - two read-only surveys of the code, each spot-checked at source (`supervisor.rs:73-104`, `:500-536`; `supply.rs:1505-1545`; `flow.rs:358-367`; `route.rs:4836-4990`);
  - `spike/4413/STOP-2.md`; `spike/4413/out/inv08.txt`;
  - TPS3839 SBVS193D, held at `~/.cache/aet-held/`.
- **The probes:** no board has been emitted or read for this work order yet.

Each prediction is scored in `RESULTS.md` after the probes. None is edited here after this commit.

## P1. Today's credit

- **P1.1** **A monitor's credit reads the declaration alone.**
  - `supervisor::judged` decides every powered part. The pairs come from `held` (`supervisor.rs:73`): the monitor itself, each radio module whose `enable.monitor` names it, and each translator side on its rail whose `OE` names it.
  - The monitor itself is judged `floor(min, its own VIT− minimum)`.
  - Every other part it drives is `Named` unconditionally (`:520`, the 4413 A1 (i) text).
  - `readiness::check` reads the specification, the topology and the conditions. It reads no board.
- **P1.2** **Nothing on the copper mentions a monitor.**
  - `extract`'s supply gate judges `VDD_3V3_RF`'s drop from L3's pad to U30's pads, because U30 is the radio module on its own rail (`supply.rs:1525`).
  - No pad of U32 is solved; it appears only as an entry point for an `Other` charge, if at all.
- **P1.3** **The supervisor window is judged at a pin no copper bound reaches.**
  - `rail_minimum` (`supervisor.rs:663`) takes the solved minimum less the rail's drop limit, "at its pin". `SupervisorAboveRail` and `SupervisorOutOfRange` judge against it.
  - The limit bounds the drop from the source to U30, not to U32. For an unbound U32, "the rail's minimum at its pin" is the minimum at U30's pin, and is read as U32's.
  - The direction that matters: if U32 sat downstream of U30, it would see less than the limit allows. Today's figure is therefore a claim, not a bound. A gap to name.
- **P1.4** **The release floor does not involve a rail monitor.** It is `reset_min − drop` on the MCU's rail, for the lines of a UART crossing (`power.rs:1985-2120`).

## P2. Binding, defined in the specification

- **P2.1** **A field is needed.** Without one, the planted case "declared bound, and the copper doesn't tap" collapses into "far, and no tap". The emitter would also have no declared instruction to draw a tap (`INV-01`).
- **P2.2** **Lean: (B), on the part's own row**, beside the monitor it already names: `radio_modules[].enable.monitor_bound` and `power.{crossings,uart_crossings}[].controls[].monitor_bound`, a boolean.
  - It is absent when false, so it is skipped on serialization.
  - It is refused by name without `monitor`, and when two parts claim one monitor (`RailMonitorInvalid`).
  - **Why (B):** the row names the monitor that drives it, so the field cannot name a part the monitor does not drive.
  - The alternatives, for the stop:
    - **(A)** `rail_monitors[].bound_at: "<reference>"`. One bound part per monitor is enforced by the type, but it can name a part the monitor does not drive, which needs a refusal.
    - **(C)** No field: the binding derived as the radio module the monitor enables. It has the collapse in P2.1, and it cannot bind a monitor that drives no module.
- **P2.3** **The version bump is 32 → 33,** with one row in `versions::CHANGES`.

## P3. Binding, defined on the copper

- **P3.1** **The test, a cut at the guarded pad.**
  - Take the net of the bound part's pad P (its rail pad, then its ground pad), with every item judged by geometry.
  - Remove P's pad.
  - The connected piece that still holds the monitor's pin M must hold no pad except the monitor's and its bypass's, no plane or zone, and no via onto a plane. It must also touch P.
  - The net is read from P's own pad, so the ground side does not depend on the literal `"GND"` (4415 adds a second ground net).
- **P3.2** **Why it proves a Kelvin tap.**
  - Every current entering that piece enters through P, and the piece's only consumers are the monitor and its bypass (a sink, or 0 at DC).
  - By the maximum principle, every node in it is at or below V(P) on the rail side, and at or above G(P) on the ground side.
  - So the monitor never sees more than the part does: V(M) − G(M) ≤ V(P) − G(P).
  - The floor is `floor(part minimum, VIT− minimum)` at the part's pins, the monitor-itself arm, with no residual term and no new figure.
  - The residuals act only in the safe direction for the floor:
    - IDD at most 500 nA (SBVS193D p. 7, §7.5);
    - RESET's source current, drawn through the tap;
    - the bypass on the sense branch, which delays detection by about R_tap · C. That is about 20 ns at 0.2 Ω and 100 nF, under the part's own response; a condition to name, not a figure.
  - **For the window (P1.3), the residuals act in the unsafe direction:** they lower V(M) under the minimum at U30's pin. The margin is 1 mV today: 3,303 − 145 = 3,158 against a release of 3,157. They are a condition to name, not a figure the fence lets me change.
- **P3.3** **The test is independent of distance.** An 83 mm tap that meets it is certified, and a 1 mm branch that joins mid-track is not. Placement is a question of routability, not part of the credit.
- **P3.4** **A part with more than one pad on the rail** (none bound today) is refused by name. A tap at one pad says nothing about the others beyond the existing "tied inside the load" convention. The ground side accepts any one of the part's ground pads under that convention. The piece must touch exactly one of the part's pads: a piece touching two of them can carry the part's own return current between them.
- **P3.5** **What `extract`'s connectivity gives today.**
  - `route::connectivity` is a geometric union-find over pads, tracks, vias, thermal vias and planes, and it retains nothing (`route.rs:4836`).
  - The tap check is the same union-find with one pad removed. It reads nothing more than connectivity reads.
  - `items` and `connectivity` are private in `route.rs`, which is 4415's file. The check either needs a read-only `pub` entry there (to agree at the stop) or a copy in `extract.rs` (a duplicate; lean against).

## P4. Sentinel-03 on HEAD

- **P4.1** Emitted at `6be7d1ee`, U32 is where 4413 left it (4414 moved no byte): about (75.4, 100.15), against U30 at (129.04, 36.8), about 83 mm apart.
- **P4.2** **Rail side:** refused. U32's pin 3 piece, with U30's pad 1 removed, holds L3 (the source) and other parts on `VDD_3V3_RF`. U31 is likely among them; it is 11 mm away.
- **P4.3** **Ground side:** refused. U32's pin 1 has its own via onto In1's GND plane (`route_ground`: each pad joins a via, or ground copper that already has one).
- **P4.4** The emitted board is otherwise unchanged by anything here.

## P5. Drawable versus certifiable

- **P5.1** **The copper model can certify a tap** (P3). The stop condition "the copper model can't certify a Kelvin tap" does not fire.
- **P5.2** **The router cannot draw one today**, on either side.
  - `route_net` grows the tree from the nearest tree node, mid-track included.
  - `route_ground` gives the monitor's ground pad a via, and C95's ground pad another.
  - Drawing a tap is router work in 4415's fence. It is the board follow-up's, or 4415's, by ruling.
- **P5.3** **No placement rule is required for the credit.**
  - `Owner`/`Anchor` and `place_anchored` (`pcb.rs:1495`) can express "U32 beside U30's pad 1" if wanted, for routability.
  - 4413's note that anchoring a second IC at U30 breaks the radio group is untested here.
  - So the `AET-WO-1325` stop does not fire, but it is named as a routability risk.

## P6. The planted cases (synthetic copper in scratch, since the engine cannot draw a tap)

| case | expected |
|---|---|
| (a) bound, tapped at U30's pad 1 and one of its ground pads | credited: U30 passes `floor(3000, 3003)` |
| (b) not bound, far, no tap | named, with today's text, unchanged |
| (c) bound, the sense pin on another net (`VDD_3V3`) | refused by name: the monitor's pin is not on the part's rail |
| (d) bound, the copper as emitted (no tap) | refused by name, naming the declaration and what the copper shows |
| (e) bound, the sense branch also feeding a load | refused by name: the piece holds another part's pad |
| (f) bound, the ground piece touching two of U30's ground pads | refused by name |
| (g) bound at a part the monitor doesn't drive | not expressible under (B); a validation refusal under (A) |
| (h) two parts bound to one monitor | refused by name in validation |

## P7. U31.B

- **P7.1** **U32 bound at U30 leaves U31.B named.** A tap at U30's pads says nothing about U31's VCCB pin. U31.B can be credited only:
  - by a tap at its own pads (one monitor cannot tap two parts: P3.1 makes the two pieces conflict);
  - by a second monitor;
  - or by a different, drop-bounded credit, out of this fence.
- **P7.2** **A drop-bounded credit for U31.B, an option only.**
  - TXU0304's VCCB minimum is far under 3,003 − 145 = 2,858 mV.
  - The rule would be V(P) ≥ VIT− minimum − drop(source → P), since V(M) ≤ V(source) by the maximum principle.
  - It would credit U31.B if `extract` bounded the drop to U31's pin. Today it does not (the load is U30 only).
  - For U30 itself it fails: 2,858 < 3,000, which is why U30 needs the tap.

## P8. Byte identity and the version bump

- **P8.1** **With the field absent, no emitted byte moves.** Every schematic, BOM and board is byte-identical, Sentinel-03 included: the binding changes the credit, not the drawing, until the board follow-up.
- **P8.2** **The version-derived bytes, after 4413's list:**
  - every committed specification's version line (about 40: `examples/`, the CLI and IR fixtures);
  - each topology's `specification_sha256`;
  - `boards/sentinel-01` and `-bench` (the specification sha in about 16 lines);
  - the hwdef fixtures (`.hwdef.dat`, `.defaults.parm`) and the svd-hal UI boards;
  - 4300j's spike specifications that tests read;
  - the solve digests;
  - the CLI README's example line.
- **P8.3** **Two items outside this fence move with the bump, for the stop:**
  - **`examples/sentinel-03.json`'s version line**, against the fence's "Not: `examples/sentinel-03.json`";
  - **Sentinel-01-bench's package**, whose FAB-NOTES.md and MANIFEST.json carry the specification sha. In 4413 they needed the architect's write dispatch.

  `ORDERED.sha256` holds 10 of 10 either way, since the bound files do not carry the specification sha.
- **P8.4** **A board's readiness verdict moves only where a part is bound**, which no existing board is. Sentinel-03 stays refused for U30 and U31.B, by today's text.

## P9. Size of part (2), under (B), for the stop

| piece | estimate |
|---|---|
| IR: the field, its validation, the bump | about 100 lines |
| `judged`: copper taps in, the bound arm | about 40 lines |
| the tap check, read-only in `route` or `extract` | about 150–250 lines |
| readiness and verify: extract's taps on the same board hash | about 60 lines |
| tests and planted cases, with a mutant per branch | about 400–600 lines |
