# AET-WO-4414 (2): R2's cross-check, and the mutants that prove it bites

The Q2 ruling (2026-11-29T01:46Z) asks for R2's proof: the hash list (`HASHLIST.md`), a full-against-incremental cross-check after every rip event on every committed board, and planted mutants that the cross-check must catch.

## The check (`tools/apply-xcheck.py`, spike only)

- **What it compares:** after every `Router::refresh`, it copies the incremental maps (every kind and layer of `track` and `via`, and every junction's `near`), and checks that `dirty`, `dirty_nodes` and `dirty_tiles` are all clear. It then runs the full `Router::remap` and compares the two.
- **What it logs:** one line per refresh, giving the rung, the kind (`queue` for the net queue's event, `zone` for `Router::rip` in the zone loop), the event number in that router, the nets taken up, and `ok` or the first differing node per map with a count.
- **The incremental maps are put back afterwards,** so the run emits R2's own bytes, not the full rebuild's.
- **What ran:** every `examples/*.json` (`tools/hashlist.sh`) with the cross-check binary built from `9d143b42`. Raw lines are in `hashes/xcheck/<board>.tsv`, and the table below comes from `tools/xsummary.py`.
- **Its emitted bytes equal the before list on every board** (`hashes/xcheck/none.hashes.tsv`).
- **R2 also changes the zone loop:** `Router::rip`, which only the zone loop calls, is now `unlay` + `refresh`. `STOP.md` left the zone loop out of R1, so its incremental path is checked here as well: 30 zone events on the three two-layer boards. Sentinel-03 has none, as part (1) measured.

## Mutants (one binary each, the cross-check applied)

| mutant | what it plants | cross-check | bytes |
|---|---|---|---|
| `edge-short` | `edge_box` one `PITCH_NM` short: a taken-up edge's outermost cell is not reset, and a remaining edge that reaches a dirty node only from its last cell is not re-claimed | **fails on all 5 routed boards**, at the first event of each | move on 4 boards (`sentinel-02-bench` bytes do not move: caught by the cross-check alone) |
| `via-reach` | `via_box` drops the via's copper reach (`via/2 + max(track, via reach)`) and keeps only the hole reach (the failure shows the dropped term is the larger on the committed rules) | **fails on all 5 routed boards** (`sentinel-01-minimal`'s first event matched; its second fails) | move on 4 boards |
| `near-kept` | `unlay` leaves the ripped net's junction `near` as it was | **fails on Sentinel-03**, the only board with a junction rule, at its first event: `near[VDD_3V3]` 3,344 nodes | move on Sentinel-03. **Equivalent on the other four boards,** which carry no junction rule. |
| `no-refresh` | the net queue's event never refreshes: R1's one remap skipped (the R1 mutant from Q3) | not run (judged by bytes) | **every routed board is refused**, for example Sentinel-03 `Unroutable` `GND`: "cannot take U1 pad 31 to a via: no free path" |

No mutant survived on every board. `near-kept` survives where there is nothing for it to break.


### `x-none`

| board | queue events | zone events | match | mismatch | first mismatch: rung, event, nets taken up, first map |
|---|---|---|---|---|---|
| invalid-zero-domain | 0 | 0 | 0 | 0 | no refresh ran (no board routed) |
| sentinel-01 | 23 | 9 | 32 | 0 |  |
| sentinel-01-ext-bmp581 | 27 | 14 | 41 | 0 |  |
| sentinel-01-minimal | 9 | 7 | 16 | 0 |  |
| sentinel-02-bench | 6 | 0 | 6 | 0 |  |
| sentinel-02-bench-hse8 | 0 | 0 | 0 | 0 | no refresh ran (no board routed) |
| sentinel-03 | 2405 | 0 | 2405 | 0 |  |

### `x-edge-short`

| board | queue events | zone events | match | mismatch | first mismatch: rung, event, nets taken up, first map |
|---|---|---|---|---|---|
| invalid-zero-domain | 0 | 0 | 0 | 0 | no refresh ran (no board routed) |
| sentinel-01 | 28 | 9 | 0 | 37 | bounded_via_cost: 24, bounded_first: false, pour_step: 0; queue event 1; VDD_3V3,/I2C_SCL; `via[0]@12821:124!=0x193` |
| sentinel-01-ext-bmp581 | 33 | 16 | 0 | 49 | bounded_via_cost: 24, bounded_first: false, pour_step: 0; queue event 1; VDD_3V3,/I2C_SCL; `via[0]@13161:123!=0x193` |
| sentinel-01-minimal | 10 | 7 | 0 | 17 | bounded_via_cost: 24, bounded_first: false, pour_step: 0; queue event 1; /I2C_SCL,/U2_SDO; `via[0]@12195:112!=0x40` |
| sentinel-02-bench | 6 | 0 | 0 | 6 | bounded_via_cost: 24, bounded_first: false, pour_step: 0; queue event 1; /IMU_SCK,/IMU_CS,/IMU_MOSI; `via[0]@28259:118!=0x381` |
| sentinel-02-bench-hse8 | 0 | 0 | 0 | 0 | no refresh ran (no board routed) |
| sentinel-03 | 2659 | 0 | 0 | 2659 | bounded_via_cost: 24, bounded_first: false, pour_step: 0; queue event 1; GND,VDD_3V3; `via[0]@247308:2!=0x16` |

### `x-via-reach`

| board | queue events | zone events | match | mismatch | first mismatch: rung, event, nets taken up, first map |
|---|---|---|---|---|---|
| invalid-zero-domain | 0 | 0 | 0 | 0 | no refresh ran (no board routed) |
| sentinel-01 | 22 | 9 | 0 | 31 | bounded_via_cost: 24, bounded_first: false, pour_step: 0; queue event 1; VDD_3V3,/I2C_SCL; `via[0]@13941:124!=0x30` |
| sentinel-01-ext-bmp581 | 33 | 15 | 0 | 48 | bounded_via_cost: 24, bounded_first: false, pour_step: 0; queue event 1; VDD_3V3,/I2C_SCL; `via[0]@14311:123!=0x30` |
| sentinel-01-minimal | 9 | 7 | 1 | 15 | bounded_via_cost: 24, bounded_first: false, pour_step: 0; queue event 2; VDD_3V3,/I2C_SDA; `via[0]@13609:128!=0x26` |
| sentinel-02-bench | 6 | 0 | 0 | 6 | bounded_via_cost: 24, bounded_first: false, pour_step: 0; queue event 1; /IMU_SCK,/IMU_CS,/IMU_MOSI; `via[0]@31099:118!=0x36` |
| sentinel-02-bench-hse8 | 0 | 0 | 0 | 0 | no refresh ran (no board routed) |
| sentinel-03 | 3096 | 0 | 0 | 3096 | bounded_via_cost: 24, bounded_first: false, pour_step: 0; queue event 1; GND,VDD_3V3; `via[0]@10761:2!=0x2759` |

### `x-near-kept`

| board | queue events | zone events | match | mismatch | first mismatch: rung, event, nets taken up, first map |
|---|---|---|---|---|---|
| invalid-zero-domain | 0 | 0 | 0 | 0 | no refresh ran (no board routed) |
| sentinel-01 | 23 | 9 | 32 | 0 |  |
| sentinel-01-ext-bmp581 | 27 | 14 | 41 | 0 |  |
| sentinel-01-minimal | 9 | 7 | 16 | 0 |  |
| sentinel-02-bench | 6 | 0 | 6 | 0 |  |
| sentinel-02-bench-hse8 | 0 | 0 | 0 | 0 | no refresh ran (no board routed) |
| sentinel-03 | 2543 | 0 | 0 | 2543 | bounded_via_cost: 24, bounded_first: false, pour_step: 0; queue event 1; GND,VDD_3V3; `near[VDD_3V3]x3344` |
