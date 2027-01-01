# Sentinel-01 as ordered: the verdicts and the ELF (AET-WO-1804, audit D2)

The boards were ordered on 2026-11-19 (`../ORDER.md`). The ten files uploaded are `../ORDERED.sha256`'s; this directory does not change them. It keeps what the package's own record bound at the time: the verdict behind `MANIFEST.json`'s `verdict_sha256`, and the ELF. Both are copies of original bytes, recovered as below. Nothing here was re-run or reconstructed.

## What is here

| File | What it is |
|---|---|
| `c93a5c2c9285a82056bfd94618800fd0fe9fc0315680b2371a50be74bd96c40f.json` | candidate 1: the verdict `MANIFEST.json` named at `0829fe83` |
| `3b585ef4074119a556649c90b992422731ce78f6d5c36051ef419298a845de2b.json` | candidate 2: the verdict `MANIFEST.json` named at `2fc347fa` |
| `3e0bc749cf19c5cfc15b354dac30334397271fcd1db8c420905ef3589e5f5728.json` | context only, **ruled out** by the bound below: the verdict `MANIFEST.json` named at `ee835bde` |
| `sentinel-01-bench.elf` | the package ELF of the order date, sha256 `008a2a59d46f9d496ec72acd83687cfc50e29ac7afdc2772721c5a3c58ba3c8e` (git blob `aa266677`) |

Each verdict file is named by its own sha256, and that sha256 is the `verdict_sha256` of the commit named in its row. A tier-1 test holds every byte here (`bench_board_tier1.rs`, `the_as_ordered_record_holds`).

## Which verdict was "as ordered": not recorded

**The order's time is not recorded: one of these two, by the 15:16Z bound (inferred from a file mtime and the brief's wording).**
- The repository records the order's date, 2026-11-19, with no time and no timezone (`AET-WO-3308`: "The order's commit is recorded nowhere").
- **The bound.** The independent review held after the order (`docs/reviews/2026-11-19-sentinel-01-as-ordered.md`) was briefed in `~/.cache/aet-rev-s01/brief.md` on Furnace. That file's mtime is 2026-11-19 15:16:47Z, and it says "The order has already been placed". So the order came before about 15:16Z. That is an inference from a file's mtime and its wording, not a record of the order.
- `3e0bc749…` became the manifest's verdict at 19:43Z, after the bound, so it was not the verdict at the order.
- **If Scotty gives the order's time** (it is asked on his list), a dated line below names the one, and the other stays as context.

## The verdicts, where each came from

| `verdict_sha256` | `MANIFEST.json` at | named on main | CI run / `bench-package` job (job conclusion; head, branch) |
|---|---|---|---|
| `c93a5c2c…` | `0829fe83` | 2026-11-17 18:32Z to 2026-11-19 04:24Z | run 44126614524 / job 134192032656 (success; `51357430`, PR #207's branch; the run as a whole failed) |
| `3b585ef4…` | `2fc347fa` | 2026-11-19 04:24Z to 19:43Z | run 44448365044 / job 135305950400 (success; `b14be5bf`, main, the write dispatch). The same bytes again from run 44542447316 / job 135624099290 (success; `cd43b207`, main push, 14:19Z) |
| `3e0bc749…` | `ee835bde` | 2026-11-19 19:43Z to 2026-11-20 00:01Z (`52a2d62e`) | run 44544348287 / job 135630818780 (success; `afb91036`, PR #238's branch, the write dispatch; the run as a whole failed) |

- **The two candidates differ only in the five campaign `state_sequence_hash` values.** `a8cdc3f8` (`AET-WO-1605`, 2026-11-18 16:28Z) moved them by re-pinning Renode. No gate, finding or file moved.
- **Main was red from `a8cdc3f8` until `2fc347fa`.** Its engine derived `3b585ef4…` while the committed manifest still named `c93a5c2c…` (`2fc347fa`'s message: runs 44347566927, 44433512957, 44441889769).
  - An order between 04:24Z and 15:16Z: the committed manifest and main's engine both said `3b585ef4…`.
  - An order before 04:24Z: the committed manifest said `c93a5c2c…`; after 2026-11-18 16:28Z, main's engine already derived `3b585ef4…`.
- **In all three:** `"verdict":"pass"`, engine `0.2.0`, `elf_sha256` `008a2a59…`. The logged lines' `fab` sections (cut here, see below) list the ten ordered files at `ORDERED.sha256`'s hashes.
- **The ELF** is `fab/sentinel-01-bench/package/sentinel-01-bench.elf` from `7d0763eb` (2026-11-17) to `ee835bde`: the same blob throughout the order date. `943f7112` (`AET-WO-4240v`) replaced it on 2026-11-20. `../BENCH.md` names the ELF the bench runs, which is not this one.

## How the verdicts were recovered

- **The artifacts are gone.** `bench-package` was uploaded with `retention-days: 7`, so each artifact expired a week after its run (artifact 14542655254, the one `ee835bde` names, returns 404).
- **The job logs survived,** and each prints the whole verdict line that `verify --fab-out` (or `--against-fab`) wrote to stdout.
- **The cut rule.** `verdict_sha256` is the sha256 of the verdict as a call without the fab flags prints it (`ee835bde`: `verify.rs` L1418, `fab.rs` L694). The fab keys are serialized last (`against_fab`, then `fab`). So each file here is the logged line, after its timestamp prefix, cut textually at the top-level `,"fab":{` (at `,"against_fab":` on an `--against-fab` run), with `}` appended. It is never parsed and re-serialized, and no newline is added. Each cut hashes to the `verdict_sha256` its commit names.
- **Log retention.** GitHub deletes a run's logs after the repository's retention period. The setting cannot be read with the read-only token (HTTP 403); on 2026-12-30 the logs of 2026-11-17 were still served, so it is at least 43 days. GitHub's default is 90 days, which would delete these logs from about 2027-02-15. The copies committed here are the record from then on.
