# AET-WO-5106 FEEDBACK

## The answer

**The stock STM32F4 platform loads with no network, and an F405 firmware prints over UART on it** (`spike/5106/RESULTS.md`).
- **Through the engine:** in its sandbox, `simulate --platform` passes on a wrapper that replaces the stock `sysbus` init. The wrapper either points `ApplySVD` at a file inside Renode's tree, or drops it.
- **Directly:** Renode v1.17.0 boots 5103's hello and prints `AET-5103 F405 HELLO`.
- **No changes:** no crate change, no image rebuild, no gate change.

`PREDICTIONS.md` is scored: 6 right, Q4 half right, Q5 wrong.

## Findings

- **F1. The engine's sandbox reads an SVD only from Renode's own tree.** `simulate --platform FILE` copies the platform into its scratch, and Renode's read set is the tool's directories, its install root, `/proc` and `/dev/urandom` (`cli/main.rs:2467-2472`). A user-space SVD can't be read. Run 1's two wrappers were refused with "listed a CPU and also reported a load error".
  - **Gap:** Renode's own error line is not in the verdict (`said` suffix empty), so the denial is inferred. A builder debugging this sees only the `ToolError`. That is a backlog item for the verdict, not this WO.
- **F2. The SVD changes nothing Renode models.** The machine is identical with and without it: 58 peripherals, one CPU, the same names and types (run 2). It names registers in Renode's log. Without it the hello still prints, and even the stock platform boots when its download fails.
- **F3. The stock platform fails in the engine only by the engine's rule.** Any `[ERROR]` line after a listed CPU is `platform_load_error` (`cli/renode.rs:174`). Directly, the same platform boots.
- **F4. Every wrapper copies the stock init's three `Tag` lines.** A plain `init:` replaces the stock init whole (`InitAttribute.Merge`). If the copied lines drift from `stm32f4.repl:391-397` at a Renode bump, the twin silently differs. The F4 arm should hold them equal by test, against the image's `stm32f4.repl` sha256 (`a78bb20f…`).
- **F5. 5103's twin run 1 is folded in** (`spike/5103/TWIN.md`, `spike/5103/twin/run1/`). Its harness errors (no bridge built, the UART not enabled) are fixed in `spike/5103/twin.sh` and `hello.rs`. The `hello.rs` fix is what prints here.

## The proposal: how the F4 arm's twin platform gets its SVD (a fork for the architect)

| | (a) **No SVD** (`stm32f4-offline-nosvd.repl`) | (b) **The SVD carried in the image** (RUL-15) |
|---|---|---|
| New inputs | none | one, pinned by URL and sha256 (`INPUTS.md`), in a tools-image change |
| Engine loads it | yes (run 2) | yes, shown by the run-time mount stand-in (run 2 `-tree`) |
| The machine | identical | identical |
| What is lost | Renode's register names in its log for unmodelled accesses | nothing |

**Recommend (a)** for the F4 arm's first platform: the same machine, no new input, no image work. Take (b) only when a twin check needs Renode's register names. Either way the wrapper is emitted by the arm, and F4's test holds its copied lines.

## Gates

- **Records only:** `git diff --name-only origin/main...HEAD` lists `spike/5106/`, `spike/5103/` (the folded run 1) and this FEEDBACK. No crate, gate, `ci/` or image file.
- **The route:** `ci/route.sh classify` calls these records code, as it did for #553, since `spike/` is not on its docs-only list. CI runs in full.
- **Runs:** 2 containers, each under the suite lock through `capped-run` with `--network none`. The lock was held 1 minute in total (01:51Z and 04:02Z). The wait was 1 h 8 min for run 1 and 2 h 9 min for run 2.

## Note: the park handoff, kept as written (parked 00:40Z, resumed 00:45Z by the correction)

### Handoff: parked 2026-12-27, when the owner cut builders to 3 (00:40Z)

- **The local head:** the last commit on `wo/aet-5106-f4-twin`, in `/scratch/forge/aethelgard-5106`, from main `b814bff5`. Nothing is pushed. No token is held.
- **Done:**
  - **Predictions Q1–Q8,** committed before any measurement (`50d24fbe`).
  - **5103's twin run 1,** folded in from `fcff62d0` (`spike/5103/TWIN.md`, `spike/5103/twin/run1/`).
  - **Step 0, read from the pinned Renode source.** It answers by reading; no run has confirmed it.
    - The stock `stm32f4.repl:394` names its SVD only by URL.
    - Renode's URL cache is under `$HOME/.config/renode`, and the engine gives each run a fresh `HOME`.
    - `ApplySVD` takes a local path and ungzips it.
    - A later plain `sysbus: init:` replaces the stock one whole.
  - **The SVD,** fetched once and pinned in `INPUTS.md` (`d71b3e11…`).
  - **The two wrapper platforms** (`stm32f4-offline-{inputs,beside}.repl`), `twin.sh`, and `RUNS.md` (the command lines, ruled 00:35Z).
- **Not done: the run itself.** It was queued under the lock from 23:53Z, never got it, and was taken out of the queue at the park. No container started.
- **Next, on restart:**
  1. Queue the `RUNS.md` command under the lock. The image target and cargo home are kept at `/scratch/forge/aet-5106-target/`, the inputs at `/scratch/forge/aet-5106-runs/inputs/`.
  2. Write `RESULTS.md`: each step's answer, the UART witness, and Renode's version.
  3. Score Q1–Q8 here.
  4. Run the adversarial and reduction passes.
  5. Make one push. With the same token, delete the remote branch `wo/aet-5103-f405-spike` (`gh-write delete-branch`, ruled 00:35Z).
  6. Open the PR with `s25_builder_open_pr`, and revoke the token.
- **Open questions:** none. Q5 (does the engine's sandbox read an SVD outside the platform's directory?) is measured by the run, not asked.
