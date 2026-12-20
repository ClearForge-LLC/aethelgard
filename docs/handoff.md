# State at handover

Written 2026-12-20 by the outgoing architect (Claude), for whoever drives this repository next. It is a snapshot: `docs/roadmap.md` §5 and §7.1 stay the live record, and this file says where in them to start. The process is in `docs/process.md`.

## Where the project is

- **Phases:** P0–P2 are complete. P3's work has merged, and its exit gate waits on bench rows that need the sensors. P4 (Sentinel-02, the flight controller, and Sentinel-03, its successor board) is under way. P5 waits on its trigger. See `README.md` (status) and roadmap §4.
- **Release:** 0.3.0 on crates.io (2026-11-28), with a known false pass named at the top of `RELEASE-0.3.0.md`. `main` reads specification 37. Releases are cut by the owner from his own machine, never by an agent (`docs/releasing.md`).

## What is in flight

**Nothing is building.** The builder is parked.

**`AET-WO-4423`, the Sentinel-03 board follow-up, is complete** except for what moved to `AET-WO-4424`. Its stages A0 through A3b merged as #487–#500, and stage B as #503 (2026-12-20):
- A5 (`tap.rs` reads the pour keep-outs);
- A8 (the supervisor window at a bound monitor's own pins, both halves bounded from the copper or refused by name);
- A9 (the GH contact rating and the optional `power.port_budgets` key);
- `check fill --expect` hidden, and F42 left as is (option (c)).

The record is in roadmap §5 and `docs/work-orders/AET-WO-4423.FEEDBACK.md`. FEEDBACK §B quotes every ruling stage B relied on. A2 was dropped. A6 and A7 moved to `AET-WO-4424`, and so did three items stage B left (its §1 item 3).

## What is next

In order:

0. **The gate: `OQ-09`, the owner's to answer before any new Aethelgard work order** (`docs/architecture.md` §8). Do Sentinel-03's GH ports J6–J8 get a per-port current limit, or is the 7 A battery fuse the only protection? A9 (#503) gives him the judged numbers. Ask him; do not order `4424` until it is answered.
1. **`AET-WO-4424`, U30's rail side, tapped by its own sense net.**
   - It is a sense net joined to `VDD_3V3_RF` by a net tie at U30.1, plus 4423's A6 (Sentinel-03 binds U30) and A7 (U31.B's drop-bounded credit).
   - Until it lands, `verify --fab-out` on the bound board refuses by `monitor_untapped` (rail side), and that is correct.
   - The work order is `docs/work-orders/AET-WO-4424.md`. Its base is `main` now.
2. **`4419`, `4420`;** `4417`'s e–g after Tviburi's next stage (roadmap §5, "Next").

## What is open

- **Roadmap §7.1 has 79 rows, each with an owner.** Start with the ones that name `4423`, `4424`, the GH ports, the fill the keep-outs give up, the `RUL-12` guard, and OSH Park's core.
- **Architecture's open questions** (`OQ-…`) are listed in `docs/architecture.md`.
- **External audits** and the project's responses are in `docs/reviews/`. The latest are `2026-11-30-fable-audit` and `2026-12-14-cx`.

## Traps specific to this repository

- **The board's fill is KiCad's, under the board's own rules.** `aethelgard check fill` measures it exactly as `fab` plots it. Don't measure a fill outside `check drc`'s prepared copy (`AET-WO-4423` A3b).
- **The zones' 0.5 mm is KiCad's default zone clearance, not the engine's.** It governs about 66 mm² of Sentinel-03's F.Cu fill, which the engine does not model; that errs safe. See F42, and FEEDBACK §B for the options measured.
- **Every board other than the one a change targets stays byte-identical** (`INV-08`). Every stage proves it with a hash list, with `check drc` on each.
- **Emit is slow on Sentinel-03:** about 48 s per emit, and `extract` on the planted bound board about 15 minutes. Budget CI and local runs accordingly. `ci/tools-only.tsv` keeps the heaviest targets out of `gates`.
- **CI's expectations for Sentinel-03 come from one file** (`ci/expect/sentinel-03.json`, `RUL-22`). The fill's come from `ci/expect/s03-bound-fill.tsv`, written by `check fill --rows`. Update them deliberately, never to make a run pass.

## Evidence and where it lives

- **Rulings a live document cites by time:** quoted in that work order's FEEDBACK, under `## Rulings quoted (2026-12-20)` (the handover sweep, #506). Rulings the owner gave outside the builders' message files are stated in the line that cites them, not quoted.
- **Measurements a ruling relied on:** `spike/<work order>/` (predictions, results, stops), committed with each stop.
- **Held vendor documents** (datasheets, the fab's answers) are pinned by sha256 in the repository. The files themselves are held outside it, on the build host, and are never committed when their licence forbids it.
- **How CI ran:** the PR's checks, and the timings each FEEDBACK section reports.

## First task for a new architect: the audit

Before ordering any work, read the repository and write a dated audit, `docs/reviews/<date>-<auditor>.md`, in the shape of the earlier ones in `docs/reviews/`.

**What it covers:**
- where the code and the documents disagree;
- where a ruling is cited but not recorded in the repository;
- what a cold-start user would trip over (`README.md` Quickstart, crates.io);
- which tests pin nothing;
- what in §7.1 is mis-owned or stale;
- your view of the next three work orders.

**How it is done:** the audit is read-only. It builds and runs what it needs in the pinned image and changes nothing. The outgoing architect and the owner answer it in a `.response.md` beside it, as the earlier audits were answered.
