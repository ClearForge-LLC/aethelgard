# AET-WO-2316 STOP: no setting makes lock-step re-runs stable on today's Renode pin

**The stop:** WO §8, "two runs differ under every setting tried". Ruled at 15:10Z: "If S3′ doesn't close, stop: the WO's record goes up for the owner's ruling on `INV-04`." The table is RESULTS.

## 1. What was found

- **The divergence is a two-way branch at one instant, not drift.**
  - Every one of the 18 runs, under every setting, is one of two traces to 10 s, byte for byte.
  - They split at event 19,900, a DShot transfer end, at 8,137,749,890 ns or 8,137,748,419 ns (1,471 ns apart).
  - Before that, the firmware's SPI2 reconfiguration lands at 8.133838510 s or 8.133842920 s (4.41 µs apart), in Renode's own log.
  - These are 2315's F1 and F1b instants exactly. The `1427ae02` class is a byte prefix of F1b; the `cd94775a` class is F1's to 9.63 s, where F1's input changes (`out/compare.txt`).
- **Divergence by setting.** Replay (`replay_ok`) was true in every run.

| setting | runs | `cd94775a` | `1427ae02` | replay |
|---|---|---|---|---|
| base (today's settings) | 11 | 7 | 4 | 11 of 11 |
| S1, serial execution (read back `True`) | 3, stopped at the first differing run | 1 | 2 | 3 of 3 |
| S2, fixed 100 MIPS | in effect in the base | — | — | — |
| S3′, Renode on one host core (affinity read back) | 3, stopped likewise | 2 | 1 | 3 of 3 |
| S4, the next Renode pin | not run (ruled 15:10Z) | — | — | — |
| the 25 s run (base) | 1 | — | 1 (F1b's whole trace, `76be2bdd`) | 1 of 1 |

- **The branch is close to even:** 10 against 8 over 2316's 18 runs, and 11 against 12 with 2315's five. It is not the 1-in-5 that 2315's sample suggested.
- **The baseline had power** (amendment: "STOP states the no-op chance from the measured p"). With p = 4/11 = 0.36, a setting that changed nothing would give 11 identical runs with probability (1 − p)^10 = 0.011. Counting both branches, the chance that all 11 land on one branch is 0.007. A close here would have meant something.
- **Not the host-thread warnings:** `Thread has been woken up` falls at different instants in runs of the same class, two runs on one branch had none, and none falls within 10 ms of the split.
- **Not the settings Renode offers:**
  - serial execution changes no byte of either branch;
  - one host core for all of Renode's threads changes none either;
  - the CPU is already at a fixed 100 MIPS.
  - What chooses the branch is not identified.
- **What differs between the branches to 10 s:**
  - DShot timing (every transfer after 8.137 s shifts by 1,471 ns) and the telemetry bytes (`usart1.bin` from byte 9,181).
  - ExecutedInstructions: 338,484,186 against 338,462,660.
  - **Not the body:** `state.tsv` is identical in both, and to F1's and F1b's, through 10 s. The motors are still at zero there (`m1` 0 µV at the split; lift-off is at 12.01 s).

## 2. The question for the owner (`INV-04`)

**Does a lock-step flight verdict need re-run stability, or is replay from the run's own trace enough?**
- `INV-04`'s text is replay from the run's own trace (`docs/northstar.md:92`).
- Replay held in all 18 runs here, and in every 2315 run.
- Re-run stability does not hold, under any setting this pin offers.

**One measurement is missing for that ruling.** No run on the `cd94775a` branch has flown `flight25b` to 25 s. F1 took that branch but had another input after 9.63 s. Every 25 s flight of this input (F1b, F2b, grow) took the other branch. So whether the two branches give the same flight outcome (lift-off, hover band, touch-down, disarm) is still not measured.
- 2315 STOP §8 sent it to C0. C0's runs, at 10 s, end before the motors start.
- **Proposed, not run:** 25 s runs of the base until one lands on `cd94775a`, at about 1,400 s lock-held each. The branch is close to even, so one or two runs is expected, about 25–50 min in all.
- Its outcome against F1b's envelope (`spike/2315/RESULTS.md`, F1b) would show whether an outcome gate (2315 STOP §8) passes both branches.

## 3. What C1 inherits

- **No setting to state.** C1's determinism stop ("two runs, one trace", `spike/2315/STOP.md` §5) would fire on about half its runs on this pin, whatever setting C1 chose.
- **If the owner rules that replay is enough:**
  - C1 gates on replay of each run's own trace plus an outcome envelope, as 2315 STOP §8 proposed;
  - the `cd94775a` 25 s run in §2 is the check that the envelope holds on both branches.
- **If re-run stability is required:** it needs a change below the settings, which is a later work order:
  - a Renode pin that removes the branch (S4, not run here, and a Tviburi re-bind if it lands, `container/check-tviburi.sh:20`);
  - or the in-Renode route (`spike/2315/STOP.md` §2).
- **Row 1461:** still open. No setting gave identical traces, and the CLI's `not_rerun_stable` list stays as it is; only a build removes it.
- **F-GROW:** still open. Wall per virtual second rises 2.9× over 25 s at flat load (RESULTS P3.8).
