# AET-WO-3310 (4): the 20 rows the twin disagrees with, each one its sheet says the twin cannot tell

`twin-all-unattended.md` is `run.sh --all-unattended` against the twin's stand-in (`bench/aet/twin/probe-rs`), in the
pinned image. Its counts: 195 agree, 20 disagree, 10 record, 1 unclear.
- These are the 15 below, then the TXTF fix's control (`CONTROL-PREDICTIONS.md`), which adds 5.
- The control's 5 are RXP on configure 1, 2, 3 and data, and TXTF set at halt. On the twin they read OK and TXTF clear, because Renode tags TXTF and TXTFC (`STM32H7_SPI.cs` L232, L258). Its predictions file says so.
- The fix's 12 rows add no disagreement: on the twin, every U5 transfer ends OK either way.
- Before the fix's two ELFs, the counts were 182 agree, 15 disagree, 4 record, 1 unclear.
- The unclear row is REF-152, `BOR_LEV` before `bor.sh`.
- The twin is the self-test's harness, not a judge. Silicon judges these rows.
- Each disagreement below is a row its own sheet already marks as one the twin cannot tell. None is a kit fault: each verdict follows from its raw word, a self-test check.

| Row | Twin read | Expected | Why the twin cannot tell, in the sheet's words |
|---|---|---|---|
| 3304-B2-24 RCC.D2CCIP1R `SPI123SEL` | `0x00000000` | `0x00004000` | 3304 L135: "The twin's boot judge reads none of these registers" (source: rule). The judge's own list has `RCC.D2CCIP1R.SPI123SEL` as a tag that reads 0 (`aethelgard-twin` `boot.rs` L1165-1181) |
| 3304-B2-25 SPI1.CR1 | `0x00000000` | `0x00001000` | as B2-24 (3304 L135) |
| 3304-B2-26 SPI1.CFG1 | `0x00000007` | `0x40000007` | as B2-24 |
| 3304-B2-27 SPI1.CFG2 | `0x00400000` | `0x84400000` | as B2-24 |
| 3304-B2-OT GPIOB.OTYPER | `0x00000000` | `0x000000c0` | 3304 L150, L152: "Not stored by the twin (its `unobservable` list) … Renode stores no `OTYPER`" |
| 3304-B2-TI I2C1.TIMINGR | `0x00000000` | `0x10c7123c` | 3304 L150, L155: not stored by the twin; "Generator, read back" |
| 3304-B2-U7I.S, U7I.V, U7C.S, U7D.S, U7D.V2 | `0x22020000`, `0x00000050`, `0x22020000`, `0x22020000`, `0x1940f362` | TXIS `0x22020001`, `0`, TXIS, TXIS, `0` | Predicted for nothing wired (3304 L174-178), which the twin renders only in S2's `unwired-47k` and `sda-held-low`. The stand-in boots S1's platform, which has U7's model fitted, so it reads S1's wired records exactly (3304 L458-462: identity `0x50`, data `0x1940f362`) |
| REF-045 GPIOB.OTYPER `OT6` | `0x00000000` | `0x00000040` | ledger (`ref-bench-rows-153.md` L47): "the model stores or acts on none of it" |
| REF-046 GPIOB.OTYPER `OT7` | `0x00000000` | `0x00000080` | ledger L48: the same |
| REF-140 USART1.CR1 `FIFOEN` | `0x00000000` | `0x20000000` | ledger L142: the same; `boot.rs` L995 lists `CR1.FIFOEN` as unobservable |
| REF-151 RCC.CR `D2CKRDY` | `0x00000000` | `0x00008000` | ledger L153: the same |

`U7D.V1` agrees only because the wired S1 record and the unwired prediction are both `0`.
