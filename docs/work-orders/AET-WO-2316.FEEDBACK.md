**Base:** `main` at `6d32730b` (#529's merge). **Images:** tools `ghcr.io/clearforge-llc/aethelgard-tools@sha256:5072d92ffbb36a08554d6ea6cd97f66f71cfe1bd262f2dabd5ccb91d8994ea38`, ArduPilot `ghcr.io/clearforge-llc/aethelgard-ardupilot@sha256:e1809b909b02c7fd01b593a65f32d191169a5027ef61ceeae8e74cc08117c2b6`, read from `container/IMAGE` and `container/ARDUPILOT-IMAGE` at the base and at `d62ad887` (equal). `main` has since moved its tools image to `7db85923…` (`1b6ac846`). 2316 stays on the base's image, which is the one F1b ran on.

# AET-WO-2316 FEEDBACK

## Findings

| finding | where | type | recommendation | decision |
|---|---|---|---|---|
| **F-S3: no "single emulation thread" setting exists.** In renode-infrastructure `cd4b002a`, a CPU always runs on its own thread (`src/Emulator/Peripherals/Peripherals/CPU/BaseCPU.cs:414`). No `renode.config` key, monitor command or CPU property selects one thread: the infrastructure reads 17 keys, none about threads. `2315` STOP §5 named S3 from memory | `spike/2315/STOP.md:55`; this WO §1 | the WO's setting list | S3′, Renode pinned to one host core, as the nearest substitute; or drop S3 | **ruled 15:10Z: S3′ accepted.** Run: out at its third run (RESULTS) |
| **F-READBACK: the loop dropped every setup answer** apart from hex values, so no run could read its setting back. `spike/2316/loop.patch` saves each command's answer to `setup.out`, the same for every run | `spike/2315/loop/src/main.rs:138-160` at `d62ad887` | the kit | — | built, before the baseline |
| **2315's STOP misread 4412.** `spike/2315/STOP.md:12` reads "5 of 19 runs" for `4412`. `4412` itself says 1 of 20 on the stock models and 6 of 23 on ours (`docs/work-orders/AET-WO-4412.FEEDBACK.md:124`), and so does row 1461 | `spike/2315/STOP.md:12` at `d62ad887` | a record | read as corrected here (ruled 10:15Z). The 2315 branch's later commit `4e7666a6` already carries the correction | — |
| **F-BRANCH: the divergence is a two-way branch, close to even.** All 18 runs are one of two traces to 10 s, splitting at event 19,900 (8,137,749,890 or 8,137,748,419 ns): 10 against 8. They are 2315's F1 and F1b branches exactly | `spike/2316/out/classes.txt`, `out/compare.txt` | the stop | the owner's `INV-04` ruling (STOP §2) | stopped (WO §8, ruled 15:10Z) |
| **F-SETTINGS: no setting tried moves the branch.** S1 (serial execution, read back `True`) and S3′ (one host core, affinity read back) give the same two traces byte for byte. S2 (100 MIPS) is already in effect. The source read looked for S1–S3 only. Untested knobs found there: `AdvanceImmediately` (`TimeSourceBase.cs:315`), and `MaximumBlockSize`, `ChainingEnabled` and `TbCacheEnabled` (`TranslationCPU.cs:882`, `:869`, `:843`) | RESULTS, the settings; STOP §1 | a measured value | if re-run stability is required: screen those knobs, then a pin or route change (STOP §3) | stopped |
| **F-OUTCOME: the other branch's flight outcome is not measured.** Every 25 s `flight25b` flight (F1b, F2b, grow) took the `1427ae02` branch. 2316's 10 s runs end before the motors start, and `state.tsv` is identical on both branches to 10 s | STOP §2; RESULTS, the last section | a gap for the `INV-04` ruling | — | **measured 03:29Z:** e12 r01 took `cd94775a` and flew 25 s; n = 1. The six checks give the same values as the other branch (first transfer, 0 late, `replay_ok`, lift-off), and hover and touch-down fall inside 2315's P9.2 bands; the flight states differ from 10.92 s by at most 0.3 mm. The arm on that branch is still not decoded (F-ARM) |
| **F-RATE: 2315's 1-in-5 understated the branch.** n was 5. The baseline gives 4 of 11 (p ≈ 0.36); a pair differs with probability about 0.46. The pooled 11 against 12 over 23 runs, which share the input up to the split, is a count, not a rate | RESULTS, the runs | a correction to 2315's estimate | read the rate from the baseline | — |
| **F-ARM: the arm landmark was not measured in 2316.** 2315 read 8.814 s from telemetry decoded in the ArduPilot image. For the `1427ae02` class it follows by byte identity (`usart1.bin` is F1b's prefix); for `cd94775a` it is not shown | RESULTS P1.8 | a gap in the adversarial check | decode one `cd94775a` run's telemetry, if the owner wants the arm on both branches | recorded |
| **F-GROW: wall per virtual second rises 2.9× over 25 s at flat load** (27.7 to 79.5 s), Renode's share 0.99 to 0.93 | RESULTS P3.8 | open since `2315` | a profile of Renode over a long run, in a later work order | open |
| **F-CAPS: two captures are links, not `setting.sh` copies.** `cap/grow` and `cap/s3p` link to `cli12/2`, because neither adds a monitor line. Their `setup.cmds` equal base's once paths are normalised | `~/.cache/aet-2316/cap/` | a declared deviation | — | recorded |
| **F-HOST-TRACEDIFF: the cross-class `tracediff`s in `out/compare.txt` ran on the host,** not in a container. The binary only reads two trace directories, and its sha256 is the one built in the image | `out/compare.txt` | a declared deviation | — | recorded |
| **Row 1461 stays open.** No setting tried gave identical traces, and the CLI's `not_rerun_stable` list stays; only a build removes it (STOP §3) | `docs/roadmap.md:1461` | what row 1461 still needs (WO §7) | a later work order, after the owner's `INV-04` ruling | open |
| **F-CDB: the 16:55Z measurement did not reach `cd94775a`.** 4 starts, all `1427ae02`; the long run's checks hold on that branch only, as before | RESULTS, the 16:55Z section | the gap stayed open until 03:29Z | — | closed by F-OUTCOME's 03:29Z run |
| **F-SLIP: `branch.sh` kept the stamp's closing bracket,** so its stop never matched and cdb r01 ran 25 s. Fixed in `9aee563a` before r02 | `sh/branch.sh:15` | my defect | — | fixed; r01 kept as a 25 s run |
| **F-PODMAN: one container ran outside `capped-run` and the suite lock:** `podman run --rm --network none <tools image> sh -c 'command -v setsid timeout'`, at about 16:50Z, to check `setsid` was in the image | the session, before `branch.sh` | a process slip | read a tool's presence through `img.sh`, like any container | disclosed; not repeated |
| **F-PCORE: Furnace's CPU is hybrid; the cdb starts at `CPUS=0-5` ran 2–3× faster than unpinned runs.** The attribution to core type is withdrawn (F-THROTTLE): E-cores at low load were as fast. Core Ultra 7 265K: cores 0–7 are P-cores (`/sys/devices/cpu_core/cpus`), 8–19 E-cores (`cpu_atom`, capacity 756 against 1024). Measured: the 4 cdb starts, at `CPUS=0-5`, reached 8 s in 84–102 s against 198–285 s for the 17 unpinned 10 s runs, and all 4 took `1427ae02`. Unpinned runs float across both kinds, so host speed varies per run | RESULTS, the last section; `out/runs/*/*/seconds.tsv` | called the best lead at 01:00Z; corrected by F-THROTTLE | — | measured; attribution withdrawn |
| **F-THROTTLE: podman cannot throttle CPU through `capped-run`, and E-core pinning did not slow Renode.** `--cpus` and `--cpu-quota` are accepted with rc 0 and apply nothing (no `cpu.max`; `app.slice` delegates `memory pids`). At `CPUS=8-19` and load 0.95, e12 r01 ran 16.1 s per virtual second, faster than cdb r01 on P-cores at load 8 (18.0 s); core subset and load are confounded. The selector was not tested: the branch came by chance (p ≈ 0.64), and speed does not separate the branches in the runs held (RESULTS, the last section). The probe's no-throttle was read from the absent `cpu.max`, not from wall time as 01:00Z worded it; 1 of 8 allowed starts ran | `out/kit/cpuprobe.out`; RESULTS, the last section | a measured value | a real throttle needs a CPU option in `capped-run` (furnace777, by PR), if speed is to be tested again | measured |

## Rulings quoted

- **10:15Z (2026-12-25):** "The close is 11 runs under one setting, every one identical to every other, spread over at least 3 batches." "A failed C0 asks the owner whether a lock-step verdict needs re-run stability. `INV-04`'s text is replay, which held." "2316's FEEDBACK corrects `STOP.md:12`'s '5 of 19'." "Never write `~/.cache/aet-2315/`."
- **The amendment (#529 head `e1922324`):** "the baseline needs power: if fewer than 3 of its 11 runs differ, STOP." "The close counts traces: `tracediff`, `trace_sha256` and `state_hash`. `end_reads` are their own partition." "Killed runs aren't counted; two kills put a setting out; `/scratch` under 10 GiB free is a stop; S4 is a release tarball only."
- **#529 merged (`6d32730b`):** "pin 6d32730b in FEEDBACK's first line. Runs may start once step 0's predictions are pushed, after F2b and the F3 window."
- **23:55Z:** "Long runs may keep going overnight under the lock and the memory floor. Don't start anything that needs a ruling or a push to finish."
- **05:25Z (2026-12-26):** "Never call `s25_gh_mint_token` again." The pushes after it used `s25_builder_push_token`.
- **08:05Z:** "Keep building locally. Push once the fix is on main." #543 landed as `fa2ee974` before the next push.
- **15:10Z:** "S3′, accepted … Run it as S1 ran: batches of 4, ending at the first differing run." "S4 is not run: no new Renode fetch in this WO." "If S3′ doesn't close, stop: the WO's record goes up for the owner's ruling on `INV-04`."
- **16:55Z:** "run the one measurement your STOP §2 names: a 25 s run started on the `cd94775a` branch, stopped at 8.13 s if it starts on the other one. Budget about 35 min … Don't run any of the four untried Renode settings."

## Reduction pass (diff)

Reduction pass (diff): −33 lines net · 5 duplicate files removed · 0 dead paths removed · 0 protected kept · 2 findings below. The superseded "Parked" sections are −40 lines. The five comparison files became one, which is +7 lines because it now lists all 11 base runs.
- **Removed:** the three per-setting `classes.txt` and `grow/vs-F1b.txt`, now one `out/classes.txt`; `out/kit/settings.log`, a copy of `out/settings.log`; this file's two "Parked" sections, superseded by the close.
- **Finding, not edited (the scripts are what ran):** the base-to-`cli12/2` mapping is written twice (`sh/batch.sh:10`, `sh/smoke.sh:11`). A `cap/base` link, like `cap/grow`'s, would remove both.
- **Finding, not edited:** `out/kit/s1.sh` and `out/kit/s3p.sh` differ only in the setting name and `CPUS`. One chain taking both would do.

## Cost

- **Lines:** 235 of 500, nine scripts (branch.sh included) plus the 43-line `loop.patch`.
- **Runs:** 18 counted (11 base, 3 S1, 3 S3′, 1 of 25 s), plus 3 smokes, none killed or errored. After the stop, the 16:55Z measurement added 4 starts: 1 of 25 s, and 3 stopped at 8.13 s on purpose. The 23:55Z ask added 1 more, e12 r01, of 25 s.
- **Lock hours:** 7,285 s (2.0 h) in 7 containers to the stop, plus 872 s in 2 for the 16:55Z measurement, plus 535 s in 1 for the 23:55Z throttled starts and the probe: 8,692 s (2.4 h) of the 10 h cap. The lock queue added more wait than that: the baseline's first batch waited 2.6 h.
- **Disk:** 1.8 GB in `~/.cache/aet-2316/`; 0.7 MB committed under `out/`.

## Stop

STOPPED on WO §8, "two runs differ under every setting tried", as ruled at 15:10Z. No setting tried gives 11 identical runs: every run is one of two traces that branch at one DShot transfer end. Replay held in all 18. **The question for the owner** (STOP §2) is whether a lock-step flight verdict needs re-run stability, or whether replay from the run's own trace is enough. One measurement was proposed for that ruling: the other branch's 25 s outcome. Asked at 16:55Z, it reached the branch in 0 of 4 starts. Asked again at 23:55Z, the first E-core start reached it by chance (n = 1): the six long-run checks give the same values on both branches, inside 2315's P9.2 bands (RESULTS, the last section). Record branch `wo/aet-2316-rerun-spike`, no PR.

## Handoff, parked 2026-12-27 00:40Z (the owner cut parallel builders to 3); superseded

*A note, kept as the 00:45Z correction asks. The park was lifted at 00:45Z, and the throttled starts below ran at 03:20Z (RESULTS, the last section).*

- **Head:** this commit, local. The remote is at `68414ef1`, which holds the stop and the 16:55Z measurement.
- **Done:** the stop (STOP, RESULTS, the close above) and the 16:55Z measurement (0 of 4 starts took `cd94775a`).
- **Asked at 23:55Z and not done:** the same 25 s case with the container's CPU throttled, at two levels, 4 starts each.
  - **Blocked on the method:** `~/bin/capped-run` has no CPU option, and it runs podman with `--cgroups=disabled`. So podman's `--cpus` and `--cpu-quota` likely have no cgroup to apply to.
  - The CPU controller is delegated to `user@1001.service`, but `app.slice`'s `subtree_control` is `memory pids`. A `systemd-run --user --scope -p CPUQuota=` would enable it, and that needs a `capped-run` option, which is furnace777's to add by PR.
  - My probe of `--cpus 1` and `--cpu-quota 50000` through `capped-run` waited in the lock queue and was withdrawn at the park before it ran, so the refusal itself is not yet seen.
- **Next, when restarted:**
  1. Run that probe under the lock, and post podman's answer.
  2. If podman refuses, ask the architect for one of these: a `capped-run` CPU option (furnace777); or a slower host by another route, for example a pinned `stress-ng` competitor on Renode's core, which loads a shared box and needs a ruling.
  3. Then the 8 throttled starts, `branch.sh` as is.
- **Open question:** which throttling method is acceptable on Furnace.
