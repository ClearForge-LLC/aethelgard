# AET-WO-4415e: results against `PREDICTIONS-e.md`

2026-12-03/04, built to the 19:53Z BUILD and the rulings at 20:39Z, 21:46Z and 22:46Z, from `main` `2ceb5b06`. Stage e is two PRs: e1, the block (#474), and e2, the currents, stacked on it. Where a prediction missed or a ruling changed the plan, this file says so.

## What changed after the predictions

- **The split (ruled 20:39Z).** As predicted, e ran past about 600 lines, so it is two PRs, e2 stacked on e1. At the 21:46Z re-count, e1 with the tie's rating came to about 660 lines. The rating and its plants moved to e2 (agreed 22:46Z).
- **Q-e1, ruled (b) at 21:46Z.** `emit` refuses a declared split, `GroundSplitUndrawn`, naming the tie and each member, until g.
  - My lean (a) was withdrawn: admit the block, and name the undrawn tie in a note.
  - e2's end-to-end case became that refusal, run through the CLI. It is in e1.
- **`GroundSplitUndeclared`** is not built (ruled 20:39Z; FEEDBACK F22).

## The predictions

**E1. INV-08: held.**
- `main` + the bump alone (no block code) gives 225 rows from a release build.
- e1's code (`b0bf1f8f`) and e2's (`2594ae31`) each give 225 of 225 identical, each from a release build of its own archive.
- `main` → bump moved only named version lines: 80 files by version or sha lines alone (`moved-by-version.txt`). The 12 hand edits are listed there.
- `ORDERED.sha256` holds 10 of 10.
- S01-bench's package was re-bound by its binding lines alone, locally, for the architect's write dispatch to replace.

**E2. Each IR refusal is reached by a planted specification: held.**
- Sentinel-03 is accepted with J6–J8 on the power ground. Their crossing is DESIGN's 613 mA, measured; with them on `GND` it is 2,613 mA, refused.
- The tie's rating in e2 also plants:
  - a port and a child (2,857 mA);
  - a port with ground pins on both nets, on a member's rail and on a non-member's;
  - a port with no ground pin;
  - a member LDO child with its ground current.

**E3. The glue's mutants (F18): partly. 9 of the 12 listed are killed on planted boards; 3 have no planted reach until g (FEEDBACK F26).**
- Killed through the helpers `supplies()` calls:
  - 1, the net: now `ground_split::net`, IR-tested;
  - 2–3, the guard;
  - 4–6, the children and the exit;
  - 7–8, the battery's ends;
  - 9–10, the dispatch, now one helper;
  - 12, F21.
- Unreached, and named: 11 (`Gate::split`), plus two lines the build added, the net's board spelling and `n1` taken from the split.
  - Under (b) no emitted board carries the power ground, and eda's tests cannot call `supplies()` (no pin table; no JSON under `workspace_shape`).
  - **Before (b), an emitted s024l with a power ground was read end to end:** the split was written from the copper, `/GND_PWR`, J = 2. All three lines were reached then, unmutated.

**E4. F21's two cases are refused, `GroundSplitChildUnread`: held.**

**E5. No committed board's verdict moves: held** (E1).

**E6. Size: missed.**
- The prediction was about 530 lines, band 450–650.
- Built, at the re-count:
  - e1: 226 code lines and 219 test lines;
  - e2: 235 code lines and 278 test lines.
- That is about 960 lines in all. The predicted midpoint left out the version hand edits (about 44), the rulings' refusal and its plant, and the adversarial plants (about 110).

## Found on the way

- **The tie's crossing current needed the current's two returns, not membership alone** (FEEDBACK F25).
  - A port with ground pins on both nets, or with none, crosses whichever its source is on.
  - An LDO child adds its ground current.
- **The emitter draws the power ground as a label, `/GND_PWR`,** so the gate reads it through `stack::board_net`.
- **F20 is wider (F24).** The SM04B footprint's mounting pads are on `GND`, so a split port is a join.

## The passes

- **Adversarial:** a fresh reviewer read both commits from git objects.
  - Fixed: two undercounts, the mutant script's stale anchor, and an end-to-end assertion a mutant would have passed.
  - Recorded: the rest are FEEDBACK F27.
- **Reduction (diff):** 1 duplicate removed (the members as structs). 1 dead path removed (the radio clause). The planted JSON goes through helpers (−26).
- **Mutants: 32 of 32 killed** (`mutants-e.py`, one per new guard of e): 9 in the supply glue, 2 for F21, 8 in the block (`GroundSplitMemberTwice` from #474's review), 10 in the tie's rating, 3 in `emit`'s refusal. e1's 12 were run on #474's code too.
