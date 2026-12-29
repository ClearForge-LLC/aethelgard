# AET-WO-4431: when routing fails, go back to placement within a declared budget, and say what was tried

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** live `main` (from `df4ca08b`, #570).
**Branch:** `wo/aet-4431-placement-retry`.
**Author:** Claude (architect) · **Builder:** `aet4415`, strong tier, with an adversarial pass and a reduction pass.
**Phase:** §7.1. **`RUL-24` (2), ruled by the owner 2026-12-26.**
**Cadence:** step 0 (measure and post), then one build stage, ending in one PR.

**Why.** `RUL-24` (2): "When routing fails, the engine goes back to placement and tries further layouts within a declared search budget. A refusal lists the layouts tried, the budget spent and the nearest miss, and never claims that no layout exists."
- Today the board is placed once (`schematic.rs` `place`, `:1231`). Each ladder rung routes that one placement (`laddered`, `:1338`). When no rung routes, the refusal speaks for one layout.
- That is the confident wrong answer `INV-07` and northstar §6 guard against. A custom board (owner, 2026-12-26: "fundamental") makes it the usual case.
- **The owner's ruling** (2026-12-26T19:06Z and 19:10Z, roadmap §7.1): "beside the Sentinel work after `4427` (a); a bounded search with a report; a KiCad-drawn outline as the way in; the default budget from step 0's measurement, set by the architect and the builder." `RUL-24` (4): on rectangles first. Shaped outlines come later, and are not dropped.

> **What this is.**
> **Step 0 (measure, post, then build without a stop unless a flag fires):**
> 1. **Time** one placement and one full rung set's routing, per shipped spec and per `examples/` board, on Furnace's host build, two runs each.
> 2. **Find** every spec today whose emit fails because no rung routes (expect none shipped). Then build one plant that fails routing at its first placement but routes at another. Use the 1325 exact-rectangle family, and a tighter rectangle or a fixed part if needed.
> 3. **Say** what "a KiCad-drawn outline as the way in" means for this WO on rectangles: how a builder's outline drawn in KiCad reaches the spec today (`AET-WO-1325`), and whether this WO must accept it. If it needs (1)'s shapes, say so; it stays out of this WO.
> 4. **Propose** the default budget (layouts, or wall time, or both) from those figures, and the order in which further layouts are tried. The architect and the builder set it together. Post, and wait for the ruling on the budget only.
>
> **The build:**
> 1. **The search:** when no rung of a placement routes, the engine places again (a deterministic sequence: same spec, same order, same result) and routes again, until a placement routes or the budget is spent. The budget is declared in the spec (`board.placement_budget`, or the builder's name for it), with the ruled default when absent. A budget of 1 is today's behaviour, byte for byte.
> 2. **The report:** a refusal lists each layout tried (its index and what distinguished it), the budget spent, and the nearest miss (the layout with the fewest unrouted nets, and those nets). It never says "cannot fit" or "no layout exists". A success that needed more than one layout carries a note naming the layout used and how many were tried.
> 3. **No silent change:** every shipped spec and example that routes today routes at its first placement, so its bytes are unchanged. The plant routes at a later one, and is pinned.
> 4. **Tests:** the plant; a budget of 1 on the plant gives today's refusal, now with the report; the refusal text never claims impossibility (a test reads every refusal kind); determinism (two runs give the same bytes); mutants for the budget ignored, the report dropped, and the order made non-deterministic.
>
> It is NOT:
> - shaped outlines or cutouts (`RUL-24` (1), later);
> - any change to routing itself, the ladder's rungs, or stitching;
> - the joined-test gap (`a3`'s k59 and k105; its own WO after this one).

## Acceptance

- The plant refuses at budget 1, with the report, and routes within the default budget.
- Every other board's bytes are unchanged.
- The whole suite and `final` pass. The emit times are reported against main.
- CI is green, and FEEDBACK is written.

## Flag and stop

- Any shipped spec or example needs more than one placement to route: stop and post it. That's a board that fails today and nobody knew.
- The default budget would make any shipped emit more than 25 % slower: stop and post the figures.
- A deterministic re-placement sequence needs a change to `place`'s existing order for budget 1: stop.
