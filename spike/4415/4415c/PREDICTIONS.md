# AET-WO-4415c: L-RF2 (`VDD_3V3_RF` at 1,000 µm by its net class, and the router's neck-down at fine-pitch pads) — predictions and the design's forks

2026-11-29, to the architect's 18:02Z ruling. The branch is `wo/aet-4415c-neckdown`, from #433's head `036e4461`.

**Order, stated:** two orientation measurements came first (§1). They establish *where* 1,000 µm is refused today, not anything the build will produce. The predictions (§3) are for the build's outcomes and come before any of it.

## 1. Orientation (M-c1, M-c2; Sentinel-03 at `main` `e31be4f9`'s router)

- **M-c1:** Sentinel-03 with `VDD_3V3_RF` moved from `POWER` (500 µm) into its own class at 1,000 µm. Emit refuses: `Unroutable`, `VDD_3V3_RF`: "U31 pad 14 has no node clear to end a track" (68 s). This is 4413's finding, still standing.
- **M-c2:** `VDD_3V3_RF`'s 15 pads on the `main` board, and each one's nearest foreign pad.
  - U31.14 (TSSOP, 1.475 × 0.400 mm): 0.25 mm from U31.13, the only one a 1,000 µm track cannot end at.
  - U30.1 (1.5 × 0.9 mm): 0.60 mm from U30.2.
  - C92/C94/C95.1 (0.95 × 0.90): 0.65 mm.
  - R30/R32/R91 (0.95 × 0.80): 0.85 mm.
  - The rest are 1.0 mm or more.
  - Today all 186.5 mm of its track is 500 µm.

## 2. The design, and three forks the build cannot settle alone

**What must change, whatever the forks:**
- **`Segment` gains a width**, and every reader of a track's width reads it per segment rather than from its net's class. That is about 32 sites: `route.rs` 20, `supply.rs` 5, `fab.rs` 3, `extract.rs` 2, `pour.rs` 1, `pcb.rs` 1.
- **The DRC rule** the board writes for the class (`rules.rs` `ClassRules`: "its tracks exactly its width", which KiCad checks at both bounds) must admit the neck, and only the neck.
- **The strict reader and `extract`** must read a necked segment at its own width, and the supply gate must bound it at that width.

**Fork 1: the declaration.**
- **(a) No new key.** The neck engages only at a pad where the class width can end nowhere, which today makes the board `Unroutable`. So no board that routes today can move. Its width is the board's default.
- **(b) A key on the class,** for example `net_classes[].neck {width_um, max_length_um}`. Optional; absent is today's router. That makes the specification 35, with every version-derived line regenerated as in 4415a, and the version-35 slot shared with any concurrent work order.
- **My lean is (b).** INV-06 and RUL-14 say nothing substitutes a default, and the neck's width and length are design choices the board should state. (a) would choose the board's default width silently.

**Fork 2: how the DRC rule admits the neck.**
- **(i)** One rule per neck, keyed on the courtyard of the part it necks at: `A.NetName == 'X' && A.intersectsCourtyard('U31')`, width min = max = the neck. The rest of the net stays exactly the class width.
- **(ii)** Loosen the class to min = neck, max = class. That is simpler, but it admits a narrow track anywhere on the net, a looser rule than today's.
- **My lean is (i).** It has to be shown in the image that KiCad 10.0.7 evaluates the condition as intended, as 1308 P4 measured the class rule. That is the build's first measurement.

**Fork 3: where a neck may stand.**
- Only on a segment that ends at the pad, within the declared length (or one track width, under (a)) of the pad's edge. The router lays the rest at the class width.
- A neck the router needs but the declaration does not allow is refused by name. It is never laid wider or longer.

## 3. Predictions for the build (any of the forks)

**C1. Drawability:** with the neck declared, Sentinel-03 with `VDD_3V3_RF` at 1,000 µm routes.
- **Necks:** at U31.14, certainly; at U30.1, likely, since 0.6 mm is under 1,000 µm plus clearance; possibly at C92/C94/C95.1.
- **My point:** 2–5 necks, each under 1 mm long.

**C2. The RF bound,** from part (1)'s `PREDICTIONS-2` §3 (S 102.5 mΩ at 1,000 µm, the necks about 2 mΩ):
- **Without the split** (this stage's board): `main`'s 220.8 mV, less 0.505 × (179.4 − 102.5), is **182.0 mV, band 147.5–207.9**. It **fails** against 145 across the band. The split is stages d–h.
- **With the split** (part (1)'s figure, for the ruling): **94.3 mV, band 76.8–120.1**. It passes across the band.

**C3. Nothing moves without the declaration:** every committed specification is byte-identical in its emit and extract (the 225-row hash list against `main`), and the work counts hold.

**C4. The emit's cost with the class declared:** `dev` within ±15 % of the uncapped 67–69 s. The wider track takes more of the grid near U30/U31, so more rip-ups there are possible.

**C5. The capped run's choice set** (the 18:02Z ruling: re-read on every capped run): with `fanout_max_um` 1,500 on `VDD_3V3` and the RF class declared together, the chosen rung stays rung 7 step 1. The other 9 routed calls may shrink, because the wider RF track contends with `/EXT_SDA`'s corridor. I'll report the set either way.

**C6. Size:** 450–750 lines with (b), about 120 of them the version bump's hand edits; 350–600 with (a). Most of it is the per-segment width through the readers. Likely at or over the line, said now.

## 4. Addendum before c2 measures (the 19:47Z ruling): the neck's term in C2

The supply gate reads each segment's own width (c1), so a neck's copper enters the bound at its own width.

- **U31's neck:** the courtyard extent (MEASURE-Q2), at least about 0.75 mm.
  - At a 0.2 mm neck the gate counts 125 µm of copper, 8.56 mΩ/mm (part (1)'s per-pin fit), so the neck is about **6.4 mΩ**.
  - The same 0.75 mm at 1,000 µm (750 µm counted) would be about 1.1 mΩ.
  - **The neck adds about +5.3 mΩ**, in place of part (1)'s "about 2 for the necks".
- **Whether it enters `VDD_3V3_RF`'s S depends on U31.14's place in the routed tree.** I don't know it before c2 routes. Both cases:
  - **U31.14 a leaf** (U31's own branch, off the U13 → U30 path): the neck carries only U31's few mA, so it adds under 0.1 mV. **C2 stands as stated:** 182.0 mV without the split (147.5–207.9), 94.3 with it (76.8–120.1).
  - **On the U13 → U30 path,** if the route passes through U31.14's pad: S becomes 102.5 − 2 + 5.3 = 105.8 mΩ, so +0.505 A × 3.3 mΩ = **+1.7 mV**. That gives **183.7 mV without the split (149.2–209.6)**, failing, and **96.0 with it (78.5–121.8)**, passing across the band.
- **My point is the leaf** (about 70 %): U31 is a level shifter, not on the radio's supply path by design, but the router may still pass through its pad.
