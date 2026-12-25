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
