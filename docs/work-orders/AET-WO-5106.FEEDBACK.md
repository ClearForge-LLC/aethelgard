# AET-WO-5106 FEEDBACK

## The answer: STOPPED for a ruling (flag-and-stop: the engine can't load the pinned SVD without an image change)

**An F405 firmware prints over UART, with no network, on Renode's stock F4 platform with its pinned, local SVD.** Renode v1.17.0 ran directly in the pinned image (accepted 00:35Z) and printed `AET-5103 F405 HELLO` (`spike/5106/RESULTS.md`).

**The engine can't load it with that SVD unless the image changes.** In its sandbox, `simulate --platform` passed only on a wrapper replacing the stock `sysbus` init. The SVD was either bind-mounted into Renode's tree at run time, a stand-in for a RUL-15 image change, or dropped, which loses its reset values.

No crate, gate, `ci/` or image file is changed. `PREDICTIONS.md` is scored: 4 right (Q1, Q3, Q6, Q7), Q4 and Q8 half right, Q2 not measured, Q5 wrong.

## Findings

- **F1. The engine refused the pinned SVD from user space.** Wrappers with it at `/inputs` or beside the wrapper were refused: "listed a CPU and also reported a load error". The same file inside Renode's tree passed.
  - **The cause is inferred from the code, not measured.** `simulate --platform FILE` copies the platform into its scratch, and Renode's read set is the tool's directories, its install root, `/proc` and `/dev/urandom` (`cli/main.rs:2467-2472`), plus the scratch.
  - Renode's own error line is not in the verdict (`said` suffix empty), so a builder debugging this sees only the `ToolError`. That is a backlog item for the verdict.
- **F2. The SVD changes behaviour, not the machine.** The peripheral list is identical with and without it (run 2). But for an untagged read of an unmodelled register Renode returns the SVD's reset value (`SystemBus.cs:2538-2545`, `SVDParser.cs:96`), and without it 0. The hello, which reads only modelled USART registers, prints either way.
- **F3. The stock platform fails in the engine by the engine's rule.** When a CPU is listed, any `[ERROR]` line is `platform_load_error` (`cli/renode.rs:174`). Directly, Renode boots it after 5 failed downloads, without the SVD.
- **F4. Every wrapper copies the stock init's other lines** (`stm32f4.repl:395-398`). A plain `init:` replaces the stock init whole (`InitAttribute.Merge`). The F4 arm should hold them equal by test, against the image's `stm32f4.repl` sha256 (`a78bb20f…`).
  - The wrappers' comments say 391-397. They are kept as run, since their sha256 are in the verdicts.
- **F5. 5103's twin run 1 is folded in** (`spike/5103/TWIN.md`, `spike/5103/twin/run1/`). Its harness errors (no bridge built, the UART not enabled) are fixed in `spike/5103/twin.sh` and `hello.rs`, and the `hello.rs` fix is what prints here.

## The ruling asked: how the F4 twin gets its SVD

| | (b) **The pinned SVD in the image** (RUL-15) | (a) **No SVD** |
|---|---|---|
| New inputs | one, pinned by URL and sha256 (`INPUTS.md`), in a tools-image change | none |
| Engine loads it | yes, shown by the run-time bind-mount stand-in (run 2) | yes (run 2) |
| Unmodelled, untagged reads | the SVD's reset values, as on stock Renode with network | 0 |
| Work | a tools-image follow-up, through the image route | none |

**Recommend (b):** it is the platform Renode ships, offline. (a) is a quiet behaviour change, which the arm would have to test for. Either way the arm emits the wrapper, and F4's test holds the copied lines.

## Gates

- **Records only:** `git diff --name-only origin/main...HEAD` lists `spike/5106/`, `spike/5103/` (the folded run 1) and this FEEDBACK.
- **The route: acceptance not met as written.** `ci/route.sh classify` calls these records code, as it did for #553, since `spike/` is not on its docs-only list. CI runs in full, and changing the route is a `ci/` change, out of scope. CI green on this PR is pending at push.
- **Runs:** 2 containers, each under the suite lock through `capped-run` with `--network none`. The lock was held 1 minute in total (01:51Z and 04:02Z). The wait was 1 h 8 min for run 1 and 2 h 9 min for run 2.
- **Adversarial pass:** a fresh agent checked the records against the logs, the code and the Renode source. It found 2 wrong claims, now fixed:
  - the SVD "only names registers";
  - the wrappers' line range.

  It found 5 overstatements, now fixed:
  - "no image change" for the in-tree SVD;
  - the inferred Landlock cause;
  - "the stock platform loads";
  - the RUNS.md gap for run 2;
  - truncated hashes.

  And nits in scoring and wording.
- **Reduction pass (diff):** nothing to remove.
  - The four wrappers, `twin.sh` and `twin2.sh` are records as run: their hashes are in the verdicts.
  - One overlap is kept: this FEEDBACK restates `RESULTS.md`'s analysis, so a review can read it alone.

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
