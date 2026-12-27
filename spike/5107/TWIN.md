# AET-WO-5107: the RP2350 twin, and what it stands on

## The headline

**This is a direct-entry boot, not a bootrom boot, and the build that prints is not the stock SDK build.** It sets `PICO_RUNTIME_SKIP_INIT_PER_CORE_ENABLE_COPROCESSORS=1`, which skips the per-core coprocessor setup; the stock build stops at its DCP instruction (F-3). Both were ruled at 06:10Z (D-1, D-2 in FEEDBACK).

**Why direct entry:** The A4 bootrom does not run on Renode 1.17.0 (`STEP0.md`): Renode reads SAU_RBAR back unmasked, and the bootrom's own check of that read-back sends it to its panic. Past that check, the bootrom is full of coprocessor-7 (RCP) instructions Renode doesn't model. So the twin loads `hello_uart` into flash and enters at crt0 with the vector table in r0. A 60-byte stub ROM answers the one lookup the app makes.

**`hello_uart` prints `AB Hello, UART!\n` (16 bytes, the expected text with CRLF off) on `rp2350.repl`.** The app is the build without the per-core coprocessor setup (`INPUTS.md`), because the unmodified build stops at its one DCP (coprocessor 4) instruction. It prints under both entries:
- **E1:** crt0's `_enter_vtable_in_r0`, with r0 = `0x10000000`;
- **E0:** the monitor sets VTOR, SP and PC.

**The run:** run 5, `twin/run-boot.sh`. One container through `capped-run` (6 GiB, swap 0, 4096 tasks), under the full-suite lock: queued 04:03Z, locked 05:33Z, done in under a minute. Its records are in `twin/run5/`:
- `SUMMARY.txt`, per case;
- each case's log, its UART bytes (`.uart`) and, where traced, its PC trace;
- the run's `INPUTS.sha256`, which matches the committed `rp2350.repl`, `twin/clocks.py` and `twin/run-boot.sh`, and `stubrom.py`'s output.

**Note:** `SUMMARY.txt` is incomplete. Its probe and dump lines are empty, because Renode's output lines don't match its grep, and its unmapped list stops at 40 lines (`head -40`), dropping the IO_BANK0, PADS and `UARTLCR_H` accesses. The values are in each `.log`, after `Machine paused`.

| Case | App | ROM | Entry | UART | How it ends |
|---|---|---|---|---|---|
| `probe` | — | — | — | — | every stub reads as expected: `1 4 2 8 1 0x1FFFFFFF 0x80000000 0x80000000 0x80000000 0x80 0` (`probe.log`) |
| `nodcp-e1` | no-DCP | stub | E1 | **`AB Hello, UART!\n`** | `main` returns at `0x1000018a`, then `exit` → `_exit`'s `bkpt` → `isr_hardfault`'s `bkpt` → lockup, which is what a core with no debugger does |
| `nodcp-e0` | no-DCP | stub | E0 | **`AB Hello, UART!\n`** | not traced; its final registers equal `nodcp-e1`'s |
| `hello-e1` | unmodified | stub | E1 | none | the last PC is `0x10000f2c`, `mrc p4` (the DCP; objdump prints it as `<UNDEFINED> 0xee100430`), then `isr_hardfault`; the log reads "Escalating IRQ UsageFault_S to HardFault"; ICSR `0x803` |
| `hello-e0` | unmodified | stub | E0 | none | as `hello-e1` |
| `hello-hook` | unmodified | stub | E1 + PC hook | none | **inconclusive**: the hook's `self.PC = 0x10000f30` raised "expected RegisterValue, got int", and Renode aborted (`run5.log`); the no-DCP build answers the same question |
| `a4-cpacr` | no-DCP | A4 | E1, CPACR `0xc000` written first | none | the lookup reaches the A4 bootrom's lookup at `0x8d` with r0 `0x5253`, r1 **4** (the Secure flag, so TrustZone is right), and faults on its first instruction, `mrc2 p7` at `0x8c` |

**What `a4-cpacr` does not settle.** Step 0's `rom` case could not tell "Renode has no CP7" apart from "CP7 was never enabled". Here the monitor wrote `0xc000` (full access for CP7) to CPACR (`0xE000ED88`) through the bus before entry, and the same instruction still faults. But step 0 found monitor bus reads of SCB registers come back 0 under TrustZone, so the bus write may never have reached the Secure CPACR. CFSR reads 0 too, so NOCP and UNDEFINSTR can't be told apart. **The confound stands.** F-2 rests on step 0 and the ~540 CP7 encodings, and any fix starts by checking Renode's source.

## The table: what is modelled, stubbed and assumed

The WO asks for "what is modelled, what is stubbed, and what is assumed, as a D/A/R table like `5104`'s". 5104's letters (data, adapter, rewrite) class changes to the engine, so this table uses the WO's three words as its classes:
- **M, modelled:** a Renode model, unmodified, does the job.
- **S, stubbed:** a fixed answer or a small script in place of the block. Each stub names its section of `rp2350-datasheet.pdf` (sha256 `b048edd5…c09c537`), by PDF page.
- **A, assumed:** something the twin takes as given without checking it.

| # | Item | Class | Where | Datasheet | What the twin does | What real hardware or ROM does that the twin skips |
|---|---|---|---|---|---|---|
| 1 | Cortex-M33 core 0, TrustZone on, Secure | M | `rp2350.repl` `cpu` | §3.7, p117 | Renode's `CortexM` `cortex-m33`, `enableTrustZone: true` | core 1 and the Hazard3 RISC-V cores are not present |
| 2 | NVIC, SysTick, SCB, SAU | M | `nvic` | §3.7.5, from p136 (SAU_RBAR p188) | Renode's models | SAU_RBAR bits [4:0] are not masked (F-1). ACTLR (`0xE000E008`) is not modelled. `spinlock_set_extexclall` (`0x10000360`) reads it and ORs in bit 29, EXTEXCLALL (`0x20000000`), and the nvic logs both accesses as unhandled at "offset 0x8 (RegionNumber)". So the twin skips EXTEXCLALL; this single-core app's spinlocks don't depend on it. The Non-secure SCB alias `0xE002ED00` is not mapped: only the bootrom writes it (`STEP0.md`), and the direct-entry run never touches it |
| 3 | ROM, flash, SRAM | M | `rom`, `flash`, `sram` | §2.2, p28 | plain memory: 32 KiB, 4 MiB, 520 KiB | flash is plain memory, not XIP through QMI; no cache, no OTP, no boot image search |
| 4 | UART0 | M | `uart0` | §12.1, p872 | Renode's `PL011` at `0x40070000` | `UARTDMACR`'s DMA enables (offset `0x48`, value `0x3`) are logged as unhandled and dropped. Its atomic aliases are unmapped, so `uart_init`'s two writes to `UARTLCR_H` through the XOR alias `0x4007102C` are dropped. The model stays at WLEN 0 (5 bits) and warns, but still sends whole bytes (A3). Baud rate and `clk_peri` are not checked |
| 5 | CLOCKS: `CLK_REF_CTRL` and `CLK_REF_SELECTED` | S | `twin/clocks.py` | §8.1.7, pp489–490 | SELECTED = `1 << (CTRL.SRC & 3)` | no glitchless mux, no divider, no frequency; the switch is instant (A2) |
| 6 | CLOCKS: `CLK_SYS_CTRL` and `CLK_SYS_SELECTED` | S | `twin/clocks.py` | §8.1.7, pp490–491 | SELECTED = `1 << (CTRL.SRC & 1)` | as row 5 |
| 7 | CLOCKS: every other register in the block | S | `twin/clocks.py` | §8.1.7; aliases §2.1.3, p24 | stores what is written, through the XOR, SET and CLR aliases | no clock runs; frequency counters read what was written |
| 8 | `RESETS.RESET_DONE` | S | `resets_done` | §7.5.3, p462 | reads `0x1fffffff`: every block out of reset | resets are not modelled: a block held in reset still answers |
| 9 | `XOSC.STATUS` | S | `xosc_status` | §8.2.8, p511 | reads STABLE (bit 31) | no oscillator, no startup delay |
| 10 | `PLL_SYS.CS` | S | `pll_sys_cs` | §8.6.5, p535 | reads LOCK (bit 31) | no PLL, no lock time; the VCO settings are not checked |
| 11 | `PLL_USB.CS` | S | `pll_usb_cs` | §8.6.5, p535 | as row 10 | as row 10 |
| 12 | `BOOTRAM.BOOTLOCK7` | S | `bootlock7` | §4.3.1, p314 (the repl's comment says p315, an error kept so the file matches the run's hash) | reads `0x80`: always claimed | no lock: a second claimant would also succeed |
| 13 | `SIO.CPUID` | S | `sio_cpuid` | §3.1.11, p50; the register, p58 | reads 0: core 0 | the rest of SIO is unmapped; this build's spinlocks are in RAM, so it never reads them |
| 14 | ROM table lookup, `rom_func_lookup`'s target | S | `twin/stubrom.py` | §5.4.1, p347 | the halfword at `0x16` points to a lookup that answers only `'SR'`, and returns 0 ("not found") for any other code. Only `'SR'` was looked up, so the not-found branch (`0x2c`) never ran | the real lookup checks the flags in r1 (Secure, Non-secure, RISC-V) and holds the full table |
| 15 | `bootrom_state_reset` (`'SR'`), the one answered function | S | `twin/stubrom.py` | §5.4.8.1, p353 | `bx lr`: a no-op; called twice (`runtime_init_bootrom_reset`, `runtime_init_per_core_bootrom_reset`) | the real function resets the bootrom's state per the flags in r0 (`0x1`, `0x2`, `0x4`) |
| 16 | The DCP (coprocessor 4) | not present | the app's build flag | §3.6.2, p100 | the app is built with `PICO_RUNTIME_SKIP_INIT_PER_CORE_ENABLE_COPROCESSORS=1`, so it enables no coprocessor and runs no DCP instruction | the skipped setup writes CPACR `0x300303`: CP0 (the GPIO coprocessor), CP4 (the DCP) and CP10 (the FPU). So the no-DCP build also runs with the FPU off (no "Enabling FPU" in its logs). `hello_uart` uses none of the three; an app with floating point would fault. The unmodified build stops at its `mrc p4` (F-3) |
| 17 | Entry | A | `twin/run-boot.sh` | §5.2, p337 | PC = crt0's `_enter_vtable_in_r0` with r0 = `0x10000000` (E1), or the monitor sets VTOR, SP and PC (E0) | the bootrom's boot path: OTP, boot image search, flash setup, partition table, the CP7 and SAU setup |
| A1 | Every unmapped access reads 0 and drops its writes | A | Renode | — | 36 registers, listed below | the real blocks: resets released, GPIO muxed to UART, pads set, the tick generators started |
| A2 | Clock switches are instant | A | `twin/clocks.py` | §8.1.7 | | hardware may read SELECTED as 0 for a few cycles |
| A3 | The UART's bytes are right even in 5-bit mode | A | Renode `PL011` | §12.1 | Renode sends DATA's whole byte whatever WLEN says | a real PL011 at WLEN 0 would send 5 bits |

## The count

The rule: distinct registers, with the atomic aliases folded into their base register; stubs that return a value are counted apart from registers that are only touched and left unmapped.

- **Stubbed registers that return a value: 10.** The six constants (rows 8–13), and the four CLOCKS registers of rows 5–6: the two SELECTED registers derived, and the two CTRL registers stored.
- **Stubbed storage:** the rest of the CLOCKS block (row 7), one stub row. It holds what is written, and nothing waits on it. How many of its registers the app touches is **uncounted**: `clocks.py` logs nothing.
- **Stubbed ROM functions: 2,** the lookup and `bootrom_state_reset` (rows 14–15).
- **Touched and unmapped: 36 registers,** 3 of them read (A1).

**12 counted stubs, plus the uncounted CLOCKS storage,** against the WO's stop at about 40. Prediction S1.2 said 12–30 stubbed registers: 12 stubs hits it, but the 10 registers alone fall just under it.

**The platform is 67 lines** (`rp2350.repl`), plus `twin/clocks.py` (37 lines) and `twin/stubrom.py`.

## Renode follow-ups a bootrom boot would need

None is made here (ruling 02:10Z). Each would change Renode's source.

- **F-1, SAU_RBAR RES0 masking** (§3.7.5, PDF p188). ARMv8-M defines SAU_RBAR bits [4:0] as RES0. Renode 1.17.0 reads back the written value unmasked: `0x4787`, not `0x4780`. The A4 bootrom checks the read-back at `0xd0`–`0xd4` and panics at `0xd6` (`STEP0.md`, `boot-tz`).
- **F-2, a coprocessor-7 (RCP) model** (§3.6.3, "Redundancy coprocessor (RCP)", PDF p108). The A4 image holds about 540 CP7 encodings, starting with the lookup function at `0x8c`, and Renode models no CP7. `a4-cpacr` faults there too, but does not show that CP7 was enabled (see the case table).
- **F-3, a coprocessor-4 (DCP) model** (§3.6.2, "Double-precision coprocessor (DCP)", PDF p100).
  - **Not needed for a bootrom boot,** but for any unmodified pico-sdk app: `runtime_init_per_core_enable_coprocessors` runs `mrc p4` at start-up, and the unmodified `hello_uart` stops there (`hello-e1`, `hello-e0`).
  - **The twin's way round it** is the app's build flag (row 16).

**A platform row the bootrom follow-up needs (D-1, ruled 06:10Z):**
- **The NS SCB alias** (`0xE002ED00`, the Non-secure view of the SCB; §3.7.5, from p136). It is left out of `rp2350.repl`: only the bootrom writes it (`0xE002ED88`, `STEP0.md`), and direct entry skips the bootrom. A bootrom boot needs it mapped, alongside F-1 and F-2.

**A platform follow-up, not a Renode change:**
- **P-1, the atomic aliases of the modelled UART** (§2.1.3, p24). `0x40071000`–`0x40073FFF` would need a script that applies XOR, SET and CLR to the PL011 (row 4, A3). It wasn't needed for the bytes.

## The unmapped accesses

From `nodcp-e1.log`, aliases folded, named from `RP2350.svd` (pico-sdk 2.3.1). Every one is a write unless marked **read**. The folded list is `twin/run5/unmapped-nodcp-e1.txt`; the alias each write used is in `nodcp-e1.log`.

| Block | Registers | What the app does there |
|---|---|---|
| RESETS | `RESET` (via SET and CLR) | takes blocks out of reset, then polls `RESET_DONE` (stubbed) |
| IO_BANK0 | `GPIO0_CTRL`, `GPIO1_CTRL` | muxes GPIO 0 and 1 to UART0 |
| PADS_BANK0 | `GPIO0`, `GPIO1` (**read**, then written) | pad setup |
| XOSC | `CTRL`, `STARTUP` | starts the crystal, then polls `STATUS` (stubbed) |
| PLL_SYS, PLL_USB | `PWR`, `FBDIV_INT`, `PRIM` each | sets up the PLL, then polls `CS` (stubbed) |
| UART0 | `UARTLCR_H` (via XOR) | the line format (row 4) |
| TIMER0 | `ARMED`, `INTE` | the default alarm pool |
| BOOTRAM | `BOOTLOCK0`–`BOOTLOCK6` | releases the boot locks |
| TICKS | `PROC0`, `PROC1`, `TIMER0`, `TIMER1`, `WATCHDOG`, `RISCV`: `_CTRL` and `_CYCLES` each | starts the tick generators |
| USB | `SIE_CTRL` (**read**) | `usb_power_down` reads it, sees 0, and does nothing |

That is 36 registers: 1 + 2 + 2 + 2 + 6 + 1 + 2 + 7 + 12 + 1.
