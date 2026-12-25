# AET-WO-4420 stage A: stopped before the build, on v0.3.0's new record kind in the twin

The rulings (2026-12-24T14:48Z) ordered stage A as two PRs: the image work, then the IMAGE bump. I stopped before the
image work. Binding Tviburi v0.3.0 needs more than the restate order and the schema line, which were all the stop of
part (1) foresaw (STOP.md §3).

**v0.3.0 records a new kind of event, and the CLI's records reader refuses it, so every guarded run fails on v0.3.0.**
Deciding what a verdict does with the new record is a ruling. The reader lives in the CLI's twin path, which the fence
does not name. The change cannot move a production verdict, because production runs stock (`tviburi: None`,
main.rs:2296).

Base: main `1f3c98a5`, merged into `wo/aet-4420-tool-binding`. Nothing is pushed. The partial engine edit is in
`out/stage-a/v030-partial.patch`, applied nowhere: it pins v0.3.0, orders the restates rcc, gpio, dmamux first, and adds
the v0.3.0 fixture. Every run went one at a time through capped-run in the pinned image `5072d92f`, with MemAvailable of
45 GiB or more.

## How the runs were made

The hand runs are never committed. Their scripts are `out/stage-a/hand.sh`, `both.sh` and `s03.sh`, and the inputs are
in `out/stage-a/inputs-*`.
- **Each CLI** has Ready's switch set locally, so every run is guarded.
- **The two releases:**
  - **Base:** the image's v0.1.0.
  - **v0.3.0:** laid read-only over `/opt/renode/tviburi`, with the patched CLI.
- **S02:** sentinel-02-bench on the full map, revision V, 100 ms, clean and with 4417's MODF plant.
- **S03:** the ruled (a′) subset, which skips timer, dma and usart, with VBAT at 1.581818. It is 4417's s03-dshot: the
  ArduPilot ELF (`476ae4a3…`), dshot12, 12 s foreign.

## 1. The `acknowledged` record (measured)

| run | verdict | findings (not info) |
|---|---|---|
| S02 base, clean | pass | none |
| S02 base, MODF | fail | spi_timeout 5, tviburi_refusal 15 |
| S02 v0.3.0, clean | **fail** | **tviburi_record_invalid 18** |
| S02 v0.3.0, MODF | fail | spi_timeout 5, tviburi_refusal 15, tviburi_record_invalid 15 |
| S03 base | fail | tviburi_refusal 2 (RCC_CFGR.MCO1, RCC_APB2ENR.USART6EN), register_mismatch 2 (USART6.CR1, RCC.APB2ENR), and the 4417 baseline's others |
| S03 v0.3.0 | fail | **tviburi_record_invalid 252** (rcc 183, spi1 21, spi2 21, i2c1 10, i2c2 6, each GPIO port 1); no refusal, no register_mismatch; the same others |

**What the runs show.**
- **The new findings are all one kind.** Every one is `<peripheral>: an unknown record kind "acknowledged"`, raised at
  records.rs:307.
- **The rest composes and runs on v0.3.0.** MODF draws the same 5 timeouts and 15 refusals on both releases.

**The record itself.** v0.3.0's overlay emits it (Tviburi.cs:12818, TVI-WO-1309 S5). It carries:
- `class` (`stock-wrong` or `acknowledged`), `peripheral`, `register`, `field`, `value`;
- `reset`, `reset_value`, `row`, an optional `path`;
- `behaves_as`, `citation`, `model_version`;
- the access fields.

**The `end` record grew too.** It gains `live`, which includes `acknowledged=<n>`, "so --expect can hold a run to its
count". The reader tolerates the field: no `end` was refused.

**These are the only changes in emitted kinds.** `Emit(` kinds are `witness` and `end` in v0.1.0, and `witness`, `end`
and `acknowledged` in v0.3.0. `witness`'s fields are unchanged. `"recorded"` is a mode value, not a record kind.

**What the record replaces.** On S03 it stands where v0.1.0 refused. Base's two RCC refusals are not raised on v0.3.0.
Its two register mismatches are gone too, and those two fields are among v0.3.0's acknowledged ones: "acknowledged by
name for ArduPilot's recorded boot" (Tviburi.cs:101). So the kind is not noise. The release tells the verdict that the
firmware wrote a field the release declares stock-wrong, or acknowledges by name. A verdict that refuses the kind
refuses every guarded run on v0.3.0.

**It also uses up the log budget.** S03 on v0.3.0 writes 252 more record lines, and it counts 2,450 DShot transfers to
base's 2,609. Both runs report `foreign_dshot_unwitnessed` ("Renode's log passed its budget and lines were dropped").
- The last transfer counted is at 7.914 s on v0.3.0, and 8.046 s on base.
- The first is at the same instant on both, 5.872774227 s.
- Every counted frame is well-formed on both (0 malformed, 0 empty).

The difference is how far the log budget lasts, not the twin's behaviour. It bears on Q11.

## 2. The subset's routes: measured fine, with one latent gap

My first reading of the composed text, in f3f0f806, said a subset loses TIM1's routes. **That was wrong.** The run
above settles it: S03's DShot runs on v0.3.0's subset, on TIM1, from the same first transfer.

**The composed text.** I took the class map test's helpers unchanged and ran a throwaway test that composes S03's
platform under each fixture (`out/stage-a/s03-subset-*.repl`, and the platform is `s03-platform.repl`).

**Why the stale routes are inert.**
- On v0.3.0 the gpio file routes 23 pin lines to `timer1@`, the stock name our platform cancels. Those routes are inert.
- The platform's own pin lines come later (lines 757–829) and cover the same pins with `aethelgardTimer1@`: A 7–11,
  B 0/1/13–15, E 8–14, and J/K. A later route replaces an earlier one (guard.rs B1).
- The platform's own `aethelgardTimer1:` output block (line 150) routes TIM1 into the GPIO guards.

That is what v0.3.0's MANIFEST requires: "a platform without [the timer unit] routes its own". DMA is the same case:
the core's `-> dma1@[0-7]` is replaced by the platform's own `dmamux1:` routes, which guard.rs moves after the guard
(lines 870–871).

**What remains:**
- **(i) The text is dirty.** 23 inert routes on a cancelled entry, and 2 on `dma1`/`dma2`. Tier 1 would pass a
  platform that did not cover them.
- **(ii) TIM8's port outputs are no longer routed in a timer-skipped subset.** v0.1.0's gpio file carried them, in the
  block at its line 651. S03 drives no TIM8 output, so no run shows it. A board that did would lose them silently.
- **(iii) The DMA-unrestated refusal** (guard.rs:278) rests on a v0.1.0 fact: the DMAMUX guard routed onto `tviburiDmaN`.
  In v0.3.0, the core's DMAMUX guard routes to the stock `dma1` and `dma2` itself, as stock Renode does. A platform with
  no DMA model of its own that skips dma is now a subset the release supports, and this check refuses it. Not run.

## 3. Measured on the way, kept

**The tool manifest.** `container/tool-manifest.sh` (`write OUT`, `check MANIFEST PINS`; POSIX sh) and
`container/TOOLS` (its six set lines) are written per Q1 (a).

| set | files |
|---|---|
| kicad-cli | 283 |
| renode | 1,967 |
| cargo | 188 |
| rustc | 188 |
| cargo-kani | 295 |
| ngspice-library | 7 |

- **Stable across rebuilds.** Written in three image builds (`e5fc7ddb`, `1e0ab105`, `5072d92f`), the manifests are
  byte-identical: 2,928 file lines (`out/stage-a/tools-manifest.sha256`, `cmp`).
- **Not from the build cache.** The layer digests show it:
  - Layers 1–13 are KiCad's pinned upstream base and are shared by all three.
  - Every layer from 14 on (apt from snapshot.debian.org, Renode with its two source-built assemblies, rustup, and
    `cargo install` Kani) has a different digest in each build.
  - So the tool bytes were rebuilt and came out the same.
- **What follows.** For every tool but KiCad, the committed copy can come before a build, and STOP §2 stands: a bump that
  changes no set needs no write dispatch. For KiCad, that holds only while its upstream base digest is unchanged. PR 1's
  tools-image run is the next measurement.
- **Timing.** 5–6 s per image, container included, at load 2.3–2.4.
- **Checked in 5072d92f:** `check` binds the image (6 sets, 2,928 files). It refuses each of these with its own message:
  - another set line in PINS;
  - one file's hash changed;
  - a file dropped from the list.

**Still open on the manifest:**
- Files are named by the path the loader reaches and hashed through any link. A link retargeted to equal bytes passes,
  which is harmless.
- `ngspice-library` is the library and its `ldd` closure, not ngspice's code models.

## Questions (each with a lean)

- **Q11. The `acknowledged` record, and `end`'s count.**
  - Options:
    - (a) Read it, hold its fields to the schema, and name it in the verdict as an info finding per record, carrying
      the class, register, field and citation. Hold `end`'s `acknowledged=<n>` to the number of records read: a
      dropped one is named, as a dropped witness is.
    - (b) Read it and count it in the Tviburi section, without findings.
    - (c) Refuse it: an unruled kind stays invalid. Every guarded run on v0.3.0 then fails.
  - Lean **(a)**.
  - Whichever option is ruled, the log budget needs a number. S03 writes 252 more lines, and its DShot count moves with
    the budget. The lean is to measure the budget on S03 before and after, in the build.
- **Q12. The subset's routes.** Lean: take the measured result. Hygiene goes in the build:
  - The composition repoints a cancelled stock name onto the platform's own variable, so no composed route names a
    cancelled entry. Hold that with a tier-1 assert, which `left_on_cancelled` extended to routes would give.
  - TIM8's outputs (ii) are named in FEEDBACK as a latent gap for a TIM8 board, not built.
- **Q13. The DMA-unrestated refusal.** Lean: drop it for v0.3.0, proven by a hand run of a platform with no DMA model
  that skips dma. If the run fails, keep the refusal with v0.3.0's reason.
- **Q14. Where this goes.**
  - The work: `records.rs` (Q11), `guard.rs` (the order, and Q12/Q13 if taken), and `container/`.
  - Lean: widen stage A's first PR to records.rs and guard.rs. A pinned release whose every guarded run fails is worse
    than the old pin, and splitting leaves `main` in that state between two merges. The alternative is a 4420a for
    Q11–Q13 that lands first, with stage A unchanged after it.

## What did not move

- The tree at `1f3c98a5` plus this stop. The patch is applied nowhere, and the hand worktrees are throwaway
  (`/scratch/forge/aethelgard-4420-hand-{base,030}`, the switch uncommitted).
- No verdict, hash or package. No push.
