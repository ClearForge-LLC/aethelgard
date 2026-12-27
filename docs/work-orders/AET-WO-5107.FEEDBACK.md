# AET-WO-5107 FEEDBACK: the RP2350 boots in Renode

Builder aet3310. Kickoff 2026-12-26 23:55Z. Branch `wo/aet-5107-rp2350-twin` from main `b814bff5`.

## Rulings relied on

- **Kickoff, 23:55Z:** "diagnose the fault after `CPUID` (CFSR, HFSR, the PC, a trace) before you change anything … Stop past about 40 stubs."
- **00:35Z, the route:** "Records only, routed as code" means no crate, `ci/` or board change, and CI green on the code route.
- **00:40Z:** the owner cut parallel builders to 3, and this WO is parked.
- **00:45Z, correction:** "Every builder with a work order in hand finishes it … Then the cap applies." The handoff below stays as a note.
- **02:10Z, "direct entry is right":** go on with direct entry and the stub ROM. Record SAU_RBAR's unmasked bits [4:0] and the unmodelled CP7 (RCP) instructions as Renode changes a bootrom boot would need, each a named follow-up with its datasheet section, and don't patch Renode. Keep the stub ROM to the lookups `hello_uart` makes, one stub row per answered function, saying what real ROM behaviour it skips. The D/A/R table says plainly that this is a direct-entry boot, not a bootrom boot.
- **06:10Z, 5107 rulings:** D-1 accepted (leave the NS SCB alias out, and record it as a row the bootrom follow-up needs). D-2 accepted with the headline (TWIN.md's first lines say the printing build is not the stock SDK build, and the stock one stops at the DCP). F-1, F-2, F-3 and P-1 are the bootrom-boot follow-ups, for the roadmap. #562 merges as records on green. Both are applied in TWIN.md.

## Findings

- **F1, run 4 (lock 04:02Z) ran no code.** The Python stubs used `request.value` and `request.isInit`. Renode 1.17's `PythonRequest` has only the PascalCase names (`Value`, `Offset`, `IsInit`, `IsWrite`), which the repo's board files already use. Every case stopped at the first stub read. Fixed in `4bfc7b3e`; run 4's output is kept in the run dir as `out-run4/`. Lesson: copy the attribute names from a stub already in the repo, not from memory.
- **F2, run 5 (lock 05:33Z): `hello_uart` prints `AB Hello, UART!\n`** (`spike/5107/twin/run5/nodcp-e1.uart`, `nodcp-e0.uart`). This is a direct-entry boot on the stub ROM, with the no-DCP build. `spike/5107/TWIN.md` has the case table, the stub table, the count and the follow-ups.
- **F3, the unmodified build stops at its DCP instruction.** `mrc p4` at `0x10000f2c`, in `runtime_init_per_core_enable_coprocessors`, escalates to HardFault (`hello-e1`, `hello-e0`). The no-DCP build only sets `PICO_RUNTIME_SKIP_INIT_PER_CORE_ENABLE_COPROCESSORS=1`, an SDK option (`INPUTS.md`). Follow-up F-3 in TWIN.md.
- **F4, the PC hook case is inconclusive.** `cpu AddHook … "self.PC = 0x10000f30"` was refused: "expected RegisterValue, got int". The no-DCP build answers the same question, so it was not re-run. A later hook would wrap the value, e.g. `self.PC = RegisterValue.Create(…, 32)`; that form is untried.
- **F5, the UART's atomic aliases are unmapped.** `uart_init` writes `UARTLCR_H` through the XOR alias `0x4007102C`, which is dropped, so Renode's PL011 stays at WLEN 0 and warns. It still sends whole bytes. Recorded as TWIN.md row 4, A3 and P-1. Not fixed: it would take another lock turn and isn't needed for the acceptance.
- **F6, `SUMMARY.txt`'s value grep matches nothing.** Its `^0x…$` pattern misses Renode's output lines, so the probe and dump lines are empty; and its unmapped list is cut at `head -40`, so it drops 10 of `nodcp-e1`'s 50 access lines. The values are in each case's `.log`, and TWIN.md reads them from there. Fix the grep before reusing `run-boot.sh`.
- **F7, `a4-cpacr` does not settle step 0's confound.** With `0xc000` written to CPACR through the monitor first, the A4 lookup still faults at its first CP7 instruction (`0x8c`), and r1 = 4 shows the Secure lookup flag. But a monitor bus access to the SCB may not reach the Secure bank under TrustZone (step 0's reads came back 0), and CFSR reads 0, so the fault's kind is unknown (TWIN.md).

## Deviations (both ruled 06:10Z)

- **D-1, the NS SCB alias is not in the platform** (ruled 06:10Z: accepted). The WO lists "the NS SCB alias" for `rp2350.repl`. Only the bootrom writes it (`0xE002ED88`, `STEP0.md`). The direct-entry run never touches it, and its absence is not in the run's unmapped list. Modelling it would be a stub with no caller. TWIN.md row 2 says so. **Lean:** leave it out; it belongs with F-1 and F-2, when a bootrom boot is attempted.
- **D-2, "hello_uart prints" is the no-DCP build** (ruled 06:10Z: accepted, with the headline). That is pico-examples' `hello_uart` source with one SDK option. The unmodified build stops at the DCP (F3). **Lean:** accept, with F-3 recorded. The other way is a DCP stub in Renode, which is a source change, or a PC hook (F4), which would be a second lock turn.

## Predictions scored

| # | Prediction | Score | Evidence |
|---|---|---|---|
| S0.1 | the bootless case faults in `runtime_init`'s first ROM lookup, not in crt0 | **hit** | STEP0.md, `norom` |
| S0.2 | `0xeffffffe` is a lockup value; CFSR non-zero, HFSR FORCED | **hit** | CFSR `0x00020000`, HFSR `0x40000000` |
| S0.3 | the cause is the empty ROM table, not a peripheral poll | **hit** | `ldrh` at `0x16` reads 0, then `bx 0` |
| S1.1 | with the A4 bootrom, direct entry reaches `main` before the bootrom boot does; the bootrom path needs OTP, QMI and boot-path registers | **miss** | neither reached `main`. Direct entry faults at the A4 lookup's CP7 instruction (`a4-cpacr`); the boot path stops at the SAU_RBAR check (STEP0.md), long before OTP or QMI. `main` was reached only on the stub ROM |
| S1.2 | prints with 12–30 stubs; the bootrom path needs more than 40 and is the one that stops | **half** | prints with 12 stubs, of which 10 are registers: inside the range if the 2 ROM functions count, just under it if they don't (TWIN.md, the count). The bootrom path does stop, but on Renode gaps (F-1, F-2), not on a stub count |
| S1.3 | no Renode source change for direct entry; the bootrom path may need one, for the NS SCB alias | **half** | direct entry needed none. The bootrom path needs two, F-1 and F-2, and the NS alias write only logs a warning |
| S1.4 | the platform is 40–80 lines | **hit** | 67 |

**Where the model was wrong:** I expected the bootrom to fail on missing peripherals (OTP, QMI), as an ST part fails on its clock tree. It failed on core features (SAU masking and the coprocessors) before it touched a peripheral. A second-vendor part's first blocker can sit in the core model, not the peripheral list.

## Every stub

The full table, with each section and what each skips, is TWIN.md. Twelve stubs:
1. `CLK_REF_CTRL` and 2. `CLK_REF_SELECTED`: §8.1.7, `twin/clocks.py`.
3. `CLK_SYS_CTRL` and 4. `CLK_SYS_SELECTED`: §8.1.7, `twin/clocks.py`.
5. `RESETS.RESET_DONE` = `0x1fffffff`: §7.5.3.
6. `XOSC.STATUS` = STABLE: §8.2.8.
7. `PLL_SYS.CS` and 8. `PLL_USB.CS` = LOCK: §8.6.5.
9. `BOOTRAM.BOOTLOCK7` = `0x80`: §4.3.1.
10. `SIO.CPUID` = 0: §3.1.11.
11. The ROM lookup (only `'SR'`): §5.4.1, `twin/stubrom.py`.
12. `bootrom_state_reset`, a no-op: §5.4.8.1, `twin/stubrom.py`.

The rest of the CLOCKS block is stubbed storage (§8.1.7, TWIN row 7), one row; how many of its registers the app touches is uncounted. 36 more registers are touched and left unmapped (TWIN.md, A1).

## Gates

- **Adversarial pass:** a fresh subagent, read-only, given the files and not my conclusions. It confirmed:
  - the 16 UART bytes;
  - every hash;
  - the stub ROM's encoding, and that only `'SR'` is looked up (twice, as `0x10000e24` is entered twice);
  - the clocks aliases against p24;
  - the 36 unmapped registers;
  - a sample of the page cites.

  **Fixed from it:**
  - TWIN's false claim that `unmapped-nodcp-e1.txt` holds the aliases;
  - the truncated `SUMMARY.txt` (F6);
  - the page cites: BOOTLOCK7 is p314, not p315, and the repl's comment keeps p315 so the file still matches the run's hash; `SIO.CPUID` is on p50 and p58;
  - the stub ROM's not-found branch, which never ran;
  - the objdump wording of the DCP check (`<UNDEFINED> 0xee100430`);
  - the no-DCP build also leaving CP0 and the FPU off;
  - the hook case aborting Renode, not just refusing.

  **Added from it**, as rows 2 and 4: two unhandled-register warnings, the nvic's "offset 0x8 (RegionNumber)", which the advisor traced to ACTLR: `spinlock_set_extexclall` at `0x10000360` reads `0xE000E008` and ORs in `0x20000000`, bit 29, EXTEXCLALL (my first reading, the VTOR write, was wrong) and `UARTDMACR`'s DMA bits.
- **The route:** `ci/route.sh check ci/docs-tests.tsv` ok, and `ci/test-route.sh` all passed. The diff (`b814bff5..HEAD`) classifies as code, under `spike/5107/` and this file only: records routed as code (ruling 00:35Z).
- **The hash list:** `fab/sentinel-01-bench/ORDERED.sha256` passes `sha256sum -c` at this head.
- **No crate, `ci/`, board or Renode change.** No datasheet PDF or its text is committed: only page numbers and short phrases.
- **Hashes:** the run's `INPUTS.sha256` (`spike/5107/twin/run5/`) matches the committed `rp2350.repl`, `twin/clocks.py` and `twin/run-boot.sh`. `twin/stubrom.py` regenerates `stubrom.bin` to its recorded hash, `9fff14b9…`.
- **Reduction pass (diff):** −142 net · 2 duplicates removed · 0 dead paths removed · 0 protected kept · 1 finding below.
  - **The duplicates:**
    - `twin/step0/rp2350-min.repl` was byte-identical to `spike/5104/twin/rp2350-min.repl`, which STEP0.md now cites.
    - The four `run5/*.trace.tail` files repeated the last 30 PCs already in `SUMMARY.txt` and the full traces.
  - **The finding:** `run-boot.sh`'s `hello-hook` case is dead as written (F4). It is kept because the committed script must match the hash of the script that ran.

## Handoff (parked 2026-12-27 at about 00:45Z; kept as a note per the 00:45Z ruling, superseded above)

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
