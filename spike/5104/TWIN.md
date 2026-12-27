# AET-WO-5104 item 4: the twin, measured not built

**Status: RUN, DID NOT BOOT.** The lock reached the run at 20:26Z (run 1, `twin/run1/`); pass 2 waited again and ran at 22:13Z (`twin/run2/`). Neither printed a UART byte. The not-run text this file held at `e740951b` is replaced.

## Measured

- **Survey:** Renode v1.17.0 (build `1.17.0+20260907gitf1dd1b4af.aet1605`) at `/opt/renode`. It accepts `cpuType: "cortex-m33"`, but with TrustZone off unless `enableTrustZone: true` is set. No RP2040 or RP2350 platform file; the only "RP2" hits are KiCad footprints.
- **`stub`:** Renode's `UART.PL011` refused the write: "DATA register cannot be written to; UARTEN is disabled!" The stub never set `UARTEN`. That is the stub's error, and the model behaves as a PL011 does.
- **Every case's first unmapped read is SIO `CPUID` at `0xD0000000`**, from `crt0` at `0x1000015e` and from the bootrom at `0xa4`.
  - Run 1 tagged it `0xFFFFFFFF`, which reads as "not core 0", so every case took the core-1 path.
  - Pass 2 tagged it `0x0`.
- **`hello-norom` with CPUID 0:** the only unmapped access is that read. Then the core faults, and its exception frame is pushed into unmapped space. It ends at PC `0xeffffffe`.
- **`boot` (the A4 bootrom from its own vector):** after CPUID, the bootrom writes the non-secure SCB alias `0xE002ED88` (unmapped in Renode's NVIC), and NVIC `NonsecureAccessControl`. It then programs the SAU, which is ignored ("CPU without TrustZone implemented"). Then it faults the same way.
- **`boot-tz`** (`enableTrustZone: true`): the SAU writes are accepted, and `0xE002ED88` is still unmapped. It faults the same way.
- **Pass 2's tagger had a bug.** After iteration 0 it re-tagged CPUID over the 0, so only each case's iteration 0 (CPUID 0, nothing else tagged) is a measurement. Those logs are the ones kept in `twin/run2/`.
- The fault itself was not diagnosed: no `CFSR` read, and no trace. That is the next step.

**What boot needs, as measured so far:**
1. SIO (`0xD0000000`): at least `CPUID`.
2. Arm v8-M TrustZone on, plus the non-secure SCB alias at `0xE002xxxx`.
3. Whatever the fault after `CPUID` is.

So the RP2350's twin is not a tag-and-go platform: the blocker is the CPU model's Arm v8-M security state, not a status poll.

## What was run

The first driver is `twin/run-twin.sh`; the copy it runs is at `/scratch/forge/aet-5104-work/twin/`.
- It has passed `bash -n`, and every `/work` input is present: `rp2350-min.repl`, `stub.bin`, `hello_uart.bin`, `bootrom-combined.bin`.
- It runs four cases, each for 0.5 s of virtual time, in the pinned image under `capped-run --mem 6G`:

| Case | Loads | Start |
|---|---|---|
| `stub` | a 276-byte hand-assembled Thumb stub that writes `OK\n` to the UART0 DR (`twin/stub.py`) | VTOR `0x10000000`, SP, PC |
| `hello-norom` | `hello_uart` at `0x10000000`, XIP as plain memory | from its vector table: SP `0x20082000`, PC `0x1000015b` |
| `hello-rom` | the same, plus the A4 bootrom image at `0x0` | the same as `hello-norom` |
| `boot` | the bootrom and `hello_uart` | from the bootrom's vector table: SP `0xf0000000`, PC `0xa1` |

When a case prints nothing, the driver tags the last unmapped read as `0xFFFFFFFF` and runs again, up to 14 times. Each tag it adds is one block that stood in the way of boot. Its output is `out/<case>.tags` and the logs.

**The platform is `twin/rp2350-min.repl`, 22 lines.** It holds a `cortex-m33` CPU and an NVIC at `0xE000E000`, ROM 32 KiB at `0x0`, flash 4 MiB at `0x10000000`, SRAM 520 KiB at `0x20000000`, and `UART.PL011` at UART0 `0x40070000`. The bases are from `RP2350.svd`.

## Held statically

**What `hello_uart` touches before `main`.** `twin/static.out` was made by `twin/static.py` from the ELF's disassembly: the literal-pool words each function loads, mapped onto the SVD's peripheral bases. Constants that are not addresses (in `runtime_init_clocks`: `0x431bde83`, `0x47868c00`, `0x59682f00`) are left unmapped.

| Block | Functions | Likely stall |
|---|---|---|
| RESETS (+`0x2000` SET, +`0x3000` CLR aliases) | `runtime_init_early_resets`, `_post_clock_resets`, `uart_init`, `pll_init` | `RESET_DONE` poll |
| XOSC (+SET) | `xosc_init` | `STATUS.STABLE` poll |
| PLL_SYS, PLL_USB | `pll_init`, `runtime_init_clocks` | `CS.LOCK` poll |
| CLOCKS (+CLR) | `runtime_init_clocks` | `CLK_*_SELECTED` poll |
| BOOTRAM | `runtime_init_bootrom_locking_enable`, `_boot_locks_reset` | none: plain memory |
| USB (+SET) | `runtime_init_usb_power_down` | none known |
| TIMER0/1 | the alarm pool, `busy_wait_us`, `time_us_64` | a counter that must advance |
| PADS_BANK0, PPB (NVIC, VTOR) | `gpio_set_function`, the IRQ setup | NVIC is modelled |

The "likely stall" column is a reading of the SDK's init order. The runs never reached any of these blocks.

**What the bootrom is needed for on this path.**
- `hello_uart` links `rom_func_lookup` (`0x10000e24`). It calls it from three `__preinit_array` entries: `runtime_init_bootrom_reset`, `_bootrom_locking_enable` and `_per_core_bootrom_reset` (INPUTS.md).
- So a bootless load reaches the ROM table before `main`. The ROM's lookup table must be there, which is case `hello-rom`, or the calls must be answered.
- Real boot (case `boot`) also needs the bootrom's own work: the `IMAGE_DEF` scan, flash QMI setup and the choice of Arm or RISC-V core. Renode's view of those blocks is unmodelled.

**What the image holds:** measured, in the survey above.

## Predictions

Scored in FEEDBACK from the runs above.
