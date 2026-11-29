"""AET-WO-4415 part (1), the architect's 04:46Z ruling: VDD_3V3's own path, every
result as a band. Arithmetic only (no cargo, emit or container: the CPU hold).
Output: bands.txt. Inputs: perpin.txt (perpin.py over the two routed boards).

THE PER-PIN MODEL, fitted to both routed boards (pre-U32 rail3 and main's
scratch extract). Each of U1's power pins' bound is
    R = c + L * r200 + e
with L the pin's routed 200 um fan-out to its first plane via:
    r200 = 8.38-8.83 mOhm/mm on each board, 8.56 pooled;
    c = 23.7-25.3 (supply) and 30.4-30.6 (return) mOhm;
    the residual e is -3.4 .. +5.0 mOhm.
So U32's re-placement moved L, never c.

THE TRACK MODEL, read from the gate (supply.rs):
- `copper()` counts a 62.5 um cell (PITCH_NM, :1277) only when the whole cell
  lies inside the etched stadium (`in_union`, :260).
- The stadium's half-width is 0.4 W (200 permille etch, :763).
- Router tracks lie on the 125 um grid, which is cell boundaries.
- So the counted width is 125 um * floor(0.4 W / 62.5).
- rho/t = 958.7 mOhm*um/mm (rho at 125 C, 2.876e-8 Ohm*m, over 30 um).
- k is the bends' and diagonals' excess over a straight track: 8.56 / 7.67 =
  1.116 fitted at 200 um, banded 1.0 .. 1.25 for a widened track.
- This replaces PREDICTIONS P3's 2.40 mOhm/mm at 500 um (rho/t at 0.8 W,
  without the raster), which under-counted every track by 12-30 %.
"""
import math

RHO_T, CELL = 958.7, 62.5
K_FIT, K_LO, K_HI = 8.56 / (958.7 / 125.0), 1.0, 1.25
R200 = 8.56


def eff_um(w):
    return 2 * CELL * math.floor(0.4 * w / CELL)


def r(w, k=K_FIT):
    # 200 um is the fitted slope itself: its band is the fit's residual e, not k
    return R200 if w == 200 else RHO_T / eff_um(w) * k


C_SUP, C_RET = 24.75, 30.53     # fitted intercepts, both boards
E_LO, E_HI = -3.4, 6.2          # fit residual band: -3.4 .. +5.0 on the first two boards, +6.2 seen on M3 (on)
MOVE = 4.0                      # largest single-pin fan-out move observed (U1.130: 0.625 -> 4.625 mm)
L_MIN = 0.625                   # the shortest exit either board drew
SRC_L = 0.75                    # L2.2 (the gate's source) -> its first VDD_3V3 via, both boards
RET_L = 2.125                   # U11.1 (the gate's return, GND) -> its first GND via, both boards: 18.2 of c_ret
REGION = (0.0, 3.0)             # [inferred] In1.Cu carved by GND_PWR's region: return intercept rise
LOAD, LIMIT = 0.750, 110.0
OTHERS = ((0.505, 42.525), (0.261, 39.168))  # RF load, U13 input: on GND with the split, I * min(R11, entry)


def side(c, L, w, neck, term_l, k, e):
    """One worst pin's bound: intercept, a neck at 200 um beside U1's pad, the rest
    and the gate terminal's own fan-out at the class width w."""
    rw = r(w, k)
    n = min(neck, L) if w != 200 else 0.0
    return c - term_l * (R200 - rw) + n * R200 + (L - n) * rw + e


def total(S, R11, entry_scale=1.0):
    others = sum(i * min(R11, e * entry_scale) for i, e in OTHERS)
    return LOAD * (S + R11) + others


ROWS = []


def scenario(name, Ls, Lr, ws=200, wg=200, neck=0.6, cap=None, term=False):
    """Point at today's lengths. Band: each worst pin's L moved MOVE either way
    (under a cap: anywhere in [L_MIN, cap], or refused), plus the residual, the
    region, k's band on widened track, and the others' entries +-25 % (capped at R11)."""
    cs, cr = C_SUP, C_RET
    if term and cap is not None:
        cs -= max(0.0, SRC_L - cap) * R200
        cr -= max(0.0, RET_L - cap) * R200
    if cap is not None:
        ls, lr = min(Ls, cap), min(Lr, cap)
        ls_lo, ls_hi, lr_lo, lr_hi = L_MIN, cap, L_MIN, cap
    else:
        ls, lr = Ls, Lr
        ls_lo, ls_hi = max(L_MIN, Ls - MOVE), Ls + MOVE
        lr_lo, lr_hi = max(L_MIN, Lr - MOVE), Lr + MOVE
    pS = side(cs, ls, ws, neck, SRC_L, K_FIT, 0)
    pR = side(cr, lr, wg, neck, RET_L, K_FIT, 0)
    lo = total(side(cs, ls_lo, ws, neck, SRC_L, K_LO, E_LO),
               side(cr, lr_lo, wg, neck, RET_L, K_LO, E_LO) + REGION[0], 0.75)
    hi = total(side(cs, ls_hi, ws, neck, SRC_L, K_HI, E_HI),
               side(cr, lr_hi, wg, neck, RET_L, K_HI, E_HI) + REGION[1], 1.25)
    pt = total(pS, pR)
    v = "PASS across band" if hi <= LIMIT else ("pass at point, FAILS in band" if pt <= LIMIT else "FAIL")
    if cap is not None:
        v += " (or refused by name)"
    print(f"{name:56s} S {pS:5.1f} R11 {pR:5.1f} | {pt:6.1f} mV  band {lo:6.1f}-{hi:6.1f} / {LIMIT:.0f}  {v}")


print("VDD_3V3 with the split (limit 110 mV): 0.750*(S+R11) + 0.505*min(R11,42.5) + 0.261*min(R11,39.2)")
print("counted width / r(W) mOhm/mm at k fit (k 1.0-1.25): " + ", ".join(
    f"{w}: {eff_um(w):.0f} um / {r(w):.2f} ({r(w, K_LO):.2f}-{r(w, K_HI):.2f})" for w in (200, 300, 400, 500, 750, 1000)))
LS, LR = 5.5, 4.625  # main: U1.33 via C3.1 + U1.30; U1.130 via C19.2 + C16.2
scenario("split alone (today's copper)", LS, LR)
for w in (300, 400, 500):
    scenario(f"(1) VDD_3V3 class {w} um, neck 0.6 mm", LS, LR, ws=w)
for w in (300, 400, 500):
    scenario(f"(2) GND class {w} um, neck 0.6 mm", LS, LR, wg=w)
for w in (400, 500):
    scenario(f"(1)+(2) both {w} um, neck", LS, LR, ws=w, wg=w)
for c in (1.0, 1.5, 2.0):
    scenario(f"L-V1 cap {c} mm, U1's power pins", LS, LR, cap=c)
for c in (1.5, 2.0):
    scenario(f"L-V1 cap {c} mm, U1's pins + L2.2 + U11.1", LS, LR, cap=c, term=True)
scenario("L-V1 cap 2.0 (pins + terminals) + (1)+(2) 400 um", LS, LR, ws=400, wg=400, cap=2.0, term=True)

print()
print("VDD_3V3_RF with the split (limit 145 mV): 0.505*(S+R11) + (0.750+0.352)*R11")
# S_rf = BASE + n*VIA + L*r(500), solved from the two boards: 6 vias / 58.25 mm -> 216.227; 2 / 55.12 -> 179.400
r500 = r(500)
VIA = (216.227 - 179.400 - (58.25 - 55.12) * r500) / 4
BASE = 179.400 - 2 * VIA - 55.12 * r500
print(f"fitted: via {VIA:.2f} mOhm, base {BASE:.2f} mOhm, r(500) {r500:.3f} mOhm/mm")


def rf(S, R):
    return 0.505 * (S + R) + 1.102 * R


def rf_scen(name, w, L=55.12, neck_w=500, neck=0.6, track_band=3.13, via_band=4):
    """Band: the observed move either way (4 vias, 3.13 mm), k's band, R11_rf +-10 % [inferred]."""
    def S(k, n, l):
        nk = 2 * neck if w != neck_w else 0.0
        return BASE + n * VIA + (l - nk) * r(w, k) + nk * r(neck_w, k)
    pt = rf(S(K_FIT, 2, L), 26.505)
    hi = rf(S(K_HI, 2 + via_band, L + track_band), 26.505 * 1.1)
    lo = rf(S(K_LO, max(0, 2 - via_band), L - track_band), 26.505 * 0.9)
    v = "PASS across band" if hi <= 145 else ("pass at point, FAILS in band" if pt <= 145 else "FAIL")
    print(f"{name:56s} S {S(K_FIT, 2, L):5.1f} | {pt:6.1f} mV  band {lo:6.1f}-{hi:6.1f} / 145  {v}")


rf_scen("split alone, 500 um (today)", 500)
for w in (750, 1000):
    rf_scen(f"L-RF2 neck-down, class {w} um, necks 0.6 mm at 500", w)
rf_scen("L-RF3 U13 at U30's pin, 15 mm at 500 um [inferred]", 500, L=15.0, track_band=10.0)
