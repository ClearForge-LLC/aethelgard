# AET-WO-3310: the TXTF fix on silicon, predicted before the build

Ruled 2026-12-24T21:30Z: the generated SPI driver closes a transfer with `IFCR <- EOTC | TXTFC` (`0x18`), and a build of `sentinel-02-bench` from this branch goes in the kit as a new, separate ELF, `sentinel-02-bench-txtfc.elf`. The held ELF (`375fd31a…9c02`) and its rows stay as they are.

These predictions were committed before that ELF was built. `collect.sh` cuts the table below into `rows.tsv`, after every existing row, and no existing line moves.

## What is predicted, and why

- **The held ELF on silicon** (2026-12-24T20:48Z):
  - U5's identity read (the first transfer) ends OK;
  - configure 1, 2 and 3 and the data read end RXP (`0x22020005`);
  - `SPI1.SR` reads `0x00070012` at halt, with TXTF (bit 4) set.
- **Why:** the driver cleared EOTC only. TXTF stays set after the first transfer, and "any write to the TxFIFO is ignored … when TXTF is set" (RM0433 Rev 9 §50.4.11, p. 2174). The next transfer then moves no frame, so no frame arrives (RXP).
- **With TXTFC written** at each transfer's end (§50.11.6, `SPI_SR` bit 4, p. 2226), every transfer starts with TXTF clear. So:
  - every U5 status reads OK, `0x22020000`;
  - TXTF reads 0 at halt.
- **The kit reads `SPI1.SR` only at halt, not after each transfer.** So the per-transfer evidence is each transfer's status word. A transfer that starts with TXTF still set ends RXP.
- **The values:**
  - Configure's read buffer is empty, so its value is 0, as 3304's sheet predicts.
  - The identity and data values depend on PA6, floating on the bench, so they are recorded and never judged, as 3304's are.
- **The record layout is the held ELF's,** read in the generated `firmware/src/main.rs` for `examples/sentinel-02-bench.json` at `08317d6b`:
  - boot word at word 0, `BOOT_MAGIC` `0x2100b007`;
  - U5 identity at word 6, configure at 8, 10 and 12, data at 17 (two value words).
- **The twin cannot tell this ELF from the held one.** Renode 1.17.0's `STM32H7_SPI` tags TXTF and TXTFC (L232, L258), so on the twin both ELFs end every transfer OK. On the twin, these rows prove the kit's paths, not the fix.

## The rows

| Row | Register | Address | Mask | Expected | Why |
|---|---|---|---|---|---|
| U5I.S | U5 ICM identity: status | `0x20000018` | `0xffffffff` | `0x22020000` | the first transfer, OK before and after the fix |
| U5I.V | U5 ICM identity: value (silicon not predicted) | `0x2000001c` | - | - | PA6 floating: recorded |
| U5C1.S | U5 configure 1: status | `0x20000020` | `0xffffffff` | `0x22020000` | starts with TXTF clear (RXP on the held ELF) |
| U5C1.V | U5 configure 1: value | `0x20000024` | `0xffffffff` | `0x00000000` | empty read buffer |
| U5C2.S | U5 configure 2: status | `0x20000028` | `0xffffffff` | `0x22020000` | starts with TXTF clear (RXP on the held ELF) |
| U5C2.V | U5 configure 2: value | `0x2000002c` | `0xffffffff` | `0x00000000` | empty read buffer |
| U5C3.S | U5 configure 3: status | `0x20000030` | `0xffffffff` | `0x22020000` | starts with TXTF clear (RXP on the held ELF) |
| U5C3.V | U5 configure 3: value | `0x20000034` | `0xffffffff` | `0x00000000` | empty read buffer |
| U5D.S | U5 data: status | `0x20000044` | `0xffffffff` | `0x22020000` | starts with TXTF clear (RXP on the held ELF) |
| U5D.V1 | U5 data: value, word 1 (silicon not predicted) | `0x20000048` | - | - | PA6 floating: recorded |
| U5D.V2 | U5 data: value, word 2 (silicon not predicted) | `0x2000004c` | - | - | PA6 floating: recorded |
| SR | SPI1.SR (TXTF, bit 4) at halt | `0x40013014` | `0x00000010` | `0x00000000` | TXTFC written after the last transfer (held: `0x00070012`, set) |
