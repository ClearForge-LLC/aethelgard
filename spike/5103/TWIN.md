# AET-WO-5103 step 4: the twin

## Status: not run, the lock was held

**The job.** `twin.sh` was queued at 17:33Z on `~/.cache/aet-architect/full-suite.lock`, through `~/bin/capped-run` (16 GiB, swap 0), and kept in the queue. aethelgard-4420's `ci/prepush.sh` held the lock from before 17:33Z. By the architect's 20:12Z ruling the job runs only under the lock: not beside a live prepush, and with no other builder's queued job cleared.

**One attempt.** At 20:26Z the job got the lock, with 49 GiB available, and failed at once: `--network slirp4netns`, which is not installed on Furnace. It ran nothing and released the lock the same minute. It was re-queued at 20:26Z with `--network pasta`, prepush's network. At 21:35Z, when the records were pushed, it was still queued.

**What it will do when the lock reaches it.** The job stays queued. If it runs before this branch merges, its log goes beside this file. `twin.sh` holds the steps:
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
| P10 | **Half scored.** Right that the engine's path cannot select the stock F4 platform, and that Tviburi is absent for F4. Unscored: that the image holds `stm32f4.repl` and that the hello prints on it. |
