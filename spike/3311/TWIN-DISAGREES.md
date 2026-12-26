# AET-WO-3311: the twin's run of the second kit, and the rows it cannot tell

`twin/all.md` is `run.sh --all-unattended` against the twin's stand-in (`bench/aet/twin/probe-rs`), in the pinned
image (main's `7db85923…`, after #530), at `8811ef78` (`twin/COMMAND`, `twin/HEAD`). The run at `a93ec3f1` in the old image `5072d92f…` gave the same counts, mutant table and self-test log, all but a pid and the timestamps. The self-test ran 76 cases: 76 ok, 0 FAIL (`twin/selftest.log`).
The 17 kit mutants were all killed (`twin/mutants.txt`).

- **The old 226 rows** (REF, 3304, 3310): every row reads the same raw word and gets the same verdict as 3310's
  record (`spike/3310/twin-all-unattended.md`), compared row by row. Counts: 195 agree, 20 disagree, 10 record, 1 unclear
  (`spike/3310/TWIN-DISAGREES.md` explains each).
- **PKG, 225 rows:** 203 agree, 14 disagree, 6 record, 2 unclear (`twin/all.pkg-counts`).
- **MIN, 153 rows:** 148 agree, 4 disagree, 1 unclear. **S02, 139 rows:** 135 agree, 3 disagree, 1 record.
- The twin is the self-test's harness, not a judge: silicon judges these rows. Every disagreement below is a row whose
  own source says the twin does not store or act on the field, and each verdict follows from its raw word.

| Rows | Twin read | Expected | Why the twin cannot tell, in the row's source |
|---|---|---|---|
| PKG-L-046, 047, 050, 051; MIN-045, 046; S02-046, 047 (GPIOB.OTYPER) | `0` | the OT bit | ledger: "the model stores or acts on none of it" (Renode stores no `OTYPER`) |
| PKG-L-165, MIN-151, S02-137 (RCC.CR `D2CKRDY`) | `0x00000025` | `0x00008000` | ledger: the same |
| PKG-L-154, MIN-140 (USART1.CR1 `FIFOEN`) | `0x0000000d` | `0x20000000` | ledger: the same |
| PKG-B2-27 (RCC.D2CCIP1R), 40, 41, 42 (SPI1.CR1, CFG1, CFG2) | the model's word | the firmware's | BENCH.md B2: source **rule** (`independent-rule`, the twin does not store it) |
| PKG-B2-35, 38 (I2C1/I2C2.TIMINGR) | `0` | the generator's word | BENCH.md B2: **generator, read back**; not stored by the twin |
| PKG-B2-30 (GPIOB.OTYPER), PKG-B2-43 (RCC.CR) | `0`, `0x00000025` | `0x00000cc0`, `0x00008000` | BENCH.md B2: **not predicted** (no model reacts); B2-43 differs only in `D2CKRDY` |

**Unclear:** PKG-L-166, PKG-W1 and MIN-152 are `BOR_LEV` before `bor.sh` (the twin's option bytes are unprogrammed), as
REF-152. **Record:** S02-138 is `BOR_LEV` on the bor-programmed Nucleo (ruled 10:00Z).

`twin/disagreements.tsv` lists all 46 disagreeing or unclear rows of the run, the old ones included.
