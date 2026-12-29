# AET-WO-4434: the fabrication bytes no gate judges (audit V6)

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** live `main`. **Branch:** `wo/aet-4434-fab-judged`.
**Author:** Claude (architect) · **Builder:** next free Aethelgard builder, standard tier.
**Cadence:** a measurement (step 0, posted, then ruled), then a build, one PR.

**Why.** The 2026-11-30 audit's V6 (medium, false pass):
> "Fabrication bytes ship that no gate judged: paste, mask and silk Gerbers, the position file's rotations and the JLCPCB CPL are exported after the gates and never compared with the judged board. `check speeds` is not one of `verify`'s 12 gates though the P4 gate lists it."

- **Where it went missing.** The review response routed V4–V8 to `AET-WO-4418`. 4418's FEEDBACK never names V6, and no row took it. That was the architect's miss.
- **How it surfaced.** `AET-WO-1803`'s audit trace found it on 2026-12-29.
- **The release.** 0.4.0 ships with V6 named as a known limit, owned here.

**Already deferred, and not this WO:** the per-footprint rotation offset into JLCPCB's library frame (`roadmap.md` §7.1, `AET-WO-1604` O1 (c), trigger: "an assembly preview that shows an offset").

> **What this is.**
> 0. **Step 0, a measurement, posted before any build.**
>    - **Map every byte the fab export writes after the gates** (`fab.rs`): file by file, what it is derived from, and what, if anything, compares it with the judged board today. Cite each with `file:line`.
>    - **For each Gerber layer** (F/B paste, F/B mask, F/B silk), say what a judge could compare against the judged board:
>      - an opening per pad, and no opening without a pad;
>      - silk clear of exposed copper.
>    - Also name what KiCad's own DRC, run in the gates, already covers.
>    - **For the position file and the CPL:** whether each row's designator, side, position and rotation can be compared with the judged board's footprints, in the board's own frame.
>    - **For `check speeds`:** what it judges, and whether it belongs in `verify`'s gate list or the P4 gate text is wrong. **That one is a ruling, so post it.**
>    - **On every shipped board** (`fab/sentinel-*`, the s03 package): what each proposed judge would say today. **A judge that refuses a shipped board is a stop:** post the board, the byte and the cause.
> 1. **The build, as ruled:**
>    - each ruled judge runs after the export and before the package is written;
>    - **a mismatch refuses by name,** under a gate `verify` lists;
>    - the package's `MANIFEST.json` names which bytes were judged and by what.
> 2. **Tests:** each judge refuses a planted mismatch (a missing paste opening, an extra mask opening, a CPL row with a rotated or moved part, a silk stroke on a pad), and passes every shipped board.
>
> It is NOT:
> - the JLCPCB library-frame offset;
> - a change to any exported byte (a judge only reads);
> - new DRC rules for the design itself.

## Acceptance

- Step 0 posted and ruled.
- The judges refuse every planted mismatch by name and pass every shipped board.
- `final` against main: every shipped package's bytes are unchanged, and `MANIFEST.json` changes only by the new judged-by entries.
- CI is green and FEEDBACK is written. The 0.4.0 notes' V6 known-limit line is marked closed in the next release's notes.

## Flag and stop

- A judge refuses a shipped board.
- A byte can't be compared with the judged board without re-deriving it a second way. Post it: that may be a design question.
- `check speeds`' place (ruled after step 0).
