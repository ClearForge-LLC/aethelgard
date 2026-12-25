# AET-WO-3310 (1): the rows, collected before any script

Every no-hands row the kit runs, with its prediction exactly as the sheet writes it. `rows.tsv` is the table; `collect.sh` cuts it from the sheets by line, and no cell is retyped. No prediction is edited here: a sheet's row is quoted, and its line is named.

## The files

| File | What | Made by |
|---|---|---|
| `rows.tsv` | 202 rows: id, ELF, source line, register, address, mask, expected, kind, precondition, in-120, the sheet's own words | `bash spike/3310/collect.sh spike/3310/ref-bench-rows-153.md > spike/3310/rows.tsv` |
| `ref-bench-rows-153.md` | main's reference bench rows: `ledger::bench_rows` on `examples/sentinel-01-minimal.json`. Byte-identical to the sha that `ledger_tier1.rs` pins (`01d6d8e5…21af`) | `AET_LEDGER_DUMP` on `the_reference_s_bench_rows_are_pinned`, in `build-elfs.sh` |
| `ref-bench-rows-120.md` | `AET-WO-4230`'s 120, copied from `~/.cache/aet-4230/c2/bench-rows-reference.md` (2026-11-16 07:00, round 1) | copied |
| `build-elfs.sh` | builds main's CLI, both ELFs from `main`, and the 153 rows, in the pinned image | see its header |
| `SHA256SUMS` | every ELF and input named here | `sha256sum` |

`build-elfs.sh` ran at `main` `08317d6b`, in `container/IMAGE` (`aethelgard-tools@sha256:5072d92f…ea38`), under `~/bin/capped-run --mem 12G`.

## What was measured

**The 120 are a subset of main's 153.** Joined on register and field, address, mask and expected value:
- 120 match, 0 differ;
- 33 rows are main's alone, `RCC.CR (D2CKRDY)` expected `0x00008000` among them.

So one ELF serves every row: main's `sentinel-01-minimal.elf` (`6c08709b…aea8`). Each `REF-` row is tagged `in120` yes or no. No sheet carries a sha for this ELF, so it is checked against none.

**3304's ELF from `main` differs from the sheet's** (WO flag-and-stop 3):

| | sha256 |
|---|---|
| The sheet (`AET-WO-3304.bench.md` §1), and the held `~/.cache/aet-3304/bench/sentinel-02-bench.elf` | `375fd31a…9c02` |
| main's build | `1c1c5f26…ed69` |
| The sheet's input, `examples/sentinel-02-bench.json` | `25597b3d…c4c3` |
| That file on main | `b9df9644…5eb4` |

The kit flashes the held ELF, which every 3304 prediction was written for. Main's build is recorded here and never run. This is posted to the architect, 2026-12-24T19:05Z.

## The kinds

- **judge:** `(raw & mask)` against `expected`.
- **record:** the sheet predicts nothing on silicon: U5's values (floating PA6), and `DBGMCU_IDC`. The kit prints the raw word and never a verdict of agree.
- **Precondition `bor-unprogrammed`:** 3304's brown-out word predicts `BOR_LEV` 00, the part as delivered. **Precondition `bor-programmed`:** `REF-`'s `FLASH.OPTSR_CUR (BOR_LEV)` predicts `11`, after `bench/aet/bor.sh`.

  So run 3304 before `bor.sh`, and the BOR_LEV row after it.

## Left out, and why

| Sheet row | Why it is not in the kit |
|---|---|
| 3304 B0, B3, B4 | the meter, the pull-ups and the wiring: hands |
| 3304 B5, B6, "the records, wired", `CR2`/`TXDR` after the capture | need the sensors wired and the analyzer |
| 3304 B1's `--verify` result, version, chip | not rows: `run.sh` prints them in its header |
| 3302 B0, B3–B6, B8's scope | hands, wiring or scope |
| 3302 B1, B2, B7, B8 | already run, 2026-11-16 (the sheet's results) |
| 3302 "Still to run": `D2CKRDY` after reset | is `REF-` `RCC.CR (D2CKRDY)` |
| 3302 "Still to run": `BOR_LEV` by `FAB-NOTES` | `bench/aet/bor.sh`, not a row |

## One reading, listed rather than guessed

In 3304's "records, nothing wired", U5 configure 1–3 predicts `0x22020000` / `0` each. Its source cell says "twin, as above; silicon, as above", and "as above" for silicon is U5 identity's floating MISO. The kit judges the value `0` anyway, for this reason:
- A configure step is a write that reads back no byte. In the generated firmware the buffer is `[0u8; 0]`, so the value folds to 0 on OK. RXP and EOT also record 0.
- So the value is 0 whatever PA6 floats to.
- The source is main's generated `sentinel-02-bench` (`firmware/src/main.rs`, the `buf3`–`buf5` transfers). That the held ELF's source has the same shape is inferred from the sheet's twin column (`0` each, S1), not read.

U5 identity's and U5 data's values do read MISO, so they are record rows.

## The TXTF fix's ELF and rows (F19, ruled 2026-12-24T21:30Z)

| File | What | Made by |
|---|---|---|
| `TXTFC-PREDICTIONS.md` | the 12 rows for the fix's ELF, and why; committed before the ELF was built | written |
| `build-txtfc.sh` | this branch's CLI, then `examples/sentinel-02-bench.json` generated and built as `sentinel-02-bench-txtfc.elf` (`39e38946…2268`) | the pinned image, `~/bin/capped-run --mem 12G` |
| `prove-txtfc.sh`, `prove-txtfc.log` | the SPI transfer harness proved on the fix's crate, and on two mutants of the driver's IFCR word (`0x08`, `0x38`); the fix passes and both fail | the pinned image, `~/bin/capped-run --mem 20G` |
| `rebind-mutants.sh`, `rebind-mutants.log` | F25: one mutant per guard the firmware re-bind adds (F1–F5), each against the cli's rebind unit tests; all killed |
| `mutants-review.txt` | F28 and the review's renames: bor.sh's B18 (updated), B19, B20, run.sh's R16, R17 (the BOOT entries), and ORIG, the pre-review bor.sh, reproducing the review's finding; all killed |

`collect.sh` cuts `TXTFC-PREDICTIONS.md`'s table after every other row, so the 202 rows before it are byte-identical (`head -n 203` of the new `rows.tsv` against the old, by `cmp`).

The fix's generated tree differs from `build-elfs.sh`'s `sentinel-02-bench` (main, pre-fix, `1c1c5f26…`) by the IFCR word and the harness's assertion alone (`diff -r`). It is the held ELF's spec in name only: the held spec, `25597b3d…`, is in none of main's history (F3, FEEDBACK F22).
