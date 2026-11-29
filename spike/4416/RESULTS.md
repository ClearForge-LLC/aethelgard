# AET-WO-4416 part (1): the predictions, scored

2026-11-29, on `wo/aet-4416-monitor-binding`. The predictions are `df00796d` (`PREDICTIONS.md`, unedited since).
- **The binary:** release `aethelgard` at `6be7d1ee`, copied to `~/.cache/aet-4416/bin/aethelgard-6be7d1ee`.
- **The probe:** `probe/tap.rs`, run as a scratch integration test of `aethelgard-cli` and never committed there. It reads a board through the public `extract::read` and computes the tap test of P3.1 on the public `route` types. No engine file was changed.
- **The outputs:** `out/`.

**Score.**
- **Wrong:** P3.1's join rule; P3.5; P9's size; P8.2's count (44, not about 40).
- **Missed:** the outer-layer ground pours (P4.3, P5.2).
- **P8.1 and P8.4** are measured at the stop's head, and are re-run in part (2).
- **Every other prediction held.**

| # | prediction | result |
|---|---|---|
| P1.1 | the credit reads the declaration alone; `judged` names every driven part unconditionally (`supervisor.rs:520`); readiness reads no board | **held** (code read, both surveys) |
| P1.2 | nothing on the copper mentions a monitor; `VDD_3V3_RF`'s drop is L3 → U30 | **held**: the load is U30 (`supply.rs:1525`); the committed extract outputs (`spike/4310/out/s03-extract-3c.json`, `spike/4413/out/rail3-extract.json`) solve no U32 pad |
| P1.3 | the window is judged at a pin no copper bound reaches | **held** (code read): `rail_minimum` uses the source-to-U30 limit as U32's pin |
| P1.4 | the release floor involves no rail monitor | **held**: `reset_min − drop` on the MCU's rail |
| P2.1 | a field is needed | **held, and stronger**: readiness runs before any gate in `--fab-out` (`verify.rs:2516`, `4300k` (c)), so it never sees the copper. Only the declaration can tell the copper gate which tap to judge |
| P2.2, P2.3 | lean (B), on the part's row; 32 → 33 | stand, for the ruling |
| P3.1 | the cut at the guarded pad | **held in principle, wrong in its joins.** The first prototype refused the correct tap (a), because two tracks that both end inside U30's pad joined each other. **Copper inside P's pad is the pad:** two items join only where their copper meets outside P (`out/m2-…`) |
| P3.2 | the maximum principle gives V(M) − G(M) ≤ V(P) − G(P) on a tap; no residual for the floor | **held** (argument; no figure needed) |
| P3.3 | independent of distance | **held**: (l), an 83 mm Kelvin tap, is certified; (k), a branch joining 1 mm from the pad, is refused |
| P3.4 | a piece touching two of the part's pads is refused | **held**: (f) |
| P3.5 | "the same union-find with one pad removed; it reads nothing more than connectivity reads" | **wrong.** `route::connectivity` joins a track only where its end lies in another item (`route.rs:4862-4881`). Under that rule a load's track crossing the sense trace mid-body is not a join, and (m) is certified falsely (`out/m3-…`, the "ends" half). **The tap test must join by overlap.** It needs no change to `route.rs`: the probe uses only the public types |
| P4.1 | U32 about 83 mm from U30 | **held**: U32's origin (75.4, 100.15), U30 (129.09, 36.81), 83.0 mm; U31 11.0 mm from U32 |
| P4.2 | the rail side refused, the piece holding L3 and U31 | **held**: 12 other pads, L3.2 and U31.14 among them, 124 tracks and 24 vias (`out/m1-…`) |
| P4.3 | the ground side refused, U32.1 on its own via | **held**: U32.1's track runs to its own GND via at (73.75, 98.25). **Missed:** Sentinel-03's GND is also poured on F.Cu and B.Cu across the outline (below) |
| P4.4 | the emitted board unchanged | **held**: the probe's board has the baseline's hash, `cfd948e5…` |
| P5.1 | the copper model can certify a tap | **held,** with the overlap join and the pour rule |
| P5.2 | the router cannot draw one | **held, and worse.** With a buck declared, GND is poured on every outer layer that no plane fills (`stack.rs:503`, `4300k` (a) (ii-a)). KiCad's refill joins same-net copper, so a ground sense trace on F.Cu or B.Cu is flooded into current-carrying ground. The trigger is any thermal pad (`stack.thermal`), and U30's pad 19 declares thermal vias. So **on every board carrying the radio module, a ground tap is undrawable without a pour keep-out around the monitor, its bypass and its tap.** That is pours, 4415's fence. Planted (n) is refused by the test's pour rule (KiCad's fill was not measured) |
| P5.3 | no placement rule required | **held** (the credit is distance-free); anchoring U32 at U30 is untested |
| P6 (a)–(f) | as tabled | **held**, once P3.1's join was fixed: (a) credited; (b)/(d) copper refused on both sides; (c) `WrongNet`; (e) the piece holds X.1; (f) the piece holds U30.19 |
| P6 (g), (h) | validation | design only, part (2) |
| (after the stop's review) | the probe joined no pad–via, via–via or pad–pad pair | **fixed**: a via in U32.1's pad with no track was a missed join (the class of (m)). With the arms added, planted (p) is refused, and every earlier verdict is unchanged |
| P7.1 | U31.B stays named | **held** (analysis) |
| P7.2 | a drop-bounded credit would pass U31.B | **held**: U31.B's judged minimum is TXU0304's VCCB operating minimum, 1,080 mV, so it needs a drop to U31.14 of at most 1,923 mV. U30 fails it (2,858 < 3,000) |
| P8.1, P8.4 | no emitted byte moves | **held at the stop's head** (`out/inv08-compare.txt`). All 44 specifications emit and solve byte-identical to `6be7d1ee`, except emit's stdout, which names its own `--out` path. Part (2) re-runs the comparison against the same baseline |
| P8.2 | about 40 specifications move | the count is **44** committed specifications (27 drawn, 17 refused), not 43 |
| P8.3 | `examples/sentinel-03.json`'s version line and S01-bench's package move with a bump | stand, for the ruling |
| P9 | the tap check 150–250 lines | **wrong, low**: overlap geometry in exact integers, with pours, is about 300–400 lines |

## Facts held nowhere

- **U30's EN input current over temperature.** Only 50 nA at 25 °C is held (radio-parts, Table 6-3). It enters only the window's residual (P3.2), never the floor.
