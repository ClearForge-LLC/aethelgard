# Response to the 2026-11-30 audit

**Read with:** `2026-11-30-fable-audit.md`. **Ruled:** Scotty, 2026-11-30, who agreed with every recommendation below.

## Verdicts on the critical and high findings

Each was checked against `main` where that was cheap. **Confirmed** means the code shows it; **plausible** means the auditor's evidence holds and it wasn't re-run here. None is disputed.

| # | Finding | Verdict | Where it goes |
|---|---|---|---|
| D1 | 0.3.0 passes Sentinel-03's withdrawn package, unsaid | **Confirmed.** `ec440f71` is an ancestor of the withdrawal `ef8c46f5`, and the release note didn't say so. | **Done in this PR:** a known-issue notice at the top of `RELEASE-0.3.0.md` and in the README. A corrected release follows `AET-WO-4418`. |
| V1 | The foreign judge passes PWM, or silence, on a DShot board | **Confirmed** (`foreign.rs:587`, `:1662` are `info`) | `AET-WO-4418` |
| V2 | Arming is only self-reported over MAVLink | Plausible | `AET-WO-4418`, measured first |
| V3 | No verdict names its twin | **Confirmed.** `AET-WO-4417` stage d2b adds the release and ledger to a guarded verdict. | `AET-WO-4420`: the key is mandatory, `stock` included |
| V5 | Plain `verify` says `pass` with no campaign | **Confirmed** (`verify.rs:1286`) | `AET-WO-4418` |
| T1 | Sensor models answer from t = 0 | **Confirmed** for BMP581 (`resetUntil` starts at 0) | `AET-WO-4418`, measured first |
| T2 | `OTYPER`, `TIMINGR`, `BDTR.MOE` never judged | Plausible | `AET-WO-4418`, measured first |
| T3, S4x | Tools are pinned by the version string they print | Plausible | `AET-WO-4420` |
| D2–D4 | The ordered verdict isn't committed; the README image reads spec 8; the quickstart never reaches `verify` | Plausible | Architect docs, with the next release |
| C1 | No CI concurrency group | **Confirmed** (none in five workflows) | `AET-WO-1920` |
| E1 | `check erc` trusts the embedded `lib_symbols` | Plausible | `AET-WO-4418`, measured first |
| I1 | No I²C pull-up ceiling (4 GΩ validates) | **Plausible.** Only a floor exists (`electrical.rs:90`). | `AET-WO-4418` |
| I2 | Loads can be deleted or shrunk | Plausible | `AET-WO-4418` |
| I3 | Crystal caps of 1 fF pass | Plausible | `AET-WO-4418` |
| I4 | Acknowledgements are value-blind (Sentinel-03's 550 against 570 mW) | Plausible | `AET-WO-4418` |
| F1 | `check pinout` passes a no-code ELF | **Plausible.** It passes whenever there are no findings (`pincheck/src/lib.rs:739`). | `AET-WO-4418` |
| F2 | `generate hwdef` drops HSE bypass and core bypass | Plausible | `AET-WO-4418` |
| S1x | The reaper stops after 100 generations (41 survivors) | **Plausible** (`run.rs:1343`) | `AET-WO-4419` |
| S2x | `check support` follows a symlink across the uid boundary | **Plausible** (`main.rs:1566`) | `AET-WO-4419` |
| S3 (seam) | The archive refuses any tool hash but ngspice's and rust-toolchain's | **Confirmed** (`campaign.rs:4784-4797`) | `AET-WO-4417` d2c, ruled 2026-11-30: a record kind for a guarded run |

## The process finding

**Twelve findings marked "fixed" by earlier reviews are still present:** D9, T6, D3, E4, F6, I6, D6, T9, T5, C3, I10 and V4.
- **The cause:** a review response recorded a fix as done when it was only planned, or when the fix covered one path.
- **The rule from here:** a response row says "fixed" only beside the merged commit and the test that fails without the fix. Otherwise it says "planned", with its work order. Each of the twelve goes to `AET-WO-4418` or the backlog, by its row.

## Medium and low findings

- **In `AET-WO-4418`, where they share a cause with a high finding:** V4–V8, T4–T7, I5–I9, F3–F6, E2–E6.
- **Cost (C2–C6, the cost table, the addendum's timings):** `AET-WO-1920`.
- **Docs (D5–D10):** the architect's docs PRs.
- **The rest:** backlog rows in the roadmap, by number.

## What held

The auditor tried and failed to break these:
- the CBOR decoder and the archive reader;
- the gate hash binding in `verify`;
- the seccomp program and the Landlock grants;
- the KiCad report judge and the strict board reader;
- the vendored-file pins;
- byte-identical regeneration and every committed package hash.
