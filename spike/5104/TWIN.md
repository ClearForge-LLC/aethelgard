# AET-WO-5104 item 4: the twin, measured not built

**Status: NOT RUN, lock held.** The Renode run was queued on the full-suite lock at 17:54Z. It had not reached the head of the queue by the 21:15Z cut-off.
- The architect ruled at 20:12Z: "don't run it outside the lock … If it doesn't [reach you], TWIN.md records 'not run: lock held', with the static facts, and FEEDBACK carries it as the open item. The boot then runs in the new week."
- So there is no Renode boot log. Everything below is held statically, from the built ELF, the SVD and the bootrom release, and nothing in it is a boot result.
- The 90-minute platform clock never started.

## What is staged (unloaded, untested)

Renode has never loaded the platform or run the driver. The driver is `twin/run-twin.sh`; the copy it runs is at `/scratch/forge/aet-5104-work/twin/`.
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

The "likely stall" column is a reading of the SDK's init order, not a measurement. It is P3.3's prediction, and the run will score it.

**What the bootrom is needed for on this path.**
- `hello_uart` links `rom_func_lookup` (`0x10000e24`). It calls it from three `__preinit_array` entries: `runtime_init_bootrom_reset`, `_bootrom_locking_enable` and `_per_core_bootrom_reset` (INPUTS.md).
- So a bootless load reaches the ROM table before `main`. The ROM's lookup table must be there, which is case `hello-rom`, or the calls must be answered.
- Real boot (case `boot`) also needs the bootrom's own work: the `IMAGE_DEF` scan, flash QMI setup and the choice of Arm or RISC-V core. Renode's view of those blocks is unmodelled.

**What the image holds.** The pinned image (`container/IMAGE`, `8fa6db49…`) carries Renode 1.17.0, per the repo's records. Whether it has a `cortex-m33` model and any RP2 file is the run's survey step, and is **not measured**. So P3.1 is open.

## Predictions this leaves open

P3.1, P3.2, P3.3 and P3.5 are scored "not run" in FEEDBACK. P3.4 (size) and P3.6 (the bootrom) are scored from the held facts above.
