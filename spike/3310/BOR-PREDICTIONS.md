# AET-WO-3310 (3): bor.sh's dry run in the twin, predicted before it ran

Written 2026-12-24 at 19:12Z (from `date -u`), before `bench/aet/bor.sh` existed, from three sources:
- 4230's measured monitor run (`~/.cache/aet-4230/m0/out.txt`, FEEDBACK §2);
- Renode 1.17.0's `STM32H7_FlashController.cs`, read at source (`~/.cache/aet-4230/renode-src/`, its `SOURCE.txt` pins the sha);
- RM0433 Rev 9 §4.4.3 (pp. 174–175) and §4.9.7–4.9.8 (pp. 210–212), the held copy (sha256 `672a9433…b6a0`).

**The platform:** the held `sentinel-02-bench.repl` (`051883e2…0b9a`, 3304's S1). Its `init add:` presents `mcu.bor_level` 0 and ends with a wrong key, so `OPTCR` starts locked. No ELF is loaded, so the CPU does not run.

## The procedure (FAB-NOTES "Brown-out level", steps 1–5), and what the twin should read

| # | Step | Predicted in the twin | Source |
|---|---|---|---|
| T1 | read `OPTSR_CUR` | `0x0406AAF0`: `RDP` `0xAA`, `BOR_LEV` 00, `OPT_BUSY` 0, `OPTCHANGEERR` 0. No refusal | m0 (`OPTSR_CUR.reset`) |
| T2 | read `OPTCR` | `0x00000001`: locked, as after reset | m0 (`OPTCR.reset`); m1 |
| T3 | each other `_PRG` against its `_CUR`: PRAR, SCAR, WPSN (both banks), BOOT | all equal. WPSN: `Reset()` copies PRG `0xFF` into CUR (L38–47, L233–236). PRAR, SCAR and BOOT are not defined, so both read 0 | source |
| T4 | keys `0x08192A3B`, `0x4C5D6E7F` to `OPTKEYR`; read `OPTCR` | `0x00000000`: unlocked | m0 (`OPTCR.unlocked`) |
| T5 | `OPTSR_PRG` ← `0x0406AAFC` (the T1 word, bits 3:2 set); read it back | `0x0406AAFC` | m0 (`OPTSR_PRG.after_unlocked_write`) |
| T6 | `OPTCR` ← `0x00000002` (`OPTSTART`); poll `OPTSR_CUR` until `OPT_BUSY` is 0 | the first poll reads `0x0406AAFC`. The model copies PRG to CUR at once and has no busy time | m0 (`OPTSR_CUR.after_optstart`); L147–150 |
| T7 | `OPTCR` ← `0x00000001` (`OPTLOCK`); read `OPTCR` | `0x00000001` | m0 (`OPTCR.relocked`) |
| T8 | read `OPTSR_CUR`; print both words | before `0x0406AAF0`, after `0x0406AAFC`. Exit 0, and `bor.done` is written | — |

## The guards, each made to fire in the twin

| # | Case | Predicted |
|---|---|---|
| G1 | a second run, without `--again` | refused before any read of the part (exit 2), naming `bor.done` |
| G2 | `--again`, with `BOR_LEV` already 11 | "already 11", nothing written (exit 0) |
| G3 | `RDP` not `0xAA`: before `bor.sh`, the shim programs `OPTSR_PRG` `0x0406BBF0` through the twin's own option path | refused at T1 (exit 2), and no write is journalled |
| G4 | `OPTCR` not locked at the start (the keys written before `bor.sh`) | refused at T2 (exit 2), and no further write |
| G5 | a `_PRG` that differs from its `_CUR`: `WPSN_PRG1` written `0xFE` after unlocking | refused at T3 (exit 2), and `OPTLOCK` set again |
| G6 | a read that fails (the shim prints garbage) | refused at T1 (exit 2) |

## The silicon prediction (not run here)

- `FLASH_OPTSR_CUR` read `0x1BC6AAF0` on 2026-11-16 (`AET-WO-3302.bench.md` B7).
- So bor.sh writes `0x1BC6AAFC` to `OPTSR_PRG`, and `OPTSR_CUR` reads `0x1BC6AAFC` after the change (FAB-NOTES step 3).
- If the part reads otherwise at T1, the word it writes is that word with bits 3:2 set. The procedure never writes a fixed word.
