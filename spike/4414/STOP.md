# AET-WO-4414 (1): STOP, with the table and the options

Stopped 2026-11-29 after part (1), as §1 and §7 require. No crate on the branch has changed. The measurements are in `RESULTS.md`, and the predictions they score in `PREDICTIONS.md` (`c3ae9ae5`).

## The table

Furnace, 20 cores, quiet (see `RESULTS.md` for the host). Means of three plain runs per build; stages from the instrumented runs, which hash identically.

| | spec 31 (`86a1f280`) | spec 32 (`main` `c7b975bd`) | Δ |
|---|---|---|---|
| **emit wall** | **89.8 s** | **124.9 s** | **+35.1 s (+39 %)** |
| emit CPU | 302 s | 502 s | +200 s (+66 %) |
| placement, compaction, `extract::lines`, sheet, BOM | 0.2 s | 0.1 s | 0 |
| pour steps routed, rung chosen | steps 0–1, rung 7 at step 1 | the same | 0 |
| step 0: slowest rung, and its wall | rung 3, 22.1 s | rung 0, 50.9 s | **+28.8 s** |
| step 1: slowest rung, and its wall | rung 6, 57.1 s | rung 3, 63.4 s (refused at the work bound) | **+6.3 s** |
| serial judging (`extract` `read`, `bound`, `pour::joined`) ×2 steps | 9.9 s | 9.3 s | −0.6 s |
| router work, 16 rungs | 1,686 M units | 2,768 M units | +64 % |
| rip-ups, 16 rungs | 2,210 | 3,543 | +60 % |
| CPU in `remap` (one full rebuild per `rip`) | 140.2 s | 250.3 s | **+110.1 s (55 % of Δ)** |
| CPU in `search` | 134.7 s | 213.0 s | +78.3 s (39 % of Δ) |
| final checks (`check`, `connectivity`, `pairs`), per rung | about 0.05 s | about 0.05 s | 0 |
| emit wall, pinned to 4 cores (CI's runner size) | — | 166.4 s | |

**The 40 s is located.** It is in the router's net queue (S7), on each step's slowest rung, which is now rung 0 at step 0: work 92 M → 292 M units, rip-ups 112 → 384.
- **About 55 % of the increase is overhead the board's harder routing triggers:**
  - Each `rip()` calls `remap()`, which clones the bare maps and re-claims every net's copper.
  - A rip-up event rips the net and each of its blockers, so it rebuilds the maps once per net.
  - The router's work count does not see this time.
- **About 39 % is honest new search work.**
- No stage outside S7 is over 15 % of the increase. The §7 "spread thin" stop does not apply.

The three `gates` binaries (`radio_tier1`, `emit_tier1` and `battery_sag_tier1`) each emit Sentinel-03 **once**, and that emit is 98–99.9 % of the binary's wall time on Furnace.

## The options

Every saving below is measured or predicted on Furnace, plain `dev` build, Sentinel-03 spec 32. None changes `RUNGS`, the ladder's selection, `WORK`, a rule, a refusal, or which tests run in `gates`.

| | option | predicted saving | could a byte move? | lean |
|---|---|---|---|---|
| **R1** | **One `remap` per rip-up event, in the net queue's loop.** There, `rip` becomes "unlay the copper, release its corridors" with no rebuild, and the loop calls `remap()` once, after the event's last rip. **The zone loop is left as it is:** on Sentinel-03 it never rips (`rounds=1` on all 32 rung rows). It rips only on the two-layer boards (rounds 2–4, emits of 3 s or less), so its half of the prototype measured no gain, and §6 drops it. | **Measured by prototype (one run each): 124.0 → 86.0 s wall (−31 %), 500 → 345 s CPU. On 4 cores: 166.4 → 115.7 s (−30.5 %). Spec 31: 89.5 → 62.5 s.** Below spec 31's plain 89.8 s, so the `4413` increase is removed. | **No.** `remap` is a pure function of the bare maps, every net's edges and vias, and each junction's fixed nodes: it overwrites `track`, `via` and every `junction.near` first. Between one event's rips nothing reads those maps. `release` touches only `pending`, `pending_via` and `released`, and the queue touches neither. The next `search` therefore reads the same values. Evidence: identical output hashes on both specifications, and identical router work and rip-ups on all 16 rungs (2,768 M and 3,543). | **Build** |
| R1b | `clone_from` in place of `clone` inside `remap` | measured 0 (86.0 → 86.2 s) | no | drop (under 1 %) |
| **R2** | **An exact incremental `remap`.** After R1, `remap`'s remaining time is 94 % re-claiming every net (97 s of 345 s CPU). On a rip, restore from the bare maps only the nodes inside the ripped copper's claim reach. Re-claim, clipped to those nodes, each remaining edge and via whose reach meets them. Reset the ripped nets' own `junction.near` to their fixed nodes. | predicted (not prototyped): remap 97 s → about 10–20 s CPU; wall about 86 → 66 s; 4 cores about 116 → 90 s | **Not by construction.** `claim` is a join: FREE < one owner < BLOCKED, commutative and idempotent. A node's value is therefore the join of its bare value and the claims covering it, in any order, and a clipped re-claim of the affected nodes gives the full rebuild's maps. `claim_via` marks only its own net's junction. **But it is real code where a clipping error moves bytes,** so its proof needs more than the hash list: a spike-side cross-check, full rebuild against incremental after every event on every committed board, with no new `gates` test. | Build after R1, if the proof is ruled adequate (Q2) |
| O1 | Judge each rung in its own thread: `read`, `bound` and `pour::joined` inside the scope, kept at its index, with the first error taken in index order as today | measured share: 9.3 s of wall (7.6 %), about 2 % of CPU; predicted −8 s wall on Furnace, about 0 on a 4-core runner where the cores are already busy | No: each rung's judging is a pure function of its own text and `lines`. The choice reads the results in index order, and the first `LadderRefused` in index order is the one returned, as the serial loop returns it. | Build (small; over the 1 % floor on Furnace) |
| O4 | Route step 1's rungs alongside step 0's (speculation) | Furnace wall about 86 → 52 s with R1; CPU unchanged for Sentinel-03; about 0 on 4 cores. A board with buck pads that fits at step 0 pays 8 routings it never uses. RSS about 2× (16 routers at once). | No, if results stay keyed by step and index and steps are judged in order | **Not this WO** (a scheduling policy, Furnace-only) |
| O3 | The search's inner loop: `goal`'s `BTreeSet` lookup per pop, the `dyn` heuristic, per-neighbour `open` | unmeasured below function level (no sampling profiler for `forge`); `search` is 213 s of CPU, 62 % of what remains after R1 | No, if the heap's (f, state) key order is kept; it is a total order | Not this WO; a row with a profiler |
| — | S4/S5 hoisting (rung-invariant footprints, `part_of`, `Router::new`) | 1.1 s of CPU, 0.2 % | no | drop |
| ✗ | Lower `WORK`, skip or cut short a rung (step 1 rung 3 is refused at the bound by 1.3 %), start at a later pour step, fewer rungs | — | yes: `Ladder.unrouted`, the nearest-refusal choice and the record read every rung | **a stop, not an option** (§7) |

**Predicted `gates` effect**, from CI's own times, not Furnace's.
- **The runner:** CI's runners have 4 CPUs (`CPU(s): 4`, AMD EPYC 9V45 and 9V74, in the 4413 job logs). `gates` runs libtest's default thread count, 4.
- **The three binaries on #419, normalized by 4310a to `86a1f280`'s speed:**

  | binary | spec 31 | spec 32 | growth |
  |---|---|---|---|
  | `radio_tier1` | 169 s | 287 s | +70 % |
  | `emit_tier1` | 209 s | 303 s | +45 % |
  | `battery_sag_tier1` | 198 s | 290 s | +47 % |
  | **sum** | | **880 s** | |

  That growth sits between Furnace's wall growth (+39 %) and its CPU growth (+66 %), so on CI the emit is largely CPU-bound.
- **Each binary is about 98–99.9 % its one Sentinel-03 emit.** R1 cuts that emit by 31 % in CPU and by 30.5 % in 4-core wall, so it saves about 0.30 × 880 ≈ 265 s: the normalized 1,831 s becomes **about 1,565 s**.
- **R1 + R2** (R2 predicted at about −46 % of the 4-core emit) would save about 400 s: **about 1,430 s**, below 4310a's 1,517.
- This PR's own CI run is the measurement, normalized by the untouched binaries the way 4310a did.

**The counts the work order names:**
- **`extract` judging calls** (`read`, `bound` and `pour::joined` once each per judged rung): 16 on spec 31, 15 on spec 32. Step 1 rung 3 is refused before judging.
- **Pour passes:** two pour steps on both (step 0, then step 1, where rung 7 fits).
- **Searches, expansions, rip-ups and work per rung:** in `data/profile-p31-1.md` and `data/profile-p32-1.md`.
- **Placement and compaction iterations were not counted:** S2 takes at most 0.18 s.
- **Why rung 0 at step 0 grew** (292 M units of work against 92 M) is **not measured.** The board's new parts are the only input that changed, but which nets' rip-ups cascade was not logged. Per-net rip counts through the same patch would show it, and would serve the next work order.

## Questions for the ruling

- **Q1:** build R1 and O1, and drop R1b, O4, O3 and the hoisting? **Lean: yes.**
- **Q2:** R2's proof. The before-and-after hash list over every committed board and both `fab/` packages, plus a cross-check in the spike tree (`proto/`, an env-gated full rebuild compared with the incremental maps after every rip-up event, run on every committed board), and no new test in `gates` (§2: "the number of tests in gates unchanged"). Is that adequate, or should R2 wait? **Lean: build R2 with that proof, after R1 lands green; drop it if its measured gain is under 1 % of the emit.**
- **Q3:** a unit test for R1 or R2 in `aethelgard-eda`. §2's "with the number of tests in gates unchanged" can be read two ways:
  - **(a)** as a condition that keeps the normalized time comparable, so a new test is allowed if its cost is subtracted;
  - **(b)** as a ban on new tests.

  **Lean: (b) for this WO.** The guard is the existing byte-pinning tests: `emit_tier1`'s two-runs-identical test, the committed `boards/*` and both packages' `ORDERED.sha256`. Mutation evidence comes from the spike: a mutant that skips the event's one remap must move Sentinel-03's bytes. Under (a), a small eda unit test of `unlay` + `remap` against `rip` on a two-net board would cost under 1 s.
- **Q4:** step 1 rung 3 is refused at the work bound by 1.3 % (354.55 M against 350 M, after the final check's charge). Record it as a FEEDBACK row, unchanged here? **Lean: yes.**
