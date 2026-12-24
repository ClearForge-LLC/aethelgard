# The Nucleo bench's no-hands rows (AET-WO-3310)

A kit for the NUCLEO-H753ZI on the bench machine. It flashes, resets, reads, and prints one result line per row in the sheets' result format. Every verdict is **agree**, **disagree** or **unclear**, and none is a guess toward agree. A row the sheet does not predict prints **record**. Nothing needs a tty or a hand.

| File | What |
|---|---|
| `run.sh` | the rows: `--all-unattended`, `ROW...` or `--list` |
| `bor.sh` | programs `BOR_LEV` to 11 by `FAB-NOTES`' procedure, guarded; once only, unless `--again` |
| `rows.tsv` | 202 rows, cut from the sheets (`spike/3310/README.md` says how). Columns: id, ELF, source line, register, address, mask, expected, kind, precondition, in-120, the sheet's words |
| `SHA256SUMS` | the two ELFs; `run.sh` refuses one that differs |
| `elf/` | the ELFs (in the delivered kit; not in the repository) |
| `probe.sh` | the `probe-rs` calls both scripts share |
| `selftest.sh`, `twin/` | the self-test against the twin on Furnace (`twin/probe-rs` stands in for `probe-rs` there) |

## Run it, in this order

```
cd ~/aet-bench-kit && (cd elf && sha256sum -c ../SHA256SUMS)
./run.sh --all-unattended      # 3304 B1/B2 (49 rows), then the reference's 153 ledger rows
./bor.sh                       # BOR_LEV 00 -> 11; prints OPTSR_CUR before and after
./run.sh REF-152               # the reference's BOR_LEV row, judged now that bor.sh has run
```

- **Run 3304's rows before `bor.sh`.** 3304's brown-out word predicts the part as delivered (`BOR_LEV` 00). The reference's `BOR_LEV` row predicts 11. Each is `unclear` on the wrong side of `bor.sh` (`bor.done` records that it ran).
- **Keep `bor.done` when the kit is copied again.** It is the only record that the part's option bytes changed. A fresh copy without it would judge 3304's brown-out word against a programmed part, and would hold REF-152 as `unclear`. It would also let `bor.sh` run a second time.
- **Nothing wired.** 3304 B2 predicts PB5–PB7, PA5, PA6 and PD14 with no breakout and no pull-up. The analyzer may stay connected.
- **If `bor.sh` refuses with "still locked" after the keys,** the part has seen a wrong option key, or the unlock twice, since its last reset. RM0433 §4.5.1 and §4.9.7 hold `OPTCR` locked until a reset in that case. Nothing was written, and no `bor.done` was left. Run `probe-rs reset --chip STM32H753ZITx`, then `./bor.sh`.
- **Exit status:** `run.sh` exits 0 only when every judged row agrees, and 1 otherwise, which is expected: the full run includes the `BOR_LEV` row before `bor.sh`. For `bor.sh`'s exit codes, see its header.
- **Results:** `results-<UTC>.md` and `bor-<UTC>.log`, beside the scripts. Send those back.

## What each run does

`run.sh` checks the ELF's sha256, then flashes. It uses `download --verify` if this `probe-rs`'s help offers it, else `download` then `verify`; the header says which. It then resets, waits 3 s (`BENCH_SETTLE`), and reads each address once.

**How rows are gated:**
- An ELF's rows are judged only once its boot word, at `0x20000000`, reads `BOOT_MAGIC` `0x2100b007`. Otherwise they are `unclear`, with the raw word still printed.
- Both ELFs are gated this way, the reference's included, though no row of its own names the boot word (`run.sh`'s `BOOT`). Kits before `KIT-COMMIT` of this fix judged the reference's rows ungated.
- 3304's own boot-word row (B2-01) is judged whatever it reads.

**Environment:**
- `PROBE_RS`: the binary. If it is not on `PATH`, the scripts fall back to `~/.local/bin/probe-rs`.
- `PROBE_RS_CHIP`: the chip, default `STM32H753ZITx`.
- `PROBE_RS_PROBE`: passes through to `probe-rs`.

**One unit:** `run.sh 3304-B2-03` flashes that row's ELF and judges that row alone.
