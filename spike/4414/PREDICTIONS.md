# AET-WO-4414 (1): predictions, committed before any measurement

Written 2026-11-28T23:41Z on `wo/aet-4414-emit-cost` from `main` `c7b975bd`. Nothing has been timed or run yet, and no earlier emit output has been opened. The only inputs are the code on `main` and the work order's grounds: 103.3 and 107.1 s on `86a1f280` (specification 31), and 143.7 and 147.1 s on the `4413` build (specification 32), measured by the 4310a builder on Furnace.

`RESULTS.md` scores each line here against what was measured. A prediction that misses stays as written.

## The stages, fixed now

The 15 % test of §7 is applied to these stages, and to no slicing chosen after the data.

| id | stage | runs |
|---|---|---|
| S1 | `place`: `validate`, `design`, `Stack::of`, `RingRule`, `bound_holds` | once |
| S2 | `pcb::placed`: placement and compaction | once |
| S3 | `extract::lines` | once |
| S4 | per rung: footprints clone, `join`, `part_of` (the same on every rung and step) | each (step, rung) |
| S5 | per rung: `Router::new` (grid, escapes) and `arrays` | each (step, rung) |
| S6 | per rung: the declared pairs | each (step, rung) |
| S7 | per rung: the net queue (searches, rip-ups) | each (step, rung) |
| S8 | per rung: the stitched fills' zone loop | each (step, rung) |
| S9 | per rung: the final `judge_work`, `check`, `connectivity`, `pairs` | each (step, rung) |
| S10 | per rung: `copper` and `sexpr::write` | each (step, rung) |
| S11 | per rung, serial after the step's threads join: `extract::read` (a re-parse of the rung's text) | each (step, rung) |
| S12 | per rung, serial: `extract::bound` and `pour::joined` | each (step, rung) |
| S13 | `with_ladder_record`, `write_sheet`, the BOM, the CLI's writing of files | once |

A step's wall time is about its slowest rung's S4–S10 (the 8 rungs run on 8 threads), plus the sum of its 8 rungs' S11–S12. Its CPU time is the sum over all 8.

## P1: where the 40 s goes

- **P1.1 (lean, about 60 %): specification 32 reaches one more pour step than specification 31.** `laddered` returns at the first step with a fitting rung, and each step routes all 8 rungs. The extra step alone accounts for at least 60 % of the increase.
- **P1.2 (the rival, about 30 %):** the same number of steps, with each rung heavier: more router work (S7, S8) for U32, C95 and `/U32_RESET`, or more rip-ups.
- **P1.3 (about 10 %):** the increase sits outside the ladder (S1–S3, S13).
- Whichever holds, the counts decide it, not wall time: the steps tried, and each (step, rung)'s work units and rip-ups.

## P2: the profile on `main` (specification 32)

- **P2.1:** uninstrumented, 135–155 s on a quiet Furnace; the instrumented run is within 3 % of that, with the same three files' bytes.
- **P2.2:** S7 + S8 + S9, the router proper on the slowest rung, is at least 60 % of the wall time.
- **P2.3:** S9, the final checks, is 10–25 % of a rung's time.
- **P2.4:** S11 is 0.5–2 s per rung. That is 4–16 s of serial wall time per step, and 10–25 % of the emit.
- **P2.5:** S2, placement and compaction, is 5–20 s, run once.
- **P2.6:** S1, S3, S4, S10, S12 and S13 are each under 2 % of the emit.
- **P2.7:** the rung chosen and its step are as recorded in the committed `boards/sentinel-03` output on `main`. I do not know the step yet.

## P3: the profile on `86a1f280` (specification 31)

- **P3.1:** uninstrumented, 95–115 s.
- **P3.2:** S1, S2, S3 and S13 are within ±15 % of `main`'s.
- **P3.3:** if P1.1 holds, each rung's work units at steps both builds route are within ±15 % of `main`'s.

## P4: the three binaries in `gates`

- **P4.1:** `radio_tier1` emits Sentinel-03 once.
- **P4.2:** `emit_tier1` emits Sentinel-03 once or twice: its every-example test, and a `verify` that emits in-process.
- **P4.3:** `battery_sag_tier1` emits Sentinel-03 once or twice: `verify --fab-out`, and a second spec it derives from Sentinel-03 (line 115).
- **P4.4:** in each binary, Sentinel-03's emits are at least 70 % of the binary's time on Furnace.

## P5: the options, before the profile

Each keeps every emitted byte by construction. None changes `RUNGS`, the ladder's selection, a rule or a refusal.

- **O1, judge each rung on its own thread:** move S11 and S12 into the rung's thread, keep the results by index, and choose as today. Predicted saving on Furnace: 7/8 of S11 + S12 per step, so 10–20 % of the emit. On a 4-core runner, less.
- **O2, hoist the rung-invariant work:** compute S4 once per emit, not per (step, rung), and S5's grid and escapes once per step, if they are pure functions of the board. Predicted: under 3 %, since S4 and S5 are small. Below the reduction pass's 1 % floor, it is removed.
- **O3, router inner loop:** allocations and data structures in S7, S9 and S10 that keep every search's order and tie-breaks (no `HashMap` iteration, no parallel reduction). Predicted: 10–30 % of S7 + S9, if a hot spot exists. Unknown until profiled.
- **O4, drop the write-then-reparse round trip:** judge the rung from the router's own `Routed` rather than re-reading its text. **This needs a ruling:** `RUL-20`'s wording is "the router consults the judge's arithmetic". Predicted: the S11 share. Not a lean.
- **Not options, stops:** skipping or short-circuiting a rung, or starting at a later step. `Ladder.unrouted` and the refusal choice (`nearest`, `today`, `first_error`) read every rung of a step, so either can move bytes or change a named refusal.

## P6: the gates runner

- `ubuntu-latest` has 4 vCPUs, and `gates` runs `cargo test` with libtest's default of 4 threads. An 8-rung step there costs closer to the sum of its rungs than to the slowest. A saving in S7–S10 therefore buys about 2–4× more on CI than on Furnace's 20 cores, and O1's saving buys less. The profile takes one run pinned to 4 cores (`taskset -c 0-3`) for this.
