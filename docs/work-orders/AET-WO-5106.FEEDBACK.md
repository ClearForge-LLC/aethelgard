# AET-WO-5106 FEEDBACK

## Handoff: parked 2026-12-27, when the owner cut builders to 3 (00:40Z)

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
