# AET-WO-5107 FEEDBACK: the RP2350 boots in Renode

Builder aet3310. Kickoff 2026-12-26 23:55Z. Branch `wo/aet-5107-rp2350-twin` from main `b814bff5`.

## Rulings relied on

- **Kickoff, 23:55Z:** "diagnose the fault after `CPUID` (CFSR, HFSR, the PC, a trace) before you change anything … Stop past about 40 stubs."
- **00:35Z, the route:** "Records only, routed as code" means no crate, `ci/` or board change, and CI green on the code route.
- **00:40Z:** the owner cut parallel builders to 3, and this WO is parked.
- **00:45Z, correction:** "Every builder with a work order in hand finishes it … Then the cap applies." The handoff below stays as a note.
- **02:10Z, "direct entry is right":** go on with direct entry and the stub ROM. Record SAU_RBAR's unmasked bits [4:0] and the unmodelled CP7 (RCP) instructions as Renode changes a bootrom boot would need, each a named follow-up with its datasheet section, and don't patch Renode. Keep the stub ROM to the lookups `hello_uart` makes, one stub row per answered function, saying what real ROM behaviour it skips. The D/A/R table says plainly that this is a direct-entry boot, not a bootrom boot.

## Findings

- **F1, run 4 (lock 04:02Z) ran no code.** The Python stubs used `request.value` and `request.isInit`. Renode 1.17's `PythonRequest` has only the PascalCase names (`Value`, `Offset`, `IsInit`, `IsWrite`), which the repo's board files already use. Every case stopped at the first stub read. Fixed in `4bfc7b3e`; run 4's output is kept in the run dir as `out-run4/`. Lesson: copy the attribute names from a stub already in the repo, not from memory.

## Handoff (parked 2026-12-27 at about 00:45Z)

- **Local head:** this commit, on `wo/aet-5107-rp2350-twin`. Nothing is pushed, and no token is held.
- **Done:**
  - `spike/5107/PREDICTIONS.md`, committed before any run (`2fd78fd2`).
  - Step 0's diagnostic driver, `spike/5107/twin/run-diag.sh`. It runs on 5104's platform, `spike/5104/twin/rp2350-min.repl`, with nothing changed and `CPUID` tagged 0. It records:
    - the fault and control registers: ICSR, VTOR, SHCSR, CFSR, HFSR, MMFAR, BFAR;
    - 16 stack words below `0x20082000`, then PC, SP and LR, then the core registers;
    - a 1 ms PC trace with function names from the ELF;
    - for the cases `norom`, `rom` and `boot-tz`.
  - Static reading of `crt0` (`objdump` of `hello_uart.elf`): with `CPUID` 0, `cbz` at `0x10000160` takes the core-0 branch to `0x10000166`. That is the data copy, then the BSS fill, then `platform_entry`.
  - 5104 pass 2's `hello-norom` log shows no unmapped write, so no exception frame went to unmapped space. That case's stop at PC `0xeffffffe` is **undiagnosed**.
- **Not done:** the step 0 run never ran.
  - It was queued on the full-suite lock at 23:52Z and left the queue at the park, about 00:45Z, with no output.
- **Next:**
  1. Run `run-diag.sh` once, through `capped-run` under the lock.
     - The work dir is `/scratch/forge/aet-5104-work/twin`; it holds `hello_uart.bin` and `.elf`, `bootrom-combined.bin` and `rp2350-min.repl`.
     - Mount that dir as `/work`. Output goes to `out3/` and `run3.log`.
  2. Name the cause from CFSR, HFSR and the trace's tail, and score S0.1–S0.3.
  3. Only then, build `spike/5107/rp2350.repl`, citing each stub to the RP2350 datasheet by section (sha256 `b048edd5…c537`).
- **Open questions:** none.
- **Kept on purpose:** `/scratch/forge/aet-5104-work` (5107's inputs).
- **Owed at the next push:** delete the remote branch `wo/aet-5104-rp2350-spike`.
- **Unverified in the driver:** the monitor syntax of `CreateExecutionTracing` and `GetRegister`. The plain runs come first and read the registers first, so a syntax error loses only the trace.
