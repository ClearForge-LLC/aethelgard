# AET-WO-4415d: results against `PREDICTIONS-d.md`

2026-11-30, built to the 10:47Z ruling (Q-d1–Q-d5 as leaned, 380–540 lines) and the 13:15Z BUILD. The branch `wo/aet-4415d-split-charge` has `main` `fa63cd95` merged in (`991bb059`). The plan (`f0f93013`) is unchanged; where a prediction missed, it says so here.

## What was built

- **In `supply.rs`:**
  - `joins(board, n1, guarded)`: the bridge count J and its parts, and the joins' `GND` pads. It refuses `GroundSplitLoadPin` and `GroundSplitUnjoined`.
  - `ends(board, n1, at)`: the named parts' ground pads, on either net.
  - `split_charge(…)`: the case table. `charge()`'s arithmetic is shared through `at_most`.
  - `ground_pin`: one place for "PGND on a buck, GND otherwise", now used by the battery loop too.
  - `grounds`, and `power_ground`, which is `None` until stage e (Q-d4).
- **`Gate` gains `split`** (the net, J, and the parts), and **`Other` gains `condition`**. The CLI writes `ground_split` and `condition` only when present.
- **With `power_ground` `None`,** `supplies()` runs today's code on today's sets. The split arms are 30 lines of glue, unreached until e (FEEDBACK F18).

## The predictions

**D1. INV-08: 225 of 225 rows identical, as predicted.**
- The 195 committed specifications were emitted and extracted by two release binaries, and every row matched: emit files, stdout and stderr, and the exit code.
  - `main` `fa63cd95` was built from a fresh `git archive` tree.
  - d's head `52237f24` was built in the worktree.
- The baseline is `fa63cd95`, not the `a972a614` the plan named: `main` moved, and the 13:15Z ruling said to merge it. Each side was built and run here rather than trusted from stored rows.

**D2. The planted cases: all held but one, case 5, which missed.** The cases are in `supply.rs`'s tests, six of them. The stub answers each `GND` pad's bound by its number; one case reads real copper.

| # | Predicted | Measured |
|---|---|---|
| 1, 2 | 0, the condition naming R70; J = 1 | as predicted |
| 3 | its entry's bound, no condition | as predicted (12 mΩ) |
| 4 | I · R(R70.1, b), named | as predicted (30 mΩ, with the condition) |
| 5 | **J6.6 on `GND`: R(J6.6, b), J = 1** | **missed.** J6, with ground pins on both nets, is itself a join, so J = 2 and the charge is 1 × max(R70.1, J6.6) = 30 mΩ. The build is right by the ruled join rule (any part with pads on both nets, as for a capacitor, Q-d2); the prediction overlooked that J6 is such a part. FEEDBACK F20 |
| 6 | `GroundSplitUnjoined`, naming `GND_PWR` | as predicted |
| 7 | J = 2, both named; 1 × the larger | as predicted (45 mΩ; "R70, C99") |
| 8 | J = 3: 1 × and 2 × the largest | as predicted; 2 × 45 mΩ is past the load's 65, so charged at 65 with no condition |
| 9 | `GroundSplitLoadPin`, naming the pad | as predicted (the shared module M1's pad) |
| 9a | a 4-pad part as the only join: J = 2 | as predicted |
| 9b | no exit pad: R11, named | as predicted |
| 9c | a child on the power ground under a logic domain: ≥ R(R70.1, b) | as predicted, at the seam (the reference choice in `supplies()` is e's to reach) |
| 10 | a `GND` track across the power ground's copper refused by `route::check` | as predicted, on planted copper |
| 11 | every charge ≤ I · R11 | as predicted; 2 × M past R11 is charged at R11 |

- **Case 4 on read copper:** a `GND` track from the return pin to R70.1, and U6 entering on the power ground. The charge's entry bound equals R70.1's own bound from `entry_bounds`, solved alone.
- **Added by the adversarial pass:**
  - a mixed entry whose `GND` pad is the worse;
  - a `GND`-only entry leaving on `GND` and at no pad;
  - a crossing exactly at the load's bound (no condition);
  - an exit on both nets;
  - a join with two pads on one net and one on the other;
  - a pad with no net under no power ground;
  - one join with an unreadable pad, beyond to beyond (no solve, 0).

**D3. Time: no change, as predicted.**
- The whole hash list (195 emits and their extracts) took 1,415 s on `main` and 1,440 s at d's head, one run each on a shared Furnace: +1.8 %, within the box's run-to-run noise.
- No committed board has a power ground, so the split path never runs.

**D4. Size: inside the ruled band's top, under the stop.** Against `991bb059`:
- code: 245 added in `supply.rs` (20 removed), plus 7 in the CLI's writer;
- tests: 338.
- So about 590 added, 570 net. D4 predicted 190–270 code (met) and 190–270 tests (missed: 338). The adversarial pass's planted cases are about 55 of the excess, each with a mutant.

**D5. Mutants: 24 of 24 killed** (`mutants-d.py`; run 1 had 18 of 18, and the adversarial pass added 6). The four join mutants were run again after the reduction pass moved their lines: all killed.
- The choice of references in `supplies()`'s split arms (the children, the exits, the guarded list) has no planted reach until e. Its mutants are e's to kill.

**D6. No committed specification has the undercharge.**
- Of 195 specifications, 7 declare power. 3 declare `drop_limits`, 2 of those with a `GND` plane, and neither has a regulator fed from another regulator's output.
- The one chained tree, `sentinel-02-power.json` (U12 from `VDD_3V3`), has no `GND` plane, so the gate charges no other current there.
- The sweep was wider than D6 predicted it would need to be (any chained regulator under the gate, not only a child under a limited domain). FEEDBACK F19.

## The passes

- **Adversarial:** a fresh reviewer read the commit from git objects.
  - **The None path:** it confirmed it byte-for-byte by inspection, ahead of D1's run.
  - **Arithmetic and condition:** it confirmed the arithmetic. It also confirmed the condition is attached exactly when a credit below R11 rests on the off-board assumption.
  - **One latent bug, fixed:** the judged regulator, if fed from another domain, was an entry of that domain's load at the return pin itself.
  - **Six test gaps:** closed, each with a mutant.
- **Reduction (diff):** −18 net (FEEDBACK).
