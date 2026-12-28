# AET-WO-5108 Amendment 1, step 0: ST's STM32F405.svd v1.7 against the v1.5 mirror

**The answer: no difference the hello's run can see, and no stop.**
- v1.7 loads under the stock `stm32f4.repl` (through `stm32f4-st-v17.repl`) with no `[ERROR]` and no warning.
- The hello prints the same bytes on both files.
- The three registers the run touches are the same in both files.
- The run reads no value from either SVD: every access it makes goes to a modelled peripheral.

## Inputs, fetched and checked on the host (2026-12-28)

- **The pack:** `Keil.STM32F4xx_DFP.3.1.1.pack`, sha256 `345231106fe697df24bbe9133aeeec1b0383d7891c4adf4f47bbb8b478e9f2f0`, 2,085,496 bytes (as the amendment pins), from `https://keilpack.azureedge.net/pack/Keil.STM32F4xx_DFP.3.1.1.pack`.
- **Extracted from it, and nothing else** (`python3 -I`, `zipfile.ZipFile.extract`, into its own directory):
  - `CMSIS/SVD/STM32F405.svd`: sha256 `6e23cd354ca99a617a4e743566c93b130b42326474dc520aec939decf0a97716`, 2,017,033 bytes. `<name>STM32F405</name>`, `<version>1.7</version>`, header "Copyright (c) 2024 STMicroelectronics." / "SPDX-License-Identifier: Apache-2.0";
  - `LICENSE-Apache-2.0`: sha256 `c71d239df91726fc519c6eb72d318ec65820627232b2f796219e87dcf35d0ab4`.
- **The v1.5 mirror:** `STM32F40x.svd.gz`, sha256 `d71b3e11c870ec83346eb994e98a57c5eacdf0082d2949ed495d7a3828bf41ec` (`spike/5106/INPUTS.md`).
- **Where they sit:** the pack and the extracted files are kept in `/scratch/forge/aet-5108-runs/{pack,x}`, not committed.

## The register diff (`svddiff.py`)

`python3 -I spike/5108/svddiff.py <v1.5 .gz> <v1.7 .svd> 0x40011000 0x40011004 0x4001100C`:
- Registers are compared by absolute address, with `derivedFrom`, `dim` and clusters expanded.
- Size and reset value inherit register → cluster → peripheral → device, as CMSIS-SVD says.
- Numbers are parsed as Renode's `SmartParser` parses them: `0x` hex, `0b` binary, anything else decimal. v1.5 writes one reset value as `00000010`, which is 10.
- The full output (219 lines) holds ST's register data, so it isn't committed. It is `/scratch/forge/aet-5108-runs/step0/svd-diff.txt`, sha256 `53a82f2d5dc953a928b5868706b9741fa93b935743e2abc38889e01cbc500d08`.

**The registers the hello touches:**

| Address | Register | v1.5 | v1.7 |
|---|---|---|---|
| `0x40011000` | USART1.SR | size 32, reset `0x00C00000` | the same |
| `0x40011004` | USART1.DR | size 32, read-write, reset `0x00000000` | the same |
| `0x4001100C` | USART1.CR1 | size 32, read-write, reset `0x00000000` | the same |

**The whole files:**
- v1.5 has 1,269 register addresses and v1.7 has 1,389. They share 1,228.
- At the shared addresses, **0 reset values and 0 sizes differ**.
- 41 addresses are only in v1.5: 37 NVIC (Renode models the NVIC, so the SVD never answers there), 2 FSMC and 2 OTG_HS_DEVICE.
- 161 addresses are only in v1.7: CRYP 36, HASH 72, OTG_HS_HOST 24, GPIOJ 10, GPIOK 10, FSMC 7 and OTG_HS_DEVICE 2.

## The hello, with Renode run directly (`step0.sh`)

**The run:**
- Pinned image `8fa6db49…`, under the suite lock and `capped-run` (16 GiB, swap 0, pids 8192, read back), with `--network none` (no name resolution, logged).
- Both SVDs were mounted read-only inside Renode's tree: `/opt/renode/platforms/cpus/STM32F40x.svd.gz` and `/opt/renode/platforms/cpus/STM32F405.svd`.
- The hello is `hello.elf` `9d7863eb…` (5106's).
- Each wrapper ran twice: once with 5106's command, and once with `sysbus LogAllPeripheralsAccess true`.

The command, from the worktree's root:
```
flock -o ~/.cache/aet-architect/full-suite.lock \
  nice -n 10 ~/bin/capped-run --mem 16G --tasks 8192 -- --rm --network none \
    -v <worktree>:/repo:ro -v /scratch/forge/aet-5108-runs/step0/w:/w \
    -v /scratch/forge/aet-5106-runs/inputs/STM32F40x.svd.gz:/opt/renode/platforms/cpus/STM32F40x.svd.gz:ro \
    -v /scratch/forge/aet-5108-runs/x/CMSIS/SVD/STM32F405.svd:/opt/renode/platforms/cpus/STM32F405.svd:ro \
    "$(tr -d '[:space:]' < container/IMAGE)" bash /repo/spike/5108/step0.sh
```

**The results:**

| Wrapper | SVD loaded | Mode | rc | UART bytes (sha256) |
|---|---|---|---|---|
| `spike/5106/stm32f4-offline-tree.repl` (`5fb7bd09…`) | `STM32F40x` (ungzipped) | plain | 0 | `AET-5103 F405 HELLO` (`edfc7d18…`) |
| the same | the same | traced | 0 | the same |
| `spike/5108/stm32f4-st-v17.repl` (`6533b0c7…`) | `STM32F405` | plain | 0 | the same |
| the same | the same | traced | 0 | the same |

`edfc7d18edb975393d037fbff4dba8f330013745de039445f52a1eaa887fe2df` is 5106's witness.

- **The logs.** With timestamps and Renode's temporary file name taken out, each v1.5 log equals its v1.7 log line for line, except the SVD lines: v1.5 logs "Detected gzipped file" and "Successfully ungzipped", and each logs its own "Loaded SVD … Name:".
- **No SVD-served access.** No log has a `[WARNING]`, an `[ERROR]`, "returning a value from SVD" or "generated from SVD". That is how `SVDParser.cs` logs a read or write it answers, at Warning (`LogReadSuccess`).
- **The traced accesses,** identical on both files:
  - `flash` 0x0 and 0x4: the vector table (SP `0x20020000`, PC `0x8000009`);
  - `usart1` Control1 (0xC): 1 write;
  - `usart1` Status (0x0): 21 reads, each returning `0xC0` from the model (TXE, TC);
  - `usart1` Data (0x4): 21 writes.

**What this doesn't show.** An SVD answers only the reads that no model or tag handles, and this hello makes none. The whole-file diff is the evidence for other firmware: at every address both files hold, the reset value is the same. At the 161 addresses only v1.7 holds, an unhandled read would now return v1.7's reset value, where with v1.5 nothing in the SVD answered it.

## Files

- `stm32f4-st-v17.repl`, `step0.sh`, `svddiff.py`: as run.
- `step0/`: the run's log, each Renode log, each UART file, and `SHA256SUMS`.
