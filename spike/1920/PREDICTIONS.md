# AET-WO-1920 — predictions, written before any measurement

2026-11-30, on `main` `e4b32485`, before the census ran and before any CI log was read. The only numbers seen are the committed CI weights (`ci/test-weights.tsv`, `ci/colocate.tsv`: about 17,900 CI seconds summed by binary), the audit's addendum (a 4-core run, 62 binaries) and the work order's grounds. Each prediction says what would falsify it.

## The census (pinned tools image on Furnace, one binary at a time, `with-tools`)

- **P1. Total.** The binaries' summed wall time at 6 test threads is 8,000–12,000 s, about half the CI weights' sum: CI's 4-vCPU runners run about 1.5–2.5× slower per binary than Furnace (`AET-WO-1310`'s factor 2.8 and `1918`'s 1.7 bracket it). Falsified outside that range.
- **P2. Concentration: the cost is not spread thin.** At least five binaries each take over 5 % of the total, and the top ten take over 55 %. So §7's "spread thin" stop does not fire. Falsified if fewer than three binaries pass 5 %.
- **P3. The top ten by Furnace wall time** are drawn from: `board_tier2`, `twin_tier2`, `against_fab_tier2`, `supply_tier1`, `four_layer_fab_tier2`, `verify_2k2_tier2`, `pour_ladder_tier1`, `outline_tier1`, `attribute_seeded`, `boot_tier1`, `fanout_tier1`, `verify_47k_tier2`. At least eight of the ten measured top ten are in this list.
- **P4. Peak memory.** Summed resident memory of the binary and its children:
  - `supply_tier1` is the highest of all tier-1 binaries, 10–20 GiB at 6 threads (the whole-workspace runs at 16 GiB were killed there, `4417b` F15);
  - the Kani-heavy tier-2 binaries (`twin_tier2`, `board_tier2`, the `verify` blocks) peak at 5–9 GiB, bounded by `ci/kani-ceiling`;
  - at least 75 % of binaries peak under 2 GiB;
  - at 4 threads, `supply_tier1`'s peak falls by at least 25 %.
  Falsified if any binary other than `supply_tier1`, `supply_four_layer_tier1` or a Kani or `verify` binary passes 8 GiB.
- **P5. The cgroup's `memory.peak` reads above the summed resident memory** for binaries that read or write large files (page cache), by up to a few GiB. The ranking uses the summed resident memory.

## Where the cost goes, and what repeats

- **P6. Sentinel-03's emit is the single largest repeated input.** The same spec bytes with the same arguments are emitted in at least six binaries, and inside at least two binaries (`outline_tier1`, `hot_plug_tier1` or `fanout_tier1`) more than once with no `OnceLock`.
- **P7. The tier-2 `verify` blocks** (`against_fab_tier2`, `four_layer_fab_tier2`) spend at least 80 % of their time in `verify`'s prove gate (CBMC) and the campaign, not in emit.
- **P8. `board_tier2`'s time is queue time** behind its lock, the sum of serial KiCad and Kani steps; it shares no input that another binary computes.

## The candidate savings (predicted, CI seconds per run)

- **P9. An on-disk emit memo** keyed by sha256(CLI binary) + sha256(spec bytes) + arguments, shared across the binaries of one shard: 1,500–3,000 CI s per run across the tools shards. It saves nothing for the determinism tests, which stay un-memoised.
- **P10. A per-binary `OnceLock`** where tests recompute one emit: `outline_tier1` falls by at least 40 %.
- **P11. Refusing `supply_tier1`'s `a_limit_on_a_domain_the_load_does_not_use_is_refused` before the extract:** about 2,000 CI s of that test's cost, if the refusal's inputs (the declared limits and the loads' domains) are all known from the specification and emit's solved topology. The refusal then reports the same finding.
- **P12. `debug = "line-tables-only"`** cuts `target/` by 50–75 % and each shard's unpack and setup by at least a third. It changes no test outcome.
- **P13. Splitting the 1,715 s `against_fab_tier2` block** brings every planned shard under 1,006 s; the shard holding the shared `--fab-out` verify stays the floor.
- **P14. After the ruled savings, no tools shard passes 20 minutes** on this work order's CI, except one named floor at most.

## The flakes

- **P15. `attribute_seeded`'s `ANSWER` lines**, moved onto libtest's captured stdout (or into a file the test reads back), never reach the shard log between another test's lines, so `ci/shard.sh`'s parser has nothing to refuse. No assertion moves.
- **P16. `replay_is_linear_in_events`** can count the replay's work (events folded, records written) instead of timing it, with a bound as tight as today's 15× or tighter.
- **P17. The reaper test** can wait on the reaped process's exit (the event) instead of a deadline, and then passes on a loaded runner without a looser bound.
