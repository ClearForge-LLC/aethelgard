# AET-WO-3310: the control for the TXTF fix, predicted before it is ever run

Ruled 2026-12-24T22:09Z: ship main's pre-fix build of `examples/sentinel-02-bench.json` beside the fix's ELF, so the fix is separated from the spec drift on the same silicon (FEEDBACK F22).

**The control ELF.** `sentinel-02-bench-main.elf` is `1c1c5f26…ed69`: `build-elfs.sh`'s `sentinel-02-bench.elf` at `main` `08317d6b`, recorded since 19:05Z and never run.
- It was built before these predictions existed (`spike/3310/SHA256SUMS`, `README.md`).
- These predictions are committed before it is ever flashed.

**Same spec, fix alone.** Its generated tree and the fix's (`sentinel-02-bench-txtfc.elf`) differ by the closing IFCR word and the harness assertion alone (`diff -r`, `README.md`). The control writes `IFCR <- EOTC` (`0x08`) and never `TXTFC`, as the held ELF does.

## What is predicted, and why

- **On silicon, the held ELF** (2026-12-24T20:48Z and 21:29Z) behaved as follows:
  - U5's identity read, the first transfer, ended OK.
  - Configure 1, 2 and 3 and the data read ended RXP (`0x22020005`).
  - `SPI1.SR` read `0x00070012` at halt, with TXTF (bit 4) set.
- **The control's transfers are the held ELF's** (FEEDBACK F19). TXTF is set by the first transfer and never cleared, so every later TXDR write is ignored (RM0433 Rev 9 §50.4.11, p. 2174). The predictions are therefore the held ELF's silicon:
  - identity OK;
  - RXP from configure 1 through data;
  - TXTF set at halt.
- **The values:**
  - configure's read buffer is empty, so its value is 0 on RXP as on OK (FEEDBACK F4);
  - the identity and data values are recorded, never judged.
- **The record layout is the fix's,** from the same generated `main.rs`: boot word 0, U5 at words 6, 8, 10, 12 and 17.
- **The twin cannot show RXP** (Renode tags TXTF; `TXTFC-PREDICTIONS.md`). On the twin, the control's four RXP rows and its SR row disagree. That is expected and does not judge the control.
- **The outcomes, read together with the fix's rows:**
  - the control matches these predictions and the fix's rows agree: the fix alone made the difference;
  - the control ends OK: something in the spec drift changed U5's transfers, and the fix is not shown alone.

## The rows

| Row | Register | Address | Mask | Expected | Why |
|---|---|---|---|---|---|
| U5I.S | U5 ICM identity: status | `0x20000018` | `0xffffffff` | `0x22020000` | the first transfer starts with TXTF clear |
| U5I.V | U5 ICM identity: value (silicon not predicted) | `0x2000001c` | - | - | PA6 floating: recorded |
| U5C1.S | U5 configure 1: status | `0x20000020` | `0xffffffff` | `0x22020005` | TXTF still set: no frame moves, RXP |
| U5C1.V | U5 configure 1: value | `0x20000024` | `0xffffffff` | `0x00000000` | empty read buffer |
| U5C2.S | U5 configure 2: status | `0x20000028` | `0xffffffff` | `0x22020005` | TXTF still set: RXP |
| U5C2.V | U5 configure 2: value | `0x2000002c` | `0xffffffff` | `0x00000000` | empty read buffer |
| U5C3.S | U5 configure 3: status | `0x20000030` | `0xffffffff` | `0x22020005` | TXTF still set: RXP |
| U5C3.V | U5 configure 3: value | `0x20000034` | `0xffffffff` | `0x00000000` | empty read buffer |
| U5D.S | U5 data: status | `0x20000044` | `0xffffffff` | `0x22020005` | TXTF still set: RXP |
| U5D.V1 | U5 data: value, word 1 (silicon not predicted) | `0x20000048` | - | - | PA6 floating: recorded |
| U5D.V2 | U5 data: value, word 2 (silicon not predicted) | `0x2000004c` | - | - | PA6 floating: recorded |
| SR | SPI1.SR (TXTF, bit 4) at halt | `0x40013014` | `0x00000010` | `0x00000010` | never cleared (held: `0x00070012`, set) |
