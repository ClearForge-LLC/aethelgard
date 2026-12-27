# AET-WO-5106: results

## The answer: a stop for a ruling

**An F405 firmware prints over UART, with no network, on Renode's stock F4 platform with its pinned SVD:** 5103's `hello.rs` prints `AET-5103 F405 HELLO` on USART1 through Renode v1.17.0 run directly in the pinned image. The witness's sha256 is `edfc7d18…` on every platform tried.

**The engine can't load that platform with the pinned SVD unless the image changes** (the WO's flag-and-stop). The stock platform fails in the engine (its SVD download). `simulate --platform` passed in its sandbox, `sockets_denied: true`, with `--network none`, only on wrappers that replace the stock `sysbus` init:
- **(b), the SVD inside Renode's tree.** It passed only because the file was **bind-mounted** read-only into the image's `/opt/renode/platforms/cpus/` at run time. That stands in for an image that carries it, so it **needs a RUL-15 tools-image change**. Wrappers naming the same file in user space (`/inputs`, or beside the wrapper) were refused.
- **(a), no SVD.** It needs nothing, and the machine Renode lists is identical: 58 peripherals, one CPU, the same names and types. **But not the same behaviour.** For an untagged read of a register Renode doesn't model, `SystemBus.cs:2538-2545` asks the SVD, and `SVDParser.cs:96` returns that register's SVD reset value. Without the SVD the read returns 0. Run 2 compared only the peripheral list, not reads.

Neither is a crate change. The choice is the architect's (FEEDBACK).

## The runs

Both runs were under the suite lock, through `capped-run` (16 GiB, swap 0, read back), with `--network none`. In each, `getent hosts dl.antmicro.com` fails. Commands are in `RUNS.md`, logs and verdicts in `run1/` and `run2/`, file hashes in each `SHA256SUMS`.

**Renode:** `Renode v1.17.0`, build `1.17.0+20260907gitf1dd1b4af.aet1605`. **Firmware:** `hello.elf`, sha256 `9d7863eb…`, built from `spike/5103/hello/` with the image's `rustc`.

| Run | Platform | `aethelgard simulate --platform` (engine sandbox) | Renode directly, `hello.elf` |
|---|---|---|---|
| 1, 01:51Z | stock `@platforms/cpus/stm32f4.repl` | **fail**, `platform_load_error`: "Failed to download from https://dl.antmicro.com/…/STM32F40x.svd.gz" | **prints** `AET-5103 F405 HELLO`. The download fails 5 times, and Renode goes on without the SVD |
| 1 | `stm32f4-offline-inputs.repl` (SVD at `/inputs`) | **refused**, `ToolError`: "renode listed a CPU and also reported a load error" | **prints.** "Loaded SVD … STM32F40x" |
| 1 | `stm32f4-offline-beside.repl` (SVD beside the wrapper) | **refused**, the same `ToolError` | not run |
| 2, 04:02Z | `stm32f4-offline-tree.repl` (SVD at `/opt/renode/platforms/cpus/`, mounted read-only) | **pass**: 1 CPU, 58 peripherals | **prints.** "Loaded SVD … STM32F40x" |
| 2 | `stm32f4-offline-nosvd.repl` (no `ApplySVD`) | **pass**: the same machine | **prints** |
| 1 | `validate --file spike/5103/runs/f405.json` | **refused by name**, `PowerPartUnknown` (the gate `AET-WO-5105` keeps) | n/a |

**Why run 1's two wrappers are refused: inferred, not measured.** `simulate --platform FILE` copies the platform into its scratch (`cli/main.rs:2637`, `input::platform`). Renode's Landlock read set is `renode_tool()`'s `read_only`, the tool's own directories, Renode's install root, `/proc` and `/dev/urandom` (`main.rs:2467-2472`, passed to the invocation at `:2648`), plus the scratch. So `ApplySVD` of a file at `/inputs` or `/w` fails inside the sandbox. Renode logs "There was an error executing command" and still lists the CPU, and `renode::judge` stops on that pair (`cli/renode.rs:172-197`).
- Read from the code, and consistent with run 2: the same SVD inside the tree passes. The runs show the refusal and the in-tree pass, not the cause.
- Renode's own error text is not in the verdict (the `said` suffix was empty). So the Landlock denial is inferred, not quoted.

**Why the stock platform fails in the engine but boots directly.** Renode treats a failed SVD fetch as an `[ERROR]` log line and goes on, without the SVD's reset values. When a CPU is listed, the engine's judge turns any `[ERROR]` line into `platform_load_error` (`renode.rs:174`). That is the engine's strictness, not a broken platform.

**The copied init.** Each wrapper repeats the stock `sysbus` init's three `Tag` lines and one comment verbatim (`stm32f4.repl:395-398`, the init being 393-398). The wrappers' own comments say "lines 391-397", which is wrong; they are kept as run, since their sha256 are in the verdicts. If the copied lines drifted, a later Renode would silently differ. That is a check for the F4 arm (FEEDBACK).

**Code lines** are cited at base `b814bff5`. After `main` `a101c163` (#554) was merged in, only `cli/run.rs` moved: `:823` (`HOME` set to the workdir) is `:882`. The `main.rs` and `renode.rs` lines cited are unchanged.
