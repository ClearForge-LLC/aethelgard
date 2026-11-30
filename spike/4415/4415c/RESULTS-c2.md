# AET-WO-4415c c2: the router's neck-down — results

2026-11-30, against `PREDICTIONS-c2.md` (committed `ce3c346d`, before any build). Branch `wo/aet-4415c2-router-neck`, `main` `3ac0c729` (#437, specification 35) merged in.

The fixture is the predictions' own: Sentinel-03 with `VDD_3V3_RF` moved out of `POWER` into `SUPPLY_RF` at 1,000 µm, necked `{width_um: 200, max_length_um: 1500, parts: ["U31"]}` (`~/.cache/aet-4415/c2/mkspec.py`). The stack lays `/U13_SW` at the same class, as it lays every buck's SW net at its output domain's.

## What was built

- **A listed part's pad always escapes at the neck** (`route::lay_escapes`, `escape`).
  - Its side is the one whose straight leg leaves the courtyard soonest (`neck_side`), not the pad's side of its field.
  - The first leg runs straight from the pad's centre at the neck's width. The bend, where the class's width takes over, keeps the yard's margin (below). An `Escape` carries each leg's width, and the claims, the laid copper and `segments()` read it.
- **The class's other tracks keep clear of each listed courtyard by its half-width,** on both layers. Per net of a necked class, the nodes in the yard are closed in `open` and `hard_open`.
  - **The yard** (`in_yard`): within half-width plus half a pitch of the courtyard. Every point of a grid edge lies within half a pitch of one of its nodes, so an edge between two open nodes never puts copper in the courtyard (`a_track_between_two_nodes_clear_of_the_yard_never_meets_the_courtyard`, about a diamond whose corner sits 1 µm inside a half-width of an edge's middle).
- **`NeckUndeclared`** at the router, before any net is laid: a pad of a necked class's net that no track of the class's width can end at, on a part the neck does not list. It names the part and pad.
- **`NeckTooLong`** at the router: `route::necks` on the routed board, the judge `extract` runs.
- **`NeckPartNoCourtyard`** (F12) in `route::necks`, so the emit's pre-check and `extract` both refuse it before any bound.
- **`NeckUndrawn` goes.** The emit's pre-check keeps the parts' two refusals, before routing.

## Predictions against measurements

| | Predicted | Measured | |
|---|---|---|---|
| **E1** it routes | the neck at U31.14 alone (about 80 %); else `NeckUndeclared` at U30.1 | **Routes. One neck, at U31.14 alone.** KiCad's DRC in the pinned image, by the specification's rules (the courtyard rule included), on the final board `977b1ae3…`: **pass**, no finding (`check drc`, kicad-cli 10.0.7). `extract`'s reader reads it back. | hit |
| **E2** U31's neck | 0.75–1.25 mm, under 1.5 | **1.30 mm**, straight up from the pad's centre (83.1625, 88.3) to (83.1625, 87.0) | miss, by 0.05 mm |
| **E3** the RF bound, without the split | 182.0 mV leaf (147.5–207.9); 183.7 on the U13 → U30 path | **176.8 mV**, failing 145 | inside the band, 5.2 mV under my point |
| **E4** dev emit, uncapped | within ±15 % of 67–69 s | **84–90 s, +11 to +19 % over plain Sentinel-03** on the same binary and load | at the band's edge |
| **E5** the capped choice set | rung 7 at step 1 (about 55 %), or a not-bounded-first rung | **rung 2 at step 1, not bounded-first.** Every bounded-first call refuses. | the second branch |
| **E6** INV-08 | every committed specification byte-identical | **225 of 225 rows identical** against `main` `3ac0c729`, at `869c8cb2` and again at the head | hit |
| **E7** the refusals | three, by name | all three, plus the parts' refusals at emit | hit |
| **E8** size | 300–450 code, 200–300 tests | about 220 code added, 90 removed; about 280 tests | code under |

### E2: why 1.30 mm

U31's courtyard is notched: 87.85 mm beside the pads, 87.5 mm over the body. The bend at (83.125, 87.125) is 0.53 mm from the notch's corner (82.75, 87.5), inside the yard's 0.5625 mm. The first node clear of it is 87.0. The yard's half pitch costs at most 62.5 µm on any neck.

### E3: the RF bound

`extract` on the emitted board (dev, on the host, 994 s): `VDD_3V3_RF` **176,769 µV** at 505 mA against 145 mV, `fail`, as stage c is meant to fail without the split. `VDD_3V3` 281,929 µV against 110 mV (`main`'s uncapped Sentinel-03: 286,657, with `VDD_3V3_RF` at 500 µm in `POWER`). The routed tree's shape at U31.14, leaf or on the U13 → U30 path, is not separately measured: the bound sits under both points.

### E4: the dev emit's time

Furnace was shared (load 7–11) throughout, so each necked run is set beside the same binary's plain Sentinel-03 run, back to back (`/usr/bin/time`, dev).

| Run | Plain Sentinel-03 | Necked | Ratio |
|---|---|---|---|
| 1 | 73.85 s (load 7.3) | 87.68 s (load 9.3) | 1.19 |
| 2 | 81.15 s (load 10.8) | 90.02 s (load 11.0) | 1.11 |

Three necked runs alone gave 84.15, 87.55 and 84.29 s (load 7.8–9.6). The wider class costs rip-ups and, on three ladder calls, the work bound (E5). Every necked board was byte-identical (`977b1ae3…`).

### E5: the capped choice set (F11's standing rule)

Each refused call's error (a probe in the ladder, not committed: `~/.cache/aet-4415/c2/probe-e*.txt`). Rung indices are `RUNGS`' order: 0–3 not bounded-first, 4–7 bounded-first.

| | Routed calls | Chosen |
|---|---|---|
| **Uncapped,** `main` (4415b §6) | 15 of 16 | rung 7, step 1 |
| **Uncapped, the RF class necked** | **10 of 16.** Refused: rung 0 step 0 (`GND` still blocked by the I2C pair after 500 rip-ups); rungs 2 step 0 and 5 step 1 (`VDD_3V3_RF` cannot reach C94 pad 1); rungs 4 and 6 step 0, rung 3 step 1 (the work bound) | **rung 7, step 1** |
| **Capped 1.5 mm,** `main` (4415b §6) | 9 of 16 | rung 7, step 1 |
| **Capped, the RF class necked** | **7 of 16:** rungs 0–2 at step 0, 0–3 at step 1. Refused: every bounded-first call (seven at `/EXT_SDA`, "only held fan-outs of `VDD_3V3` stand in the way"; rung 7 step 1 at `/NRST`), and rung 3 step 0 (`VDD_3V3_RF` at C94 pad 1) | **rung 2, step 1** |

- **The chosen rung moves under the cap,** to a not-bounded-first rung. F11's one-rung dependency has come due (FEEDBACK F15).

### E6: INV-08

`spike/4415/4415b/hashlist-all.sh` over the 195 committed specifications (`~/.cache/aet-4415/b/specs.txt`), each emitted and, where a board is written, extracted, with release builds of `main` `3ac0c729` and c2 `869c8cb2`: **225 of 225 rows identical**. Sentinel-03's files digest is `43068383…`, the one c1 recorded.

The changes after `869c8cb2` touch only a necked net (`neck_at`, the yard, the escape's hand-over) or are equivalent without one: `open` now requires `hard_open` as well. `hard_track` is never written after it is built, and a claim only takes a node from free to an owner or to blocked, so a node open by the routed maps is open by the hard ones.

Measured again at the head (`45c3152a`, the code of `112bb67d`), the same 195 specifications and release build: **225 of 225 rows identical** to `main` `3ac0c729` (1,321 s, `~/.cache/aet-4415/b/hl/c2head/rows.tsv`).

### E7: the refusals

- **`NeckUndeclared`:** Sentinel-03 necked at U30 alone is refused before routing, naming `` `U31` pad 14 `` (`neck_tier1`). On the router's own board, a pad 0.1 mm off a listed courtyard is refused the same way.
- **`NeckTooLong`:** at the router, a neck that needs 1.625 mm against a 1 mm declaration.
- **`NeckPartNoCourtyard`:** a listed part with no courtyard, before routing.
- **`NeckPartOffClass`** (c1): still refused before routing, now asserted under 30 s (a route of Sentinel-03 takes over a minute).

## Mutants: 16 of 16 killed, one per new guard (`mutants-c2.py`, `~/.cache/aet-4415/c2/mut/`)

| Mutant | Killed by |
|---|---|
| `yard-hard-open`, `yard-nodes`, `legs-width` | `sentinel_03_draws_its_rf_neck_at_u31_and_reads_back_as_kicad_judges_it` |
| `yard-margin` | `a_track_between_two_nodes_clear_of_the_yard_never_meets_the_courtyard` |
| `escape-handover`, `escape-neck-width`, `neck-side`, `neck-side-shortest`, `segments-width` | the router's two neck tests |
| `necked-always-escapes` | the wide listed pad (J1) in `the_router_necks_…` |
| `undeclared`, `route-necks`, `no-courtyard` | `a_neck_the_board_needs_and_does_not_declare_or_longer_than_declared_is_refused_by_name` |
| `pcb-neck-kind` | `a_neck_the_board_needs_at_an_unlisted_part_is_refused_by_name` |
| `emit-precheck` | `a_neck_at_a_part_off_its_class_is_refused_by_name_before_routing` (its 30 s bound) |

- **The first run's `yard-open` survived.** The search reads `open` and `hard_open` together, so the yard in `hard_open` alone closed every node it reached. But `unhop`'s flatten reads `open` alone. So `open` now requires `hard_open`, and the yard is stated once; the re-run `yard-hard-open` is killed.

## The adversarial pass

Each attack aims at a false pass: a board the emit writes that the reader or KiCad refuses, or an un-necked board moved.

| Attack | Result |
|---|---|
| **An un-necked board moves** | Held. 225 of 225 rows; every new path reads a necked net only, and `open`'s change is equivalent without one (E6). |
| **A class track at the class's width meets a listed courtyard** | Held. Every node within half-width plus half a pitch is closed to the class on both layers, and an edge between two open nodes keeps its copper out (the diamond test, exact to 1 µm). The escape's hand-over leg keeps the same margin. |
| **A neck-width track in the dead band** (clear of the courtyard at the neck, so KiCad wants the class's width) | Held. Only an escape's first leg is laid at the neck, and it starts at the pad's centre, inside the courtyard. |
| **A neck merged with the class's copper into one track** | Held. Escapes are written as their own segments, never merged with the grid's. |
| **A neck longer than declared** | Held. `route::necks`, `extract`'s judge, runs on the routed board and refuses `NeckTooLong`. |
| **A necked class sharing a rule with an un-necked one** | Held. The yard is per net, not per rule kind, so the other class is not kept off the courtyard. |
| **A necked pad A′ would seal-escape at the class's width** | Not reached. The c1-era guard went in the reduction pass: A′ needs class-width nodes at the pad, and every one near a listed pad is in the yard. If a future footprint reached it, the reader and KiCad's DRC refuse the board. |
| **A pad beside a listed courtyard** | Refused `NeckUndeclared`, by name; the message's remedy is wrong for that case (FEEDBACK F17). |
| **A through-hole pad of the class on a listed part** | Not necked (escapes are SMD-only); its nodes are in the yard, so the router refuses it by name ("has no node clear"). No board has one. |
| **The emit judges the widths** | It does not re-read its board: the widths hold by construction, as above. `extract`'s reader and KiCad's DRC judge them (E1). |
| **B.Cu under a front courtyard** | Kept clear, which may be stricter than KiCad (FEEDBACK F16). |

## The reduction pass (diff)

- **The yard is one fact:** `in_yard` takes a segment, so a node (`a == b`) and the escape's hand-over leg share one margin; `open` requires `hard_open`, so the yard is read in one place.
- **One judge call site:** the drawn neck is judged in the router (`route::necks`), not again in the emit.
- **Removed:** the A′ guard (no fixture reaches it), `neck_at`'s courtyard test (`route::necks` already refuses `NeckPartNoCourtyard`), and a reserve-width change no test could tell apart.
- **Kept:** the emit's pre-check, which duplicates the router's `NeckPartOffClass` and `NeckPartNoCourtyard`, because it refuses before routing (F14's lesson), and its mutant is killed by the before-routing bound.

Reduction pass (diff): 2 duplicates removed (the yard's margin, the yard's read) · 2 dead paths removed (the A′ guard, `neck_at`'s courtyard test) · 1 duplicate kept on purpose (the emit's pre-check) · 0 findings. The removals were made during the build, so no separate net line count is claimed.
