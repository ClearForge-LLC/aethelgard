# AET-WO-4420 — tools bound by what they are: each executed binary's sha256 in the verdict, and every verdict names its twin

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** `main`, named in the kickoff, after `AET-WO-4417`'s stage d2c merges.
**Branch:** `wo/aet-4420-tool-binding`.
**Author:** Claude (architect) · **Builder:** strong tier, with a full adversarial pass and a reduction pass.
**Phase:** P4. Written 2026-11-30, ruled by Scotty the same day. **Cadence:** a measurement and a stop, then stages.

**Why now.** The 2026-11-30 audit (`docs/reviews/2026-11-30-fable-audit.md`) found:
- **T3:** the Renode that judges is bound only by the version string it prints (`main.rs:2397-2413`). The stock `.repl` hashes are compared only with a vendored copy in the tests.
- **S4x:** KiCad is bound the same way (`kicad.rs:51`), and cargo and cargo-kani aren't pinned at all (`doctor.rs:560`, `:592`). A ten-line shell script named `kicad-cli` produces a verdict nobody can tell from the real tool's.
- **V3:** no verdict names its twin. `AET-WO-4417` stage d2b adds the Tviburi release and ledger to a guarded verdict, but a stock verdict says nothing.
- **Seam S3:** `AET-WO-4417` stage d2c makes the trace archive accept the Tviburi hashes. This work order extends the same honesty to every tool.
- **Tviburi v0.2.0's MANIFEST is format 3** (Tviburi `TVI-WO-1300d` 2a2, merged 2026-12-01 as `88f9d879`). The ten restatements are now tarball members, each bound by a `file` line in load order, so the release has 14 members.
  - `container/check-tviburi.sh:40` expects exactly four members, and reads the restatements from `DIR/model` (`:68-72`). It refuses v0.2.0 as written.
  - Pinning v0.2.0 waits on this work order, which reads format 3: the members from the tarball, bound by their `file` lines, in their load order.

**Amended 2026-12-24 (ordered that day):** Tviburi v0.3.0 is published (tag on `ddeaad6e`, release hash `sha256:2a604cfd0edb35db944746b50614b2770fc8aabbbd65f82d579b1dd52e8358f7`, tarball `sha256:672842c2e08e06e79061c047bf308ca5a718ddbf84c572e7dee5e24e850d4c1d`).
- **Pin v0.3.0, not v0.2.0.** Its MANIFEST is still format 3, as v0.2.0's.
- **Its `LEDGER.jsonl` is schema 3** (Tviburi 1309-F33): `container/check-tviburi.sh` and `aethelgard-twin`'s `tviburi.rs` match `"schema":2` exactly today, and both must take 3.
- **`AET-WO-4424` builds beside this work order.** It moves Sentinel-03's board and its committed outputs, so (1) lists every committed file that both would move, and the stop proposes the order.

**Grounds.** `INV-03` and the identity rule (`RUL-10`'s pattern: a hash, never a name or a path); northstar §3.1 (the stock twin is "a declaration the verdict names").

> **What this is.**
> - **(1) Measure first,** predictions in `spike/4420/PREDICTIONS.md`.
>   - **Every external tool the CLI executes**, by `file:line`: Renode (its assemblies and the stock `.repl` files it loads), KiCad, ngspice, cargo, cargo-kani, and any other.
>   - For each one: what binds it today, and what the image can state by sha256 (an image-build manifest of binary hashes, read at run time).
>   - **The verdict and trace fields to add:** `twin: stock | tviburi@<release sha>`, mandatory on every twin verdict, and each tool's binary sha256.
>   - **`check-tviburi.sh` on format 3:** which checks move from `DIR/model` to the tarball's `file` members, and whether `PINS` needs a format line.
>     - Its planted cases must cover a format-2 tarball (refused by its format line) and a member missing or reordered against the `file` lines.
>   - **Byte identity:** which committed verdicts and packages move (the field is new). List them, and say whether a specification or trace version bump is needed.
>   - **Stop** with the table and staging.
> - **(2) Build to the ruling.** Plants: a renamed stub of each tool is refused by its hash, and a verdict without `twin` is refused by the reader. A mutant for each.

## 2. Acceptance

- **A stub tool with the right `--version` output** is refused by name, for every executed tool.
- **Every twin verdict names its twin.** `stock` verdicts say `stock`.
- **`check-tviburi.sh` accepts Tviburi v0.2.0's format-3 release** and refuses a format-2 one, and a member missing or out of order.
- **Each moved file is listed,** and the Sentinel-01-bench package is re-derived by the `write` dispatch, with `ORDERED.sha256` holding 10 of 10.
- **CI is green.**

## 3. Fences

- **Fence:** the CLI's tool resolution and pins, the verdict and trace writers and readers, the tools image's definition (the hash manifest) and `container/check-tviburi.sh`, `ci/`, fixtures, `spike/4420/`, `docs/work-orders/AET-WO-4420*`.
- **Not:** the steering documents; the Tviburi repository.

## 7. Flag-and-stop conditions

- After (1).
- **A tool's binary hash differs between the image and CI's runner.** Stop with both.
- **A committed ordered file moves.**
