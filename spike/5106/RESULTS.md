# AET-WO-5106: results

## The answer

**The stock STM32F4 platform loads with no network, and an F405 firmware prints over UART on it.**
- **Loads in the engine's sandbox:** `aethelgard simulate --platform` passes on a wrapper with the SVD inside Renode's tree, and on one with no SVD (run 2). Renode reports sandbox `sockets_denied: true`, and the container runs with `--network none`.
- **Boots:** 5103's `hello.rs` prints `AET-5103 F405 HELLO` on USART1 through Renode v1.17.0 run directly in the pinned image, with no network. The witness's sha256 is `edfc7d18…` on every platform tried.

**What it takes, without a crate change or an image rebuild:** a wrapper platform that replaces the stock `sysbus` init.
- **Path 1:** point `ApplySVD` at a file inside Renode's own tree, the only tree the engine's sandbox reads. In run 2 that file is mounted there read-only at run time, as a stand-in for an image that carries it.
- **Path 2:** drop `ApplySVD`. The machine Renode builds is identical with and without it (58 peripherals, one CPU, the same names and types), because the SVD only names registers in Renode's log.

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

**Why run 1's two wrappers are refused.** `simulate --platform FILE` copies the platform into its scratch (`cli/main.rs:2637`, `input::platform`). Renode's Landlock read set is `renode_tool()`'s `read_only`, the tool's own directories, Renode's install root, `/proc` and `/dev/urandom` (`main.rs:2467-2472`, used at `:2629-2633`). So `ApplySVD` of a file at `/inputs` or `/w` fails inside the sandbox. Renode logs "There was an error executing command" and still lists the CPU, and `renode::judge` stops on that pair (`cli/renode.rs:172-197`).
- Read from the code, and consistent with run 2: the same SVD inside the tree passes.
- Renode's own error text is not in the verdict (the `said` suffix was empty). So the Landlock denial is inferred, not quoted.

**Why the stock platform fails in the engine but boots directly.** Renode treats a failed SVD fetch as an `[ERROR]` log line and goes on. The engine's judge turns any `[ERROR]` after a listed CPU into `platform_load_error` (`renode.rs:174`). That is the engine's strictness, not a broken platform.

**The copied init.** Each wrapper repeats the stock `sysbus` init's three `Tag` lines verbatim. If they drifted from `stm32f4.repl:391-397`, a later Renode would silently differ. That is a check for the F4 arm (FEEDBACK).
