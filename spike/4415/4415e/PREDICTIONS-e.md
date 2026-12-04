# AET-WO-4415e: predictions, committed before the supply half is built or measured

2026-12-03, built to the 19:53Z ruling, from `main` `2ceb5b06`. The scope is the staging table's 4415e (`STOP.md` §4: the IR block, validation, `net_kinds` and DS-009, 300–570 lines) and d's handoffs:
- **F18:** `power_ground()` returns the declared net;
- **F21:** refused by name;
- **`GroundSplitGateReturn`:** from the declaration.

## The build

- **The IR half (`aethelgard-ir`):**
  - `power.ground_split` (`ground_split.rs`) as DESIGN §1.1 states it.
  - DESIGN §1.2's refusals, step 16c of `validate`. Eight of the nine are built.
    - **`GroundSplitUndeclared` is not built.** A connector pin naming an undeclared power ground is already refused, as `ConnectorNetUnknown`, naming the net (a connector cannot invent a net). A second name would have to guess from the net's spelling.
  - The net joins `own_nets` (`ReservedName` against a declared net) and `net_kinds` as a ground. DS-009 then admits it on a ground pin (Q2).
  - The tie joins `power::references`.
  - Specification 36 → 37, with every version-derived line regenerated (Q7).
- **The tie's crossing current** (`GroundSplitTieOverRated`) counts each current whose source returns on one ground and its load on the other:
  - a battery-fed regulator, when its membership differs from the input's;
  - a load, by its connector's pins (an anonymous load, by every connector carrying its domain);
  - a child regulator, by its membership;
  - a radio module, on `GND`.
  - **Measured before this file:** Sentinel-03 with J6–J8's ground pins on the power ground crosses DESIGN's 613 mA (U11 + U13). With them on `GND` it crosses 2,613 mA, which is refused.
- **The supply half (`supply.rs`):**
  - `power_ground()` returns `power.ground_split`'s net, and reads nothing else of the block (`INV-07`).
  - The battery loop's input current comes from `BatterySide::input_milliamps`, one formula shared with the tie's rating.
  - **F21:** a child regulator under a split whose part has no ground pin in the table, or whose ground pin is on neither ground, is refused as `GroundSplitChildUnread`, naming the child and the parent's domain. F21 proposed naming it unread and charging at R11; the ruling says refused.
  - The split arms' reference choices move into helpers, so planted boards reach each one.

## The predictions

| # | Prediction |
|---|---|
| E1 | `INV-08`: head and `main` + the bump alone give 225 of 225 identical rows. `main` → bump moves only named version lines, and `ORDERED.sha256` holds 10 of 10 |
| E2 | Each IR refusal is reached by a planted Sentinel-03 (two layers: sentinel-02-power). Accepted with J6–J8 on the power ground; refused, `GroundSplitTieOverRated`, with them on `GND` |
| E3 | The glue mutants listed below are each killed by a planted case. Each runs through the helper `supplies()` calls, or through `supplies()` where the CLI case reaches it |
| E4 | F21's two cases (no ground pin in the table; the pin on neither ground) are each refused, `GroundSplitChildUnread` |
| E5 | No committed specification declares `ground_split`, so the supply gate's verdicts on every committed board are unchanged (E1) |
| E6 | Size: about 210 IR lines, 40 in `supply.rs` and 280 of tests, so about 530 (band 450–650), not counting version-derived lines. Over about 600: stop, with the IR commit as e1 |

## The glue's mutants (F18), one each

1. `power_ground` returns `None` again.
2. `joins` gets an empty guarded list (the load dropped).
3. The shared module is dropped from the guarded list.
4. The child regulators' ground pins are dropped from a domain's entry.
5. The judged regulator is let back among the children (d's adversarial fix).
6. The domain's exit is emptied (no regulator ground pin).
7. A battery-fed regulator's entry is read on `GND` alone under a split.
8. The battery exit is emptied (`power.input`'s connector pads dropped).
9. The domain's dispatch goes to `charge`, not `split_charge`.
10. The battery dispatch goes to `charge`.
11. `Gate::split` is written `None`.
12. F21's refusal turns back into a silent drop.
