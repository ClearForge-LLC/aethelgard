# AET-WO-4415c c2: the router's neck-down — predictions, before any build

2026-11-29, to the architect's 22:46Z ruling. The branch is `wo/aet-4415c2-router-neck`, from #437's head `55e97250` (c1, specification 35).

## What c2 builds

- **The router honours a declared neck.**
  - Every track of a necked class whose copper would meet a listed part's courtyard is laid at the neck's width.
  - Every other track of the class is laid at the class's width, and kept clear of a listed courtyard by the class's half-width, so KiCad's courtyard rule and c1's reader agree with it.
  - **No rip-up rule changes;** the neck is a width per laid edge, not a new mechanism.
- **The necked length** at each part is held under `max_length_um`. A board that needs more is refused by name: `NeckTooLong`, now at the router as well as in `extract`.
- **(A) as a check, not the source** (20:31Z): if the router can end the class at no node of a pad except by a neck, and the pad's part is not listed, it refuses `NeckUndeclared`, naming the part and pad, and the footprint test's reason where it is cheap. It never necks silently.
- **F12:** a listed part with no courtyard is refused by name, `NeckPartNoCourtyard`, before routing.
- **The emit's `NeckUndrawn`** (c1) goes: a declared neck is now drawn.

## Predictions (fixture: Sentinel-03 with `VDD_3V3_RF` in `SUPPLY_RF` at 1,000 µm, neck `{width_um: 200, max_length_um: 1500, parts: ["U31"]}`)

**E1. It routes.** The neck is drawn at U31.14 alone (about 80 %). If the router needs a neck elsewhere, U30.1 is the likeliest (0.6 mm gap), and it is refused `NeckUndeclared` by name. Then I report the part and its reason, and a board follow-up adds it to the list.

**E2. U31's necked length:** 0.75–1.25 mm (MEASURE-Q2: the courtyard's 0.25 mm inside the pad, plus the class's 0.5 mm half-width, plus the grid's 125 µm steps). It is under the declared 1.5 mm.

**E3. The RF bound,** from PREDICTIONS §2 C2 and §4, on this board without the split:
- **U31.14 a leaf** (my point, about 70 %): **182.0 mV, band 147.5–207.9.** It fails 145, as stage c is meant to.
- **On the U13 → U30 path:** **183.7 mV (149.2–209.6).**
- **With the split** (d–h), for the ruling: 94.3 (76.8–120.1), or 96.0 (78.5–121.8).

**E4. The dev emit time, uncapped,** with the RF class declared: within ±15 % of 67–69 s. The wider track takes more of the grid near U13, U30 and U31.

**E5. The capped choice set**, re-read (F11's standing rule): with `fanout_max_um` 1,500 on `VDD_3V3` and the RF class declared together.
- **The chosen rung** stays rung 7 at step 1 (about 55 %), or a not-bounded-first rung if the RF track moves `/EXT_SDA`'s corridor.
- The set of rungs that route may shrink. I'll report it either way.

**E6. INV-08:** with no neck declared, every committed specification gives byte-identical emit and extract rows against `main` at 35. The work-count pins hold.

**E7. The refusals:**
- `NeckPartNoCourtyard` on a planted part with no courtyard;
- `NeckUndeclared` on a planted fine-pitch pad not listed;
- `NeckTooLong` at the router with a 0.5 mm `max_length_um` at U31.

**E8. Size:** 300–450 code lines and 200–300 test lines. Most of it is in `route.rs`: the per-edge width in `claim_edge`, the corridors, `segments()` and the escape lane, plus the courtyard keep-clear.
