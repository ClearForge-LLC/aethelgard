# AET-WO-5104: inputs fetched (ruling (c), architect 17:55Z)

Everything is fetched on 2026-12-26, about 17:51Z, into `/scratch/forge/aet-5104-work/inputs/` (user space, not vendored). Only hashes and logs are committed.

| Input | URL | Tag | Identity | Check |
|---|---|---|---|---|
| pico-sdk | https://github.com/raspberrypi/pico-sdk.git | `2.3.1` | commit `079c6f39023649b154152db30f1d781e884879bc` | shallow clone at the tag; no submodules (tinyusb is unused by `hello_uart`) |
| pico-examples | https://github.com/raspberrypi/pico-examples.git | `sdk-2.3.1` | commit `0d62f75bafc2c8120d3276c3343d1a9195e909e9` | shallow clone at the tag |
| pico-bootrom-rp2350 (source) | https://github.com/raspberrypi/pico-bootrom-rp2350.git | `A4` | commit `c6cdb1711f32c3e34faaebd58618a6d096dbd52e` | shallow clone at the tag. Its README: building needs GCC 12.2 exactly, and recommends the release's ELFs |
| bootrom, built (release `A4` assets) | https://github.com/raspberrypi/pico-bootrom-rp2350/releases/download/A4/ | `A4` | `bootrom-combined.bin` `c5f9c48c6539f043c423344a53ceaea3774dd1e4c337af49da741a5d259c84bc`; `arm-bootrom.elf` `ec455583afc8d3a90b1ee1598578a265ade0efb24000a0d0a40a875a73b9d2d4`; `arm-bootrom.dis` `2eb5e852a3d30c5312dab44dc7dbeee00833c8a7925e65f75f6f2138a606620c` | each equals the digest GitHub publishes for the asset |
| Arm GNU toolchain | https://developer.arm.com/-/media/Files/downloads/gnu/14.2.rel1/binrel/arm-gnu-toolchain-14.2.rel1-x86_64-arm-none-eabi.tar.xz | `14.2.rel1` | `62a63b981fe391a9cbad7ef51b17e49aeaa3e7b0d029b36ca1e9c3b2a9b78823` | equals Arm's `.sha256asc` beside it; `arm-none-eabi-gcc` 14.2.1 20241119 |
| `RP2350.svd` (inside the pico-sdk) | `pico-sdk/src/rp2350/hardware_regs/RP2350.svd` | `2.3.1` | `e75578fbc6aee06ddf875fd2fe71d7ab59fc19fb406c7eed58849a6c8cf491fd` | the SVD the WO names ("from the pico-sdk"); 55 peripherals, `<cpu>` CM33 |

## The built `hello_uart`

```
cmake -S pico-examples -B build-hello -DPICO_BOARD=pico2 -DPICO_PLATFORM=rp2350-arm-s -DPICO_NO_PICOTOOL=1 -DCMAKE_BUILD_TYPE=Release
  (PICO_SDK_PATH=pico-sdk, PICO_TOOLCHAIN_PATH=arm-gnu-toolchain-14.2.rel1-x86_64-arm-none-eabi)
make -j6 hello_uart     (host, systemd-run MemoryMax=8G, swap 0, nice 10)
```

- `hello_uart.elf`: sha256 `98f9171dd0a865b6e9f8a39147c23da286112aae5a84b9259c9d748e8176cfbc`; entry `0x1000014d`; text at `0x10000000` (XIP flash), data copied to `0x20000110`.
- The build log is `twin/build-hello.log` (the cmake and make output).
- **Pre-`main` calls into the bootrom are linked:** `rom_func_lookup` at `0x10000e24`, from `runtime_init_bootrom_reset`, `runtime_init_bootrom_locking_enable` and `runtime_init_per_core_bootrom_reset` (in `__preinit_array`). So a bootless load must answer the ROM table (P3.5).

## The owner's documents (relayed by the architect, 19:55Z bus note)

Read-only, at `~/.cache/aet-bus/relay/rp2350/`. Their `SOURCES.txt` gives each one's vendor URL. All five match its `SHA256SUMS` (`sha256sum -c`, 19:48Z). None of them, and none of their text, is committed. `pdftext.py` (no PDF tools are installed on Furnace) extracts text to `/scratch/forge/aet-5104-work/`, so pages can be found and cited by number.

| Document | sha256 | Used for |
|---|---|---|
| `hardware-design-with-rp2350.pdf` | `cef88bc7d87e67b4262ee15f2b94b03566667143f4e8daf6931828bef6408059` | not read |
| `pico-2-datasheet.pdf` | `cbcfaf881018c686495a2e53c7bd281e7e0a8217d79447d73eda7c8f74b7f675` | not read |
| `pico-2-w-datasheet.pdf` | `f6e2108dff57547bc62664f164eaeb317878dc6164aa1e05f8081e6429b233aa` | the radio paragraph in TABLE.md (PDF pages 5, 8, 18) |
| `pico-2-w-schematic.pdf` | `f6791f8a818bc73b6963bd4cdb66afaa3e2479db9edd9ef76bb4aaaacc9bf7d1` | not read |
| `rp2350-datasheet.pdf` | `b048edd5bed92643912697e04c70f3e482c9b7db88375863d21faf1cae09c537` | `pins.tsv` (Tables 677, 1674–1679); the FT definition (PDF page 1332). RP-008373-DS-4, build f6dffdf503a8, 19/11/2026 |

**Not held:** the Pico 2 (non-W) schematic. Its URL returned no PDF.
