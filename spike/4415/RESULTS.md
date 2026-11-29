# AET-WO-4415 part (1): results, scored against `PREDICTIONS.md` (`757925f1`) and `PREDICTIONS-2.md` (`2da75e64`)

2026-11-29. The probes ran after 4414 merged (`6be7d1ee`, merged into this branch as `4698ad10`), one at a time, at `nice -n 10`, on the host. None needed a container, since none runs KiCad.

**Binaries:**
- `main`'s CLI (release, and `dev` for M4's comparison);
- M3's scratch prototype, built in a detached scratch worktree. Its diff is `out/m3-prototype.diff`; it is never committed to a crate.

**Records:** `out/`. The readers are in `data/`.

## 0. Answer first

1. **M1 hits.** `main`'s own board gives every term to the µV of the scratch extract, and the per-pin walk is identical. The board differs only in its `generator_version` line.
2. **F1 is confirmed (M2).** At 550 µm drawn, `VDD_3V3_RF` routes the same 55.12 mm, 2-via path and bounds at **the same 179,400 µΩ** as at 500 µm: both count as 375 µm. M2's own prediction (refused at U31 pad 14, low confidence) **missed**: 550 µm draws.
3. **M3 misses, and it is the result that matters.** Routing order alone does not meet the fan-out cap that L-V1 needs.
   - **At 1.5 mm:** 4 pins miss in one order and 5 in the other. **At 1.0 mm:** 12 miss in each.
   - **Holding whole nets fixed** makes Sentinel-03 `Unroutable`: at U1 pad 23 (`/U1_OSC_IN`), or at Y1 pad 4 once the oscillator goes first.
   - **The cause, read from the copper:**
     - each `VDD_3V3`/`GND` pin pair at 0.5 mm pitch competes for one inward via site;
     - the outward sites are taken by the decoupling capacitors' pads (C2, C3, C8, C9, C19, C38);
     - some rip-ups put signals on the sites.
   - **L-V1 is undemonstrated, not shown short.** A per-pad hold with paired site assignment is untested (`STOP.md` §1).
4. **Routing alone moves `VDD_3V3` across its limit.** Across four routings of the same placed parts, `VDD_3V3` with the split gives **138.6, 102.6, 113.6 and 100.1 mV** against 110.
5. **M4 hits** once compared like with like. `dev` profile: 66.0–66.4 s, 261 s CPU, against 4414's 66.1 / 261. The first `release` runs (50.9–51.7 s) missed the ±3 % prediction because I timed a different profile, my method error.

## 1. The probes

| Probe | Predicted | Measured | Score |
|---|---|---|---|
| **M1** `extract` on `main`'s S03 | identical to the scratch extract, to the µV | identical: 286,657 / 220,845 µV, every term (`out/m1-extract.json`); spec sha `daa9d382…` = the file's | **hit** |
| M1's `perpin.py` | the §1 fit holds on the repository's own board | identical walk and lengths (`out/m1-perpin.txt`) | **hit** |
| **M2** `VDD_3V3_RF` at 550 µm | refused at U31 pad 14 (low confidence) | routes (`out/m2-emit.txt`) | **miss** |
| M2's bound (F1, `PREDICTIONS-2` §2) | 550 counts as 375 µm, so no gain over 500 | RF supply 179,400 µΩ, the same path (55.12 mm, 18.38 F + 36.75 B, 2 vias) | **hit** |
| **M3** L-V1 prototype: covered pads first, own via only | 1.0 mm met, or missed only beside a signal stub; 1.5 mm with the terminals met on every pin | 1.0 mm: 12 misses either order. 1.5 mm: 4 or 5. 2.0 mm: 4 or 3. Holding whole nets: `Unroutable` (§2) | **miss** |
| **M4** emit baseline | within ±3 % of 4414's 66.1 s | `dev`: 66.01 / 66.35 / 66.39 s, 261 s CPU, hash `43068383…` every run (`out/m4-runs.tsv`). `release`: 50.9–51.7 s, 206–209 s CPU | **hit** (`dev`); the `release` runs were not the comparison |

## 2. M3 in detail

**Covered:** U1's 26 power pins, plus L2.2 and U11.1 (`AET_PROTO_FANOUT=U1,L2.2,U11.1`). With the variable unset, the prototype's emit is byte-identical to `main`'s: all three files compared.

| Variant | Sentinel-03 | Misses at 1.0 / 1.5 / 2.0 mm (pins) | Worst S / R11, mΩ | `VDD_3V3` with the split |
|---|---|---|---|---|
| `on`: `VDD_3V3` then `GND`, routed first | routes, 52.0 s | 12 / 4 (V30; G16, G83, G107) / 4 | 61.0 (U1.30, 3.875 mm) / 58.8 (U1.107, 5.375 mm) | 113.6 mV, fails |
| `rev`: `GND` then `VDD_3V3` | routes | 12 / 5 (V30; G16, G130, G38, G31) / 3 | 40.4 (U1.30, 1.875) / 61.4 (U1.31, 4.75 through C38.2 and C39.2) | 100.1 mV, passes, with pins over the cap |
| `fix` and `fixrev`: plane nets fixed once routed | **`Unroutable`** `/U1_OSC_IN`: "cannot reach U1 pad 23: only the fixed copper … stands in the way" | — | — | — |
| `osc` and `oscrev`: oscillator first and fixed too | **`Unroutable`** `GND`: "cannot take Y1 pad 4 to a via" | — | — | — |

Refusals are in `out/m3-fixed-refusals.txt`. The router's text says "of the pair" because today `fixed` only ever means a pair (`route.rs:878`). A real hold needs its own refusal.

**What sits on each missed pin's nearest via sites** (`data/sites.py` → `out/m3-sites.txt`, inward and outward 1.4 mm from the pad centre):
- **Inward:** the neighbouring pin's via of the other plane net, 0.51 mm away. This is the case for G16, G38, G83, G107 and G130 in `on`, and for V108 in `rev`.
  - At 0.5 mm pitch, a 750 µm and a 600 µm via need 0.875 mm between centres, so only one of a V/G pair can take the inward site.
- **Outward:** the decoupling capacitors' pads, 0.6–0.8 mm away: C2 (G16), C3 (V30, G31), C8 (V84), C9 (V108), C19 (G130), C38 (V32, V33). Their tracks are there too.
- **Signals, after rip-ups:** `/WIFI_TX` (G130), `/FLASH_CS` (V33), `/CRSF_RX` (G38), `/EXT_SCL` (G83) and `/U1_OSC_IN` (G16, outward).

**What a working L-V1 would need, then:**
1. **Paired site assignment.** One pin of each V/G pair takes the inward site. The other takes a second, staggered inward row at about 1.4–1.6 mm routed, since the decouplers hold the outward sites.
2. **A per-pad hold** on those fan-outs alone, not on the whole net. A per-net hold is undrawable, as the two refusals above show.

The geometry puts that second pin at about 1.5 mm, so **1.5 mm with the terminals is the cap a working L-V1 could plausibly meet.** Its band top is 104.4 / 110 (§3).

## 3. The band model, re-checked on three new routings

| Board | Supply residual vs pooled, mΩ | Return residual, mΩ | Within −3.4 … +5.0? |
|---|---|---|---|
| M2 (550 µm RF; only routing moved) | −2.3 … +3.1 | −3.2 … +3.6 | yes |
| M3 `on` | −0.7 … **+6.2** | **−17.7 … −8.5** | no: supply over by 1.2; return far under |
| M3 `rev` | −7.8 … +2.2 | −16.6 … −9.8 | no: both under |

- **The return intercept fell further than modelled** on the prototype boards: about 9–18 mΩ, against the 8.6 the U11.1 terminal (2.125 → 1.125 mm) explains. Routing `GND` early changed the whole ground network (U10's input entry 50.3 → 40.7, the RF load's 42.5 → 31.8).
  - The direction is favourable.
  - **The capped model is unvalidated:** nothing yet measures a board that meets the cap.
- **`bands.py` re-run with the residual widened to +6.2** (`data/bands.txt`):
  - L-V1 at 1.5 mm on U1's pins alone **now fails at the band top (111.6 / 110).**
  - 1.0 mm on U1's pins: 102.8.
  - 1.5 mm with the terminals: **104.4.**
  - (1) + (2) at 500 µm: 129.3, still failing.
  - The RF rows are unchanged.

## 4. `VDD_3V3_RF` across the four routings

The RF path did not move in M2 or M3, so with the split the radio rail is 133.2, 133.2, 133.6 and 133.1 mV against 145. The band's ±4 vias come from U32's change alone (`PREDICTIONS-2` §3), and L-RF2 at 1,000 µm stays the lever (94.3 mV, band 76.8–120.1). The neck-down's drawability is untested here. It is stage f's measurement.

## 5. Scores against the committed predictions (summary)

- **`PREDICTIONS.md`:**
  - §2's terms: **hit** (M1).
  - P3's track model was already revised by `PREDICTIONS-2` §2, and that revision is **confirmed** (M2: 550 = 500 in the bound).
  - P4 L-V1 "≤ 87 mΩ, ≤ 96.6 mV": **not reached by routing order** (M3).
  - P8.2 and M4: **hit** with `dev`.
- **`PREDICTIONS-2.md`:**
  - §1, "U32 moved L, never c": **holds** on M2's board. It does not hold under a changed `GND` order (M3), where c_ret fell.
  - §4 drawability, "1.0 mm drawable if sites are reserved first": **not shown.** Reserving whole nets first is undrawable. Per-pad, paired reservation is untested.
  - §0.1 "only a fan-out cap passes across the band": stands as arithmetic, **but no routing yet meets a cap.**
