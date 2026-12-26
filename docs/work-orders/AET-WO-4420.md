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

## Amendment 1 (2026-12-25, the architect, from `AET-WO-5100` Q5 and Q7)

**What it changes.** Two places change what a guarded H7 verdict binds of Tviburi:
- the campaign header's `TVIBURI` and `TVIBURI_LEDGER` entries, which `campaign.rs:1658-1664` hashes whole;
- the guarded form of `:28`'s twin field.

As both stand, a Tviburi release that only *adds* a second family's model changes the release hash and the ledger hash. Every guarded H7 verdict then moves, against `INV-08`.

**What it replaces, and what stands.**
- **Replaced:** `:28`'s `tviburi@<release sha>` form, for guarded verdicts only; and the two whole-file header entries.
- **Unchanged:** `:28`'s other fields (each tool's binary sha256), `:33`'s plants, and `:38`. Every twin verdict names its twin, a stock verdict says `twin: stock`, and a verdict without `twin` is refused.

**The new binding** (read against Tviburi at `ddeaad6e`, the commit `container/TVIBURI` pins):
- **Members:** a guarded verdict's twin field names the Tviburi members the run loaded, in load order, each with its file's sha256 from the format-3 tarball's `file` lines.
- **`Tviburi.cs`:** this is the shared overlay every guarded run loads, and it is not a `file` line. The engine includes it itself, through `renode.rs`'s composed `include @/w/tviburi/Tviburi.cs`; Tviburi's own `scripts/prelude.resc:6` is Tviburi's (aet4419, 2026-12-25T02:06Z). It is bound by its own sha256 in the member list. Today the release hash binds it, so leaving it out would leave it unbound, against `INV-03`.
- **Ledger:** schema 3 keys a row by (peripheral, register, field), and no field names a member. So rows are attributed **by peripheral**, through the guard's map from a peripheral to its restate member. That map comes from each restate file's **declared instances**, not its file name: a file is per unit, and the timer file carries TIM1's and TIM8's routes (aet4419, 2026-12-25T02:06Z).
  - The header carries one sha256 per loaded member, over that member's rows in file order.
  - It carries one more sha256 over the rows of the H7's peripherals that have no restate file (`inherited-unaudited`, `stock-wrong`, `reserved`). The guard uses those rows as its allow-list (Tviburi `RUL-17`), so they bind as one H7 group.
  - It never carries the whole ledger's hash.
- **Measure before you build:** list every schema-3 row with the member or group it falls to. If any row maps to no H7 peripheral, or to more than one member, stop and report.
- **The trace keeps the rest:** the release sha and the whole ledger's sha go in the trace only.
- **Renode's stock files:** bind only the `.repl` files the run loads, as a per-family list derived from `RENODE_FILES`, never the whole set.

**Two limits, stated.** This work order closes neither; both are Tviburi changes, recorded in the roadmap's §7.1, and conditions of P5's exit gate.
- **`Tviburi.cs`:** a second family's change to it still moves every H7 verdict. Closing it takes a per-family overlay.
- **Ledger rows name no family.** Schema 3's `peripheral` is a platform instance name (`sysbus.spi1`, `sysbus.rcc`). A second family's rows on the same instance name would fall to an H7 member, and its stock peripherals' rows would fall to the H7 group. Today the ledger holds the H7 alone, so nothing collides. Closing it takes ledger rows that name their family, or a ledger per family. Until then, the H7 group is defined as the rows whose peripheral is in the H7 platform's own instance list (from the run's per-family `RENODE_FILES`), never as "no restate file".

**Its proof (plants, each with a mutant):**
- (a) A planted release that **adds** one non-H7 member, on a peripheral name the H7 platform does not have, with its ledger and MANIFEST rows, moves no committed H7 verdict and no header.
- (b) A planted release that changes one H7 member's file, or one of its ledger rows, moves both.
- (c) A planted release that changes only `Tviburi.cs` moves every guarded H7 verdict and header.
- (d) A planted release that adds a non-H7 ledger row on an H7 peripheral name (`sysbus.spi1`) moves the H7 member it collides with. (c) and (d) make the two limits visible; they are expected to move.

**Committed files.** This change moves every committed guarded verdict and campaign header **once, by design**.
- List every moved file. Re-derive each with the repository's own tooling (the Sentinel-01-bench package by the `write` dispatch, as `:40` says), and show that each diff is the twin and header lines only.
- `:52`'s stop ("a committed ordered file moves") is lifted for this change, but only for files whose diff is exactly those lines.
- `ORDERED.sha256` pins the Gerbers and the drill file, so it must still hold 10 of 10. If it moves, stop.

**Where it lands.** In this work order's identity work, as one header change, not two.
- It is **not** part of PR 2, the IMAGE bump.
- At stage B's start, report whether it fits stage B at no extra cost. If not, it is this work order's next stage.
- Either way, it lands before P5's first build work order merges.

## Amendment 2 (2026-12-25, the architect): the tools image's test step, from PR 2's stop

Main's tools-image run from `d7198d2` (run 51687082155) was cancelled at the image job's 150-minute limit. Its unsharded in-image `cargo test` took 138.5 min on #514. On main it was cut off at 144.5 min, when the job reached its limit. **No test failed**, and nothing was published, so PR 2 has no digest to pin.
- **The interim:** a small PR raises `tools-image.yml`'s image-job timeout to 240 min. Its comment names this amendment and the measured times.
  - The job runs on main's pushes **and on every PR that touches `container/**` or the workflow** (`tools-image.yml:10-13`), so the 240 min applies to those PRs too. The interim PR and PR 2 are among them.
- **The fence widens** for this amendment to `.github/workflows/tools-image.yml`, and to `.github/workflows/ci.yml` for slice H's sharding only.
- **The fix, slice H, is this work order's next stage after PR 2,** together with Amendment 1's measurement:
  - shard the in-image `cargo test` the way `ci.yml`'s shards are cut;
  - or make publish depend on `ci.yml`'s shards for the same tree, **if and only if** they ran in the same image.
  - Chosen by measurement, with the job's new wall time stated.
- **No re-run:** the cause is the step's growth, not the runner.

## Amendment 3 (2026-12-26, the architect): B2's foreign archives and the overlay entry (FQ1, BQ5)

Ruled on the bus to aet4419 at 07:35Z (FQ1) and 08:30Z (BQ5), from B2's build.

- **FQ1, ruled (a): a foreign run carries the twin and stand-ins rows.**
  - **Admitted:** the foreign record grammar takes kind 41 and kind 42 once each, before the first kind 38. The foreign writer writes them as the campaign does.
  - **One header check:** the header's tools derive by the one function, from the foreign run's rows: the engine, Renode, `twin`, the Renode files and the `tviburi-*` rows. There is no toolchain, bridge or ngspice row. `check_archived`'s header-tools and hashes check is factored into one function that both readers call; that is Q9's intent, built this way.
  - **Fail closed:** the foreign reader requires both rows, and a foreign archive without them is refused by name. A stand-ins foreign archive is refused in a release build, as Q2 (a) and BQ4 say for the campaign.
  - **Fixtures:** any committed foreign fixture this refuses is regenerated by the writer and named in FEEDBACK. If one can't be regenerated, the builder stops.
  - **Accepted with it:** `RENODE_FILES` moves to `aethelgard-chaos`, re-exported from `platform.rs`. Its rows are named `renode-file:<path>`.
- **BQ5, ruled (b): `Tviburi.cs` binds as two entries.**
  - **The problem:** Tviburi's `bind` stamps `Tviburi.cs` with the release hash (its tail is `TviburiRelease.cs.template` filled with `sha256:<MANIFEST sha>`). So any release changes its bytes, an add-only one included, and Amendment 1's plant (a) can't hold against a whole-file hash.
  - **The two entries:** the MANIFEST `overlay` line's sha (the code) and the template's `file` sha. Both are bytes the pinned MANIFEST already names.
  - **Refused:** a normalised hash with the stamp put back to its placeholder, which hashes a file that exists nowhere and needs its own normaliser. A whole-file hash with plant (a) restated is refused too, as it defeats `INV-08`.
  - **What holds:** an add-only release moves neither entry. A change to the code or the template still moves every guarded H7 verdict (plant (c) and Amendment 1's first limit). The release hash itself goes to the run-directory member, outside the chain (BQ1).
- **The restate filter, accepted:** `guard()`'s expected set is filtered to the `restate` lines whose stock file is in `RENODE_FILES`. FEEDBACK states the assumption about a second family's line shape, and that `file` lines stay filtered by the `stm32h7-` prefix in `guard()`'s order.

