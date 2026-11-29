# AET-WO-4415 — the single-join ground split, credited from the copper, and an RF supply-path lever: designed and measured first

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** `main` after `AET-WO-4414` merges, named in the kickoff.
**Branch:** `wo/aet-4415-ground-split`.
**Author:** Claude (architect) · **Builder:** strong tier, with a full adversarial pass and a reduction pass.
**Phase:** P4, the engine work order after slice D, written 2026-11-29. **Cadence:** a design-and-measure stop, then the build in the stages the ruling names. Each stage is its own PR (`4415`, `4415a`, …). **Pace:** at most two builders run at a time, so stay inside the fence.

**Grounds.**
- **Roadmap §7.1, "The single-join ground split"** (from `4413` (1) and D6).
- **`spike/4413/survey-ground.md`, read in full before anything else.** Its answer first:
  1. **The split is necessary but not sufficient.**
     - Even with the 5 V ports' return and U10's input loop charged nothing, `VDD_3V3` is 118.0 mV against 110, and `VDD_3V3_RF` 152.2 mV against 144 (now 145, ruled in `4413`).
     - U11's and U13's input loops cannot leave logic ground in the present model: their PGND pins are the gates' own return pins.
  2. **Today's engine would make a split worse.** A current whose ground pads are not on `GND` is billed at the load's largest return bound, so `VDD_3V3` would go to about 334 mV. **`supply.rs` must change for any split to count.**
  3. **A second lever is needed beside the split.**
     - `VDD_3V3_RF`'s supply side is 216.2 mΩ × 505 mA = 109.2 mV of its 122.7 mV.
     - `net_classes` can already widen it from the specification.
     - The other candidates are a router neck-down at fine-pitch pads (U31's TSSOP pad 14 is `Unroutable` at 600–1,500 µm) and a placement rule for U13 beside U30.
  4. **The specification cannot express a split today.**
     - `GND` is one fixed net.
     - DS-009 ports require `GND` on their ground pin.
     - Every zone is the whole outline.
     - There is no region, tie or return-group field.
  - The leading option is (b): a second ground net joined to `GND` by exactly one declared tie. The survey estimates 900–1,850 lines across `aethelgard-ir` and `aethelgard-eda`.
- **`AET-WO-4414`'s profile:** the router's `remap` on each rip-up dominated the emit, and `4414` removes it. **Regions and a second ground net add routing work.** Report the emit's cost with the split, by stage, as `4414` did.
- `INV-01`, `INV-03`, `INV-06`, `INV-07` (**the credit comes from the copper, never from the declaration**), `INV-08`; `RUL-20`.

> **What this is.**
> - **(1) Design and measure first.** Commit predictions in `spike/4415/PREDICTIONS.md` before any measurement. Re-check every survey figure on current `main`, since `4413` merged after the survey was written.
>   - **The specification:**
>     - the declared power-ground block (the net, its members by reference and connector pin, the tie part with its held rated current and maximum resistance);
>     - DS-009's admission of it;
>     - its validation and refusals by name;
>     - the version bump.
>   - **The regions:** how a second ground net gets planes and pours on part of a layer. That covers zone polygons, the router's zone check, vias kept inside their region, `copper()`'s plane branch, `pour.rs` per region and the strict reader. Also: what U10's junction screen needs so that it doesn't refuse.
>   - **The placer:** how J4, U10's block and J6–J8 come to sit in the power-ground region.
>   - **The charge (`supply.rs`):**
>     - The bridges are counted from the read board.
>     - A current whose entry and exit are both beyond the single tie is charged 0, under a named condition.
>     - A current that crosses is charged at its entry, or at the tie pad.
>     - Two or more joins are charged at the join pads.
>     - Planted cases: a second, undeclared join; a member's pad left on `GND`; the tie removed.
>   - **The RF lever:** for each candidate, the predicted `VDD_3V3_RF` drop with the split:
>     - `VDD_3V3_RF` in its own wider `net_class` (from the specification, no engine change);
>     - the router neck-down at fine-pitch pads;
>     - U13 placed beside U30.
>   - **A predicted bound for both domains** with the split plus each lever. State which combination passes both limits, and by how much.
>   - **The cost:** lines per part against the survey's estimate; Sentinel-03's emit time with the split; `bench-package-s03`'s time.
>   - **Stop** with the design, the table, and a **staging proposal**: which pieces land as which PR, each green and byte-identical for every existing board on its own.
> - **(2) Build stage by stage to the ruling.** Each stage's PR moves no byte of any existing board (`INV-08`, gated on the declared key). Sentinel-03 adopts the split in the board follow-up, not here. The engine is proven on a planted or fixture board.
>
> It is NOT:
> - Sentinel-03's board change (the board follow-up does that, with the TXU0304 wording);
> - the monitor credited only at its part (its own work order);
> - a softer drop limit, or a bound re-derived toward the answer (the declined `4413` D5);
> - the certified lower bound;
> - shaped regions beyond what the split needs. Rectangles and their unions are enough; arbitrary polygons are `1325`'s successor.

## 1. Build

1. **(1).** Stop with the design, the table and the staging proposal.
2. **(2), one stage per PR,** in the ruled order. Each stage closes with the adversarial and reduction passes and its FEEDBACK section.

## 2. Acceptance (whole work order)

- **A fixture board with a declared power ground, single tie:**
  - the gate charges the beyond-the-tie currents 0, under the named condition;
  - the read board's bridge count is 1;
  - each planted case is refused, or charged, by name: a second join, a member left on `GND`, the tie removed.
- **Every existing board is byte-identical**, by a hash list, and `ORDERED.sha256` holds 10 of 10.
- **U10's junction screen** passes on the fixture with the split, or the stop names why.
- **The predicted Sentinel-03 bounds** with the split and the chosen lever are in `spike/4415/`, ready for the board follow-up. Not built on Sentinel-03 here.
- **CI is green** on each stage. `ci/shard.sh plan` passes before every push.

## 3. Fences

- **Fence:**
  - `aethelgard-ir` (the block, its validation, DS-009's admission, the version bump);
  - `aethelgard-eda` (schematic, stack, router, pour, placer, emitter, readers, `supply.rs`);
  - fixture boards and their tests;
  - `ci/` weights, by the REFIT RULE;
  - `spike/4415/`;
  - `docs/work-orders/AET-WO-4415*`.
- **Not:**
  - `examples/sentinel-03.json` and `fab/`;
  - any other committed board's bytes;
  - `4310`'s readiness rules;
  - the drop limits;
  - the steering documents.
- No `unsafe`.
- A new dependency is a stop.

## 5. Adversarial pass, full

- **A split that moves the current rather than removing it:** the same return reaching the MCU's reference through another path (a second via field, a pour that touches, a part with pads on both nets).
- **A credit taken from the declaration,** not the copper: the gate trusting `members` instead of counting the read board's bridges.
- **A region that leaks:** a via or pour of one ground net inside the other's region, passing the router's zone check.
- **A bound computed from the wrong number:** the RF lever's prediction scored against 144 where 145 is ruled, or the reverse.
- **An existing board moving a byte,** by a default where the key is absent.

## 7. Flag-and-stop conditions

- **After (1),** with the design, the table and the staging proposal.
- **No combination of the split and a lever passes both limits** inside the 100 × 100 mm outline.
- **U10's junction screen cannot pass** with the split.
- **Any existing board moves a byte.**
- **A figure the work needs is held nowhere** (the tie part's rated current and resistance among them).
- **A stage exceeds about 600 lines.** Stop and propose a finer split.
