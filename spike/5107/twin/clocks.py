# AET-WO-5107: the CLOCKS block (0x40010000) as a Renode Python.PythonPeripheral.
# Datasheet section 8.1.7, "List of registers", PDF pp489-491 (rp2350-datasheet.pdf, sha256 b048edd5...c09c537).
#
# Why it isn't a constant: hello_uart polls CLK_REF_SELECTED and CLK_SYS_SELECTED for different values at different
# times. It waits for == 1 after selecting the reference source, then for (1 << src) after selecting the final source
# (runtime_init_clocks and clock_configure_undivided, hello_uart.elf 0x10000ffe, 0x1000100c, 0x10000d36, 0x10000d64).
# So the model keeps every register and derives the two SELECTED registers from their CTRL.SRC fields:
#   CLK_REF_SELECTED (0x38) = 1 << (CLK_REF_CTRL (0x30) & 3)
#   CLK_SYS_SELECTED (0x44) = 1 << (CLK_SYS_CTRL (0x3c) & 1)
# The datasheet says SELECTED has "one decoded bit for each of the clock sources enumerated in the CTRL SRC field".
# Hardware takes a few cycles to switch, and may briefly read all-0s; this model switches at once (an assumption).
# Every other register reads back what was written.
# The atomic aliases (datasheet section 2.1.3, PDF p24) are +0x1000 XOR, +0x2000 SET and +0x3000 CLR.
if request.isInit:
    regs = {}
else:
    reg = request.offset & 0xfff
    alias = (request.offset >> 12) & 3
    if request.isRead:
        if reg == 0x38:
            request.value = 1 << (regs.get(0x30, 0) & 3)
        elif reg == 0x44:
            request.value = 1 << (regs.get(0x3c, 0) & 1)
        else:
            request.value = regs.get(reg, 0)
    elif request.isWrite:
        v = int(request.value) & 0xffffffff
        old = regs.get(reg, 0)
        if alias == 0:
            new = v
        elif alias == 1:
            new = old ^ v
        elif alias == 2:
            new = old | v
        else:
            new = old & ~v
        regs[reg] = new & 0xffffffff
