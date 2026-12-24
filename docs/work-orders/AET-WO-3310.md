# AET-WO-3310 — The Nucleo bench, unattended: the rows that need no hands, run on silicon from a remote shell

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** `main` `6a74c0de`.
**Branch:** `wo/aet-3310-unattended-bench`.
**Author:** Claude (architect) · **Builder:** strong tier, with a full adversarial pass on the scripts.
**Phase:** P3's bench clause (`3302`, `3304`), which is still open. Written and ordered 2026-12-24.
**The owner's rule** (Scotty, 2026-12-24): only what physically needs his hands waits for him. He approved the flash erases, and the Nucleo is plugged into his bench machine `t9o777` for this.

**Why now.** The reviews' most repeated ask is that silicon confirms what the twin predicts. These rows are written, predicted, and never run:
- **`AET-WO-3304.bench.md` B1 and B2:** flash the generated firmware, then read the register image and records with nothing wired. Every result column is blank.
- **`AET-WO-3302.bench.md` "Still to run" (from `4230`'s ruling):**
  - `D2CKRDY` after reset;
  - `BOR_LEV` programmed by `FAB-NOTES`' procedure;
  - the 120 ledger bench rows that `4230` generates.

**The bench, as it stands on 2026-12-24 at about 18:50Z** (checked by the architect, read-only):
- NUCLEO-H753ZI on `t9o777`, with its STLINK-V3, `0483:374e:003C00273335511133383531`;
- `probe-rs` 0.32.0 (`48f5e4d`) at `~/.local/bin/probe-rs` for user `claude`;
- `probe-rs read --chip STM32H753ZITx b32 0x5C001000 1` gives `20036450` (rev V, as at first silicon);
- the VCP `/dev/ttyACM0` is readable and writable by `claude`.
- **Builders don't reach `t9o777`.** The architect copies a kit there from Furnace and runs it. So everything here is a **kit**: scripts and ELFs plus expected values. **You do not run silicon yourself.**

> **What this is.**
> - **(1) Collect first:**
>   - every no-hands row from the two bench sheets, with its prediction exactly as written (**never edit a prediction**);
>   - the 120 rows from `4230`'s reference. They're at `~/.cache/aet-4230/c2/bench-rows-reference.md` on Furnace. If they're missing, regenerate them from `main` the way `4230` did, and say how;
>   - which ELF each row needs, built from `main` in the pinned image, with its sha256 checked against the sheet's.
>
>   Commit the table to `spike/3310/` before any script.
> - **(2) Build the kit:** `bench/aet/` in the repo (and `/home/forge/aet-bench-kit/` on Furnace for delivery).
>   - **`run.sh <row|--all-unattended>`** flashes (with `--verify` if 0.32.0 offers it; check its `--help` from the architect's capture, never from memory), runs, halts and reads.
>   - It prints one result line per row, in the sheet's result format, with the verdict **agree / disagree / unclear**. It never guesses toward agree.
>   - It must not need a tty.
> - **(3) BOR_LEV gets its own guarded script.** Option bytes persist, and a wrong word can lock the part:
>   - read `FLASH_OPTSR_CUR`, and **refuse unless RDP reads `0xAA` (level 0)**;
>   - change **only** the BOR_LEV bits, by read-modify-write of the word as read (`4230` Q-J), and start the option change;
>   - read back `OPTSR_CUR` and print both words;
>   - refuse to run twice without `--again`.
>
>   **Dry-run it in the twin first** (the Renode flash model's option-byte path), and include that log.
> - **(4) Self-test:** every script path runs against the twin on Furnace, with no silicon.
>
> It is NOT a change to any prediction, any engine code, or a committed output. Results are filled into the bench sheets by a later docs PR, after the architect runs the kit.

## Fences

- **Fence:** `bench/aet/`, `spike/3310/`, `docs/work-orders/AET-WO-3310*`.
- **Not:** the bench sheets' predictions, `crates/`, `fab/`, `examples/` or `ci/expect`.
- **No new dependency** beyond bash and probe-rs.

## Deliverable and deadline

- **`/home/forge/aet-bench-kit/`** with B1, B2, D2CKRDY and the 120 rows ready by about **01:00Z**. BOR_LEV can follow.
- **One PR,** docs plus scripts.
- **`AET-WO-3310.FEEDBACK.md`**, listing which rows were left out and why.

## Flag-and-stop conditions

- A row whose prediction is ambiguous about what silicon should read. List it; don't guess.
- BOR_LEV's dry run in the twin disagrees with the procedure. Stop before shipping that script.
- An ELF whose sha256 differs from the sheet's.
