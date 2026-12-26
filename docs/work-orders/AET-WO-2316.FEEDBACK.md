**Base:** `main` at `6d32730b` (#529's merge). **Images:** tools `ghcr.io/clearforge-llc/aethelgard-tools@sha256:5072d92ffbb36a08554d6ea6cd97f66f71cfe1bd262f2dabd5ccb91d8994ea38`, ArduPilot `ghcr.io/clearforge-llc/aethelgard-ardupilot@sha256:e1809b909b02c7fd01b593a65f32d191169a5027ef61ceeae8e74cc08117c2b6`, read from `container/IMAGE` and `container/ARDUPILOT-IMAGE` at the base and at `d62ad887` (equal). `main` has since moved its tools image to `7db85923…` (`1b6ac846`). 2316 stays on the base's image, which is the one F1b ran on.

# AET-WO-2316 FEEDBACK

## Findings

| finding | where | type | recommendation | decision |
|---|---|---|---|---|
| **F-S3: no "single emulation thread" setting exists.** In renode-infrastructure `cd4b002a`, a CPU always runs on its own thread (`src/Emulator/Peripherals/Peripherals/CPU/BaseCPU.cs:414`). No `renode.config` key, monitor command or CPU property selects one thread: the infrastructure reads 17 keys, none about threads. `2315` STOP §5 named S3 from memory | `spike/2315/STOP.md:55`; this WO §1 | the WO's setting list | S3′, Renode pinned to one host core, as the nearest substitute; or drop S3 | asked on the bus |
| **F-READBACK: the loop dropped every setup answer** apart from hex values, so no run could read its setting back. `spike/2316/loop.patch` saves each command's answer to `setup.out`, the same for every run | `spike/2315/loop/src/main.rs:138-160` at `d62ad887` | the kit | — | built, before the baseline |
| **2315's STOP misread 4412.** `spike/2315/STOP.md:12` reads "5 of 19 runs" for `4412`. `4412` itself says 1 of 20 on the stock models and 6 of 23 on ours (`docs/work-orders/AET-WO-4412.FEEDBACK.md:124`), and so does row 1461 | `spike/2315/STOP.md:12` at `d62ad887` | a record | read as corrected here (ruled 10:15Z). The 2315 branch's later commit `4e7666a6` already carries the correction | — |

## Rulings quoted

- *(filled in at the stop)*

## Parked, 2026-12-25 23:55Z (the phone window closes at about 01:00Z; architect, bus 23:55Z)

**Done:**
- The predictions were pushed at `f9d57e54`, before any run.
- The kit is copied and checked (6 of 6 digests).
- The S1 and S2 captures are made: `~/.cache/aet-2316/cap/{s1,s2}`, with the lines in `kit/settings.log`.
- The scripts are committed, `smoke.sh` included. `build.sh` takes a follow-on command, so step 0 waits for the lock once.

**Running overnight, queued for the suite lock since 21:34Z:**
- One container: `build.sh 'bash /w/sh/plants.sh; bash /w/sh/smoke.sh base s1 s2'`.
- Its output goes to `~/.cache/aet-2316/kit/step0.txt`, and its start and end lines to `kit/caps.log`.
- It needs no ruling or push to finish. Nothing else is queued, and no baseline batch has started.

**Next, in order:**
1. Read `step0.txt`.
   - `binaries.txt` holds the sha256 of the loop and of tracediff.
   - The plants: F1/F1b first differs at event 19,900; t1/t2 are identical; t1x differs.
   - Each smoke's `setup.cmds` differs from F1b's only in paths and the setting's line.
   - S1's read-back is `True`, and S2's is `0x64`. If `cpu` is not the CPU's name in the monitor, S2 is re-captured with the right name.
2. Post on the bus: the settings table (S1 at `MonitorTimeExtensions.cs:58`; S2; S3 has no such setting, and S3′ is proposed; S4 is a fetch, which is a stop) and the batch plan. The plan is base B1–B3 of 4, 4 and 3 runs: `drive.sh base Bn 450 10000000000 1500 rN…`, each followed by a 15 min wait.
3. The baseline. Fewer than 3 of its 11 runs differing is the power stop.

**Lock-held spend so far:** none. The queued container is the first.

**Update, 2026-12-26 03:05Z:** step 0 is done: 58 s lock-held, rc 0, all checks passed (`spike/2316/out/step0.txt`; local commit `8cffb6a1`). S2 reads 0x64, so it is in effect in the baseline. The settings table and the batch plan are on the bus. The baseline (base-B1 to B3, 11 runs) started overnight via `~/.cache/aet-2316/kit/baseline.sh`, and its tally is `~/.cache/aet-2316/runs/tally.tsv`. Next: read the tally. Fewer than 3 of 11 differing is the power stop; otherwise S1. S3′ and S4 wait for rulings. Unpushed until the window reopens.

## Parked again, 2026-12-26 08:35Z (the window closes at about 08:51Z; main red until #543; architect, bus 08:05Z and 08:30Z)

**The baseline:** 11 runs, 4 differ. There are two classes, 7 and 4, and both split at event 19,900 (DShot `m1`): the 7 land at 8,137,749,890 ns (F1's instant), and the 4 at 8,137,748,419 ns, a byte prefix of F1b. The power holds. Evidence is in `spike/2316/out/baseline/`.

**S1 does not close.** Its read-back is `True` in every run. r01 and r02 fall in the baseline's 4-class, and r03 in its 7-class, byte for byte (`trace_sha256` and `state_hash`), so the batch ended at r03. Evidence is in `spike/2316/out/s1/`. **S2** reads 0x64, so it is in effect in the baseline and was not run.

**Running:** F-GROW, the one 25 s run (`~/.cache/aet-2316/kit/grow.sh`, kill at 60 min), queued for the suite lock.

**Lock-held spend:** 4,691 s before F-GROW, of 36,000.

**Next:**
1. Read F-GROW from the tally, and compare its `trace_sha256` with F1b's `76be2bdd…` and with the baseline's classes.
2. Then S3′ and S4 wait for the architect's ruling. If both are refused, no setting closes, and the stop goes to the owner's ruling on `INV-04`.
3. Push the local commits once #543 is on main. This branch does not merge main and touches no crate.
