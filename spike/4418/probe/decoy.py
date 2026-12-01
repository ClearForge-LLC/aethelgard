"""AET-WO-4418 (1), F1: a decoy ELF that holds no firmware.

    python3 -I decoy.py SOURCE.elf OUT.elf

Reads SOURCE's `gpio_default_config` symbol (ELF32, little-endian, EM_ARM) and writes OUT: an ELF32 with no code,
one read-only allocated section holding only those bytes at the same address, one PT_LOAD over it, e_entry 0, and a
symbol table naming the one symbol. Nothing executable is in OUT (no SHF_EXECINSTR section, no PF_X segment).
"""
import struct
import sys

SYMBOL = b"gpio_default_config"


def read(path):
    b = open(path, "rb").read()
    assert b[:4] == b"\x7fELF" and b[4] == 1 and b[5] == 1, "want ELF32 little-endian"
    (e_shoff,) = struct.unpack_from("<I", b, 0x20)
    e_shentsize, e_shnum, e_shstrndx = struct.unpack_from("<HHH", b, 0x2E)
    secs = [struct.unpack_from("<IIIIIIIIII", b, e_shoff + i * e_shentsize) for i in range(e_shnum)]
    for s in secs:
        if s[1] != 2:  # SHT_SYMTAB
            continue
        strtab = secs[s[6]]
        for off in range(s[4], s[4] + s[5], 16):
            name, value, size, info, other, shndx = struct.unpack_from("<IIIBBH", b, off)
            end = b.index(b"\0", strtab[4] + name)
            if b[strtab[4] + name:end] == SYMBOL:
                sec = secs[shndx]
                start = sec[4] + (value - sec[3])
                return value, b[start:start + size]
    sys.exit(f"{path}: no {SYMBOL.decode()} symbol")


def write(path, addr, data):
    shstr = b"\0.rodata\0.symtab\0.strtab\0.shstrtab\0"
    strtab = b"\0" + SYMBOL + b"\0"
    ehsize, phsize, shsize = 52, 32, 40
    data_off = ehsize + phsize
    sym_off = data_off + len(data)
    sym_off += (-sym_off) % 4
    symtab = bytes(16) + struct.pack("<IIIBBH", 1, addr, len(data), 0x11, 0, 1)  # GLOBAL OBJECT in section 1
    str_off = sym_off + len(symtab)
    shstr_off = str_off + len(strtab)
    sh_off = shstr_off + len(shstr)
    sh_off += (-sh_off) % 4
    eh = b"\x7fELF" + bytes([1, 1, 1, 0]) + bytes(8)
    eh += struct.pack("<HHIIIIIHHHHHH", 2, 40, 1, 0, ehsize, sh_off, 0x05000200, ehsize, phsize, 1, shsize, 5, 4)
    ph = struct.pack("<IIIIIIII", 1, data_off, addr, addr, len(data), len(data), 4, 4)  # PT_LOAD, PF_R only
    shs = [
        bytes(shsize),
        struct.pack("<IIIIIIIIII", 1, 1, 2, addr, data_off, len(data), 0, 0, 4, 0),  # .rodata PROGBITS ALLOC
        struct.pack("<IIIIIIIIII", 9, 2, 0, 0, sym_off, len(symtab), 3, 1, 4, 16),  # .symtab -> .strtab
        struct.pack("<IIIIIIIIII", 17, 3, 0, 0, str_off, len(strtab), 0, 0, 1, 0),
        struct.pack("<IIIIIIIIII", 25, 3, 0, 0, shstr_off, len(shstr), 0, 0, 1, 0),
    ]
    out = bytearray(eh + ph + data)
    out += bytes(sym_off - len(out)) + symtab + strtab + shstr
    out += bytes(sh_off - len(out)) + b"".join(shs)
    open(path, "wb").write(out)
    print(f"decoy: {len(out)} bytes, {SYMBOL.decode()} {len(data)} bytes at {addr:#010x}, no code")


addr, data = read(sys.argv[1])
write(sys.argv[2], addr, data)
