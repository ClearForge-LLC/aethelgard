# AET-WO-5102: predictions, committed before any measurement

Written from the work order, `spike/5100/BOUNDARY.md`, and what the builder holds from `5100` and `5101`. Nothing at the base (`2d9f8337`) was measured before this commit. One prediction per step-0 item.

| # | Item | Prediction |
|---|---|---|
| P1 | Part gates in non-test code at the base | The six named sites (svd-hal `pin_table`, hwdef `mcu_row`, pincheck `named`, solve `reserved_pins`, twin `guard.rs`, eda `schematic.rs:1682`) plus **0 to 2 more** (most likely in the cli or chaos/evolve). If any is found, it is listed and step 0 stops on it |
| P2 | Line drift of the named sites since `de3c4adb` | Within ±40 lines of the work order's citations |
| P3 | Where an unknown part is refused today | `validate` accepts any part string today; the first refusal is at `solve` (reserved pins or `pin_table`), and `generate`, `emit`, `check pinout` and the twin each refuse at their own gate. So refusing at `validate` would **change which refusal comes first** for every later entry, and for `validate` itself: a step-0 stop with options |
| P4 | Refusal kinds | Each gate's kind and text is its own today (`UnknownPart`, `UnsupportedPart`, …); exit codes are 2 or 3 at the CLI. Each is pinned by 1–3 tests |
| P5 | `reserved_pins`' callers | 2 to 4 non-test callers, in the IR and eda; routing through `Family` moves no output |
| P6 | Ratchet scope | Every non-test item in `crates/*/src`, less `aethelgard_ir::family`; no narrower scope needed |
| P7 | Ratchet token pattern | `places.sh`'s `TOK`, carried byte-for-byte as a hand matcher (no regex crate) |
| P8 | Ratchet spans | Found by a hand scanner over item heads and brace depth, skipping strings, chars and comments; `#[cfg(test)]` modules skipped. Agrees with `items.py` on spans within a handful of items, and every disagreement explained |
| P9 | Ratchet baseline | **1,200 to 1,600** token-holding items across `crates/*/src` (the IR's own items added to `5101`'s 946 places outside it) |
| P10 | New dependency | None |
| P11 | Page guard citations | The sidecar starts from `1219`'s 26 source items and 63 row citations plus `5101`'s 9 rows, **about 98 rows**, plus **0 to 10** citations added since with no held page (`?`) |
| P12 | Sidecar path | `crates/aethelgard-ir/data/pages.tsv` passes the package and route checks; no fallback needed |
| P13 | `1351` sweep | The count rises by exactly 4, and none of the four fixtures fails a check the sweep runs |
| P14 | `AET-WO-4420` stage B | Not merged at step 0, so the `guard.rs` arm is deferred by (R3) |
| P15 | Changed lines | 1,200 to 2,000, under the 2,500 ceiling |
