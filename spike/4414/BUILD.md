# AET-WO-4414 (2) and (3): what was built, and the gain

Built to the ruling of 2026-11-29T01:46Z:
- Q1: R1 yes, and O1 dropped with R1b, O4, O3 and the hoisting.
- Q2: R2, with its cross-check and planted mutants.
- Q3 (b): no new test in `gates`.
- Q4: a FEEDBACK row, and per-rung work and rip-ups made a checked fact.

## The source changes: `crates/aethelgard-eda/src/route.rs` only

| | change | saving on Furnace (Sentinel-03, wall / CPU) |
|---|---|---|
| **R1** (`c6df6532`) | `Router::rip` is split into `unlay` (the copper and its corridors taken up) and the rebuild. The net queue's rip-up event unlays the net and each blocker, then rebuilds the maps once, after the last. Nothing between reads them. | 124.0 → 86.5 s / 500 → 347 s. The prototype (`STOP.md`) measured 124.0 → 86.0. |
| **R2** (`9d143b42`) | The rebuild is incremental (`Router::refresh`):<br>• `unlay` marks dirty every node its edges' and vias' claims reach (`edge_box`, `via_box`), and resets the net's junction to its fixed nodes.<br>• `refresh` restores the dirty nodes from the bare maps, then re-claims, clipped to them (`claim_within`), every remaining edge and via whose box meets a dirty tile of 16 × 16 nodes.<br>• `rip` (the zone loop) and the queue's event both refresh. `prune`'s one caller keeps the full `remap`. | 86.5 → 66.1 s / 347 → 261 s, one run each. 4 cores: 116.9 → 84.6 s. |

**Why no byte can move.**
- `claim` is a join: FREE, then one owner, then BLOCKED. It is commutative and idempotent, so a node's value is its bare value joined with every claim covering it, in any order.
- A taken-up claim covers only nodes inside its box, and every such node is dirty. So:
  - a node that is not dirty keeps its value;
  - a dirty node is rebuilt from its bare value and every remaining claim that covers it. Each such claim's box contains the node, so that claim meets a dirty tile.
- Only a net's own vias mark its junction's `near`, and an unlaid net has no via left. So `near` reset to `fixed` is exact.
- The router's work count is not touched: the search reads the same maps.

**The reduction pass, measured:**
- **R1's batching under R2** (R2 with the queue's per-net `rip` calls back) costs 1.3 % of CPU on two pairs (264.5 against 261.0 s) and 1.0–1.5 % of wall (67.2/66.2 s; 92.9/92.0 s on 4 cores). That is just over the 1 % floor, so it stays.
- **R2's tile filter is part of R2 itself.** It is what keeps the re-claim from walking every remaining claim's nodes.
- **Nothing else was added:** no cache, no parallel step, no new dependency, no `unsafe`.

## The proof that no byte moved

- **`HASHLIST.md`:** every `examples/*.json` before and after, identical. Every emitted file, stdout, stderr and exit code matches, and so does every router's (rung, work, rip-ups). R1 alone is identical too. On Sentinel-03 that includes step 1 rung 3, refused at the work bound by 354,553,579 against 350,000,000 (Q4): its work count is unchanged.
- **`XCHECK.md`:**
  - **The cross-check:** after every refresh on every example, the incremental maps equal the full rebuild: 2,405 queue events on Sentinel-03, and 65 queue and 30 zone events on the small boards.
  - **The mutants:** `edge-short` and `via-reach` fail it on all five routed boards, and `near-kept` fails it on Sentinel-03, the only board with a junction rule. `no-refresh` (the R1 mutant) gets every routed board refused.
- **`fab/`:**
  - `fab/sentinel-01-bench/ORDERED.sha256` holds 10 of 10. Its package's input (Sentinel-01's emit) is identical, and CI's `bench-package` job derives the package again on this PR.
  - `fab/sentinel-03` has no package (withdrawn, `4413` D6), and `bench-package-s03` asserts its refusals.
- **Determinism:**
  - Sentinel-03's emit gave `43068383…` on every after run: 6 timed (part (3)), 2 single, and the hash-list runs.
  - `emit_tier1` passes with `--test-threads 1` and `2` (`gates.log`).

## The gain (part (3)), Furnace, Sentinel-03, three runs each, before and after alternated

- **Before:** `main` `c7b975bd`, a clean archive build. **After:** `9d143b42`. Both are the `dev` profile, as `gates` spawns it. `data/runs.tsv` rows `p3-*`.
- **The host:** load 2.9–5.0 from other sessions, no container, 42 GiB available.
- **A bad first set is in `runs.tsv` as `p3bad-*`.** Its "before" binary was stale: a `git archive` tree with old mtimes, in a shared target, linked the previous build's eda crate, and it ran at R2's speed. It was found from its timing and from its md5, which matched `bin-r2-norl`. The binary was rebuilt with touched sources, and the "before" hash list was taken again.

| | before | after | Δ |
|---|---|---|---|
| 20 cores, wall | 125.01, 123.91, 124.49 s (mean 124.5) | 66.19, 66.14, 66.01 s (mean 66.1) | **−58.4 s (−46.9 %)** |
| 20 cores, CPU | 505.2, 503.4, 503.6 s | 264.8, 264.6, 265.0 s | −47.5 % |
| 4 cores (`taskset 0-3`), wall | 166.47, 166.82, 165.47 s (mean 166.3) | 83.65, 80.38, 89.64 s (mean 84.6) | **−49.1 %** |
| max RSS | about 1.01 GB | about 0.97 GB | −4 % |

- **The goal, at or below about 105 s, is met: 66.1 s.** That is also below spec 31's 89.8 s, so the `4413` increase is removed with room to spare.
- **By stage:**
  - All of the saving is inside S7 (the net queue), and all of it is in rebuilding the maps. Router work and rip-ups are identical, so `search` did the same work.
  - Part (1)'s spans put `remap` at 250 s of CPU before. Part (1)'s R1 prototype measured 97 s of CPU in it after R1.
  - With R2, the CPU drop of 86 s leaves about 11 s. That last figure is inferred from the CPU totals; no span build of R2 was made.
- **`gates`, predicted:** the three binaries are 880 s, normalized, of #419's 1,831 s. Each is about 98–99.9 % one Sentinel-03 emit. At −49 % on 4 cores, that saves about 430 s, so 1,831 → about **1,400 s**, against 4310a's 1,517. This PR's CI run is the measurement (FEEDBACK).
