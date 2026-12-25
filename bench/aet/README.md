# The Nucleo bench's no-hands rows (AET-WO-3310, second kit AET-WO-3311)

A kit for the NUCLEO-H753ZI on the bench machine. It flashes, resets, reads, and prints one result line per row in the sheets' result format. Every verdict is **agree**, **disagree** or **unclear**, and none is a guess toward agree. A row the sheet does not predict prints **record**. Nothing needs a tty or a hand.

| File | What |
|---|---|
| `run.sh` | the rows: `--all-unattended`, `ROW...` or `--list` |
| `bor.sh` | programs `BOR_LEV` to 11 by `FAB-NOTES`' procedure, guarded; once only, unless `--again` |
| `rows.tsv` | 3310's 226 rows, cut from the sheets (`spike/3310/README.md` says how), then `spike/3311/collect.sh`'s: the package ELF's 225, and main's builds of `sentinel-01-minimal` (`MIN-`, 153) and `sentinel-02-bench` (`S02-`, 139). Columns: id, ELF, source line, register, address, mask, expected, kind, precondition, in-120, the sheet's words (a B2 row's open `BI:` or `BI-r:`) |
| `rank.tsv` | each ledger row's rank, R1-R3 (`spike/3311/RANK.md`); `run.sh` flashes each ELF once, the ELFs by their highest-ranked row, and reads each ELF's rows R1 first; each result line carries its rank |
| `SHA256SUMS` | the four ELFs built for 3304 and 3310, and main's `sentinel-01-minimal-main.elf` (main's `sentinel-02-bench` is the `-txtfc` file's bytes); `run.sh` refuses one that differs |
| `MANIFEST.json`, `manifest.sh` | the package's manifest, copied from `fab/sentinel-01-bench/package/` at delivery (never committed here), and its reader: the only sha256 of `sentinel-01-bench.elf` the kit holds |
| `elf/` | the ELFs (in the delivered kit; not in the repository) |
| `probe.sh` | the `probe-rs` calls both scripts share |
| `selftest.sh`, `twin/` | the self-test against the twin on Furnace (`twin/probe-rs` stands in for `probe-rs` there) |

## Run it, in this order

```
cd ~/aet-bench-kit && (cd elf && sha256sum -c ../SHA256SUMS)
./run.sh --all-unattended      # six ELFs, each once, in rank order; bor.done says BOR_LEV is 11
```

**This part's `BOR_LEV` is programmed** (`bor.done`, from the 2026-12-24 sitting). Rows predicting 11 are judged; 3304's brown-out word (00) reads `unclear`, and a ledger row predicting 00 is `record`. Do not run `bor.sh` again.

**The pin preconditions** of the package ELF on this Nucleo are in `AET-WO-3311.FEEDBACK.md` (PA7 on the PHY's `CRS_DV`, PA9 on `USB_FS_VBUS`): the sitting's approval names them.

The first kit's run order, for the record:

```
./run.sh --all-unattended      # 3304 B1/B2 (49), the reference's 153, the TXTF fix's 12, its control's 12
./bor.sh                       # BOR_LEV 00 -> 11; prints OPTSR_CUR before and after
./run.sh REF-152               # the reference's BOR_LEV row, judged now that bor.sh has run
```

**Once `bor.sh` has run** (keep `bor.done`), only the TXTF fix's rows and its control's need running: `./run.sh $(./run.sh --list | grep '^3310-')`. Or run `./run.sh --all-unattended` again: 3304-B2-02 then reads `unclear`, as designed.

**The TXTF fix's ELF** (`sentinel-02-bench-txtfc.elf`, rows `3310-T-*`) is built from this branch, where the generated SPI driver closes each transfer with `IFCR <- EOTC | TXTFC` (AET-WO-3310 F19). Its predictions are in `spike/3310/TXTFC-PREDICTIONS.md`: every U5 status OK, and TXTF clear in `SPI1.SR` at halt.

**Its control** (`sentinel-02-bench-main.elf`, rows `3310-C-*`) is main's build of the same spec, without the fix. Its predictions are in `spike/3310/CONTROL-PREDICTIONS.md`: RXP from configure 1 through data, and TXTF set at halt, as the held ELF showed.

The held ELF and its rows are unchanged.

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
- Every ELF is gated this way, the reference's included, though no row of its own names the boot word (`run.sh`'s `BOOT`). Kits before `KIT-COMMIT` of this fix judged the reference's rows ungated.
- 3304's own boot-word row (B2-01) is judged whatever it reads.

**Environment:**
- `PROBE_RS`: the binary. If it is not on `PATH`, the scripts fall back to `~/.local/bin/probe-rs`.
- `PROBE_RS_CHIP`: the chip, default `STM32H753ZITx`.
- `PROBE_RS_PROBE`: passes through to `probe-rs`.

**One unit:** `run.sh 3304-B2-03` flashes that row's ELF and judges that row alone.

## What the twin cannot show

- **`OPTLOCK`:** Renode 1.17.0's `FLASH_OPTCR.OPTLOCK` takes a write of 1 only after a read since reset has shown it 0 (`STM32H7_FlashController.cs` L86–94: its `valueProviderCallback` refreshes the stored bit, and `changeCallback` fires only on a change; AET-WO-3310 F6). On silicon the bit is plain read/set (RM0433 §4.9.7). `twin/probe-rs` replays FLASH-block reads for that reason. A twin test of any option-byte change that relocks without such a read sees the lock stay open, which silicon does not.
