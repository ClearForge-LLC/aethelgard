# AET-WO-5107 step 0: the fault after `CPUID`, named before any change

**Run:** `twin/run-diag.sh` (a copy of the driver that ran) on 5104's platform `spike/5104/twin/rp2350-min.repl` (sha256 `92b0989c…26de8`), unchanged, with `SIO.CPUID` tagged 0. It was one container through `capped-run` (6 GiB, swap 0, 4096 tasks), under the full-suite lock. It was queued at 00:43Z, took the lock at 01:51Z and finished in under a minute. Logs and traces are in `twin/step0/` (`run3.log` is the driver's own output).

**Inputs:** `hello_uart.elf` `98f9171d…76cfbc`, `hello_uart.bin` `417cff64…f1cc39`, and `bootrom-combined.bin` `c5f9c48c…9c84bc` (A4). They are the 5104 builds, listed in `spike/5104/INPUTS.md`. The disassembly below comes from the Arm GNU toolchain's 14.2.rel1 `objdump`, run over those files.

## The cause, per case

### `norom` (direct entry, no bootrom)

**This is the WO's case.** The fault is in `rom_func_lookup`: it jumps through an empty ROM table.

| Read | Value | Meaning |
|---|---|---|
| ICSR | `0x00000803` | VECTACTIVE 3: in HardFault |
| CFSR | `0x00020000` | UFSR.INVSTATE |
| HFSR | `0x40000000` | FORCED: the UsageFault escalated |
| VTOR | `0x10000000` | as set |
| stacked frame at SP `0x20081fb8` | r2 `0x18000000`, r3 `0x0`, r12 `0x0`, LR `0x10000f63`, **PC `0x10000e34`**, xPSR `0x01000000` | |
| final PC | `0xeffffffe` | the ARMv8-M lockup address |

The trace (`norom-trace.trace`) runs as follows:
1. `_reset_handler` → the `data_cpy`/BSS loops (`0x1000017c`–`0x10000180`).
2. `platform_entry` `0x10000182` → `runtime_init` `0x1000110c` → `runtime_run_initializers` `0x10000eac`.
3. The first `__preinit_array` entry, `runtime_init_bootrom_reset` `0x10000f58`, with `r0 = 0x5253`.
4. `rom_func_lookup` `0x10000e24`.
5. The last instruction is `0x10000e34`, then `isr_hardfault` `0x1000011c`.

`rom_func_lookup` disassembles as:

```
10000e24: movs r3,#0 ; ldrh r3,[r3,#22]      ; ROM table lookup pointer, halfword at 0x16
10000e2a: tt r2,r2 ; lsls r2,#9 ; bmi …      ; Secure caller? r1 = 4, else r1 = 16
10000e34: bx r3                               ; r3 = 0: Thumb bit clear
```

**The chain:**
1. With no ROM, the halfword at `0x16` reads 0.
2. `bx 0` clears EPSR.T, so the next instruction raises a UsageFault (INVSTATE).
3. UsageFault is not enabled, so it is FORCED to HardFault.
4. `isr_hardfault` is a `bkpt`. With no debugger attached, a `bkpt` in HardFault locks the core up at `0xeffffffe`. `norom-fn.log` records it: "Escalating IRQ UsageFault to HardFault", then "Synchronous fault DebugMonitor cannot escalate to HardFault, entering Lockup".

That is the 5104 "undiagnosed `0xeffffffe`". crt0 is innocent.

**A side note: Secure state matters to the lookup.** The `tt`/`bmi` pair picks the lookup flag from the caller's security state. Without TrustZone the twin took the Non-secure flag (`r1 = 0x10`), whereas a Secure-booted RP2350 takes `r1 = 4`. So the platform enables TrustZone, which the WO requires anyway.

### `rom` (direct entry, A4 bootrom loaded at 0)

**The fault is NOCP in the bootrom's lookup function. The cause is confounded, so it is not used as a finding.**

| Read | Value | Meaning |
|---|---|---|
| CFSR | `0x00080000` | UFSR.NOCP |
| HFSR | `0x40000000` | FORCED |
| stacked PC | `0x0000008c` | the first instruction of the bootrom's lookup function |
| r3 | `0x8d` | the halfword at `0x16`: the lookup function, with the Thumb bit set |

`0x8c` is `mrc2 p7, …`, a Redundancy Coprocessor (RCP, coprocessor 7) instruction. The datasheet defines it in §3.6.3, "Redundancy coprocessor (RCP)", PDF p108 of `rp2350-datasheet.pdf` (sha256 `b048edd5…c09c537`).

**Why it is confounded:** direct entry skips the bootrom's own reset path, and that path is what enables coprocessor 7 (it writes CPACR = `0xc000` at `0xae`). So this run cannot tell "Renode has no CP7" apart from "CP7 was never enabled".

### `boot-tz` (bootrom entry `0xa1`, TrustZone on)

**The first divergence is the SAU_RBAR read-back.**

The trace (`boot-tz-trace.trace`, 22 PCs) and the nvic log show this sequence:
1. `0xa4` reads CPUID (0, core 0).
2. `0xae` writes CPACR = `0xc000` (CP7 full access) and NSACR = `0x80`.
3. `0xb8` writes the Non-secure CPACR alias `0xE002ED88`. That address is unmapped in Renode, which logs a warning.
4. `0xc8` makes one `stmia` to `0xE000EDD0`: SAU_CTRL = 1, SAU_TYPE = 0 (read-only, which Renode warns about), SAU_RNR = 7, SAU_RBAR = `0x4787`, SAU_RLAR = `0x7fe1`.
5. `0xd0` reads SAU_RBAR back into r4, and `0xd2`/`0xd4` compare it with `0x4780`.
6. **r4 is `0x4787`.** The final register dump shows r4 `0x4787`, and the stacked xPSR is `0x21000000` with Z clear. So the `beq` falls through.
7. `0xd6` is `cdp p7, …`: the bootrom's RCP panic.
8. The nvic logs "Escalating IRQ UsageFault_S to HardFault".
9. The frame is stacked at `0xefffffe0`, unmapped, because the bootrom's vector SP is `0xf0000000`.
10. The handler at `0x3ec` runs, then "DebugMonitor_S cannot escalate to HardFault, entering Lockup".

**The reading:** ARMv8-M defines SAU_RBAR bits [4:0] as RES0, so hardware reads back `0x4780`. Renode 1.17.0 returns the written `0x4787` unmasked. The bootrom checks that read-back on purpose and panics on the difference.

Getting past `0xd6` therefore needs a change to Renode's SAU behaviour. After that, the bootrom path needs a CP7 (RCP) model: the A4 image holds about 540 coprocessor-7 encodings (an `objdump` count, which includes some data misread as code). Both are Renode source changes, so the bootrom path meets the WO's flag condition. **5107 takes the WO's other branch: direct entry, with this as the reason.**

**The fault registers read 0 here.** In this case CFSR and HFSR read 0 through `sysbus ReadDoubleWord` after lockup, while the nvic log records the escalation. With TrustZone on, the monitor read cannot be trusted for the fault registers, so this record uses the log and the trace instead.

## The predictions (written before the run, `PREDICTIONS.md`)

| # | Prediction | Result |
|---|---|---|
| S0.1 | `hello-norom` with CPUID 0 does not fault in crt0. It stops inside `runtime_init`, at the first `rom_func_lookup` or the first peripheral | **hit**: the first `rom_func_lookup`, from `runtime_init_bootrom_reset` |
| S0.2 | `0xeffffffe` is an exception-return or lockup value, CFSR is non-zero, and HFSR FORCED is set | **hit**: it is the lockup address; CFSR is INVSTATE; HFSR is FORCED |
| S0.3 | The cause is the ROM table: the pointer read from the bootrom header at 0x14–0x18 is 0 or garbage | **hit**: the halfword at `0x16` is 0 |

## The driver's own defect

`cpu GetRegister 16` is not a valid index in 1.17.0 ("Wrong register index: 16"). The dump stops there, so register 25 was never read either. Nothing above depends on either register.
