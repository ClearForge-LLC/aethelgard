# AET-WO-1803: the measurement (§1 step 1)

**Builder:** `aet4415` (Claude Opus 5.5). Worktree `/scratch/forge/aethelgard-1803`, branch `wo/aet-1803-release-0.4.0` from `main` `70a56517` (#577).
**Measured:** 2026-12-29 on Furnace, under `capped-run`, in the tools image `container/IMAGE` of `70a56517`. Evidence: kit `aet-4424-cache/1803/`.
**`main` since:** #578 (`AET-WO-4434`'s documents) and #579 (`AET-WO-4433`, `5d835ea4`) merged after this base. Neither moves a version byte or a dependency (§4).
**The trial bump:** `0.4.0-dev` → `0.4.0` on a local branch `local/1803-bump-trial` (`bf4c7b61`, never pushed): `Cargo.toml` 11 lines (the workspace version and 10 sibling requirements), `Cargo.lock` 11 entries (`cargo update --workspace --offline`), nothing else. Its runs are the "measured" rows below.

Each claim is marked **[measured]** (run here, today), **[read]** (read from the files or from GitHub), or **[derived]**.

## 1. crates.io, 2026-12-29 15:51Z

**[measured]** `https://crates.io/api/v1/crates/<name>` and `…/<name>/<version>` for each of the eleven publishable crates (`cargo metadata --no-deps --locked`: every workspace member without `publish = false`):

| crate | the crate | 0.3.0 | 0.4.0 |
|---|---|---|---|
| `aethelgard-ir`, `-kicad-lib`, `-renode-models`, `-svd-hal`, `-eda`, `-chaos`, `-twin`, `-evolve`, `-pincheck`, `-hwdef`, `-cli` | 200 (each) | 200 (each) | 404 (each) |

- **No crate is new.** The token needs `publish-update` only, not `publish-new`. 0.3.0 brought the last new name, `aethelgard-hwdef`.
- **0.4.0 is free** on every crate.
- **The crate set is 0.3.0's eleven** [read]. No crate was added or removed since `ec440f71`.

## 2. The publish order against today's graph

**[measured]** From `cargo metadata --no-deps --format-version 1 --locked` at `70a56517`, each crate's normal `aethelgard-*` dependencies:

| # (`docs/releasing.md`) | crate | needs |
|---|---|---|
| 1 | `aethelgard-ir` | none |
| 2 | `aethelgard-kicad-lib` | none |
| 3 | `aethelgard-renode-models` | none |
| 4 | `aethelgard-svd-hal` | ir |
| 5 | `aethelgard-eda` | ir, kicad-lib |
| 6 | `aethelgard-chaos` | none |
| 7 | `aethelgard-twin` | chaos, ir, renode-models, svd-hal |
| 8 | `aethelgard-evolve` | chaos, svd-hal |
| 9 | `aethelgard-pincheck` | ir |
| 10 | `aethelgard-hwdef` | ir |
| 11 | `aethelgard-cli` | chaos, eda, evolve, hwdef, ir, pincheck, svd-hal, twin |

- **`docs/releasing.md`'s order satisfies the graph.** Each crate's dependencies come earlier. The graph is the one 0.3.0 published in.
- **One edge is new since 0.3.0:** `aethelgard-eda`'s dev-dependency on `aethelgard-svd-hal` (`AET-WO-1325` Q4, the rename guard). It is path-only (`crates/aethelgard-eda/Cargo.toml:26`, `{ path = "../aethelgard-svd-hal" }`), so `cargo package` drops it from the published manifest, as it does `svd-hal`'s own dev-dependencies on the CLI and twin. It does not bind the order. Even if it did, svd-hal (4) comes before eda (5).

## 3. The workspace dry run, hermetic

**[measured]** On the trial bump, in a fresh cargo home and target directory on disk (`aet-4424-cache/1803/dry/`), with no token:
`CARGO_HOME=$d/home CARGO_TARGET_DIR=$d/target cargo publish --workspace --dry-run --locked`

- **Exit 0 in 76 s.** It downloaded 94 crates and compiled 126 (`dry-run.log`).
- It packaged and verified all eleven at `v0.4.0`. It then printed `Uploading aethelgard-<name> v0.4.0` and `warning: aborting upload due to dry run` eleven times.
- **Warnings:**
  - `package serde v1.0.229 in Cargo.lock is yanked in registry crates-io`, and the same for `serde_core` and `serde_derive` (§6).
  - Five tests are not in the published packages, as before (`ignoring test … not included in the published package`).
- As at 0.3.0, the workspace dry run orders the crates itself, so it does not prove §2's order. §2 does that from the graph.

## 4. What the bump moves

**[measured]** On the trial bump, in the tools image (`trial.log`, kit `1803/trial/`): the CI bench write, `diff -r` of its package against the committed one, and `cargo test --locked --offline --workspace --no-fail-fast` (tier 1).
- The CLI builds and prints `aethelgard 0.4.0 (commit unknown)`. The bench write exits 0 in 154 s.
- **Tier 1: 3,750 passed, 6 failed, in 208 test binaries, all of which ran** (208 `Running`/`Doc-tests` headers, 208 results). **Each failure is a pinned version byte**, listed below. No other test moved.
- **[measured]** `git grep -l 0.4.0-dev` outside `docs/`, `spike/` and `RELEASE-0.3.0.md` finds the same 20 files at `70a56517` and at today's `main` `5d835ea4` (#579). #578 and #579 move no version byte and no dependency. #579 adds one test to `aethelgard-eda`'s `exclude` list (`placement_search_4431.rs`), which is not a dependency.

**What the bump moves, per board and file:**

| board or surface | file | what moves | how it was found |
|---|---|---|---|
| (all) | `Cargo.toml` | 11 lines: the workspace version and the 10 sibling requirements | the trial's own edit |
| (all) | `Cargo.lock` | 11 entries | `cargo update --workspace --offline` |
| the CLI | `crates/aethelgard-cli/tests/validate_cli.rs:226` | `aethelgard 0.4.0-dev (commit ` → `aethelgard 0.4.0 (commit ` | failed: `version_prints_name_and_version` |
| the CLI | `crates/aethelgard-cli/README.md:698, 965, 1033, 1139` | 4 example outputs' `0.4.0-dev` | grep, as at 0.3.0 (no test reads them) |
| Sentinel-01 (bench) | `fab/sentinel-01-bench/package/FAB-NOTES.md:3` | `Generated by aethelgard 0.4.0-dev` → `0.4.0` | the bench write's `diff -r` |
| Sentinel-01 (bench) | `fab/sentinel-01-bench/package/MANIFEST.json:59, 61` | `verdict_sha256`; `files["FAB-NOTES.md"]` (`194a3cb7…` → `253c5db3…`, measured) | the bench write's `diff -r`. `verdict_sha256` also names the sandbox, so Furnace's value (`5aac320e…`) is not CI's. The committed one comes from CI's write dispatch on the bump branch, committed unchanged, as `AET-WO-1802` did (`1802.FEEDBACK.md:99`, `:122`) |
| Sentinel-01 | `crates/aethelgard-cli/tests/pour_ladder_tier1.rs:122` | the pinned sha256 of the emitted `sentinel-01-bench.kicad_pcb` (its `generator_version`): `465568c9…` → `38d902f4…` (measured) | failed: `a_board_with_no_buck_takes_step_0_and_moves_no_byte`. The comment at `:109` says "0.4.0-dev's here" |
| s024l (test board) | `crates/aethelgard-cli/tests/fixtures/s024l-split.kicad_pcb:4` | `(generator_version "0.4.0-dev")` | failed: `a_placed_power_ground_is_read_from_the_copper_and_written`. **New since 0.3.0** (`AET-WO-4415e`); the test's own `AETHELGARD_BLESS=1` rewrites it |
| Sentinel-01, -01-full, -02, -03, four-port, serial-dshot-9600, -9600-open | `crates/aethelgard-hwdef/tests/fixtures/*.hwdef.dat:1` (7 files) | `generated by aethelgard-hwdef 0.4.0-dev` | failed: `each_board_generates_its_committed_file` (hwdef) and `each_ci_board_generates_its_committed_file` (CLI) |
| Sentinel-03, serial-dshot-9600, -9600-open | `crates/aethelgard-hwdef/tests/fixtures/*.defaults.parm:1` (3 files) | the same header | failed: `a_dshot_board_carries_its_mot_pwm_type_in_defaults_parm`. Ruled at 1802 (`1802.measure.md:19`, row 4b): a firmware built from one engine's hwdef is refused by another's `check pinout`, naming both versions |

- **Sentinel-03's package moves nothing committed.** It is not committed: CI writes and judges it on every change (`AET-WO-4424`). 0.3.0's bump moved `fab/sentinel-03/package`, which is gone.
- **A guard the bump must pass:** `run::tests::a_release_admits_no_previous_set` (`AET-WO-5108`) fails a non-`-dev` version while `run::PREVIOUS_SETS` admits an earlier tool set. It passed on the trial, and `PREVIOUS_SETS` is empty at `5d835ea4` (`run.rs:309`) [measured]. A PR that moves the image before the bump would have to empty it again.
- **`ci/expect/*` holds no version** [measured: none of the 20 files is under `ci/`].
- **Not moved,** as at 0.3.0:
  - `crates/aethelgard-cli/src/rebind.rs:920`, a unit test that holds versions as data;
  - `pinout_tier1.rs:326` and `pincheck/src/elf.rs:1125`, comments that tell the history (`0.3.0 to 0.4.0-dev`);
  - pincheck's own `sentinel-03` firmware fixtures, the record of a 0.2.0 ELF (their tests passed on the trial);
  - `docs/`, `spike/` and `RELEASE-0.3.0.md`.
- **The bump commit will therefore touch 2 manifests, 2 test sources, the CLI README, 1 board fixture, 10 hwdef fixtures and the bench package's 2 files**, then tier 1 again with the 6 tests passing.

## 5. `ORDERED.sha256`

**[measured] The bump moves no `ORDERED.sha256` byte.** That stop does not fire.
- `fab/sentinel-01-bench/ORDERED.sha256` holds 10 files: the 9 Gerbers and the drill file, as `package/…` relative to `fab/sentinel-01-bench`.
- **On `main` (`70a56517`):** the bench write's package, checked from its parent directory with `sha256sum --strict -c ORDERED.sha256`: 10 OK, exit 0. Its `diff -r` against the committed package is `MANIFEST.json`'s `verdict_sha256` alone (the sandbox's name).
- **On the trial bump:** the same check, 10 OK, exit 0. Its `diff -r` against `main`'s write is `FAB-NOTES.md:3` and `MANIFEST.json:59, 61`, nothing else.
- So the board the boards were ordered from is the same in every copper, mask, paste, silk, outline and drill byte at 0.4.0. Only the notes and the manifest that binds them move.
- *(The trial script's first ORDERED check ran inside `package/`, so every path missed, "0 of 20". I re-ran it from the right directory by hand, with the results above. The script is fixed in `trial2.sh`.)*

## 6. Found while measuring: `serde` 1.0.229 is yanked

- **[measured]** crates.io marks `serde`, `serde_core` and `serde_derive` 1.0.229 yanked. 1.0.230 was published 2026-12-08. `Cargo.lock` at `70a56517` pins 1.0.229.
- **[measured] It does not break the release's check.** `cargo install aethelgard-cli --version 0.3.0 --locked`, run today from crates.io in a fresh cargo home, exits 0. It warns that `serde`, `serde_core`, `serde_derive` 1.0.229 and `pin-project-lite` 0.2.17 are yanked, and `aethelgard --version` prints `aethelgard 0.3.0 (commit unknown)`. 0.4.0's published `Cargo.lock` would carry the same three warnings. `main`'s lock no longer pins the yanked `pin-project-lite`.
- **Ruled 2026-12-29T16:30Z (Q2):** move to 1.0.230 before the release, in its own PR (`wo/aet-1803-serde`). `cargo update -p serde --precise 1.0.230` moves `serde`, `serde_core` and `serde_derive`, 6 lines of `Cargo.lock`, and no other entry [measured]. Its proof is tier 1, `final` against `main` with no hash moved, and the bench write's bytes equal to `main`'s. It lands before the bump.

## 7. The audit's corrected-release list

**[read]** The audit is `docs/reviews/2026-11-30-fable-audit.md`, and its routing is `…response.md:9-30`. A read-only subagent mapped every finding to its PRs on GitHub. I checked against the files and GitHub: the routing table, the 4420 PRs, and the T2, F1 and E1 rows below. Every merge commit named is an ancestor of `70a56517`. The audit has no "meant for the release" column. The release's intent is `RELEASE-0.3.0.md:8`, "a corrected release follows the false-pass fixes the same audit found", and every row the response routed to a work order is that.

| finding | routed to | PR(s), all merged | remainder still open |
|---|---|---|---|
| D1, 0.3.0 passes Sentinel-03's withdrawn package | the notice; 0.4.0 is the fix | #446 `e4b32485` (the notice) | 0.4.0 itself |
| V1, the foreign judge passes PWM or silence on DShot | 4418 stage 4 | #466 `25b76f62` | none |
| V2, arming self-reported | 4418 stage 5 | #472 `d4e01bdd` | none |
| V3, no verdict names its twin | 4417 d2b/d2c, then 4420 | #448, #449 `b139a623`; 4420 B2 #554 `a101c163` | none (every verdict names its twin; no board opts into the guarded twin yet, 4420 FEEDBACK) |
| V4, `--rebind` skips readiness | 4418 stage 1 | #460 `11b12334` | none |
| V5, plain `verify` says pass with no campaign | 4418 stage 1 | #460 | the second half (unmodelled devices): backlog |
| T1, sensors answer at t = 0 | 4418, then 4422 | #458, #473 `2ceb5b06` | none |
| T2, `OTYPER`, `TIMINGR`, `BDTR.MOE` never judged | 4418 stage 6 | #468 `d1b109b0` (OTYPER, MOE) | **`TIMINGR`: backlog, ruled 2026-12-01T17:47Z** (`AET-WO-4418.FEEDBACK.md:220`, `:243`) |
| T3, S4x, tools bound by version string | 4420 | #514 `d7198d2f`, #530 `ea1cbb7e`, #532 `17bf970f`, #537 `c808f135`, #554 `a101c163` | none |
| D2, D3, D4 (docs) | "architect docs, with the next release" | none | the README image (spec 8), the quickstart, the ordered verdict |
| C1, no CI concurrency group | 1920 | #454 `4ff7fdea` | none |
| E1, `check erc` trusts embedded `lib_symbols` | 4418 stage 3 | #465 `92b65e04` | A1, a placed symbol with no embedded copy: measured to fail safe, no row (`4418.FEEDBACK:122`) |
| I1–I4, the IR's missing ceilings | 4418 stage 8 | #470 `dd6fe7d4` | I2's "1 mA" half (per-part supply current): backlog |
| F1, `check pinout` passes a no-code ELF | 4418 stage 2 | #461 `33f8df4a` | **the third remedy, a `PT_LOAD` over the parameter-storage pages: backlog** (`4418.FEEDBACK:98`) |
| F2, `generate hwdef` drops HSE and core bypass | 4418 stage 2 | #461 | none |
| S1x, S2x (security) | 4419 | #510 `401a0eca` | none |
| S3 (seam) | 4417 d2c | #449 | none |

- **`AET-WO-4420`** [read]. It covers T3, S4x, V3, seam S3 and Tviburi's format-3 MANIFEST, and every stage's PR is merged: A as #514 and #530 (with slice H), B1a #532, B1b #537 and B2 #554, the last on 2026-12-27. #523 was an interim CI timeout. No PR of it is open. Neither its FEEDBACK nor the roadmap says "closed". Two Tviburi-side conditions are left open "for P5's exit gate" (`roadmap.md:1592`), and B2 leaves backlog rows (`4420.FEEDBACK:667-`). `docs/handoff.md:31` still lists 4419 and 4420 as next, which is stale.
- **V6, I9 and E2, traced** (ruled 16:30Z: each is fixed, a ruled remainder, or open with no row, which is a stop):
  - **I9, `validate` quadratic: fixed.** 4418 stage 7, #467 `4344e8bd`: one `constraint_index` per step. 30,000 buses validate in 0.60 s (`4418.FEEDBACK.md:186-199`).
  - **E2, a crafted board panics `extract`: a ruled remainder.** It is in `4418.FEEDBACK.md:31`, the Q7 backlog table: "unchecked arithmetic on board coordinates in `eda/src/route/read.rs`; `overflow-checks` in the release profile". Its owner is "the router's work order (`AET-WO-4415`)", whose documents never name it. Still on `main`: `route/read.rs` adds `origin.0 + x` unchecked, and `Cargo.toml` sets no `overflow-checks`. It is a security (`INV-06`) finding, not a false pass.
  - **V6, fabrication bytes no gate judged: OPEN, posted as a stop (16:23Z).** The audit (`fable-audit.md:81`, medium, false pass): paste, mask and silk Gerbers and the CPL rotations are "exported after the gates and never compared with the judged board", and `check speeds` is not one of `verify`'s gates. The response routed V4–V8 to 4418 (`response.md:40`). 4418's documents never name V6, and no later work order, review response or roadmap row does [read: `git grep` of `docs/`].
    - The rotation half has an older row: `roadmap.md:1270`, per-footprint rotation offsets into JLCPCB's frame, deferred until an assembly preview shows an offset (1604 O1 (c), #199). It covers the frame offset, not "judge polarised parts' rotation against pin 1".
    - The rest has none. `fab.rs:46-56` exports the paste, mask and silk layers, and nothing in `crates/` or `ci/` reads them back. `verify.rs` names no `check speeds` gate.
    - **Ruled 2026-12-29T16:55Z:** V6 does not block 0.4.0. 0.3.0 shipped the same bytes unjudged, and 0.4.0 makes no new claim about them. The release notes name it as a known limit, owned by `AET-WO-4434` (docs PR #578). E2 is a known limit on its 4418 Q7 row, and I9 is fixed by #467.
- **Mediums and lows** went to 4418 "where they share a cause", else to the backlog (`response.md:40`). Still open as ruled backlog rows (`4418.FEEDBACK` Q7 table, `:27-50`): T4, T7, E3, E5, E6, F4, F5, V11. V6, I9 and E2 are traced above.
- **So no false pass the audit named is wholly unfixed on `main`.** What is open is remainders of named false passes, each with a backlog row the architect ruled before this work order. The highest is T2's `TIMINGR`.
- **Ruled 2026-12-29T16:30Z (Q1):** a remainder with a backlog row the architect ruled earlier is a known limit, not an open false pass. So **the stop "an audit false pass still open" does not fire.** The release notes list each remainder by finding id, with its row, under "Known limits", right after 0.3.0's known issue. V6 joins them by the 16:55Z ruling, owned by `AET-WO-4434`.
- **D2, D3 and D4 are the architect's** (the response routes them to "architect docs, with the next release"): the README's image (spec 8), the quickstart and the ordered verdict. This work order does not write them. They are open on `main` today.

## 8. The specification version

**[read]** `SPECIFICATION_SCHEMA_VERSION` is **31** at `ec440f71`, the 0.3.0 snapshot (`crates/aethelgard-ir/src/lib.rs:163` there), and `RELEASE-0.3.0.md` says the same. It is **37** at `70a56517`. The work order's "0.3.0 read 32" is one too high: 32 is the version slice D (#414) merged after the snapshot. The release notes will say 31 → 37.

## 9. For the architect

**No stop fired:**
- the audit's open items are ruled known limits (§7, Q1 and the V6 ruling);
- the bump moves no `ORDERED.sha256` byte (§5);
- the publish order satisfies the graph (§2).

**Open for the architect:**
1. **D2, D3 and D4** (§7), the architect's docs for this release. 0.4.0's notes do not claim them.
2. **The bump** waits for the window. Its preconditions are met: #574 merged as `60875fc0`, and 4433 as #579 `5d835ea4`. `serde` 1.0.230 (§6) lands first.
3. **The CI write dispatch on the bump's head** (`ci.yml`, `write: true`, which the work order says the architect runs). It gives `fab/sentinel-01-bench/package`'s CI-side `verdict_sha256` (§4). Its artifacts are committed unchanged, as at 0.3.0.
