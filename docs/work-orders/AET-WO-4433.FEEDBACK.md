# AET-WO-4433 FEEDBACK: the join rule credits every pad KiCad joins; the finder stitches every F.Cu pour

Builder `aet1325`. Branch `wo/aet-4433-join-relief` from main `f6c212a1` (#575 merged). One stage.

## Rulings

- **Bus, 2026-12-29T15:55Z (the P2 stop):** "4433 is ruled (a), the lean one … Keep: item 1, the reader keeps absent apart from `0`; item 3, every F.Cu pour is examined; item 4, the docs; the P1 test through the real `extract::read`. Revert item 2's widening. A relief or absent SMD pad credits no piece, as in 4432's rule. … Kill M6, or name it as equivalent with the reason."
- **Bus, 2026-12-29T13:42Z:** "Step 0 is accepted … P1, accepted: the 'unreadable zone' refusal is `extract`'s existing `UnmodelledCopper`. No new refusal code. The test pins it through the real `extract::read`. P2, accepted: measure KiCad's default once in the image … both island rows should go. If the fill disagrees, stop."

## F1. Step 0 (posted 13:19Z, read-only)

- **No shipped board has a keep-out-stranded piece in a second F.Cu pour.** Sentinel-03 is the only shipped board with an F.Cu pour. Its second, `GND_PWR`, is the L x ≤ 67.05 or y ≥ 121.6. The only F.Cu keep-out (sense U32.1) lies in x 70.65–119.925, y 45.45–100.15, so it is 3.6 mm clear in x and 21.45 mm in y.
- **The zone's connection is not a field `extract::read` reads; it refuses one.** Copies of Sentinel-03 `4965fb81` with `(connect_pads (clearance 0.5))`, `connect_pads yes` or `connect_pads no` on GND F.Cu each exit 3 `UnmodelledCopper`: "zone has `connect_pads`, which the bound does not read". A footprint's own `(zone_connect 2)` is refused the same way. The judge's stitches reach a board file only through `extract::read_tree` (`route::connectivity`, after the allowlist).
- **Shipped Sentinel-03 writes no absent and no `1`** on a pour-net pad: GND smd `0` 48, `2` 58; GND_PWR smd `0` 5, `2` 21, thru_hole `2` 1.

## F2. What was built

1. **`route::read`:** an SMD pad with no `zone_connect` reads `Some(Relief)`, the zone's own connection, which is KiCad's default relief on every board the bound reads. `0` still reads `None`. Through-hole pads are as before.
2. **`pour`'s join rule: built, then reverted by the ruling.** `3d330be9` widened `fill_joins` to `drilled || join.is_some()`, crediting relief and absent SMD pads. P2 (F3) showed that wrong, and `b5992527` restores 4432's rule, `drilled || join == Some(Solid)`. The docs state why: a relief joins along its spokes only, and a pad that joins nothing else of its net keeps no piece. This errs toward stranded: a needless stitch or note, never a missing one.
3. **The finder runs on every F.Cu pour** (`pour::f_cu_pours`, in the stack's order), each on its own net's plane. Each later pour sees the earlier pours' stitches as board vias, and its judges are given all of them.
   - The judge accepts a one-layer stitch on any F.Cu pour's net.
   - With one F.Cu pour its two texts are byte-identical. With several, the first reads "only a stitch of `GND` or `GND_PWR`, an F.Cu pour's net, may be".
4. **The docs** on `stitches`, the join rule and `Pad::join` say what the rule now does.
5. **Tests** (`aethelgard-eda` lib, each under 0.1 s):
   - the SMD relief case in `pour::tests::a_pad_joins_a_piece_only_if_the_fill_joins_the_pad`: since the ruling, the piece is still the finder's (reported), as for `0`;
   - the reader's four SMD readings (absent, `0`, `1`, `2`) in `route::tests::reading_refuses_what_the_router_does_not_model`;
   - `pour::tests::a_zone_s_own_connection_is_refused_by_the_reader` (P1): two `connect_pads` forms and a footprint `zone_connect`, through the real `extract::read`, by kind and text;
   - `pour::tests::a_second_f_cu_pour_s_stranded_piece_is_stitched_or_reported`: `walled` renamed `GND_PWR` behind a first `GND` pour, stitched exactly as `GND`'s, with and without its leg;
   - `pour::tests::two_f_cu_pours_each_stitch_their_own_piece`: two pours that each strand a piece, each stitched as alone, and the board with both stitches passes `connectivity`.
   - `pour::tests::a_two_pour_board_refuses_a_via_no_pour_derives` (from the adversarial pass): a via of no pour's net, and an underived `GND_PWR` via, each refused with its text.

## F3. P2: KiCad's default connection, measured

`spike/4433/p2.sh`, pinned image, `check fill` rc 0, on Sentinel-03 `4965fb81`, with C95.2's `zone_connect 0` removed (absent) and C2.2's written `1`. Every row matches `ci/expect/s03-bound-fill.tsv` except these:

| row | pinned | P2 |
|---|---|---|
| base `touch C2.2` | no | yes |
| base `touch C95.2` | no | yes |
| a3 `touch C2.2` | no | yes |
| a3 `island GND F.Cu` (76.4, 97.9) | 3.252 | 3.393 |

- **KiCad joins an absent pad** (the zone's default connection) **and a `1` pad.**
- **Neither island goes.** C95's piece grows by the relief and pad, but stays an island: C95.2 joins nothing else of GND. C2's island (87.4, 98.5), 0.546 mm² (credited at 4432's step 0 to C2.2 and C29.2), is unchanged: the relief joins C2.2 to another piece.
- **So a pad the fill joins does not join every piece within `THERMAL_GAP + reach`:** a relief joins along its spokes, and a pad that connects onward to nothing keeps no piece.
- **The WO's item 2 credited both pieces,** the wrong direction (a missing stitch). STOPPED on the bus at 15:18Z; ruled (a) at 15:55Z: item 2's widening reverted (F2.2).

## F4. What moves

**Nothing moves.** `final`'s host half (`spike/4433/final-host.sh`, the CLI at the head, `b5992527`, after the ruling; also at `a134d1b2`, with item 2's widening, with the same result) emits every shipped spec. Each matches 4432's `final` (main's boards): the same exit code, error kind, notes and board hash.

| spec | exit | board |
|---|---|---|
| sentinel-01 | 0 | `465568c9` |
| sentinel-01-minimal | 0 | `ee75d595` |
| sentinel-01-ext-bmp581 | 0 | `a03f95dc` |
| sentinel-01-bench | 0 | `58918e0d` |
| sentinel-02-bench | 0 | `dad48756` |
| sentinel-03 | 0 | `4965fb81` |
| sentinel-02-bench-hse8 | 2 (`DrawsNoBoard`) | none |
| invalid-zero-domain | 2 (`ZeroNominalVoltage`) | none |

Sentinel-03's stack has two F.Cu pours (`GND`, then `GND_PWR`, `stack::beside_gnd`), so the finder now runs a `GND_PWR` pass there too. Step 0 found it strands nothing, and the board and its notes are unchanged. No board pin moves.

**One test pin moves**, found by the gate's first run on `b5992527` (F8): `readiness_tier1`'s `the_bound_board_stitches_its_stranded_ground_and_a_planted_stitch_is_refused_by_name`.
- Its planted `VDD_3V3` via is refused as before, but the text now names both pours' nets: "only a stitch of `GND` or `GND_PWR`, an F.Cu pour's net, may be".
- The old text was "only a stitch of `GND`, the F.Cu pour's net".
- Its board is a split ground, with two F.Cu pours. The reviewer and I had both read it as one-pour, and I missed it before the gate.
- Re-pinned in `e3a8aa33`. 4427's FEEDBACK quotes the old text as a record of that time, and is left as it is.

## F5. Mutants (one per guard this WO adds; tests `pour::tests`, `route::tests::reading_refuses…`)

| id | guard | mutant | killed by |
|---|---|---|---|
| M1 | `route::read`: absent SMD `zone_connect` is the zone's relief | `None => None` | `route::tests::reading_refuses_what_the_router_does_not_model` |
| M2 | `fill_joins` credits relief (built, then reverted) | `== Some(Solid)` (4432's rule) | `pour::tests::a_pad_joins_a_piece_only_if_the_fill_joins_the_pad` |
| M2r | `fill_joins` credits only solid, after the ruling | `join.is_some()` (the widening) | the same test's SMD relief case (`Stitching { vias: [], left: [] }`) |
| M3 | the finder runs on every F.Cu pour | `.take(1)` | `a_second_f_cu_pour_s_stranded_piece_is_stitched_or_reported` |
| M4 | the judge takes any F.Cu pour's net | `pours[..1]` | `a_second_f_cu_pour…`; `two_f_cu_pours_each_stitch_their_own_piece` |
| M5 | the judges are given the earlier pours' stitches | `given = mine` | `two_f_cu_pours…` (the second pour `Capped { refused: true }`) |
| M6 | the earlier pours' stitches are on the board the later pour is judged on | line removed | **equivalent** on every board the engine writes (below) |
| M7 | the judge refuses a one-layer via of no pour's net | `if false` | `a_two_pour_board_refuses_a_via_no_pour_derives` |

- Each kill's log was read: the named test fails on its assertion. M1–M4 ran at `3d330be9`, before the twin existed; M5 and M6 survived there and were rerun at `a134d1b2`, M7 at `aad6b293`, M2r at `b5992527`.
- **M6 is named as equivalent, as ruled ("kill M6, or name it as equivalent with the reason").** The line matters only where an earlier pour's stitch is within a via's clearance of a later pour's candidate, or stands in the later pour's plane.
  - **Neither can happen on a board the engine writes.** Two F.Cu pours come only from a split ground (`stack::beside_gnd`). The pcb draws the same split on every copper layer: on Sentinel-03, `GND` x ≥ 67.25 and `GND_PWR` x ≤ 67.05, 0.2 mm apart, which is the board's clearance.
  - `fits` puts a stitch only where its via, grown by the clearance, lies inside its own net's plane region, and that region is its own pour's.
  - So an earlier stitch's copper is at least the clearance inside its own region, and a later candidate's inside the other region: at least 0.6 mm apart, with neither in the other's plane.
  - **It could matter only with two nets' F.Cu pours over one area,** which the engine does not write. I planted that (`GND_PWR` pour and plane over the whole twin), and the later pour found no piece inside the earlier's wall: a piece is stranded only within walls of its own net's copper, and those are the other pour's obstacles. That test had no case to hold, so it was removed.
  - The line is kept for such a board.

## F6. Adversarial pass

A fresh subagent, given the diff and the rulings, read-only. Its findings and what was done:

1. **"Sentinel-03 is not a single-pour board"** (`GND_PWR` F.Cu, `beside_gnd`). True, and known: step 0 measured that pour clear of the keep-out, and `final` (F4) shows the board and notes unchanged.
2. **The relief credit could move a `GND_PWR` pass.** Moot since the ruling: a relief or absent SMD pad credits no piece.
3. **The work bounds are now per pour.** The docs on `MAX_JUDGED` say so; a per-board budget is in the backlog.
4. **The two-pour refusal texts were untested,** and a judge that accepted any net passed. Fixed: `a_two_pour_board_refuses_a_via_no_pour_derives` pins both texts, and M7 is killed by it.
5. **Stale one-pour wording** in `judge.rs`'s stitch comment and `stitches`' doc. Fixed.
6. **Order between pours** (an earlier pour's pass does not see a later pour's stitches): the reviewer found no failing case. The final judge sees all of them.

Claims it tried and could not break: no other reader of `Pad::join` moves (the raster, `supply` and `grid::join_of` see no change for SMD pads); Sentinel-03's order and the single-pour texts are unchanged; the judge and the finder agree on the cases tried.

## F7. Reduction pass

Reduction pass (diff): −0 net · 1 duplicate removed (the F.Cu pour lookup, in the finder and the judge, now `pour::f_cu_pours`: 4427 FEEDBACK's reduction finding) · 0 dead paths removed · 0 protected kept · 1 finding below (backlog).

## F8. Gates

**The suite** (`ci/prepush.sh`, the tiered gate) on `e3a8aa33`: every step passed, 3,760 tests in 208 binaries, none failed.
- **Host:** the route, ceiling, prepush, s03-expect and shard fixture tests.
- **Image:** fmt; clippy with and without `with-tools`, and on the bridge; `shard.sh plan`; and every touched tools-only row, including `readiness_tier1` 27/27 (162 s) and `via_ring_tier1` 11/11 (1,114 s).
- **Host:** `ci/gates.sh run`.

**The run before it,** on `b5992527`, was red on `readiness_tier1`: the moved pin in F4, re-pinned in `e3a8aa33`.

**Earlier, on the host:** the eda lib suite 320/320 at `aad6b293`, and pour's and the reader's tests 18/18 at `b5992527`. A gate queued on `5aa5aa13` was cancelled at the P2 stop, before it ran a step.

**New tests and weights:** each new test runs in under 0.1 s on the host, so none needs a `test-weights.tsv` row.

## Backlog

- **The spoke model** (ruled into the backlog 15:55Z): a pad joins a piece only along its spokes, and only if the pad connects onward. It needs its own KiCad measurement: P2's two pads are its first two cases. Until then, a relief or absent SMD pad credits no piece.
- **The same lone-pad fact for solid pads under 4432's rule:** a solid SMD pad that joins nothing else of its net keeps no piece either, yet `fill_joins` credits it. 4432's step 0 found no such case on Sentinel-03 (every piece agrees with KiCad's fill).

- **#579's independent review (18:35Z): clean, no B or S findings.** Its N1 and N2 are fixed as comments in the last commit: the raster's assumption that F.Cu pours lie apart, and the reader's absent setting on `check`'s direct reads. Its N4 confirms the two backlog rows that follow.
- **A stitch note does not name its pour's net.** It says "the F.Cu pour's piece". On a split ground a `GND_PWR` note reads the same as a `GND` one. Naming the net moves Sentinel-03's pinned notes, so it is a separate change.
- **The finder's work bounds** (`MAX_ITEMS` placements, `MAX_JUDGED` judge calls) are now per F.Cu pour, so the whole board's bound scales with the pour count. The stack declares that count (2 on Sentinel-03, whose second pour strands nothing). A per-board budget would need the bound threaded through the two passes.
