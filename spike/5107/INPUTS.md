# AET-WO-5107: inputs, by sha256

No input is committed. Only these hashes, the scripts that make or read the inputs, and the run logs are committed. The work dir is `/scratch/forge/aet-5104-work` (user space, kept from 5104). The run dir is `run5107/`, mounted as `/work`, and its `INPUTS.sha256` is checked into each run's record.

## From 5104 (fetched 2026-12-26, `spike/5104/INPUTS.md` gives the URLs and checks)

| Input | sha256 |
|---|---|
| pico-sdk `2.3.1` | commit `079c6f39023649b154152db30f1d781e884879bc` |
| pico-examples `sdk-2.3.1` | commit `0d62f75bafc2c8120d3276c3343d1a9195e909e9` |
| Arm GNU toolchain `14.2.rel1` tarball | `62a63b981fe391a9cbad7ef51b17e49aeaa3e7b0d029b36ca1e9c3b2a9b78823` |
| `hello_uart.elf` (5104's build) | `98f9171dd0a865b6e9f8a39147c23da286112aae5a84b9259c9d748e8176cfbc` |
| `hello_uart.bin` (`objcopy -O binary` of it) | `417cff643923d9932ffa88008c41e715bd8c8c318af529d7bd54bb22dcf1cc39` |
| `bootrom-combined.bin` (release `A4`) | `c5f9c48c6539f043c423344a53ceaea3774dd1e4c337af49da741a5d259c84bc` |
| `rp2350-datasheet.pdf` (relayed, not committed) | `b048edd5bed92643912697e04c70f3e482c9b7db88375863d21faf1cae09c537` |

Every datasheet citation in `spike/5107/` is to that PDF, by section and PDF page number.

## Made for 5107

**`hello_uart_nodcp`**: the same example, built without the per-core coprocessor setup, the one place `hello_uart` executes a DCP (CP4) instruction (`mrc p4` at `0x10000f2c` in `runtime_init_per_core_enable_coprocessors`). Built on the host under `systemd-run --user --scope -p MemoryMax=8G -p MemorySwapMax=0`, at `nice 10`:

```
CFLAGS=-DPICO_RUNTIME_SKIP_INIT_PER_CORE_ENABLE_COPROCESSORS=1 \
cmake -S pico-examples -B build-hello-nodcp -DPICO_BOARD=pico2 -DPICO_PLATFORM=rp2350-arm-s -DPICO_NO_PICOTOOL=1 -DCMAKE_BUILD_TYPE=Release
  (PICO_SDK_PATH and PICO_TOOLCHAIN_PATH as 5104)
make -j6 hello_uart
```

| Output | sha256 |
|---|---|
| `hello_uart_nodcp.elf` | `05c7b63bf2dc457bd6455cc3b0155c9130c358bdc2bb08651454211b1ac10206` |
| `hello_uart_nodcp.bin` | `f30cd1730c6d4919f0c4e5c54f34a181104e8c446c51aeb8c0d53420e001c014` |

The ELF holds no `runtime_init_per_core_enable_coprocessors`. objdump prints the DCP instruction as `<UNDEFINED> instruction: 0xee100430`, not as `mrc`: there is 1 such line in `hello_uart.elf` and 0 in `hello_uart_nodcp.elf`. The skipped setup also enables CP0 (GPIO) and CP10 (the FPU), which this build leaves off (TWIN.md row 16).

**The stub ROM, `stubrom.bin`** (60 bytes, written by `twin/stubrom.py`): `9fff14b9a479cf84d2c3bda16f867309ac89d78d37f008f0926dc2dd3616f37c`. What it answers is in `TWIN.md`.

## The platform files, as run

The run's `INPUTS.sha256` holds the hashes of `rp2350.repl`, `twin/clocks.py` and `twin/run-boot.sh` as mounted; each equals the committed file (`run5/INPUTS.sha256`).
