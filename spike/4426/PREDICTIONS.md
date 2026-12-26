# AET-WO-4426 step 0: predictions, committed before any measurement

Base: `main` 1960a66f. Written 2026-12-25 from the work order's table and a reading of the code, before `spike/4426/runs.sh` or any throwaway pass ran. Each line has an expected value and the reason. A measurement that misses is reported as missed (`docs/process.md` §3), never re-predicted.

The six blocks' families were read from the code, not measured. These are the shared once-per-process cells, by `file:line`, in `crates/aethelgard-cli/tests/`.
- `supply_tier1`:
  - S03_BOARD (`:34`, a CLI `emit` of Sentinel-03) is read by `:79`, `:135`, `:172` and `:258`.
  - UNSPLIT_BOARD (`:67`) is read by `:241`.
  - UNBOUND_BOARD (`:61`) is read by `:571`.
  - `:288`, `:354`, `:393`, `:438` and `:513` read no cell. The first four each run a private emit and extract.
- `supply_four_layer_tier1`:
  - S024L_BOARD (`:33`, an emit) is read by `:136`, `:160` and `:242`, and by `:48` through S024L_GATED (`:40`, an extract of that board).
  - `:344`, `:546`, `:696`, `:733` and `:787` read no cell.
- `via_ring_tier1`:
  - S03_EMITTED (`:65`) and S03_EXTRACTED (`:72`, which reads it) are read by `:113`, `:310`, `:380` and `:605`.
  - `:155`, `:484`, `:507`, `:528`, `:549` and `:575` read no cell. Five of them run private emits; `:507` runs three.
- `outline_tier1`:
  - EMITTED (`:42`, `common::verify::Shared`, an in-process emit of the ladder's eight routings) is read by `:104`, `:423`, `:447` and `:893`.
  - Nine tests read no cell. Among them is `:534` `each_size_sample_places_…`, which runs six private in-process emits.
- `pour_ladder_tier1`: no cell. Each of its three tests runs its own emits (`:111` runs two).
- `readiness_tier1`:
  - BASE (`:44`) and UNBOUND (`:83`) are in-process solves. C_BOARD03 (`:377`), C_BOARD03_UNBOUND (`:384`), C_BOARD03_BOUND (`:655`) and C_BOARD01 (`:395`) are emits.
  - `:671`, `:757` and `:832` each read two of the three Sentinel-03 emits, so those three are one family.
  - BASE joins that family to the spec-only tests. Counting BASE and UNBOUND as free (a solve, under a second), the parts are:
    - the emit group: 11 tests;
    - the spec-only group: 13 tests;
    - `:507` (C_BOARD01);
    - `:278` (no cell).
- `board_tier2` `each_size_sample_passes_every_gate_or_is_refused_by_name` (`:2037`) reads no cell and holds `ONE_AT_A_TIME`. It runs five samples, each through validate, generate, emit, two ERCs, two DRCs, support and extract.

So the cost a block shares is one or two emits, plus one extract in two blocks. Most of a block's time is its tests' private emits and extracts running at once. A split is the parts above, each part's shared cell paid once per part.

## 1. The table, re-taken (`spike/4426/runs.sh`, the last 10 completed `ci` runs on pull requests, the last 10 on main, and the `tools-image` runs among them)

| Figure | Expected | Why |
|---|---|---|
| Wall of a green code run | 45–76 min, median 57–65 | The architect's 17 runs: 41.1–75.7, median 62.2. Nothing on main has changed the shards since. |
| What ends last on a green code run | A tools shard on at least 8 of every 10 | 15 of 17. `bench-package-s03` (median 42.3) ends last only when the shards are fast. |
| The slowest shard's test step | 30–50 min | 31.6–50.0. The same six indivisible blocks set it. |
| The median shard's test step | 12–16 min | 12.5–15.7. |
| Their ratio | 2.0–3.6 | 2.2–3.6. |
| `tools-build` | 5–7.5 min | 5.3–7.4. |
| The median shard's queue in a run | 0–16 min, median of runs 1–4 | 0.1–15.4, median 2.5. It is longest when runs overlap. |
| The worst single shard's queue | 10–30 min | 29.3. |
| Most jobs waiting at once, this repository | 20–45 | Two runs of 27 jobs and one `tools-image` run of 20+ shards can overlap. |
| Most jobs running at once, this repository | 30–50 | 45. |
| Docs-only runs in the sample | 0–3 of the 20 | Docs PRs are a minority (#533 was one). Their wall is 2–7 min. |

## 2. The throwaway alone pass (REFIT RULE 1: each name in its own invocation, one thread; libtest's `finished in` for that test's binary)

An alone time includes the test's cells, so each reader of a shared cell pays that cell alone.

| Test, or class of test | Expected alone | Why |
|---|---|---|
| `supply_tier1` `:172` (8 or more extracts on S03_BOARD) | 700–1,600 s, the block's heaviest | Eight Sentinel-03 extracts, one thread of libtest (each extract is itself threaded). |
| `supply_tier1`'s other S03_BOARD readers, UNSPLIT and UNBOUND readers | 150–600 s each | One emit plus one or two extracts. |
| `supply_tier1`'s private emit-and-extract tests (`:288`, `:354`, `:393`, `:438`) | 150–600 s each | The same work, on a two-layer fixture or Sentinel-02. |
| `supply_tier1` `:513` | under 5 s | In-process, no tool. |
| `via_ring_tier1` `:380` (emit, extract, vias) | 300–900 s | Its shared emit and extract. |
| `via_ring_tier1` `:507` (three private emits) | 400–1,200 s | Three emits. |
| `via_ring_tier1`'s other emit tests | 150–500 s each | One emit each, some with an extract. |
| `via_ring_tier1` `:155` | under 5 s | Reads files. |
| `outline_tier1` `:534` (six in-process emits) | 600–1,500 s, the block's heaviest | Six emits on one thread. |
| `outline_tier1`'s EMITTED readers | 150–500 s each | One in-process emit, eight routings. |
| `outline_tier1`'s private-emit tests | 100–500 s each | One emit or placement. |
| `outline_tier1`'s validate tests (`:192`, `:210`) | under 5 s | No emit. |
| `pour_ladder_tier1`, each of three | 250–700 s, `:111` the highest | Its own emits, eight rungs each. The block is 1,125 s with all three at once. |
| `supply_four_layer_tier1`'s S024L readers | 100–600 s each | One emit plus extracts on s024l. |
| `supply_four_layer_tier1` `:546`, `:787` | 100–400 s each | Extracts on a committed fixture. |
| `supply_four_layer_tier1` `:344`, `:733` | under 30 s | In-process only. |
| `readiness_tier1`'s emit-group tests | 60–250 s each | One to three Sentinel-03 emits. |
| `readiness_tier1`'s spec-only tests, `:278` | under 20 s each | A solve. |
| `readiness_tier1` `:507` | 60–200 s | One Sentinel-01 emit. |
| `board_tier2` `each_size_sample` | 800–2,000 s | 835–1,966 s by lock order. Alone, it waits on nothing. |
| `emit_tier1` `every_motor_net_carries_…` | 80–320 s | Row 81.8, worst 308. |
| `hot_plug_tier1` `the_declared_bulk_capacitor_…` | 120–350 s | Row 123.9, worst 342. |
| `twin_tier2` `m1_a_core_that_slept_without_its_boot_word_…` | 10–110 s | Row 9.8, worst 108. |
| `twin_tier2` `the_serial_dshot_9600_board_…` | 5–50 s | Row 4.7, worst 48. |
| `board_tier2` `radio_planted_boards_are_refused_by_name` | 66–150 s | Row 66.4, worst 142. |
| `twin_tier2` `battery_sag::sentinel_03_s_campaign_…` | 400–650 s | Row 414.5, worst 614. |
| The pass's cost | 400–750 runner-minutes for its shards, every shard's step under 50 min | About 80 invocations. The alone times above sum to about 25,000–40,000 s, plus about 30 s of start-up per invocation for the 194 binaries `--workspace` starts. |

## 3. Each family in one process (one throwaway shard per family, the shard's default threads)

| Family | Expected | Why |
|---|---|---|
| `supply_tier1` S03_BOARD (`:79`, `:135`, `:172`, `:258`) | 600–1,500 s | `:172` dominates. The emit is paid once. |
| `via_ring_tier1` S03_EMITTED and S03_EXTRACTED (`:113`, `:310`, `:380`, `:605`) | 300–1,000 s | One emit and one extract, shared. |
| `outline_tier1` EMITTED (`:104`, `:423`, `:447`, `:893`) | 200–700 s | One in-process emit, shared. |
| `supply_four_layer_tier1` S024L (`:48`, `:136`, `:160`, `:242`) | 300–1,100 s | One emit and one extract, shared, plus extracts per cap. |
| `readiness_tier1`'s emit group (11 tests) | 200–600 s | Three emits, shared. |
| `readiness_tier1`'s spec-only group (13 tests) | under 60 s | Solves. |
| Any family's board alone past 25 min (Q3) | none | The shared cells are emits and one extract, each a few minutes. The floors are single tests: `supply_tier1` `:172`, `outline_tier1` `:534`, `via_ring_tier1` `:507`, and `each_size_sample`. |
| A split's parts summed against the block | more runner-seconds than the block by 0.5–2× the block | Parts run on one thread, the block on four: the sum is CPU time, the block is wall time. This is not the stop condition, which is the excess over one board's cost per extra part: the parts' sum against the block's in-process time at the same thread count is not measured here. |

## 4. The plan (`shard.sh assign` on the measured weights)

| Figure | Expected | Why |
|---|---|---|
| At 20 shards, the largest unit | 800–2,000 s: `each_size_sample` or `supply_tier1` `:172` | The singleton floors above. |
| At 20 shards, the slowest planned shard | the largest unit, over the mean | Every other unit fits by LPT. |
| At 20, the mean planned shard | 950–1,250 s | Today 965 s, plus the blocks' parts weighed one by one. |
| At 16 | mean 1,200–1,550 s; slowest the larger of the mean and the largest unit | Five shards' tests spread over four. |
| At 24 | slowest the largest unit, as at 20 | The floor does not move with the count. |
| The modelled wall at 20 (the work order's cap model, slowest step capped at the plan) | mean 49–55 min, from 60.8 | 25 min cap: 50.8; 20 min: 48.6. |

## 5. Item 5 (Q2)

| Figure | Expected | Why |
|---|---|---|
| Of the last 10 merges to main, squash trees equal to `git merge-tree` of the PR's final head on the base its last green run tested | 8–10 | Squash merges of up-to-date branches. The architect's two were equal. A PR merged after main moved past its last run's base is unequal. |
| Of those 10 merges, main runs cancelled while pending (no main run of their own) | 1–3 | Two in the architect's 24 h. A pending run is replaced whenever two merges land within one run. |
| The `route` job's permissions it needs | `actions: read`, `pull-requests: read` | `commits/{sha}/pulls` and `actions/runs`. |

## 6. After the build (the PR head's last three green runs, by `runs.sh`)

| Figure | Expected | Why |
|---|---|---|
| The slowest shard's test step | 20–28 min | The largest unit, weighed at its worst in-shard time. |
| The wall | 45–56 min | Item 1's model. |
| The job that ends last | `bench-package-s03` on at least 1 of 3, else a shard | 42.3 min median. |
| The median shard's queue | as the table above | No change to the shared queue until item 5 merges. |
