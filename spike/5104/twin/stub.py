# AET-WO-5104 item 4 (throwaway): the smallest Cortex-M33 image that needs no toolchain, hand-assembled Thumb.
# A vector table at the image's base (SP, then the reset vector), then: load the UART's data-register address,
# write 'O', 'K', '\n' to it, and spin. It tests Renode's core and a PL011 at an address, nothing else.
# Usage: python3 -I stub.py <out.bin> <base hex> <uart_dr hex>
import struct, sys
out, base, dr = sys.argv[1], int(sys.argv[2], 16), int(sys.argv[3], 16)
code_off = 0x100
code = [
    0x4803,                 # ldr  r0, [pc, #12]   (the literal below)
    0x224F, 0x6002,         # movs r2, #'O' ; str r2, [r0]
    0x224B, 0x6002,         # movs r2, #'K' ; str r2, [r0]
    0x220A, 0x6002,         # movs r2, #'\n'; str r2, [r0]
    0xE7FE,                 # b .
]
img = bytearray(code_off)
struct.pack_into('<II', img, 0, 0x20001000, base + code_off + 1)
img += b''.join(struct.pack('<H', h) for h in code)
assert len(img) == code_off + 0x10
img += struct.pack('<I', dr)   # the literal, at code_off + 0x10
open(out, 'wb').write(bytes(img))
