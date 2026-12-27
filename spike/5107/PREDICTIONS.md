# AET-WO-5107: predictions

Written 2026-12-27 at about 00:05Z, before step 0's diagnostic run. They rest on 5104's two runs (`spike/5104/TWIN.md`) and on the static reading of `hello_uart`'s entry path: with `CPUID` 0, `crt0` takes the core-0 branch at `0x10000166`, copies `.data` from flash to SRAM, fills `.bss`, and calls `platform_entry`. Each line is scored in FEEDBACK.

## S0. The fault (step 0)

- **S0.1** The bootless case (`hello-norom`, `CPUID` 0) does not fault in `crt0`. It gets through the data copy and the BSS fill, and stops inside `runtime_init`: in the first call through `rom_func_lookup` (the bootrom table at `0x0` is empty), or at the first pre-`main` peripheral.
- **S0.2** PC `0xeffffffe` is an exception return or lockup value Renode reports. It is not code that ran there. CFSR is non-zero, with HFSR `FORCED` set, an escalated fault.
- **S0.3** The cause is the ROM table. `rom_func_lookup` reads the table pointer from the bootrom's header (at `0x14`–`0x18`, ROM data) and gets 0, or garbage, and the call jumps to an address that faults. It is not a peripheral poll.

## S1. The platform and the boot

- **S1.1** With the bootrom loaded, a direct entry at `hello_uart`'s vector (`hello-rom`) reaches `main` before booting through the bootrom does (`boot`). The bootrom's own path also needs OTP, QMI and the boot-path registers.
- **S1.2** `hello_uart` prints with **12–30** stubbed registers. The bootrom path (`boot`) needs more than 40, and is the one that stops.
- **S1.3** No Renode source change is needed for the direct entry. The bootrom path may need one, for the non-secure SCB alias.
- **S1.4** The platform is **40–80** lines.
