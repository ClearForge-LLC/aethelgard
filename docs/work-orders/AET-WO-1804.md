# AET-WO-1804: the ordered board's verdict, and a quickstart that reaches `verify` (audit D2, D4)

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** live `main`. **Branch:** `wo/aet-1804-d2-d4`.
**Author:** Claude (architect) · **Builder:** next free Aethelgard builder, standard tier.
**Cadence:** a measurement (step 0, posted, then ruled), then one PR.

**Why.** The 2026-11-30 audit's D2 and D4 (both high, unbacked claims) are named as known limits in `RELEASE-0.4.0.md`. Its D3, the README image pin, was closed with 0.4.0's release follow-up.

- **D2:** "The verdict behind the only ordered board is not in the repository. Its manifest is written by the path that skips a gate (V4), and the committed ELF is not the ELF that was ordered." The audit's fix: "Commit the verdict JSON beside the manifest, plus the frozen as-ordered verdict and ELF hash."
- **D4:** "The one-sentence promise is not reachable from the README." The quickstart runs `emit`, `check erc`, `check drc` and a refused `solve`, and never `verify`. The audit's fix: "Add a second CI-run block: `verify --spec --scenarios` in the image, one verdict printed."

> **What this is.**
> 0. **Step 0, a measurement, posted before any build.**
>    - **D2:**
>      - Can the verdict behind `fab/sentinel-01-bench/ORDERED.sha256` be recovered? Look for the as-ordered verdict, its `verdict_sha256`, and the ELF that was ordered: in CI artifacts while retained, in git history, and in `BENCH.md`'s record.
>      - Say exactly what can and cannot be recovered, with the commit and run ids.
>      - **If it cannot be recovered,** say so. The fix then is a committed statement saying what was ordered, from which commit, and what was not kept. Never a reconstructed verdict presented as the original.
>    - **D4:**
>      - The smallest `verify --spec --scenarios` run that prints one verdict in the engine image.
>      - Its wall time on CI's runner, against `quickstart.yml`'s 30-minute timeout.
>      - Whether it needs the tools image (Renode) or runs in the engine image alone.
>      - **A block that needs more than the engine image is a stop:** post it.
> 1. **The build, as ruled:**
>    - D2's committed verdict or statement, beside the manifest;
>    - D4's second quickstart block, run by `quickstart.yml` the same way as the first, between its own markers.
>
> It is NOT:
> - a change to any ordered byte (`ORDERED.sha256` holds);
> - a change to `verify`.

## Acceptance

- Step 0 posted and ruled.
- `quickstart.yml` runs both blocks green on the PR and on main's image test.
- `ORDERED.sha256` holds.
- `RELEASE-0.4.0.md`'s D2 and D4 lines are marked closed in the next release's notes.

## Flag and stop

- D2's verdict can be recovered only partly. Post what can be.
- D4's block needs more than the engine image, or runs past the timeout.
