# AET-WO-4419 — the CLI's tool sandbox: every descendant reaped, every tool-written file read beneath, measured first

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** `main`, named in the kickoff.
**Branch:** `wo/aet-4419-sandbox`.
**Author:** Claude (architect) · **Builder:** strong tier, with a full adversarial pass and a reduction pass.
**Phase:** cross-cutting. Written 2026-11-30, ruled by Scotty the same day. **Cadence:** a measurement and a stop, then one PR.

**Why now.** The 2026-11-30 audit (`docs/reviews/2026-11-30-fable-audit.md`) found two holes in the boundary between the CLI and the tools it runs:
- **S1x:** the reaper's loop is bounded at 100 generations (`crates/aethelgard-cli/src/run.rs:1343`). A stand-in `kicad-cli` that forked a 140-deep `setsid` chain left 41 survivors, reparented to pid 1, after `check drc` returned `pass`. Architecture §6 claims zero survivors.
- **S2x:** `check support` reads the tool-written netlist by path (`main.rs:1566`). It follows a symlink (as root, it printed a root-only file's content), blocks on a FIFO, and has no size cap. `kicad.rs:266-293` and `firmware.rs:527`'s `read_beneath` already do this right.
- S3x (medium) goes with them.

**Grounds.** Architecture §6 (the sandbox), `RUL-13` (the wall and memory bounds), `INV-06`.

> **What this is.**
> - **(1) Measure first,** predictions in `spike/4419/PREDICTIONS.md`.
>   - Reproduce S1x and S2x on `main` with the audit's stand-ins.
>   - **Every read of a tool-written file in the CLI**, by `file:line`: which go through `read_beneath` (or `O_NOFOLLOW|O_NONBLOCK` with a cap), and which don't.
>   - **The reaping options,** with their cost: a cgroup per tool call (kill the group, so depth doesn't matter); `PR_SET_CHILD_SUBREAPER` with a loop to a fixed point; or a pid namespace whose init exits. Lean to the one with no depth bound and no new privilege.
>   - **Stop** with the table and your lean.
> - **(2) Build to the ruling:** one reader for every tool-written file, and a reaper with no depth bound. A planted test for each: a 1,000-deep chain, a symlink, a FIFO, and an over-cap file. Each test comes with a mutant.
>
> It is NOT a new sandbox. Landlock and seccomp held in the audit, and they stay as they are.

## 2. Acceptance

- **The 1,000-deep chain:** zero survivors after every tool call, counted from `/proc`.
- **Every tool-written read** goes through one function, and a `grep` test fails on a new direct read.
- **The symlink, FIFO and over-cap plants** each refuse by name, quickly.
- **Every board's verdict is byte-identical,** by a hash list.
- **CI is green.**

## 3. Fences

- **Fence:** `aethelgard-cli`'s `run.rs`, the tool readers, their tests, `spike/4419/`, `docs/work-orders/AET-WO-4419*`.
- **Not:** the steering documents, or anything that changes a verdict.
- No `unsafe`; the cgroup or namespace calls go through a vetted crate, and a new dependency is a stop.

## 7. Flag-and-stop conditions

- After (1).
- **The fix needs a privilege the CLI doesn't have** on Furnace or CI (a cgroup it can't create). Stop with the measurement.
