# AET-WO-4416 F1 scan: every caller of `route::connectivity`'s endpoint-only join

Ruled 2026-11-29T08:02Z: before part (2), "scan every caller of `route::connectivity`'s endpoint-only join … report what it certifies and whether an endpoint-only join could make it pass falsely, with a plant where one could". Done on `03c3f3d5`. The plants are in `probe/f1_scan.rs`, a scratch test never committed in a crate.

## The result: clean

**Nothing on a committed board can pass falsely.**
- **Why:** `connectivity` makes only positive claims (these pads are joined; this copper is attached), and an endpoint join is always physical. A missed overlap can therefore only refuse, never pass.
- **Every production caller runs `route::check` beside it,** and `check` judges different-net copper by full geometry. A crossing that `connectivity` cannot see is refused there.
- **The only absence claim built on an endpoint graph was my own tap prototype** (planted (m)), and it never reached the engine.

## What `connectivity` certifies (`route.rs:4836`)

**What it asserts, each a positive claim:**
- every pad of a routed net is joined to the net's first pad;
- every track and via joins that net's pads, with no floating copper;
- every track end joins something;
- every via is met on two layers;
- every plane or fill reaches its vias and anchors.

**How it joins:**
- **Only items with the same net label are joined** (`:4863`). A join is a track end lying inside another item's copper: `Shape::holds`, the point within the grown shape (`:429`), or `Pad::reach` (`:447`). Every such join is a physical contact.
- **The endpoint rule is incomplete:** it misses a same-net join made only by mid-body overlap. Its only effect is a false "not joined", which is a refusal.

## The callers

| caller | what it certifies | could an endpoint-only join pass it falsely? |
|---|---|---|
| the router's self-check, `route.rs:3068-3070` (`check`, then `connectivity`, then `pairs`) | the routed copper clear, joined and with sound pairs, before `emit` writes the board | no: `check` first |
| `extract::read`, `extract.rs:1010-1011` (`connectivity`, then `check`); used by the `extract` gate, the ladder in `schematic.rs:1214` and `check drc --spec`'s pair judge (`main.rs:1386`) | the board's labels equal its copper, so every later bound may read copper by label | no: `check` second |
| `check drc --spec`'s power gate, `main.rs:1645` (then `check` at `:1650`) | the same, before the loop rules | no |
| `route::pairs` (`route.rs:4426`), after both | each pair conductor is one path from pad to pad | no: `conductor` (`:4203`) walks until every track of the net is consumed (`while !left.is_empty()`) and refuses one it cannot chain ("not one path"), so a track joined only by overlap is refused, not hidden |
| tests (`routing_tier1`, `escape_tier1`, `through_hole_tier1` and others) | plants of the above | not a certification |

## The plants (`probe/f1_scan.rs`, on `sentinel-01-minimal`'s declared stack)

- **F1a: two nets crossing mid-body, with no end of either inside the other.**
  - `connectivity`: **ok**, since the endpoint rule does not see the crossing.
  - `check`: **refused**: "track F (10000000, 10000000)-(30000000, 10000000) (A) is within 200000 nm of track F (20000000, 5000000)-(20000000, 15000000) (B)".
  - So every production caller refuses it.
- **F1b: a same-net join made only by mid-body overlap.**
  - `connectivity`: **refused**: "A: P2 pad 1 is not joined to P1 pad 1". That is fail-safe.
  - `check`: ok.

## Outside the scan, independently

- `check drc` runs KiCad's own DRC, whose connectivity is geometric, on every verified board.
- `supply.rs` builds its own raster of the copper (`copper`, `in_union`) and reads no endpoint graph.

## For 4415 (peer information)

Any absence claim built on the board's joins needs overlap, not endpoints. The single-join ground split's "exactly one tie between the two grounds" is such a claim.
