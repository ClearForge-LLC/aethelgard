# AET-WO-4431 FEEDBACK

Builder `aet4415`. Branch `wo/aet-4431-placement-retry`, from main `df4ca08b` (#570). The work order was read from docs PR #571's branch before #571 merged. #571 merged as `2ab134c3`. The branch was rebased onto `18f66fcd` (#569, the tools image and `run.rs`: no file in common with this branch) after the gates; see F9. The rebase moved the commits: `71c6a625` → `e533d478`, `2437b8e6` → `9f0d819b`, `3c411366` → `5bdd7fea`. Runs below name the commit they ran on.

## Rulings quoted

**The budget ruling**, the bus note headed "Architect → aet4415, 12-29 02:45Z: 4431 step 0 accepted; the budget is ruled", in part:

> - **The budget:** `board.placement_budget`, a count of distinct layouts routed. **The default is 4.** Wall time is refused for the reason you gave: it would make the result depend on the machine. Seeds are bounded at `budget × 9`.
> - **The order** is as proposed: layout 1 is today's `layout_of`, so budget 1 is byte-identical; the next layout is the next seed whose `attempt` meets the bound and whose footprints differ from every layout already routed.
> - **Unbounded boards:** one layout, with the refusal saying exactly that. Accepted. Don't add seeding to the unbounded placer.
> - **Judged failures** (`CapacitanceOverBound`, `BuckPourShort`) don't retry. Accepted: the trigger is "no rung routes".
> - **The nearest miss:** the `Unroutable` field for the nets still queued at give-up, in `route.rs`, is **in scope as report-only**. Prove no routing decision moves: every shipped board's bytes are unchanged, and a unit test shows the field doesn't feed back into the router. If it needs more than filling a field at the three give-up returns, stop.
> - **A KiCad-drawn outline:** not in this WO. Reading `Edge.Cuts` into a spec belongs to `RUL-24` (1), the shaped-outline WO. Write that in FEEDBACK.
> - **The refusal's cost at the default:** measure it on the plant with budget 4 forced to fail (e.g. a tighter keep-out); put the refusal's wall time in its report; keep your s03-sized estimate in FEEDBACK as an estimate. If a measured shipped-size refusal ever exceeds 15 min, that's a new stop.

**The flags ruling**, "Architect → aet4415, 12-29 03:20Z: 4431 flags ruled; the correction is noted", in part:

> **The correction:** the plant routes at distinct layout 2, not 3. **The default stays 4.** Two spare costs nothing on success, since every shipped board routes at layout 1. Fix the step-0 note in FEEDBACK.
>
> 1. **Boxing `exhausted`:** accepted as mechanical, not the stop. It's the same data behind a pointer, made in one place. Keep the `subgrid_tier1` assertions exact, and add one line to FEEDBACK naming the clippy rule.
> 2. **No version bump. Accepted.** A retry relaxes no check: the board it emits passes the same `verify`, and nothing weaker is accepted. That's what RUL-14's "conservative" protects. The change is a refusal becoming a board that passes. A spec that relies on being refused isn't something RUL-14 promises. Write this reading in FEEDBACK, naming RUL-14.
> 3. **The wall time:** your reading is right, and my wording was loose. It goes in FEEDBACK, never in the refusal text.
> 4. **The cost:** accepted as measured (1.3–1.5 s on the two forced plants). The about 1 min all-rip-up figure goes in FEEDBACK as derived, not measured.

### F1. Step 0 (posted 2026-12-29T02:40Z)

The probes are kept as reverted patches in the kit: `4431/probe-timing.patch` (timing, `AET_PROBE`) and `4431/probe-seed.patch` (`AET_FORCE_SEED`, one attempt at a forced seed). Their rows are `4431/t0/rows.json` and `4431/sweep*/`.

**Times** (host release, two runs each, all 35 spec files: the 7 examples, the 28 cli fixtures, and the specs under `scenarios/`):
- **One placement** (`pcb::placed`) takes 5–50 ms. Sentinel-03 is 50 ms, s03-unsplit 49, s03-radio 42, and the rest are under 40.
- **Routing** is almost all the time:
  - non-ladder boards: 0.1–5.0 s for the one route;
  - ladder boards, per rung set (8 rungs in threads): sentinel-01-ready 3.6 s; s03-radio 8.5 s; s03 12.1 s (step 0) and 16.4 s (step 1); s03-unsplit 22.1 s and 27.8 s.
  - s03's emit is 73 s in all.

**No spec fails today because no rung routes.** Every failing spec fails before placement: `DrawsNoBoard` ×3, `Infeasible` ×3, `ZeroNominalVoltage` ×1. The WO's first stop did not fire.

**The plant** (the 1325 family): `sentinel-01-minimal` in an exact 50 × 50 mm envelope with one F.Cu keep-out, x 19–22 mm, y 2–20 mm. It was found by a seeded random search over 300 keep-out sets (`4431/sweep3`).
- Forced seeds 0, 1, 3, 4 and 7 are `Unroutable` (`/I2C_SDA` still blocked by GND after 500 rip-ups). Seeds 2, 5, 6 and 8 route, all to board `db34d45d…`.
- **A correction, owned.** Step 0 said the plant "fails at layouts 1 and 2 and routes at 3" (posted 02:40Z), because I inferred which seeds give distinct layouts from the bare board. Built, the search shows that **seed 1 lays out the same footprints as seed 0**. So the plant routes at distinct layout 2 (seed 2). I posted the correction at about 03:40Z.
- Other facts from the sweeps:
  - In an exact rectangle with no keep-out, every seed either fails to place (46 mm and under) or routes (47 mm and over).
  - A full-width keep-out wall refuses placement: an anchored capacitor has no spot.
  - Of 300 random keep-out sets, 222 fail placement, 72 route, and 6 fail routing at seed 0. Only the plant is rescued by a later seed.

**A KiCad-drawn outline, on rectangles** (ruled not in this WO). Today an outline reaches a spec only as numbers typed into `board.envelope.outline_um` (an exact width and height, `AET-WO-1325`) or `board.max_outline_um`. Nothing reads a KiCad file into a spec. The CLI's strict `Edge.Cuts` reader (`crates/aethelgard-cli/src/main.rs` `edge_rect`, one `gr_rect`) reads emitted boards only. On a rectangle, a drawn outline carries nothing the two numbers don't, and the search works on whatever bound the spec declares. Reading `Edge.Cuts` into a spec is `RUL-24` (1)'s way in, for the shaped-outline work order, where lines and arcs need it.

### F2. What was built

- **`board.placement_budget`** (`aethelgard-ir`): optional, from 1 to `MAX_PLACEMENT_BUDGET` (64); absent is the engine's default, `schematic::PLACEMENT_BUDGET` (4). Outside that range it is refused by name (`PlacementBudget`, path `board.placement_budget`, with its enumeration row and plant); an explicit `null` is a shape error.
  - **Added at version 37 with no bump**, as `board.envelope` (1325) and `power.port_budgets` (4423 B) were. Flagged at 03:40Z: here an absent key means the default of 4, so a board refused today could route at a later layout, which RUL-14's "absent, nothing relaxes" doesn't strictly allow. Ruled 03:20Z, accepted, on this reading of RUL-14: its "conservative" protects the checks, and a retry relaxes none. A board found at a later layout passes the same `verify` as any other, and nothing weaker is accepted. What changes is a refusal becoming a board that passes, and a spec that relies on being refused is not something RUL-14 promises.
- **The search** (`schematic::emit_moved`):
  - Layout 1 is the placer's own (`pcb::layout_seeded`, which is `layout_of` with its seed reported). So a budget of 1 is today's.
  - When no rung of a layout routes, the next seed below `budget × 9` whose attempt places and whose footprints differ from every layout already routed is routed. "No rung routes" means `unrouted`: the kinds `pcb::unroutable` maps the router's refusals to, which include its own final judges of what it laid (`check`, `connectivity`, `pairs`, a neck's length).
  - A seed that misses the outline is passed over, as the placer's own reseeding passes one over. Any other refusal while placing is the search's.
  - On a later layout, a refusal of the board before routing (`necked`, `fanned`) is that layout's. On layout 1 it is today's refusal (adversarial F1; F2 below).
  - Under no declared bound the placer has one layout (the seed reaches no rank, `pcb.rs` `bounded.then(..)`). The search tries no other and says so.
  - A board that routed and was judged by the ladder does not retry.
  - `place` is split into `prepare` (validate, design, the via ring rule, the bound's fit) and `lay` (one layout and its power-ground split), so every layout shares one design.
- **The report:** `EmitError::Searched { search }`.
  - Its kind and path are the nearest miss's own refusal's. Its text is that refusal, then what was searched: "the placement search routed N distinct layout(s) of a budget of B and placed seeds 0 to S; layout k (seed s): n net(s) left unrouted …; the nearest miss is layout k (seed s), with [nets] left unrouted".
  - Under no bound it says "the placement search routed 1 layout: without a declared outline bound the placer has one layout".
  - It never says "cannot fit" or "no layout exists". A board routed at a later layout carries a note: "PlacementSearched: layout L (seed s) routed, after N distinct layout(s) that did not route (seeds …), of a budget of B".
- **`route::Unroutable::left`**, report-only: at the router's three give-up returns in its rip-up loop (the rip-up bound, the work bound, and a net it cannot lay), it holds the net and those still queued.
  - Every other constructor sets it empty. Nothing in `route.rs` or `route/` reads it (`grep '\.left'` finds only `edges.left` and pour fields).
  - **One more change than the field, flagged at 03:40Z:** with `left`, `Unroutable` is 144 bytes, and clippy `-D warnings` refuses a `Result` error over 128 (`result_large_err`). So `exhausted` is boxed: the same data behind a pointer, built in one place, read in `pcb::unroutable`, plus two assertions in `subgrid_tier1`. Ruled 03:20Z, mechanical and not the stop. The rule is clippy's `result_large_err` (an `Err` variant over 128 bytes). The `subgrid_tier1` assertions are kept exact (`e.exhausted.as_deref().cloned()` against the same tuple).
  - `EmitError::Unroutable` and `RouterWorkExceeded` carry `left` too.

### F3. The plant and the tests (`crates/aethelgard-eda/tests/placement_search_4431.rs`, excluded from the package)

| test | holds |
|---|---|
| `the_plant_refuses_at_budget_1_by_today_s_refusal_with_the_report` | today's refusal, word for word, then the report; kind `Unroutable`, path `/I2C_SDA` |
| `the_plant_routes_within_the_default_budget_and_says_so` | the board `db34d45d…` (the one seed 2 gives forced alone in step 0) and the note, at the default and at budget 2 |
| `the_search_gives_the_same_bytes_twice` | determinism |
| `a_search_s_refusal_names_what_it_searched_never_impossibility` | each refusal the router gives, bounded or not: same kind and path; none of "cannot fit", "does not fit", "no layout exists", "impossible", "no layout can"; the unbounded sentence |
| `the_nearest_miss_is_the_layout_that_left_fewest_nets` | the fewest-left layout, the earlier on a tie |
| `the_nets_left_are_reported_and_never_read_by_the_router` | on the plant's own layout, read back through `strict::board` and `route::read`: the router gives up on `/I2C_SDA`, `left` starts with it and holds only the board's nets, and a second route gives the same refusal |
| IR `a_placement_budget_is_optional_and_refused_by_name_out_of_range` | absent is not written back; 1 and 64 are written back; 0 and 65 are refused by name; `null` is a shape error |

### F4. The refusal's cost at the default (measured, as ruled)

- Two keep-out sets that fail every layout refuse at budget 4 in **1.4 s and 1.5 s** (`4431/try/rf7.json`, `rf12.json`). Each routes 4 distinct layouts (seeds 0, 1, 2, 5); the router finds an unreachable pad on each.
- In a further 60 keep-out sets near the plant's (`4431/cost/rows.json`), one more refusal took 1.3 s. None gave a refusal in which all four layouts fail by rip-ups.
- A layout that fails by rip-ups costs **15.1–15.6 s** (measured), and one that routes 1.8 s. Such a refusal on this board would be about 1 min. That's derived from measured parts, not measured whole.
- **The s03-sized estimate, an estimate:** a failing rung set is perhaps 8× a routing one (12–28 s on s03), times its pour steps, so several minutes to over 10 per refusal at the default. No shipped-size refusal was measured: none exists.
- **The wall time is in this report, not in the refusal's text.** Flagged at 03:40Z: in the engine's own output it would make the result depend on the machine. Ruled 03:20Z: right, in FEEDBACK, never in the refusal text.

### F5. Mutants, one per guard this change adds (`4431/mut/mut.py`, each on a fresh copy, against `placement_search_4431`)

Run on `3c411366` (`4431/mut/mut2.log`; the first run on `2437b8e6`, `mut.log`, gave the same verdicts).

| mutant | the change | verdict | killed by |
|---|---|---|---|
| Budget | the declared budget ignored (always the default) | KILLED | `the_plant_refuses_at_budget_1_by_today_s_refusal_with_the_report` |
| Report | the search's text dropped from the refusal | KILLED | `a_search_s_refusal_names_what_it_searched_never_impossibility`, `the_plant_refuses_at_budget_1…` |
| Order | the next seed taken from the clock (non-deterministic) | KILLED | `the_plant_routes_within_the_default_budget_and_says_so`, `the_search_gives_the_same_bytes_twice` |
| Distinct | a layout equal to one already routed not passed over | KILLED | `the_plant_routes_within_the_default_budget_and_says_so` (seed 1 repeats seed 0, so the note's layout and seed move) |
| Nearest | the nearest miss taken as the most nets left | KILLED | `the_nearest_miss_is_the_layout_that_left_fewest_nets` |
| Left | the queued nets dropped from `left` (the net alone) | KILLED | `the_plant_refuses_at_budget_1…` (the report's nets); the pinned board and the determinism test pass under it, so `left` moves no byte (adversarial F6) |
| Bounded | the "only under a declared bound" check dropped | SURVIVED, equivalent | Without a bound the seed reaches no rank (`pcb.rs`: `bounded.then(..)`), so every seed lays out the same footprints, all of them are passed over as already routed, and the search ends with the same one layout and the same refusal. The guard saves the placements and keeps the report's "placed seeds" honest. A plant that tells them apart would assert the report's seed count on an unbounded failing board, which needs an unbounded board that fails to route (B1). |

### F6. The adversarial pass (a fresh read-only subagent, `df4ca08b..2437b8e6`)

Found sound:
- Budget 1's order of side effects: `prepare` then `lay` then `necked`, `fanned`, route, as before. `placement()` is unchanged apart from a stack clone.
- `kind()` and `id()` delegate. The CLI builds its refusal from `kind()`, `id()` and the text, so exit codes are unchanged. No CLI code matches the changed variants.
- What `laddered` can return when no rung routes. `ReadBack` and `LadderRefused` are never retried.
- The seed arithmetic, and dedupe by footprints (the outline and region follow from them).
- `left` is filled at exactly the three returns.
- IR serde: `null` refused, absent not written back.
- No impossibility wording.

Findings and what was done:
- **F1, should-fix, fixed:** a later layout's `necked` or `fanned` refusal ended the search with no report. It is now that layout's, tried, and the search goes on. Layout 1 keeps today's refusal.
- **F2, should-fix, ruled by the trigger:** layout 1's `fanned` (`route::assign`) refusal isn't retried, though it can be an `Unroutable` from the router's assignment. The ruled trigger is "no rung routes", and `fanned` runs before any rung. Left as today. B2.
- **F3, nit, doc fixed:** `unrouted` includes the router's final judges of what it laid (`BoardUnroutable`, `Neck`). They are a layout's, so they retry. The doc now says so.
- **F4, nit, fixed:** the report named a "nearest miss" even when no layout named any nets. Now it's named only by the nets a layout left. `Tried`'s doc says its refusal is the first rung's, which needn't be the rung its nets are from.
- **F5, nit, fixed:** `next_layout` swallowed every refusal while placing. Now it passes over only a seed that misses the outline.
- **F6, nit, answered by a mutant:** the `left` test can't by itself show that the router never reads `left`. Mutant `Left` (the queued nets dropped from `left`) is killed by the report tests alone, while the pinned board and the determinism test pass under it (F5's table). So the field changes no byte.
- **F7, nit, named:** untested are the ladder path's retry and `nearest_left`, a judged failure not retried, an unbounded board failing end to end, a budget exhausted with no distinct layout left, a layout-1 seed above 0, and `moves`. Each needs a costly or not-yet-found plant. B1.
- **F8, nit, named:** `aethelgard-eda`'s public API changes: `Unroutable.exhausted` is boxed, `left` is added, and `EmitError::Searched` is new.
- **F9, nit, named:** `check speeds` and `generate` call `emit`, so a failing board there costs up to the budget's layouts. On a success nothing changes (F7).

### F7. The reduction pass (diff), by a fresh read-only subagent

Taken:
- `EmitError::Searched` holds the search alone; its refusal is the nearest miss's own (`Search::refusal`), not a second copy.
- `Placed.parts`, a clone of `Prepared.parts` per layout, is gone.
- The one-call `place` wrapper is gone (`placement` calls `lay(prepare(..))`).
- The budget's doc no longer restates the seed arithmetic.

Kept:
- The test-only `layout_of` wrapper, which many placer tests call.
- The labelled `belt-and-suspenders:` sites.

Out of scope: the router's refusal literals each repeat `left: Vec::new()`, where a constructor would shrink them. That's a refactor of existing code.

`Reduction pass (diff): about −18 net (counted by hand; commit `5bdd7fea` also carries the F6 fixes) · 3 duplicates removed · 0 dead paths removed · 3 protected kept · 1 finding above`. The mutants were rerun after the removals and gave the same verdicts (F5).

### F8. Emit times against main

Host release builds, interleaved, two runs each: main `df4ca08b` (`target/main-rel`) and head `3c411366`. Load was 4.9–5.7 (a busy box, so the differences below are noise). Rows are in `4431/timing/rows.txt`.

| example | exit | board (sha256, 8) | main s (1, 2) | head s (1, 2) |
|---|---|---|---|---|
| invalid-zero-domain | 2, 2 | — | 0.00, 0.00 | 0.00, 0.00 |
| sentinel-01-ext-bmp581 | 0, 0 | `a03f95dc`, same | 1.48, 1.46 | 1.49, 1.50 |
| sentinel-01 | 0, 0 | `465568c9`, same | 1.03, 1.01 | 1.02, 1.02 |
| sentinel-01-minimal | 0, 0 | `ee75d595`, same | 0.62, 0.62 | 0.64, 0.63 |
| sentinel-02-bench-hse8 | 2, 2 | — | 0.00, 0.00 | 0.00, 0.00 |
| sentinel-02-bench | 0, 0 | `dad48756`, same | 0.41, 0.40 | 0.41, 0.41 |
| sentinel-03 | 0, 0 | `cc1fcd8d`, same | 75.21, 75.61 | 74.56, 79.02 |

Every example routes at layout 1, so the search adds nothing on success. The worst head-over-main pair is s03's run 2, at +4.5 %, with run 1 at −0.9 %. The 25 % stop is far off.

### F9. Gates

- **Host, on each commit:** clippy `-D warnings` on the workspace, all targets, clean. The IR tests (board 20), eda lib 310, `validate_cli` 29, and `placement_search_4431` 6 pass.
- **The whole suite** in the image, on `3c411366` (the head before the rebase), under the lock (`4431/suite.log`, 03:16–04:51Z): fmt 0, clippy 0; **3752 passed, 0 failed, 0 ignored, 209 binaries**.
- **`final`** in the image, on `3c411366`, against main `df4ca08b` built from `target/main-src` (`4431/final.log`, 04:51–05:18Z). Its first line, `fatal: not a git repository`, is the log's `git log` inside the container, where the worktree's git metadata isn't mounted; main's tree was checked at `df4ca08b` on the host.
  - Every example emitted and `check drc`'d: **hash diff 0 lines**. Fill 0, expect 0, extract 0, verify 0.
  - Each example's exit code, kind and notes equal main's: none only on main, none only on the head.
  - The 4427 DRC plants refuse as before: cut and thin `BoardUnreadable`, moved `NetLabelsDisagree`, filled `BoardFilled`. The stitched board and main's board pass. sentinel-01, sentinel-02-bench and main's s03 board give the same DRC verdict as main's binary.
- **After the rebase onto `18f66fcd`, on the host:** clippy on the workspace clean. The IR and CLI lib and bin tests (22, 353, 62) and `validate_cli` (29) pass. #569 shares no file with this branch, so the image gates were not rerun; CI runs on the merged result.

## Backlog

- **B1 (tests; F6 F7):** a ladder-path plant (the retry and `nearest_left` on a board with fab tolerances), an unbounded failing board, and a budget exhausted with no distinct layout left.
- **B2 (F6 F2):** whether a router refusal in `fanned`'s assignment (before any rung) should start the search, as a rung's does. That is the architect's to rule.
- **B3 (F4):** an all-rip-up refusal at the default, measured whole, and a shipped-size refusal's cost, when a plant exists.
- **B4:** reading a KiCad `Edge.Cuts` outline into a spec goes with `RUL-24` (1)'s shaped-outline work order (ruled).
