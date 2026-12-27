# AET-WO-5106: predictions, written before any measurement

Committed before any run, fetch or measurement. They rest on reading the pinned Renode source (the `renode` and `renode-infrastructure` tarballs at the commits `container/Dockerfile` pins, hash-checked) and this repository at `b814bff5`.

| # | Prediction | Why |
|---|---|---|
| Q1 | The stock `stm32f4.repl` names its SVD only by URL. Its `sysbus` `init:` runs `ApplySVD @https://dl.antmicro.com/projects/renode/svd/STM32F40x.svd.gz` (line 394 at `f1dd1b4a`; the file's sha256 equals the image's, `a78bb20f…`) | read |
| Q2 | Renode resolves a URL through `CachingFileFetcher`. The cache is `<user dir>/cached_binaries`, with a serialised `binaries_index` keyed by URL, and the user directory is `$XDG_CONFIG_HOME` or `$HOME/.config` plus `renode`. The engine runs Renode with `HOME` set to a fresh workdir (`cli/run.rs:823`), so the cache is empty on every engine run and can't be pre-seeded without a crate change | read |
| Q3 | **A local file is honoured.** `ApplySVD` takes a path (`SystemBus.cs:607`), and `SVDParser` ungzips a file that starts with 1F 8B. A wrapper `.repl` that `using`s the stock platform and declares its own plain `sysbus: init:` replaces the stock init whole (`InitAttribute.Merge`: a non-`add` init returns the later one). So the wrapper repeats the stock init's other lines verbatim, with the SVD line pointing at a local file | read |
| Q4 | With no network, the stock platform fails to load: `platform_load_error`, as in 5103's run 1 | 5103 T1 |
| Q5 | With no network, the wrapper loads through the engine's `simulate --platform` (platform-only, in the engine's sandbox), provided the sandbox can read the SVD's path. Even odds that Landlock refuses an SVD outside the platform's own directory. Then it loads with the SVD beside the wrapper | unknown: the sandbox's read set for `--platform` |
| Q6 | The engine can't boot an F405 ELF. `--firmware` requires the platform emitted for `--spec`, and a spec naming `STM32F405RGTx` is refused by `validate` (`PowerPartUnknown`), as `AET-WO-5105` intends. So the boot is Renode run directly in the pinned image, with `--network none` | read; 5103 |
| Q7 | With `USART_CR1.UE` and `TE` set, 5103's `hello.rs` prints `AET-5103 F405 HELLO` on USART1 under the wrapper, with no network. Renode reports `v1.17.0`. Without the CR1 write it prints nothing (5103 run 1) | 5103 run 1 |
| Q8 | No crate change and no image change are needed. The SVD lives in user space, pinned by URL and sha256 | Q3 |

## Scored (2026-12-27, after run 2)

| # | Score | Evidence |
|---|---|---|
| Q1 | **Right** | `stm32f4.repl:394`; sha256 `a78bb20f…` in the source tarball and the image's verdict alike |
| Q2 | **Not measured.** Read only: no run seeded the cache | `CachingFileFetcher.cs:155-167`; `run.rs:823` |
| Q3 | **Right** | run 1 direct: "Loaded SVD … STM32F40x" from the wrapper's local file |
| Q4 | **Half right.** The engine fails it (`platform_load_error`). Renode directly does **not** fail: it boots and prints without the SVD. Not predicted | `run1/` |
| Q5 | **Wrong on the even odds.** The engine refused the wrapper with the SVD at `/inputs` and the one with it beside the wrapper. With the SVD inside Renode's tree it passed (run 2). The cause, that the read set excludes them, is inferred from the code | `RESULTS.md` |
| Q6 | **Right** | `validate`: `PowerPartUnknown`; ruled at 00:35Z |
| Q7 | **Right** | `AET-5103 F405 HELLO`, `edfc7d18…`; `Renode v1.17.0` |
| Q8 | **Half right.** Nothing was changed, and Renode itself takes the local SVD. But the engine loads the pinned SVD only from inside Renode's tree, which **needs an image change** (RUL-15), the flag-and-stop. Without the SVD nothing is needed, but unmodelled reads lose the SVD's reset values | run 2; `SVDParser.cs:96` |
