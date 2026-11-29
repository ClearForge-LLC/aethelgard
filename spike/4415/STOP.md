# AET-WO-4415 part (1): STOP, with the design, the table and the staging proposal

2026-11-29. Branch `wo/aet-4415-ground-split`, with `main` `6be7d1ee` merged in. No crate, example or CI file is changed. This branch holds only `spike/4415/` and `docs/work-orders/AET-WO-4415.FEEDBACK.md`.

**The record:**
- `DESIGN.md`: the split.
- `PREDICTIONS.md` and `PREDICTIONS-2.md`: committed before any probe.
- `RESULTS.md`: M1–M4, scored.
- `data/`, `out/`.

## 1. Answer first

- **The ruled combination is the split, L-V1 and L-RF2.** It passes both limits across the band **in arithmetic**:
  - `VDD_3V3` at 85.8 mV, band top 104.4, against 110, with a 1.5 mm cap covering U1's pins and the terminals;
  - `VDD_3V3_RF` at 94.3 mV, band top 120.1, against 145.
- **But M3 shows the router cannot yet meet any cap that passes**, and L-V1 is the lever `VDD_3V3` rests on.
  - **Routing order alone:** 4–5 pins miss at 1.5 mm.
  - **Holding whole nets:** `Unroutable` (`RESULTS.md` §2).
  - **The cause, read from the copper:** each `VDD_3V3`/`GND` pin pair at 0.5 mm pitch has one inward via site; the decoupling capacitors' pads hold the outward sites; and some signals land on sites after rip-ups.
- **What would meet it is untested:** paired site assignment plus a per-pad hold. So this is **not §7's "no combination passes both"**. L-V1 is undemonstrated, not shown short.
- **The split's own engine work (1,390–2,610 lines) delivers `VDD_3V3` only if L-V1 can be drawn.** So I propose ordering the stages by risk, with L-V1's drawability settled first (§4, Q-A, Q-B).
- **Routing alone moves `VDD_3V3` across its limit.** Four routings of the same parts give 138.6, 102.6, 113.6 and 100.1 mV with the split. A board that passes today by chance can fail at the next unrelated change. L-V1's refusal by name is what removes that fragility.

## 2. The design (pointers; changes since `DESIGN.md`)

- **The split:** `DESIGN.md` §1–§4, unchanged, with the 05:42Z rulings.
  - J5's pin 6 goes on `GND_PWR`, inside the region (`PREDICTIONS-2` §6).
  - The split's re-placement band is measured on the fixture and at Sentinel-03's adoption (Q9, ruled).
- **L-V1, as ruled:** `voltage_domains[].fanout_max_um`, covering every pin the gate reads, the terminals included. A pin over the cap is refused by name with its length and the cap. Absent means today's behaviour (`INV-08`). **Revised by M3:**
  1. **The gate's check reads each covered pin's routed exit** from the board and refuses `FanoutUnmet {reference, pin, length_um, cap_um}`. It does not trust the router (`INV-07`), and it works with today's router, by refusing.
  2. **The router: paired site assignment.** Before any net is queued, each covered pad is given a via site:
     - for a V/G pair at 0.5 mm pitch, one pin takes the inward site and the other a staggered second inward row;
     - an outward site is used only where nothing holds it.
  3. **The router: a per-pad hold.** The covered fan-out's edges and via are fixed, and the rest of the net is not. Today `fixed` is per net (`route.rs:878`), and `blockers` filters on it (`:1989`, `:1999`). The hold needs it per edge and via, with its own refusal text: today's says "the fixed copper of the pair".
- **L-RF2:** `VDD_3V3_RF` at 1,000 µm with the neck-down (`DESIGN.md` §5), ruled. Its drawability is untested.
- **F1, the gate's 62.5 µm cells:** `FEEDBACK.md` F1. Any class width is chosen at 313, 469, 625 or 782 µm or above.

## 3. The table

| | `VDD_3V3` / 110 mV, point (band) | `VDD_3V3_RF` / 145 mV, point (band) | Measured |
|---|---|---|---|
| Today (no split) | 286.7 | 220.8 | M1: identical |
| The split alone | 138.2 (73.8–209.0) | 133.2 (109.6–166.1) | four routings give 138.6, 102.6, 113.6 and 100.1; RF 133.1–133.6 |
| Split + (1) + (2) at 500 µm + neck-down | 82.8 (47.9–129.3) | — | not drawn |
| Split + L-V1 1.0 mm, U1's pins | 84.2 (68.2–102.8) | — | M3: 12 pins miss |
| Split + L-V1 1.5 mm, U1's pins | 92.4 (68.2–**111.6**) | — | fails in the band; M3: 4–5 pins miss |
| **Split + L-V1 1.5 mm, U1's pins and terminals** | **85.8 (61.2–104.4)** | — | M3: 4–5 pins miss with order alone |
| Split + L-RF2 1,000 µm | — | **94.3 (76.8–120.1)** | not drawn |

The capped rows assume the cap is met, so the band covers [0.625 mm, cap]. M3's boards put the return intercept 9–18 mΩ under the model, in the favourable direction, so the capped model is unvalidated in both directions until a board meets the cap.

## 4. The staging proposal (ordered by risk; each stage gated on a declared key, so every existing board stays byte-identical)

| Stage | Content | Lines | Why here |
|---|---|---|---|
| **P (scratch, no PR)** | Paired sites plus a per-pad hold, prototyped as M3 was. It reports misses at 1.0 and 1.5 mm on S03, then the extract. | — (scratch) | Settles L-V1's drawability before any engine line is spent (Q-B) |
| **4415a** | L-V1 in the IR and the gate: `fanout_max_um` (validation, version 33), the gate's `FanoutUnmet`, planted boards | 250–400 | Independent of the router. On its own it turns silent movement into a refusal |
| **4415b** | L-V1 in the router: paired site assignment and the per-pad hold | 450–850, **split b1 (sites) / b2 (hold)** to stay under 600 | The riskiest piece, first after P |
| **4415c** | The neck-down: `Segment` gains a width, and every per-segment width reader with it. Makes L-RF2 drawable | 270–540 | Serves L-RF2, (1) and (2). Independent of the split |
| **4415d** | `supply.rs`: the copper-read charge and its conditions, on planted boards | 200–320 | — |
| **4415e** | The IR block, validation, `net_kinds` and DS-009 (same version as 4415a if they land together) | 300–570 | — |
| **4415f** | Zones carry a region (reader, `copper()`, pour) | 330–640, may split f1/f2 | — |
| **4415g** | Schematic (rail, tie, members) + stack + router region masks + judge | 310–560 | — |
| **4415h** | Placer power group, region sizing, the fixture end to end, the planted cases, U10's junction screen, and the re-placement measured on the fixture (Q9) | 250–520, may split | — |

- **Totals:** L-V1 700–1,250; the neck-down 270–540; the split 1,390–2,610. That is **2,360–4,400 lines over 8–11 PRs.**
- **Against the 05:42Z ruling's "4415a–f":** M3 added L-V1's router stage and its split, so the stages are now a–h.
- The ruling's order (split first, then the levers) is the alternative. It spends the split's lines before `VDD_3V3`'s lever is known to draw.

## 5. Questions

- **Q-A (new).** Order by risk (P, then a–c, then the split), or the split first as ruled before M3?
- **Q-B (new).** Is the scratch probe P approved before stage b? It is about one session.
  - If P shows no per-pad assignment meets 1.5 mm with the terminals on Sentinel-03, **the remaining lever is placement.** That means moving the decoupling capacitors C2, C3, C8, C9, C19 and C38 off U1's outward via sites, which is `AET-WO-1325`'s area or a new placement rule, and §7's stop would apply there.
- **Q7 (open).** The version bump moves `specification_sha256` lines in 18 files under `boards/` and in S01-bench's MANIFEST, but no copper. Does that count as a board moving a byte? It now bites at stage a.
- **Open from `DESIGN.md`:**
  - **Q2:** connector pins name `GND_PWR` themselves.
  - **Q3:** the region is derived by the placer.
  - **Q4:** the J ≥ 2 rule: ⌊J/2⌋ or R11.
  - **Q5:** do capacitors count as joins?
  - **Q8:** the tie's rating covers only the on-board crossing, and the off-board loop is stated as uncovered.
