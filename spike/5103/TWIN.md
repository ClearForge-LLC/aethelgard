# AET-WO-5103 step 4: the twin

## Status: run 1 at 22:07Z, after #553's last push; run 2 queued. Both are local: #553 merges on green, and the twin carries into the new week (22:05Z)

At the push (21:35Z) the twin had not run: the lock was held. The sections below the run record are the static reading from then, still true.

**The job.** `twin.sh` was queued at 17:33Z on `~/.cache/aet-architect/full-suite.lock`, through `~/bin/capped-run` (16 GiB, swap 0), and kept in the queue. aethelgard-4420's `ci/prepush.sh` held the lock from before 17:33Z. By the architect's 20:12Z ruling the job runs only under the lock: not beside a live prepush, and with no other builder's queued job cleared.

**One attempt.** At 20:26Z the job got the lock, with 49 GiB available, and failed at once: `--network slirp4netns`, which is not installed on Furnace. It ran nothing and released the lock the same minute. It was re-queued at 20:26Z with `--network pasta`, prepush's network. At 21:35Z, when the records were pushed, it was still queued.


## Run 1, 22:07–22:08Z

The lock came at 22:07Z, with 47 GiB available and load 17.0. The log and every verdict are in `twin/run1/`, and the ELF and UART file hashes in `twin/run1/SHA256SUMS`. Each step's result:

| Step | Command | Answer |
|---|---|---|
| 2 | `aethelgard build --crate f405.gen/board` | **pass.** The "F405" board crate, which is the H7's firmware (`RESULTS.md`), builds. ELF sha256 `ca265252…` |
| 3 | `simulate --platform <emitted repl> --firmware … --spec f405.json --for 20ms` | **not reached:** `BridgeUnavailable`. `twin.sh` built the CLI but not `aethelgard-bridge`, a harness error of mine. Run 2 builds it |
| 4 | `simulate --platform @platforms/cpus/stm32f4.repl` | **refused, `platform_load_error`:** "Failed to download from https://dl.antmicro.com/projects/renode/svd/STM32F40x.svd.gz". Renode's stock F4 platform fetches its SVD over the network at load, and the twin's sandbox denies sockets (`sockets_denied: true`) |
| 6 | `simulate --platform @…stm32f4.repl --firmware hello.elf --foreign 10ms` | **refused by name, `ForeignClockUndeclared`:** `--foreign` needs `mcu.foreign_clock` in the specification (AET-WO-4400g, INV-06). The same answer on the emitted platform |
| 7 | Renode 1.17.0 directly: `stm32f4.repl`, `hello.elf`, USART1 to a file | **booted, and printed nothing.** "usart1: Trying to transmit a character, but the transmitter is not enabled. dropping." `uart.txt` is empty (sha256 `e3b0c442…`). My hello never set `USART_CR1.UE` or `TE` (RM0090 §30.6.4); run 2 sets both. Outside the sandbox, this run downloaded the SVD (`renode-direct.log`) |

**What run 1 settles:**
- **The image holds the stock F4 platforms:** `platforms/cpus/stm32f4.repl`, sha256 `a78bb20f…`, and `stm32f412`, `stm32f429` and four `stm32f4_discovery` boards. This scores P10's first half.
- **New finding T1: the stock F4 platform does not load offline.** It names an SVD by URL, and the engine's sandbox refuses the download. So an F4 arm needs a vendored or pinned SVD, or a platform without one, before `simulate` can load any F4. That is a row for `TABLE.md`'s M4, not yet counted there.
- **The engine refuses a foreign F405 ELF by name** until the specification declares its clock. That is correct behaviour, not an H7 lie.
- **Renode's F4 UART model enforces `UE`/`TE`.** The hello must enable the transmitter, as on hardware.

## The job's steps (`twin.sh`)

**What it does.** The job stays queued. If it runs before this branch merges, its log goes beside this file. `twin.sh` holds the steps:
1. build the probe CLI in the image;
2. `aethelgard build` the generated "F405" board crate, which is the H7's firmware;
3. `simulate --firmware` it on the platform `generate` emitted, which is `stm32h753.repl`;
4. `simulate --platform @platforms/cpus/stm32f4.repl`;
5. build `hello/`, a bare UART hello for the F405: USART1 at 0x4001 1000, the vector table at 0x0800 0000 (`CITATIONS.md`);
6. ask `simulate` to boot it on the stock F4 platform, and on the emitted one;
7. boot it on Renode's stock F4 platform directly, with USART1 to a file. That file is the witness.

## What is known without the run

These are read from the code at `10f9e72e` and from the probe's generated files (`runs/`).

- **The engine's run path cannot select an F4 platform.** `simulate --firmware` requires the platform to be "exactly the platform emitted for --spec" (`cli/main.rs:188`, `:2108`), and `generate` emits `using "platforms/cpus/stm32h753.repl"` for any part (`twin/platform.rs:838`; `runs/f405.gen.repl`).
  - So an F405 specification boots, if at all, on the H7's platform: a Cortex-M7, H7 peripheral models such as `SPI.STM32H7_SPI`, and `dmamux1`, which the F405 does not have.
  - Booting on Renode's stock F4 platform needs a probe arm in the platform emitter, or a direct Renode run outside the engine. This confirms P9's first half and P10's second half.
- **The twin's GPIO guard refuses an F405 by name:** "no package the GPIO guard holds for `STM32F405RGTx` (C5)" (`twin/guard.rs:239-245`). The F405 does not reach it, because the platform check above comes first for any F405 ELF. This confirms P9's second half, which predicted "by name".
- **Tviburi's guards are H7-only, and absent for F4.** Every restate file the twin reads is `stm32h7-<name>-restate.repl` (`twin/tviburi.rs:100`, `:238`), from the Tviburi release pinned in `container/TVIBURI`. There is no F4 restate file, and none was built.
- **The H7 platform would accept the F405 hello's UART writes.** USART1 is at 0x4001 1000 on the H7 too. So a UART witness on the emitted platform would not tell the two chips apart. The direct stock-F4 run (step 7) is the one that shows the F405's own map.
- **Not verified without the image:** that Renode 1.17.0 in the pinned image holds `platforms/cpus/stm32f4.repl`. P10's first half stays open.

## Predictions P9 and P10, as far as scored

| # | Score |
|---|---|
| P9 | **Right, read statically.** The emitted platform is `stm32h753.repl` for any part, with no refusal. The twin's guard refuses by name. The boot itself was not run. |
| P10 | **Mostly right, one surprise.** Right that the engine's path cannot select the stock F4 platform, that Tviburi is absent for F4, and that the image holds `stm32f4.repl` (run 1). Not predicted: that the platform cannot load offline (T1). That the hello prints is pending run 2. |
