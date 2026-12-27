#!/usr/bin/env python3
"""AET-WO-5107: write the twin's stub ROM, the one thing that answers `rom_func_lookup`.

Why: the A4 bootrom cannot run in Renode 1.17.0 (STEP0.md). Its lookup function at 0x8c begins
with an RCP (coprocessor 7) instruction, and Renode models no CP7. hello_uart's crt0 still calls
`rom_func_lookup`, which reads the 16-bit lookup-function pointer at ROM 0x16 and calls it
(datasheet section 5.4.1, "Locating the API functions", PDF p347).

What it does: it answers only the lookup hello_uart makes. On the direct-entry path that is
`bootrom_state_reset` ('SR' = 0x5253), looked up twice (runtime_init_bootrom_reset and
runtime_init_per_core_bootrom_reset). For that code it returns a pointer to `bx lr`, so the call
is a no-op; for any other code it returns 0 ("not found"). The flags in r1 (Secure, Non-secure,
RISC-V, data) are not checked. The real ROM would check them, and its bootrom_state_reset would
reset the bootrom's own state (datasheet section 5.4.8.1, PDF p353, listed for Arm-S and RISC-V).
All of that is skipped. TWIN.md lists this as a stub row.

Layout (Thumb):
  0x16  .hword 0x0021             lookup function at 0x20, Thumb bit set
  0x20  ldr r2, [pc, #12]         r2 = 0x5253 (word at 0x30)
  0x22  cmp r0, r2
  0x24  bne 0x2c
  0x26  ldr r0, [pc, #12]         r0 = word at 0x34: the no-op, 0x38 | 1
  0x28  bx lr
  0x2a  nop
  0x2c  movs r0, #0               any other code: not found
  0x2e  bx lr
  0x30  .word 0x00005253
  0x34  .word 0x00000039
  0x38  bx lr                     bootrom_state_reset, stubbed
  0x3a  nop
"""
import struct
import sys

def image() -> bytes:
    rom = bytearray(0x3C)
    struct.pack_into("<H", rom, 0x16, 0x0021)
    struct.pack_into("<8H", rom, 0x20, 0x4A03, 0x4290, 0xD102, 0x4803, 0x4770, 0xBF00, 0x2000, 0x4770)
    struct.pack_into("<II", rom, 0x30, 0x00005253, 0x00000039)
    struct.pack_into("<HH", rom, 0x38, 0x4770, 0xBF00)
    return bytes(rom)

if __name__ == "__main__":
    with open(sys.argv[1], "wb") as f:
        f.write(image())
