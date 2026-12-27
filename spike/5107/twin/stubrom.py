#!/usr/bin/env python3
"""AET-WO-5107: write the twin's stub ROM, the one thing that answers `rom_func_lookup`.

Why: the A4 bootrom cannot run in Renode 1.17.0 (STEP0.md). Its lookup function at 0x8c begins
with an RCP (coprocessor 7) instruction, and Renode models no CP7. hello_uart's crt0 still calls
`rom_func_lookup`, which reads the 16-bit lookup-function pointer at ROM 0x16 and calls it
(datasheet section 5.4.1, "Locating the API functions", PDF p347).

What it does: for every code and flag, the lookup returns a pointer to `bx lr`. On the
direct-entry path hello_uart looks up exactly one function, `bootrom_state_reset` ('SR' = 0x5253),
twice (runtime_init_bootrom_reset and runtime_init_per_core_bootrom_reset). So that function
becomes a no-op. This is a stub, listed in TWIN.md's stub table.

Layout (Thumb):
  0x16  .hword 0x0021             lookup function at 0x20, Thumb bit set
  0x20  ldr r0, [pc, #4]          r0 = word at 0x28
  0x22  bx lr
  0x24  bx lr                     the function every lookup returns
  0x26  nop
  0x28  .word 0x00000025          0x24 | 1
"""
import struct
import sys

def image() -> bytes:
    rom = bytearray(0x2C)
    struct.pack_into("<H", rom, 0x16, 0x0021)
    struct.pack_into("<HHHH", rom, 0x20, 0x4801, 0x4770, 0x4770, 0xBF00)
    struct.pack_into("<I", rom, 0x28, 0x00000025)
    return bytes(rom)

if __name__ == "__main__":
    with open(sys.argv[1], "wb") as f:
        f.write(image())
