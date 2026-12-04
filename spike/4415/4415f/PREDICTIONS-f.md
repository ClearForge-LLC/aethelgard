# AET-WO-4415f: predictions, committed before the build

2026-12-04, built to the 11:57Z ruling (stage f "in the ruled order"; staging `STOP.md` §4: "Zones carry a region (reader, `copper()`, pour)", 330–640 lines, may split f1/f2), from `main` `85c5d612`. DESIGN §3 is the design.

## The build, in order (the reader's admission last)

1. **The type.** `Routed.zones` becomes `Zone { net, layer, region }`, a region being a union of axis-aligned rectangles. Every zone the router builds and the reader reads is `[outline]`.
2. **Every reader of a zone's shape reads the region,** found by what it assumes (`stack.planes`, `is_pour`, `pour_zones`, the outline in a fill), not by `.zones` alone:
   - **`copper()`'s plane branch:** the inset and the witness bound erode the region. One helper says whether a box grown by d is covered by the union.
   - **`pour::joined`:** each raster starts from its zone's region.
   - **`connectivity`'s flood:** `zone_core` is given the zone's region. The router still passes `[outline]` until g.
   - **The keep-out tests (two):** a fill meets a keep-out only where the keep-out overlaps the zone's region.
   - **`tap`'s fills:** a fill joins only what lies in its region.
   - **The declared-zones checks** (`route.rs`, `read.rs`) compare (net, layer) only, and refuse two zones of one (net, layer).
   - **Read on the outline, named as conservative or not a shape:** extract's dielectric condition (`has_planes`, the stack's) and fab's stackup text (g's).
   - **The emitter** refuses a zone that is not `[outline]` until g; it does not write the outline for it.
3. **Last: `route/read.rs` admits a zone polygon** that is the outline, or a simple rectilinear polygon inside it, decomposed canonically into horizontal strips. The outline, walked from any corner, decomposes to exactly `[outline]`. Anything else is refused as today.

## The predictions

| # | Prediction |
|---|---|
| F1 | `INV-08`: 225 of 225 rows identical, head against a fresh `85c5d612` release build |
| F2 | The helper equals today's comparisons at the boundary for `[outline]`, for `copper()`'s inset and witness bound and for `pour`'s edge (a unit test pins it) |
| F3 | Each moved reader has a planted region case on a planted `Routed`: a notched `GND` region (one net, since the declared-zones check takes no second net before g's Stack) gives less plane copper, fewer free pour cells, a via outside the region joined to nothing, and a keep-out outside the region met by no fill |
| F4 | The reader admits a notched rectilinear polygon and refuses a diagonal edge, a polygon outside the outline, and two polygons, each by name |
| F5 | Mutants: one per new guard, each killed |
| F6 | Size: f1 (the type and the readers) about 300, f2 (the reader and its plants) about 250, so about 550 (band 400–700). Over about 600, stop with f1/f2 as two PRs |
| F7 | Time: no change; every committed board is `[outline]` |
