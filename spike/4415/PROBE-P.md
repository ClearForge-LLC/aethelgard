# AET-WO-4415 probe P: paired via-site assignment plus a per-pad hold, on Sentinel-03 as `main` places it

2026-11-29, to the architect's 06:53Z ruling (Q-B). This is scratch only. The prototype is `out/p-prototype.diff` against `main` `6be7d1ee`, gated on `AET_PROTO_P`, and is never committed to a crate. **With the variable unset, the emit is byte-identical to `main`'s** (board, schematic and BOM compared, for each of the three variants).

**Covered:** U1's 26 power pins, plus the gate's terminals L2.2 and U11.1 (`AET_PROTO_P=U1,L2.2,U11.1`).

**Measured** with `data/perpin.py`: each pin's routed walk to its net's first via on the emitted board, as in M1–M3. The bounds come from `main`'s `extract`.

## 0. Answer first

- **The 1.5 mm cap, terminals included, is met on every pin, and so is 2.0 mm.** This is P3, which assigns via sites jointly over each run of consecutive power pins.
  - Every one of U1's 26 pins exits within 1.25 mm. U11.1 is at 1.125 mm and L2.2 at 0.75.
  - **So no placement stop:** no decoupling capacitor has to move.
- **`VDD_3V3` with the split: 72.8 mV against 110** (worst supply 35.9 mΩ at U1.30; R11 30.5 mΩ at U1.31).
  - It lands inside the band predicted for this cap (85.8, band 61.2–104.4) and under its point.
  - Without the split, today's gate gives 173.5 mV, against 286.7 on `main`.
- **The 1.0 mm cap is not met.** 9 of U1's pins (eight `GND`, one `VDD_3V3`) and U11.1 exit at 1.125–1.25 mm, the second via row that a 0.5 mm pitch pair forces.
- **`VDD_3V3_RF` is unchanged** at 133.0 mV with the split, so L-RF2 is still needed for the band.
- **Emit time: 104.8–111.0 s** on the `dev` profile (host load 5.9–9.2), against `main`'s 66.0–66.4 s (M4).
  - The extra 40 s is the probe's brute-force search: every order times shallow/deep for each run, on every rung.
  - **Stage b must bound it.** As probed, it is over 4414's goal of about 105 s.

## 1. The table

| Variant | What it does | Misses at 1.0 / 1.5 / 2.0 mm (U1's pins + terminals) | Worst S / R11, mΩ | `VDD_3V3` with the split / 110 | `VDD_3V3_RF` with the split / 145 | Emit (release) |
|---|---|---|---|---|---|---|
| (M3, for comparison) | covered pads first, no hold | 12 / 4–5 / 3–4 | 61.0 / 58.8 ; 40.4 / 61.4 | 113.6 ; 100.1 | 133.6 ; 133.1 | 52.0 s |
| **P1** | each covered pad held before any net is queued. For a V/G neighbour pair, the order with the smaller worst length | 10 / 2 (G16, G31 at 2.125) / 2 | 32.1 (U1.33) / 37.2 (U1.31) | **78.4** | 133.8 | 43.1 s |
| P2 | P1, plus the first pad of a pair may take a second-row site (≥ 1.6 mm from its pad) | 12 / 2 (V32 at 2.75, V33 at 4.25) / 2 | not extracted | — | — | — |
| **P3** | P2's choices over each run of up to 4 consecutive covered pins: every order times shallow/deep, the best worst length | **10 (G38, G51, G61, G83, G94, G120, G130 at 1.125; G16, V30 at 1.25; U11.1 at 1.125) / 0 / 0** | **35.9 (U1.30) / 30.5 (U1.31)** | **72.8** | 133.0 | 89.7 s |

**P3's lengths, mm:**
- `VDD_3V3` (16 pins): 0.5, 0.625 × 11, 0.75, 0.875, 1.0, 1.25.
- `GND` (10 pins): 0.625, 1.0, 1.125 × 7, 1.25.
- The terminals: L2.2 0.75, U11.1 1.125.

**Records:**
- `out/p3-lengths.txt`, `out/p3-perpin.txt`, `out/p3-extract.json`;
- `out/p1-*` and `out/p2-lengths.txt`;
- `out/p-time.tsv`.

**Why P1 missed** (`out/p1-sites.txt`), and why P3 does not:
- **U1.31** sits between two `VDD_3V3` vias, 0.51 mm away on both sides. **U1.16's** inward corridor is held by U1.17's via.
- Both outward sites are held by C3.1 and C2.1, 0.79 mm away.
- P3 sets a neighbour's via one row deeper, which opens the corridor. So **the decouplers' placement is not a dependency at 1.5 mm.**
- **At 1.0 mm it would be:** the second inward row is 1.125–1.25 mm routed, and the outward sites are the decouplers'.

## 2. The band model against P

| Board | Supply residual vs the pooled fit, mΩ | Return residual, mΩ |
|---|---|---|
| P3 | −1.7 … +1.9 | −13.1 … −8.6 |

- **The supply side holds the fit** (8.56 mΩ/mm from a 24.75 mΩ intercept).
- **The return side lands 9–13 mΩ under it, as on M3's boards.** Holding the fan-outs first gives a better ground network: the RF load's `GND` entry 42.5 → 33.8 mΩ, U13's input 39.2 → 29.1.
- **So the capped model is conservative on the return side.** It is now validated by one board that meets the cap: measured 72.8 mV against the 85.8 point, inside 61.2–104.4.

## 3. What this sets for stage b (L-V1 in the router)

1. **Hold per pad, not per net.** `near` must not name held copper as rippable. `unlay` must re-lay it. `route_ground` must start from the net's laid copper. P's diff does all three in about 60 lines.
2. **Assign sites over runs of consecutive power pins**, not pin by pin and not pair by pair. P2 shows that the pairwise version fixes `GND` and breaks the V V tail of the run 30–33.
3. **Bound the assignment's search.** P3's exhaustive search costs about 40 s of emit (`dev`). A run is at most 4 pins here, but the search must be bounded by count, or done once rather than per rung. Its cost is stage b's acceptance figure.
4. **The cap's value is the board's** (05:42Z ruling). On Sentinel-03 as placed, 1.5 mm with the terminals is drawable, and 1.0 mm is not.
