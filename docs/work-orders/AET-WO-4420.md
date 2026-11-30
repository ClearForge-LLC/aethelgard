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

**Grounds.** `INV-03` and the identity rule (`RUL-10`'s pattern: a hash, never a name or a path); northstar §3.1 (the stock twin is "a declaration the verdict names").

> **What this is.**
> - **(1) Measure first,** predictions in `spike/4420/PREDICTIONS.md`.
>   - **Every external tool the CLI executes**, by `file:line`: Renode (its assemblies and the stock `.repl` files it loads), KiCad, ngspice, cargo, cargo-kani, and any other.
>   - For each one: what binds it today, and what the image can state by sha256 (an image-build manifest of binary hashes, read at run time).
>   - **The verdict and trace fields to add:** `twin: stock | tviburi@<release sha>`, mandatory on every twin verdict, and each tool's binary sha256.
>   - **Byte identity:** which committed verdicts and packages move (the field is new). List them, and say whether a specification or trace version bump is needed.
>   - **Stop** with the table and staging.
> - **(2) Build to the ruling.** Plants: a renamed stub of each tool is refused by its hash, and a verdict without `twin` is refused by the reader. A mutant for each.

## 2. Acceptance

- **A stub tool with the right `--version` output** is refused by name, for every executed tool.
- **Every twin verdict names its twin.** `stock` verdicts say `stock`.
- **Each moved file is listed,** and the Sentinel-01-bench package is re-derived by the `write` dispatch, with `ORDERED.sha256` holding 10 of 10.
- **CI is green.**

## 3. Fences

- **Fence:** the CLI's tool resolution and pins, the verdict and trace writers and readers, the tools image's definition (the hash manifest), `ci/`, fixtures, `spike/4420/`, `docs/work-orders/AET-WO-4420*`.
- **Not:** the steering documents; the Tviburi repository.

## 7. Flag-and-stop conditions

- After (1).
- **A tool's binary hash differs between the image and CI's runner.** Stop with both.
- **A committed ordered file moves.**
