# AET-WO-4420 stage A: stopped before the build, on two gaps v0.3.0 opens in the twin

The rulings (2026-12-24T14:48Z) ordered stage A as two PRs: the image work, then the IMAGE bump. I stopped before the
image work. Binding Tviburi v0.3.0 needs more than the restate order and the schema line, which were all the stop of
part (1) foresaw (STOP.md §3). Two gaps are in the twin itself, and the fence does not name them. Neither can move a
production verdict, because production runs stock (`tviburi: None`, main.rs:2296). But pinning v0.3.0 without them
leaves the pinned release unusable for a guarded run.

Base: main `1f3c98a5`, merged into `wo/aet-4420-tool-binding`. Nothing is pushed. The partial engine edit is in
`out/stage-a/v030-partial.patch`, applied nowhere: it pins v0.3.0, orders the restates rcc, gpio, dmamux first, and adds
the v0.3.0 fixture. Every run went one at a time through capped-run in the pinned image `5072d92f`, with MemAvailable
of 45 GiB or more.

## 1. The `acknowledged` record (measured, a guarded run)

**The run.** A hand run, never committed (`out/stage-a/hand.sh`, `both.sh`), followed 4417d2b's method: the CLI with
Ready's switch set locally (every run guarded, the full map, revision V, no level), the generated sentinel-02-bench
firmware clean and with 4417's MODF plant, and 100 ms each. The base CLI ran on the image's v0.1.0. The patched CLI ran
with v0.3.0 laid over `/opt/renode/tviburi` (read-only mount). The inputs are in `out/stage-a/inputs-*.sha256`.

| run | verdict | findings (not info) |
|---|---|---|
| base, clean | pass | none |
| base, MODF | fail | spi_timeout 5, tviburi_refusal 15 |
| v0.3.0, clean | **fail** | **tviburi_record_invalid 18** |
| v0.3.0, MODF | fail | spi_timeout 5, tviburi_refusal 15, tviburi_record_invalid 15 |

**What it shows.**
- **The composition works.** The full map composes on v0.3.0 with the new order, and Renode loads it.
- **The plant is caught the same way.** MODF draws the same 5 timeouts and 15 refusals on both releases.
- **The only new findings are one record kind.** All 18 are `<peripheral>: an unknown record kind "acknowledged"`
  (rcc 5, i2c1 7, spi1 6), raised at records.rs:307.

**Where the record comes from.** v0.3.0's overlay emits the new kind (Tviburi.cs:12818, TVI-WO-1309 S5). A stock-wrong
or acknowledged register field, written by the firmware, is recorded with:
- `class` (`stock-wrong` or `acknowledged`), `peripheral`, `register`, `field`, `value`;
- `reset`, `reset_value`, `row`, an optional `path`;
- `behaves_as`, `citation`, `model_version`;
- the access fields.

The CLI knows three record kinds, `witness`, `refusal` and `end` (records.rs:255–307), and not this one. What a verdict
does with it is a ruling, not a parse (Q11).

## 2. A subset loses TIM1's and TIM8's routes (measured, the composed text)

**The text.** I took the class map test's helpers, unchanged, and ran a throwaway test (not committed) that composes
Sentinel-03's platform. It used the ruled subset (timer, dma and usart skipped, VBAT at 1.581818) under each release's
fixture. The output is `out/stage-a/s03-subset-0.1.0.repl` and `-0.3.0.repl`, and the platform is
`out/stage-a/s03-platform.repl`.

| route target in the composed text | v0.1.0 | v0.3.0 |
|---|---|---|
| `aethelgardTimer1@` (our TIM1) | 46 | 23 |
| `timer1@`, which our platform cancels (`timer1: @none`, its line 157) | 0 | **23** |
| `timer8@` (stock TIM8, left in place) | 33 | 33 |
| TIM1's output block into the GPIO guards (`aethelgardTimer1:\n    0 -> tviburiGpioA#07@01 …`) | line 621 | **absent** |
| TIM8's output block into the GPIO guards | line 651 | **absent** |
| `dma1@`/`dma2@` on the cancelled stock DMAs | 0 | 1 each |
| `aethelgardDma1@`/`aethelgardDma2@` | 2 each | 1 each |

**Why it happens.** v0.3.0's MANIFEST, `restatements` line:

> a unit left out leaves its stock instances on the core's registrations and routes, and its guards' rules off, except
> TIM1's and TIM8's outputs into the ports, which only the timer unit routes (a platform without it routes its own)

The two releases put the timer routes in different files:
- **v0.1.0:** the gpio file carried TIM1's and TIM8's output blocks and pin routes, written onto `tviburiTimerN`.
  guard.rs's `unrestated` map renamed them onto our `aethelgardTimer1` and the stock `timer8`.
- **v0.3.0:** the gpio file routes the pins to the stock names (`7 -> timer1@00 | timer3@01 | timer8@00 …`). The output
  blocks and the repointing are in the timer file, which the subset skips.

**The consequences.**
- **TIM1's routes are lost.** The 23 `timer1@` lines bind to an entry the platform cancelled, which "binds with no
  error" (Tviburi's own words). TIM1's outputs into the ports are gone, and TIM1 is DShot's timer on Sentinel-03.
- **TIM8's outputs are gone too.**
- **DMA is not proven.** The core's `[0-7] -> dma1@[0-7]` lands on the cancelled `dma1`. The platform's own `dmamux1:`
  routes, moved after the guard (lines 870–871), name `aethelgardDma1` and `aethelgardDma2`. A route update after a
  declaration replaces its routes (guard.rs B1, measured in spike/4417), so DMA probably survives. I have not run it.

**What tier 1 missed.** `tviburi_class_map_tier1` passes all four tests on v0.3.0 (measured, 0.18 s). Its S03 asserts
hold on text that no longer routes TIM1 or TIM8 into the ports. The proof is a guarded S03 DShot run, and 4417 counted
7,355 frames on v0.1.0's composition. That run waits for Q12's fix.

**The DMA-unrestated refusal** (guard.rs:278) rests on a v0.1.0 fact: the DMAMUX guard routed onto `tviburiDmaN`, so
without the DMA unit its routes "would land on the stock DMA's absent `dmamux` property". In v0.3.0, the core's DMAMUX
guard routes to the stock `dma1` and `dma2` itself, as stock Renode does. A platform that skips dma and declares no DMA
model of its own is a subset the release supports, and this check refuses it (Q13).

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
  byte-identical: 2,928 file lines (`out/stage-a/tools-manifest.sha256`, `cmp`). The rebuild that added Tviburi's layer
  changed no tool's set. So the committed copy can come before the build, and STOP §2 stands as written: a bump that
  changes no set needs no write dispatch.
- **Timing.** 5–6 s per image, container included, at load 2.3–2.4.
- **Checked in 5072d92f:** `check` binds the image (6 sets, 2,928 files). It refuses each of these with its own message:
  - another set line in PINS;
  - one file's hash changed;
  - a file dropped from the list.

**Still open on the manifest:**
- It hashes each file by the path the loader reaches. A symlink retargeted to equal bytes still passes. It doesn't yet
  write the link targets.
- `ngspice-library` is the library and its `ldd` closure, not ngspice's code models.

Both are noted for the build, not decided here.

## Questions (each with a lean)

- **Q11. The `acknowledged` record.**
  - Options:
    - (a) Read it, hold its fields to the schema, and name it in the verdict as an info finding per field. That is a
      new finding kind.
    - (b) Read it and count it in the Tviburi section without findings.
    - (c) Refuse it: an unruled kind stays invalid.
  - Lean **(a)**. The field is the firmware's write to a register the release declares stock-wrong or acknowledged by
    name. It is the release telling us something, not a fault in the firmware. No production verdict moves.
- **Q12. The subset's TIM1 and TIM8 routes.**
  - Lean: with the timer unit skipped, guard.rs takes the timer file's route blocks but not its cancels and
    declarations: the two output blocks and the `tviburiGpioX` pin lines. It repoints `tviburiTimerN` onto the
    platform's own variable, as v0.1.0's gpio file did through `unrestated`.
  - Also, in every composed file, a reference to a stock name the platform cancelled and redeclared goes to the
    platform's own variable: `timer1@`, and `dma1@`/`dma2@`.
  - Proven by a guarded S03 DShot run with frames at 4417's count, and in tier 1 by an assert that no composed route
    names a cancelled entry. `left_on_cancelled` extended to routes is the natural place.
- **Q13. The DMA-unrestated refusal.**
  - Lean: drop it for v0.3.0. Prove it with a hand run of a platform with no DMA model of its own and dma skipped. If
    that run fails, keep the refusal with v0.3.0's reason.
- **Q14. Where this goes.**
  - guard.rs and records.rs are aethelgard-twin's and the CLI's twin path. The fence names "the verdict and trace
    writers and readers" but not the class map.
  - Lean: widen stage A's first PR to them. A pinned release the guarded twin cannot read is worse than the old pin,
    and splitting them leaves `main` in that state between two merges. The alternative is a 4420a for Q11–Q13 that
    lands first, with stage A unchanged after it.

## What did not move

- The tree at `1f3c98a5` plus this stop. The patch is applied nowhere, and the hand worktrees are throwaway
  (`/scratch/forge/aethelgard-4420-hand-{base,030}`, the switch uncommitted).
- No verdict, hash or package. No push.
