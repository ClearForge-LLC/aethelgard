# AET-WO-4415g1: predictions, committed before the build

2026-12-06, from `main` `7f538377`. Built to the 08:51Z ruling ("g: go, as scoped") and the 09:52Z ruling: both forks' leans hold, and the order is swapped. g1 is the stack, the emitter, the router's region masks and the judge, every path reached only with a region passed in. g2 is the schematic, `board_net` and the fixture. The design is DESIGN §3.

## What g1 builds

1. **The region's shapes** (`route/region.rs`, new):
   - **`strips(points)`** is f2's winding and strip decomposition, moved out of `route/read.rs` unchanged. The reader and the emitter now share one canonical form.
   - **`boundary(region)`** walks a union of rectangles to its one rectilinear polygon. It returns `None` when the union is not one polygon (a hole, or two pieces).
2. **The stack** (`stack.rs`):
   - **`Stack::split_ground(net, region, outline)`** takes the power ground's net and region: one rectangle, clipped to the outline (F29).
   - On every layer where `GND` is a plane, it adds `(layer, net)` to `planes`, after `GND`'s entry.
   - It stores each zone's region in canonical strips. The power ground gets the region; `GND` gets the outline less the region grown by the board clearance.
   - **Refused by name** ("the power ground's region … leaves `GND` …"):
     - a region past the outline or with no area;
     - a region with `GND` around it as a hole or as two polygons, which f2's reader refuses;
     - a net that is `GND` or already a plane.
   - **`Stack::region(net, layer, outline)`** is the one lookup. It falls back to `[outline]`.
   - **Nothing in `Stack::of` calls `split_ground`.** That is g2's internal entry and h's placer.
3. **The emitter** (`pcb.rs`) writes each zone's polygon as `boundary(region)`. The f1 refusal of a region goes; `[outline]` writes the same four corners as today. No zone has a `priority`.
4. **The router** (`route.rs`):
   - The zone list takes `stack.region` per plane.
   - `Router::zone_core` passes its net's region on its plane layer, not `[outline]`. So `route_ground` stitches each net only inside its own region, eroded by `EDGE_NM`. The other net's vias are knocked out as foreign, as today.
5. **The judge** already floods each read zone's region (f1). g1 plants the case that a via of one ground net inside the other's region is refused.
6. **Two nets on one plane layer:**
   - fab's stackup text (`fab.rs:672`) lists both nets;
   - the thermal array's fill check (`route.rs:1150`) matches any net on the layer, not the first.
   - `tap`, `copper()`'s `plane_net`, `pour::joined`, `region_of` and the declared checks are already per (net, layer) (explorer's map, spot-checked).
7. **Out of g1, named:**
   - The thermal pours on outer layers stay `GND` over the whole board. The power ground's outer pours are U10's junction copper (DESIGN §3 "Junction", h).
   - `supply.rs:1526/1941`'s `gnd_plane` is an existence check on `GND` alone; with a split it is still true.

## The predictions

| # | Prediction |
|---|---|
| G1 | `INV-08`: 225 of 225 rows identical, `7f538377` against this code, each from a release build of its own archive. No real `emit` reaches `split_ground` |
| G2 | **`strips` moved:** f2's `escape_tier1` region cases pass unchanged, and the f2 reader mutants still die |
| G3 | **Round trip:** for a region on one edge (`GND` 8 points), on a corner (6 points), and on an edge with a corner (8 points), the reader reads back exactly the strips the stack holds, for both nets |
| G4 | **Refused by name:** a region in the interior (a hole), one spanning the board's width or height (two polygons, the grown region counted), one past the outline, and one with no area |
| G5 | **Routed, end to end** (`common::th`, 4 layers, `write_placed` then the gate's judges): every `GND_PWR` via inside its region and every `GND` via outside the grown region; the strict reader, `route::read`, `connectivity` and `check` all pass |
| G6 | **The judge:** a planted `GND` via moved into `GND_PWR`'s region is refused by `connectivity` |
| G7 | **DRC** (tier 2, `gate_drc` with `--refill-zones --save-board`): the routed split board has no violation, and both nets' fills are present in the saved board (not vacuous). The same board with `GND`'s notch shrunk under the clearance is flagged as a clearance violation |
| G8 | **Mutants:** one per new guard (the refusals, the region lookup, `zone_core`'s region, the fab line, the fill check), each killed |
| G9 | **Size:** code about 150, tests about 330, so about 480 (band 380–600) |
| G10 | **Time:** no change on any committed board; the new DRC test is about 5–10 s, and gets its `ci/test-weights.tsv` row |
