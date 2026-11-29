# AET-WO-4416 — a monitor is credited only when it is bound at its part

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** `main`, named in the kickoff.
**Branch:** `wo/aet-4416-monitor-binding`.
**Author:** Claude (architect) · **Builder:** strong tier, with a full adversarial pass and a reduction pass.
**Phase:** P4, after slice D, written 2026-11-29. **Cadence:** a measurement and a stop, then the build.
**Pace:** at most two builders. `AET-WO-4415` runs beside you in `supply.rs`, the router and pours. Stay in readiness, `power.rs` and the schematic's power drawing where you can, and merge `main` before touching a file 4415 has changed.

**Grounds.**
- **Roadmap §7.1, "A monitor is credited only when it is bound at its part."**
- **`AET-WO-4413` A1, ruled 2026-11-27T21:31Z (i).**
  - U32 (TPS3839G33) sits on `VDD_3V3_RF` and drives U30's `EN` and U31's `OE`.
  - The credit first built for it rested on a placement that was claimed and not built. It was reverted.
  - Readiness now names U30 and U31.B: "monitored by U32, but U32 does not sense at U30's pin; the drop between is not bounded."
  - The ruling: the monitor is owned by the part, as U13 is, with its sense and ground tapped at the part's pads. The floor rule credits only a monitor tapped there.
- **`power.rail_monitors`** (specification 32, `4413` D2) declares monitors today. Readiness credits a monitor only for its own pins (4413 FEEDBACK, "every part it drives is named").
- `INV-03`, `INV-05`, `INV-06`, `INV-07` (**the credit comes from the copper, never from the declaration**), `INV-08`.

> **What this is.**
> - **(1) Measure first.** Commit predictions in `spike/4416/PREDICTIONS.md`.
>   - **Today's credit:** how readiness and the floor rule credit a monitor now (`power.rs`, `supervisor`, readiness). Which board facts each one reads: the declaration, the schematic, or the read copper.
>   - **Binding, defined:**
>     - "Owned by the part" in the specification. Is it a field on the monitor's row naming the part it guards, or the part's own row naming its monitor? Lean to the one that can't name a part the monitor doesn't drive.
>     - "Tapped at the part's pads" on the copper: the monitor's sense pin and its ground reach the guarded part's supply and ground pads with no current-carrying segment between, read from the routed board. Say how `extract`'s connectivity proves it.
>   - **The drop it removes:** with a bound monitor, the rail's minimum is read at the guarded pin. Say which existing figure (the release floor, the supervisor window) changes, and how.
>   - **Placement:** does a bound monitor need a placement rule (the monitor beside its part)? Or can the router tap it at a distance by a dedicated sense trace? A dedicated sense trace is a Kelvin connection, and carries no load current. Name which one the copper model can certify.
>   - **A fixture with planted cases:**
>     - a monitor bound correctly: credited;
>     - a monitor far from its part with no Kelvin tap: not credited, refused by name;
>     - a monitor sensing the wrong net: refused by name;
>     - a monitor declared bound whose copper doesn't tap the pads: refused by name (the declaration is not believed).
>   - **Stop** with the definition, the table, the options and your leans.
> - **(2) Build to the ruling.** The field (if one is needed) goes in `aethelgard-ir` (`INV-01`), with the version bump named. Every existing board is byte-identical, except version-derived lines, each file listed (the `1802` precedent).
>
> It is NOT:
> - Sentinel-03's board change (the board follow-up adopts the binding, with U32 placed and tapped);
> - a change to the supervisor window's figures or to `4310`'s readiness rules, beyond crediting a bound monitor;
> - the ground split (`4415`).

## 1. Build

1. **(1).** Stop with the definition, the table, the options and your leans.
2. **(2), to the ruling.**

## 2. Acceptance

- **Every planted case** credits or refuses by name, each with a mutant per branch.
- **The credit is read from the copper:** a declaration whose copper doesn't tap is refused.
- **Every existing board is byte-identical,** by a hash list, except named version-derived lines. `ORDERED.sha256` holds 10 of 10.
- **Sentinel-03 is still refused** by readiness for U30 and U31.B: it adopts the binding in the board follow-up, not here.
- **CI is green.** `ci/shard.sh plan` passes before every push.

## 3. Fences

- **Fence:**
  - `aethelgard-ir` (the binding, its validation, the version bump);
  - readiness and `power.rs`;
  - `extract`'s reading of a tap;
  - the schematic's power drawing;
  - fixture boards and their tests;
  - `spike/4416/`;
  - `docs/work-orders/AET-WO-4416*`.
- **Not:**
  - `examples/sentinel-03.json` and `fab/`;
  - `supply.rs`'s charge, the router and pours (4415's), except a read-only tap check agreed at the stop;
  - the steering documents.
- No `unsafe`.
- A new dependency is a stop.
- One PR, left unmerged. Write `~/.cache/aet-4416/pr-title-body.md`.

## 5. Adversarial pass, full

- **A credit taken from the declaration:** the monitor row says "bound" and the copper doesn't tap.
- **A tap that carries current:** the sense joined to the supply through a segment that also feeds a load, so the drop is still there.
- **A monitor credited for a part it doesn't drive.**
- **An existing board moving a byte** by a default where the field is absent.

## 7. Flag-and-stop conditions

- **After (1),** with the table.
- **Binding needs a placement rule the placer can't express.** Name the dependency on `AET-WO-1325`.
- **The copper model can't certify a Kelvin tap.**
- **Any existing board moves a byte,** beyond named version-derived lines.
- **A figure the work needs is held nowhere.**
