# AET-WO-5103 FEEDBACK: the STM32F405 spike

Builder `aet1325`, 2026-12-26. Branch `wo/aet-5103-f405-spike`, base `main` `10f9e72e`. A measurement that stops. The PR carries records only (`spike/5103/` and this file).

## The answer

**The finding the spike was for: three gates accept an F405 and answer with H7 facts.**
- **`solve`:** needs only the pin-table arm. Its topology is byte-identical to the H7's apart from `mcu`: the clock, VOS, supply, UART BRR, SPI kernel, I2C `TIMINGR` and output speeds are all the H7's.
- **`emit`:** once its one `matches!` is widened, it draws the H7's symbol and footprint and wires the F405's pin positions onto the H7's pads.
- **`generate`:** once the speed table's part matches, it writes the H7's firmware and the H7's Renode platform, byte-identical apart from the specification's hash.

**What refuses, and where.** `validate` refuses by name, but at data (`PowerPartUnknown`), not at the family. Only 4 places fail to compile for a second `Family` variant. The silent places outnumber them: `TABLE.md` has 33 places in all, 28 in `5101`'s baseline and 5 new. Of those, 9 are R, all in M2, M3 and M4.

`RESULTS.md` has every gate's answer, `CITATIONS.md` the F405 facts in the owner's DS8626 Rev 12 and RM0090 Rev 23, `TABLE.md` the places, `TWIN.md` the twin, and `PREDICTIONS.md` the predictions, written first (`019a90b3`) and scored.

## Findings

- **F1. `solve` answers an F405 with the H7's whole clock** · M2, `TABLE.md` rows 13–22 · measured · No clock, VOS or supply code takes a family. `SolvedClock` is H7-shaped and serialised into every topology, so an F4 clock is a schema change (`INV-08`), not a table. This is the largest piece of a real F4 arm (R).
- **F2. `emit` wires an F405's pins to an H7 footprint's pads** · `schematic.rs:811` `MCU`, `pcb.rs:4460` · measured with the `matches!` widened (probe B7) · The MCU's symbol and footprint are constants. The power-parts row's `symbol` and `footprint` are not read for the MCU. With the gate widened, `CONSOLE_TX` (PA9, the F405's position 42) lands on the H7's pad 42 (PA6), and pad 101 (the H7's PA9) is left unconnected. So the one-line widening a real F4 arm would start with produces a wrong board with no refusal. **Neither audit lists the constant.**
- **F3. The power-parts table holds one MCU by construction** · `power_parts.rs:3247` · measured · A second MCU row is refused as "more than one `mcu` row". Its readers already look up by part, so lifting the rule is A. **Neither audit lists it.**
- **F4. The pin-table loader is H7-pinned three ways** · `svd-hal/lib.rs:26-31`, `:190` and `:269` · measured · The loader is pinned by its file-name and sha256 constants, by `parse`'s `RefName` check against `PART`, and by `part: PART.into()`. Under the first, the F405's file is refused as "vendored file `STM32H753ZITx.xml` has sha256 3e96…", which is the wrong name. That arrives as an exit 70 from `solve`, with no refusal kind. `:269` would label any table the H7's. **It is a new place.**
- **F5. `solve` and `generate` disagree on the output-speed table** · `ir/speeds.rs:340` against `svd-hal/board.rs:1937` · measured · `generate` refuses a table whose `mcu` is not the pin table's part. `solve` never compares them, so it solves `pin_speeds` from the H7's DS12117 for any part.
- **F6. The witness ledger's refusal misnames its cause** · `cli/main.rs:4113` · measured · Every `pin_table` error, a hash mismatch included, reads as "the part has no pin table".
- **F7. The `unwrap_or(Family::H7)` defaults** (`solve.rs:53`, `:64`, `offboard.rs:401`) are not reached by an F405 once `of` knows it. They still solve any unknown part as the H7. That is M2's stated plan, recorded and not re-measured.
- **F8. The twin: not run, the lock was held.** This is **the open item** · `TWIN.md` · read statically.
  - The engine's run path cannot boot an F405 on Renode's F4 platform: `simulate --firmware` requires the emitted platform, and that is `stm32h753.repl` for any part.
  - The twin's GPIO guard refuses the F405 by name (`guard.rs:239`).
  - Tviburi has no F4 restate files.
  - The boot job (`twin.sh`) stays queued. By the 20:12Z ruling it runs in the new week, as its own short PR or on this branch before it merges.

## The proposal: the first F4 work order

**"Every gate refuses a part it cannot model."** No F4 facts, no model, and all A.
1. **The refusals:**
   - each `unwrap_or(Family::H7)` becomes a refusal;
   - each place that lied gets a per-family arm that refuses by name: the clock, VOS and supply solve, `synthesize_timingr`, `solve_brr`'s kernel, SPI's kernel, `speeds` in `solve`, the firmware generator and the platform emitter;
   - `emit`'s MCU symbol and footprint are read from the row (F2).
2. **The single-MCU rule lifted** (F3), and the loader keyed per part (F4).
3. **The test:** a throwaway `Family` variant like this probe's must get a named refusal from every gate, and never an accept. `RESULTS.md`'s table is its expected answer, with every "accepted" turned to "refused by name".

**The data and M2's F4 clock follow as their own work orders,** in `TABLE.md`'s order. The F4 clock is the `INV-08` schema change (R), and it wants its own ruling.

## Gates

- **The hash list:** `git diff --name-only origin/main...HEAD` lists only `spike/5103/` and this file. Nothing committed moved.
- **The local gate:** `ci/prepush.sh` was not run. It needs the suite lock, which another builder's prepush held all session, and this diff touches no code, test or `ci/` file. The route guard and test-route pass. `ci/route.sh classify` calls the diff code (its records are not on the docs-only list), so CI runs in full.
- **No crate code merges.** The probe is `spike/5103/probe.patch`, against `10f9e72e`. ST's two pin data files are not committed (ruled 22:05Z): `CITATIONS.md` cites each by repository, commit, path and sha256. To re-apply the patch, fetch them to `crates/aethelgard-svd-hal/data/st-open-pin-data/`, where its `include_bytes!` expects them.
- **The adversarial pass** (targeted, at the probe's own honesty):
  - each arm is labelled honest or copied in `RESULTS.md`;
  - every lie above was checked against an F405 fact read from the F405's own files or datasheet, not against the H7's;
  - every accepted gate was re-run with main's binary, which refuses at `PowerPartUnknown`. So nothing on main lies today. Each lie needs only the arms and data rows a builder adding an F4 would add first (the pin table, an MCU row), and no change to the code that lies.
- **Reduction pass (diff):** nothing to remove. Records only.

## Cost

- **Wall time:** the kickoff was read at 17:22Z, and the records were ready at about 20:15Z.
  - **Measuring:** about 30 minutes for the probe, on host `cargo check`/`build` (14–31 s each, load about 10).
  - **The other 2½ hours:** the table, the citations against the owner's documents, and waiting.
- **The suite lock:** under 1 minute held. The twin's job was queued from 17:33Z. It got the lock once, at 20:26Z, and failed on its network flag before running anything. It was re-queued and was still waiting at push time (`TWIN.md`).
- **Disk:**
  - `/scratch/forge/aet-5103-target`: the probe's and main's debug targets;
  - `/scratch/forge/aet-5103-runs`: the gate outputs;
  - `/scratch/forge/aet-5103-probe`: the probe worktree.

  All three are kept until the twin runs.
