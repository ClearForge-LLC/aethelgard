# AET-WO-4431 FEEDBACK

Builder `aet4415`. Branch `wo/aet-4431-placement-retry`, from main `df4ca08b` (#570). The work order was read from docs PR #571's branch before #571 merged. #571 merged as `2ab134c3`. The branch was rebased onto `18f66fcd` (#569, the tools image and `run.rs`: no file in common with this branch) after the gates; see F9. The rebase moved the commits: `71c6a625` → `e533d478`, `2437b8e6` → `9f0d819b`, `3c411366` → `5bdd7fea`. Runs below name the commit they ran on.

## Rulings quoted

The review ruling is quoted in F10.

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
  - When no rung of a layout routes, the next seed below `budget × 9` whose attempt places and whose footprints and outline differ from every layout already routed is routed. "No rung routes" means `unrouted`: the kinds `pcb::unroutable` maps the router's refusals to, which include its own final judges of what it laid (`check`, `connectivity`, `pairs`, a neck's length).
  - A seed that misses the outline is passed over, as the placer's own reseeding passes one over. Any other refusal while placing a later seed ends the search, named in its report (`End::Unplaced`); the nearest miss stays the refusal (ruled 06:4xZ, S2).
  - **On every layout, the first included, only a refusal `unrouted` names is a layout tried**, whether it comes from routing or from the board before routing (`necked`, `fanned`; ruled 06:4xZ, B1 and S1). Any other refusal ends the search. On layout 1 it is today's refusal, bare. After a layout tried, it is the search's refusal (`End::Refused`), with the report of what was tried before it. This replaces the adversarial F1 fix, which had made every refusal on a later layout a layout tried (F10).
  - Under no declared bound the placer has one layout (the seed reaches no rank, `pcb.rs` `bounded.then(..)`). The search tries no other and says so.
  - A board that routed and was judged by the ladder does not retry, on any layout.
  - `place` is split into `prepare` (validate, design, the via ring rule, the bound's fit) and `lay` (one layout and its power-ground split), so every layout shares one design.
- **The report:** `EmitError::Searched { search }`.
  - Its kind and path are those of the refusal that ended the search when a later layout's did (`End::Refused`), else the nearest miss's own. Its text is that refusal, then what was searched: "the placement search routed N distinct layout(s) of a budget of B and placed seeds 0 to S; layout k (seed s): n net(s) left unrouted …", then what ended it if anything did ("layout k (seed s) was refused (Kind), which ends the search"; "seed s was refused while placing (Kind: …), which ends the search"; or, below the budget, "no other distinct layout was left below seed C", the ceiling), then "the nearest miss is layout k (seed s), with [nets] left unrouted" when a layout left nets.
  - Under no bound it says "the placement search routed 1 layout: without a declared outline bound the placer has one layout".
  - It never says "cannot fit" or "no layout exists". A board routed at a later layout carries a note: "PlacementSearched: layout L (seed s) routed, after N distinct layout(s) that did not route or were refused before routing (seeds …), of a budget of B".
- **`route::Unroutable::left`**, report-only: at the router's three give-up returns in its rip-up loop (the rip-up bound, the work bound, and a net it cannot lay), it holds the nets not yet laid, in queue order: the net given up on, then those still queued. The fill stage's give-ups (`route.rs` about :857, :869, :889, :896) leave it empty, so `nearest` passes over a layout refused there; "nearest" counts the nets left in queue order at a rip-up-loop give-up, nothing more (ruled 06:4xZ, S4: FEEDBACK only, no change in `route.rs`).
  - Every other constructor sets it empty. Nothing in `route.rs` or `route/` reads it (`grep '\.left'` finds only `edges.left` and pour fields).
  - **One more change than the field, flagged at 03:40Z:** with `left`, `Unroutable` is 144 bytes, and clippy `-D warnings` refuses a `Result` error over 128 (`result_large_err`). So `exhausted` is boxed: the same data behind a pointer, built in one place, read in `pcb::unroutable`, plus two assertions in `subgrid_tier1`. Ruled 03:20Z, mechanical and not the stop. The rule is clippy's `result_large_err` (an `Err` variant over 128 bytes). The `subgrid_tier1` assertions are kept exact (`e.exhausted.as_deref().cloned()` against the same tuple).
  - `EmitError::Unroutable` and `RouterWorkExceeded` carry `left` too.

### F3. The plant and the tests (`crates/aethelgard-eda/tests/placement_search_4431.rs`, excluded from the package)

| test | holds |
|---|---|
| `the_plant_refuses_at_budget_1_by_today_s_refusal_with_the_report` | today's refusal, word for word, then the report; kind `Unroutable`, path `/I2C_SDA` |
| `the_plant_routes_within_the_default_budget_and_says_so` | the board `db34d45d…` (the one seed 2 gives forced alone in step 0) and the note, at the default and at budget 2 |
| `the_search_gives_the_same_bytes_twice` | determinism |
| `a_search_s_refusal_names_what_it_searched_never_impossibility` | each refusal the router gives, bounded or not, with each way a search ends (the budget or ceiling, a later layout refused, a seed refused while placing): the headline's kind and path; none of "cannot fit", "does not fit", "no layout exists", "impossible", "no layout can"; the unbounded sentence |
| `the_nearest_miss_is_the_layout_that_left_fewest_nets` | the fewest-left layout, the earlier on a tie |
| `the_nets_left_are_the_net_given_up_on_then_those_queued` (renamed from `…_never_read_by_the_router`, 06:4xZ: a test cannot show "never read") | on the plant's own layout, read back through `strict::board` and `route::read`: the router gives up on `/I2C_SDA`, `left` starts with it and holds only the board's nets, and a second route gives the same refusal. That the router never reads `left` is structural (written at three returns, read nowhere in `route.rs`), and mutant `Left` changes no byte (F5) |
| `a_later_layout_routed_and_judged_ends_the_search_with_its_refusal` (B1) | the judged plant (below): at the default, kind `CapacitanceOverBound`; one layout tried (seed 0); the search ended by layout 2 (seed 1, `End::Refused`), its text the refusal then the report; at budget 1, `Unroutable` |
| `a_refusal_before_routing_is_a_layout_tried_from_the_first` (S1) | the plant with a neck class on `I2C_SDA` at `C1` (no pad on it): at budget 1, `NeckPartOffClass`, today's text then the report, one layout; at the default both distinct layouts below the ceiling are tried (seeds 0 and 2; measured), each `NeckPartOffClass`, and the refusal is the first's |
| `with_every_part_pinned_the_search_places_every_seed_below_its_ceiling` (S3) | the plant with every part moved where the placer's own layout lays it: every seed repeats layout 1; `seeds` is 36 (`4 × 9`), one layout, no end; "no other distinct layout was left below seed 36" |
| `an_unbounded_board_is_refused_at_its_one_layout_and_one_seed` (the `Bounded` mutant) | the plant without its envelope, two parts moved onto one spot: the router refuses (`BoardUnroutable`); one layout, seed 0 the only seed placed, the unbounded sentence |
| `a_later_seed_refused_while_placing_is_named_and_the_nearest_miss_stays` (S2) | a search built by hand, ended by a seed refused while placing: the refusal and the headline are the nearest miss's; the seed and its refusal are named |

**The judged plant** (`4431/sweepr`, `sweepr2`): the ready reference (`crates/aethelgard-cli/tests/fixtures/sentinel-01-ready.json`, laddered) in an exact 50 × 50 mm envelope with one F.Cu keep-out, x 27–28 mm, y 44–47 mm, its `I2C_SDA` held to 1 fF. Of 120 random keep-out sets on the ready reference, 1 failed routing at seed 0 and failed at every seed. A local search of 84 sets around it found 3 (candidates 60–62) where seed 0 fails and seeds 1, 2, 3 and 7 route (judged over the 1 fF bound). The ready reference also routes at every seed with the first plant's keep-out (`4431/ready`).
| IR `a_placement_budget_is_optional_and_refused_by_name_out_of_range` | absent is not written back; 1 and 64 are written back; 0 and 65 are refused by name; `null` is a shape error |

### F4. The refusal's cost at the default (measured, as ruled)

- Two keep-out sets that fail every layout refuse at budget 4 in **1.4 s and 1.5 s** (`4431/try/rf7.json`, `rf12.json`). Each routes 4 distinct layouts (seeds 0, 1, 2, 5); the router finds an unreachable pad on each.
- In a further 60 keep-out sets near the plant's (`4431/cost/rows.json`), one more refusal took 1.3 s. None gave a refusal in which all four layouts fail by rip-ups.
- A layout that fails by rip-ups costs **15.1–15.6 s** (measured), and one that routes 1.8 s. Such a refusal on this board would be about 1 min. That's derived from measured parts, not measured whole.
- **The s03-sized estimate, an estimate:** a failing rung set is perhaps 8× a routing one (12–28 s on s03), times its pour steps, so several minutes to over 10 per refusal at the default. No shipped-size refusal was measured: none exists.
- **The wall time is in this report, not in the refusal's text.** Flagged at 03:40Z: in the engine's own output it would make the result depend on the machine. Ruled 03:20Z: right, in FEEDBACK, never in the refusal text.

### F5. Mutants, one per guard this change adds (`4431/mut/mut.py`, each on a fresh copy, against `placement_search_4431`)

Run on the delta review's fixes (F11), with three mutants added (`4431/mut/mut4.log`); the run on `6127d998` (`mut3.log`) had the first eleven, all killed. The two earlier runs, on `2437b8e6` and `3c411366` (`mut.log`, `mut2.log`), had the first seven with `Bounded` surviving: then no test had an unbounded board that fails.

| mutant | the change | verdict | killed by |
|---|---|---|---|
| Budget | the declared budget ignored (always the default) | KILLED | `the_plant_refuses_at_budget_1…`, `a_later_layout_routed_and_judged…`, `a_refusal_before_routing…` |
| Report | the search's text dropped from the refusal | KILLED | `a_search_s_refusal_names…`, `a_later_seed_refused_while_placing…`, `a_refusal_before_routing…`, `an_unbounded_board…` |
| Order | the next seed taken from the clock (non-deterministic) | KILLED | `the_plant_routes_within_the_default_budget…`, `the_search_gives_the_same_bytes_twice`, `a_later_layout_routed_and_judged…` |
| Distinct | a layout equal to one already routed not passed over | KILLED | `the_plant_routes_within_the_default_budget…` (seed 1 repeats seed 0), `with_every_part_pinned…`, `a_refusal_before_routing…` |
| Nearest | the nearest miss taken as the most nets left | KILLED | `the_nearest_miss_is_the_layout_that_left_fewest_nets` |
| Left | the queued nets dropped from `left` (the net alone) | KILLED | `the_plant_refuses_at_budget_1…` (the report's nets). The pinned board and the determinism test pass under it, so `left` moves no byte (adversarial F6) |
| Bounded | the "only under a declared bound" check dropped | KILLED | `an_unbounded_board_is_refused_at_its_one_layout_and_one_seed` (36 seeds placed, not 1) |
| B1 | every refusal after layout 1 a layout tried (the defect the review found) | KILLED | `a_later_layout_routed_and_judged_ends_the_search_with_its_refusal` |
| S1 | `necked`'s refusal on layout 1 returned bare, not a layout tried | KILLED | `a_refusal_before_routing_is_a_layout_tried_from_the_first` |
| S2 | a seed refused while placing made the headline | KILLED | `a_later_seed_refused_while_placing…`, `a_search_s_refusal_names…` |
| S3 | the ceiling `budget × 8`, not `× 9` | KILLED | `with_every_part_pinned…` (`seeds` 32), `a_refusal_before_routing…` |
| L1 | layout 1's refusal of a non-`unrouted` kind wrapped as the search's (the delta review's mutant) | KILLED | `layout_1_routed_and_judged_is_refused_as_today_at_every_budget` |
| After | an error after a later layout routed returned bare, not with the report | SURVIVED | none: no shipped or planted input makes the emission of a routed board fail (the ladder's record, the schematic, the notes). The wrap is labelled `belt-and-suspenders:` at the site |
| Among | "among the layouts that did not route" dropped after `End::Refused` | KILLED | `a_later_layout_routed_and_judged…` |

S2's mutant is in `Search::refusal`. The `next_layout` branch that records `End::Unplaced` has no plant end to end (B1, F11); it is labelled `belt-and-suspenders:` with the reason.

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
- **F1, should-fix; fixed too broadly, then as ruled:** a later layout's `necked` or `fanned` refusal ended the search with no report. My fix made *every* refusal on a later layout a layout tried, judged ones included. That was the defect #574's review blocked on (F10, B1). Now a refusal of the kinds `unrouted` names is a layout tried, and any other ends the search with the report.
- **F2, should-fix, ruled 06:4xZ (S1):** layout 1's `fanned` (`route::assign`) refusal wasn't retried, though it can be an `Unroutable` from the router's assignment. I had left it as today, reading the trigger as "no rung routes". Ruled: the refusals before routing are judged by kind on every layout, the first included.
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

The review's delta (`6127d998`) was read against the four questions by me, not a fresh agent. It adds one type (`End`) and folds `necked` and `fanned` into the one routing chain. That removes the second error path of my F1 fix: one guard instead of two. `Reduction pass (diff), the review's delta: nothing to remove`.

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
- **On `6127d998`, after the review's fixes:**
  - Host: clippy `-D warnings` on eda and cli, all targets, clean; `placement_search_4431` 11/11 pass; the 11 mutants of F5 all killed.
  - **The whole suite** in the image, under the lock (`4431/suite2.log`, 08:53–10:26Z): fmt 0, clippy 0; **3762 passed, 0 failed, 0 ignored, 209 binaries**.
  - **`final`** in the image against main `df4ca08b` (`4431/final2.log`, 12:00–12:27Z): **hash diff 0 lines**; fill 0, expect 0, extract 0, verify 0; each example's exit code, kind and notes equal main's (none only on either side); the 4427 DRC plants refuse as before and the three DRC verdicts equal main's binary's. s03 emitted in 97 s on main and 98 s on the head, in the same run.
  - Main has since moved to `4138aa1e` (#573 docs, #572 `container/IMAGE`, `run.rs`, the roadmap and a bench manifest). None of its files is in this branch, so the branch was not rebased again and the image gates were not rerun; CI runs on the merged result.
- **After the rebase onto `18f66fcd`, on the host:** clippy on the workspace clean. The IR and CLI lib and bin tests (22, 353, 62) and `validate_cli` (29) pass. #569 shares no file with this branch, so the image gates were not rerun; CI runs on the merged result.

### F10. #574's independent review, and what it changed

The architect's note "Architect → aet4415, 12-29 06:4xZ: #574's independent review says fix first; the rulings", in part:

> **B1 (blocking): from layout 2 on, the search retries every error.** … **Ruled fix:** on **every** layout, only `unrouted(&e)` kinds are a layout tried. Any other error ends the search. Return that error, and if layouts were tried before it, wrap it in the search report the way `Searched` does, with `kind()`/`id()` delegating. A judged failure on layout k > 1 then says what was tried before it. Add a plant for it: a later layout routes and is judged, then refused.
>
> **S1 = your B2/F2: ruled, the refusals before routing are treated by kind on every layout.** `Neck`, and whatever `fanned`'s `route::assign` refusal maps to among the `unrouted` kinds, is a layout tried on layout 1 too. `Fanout` and `Internal` end the search on every layout. At budget 1 that keeps today's text as the prefix, plus the report's suffix, exactly as `Unroutable` already does. **If a pinned expectation** (`refusal-plants.jsonl`, `ci/expect`, a CLI test) changes beyond that suffix: stop and post it.
>
> **S2:** in `next_layout`, a later seed's placement refusal (`GroundSplitRegionRefused`, `CompactionUnbounded`, `Internal`) must not replace the report. End with the search report: layout 1's real refusal stays the headline, and the seed's refusal is named in it.
>
> **S3:** a test of the `budget × 9` ceiling. …
>
> **The `Bounded` mutant:** kill it with an unbounded failing board, asserting `seeds == 1`.
>
> **S4:** the fill-stage give-ups … leave `left` empty, so `nearest()` passes over them. **FEEDBACK only**, with no change in `route.rs`. Say that "nearest" counts nets left in queue order.
>
> **Nits:** dedupe layouts by `(footprints, outline)`; document `left` as "not yet laid in queue order"; the note's wording ("did not route or were refused before routing"). Rename `the_nets_left_are_reported_and_never_read_by_the_router`, since a test can't show "never read".

**B1, owned.** My fix for the adversarial pass's F1 (F6) made every refusal on a later layout a layout tried. That broke the 02:45Z ruling that judged failures don't retry. The adversarial pass's own F3 had named the predicate, but I didn't check the guard I added against the ruling. No test covered a later layout with a refusal that doesn't retry, so the suite passed.

What was done, in `6127d998`:
- **B1 and S1:** one rule for every layout. A refusal that `unrouted` names, from routing or from `necked`/`fanned`, is a layout tried. Any other ends the search. On layout 1 it is today's refusal, bare. Later, it is `Searched` with `End::Refused`, whose kind and id are that refusal's.
- **S1, pinned expectations:** `refusal-plants.jsonl` holds IR plants only, so no emit text is pinned there. `ci/expect` holds no refusal text. The CLI's neck test (`neck_tier1::a_neck_at_a_part_off_its_class_is_refused_by_name_before_routing`, on Sentinel-03) pins the kind, a `U4` substring and a 30 s limit. A layout refused before routing costs a placement, so the suffix and the extra layouts leave all three as they were. The whole suite on `6127d998` (F9) passes with every test as pinned, `neck_tier1` included; no pinned expectation was changed.
- **S2:** `End::Unplaced`; the nearest miss's refusal stays the headline.
- **S3:** the ceiling is in the report ("no other distinct layout was left below seed C") and tested with every part pinned.
- **S4:** in F2, under `left`.
- **Nits:** all taken (F2, F3).

### F11. The delta review (12:55Z), and what it changed

The architect's note "Architect → aet4415, 12-29 12:55Z: #574's delta review is clean; fold these into the merge round after #575": nothing blocking. B1 is fixed on every arm, budget 1 equals main on every path, S2 keeps layout 1 as the headline, and `Bounded` and S3 are killed. Then, in part:

> **A test pinning budget-1 equality on a non-unrouted failure** … The review's mutant (arm `:1268` disabled, wrapping layout 1's non-unrouted errors) survives today. This test must kill it. … **`End::Unplaced` (`:1470`)** is reached only by a hand-built struct. Plant it if a real input reaches it; otherwise say in a code comment that no shipped or planted input does … **Nits:** "routed {n} distinct layout(s)": reword to match the success note; after `End::Refused`, "the nearest miss among the layouts that did not route"; errors after a success on layout ≥ 2 (`with_ladder_record`): wrap with the report, or one FEEDBACK line on why not.

What was done, in `2b7bf2cb`:
- **Budget-1 equality, the review's mutant:** `layout_1_routed_and_judged_is_refused_as_today_at_every_budget`. The judged plant without its keep-out routes at seed 0 and is judged. At no budget, budget 1 and budget 4 it is `CapacitanceOverBound` on `I2C_SDA`, not `Searched`, in main's exact words, which were taken from main's binary (`df4ca08b`) on the same board: "no rung of the capacitance ladder routes every bounded net within its bound; nearest: `I2C_SDA` 46517 fF over 1 fF". The mutant is F5's `L1`.
- **One way a search ends on a refusal:** the loop's two end arms are now one function, `ended`. It returns the refusal bare when no layout was tried before it, else the search's with `End::Refused`.
- **Errors after a later layout routed are wrapped too:** the emission after the loop (the ladder's record, the schematic, the BOM, the notes) is now `emitted`, and its error goes through `ended`. No shipped or planted input makes any of them fail, so F5's `After` mutant survives (see there).
- **`End::Unplaced`:** no plant. A later seed's placement is refused only by:
  - `GroundSplitRegionRefused`, which `lay` already labels belt-and-suspenders, unreached since h2;
  - `CompactionUnbounded`, the compactor's check of its own termination argument, which only a test seam forces;
  - an `Internal` that no seed decides, so seed 0 would have raised it first.
  The branch is labelled `belt-and-suspenders:` with that reason; its report stays tested on a hand-built `Search` (B1).
- **Wording:** "the placement search tried {n} distinct layout(s), which did not route or were refused before routing, of a budget of {b}, and placed seeds 0 to {s}". {n} now counts only those layouts. A layout that ended the search is named after them, as "layout {n+1} (seed …) was refused (…), which ends the search", where before it was counted in {n} as "routed". The unbounded text reads the same way ("tried 1 layout, which did not route or was refused before routing: …"). After `End::Refused` the nearest miss is "the nearest miss among the layouts that did not route".
- **FEEDBACK only, as ruled:**
  - **"placed seeds 0 to S"** counts every seed the search took, including a last seed refused while placing (`End::Unplaced`) and seeds passed over as missing the outline or repeating a layout. "Placed" is loose for those. The report names the refused seed, so nothing is hidden.
  - **Dedupe compares footprints and outline, not the ground region.** The region follows from the footprints and outline (F6), so two layouts equal in both have the same region.
  - **`laddered`'s `first_error`** (pre-existing, `rung_board`): every rung's error but `ReadBack` counts as "not routed", and only the first is kept. A later rung's `Internal` is swallowed, and the ladder refuses with the first rung's error, which the search may then retry. Backlog B5.

### F12. CI on `a9c63969`: five shards red on test weights (architect, 13:10Z)

- **What failed:** `tools-shard`s (5), (7), (11), (14) and (16) of run 52520616537, on the planner's guard alone. The plant tests had no row in `ci/test-weights.tsv`, and each emits a bounded board, most through several layouts. Like 4432's F10, I missed this before the push: the plan does not time the tests.
- **The fix:** rows by REFIT RULE 5 for every plant test of 0.5 s or more, each at its in-shard time on that run: its `ok` less aethelgard-eda's `Running` in the shard that ran it, an upper bound. The guard's own readings were 11.649, 23.415 and 23.862 s, three tests past 60 s.
  - `the_search_gives_the_same_bytes_twice` 84.98 s, (14) job 162494445965;
  - `the_plant_routes_within_the_default_budget_and_says_so` 71.799 s, (11) 162494445796;
  - `the_nets_left_are_the_net_given_up_on_then_those_queued` 63.263 s, (16) 162494445962;
  - `with_every_part_pinned_the_search_places_every_seed_below_its_ceiling` 23.864 s and `the_plant_refuses_at_budget_1_by_today_s_refusal_with_the_report` 23.416 s, (7) 162494445707;
  - `a_later_layout_routed_and_judged_ends_the_search_with_its_refusal` 11.65 s, (5) 162494445907;
  - `an_unbounded_board_is_refused_at_its_one_layout_and_one_seed` 1.568 s, (17) 162494445970;
  - `a_refusal_before_routing_is_a_layout_tried_from_the_first` 0.842 s, (6) 162494445744.
  - The other three ran in 0.002 s.
- **The new test, `layout_1_routed_and_judged_is_refused_as_today_at_every_budget` (F11), was added after that run, so its row is derived, not measured:** 7.68 s, its host debug time of 2.51 s at the larger of two CI-to-host ratios on the same host run (`a_later_layout…` 11.65/3.81 = 3.06; `the_plant_refuses_at_budget_1…` 23.42/20.24 = 1.16). The merged head's run measures it.
- The rows are added after the merge of main, since #575's rows end the same file. `ci/test-shard.sh` passes on the merged head. The derived row is marked DERIVED in its comment. The architect accepted it at 13:42Z: CI measures it, and it is re-fitted if its next run is off by more than the REFIT RULE allows.

### F13. The merge of main after #575 (ruled 12:47Z, 13:10Z, 13:42Z)

- `origin/main` `f6c212a1` (#575, AET-WO-4432) merged into the branch as a merge commit, `0f89ab00`, on top of `2b7bf2cb`.
- **One conflict**, the emission's notes in `schematic.rs` (now in `emitted`): both kept, `.chain(searched).chain(crate::pour::stitch_notes(&board, &stack).map_err(EmitError::ReadBack)?)` (accepted at 13:10Z). `pcb.rs` and `route.rs` merged clean. `route::pour_square_permille` is defined once, 4432's; this branch never touched it.
- **What the merge means for the search:** `ReadBack` is not an `unrouted` kind, so a read-back refusal ends the search, as 4432's ladder ends on it. On layout 1 it is bare. After a later layout routed it goes through `ended`, including the stitch notes' refusal, which now sits inside `emitted`.
- `target/main-src` was moved to `f6c212a1` for `final`, since Sentinel-03 gains its ruled via there.
- **Host, on `0f89ab00`:** `cargo fmt --check` clean; clippy `-D warnings` on the workspace, all targets, clean; `ci/test-shard.sh` passes.
- **Gates on the merged head:** on `6dc5a237` (the merge `0f89ab00` and this file), under the lock:
  - **the whole suite** in the image (`4431/suite3.log`, 13:42–15:15Z): fmt 0, clippy 0; **3769 passed, 0 failed, 0 ignored, 209 binaries**;
  - **`final`** against main `f6c212a1` built from `target/main-src` (`4431/final3.log`, 15:17–15:44Z): **hash diff 0 lines**; fill, expect, extract and verify 0; each example's exit code, kind and notes equal main's (none only on either side); the 4427 DRC plants refuse as before and the three DRC verdicts equal main's binary's. Sentinel-03 emitted in 105 s on main and 98 s on the head. Its first line, `fatal: not a git repository`, is the container's `git log`, as in F9; main's tree was checked at `f6c212a1` on the host.

## Backlog

- **B1 (tests; F6 F7):** two cases have no plant end to end:
  - a seed refused while placing for a reason other than the outline (`GroundSplitRegionRefused`, `CompactionUnbounded`), for which no plant is known; its report is tested on a search built by hand (S2);
  - `nearest_left` across rungs of a laddered board that fails every rung at every layout.
  The ceiling and an unbounded failing board are now tested (F3). So is a laddered board retried: the judged plant's layout 1 fails every rung.
- **B2:** ruled (06:4xZ, S1) and built.
- **B3 (F4):** an all-rip-up refusal at the default, measured whole, and a shipped-size refusal's cost, when a plant exists.
- **B4:** reading a KiCad `Edge.Cuts` outline into a spec goes with `RUL-24` (1)'s shaped-outline work order (ruled).
- **B5 (F11, pre-existing):** `laddered`'s `rung_board` counts every rung error but `ReadBack` as a rung not routed and keeps only the first, so a later rung's `Internal` is swallowed and the ladder refuses by the first rung's error.
