# AET-WO-4424 stage 2: predictions, committed before the A6 probe ran

The probe is `spike/4424/s2/a6.py`: Sentinel-03 as committed on `a8ea9f52`, with U32 tied by R92 and U30 bound, and nothing else. It runs on the merged stage-1 engine.

| # | Quantity | Predicted | Ground |
|---|---|---|---|
| 1 | emit | passes, 55–75 s | stage 1's planted emit was 61–77 s; one part fewer (no U33/C96) |
| 2 | `check drc`, `check erc` | 0, 0 | stage 1's planted board |
| 3 | U11's F.Cu pour (R5) | ≥ 700 mm², within ± 25 of the planted 713 | placement re-runs with one part fewer than the planted board |
| 4 | U30's leg | bounded; 3.0–5.0 mΩ, so 1.5–2.6 mV at about 505 mA, under the 3 mV margin | stage 1's planted 4,275 µΩ at 506 mA; one load row fewer (U33's 1 mA) |
| 5 | `extract`'s findings | `monitor_untapped` names nothing; no finding, exit 0 | U30 alone is bound, and its tap is the tie's sense pad |
| 6 | U30's window | passes, bottom within ± 10 mV of the planted 3,205,644 µV | |
| 7 | readiness (`verify`) | still names U31.B (`A6`'s intermediate state, the WO's A6) | U31.B is not bound in this probe |
| 8 | `extract` time | 850–1,200 s | stage 1: 986–1,101 s |

A7's ground term (U31.B, off the tie) is not measured by this probe: the engine to bind U31.B to a tied U32 is stage 2's to build.
