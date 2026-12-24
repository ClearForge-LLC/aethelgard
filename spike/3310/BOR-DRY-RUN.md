# AET-WO-3310 (3): bor.sh's twin dry run, against its predictions

The predictions are in `BOR-PREDICTIONS.md`, committed at 19:12Z before `bor.sh` existed, and unedited since. The run
is `selftest.sh`'s, in the pinned image (Renode 1.17.0) on Furnace, with no silicon. Its log is `selftest.log` (50 ok,
0 FAIL), the run's own output is `twin-bor-dry-run.log`, and the guard cases' output is `twin-bor-guards.log`.

## The procedure: T1–T8 agree

| # | Predicted | The dry run read |
|---|---|---|
| T1 | `OPTSR_CUR` `0x0406AAF0`, no refusal | `0x0406aaf0` |
| T2 | `OPTCR` `0x00000001` | `0x00000001` |
| T3 | every other `_PRG` equals its `_CUR` (PRAR, SCAR, BOOT 0; WPSN `0xFF`) | equal: PRAR, SCAR and BOOT 0, WPSN `0xff`, both banks |
| T4 | after the keys, `OPTCR` `0x00000000` | `0x00000000` |
| T5 | `OPTSR_PRG` reads back `0x0406AAFC` | `0x0406aafc` |
| T6 | after `OPTSTART`, the first poll reads `0x0406AAFC` | `0x0406aafc` |
| T7 | after `OPTLOCK`, `OPTCR` `0x00000001` | `0x00000001` |
| T8 | before `0x0406AAF0`, after `0x0406AAFC`; exit 0; `bor.done` written | the same; exit 0; `bor.done` written |

## The guards: G1–G6 agree, and G5's wording was wrong

| # | Predicted | The dry run |
|---|---|---|
| G1 | a second run is refused before any read (exit 2), naming `bor.done` | refused, exit 2, "it ran already (…)"; no write journalled |
| G2 | `--again` at 11: "already 11", nothing written (exit 0) | "BOR_LEV already reads 11 in 0x0406aafc: nothing to change", exit 0, no write |
| G3 | RDP `0xBB`: refused at T1 (exit 2), no write | "RDP reads 0xbb, not 0xAA (level 0)", exit 2, no write |
| G4 | `OPTCR` unlocked at the start: refused at T2 (exit 2) | "FLASH_OPTCR reads 0x00000000, not locked as after reset", exit 2, no write |
| G5 | `WPSN_PRG1` `0xFE`: refused at T3 (exit 2), "and `OPTLOCK` set again" | refused at T3, exit 2, no write. **The prediction's last clause was wrong:** T3 comes before the keys, so `bor.sh` never unlocked and has no lock to set. The setup locks the part itself, with a wrong key |
| G6 | an unreadable read: refused at T1 (exit 2) | "FLASH_OPTSR_CUR not read", exit 2, no write |

The self-test has more bor.sh cases than the predictions. Each was added for its own reason:
- **g7:** a failed key write stops before `OPTSTART`. It was written with the first self-test, but not predicted.
- **g9:** the platform as loaded, keys held locked until a reset. It is refused after the keys ("still locked"), with no `OPTSR_PRG` write and no `OPTSTART`. Added for the first twin fault below.
- **g10:** a failed `OPTSTART` write still leaves `bor.done`, and a rerun is refused. Added with the change that writes the marker before `OPTSTART`.
- **h1–h8:** one case for each guard that nothing above makes fire, so that a mutant of it is caught (the adversarial pass):
  - `OPT_BUSY` or `OPTCHANGEERR` at the start;
  - a `_PRG` off its `_CUR` after the keys;
  - `OPTSR_PRG` reading back otherwise;
  - `OPT_BUSY` never clearing;
  - a bit other than `BOR_LEV` moving;
  - `OPTCR` unlocked after `OPTLOCK` (exit 3);
  - `BOR_LEV` 01 at the start.

  Each is made by one read's word (`TWIN_WORD`). The twin's state is untouched.

## Two twin faults the dry run found, each measured, neither in the procedure

The first dry runs did not read T4 and T7 as predicted. In both cases the twin's stand-in was wrong, and `bor.sh` was right to stop or flag:

1. **Keys did not unlock (T4).** The held platform's `init` ends with a wrong option key. Renode, like RM0433 §4.5.1 and §4.9.7 bit 0, holds `OPTKEYR` locked until the next reset after a wrong key. The stand-in built the machine without a reset, so the keys did nothing. `bor.sh` refused, with nothing written.
   - Measured: `m-lock.sh` and `m-lock.out`. Keys after the platform's init leave `OPTCR` at `0x1`; keys after `machine Reset` read `0x0`.
   - The stand-in now resets after loading the platform, as a bench part always has been. `TWIN_NO_RESET=1` keeps the old state, and g9 tests it.
2. **OPTLOCK did not take (T7).** Renode's `OPTLOCK` takes a write of 1 only if a read since reset showed it 0. Its `valueProviderCallback` refreshes the stored bit, and its `changeCallback` fires on a change of that bit.
   - The stand-in replayed only writes, so the read `bor.sh` makes after the keys was lost. `bor.sh` exited 3, as designed for an `OPTCR` that does not read locked.
   - Measured: `m-relock2.out`. The same writes with a read after each give `0x1` at the end; without the reads, `0x0`.
   - The stand-in now replays each FLASH-block read in its place. RM0433 §4.9.7 makes `OPTLOCK` a plain read/set bit, which no read sequence changes.

Neither fault changed a prediction or the procedure. Both were fixed in `bench/aet/twin/probe-rs`, and the dry run then read every prediction.

## On silicon

Predicted, not run: `0x1BC6AAF0` → write `0x1BC6AAFC` → after the change `0x1BC6AAFC`. The kit's README gives the order:
`run.sh --all-unattended`, then `bor.sh`, then `run.sh REF-152`.
