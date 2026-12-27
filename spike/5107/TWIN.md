# AET-WO-5107: the RP2350 twin, and what it stands on

## The headline

**This is a direct-entry boot, not a bootrom boot.** The A4 bootrom does not run on Renode 1.17.0 (`STEP0.md`): Renode reads SAU_RBAR back unmasked, and the bootrom's own check of that read-back sends it to its panic. Past that check, the bootrom is full of coprocessor-7 (RCP) instructions Renode doesn't model. So the twin loads `hello_uart` into flash and enters at crt0 with the vector table in r0. A 60-byte stub ROM answers the one lookup the app makes.

RESULT-PENDING: the run, the case that printed, and the UART bytes.

## The D/A/R table: what is modelled, stubbed and assumed

**Classes**, as 5104's `TABLE.md` uses them for the twin's side:
- **M, modelled:** a Renode model, unmodified, does the job.
- **S, stubbed:** a fixed answer or a small script in place of the block. Each stub names its datasheet section (`rp2350-datasheet.pdf`, sha256 `b048edd5…c09c537`, PDF pages).
- **A, assumed:** something the twin takes as given without checking it.

| # | Item | Class | Where | Datasheet | What the twin does | What real hardware or ROM does that the twin skips |
|---|---|---|---|---|---|---|
| 1 | Cortex-M33 core 0, TrustZone on, Secure | M | `rp2350.repl` `cpu` | §3.7, p117 | Renode's `CortexM` `cortex-m33`, `enableTrustZone: true` | core 1 and the Hazard3 RISC-V cores are not present |
| 2 | NVIC, SysTick, SCB, SAU | M | `nvic` | §3.7.5, pp182–188 | Renode's models | SAU_RBAR bits [4:0] are not masked (F-1); the Non-secure SCB alias `0xE002ED00` is not mapped, and only the bootrom writes it |
| 3 | ROM, flash, SRAM | M | `rom`, `flash`, `sram` | §2.2, p28 | plain memory: 32 KiB, 4 MiB, 520 KiB | flash is plain memory, not XIP through QMI; no cache, no OTP, no boot image search |
| 4 | UART0 | M | `uart0` | §12.1, p872 | Renode's `PL011` | baud rate and clock are not checked against `clk_peri` |
| 5 | CLOCKS: `CLK_REF_CTRL` and `CLK_REF_SELECTED` | S | `twin/clocks.py` | §8.1.7, pp489–490 | SELECTED = `1 << (CTRL.SRC & 3)` | no glitchless mux, no divider, no frequency; the switch is instant (A2) |
| 6 | CLOCKS: `CLK_SYS_CTRL` and `CLK_SYS_SELECTED` | S | `twin/clocks.py` | §8.1.7, pp490–491 | SELECTED = `1 << (CTRL.SRC & 1)` | as row 5 |
| 7 | CLOCKS: every other register in the block | S | `twin/clocks.py` | §8.1.7; aliases §2.1.3, p24 | stores what is written, through the XOR, SET and CLR aliases | no clock runs; frequency counters read what was written |
| 8 | `RESETS.RESET_DONE` | S | `resets_done` | §7.5.3, p462 | reads `0x1fffffff`: every block out of reset | resets are not modelled: a block held in reset still answers |
| 9 | `XOSC.STATUS` | S | `xosc_status` | §8.2.8, p511 | reads STABLE (bit 31) | no oscillator, no startup delay |
| 10 | `PLL_SYS.CS` | S | `pll_sys_cs` | §8.6.5, p535 | reads LOCK (bit 31) | no PLL, no lock time; the VCO settings are not checked |
| 11 | `PLL_USB.CS` | S | `pll_usb_cs` | §8.6.5, p535 | as row 10 | as row 10 |
| 12 | `BOOTRAM.BOOTLOCK7` | S | `bootlock7` | §4.3.1, p315 | reads `0x80`: always claimed | no lock: a second claimant would also succeed |
| 13 | `SIO.CPUID` | S | `sio_cpuid` | §3.1.11, p58 | reads 0: core 0 | the rest of SIO is unmapped (spinlocks are software in this build) |
| 14 | ROM table lookup, `rom_func_lookup`'s target | S | `twin/stubrom.py` | §5.4.1, p347 | the halfword at `0x16` points to a lookup that answers only `'SR'`, and returns 0 ("not found") for any other code | the real lookup checks the flags in r1 (Secure, Non-secure, RISC-V) and holds the full table |
| 15 | `bootrom_state_reset` (`'SR'`), the one answered function | S | `twin/stubrom.py` | §5.4.8.1, p353 | `bx lr`: a no-op | the real function resets the bootrom's state per the flags in r0 (`0x1`, `0x2`, `0x4`) |
| 16 | The DCP (coprocessor 4) | RESULT-PENDING | | §3.6.2, p100 | | |
| 17 | Entry | A | `twin/run-boot.sh` | §5.2, p337 | PC = crt0's `_enter_vtable_in_r0` with r0 = `0x10000000`; crt0 sets VTOR and MSP | the bootrom's boot path: OTP, boot image search, flash setup, partition table, the CP7 and SAU setup |
| A1 | Every unmapped access reads 0 and drops writes | A | Renode | — | RESULT-PENDING: the list below | |
| A2 | Clock switches are instant | A | `twin/clocks.py` | §8.1.7 | | hardware may read SELECTED as 0 briefly |

## The count

RESULT-PENDING.

## Renode follow-ups a bootrom boot would need

Neither is made here (ruling 02:10Z). Each is a change to Renode's source.

- **F-1, SAU_RBAR RES0 masking.** ARMv8-M defines SAU_RBAR bits [4:0] as RES0; the RP2350 datasheet lists SAU_RBAR in §3.7.5 (PDF p188). Renode 1.17.0 reads back the written value unmasked (`0x4787` for `0x4780`), and the A4 bootrom checks the read-back at `0xd0`–`0xd4` and panics at `0xd6` (`STEP0.md`, `boot-tz`).
- **F-2, a coprocessor-7 (RCP) model.** §3.6.3, "Redundancy coprocessor (RCP)", PDF p108. The A4 image holds about 540 CP7 encodings, starting with the lookup function at `0x8c`. Renode models no CP7.
- RESULT-PENDING: F-3, the DCP.

## The unmapped accesses

RESULT-PENDING.
