# AET-WO-4420 (1): measured, and stopped for the ruling

**Base.** `main` at `401a0eca`, on branch `wo/aet-4420-tool-binding`. Predictions were committed at `74b18c45`,
before any measurement (`PREDICTIONS.md`; each is scored in §9).

**How it was measured.** Every image measurement ran in the pinned image (`container/IMAGE`,
`sha256:5072d92f…`), through `capped-run`, read-only, one container at a time. The scripts are
`probe-tools.sh`, `probe-libs.sh`, `probe-stock.sh` and `probe-cost.sh`; their outputs are in `out/`. Tviburi v0.3.0
and v0.1.0 were fetched by the read path into empty directories, and each tarball's sha256 was checked before it was
opened. Three read-only survey agents did the source counts. I spot-checked each count against the files before using
it, and the lists are in `out/stand-ins/`.

**The answer in brief.**
- **A hash of the program on `PATH` binds almost none of what runs.**
  - `kicad-cli` is 1.35 MB over a 62 MB `_pcbnew.kiface`.
  - `renode` is a 72 KB .NET apphost over 233 DLLs.
  - `cargo` and `rustc` are the same 21 MB rustup proxy.
  - The binding has to be **each tool's set of files**. Hashing a whole set costs at most 0.22 s per tool, warm.
- **Tviburi v0.3.0** is refused by today's `check-tviburi.sh` at exactly two checks: the member list and the
  schema-2 ledger line. Its `build` and `stock` lines match the image's bytes.
- **Byte identity: one committed file moves,** `fab/sentinel-01-bench/package/MANIFEST.json`, and only its
  `verdict_sha256` line. `--rebind` admits exactly that. **No ordered file moves.**
- **The cost is in the tests:** 274 tests run a stand-in tool through the CLI, so how tests bind is the first
  ruling asked (§8 Q2).
- **No CI job runs a real tool on the bare runner,** so the image-against-runner stop cannot fire as CI is today.

## 1. Every executed tool: what binds it, and what a hash would bind

| Tool | Executed at | What binds it today | What the path on `PATH` is, in the image | The set to bind (files, bytes, warm sha256 s) |
|---|---|---|---|---|
| `kicad-cli` | `main.rs:1523` (check drc, erc), `:1636` (check support), `fill.rs:152`, `fab.rs:206`, `doctor.rs:232`, `:404` | Its `version` line, `10.0.7` (`kicad::pinned`) | `/usr/bin/kicad-cli`, a 1,351,464-byte ELF with 130 shared libraries, 2 of them KiCad's (`libkicommon`, `libkiapi`). The gates' logic is in `/usr/bin/_pcbnew.kiface` (61,887,120 bytes) and `_eeschema.kiface` | It, its resolved `ldd` closure and the kiface modules: **133 files, 222 MB, 0.08 s**. The principal files alone: 5 files, 129 MB, 0.05 s |
| `renode` | `main.rs:2483` (`renode_tool`: simulate, campaign, and verify's gates), `doctor.rs:233`, `:441`; the bridge also runs it, by an absolute path (`bridge/src/main.rs:429`) | `Renode v1.17.0` and the `build:` line `RENODE_BUILD` (`main.rs:2523`). The three stock `.repl` files are hashed against `RENODE_FILES` only in tests (`twin_tier2.rs:302`, a tier-2 test of the installed files; `reserved_names.rs:26`, against vendored copies) | `/usr/local/bin/renode` → `/opt/renode/renode`, a **72,352-byte .NET apphost**. Renode is self-contained: 233 DLLs, 32 `.so` (`libcoreclr.so` among them), no `dotnet` on `PATH` | `/opt/renode` without `tviburi/`, which its release pin binds: **1,898 files, about 191 MB, 0.09 s**. The principal files (`renode`, `Renode.dll`, `Infrastructure.dll`, `libcoreclr.so`): 4 files, 17 MB, 0.01 s |
| `cargo` | `firmware.rs:641` (build), `main.rs:1885` (prove) | Nothing. The verdict records the rustc that cargo reports (`release`, `commit_hash`) | `/opt/cargo/bin/cargo` → `rustup` 1.29.3, 21,347,088 bytes. **The same bytes as `rustc`'s proxy**; it binds rustup, not the toolchain | The proxy and the active toolchain, `1.99.1-x86_64-unknown-linux-gnu` from `rust-toolchain.toml`: **173 files, 718 MB, 0.22 s**. Its real `bin/cargo` is `a670e02c…`, and `bin/rustc` is `b53b780f…` |
| `cargo-kani` | `main.rs:1886` (prove) | Nothing at run time; `doctor` reports a version | `/opt/cargo/bin/cargo-kani`, a 766,952-byte front end (Kani 0.68.0, CBMC 6.11.0). It runs `kani-driver`, `kani-compiler`, `cbmc`, `goto-cc`, `goto-instrument`, `kissat` and others from `/opt/kani/kani-0.68.0`, and Kani's nightly toolchain | `/opt/kani`: **120 files, 508 MB, 0.15 s**, plus `nightly-2026-08-21`'s tree (not sized here) |
| `rustc` | `campaign.rs:1717` (the header's `rust-toolchain` row) | `campaign::tree_sha256` of the whole active sysroot, in the trace header (`AET-WO-2310`). **This is the existing tree binding to extend** | The same rustup proxy as `cargo` | The same toolchain tree as `cargo` |
| `aethelgard-bridge` | `analog.rs:262`, from beside this executable | Its identity line names its source sha256 (`BridgeMismatch` otherwise). Its own bytes are not hashed | **Not an image file.** cargo builds it from this checkout, beside the CLI | Not pinnable in the image. See Q6 |
| ngspice | Not executed: the bridge loads `libngspice.so.0.0.12` (`/usr/bin/ngspice` is present but never run) | `analog::library_sha256`, into the verdict's tools and the header's `ngspice` row | `/usr/lib/x86_64-linux-gnu/libngspice.so.0.0.12`, `8b24e526…` | Its one file, hashed already; to be pinned |
| The stock `.repl` files | Loaded by Renode through the generated platform's `using "platforms/cpus/stm32h753.repl"` | `RENODE_FILES`, held against the image only in tier 2 | `stm32h7.repl` `b85cb4af…`, `stm32h743.repl` `86b2c2c5…`, `stm32h753.repl` `13c5571e…`. All three equal `RENODE_FILES` **and** both Tviburi releases' `stock` lines (`out/probe-stock.txt`) | Inside Renode's tree; also checkable at run time against `RENODE_FILES` |

Two further facts for the table:
- **The image holds no manifest of its binaries' hashes.** The only one it carries is Tviburi's `MANIFEST`
  (`out/probe-tools.txt`, last block). The Dockerfile checks each input tarball at build and nothing after.
- **The trace header already has per-tool hashes:** `Header.tool_sha256`, with `[name, version, [] or [sha256]]`
  entries (`AET-WO-2310`). Today it hashes ngspice's library, the toolchain's sysroot and, when guarded, `tviburi` and
  `tviburi-ledger`. Nothing hashes Renode, KiCad or the engine. Stage 2 extends this mechanism and adds no second one.

The hashing cost above is for this host (20 CPUs), with the page cache warm, from `out/probe-cost.txt`. CI's runner
and a cold cache will be slower, by an amount not measured here.

**Residuals the binding does not close.** These are named, not proposed for stage 2.
- **A hash then an exec by path.** The CLI would hash a tool's files and then the trampoline would exec it by path
  (`run.rs:1792`), so the bytes hashed and the bytes run are apart in time. Every file in the image is root's and
  writable by no other user. Only root, or the caller under rootless podman, can swap them in between. An fd-based
  exec covers only the entry file, never the 233 DLLs or the `.kiface` modules a tool loads by path, so it is not
  proposed.
- **What a tool loads at run time beyond its set:** KiCad's Python or 3D plugins, and anything it `dlopen`s outside
  the closure.

## 2. The twin field

**Today:**
- Production is always stock. `Ready.tviburi` is hard-coded `None` at `main.rs:2296`, until `4417` stage e.
- A guarded boot's `boot.tviburi` (`verdict.rs:97`) and the header rows `tviburi` and `tviburi-ledger` are reached
  only from tests.
- **A stock verdict names no twin** (audit V3, confirmed).

**Writers.** The twin verdicts are:
- `simulate` in all its forms: `main.rs` `simulate_with` (2572–3232). The `Verdict` there sets `machine`, then
  `boot` or `foreign_boot`.
- `campaign`'s `ScenarioLine` and `CampaignSummary` (`campaign.rs:1187`, `:1267`).
- `verify`'s report (`verify.rs:68`), which collects the gates of child runs.

**Readers.** Every verdict reader works on `serde_json::Value`, so a new key breaks no reader. A reader that refuses
a verdict without `twin` goes in two places:
- `verify`'s simulate and campaign gate readers (`verify.rs:985`, `:1143`, `campaign_renode` `:2989`);
- `aethelgard-chaos`'s `check_archived` (`campaign.rs:4785`), which every replay, `attribute` and `propose` already
  calls.

**Found.** `renode::foreign::replay_archive` (`foreign.rs:4229`) never calls `check_archived`, so a foreign run's
header tools go unchecked on replay. Its writer also leaves `tool_sha256` empty (`foreign.rs:4128`).

**The fields to add (lean):**
- `twin: "stock" | "tviburi@sha256:<release>"` on every verdict that ran Renode, mandatory there.
- `tool.sha256` (each tool set's hash) on every verdict.
- In the trace, a header tool row `twin`, with the same value as its version, plus `renode`'s, KiCad's and the
  engine's hashes in the existing `tool_sha256` slots.
  - This **changes no header shape**: each entry is already `[name, version, sha256 or nothing]`. So no `Header`
    literal changes (14 sites would break if a field were added).
  - It does change what `check_archived` requires, so it is **trace version 22**.
- **No specification version bump.**

## 3. `check-tviburi.sh` and the twin's binding on Tviburi v0.3.0 (format 3, schema 3)

**v0.3.0 is as the amendment says:**
- tarball `672842c2…4c1d` (also GitHub's asset digest);
- MANIFEST `sha256:2a604cfd…58f7`;
- first line `tviburi-release-manifest 3`;
- `LEDGER.jsonl` `sha256:30b0c11f…8d14`, 1,957 lines, first line `{"ledger":"tviburi","release":"sha256:2a604cfd…","schema":3}`.

**Members, in tar order:** `MANIFEST`, `Tviburi.cs`, `TviburiRelease.cs.template`, `LEDGER.jsonl`, then the ten
restates. The restates come in exactly the MANIFEST's `file` line order: rcc, gpio, dmamux, timer, dma, flash, usart,
i2c, adc, pwr.

**Matches with the image:**
- Its `build renode` and `build infrastructure` lines are the image's `Renode.dll` (`5734eb0c…`) and
  `Infrastructure.dll` (`ddb19d7b…`). The release needs no Renode change.
- Its three `stock` lines are the image's stock `.repl` files (§1). v0.1.0 carried the same three lines.

**Today's script, run on v0.3.0 laid out as the image lays out v0.1.0.** I relaxed each failing check in turn, in a
scratch copy; the script in `container/` is untouched.
1. Refused first: "the tarball's members are not exactly the four files".
2. With that relaxed, refused: "LEDGER.jsonl's first line does not name the release" (the `"schema":2` literal).
3. With both relaxed: **TVIBURI BOUND.** Format 3 still carries the ten `source … model/stm32h7-*-restate.repl`
   lines, so the `DIR/model` check passes when the restates are laid out there.

So the script refuses v0.3.0 at only those two checks. It checks nothing that format 3 adds:
- the format line;
- that the `file` lines bind the tarball's restate members, each once, in load order;
- the `stock` lines.

`aethelgard-twin`'s `tviburi::bind` mirrors the script, and the `"schema":2` literal sits at its line 131 and in its
test (about line 249). The CLI hashes `LEDGER.jsonl` but parses no row. Schema 3's new row keys therefore break
nothing beyond the first-line literal. The new keys are `path` (16 rows), `computed` (23), and the bench rows'
`board`, `date`, `firmware_sha256`, `read_back` and `verdict` (46).

**What moves in stage 2 (lean):**
- **The format line** is checked first. A format-2 tarball is refused by name there, before the member list. The
  planted format-2 case can be **v0.1.0's real tarball** (`f364ecc7…`, fetched and checked here).
- **Members:** exactly the four files plus the MANIFEST's ten `file` restate names, each once, in the `file` lines'
  order. The tarball's member order is that order (measured). Planted: a member missing, and two members swapped.
- **The restates are read from the tarball.**
  - The Dockerfile's ten `raw.githubusercontent` fetches (`Dockerfile:186–205`) and the `DIR/model` check are
    dropped. `source` lines stay informational.
  - Where the CLI reads the restates from (`model/` filled from the tarball, or `DIR` itself) is the build's choice.
- **`stock` lines:** with `RENODE_ROOT`, each is the installed file's sha256. Planted: a stock byte changed.
- **Schema 3** in the shell and in `tviburi.rs`, and the pins `RELEASE_SHA256` and `LEDGER_SHA256` to v0.3.0's.
  `container/TVIBURI` moves to the new release, ledger, tarball and commit (`ddeaad6e`).
- **The planted offsets move.** v0.3.0's MANIFEST is 20,434 bytes, so `Tviburi.cs`'s data starts at 21,504, not
  19,968. Offset 600 still lands in the MANIFEST; 20,068 now lands in the MANIFEST's padding. They should be computed
  from `tar -tv`, not hard-coded.
- **`PINS` needs no format line (lean).** The pinned release hash is the MANIFEST's own sha256, and the format line is
  the MANIFEST's first line, so the pin already binds it. A `PINS` line would state the same fact twice.
- **The restates changed.** gpio, dmamux, timer, dma and adc have new bytes in v0.3.0. Production never runs guarded
  (above), so no committed verdict moves with them.

## 4. Byte identity: what moves

A survey agent read every tracked file that could hold verdict or trace bytes; I spot-checked it against the files.

| Moves | Why | How |
|---|---|---|
| `fab/sentinel-01-bench/package/MANIFEST.json`, **line 59, `verdict_sha256`, only** | It is the sha256 of the printed verify line (`fab.rs:777`), which gains `tool.sha256` and `twin`. Through each campaign's state hash, the trace header moves it too | `verify --fab-out … --rebind` by the `write` dispatch. `rebind.rs:45` admits exactly this line. Precedent: #449, #460, #470 moved it the same way |
| `crates/aethelgard-chaos/tests/archive.rs:414–430` (`TRACE_VERSION == 21`, the version range, `changes_since`) and `tests/golden.rs:34`, `:57` (the golden trace and state hashes, which carry the version byte) | Trace version 22 | Each test is updated by hand, and the change is named |
| `crates/aethelgard-cli/tests/campaign_tier1.rs:599` (`tool_sha256 == [("ngspice", …)]`) | The header hashes more tools | Updated, with the change named |
| The three `run::Tool { … }` literals (`campaign.rs:3454`, `main.rs:5081`, `:5108`) | Only if `Tool` gains a field | Compile-time |

**Nothing else moves:**
- **`fab/sentinel-01-bench/ORDERED.sha256` holds 10 files, all KiCad Gerber and drill output, and none moves.** The
  stop condition "a committed ordered file moves" does not fire.
- `ci/expect/sentinel-03.json` holds fields that `ci/s03-expect.py` reads by key (verdict, gates, error, fab status),
  so a new key cannot move it.
- `ci/expect/s03-bound-fill.tsv` holds fill rows, not a verdict.
- No fixture holds a verdict. The only committed traces are under `spike/`, and nothing reads them.

## 5. Stand-in tools in the tests

**339 tests** put a stand-in on `PATH` or beside the binary. **274 make the CLI run it**, so they break when a tool
is refused by its hash. The other 65 refuse before the stand-in runs.

| File | Tests | With a stand-in | Run it |
|---|---|---|---|
| `tools_tier1` | 131 | 125 | 91 |
| `boot_tier1` | 94 | 93 | 84 |
| `campaign_tier1` | 72 | 69 | 55 |
| `doctor_tier1` | 17 | 16 | 14 |

Ten more files, from `cli_backlog_tier1` (8) to `emit_tier1` (1), make up the remaining 36 tests with a stand-in. The
per-test lists are in `out/stand-ins/`.

**Why tier 2 can't replace them:**
- The stand-ins plant what no real tool does: a lying report, a FIFO, a symlink, a 1,000-deep fork chain, a hang.
- The sandbox suites (`channels`, `sockets`) run `sandbox_probe` as `kicad-cli`.
- The bridge stand-ins sit beside a hard-linked copy of the CLI (`boot_tier1.rs:411`, `campaign_tier1.rs:376`,
  `doctor_tier1.rs:34`).
- Tier 2 (`--features with-tools`) runs the real tools from the image's `PATH`, which the binding passes.

So stage 2 needs a way for a stand-in to run in tests that cannot become an attacker's way past the binding (Q2).

## 6. The image against CI's runner

- **Only the `gates` job runs on the bare runner.** It runs every test outside `ci/tools-only.tsv`, without
  `with-tools`.
  - Those tests run the CLI with an empty `PATH` (`generate_tier1.rs:48`, a `build` refused before any tool) or with
    stand-ins.
  - Campaign tests find no `rustc`, so the header names `rust-toolchain` `absent` (`campaign_tier1.rs:591`).
- **Every real tool runs inside the pinned image:** the tools shards, `bench-package`, the S03 jobs and
  `tools-image`. That is the same digest measured here.
- **The stop condition "a tool's binary hash differs between the image and CI's runner" cannot fire** while no test
  in `gates` runs a real tool.
- The runner's own hashes are **unmeasured**, since that needs a push. `gates` is the job that would show them, if a
  real-tool test were ever routed there. A stand-in mechanism (Q2) must hold there as well.

## 7. The overlap with AET-WO-4424, and the order

4424's list is taken from its branch, read-only, not from its work order. That is `wo/aet-4424-sense-net`, local at
`acad124a` (stage 1, its build), plus its `STOP.md` §4 for stage 2 (`out/4424-files-acad124a.txt`).
- **Stage 1** moves:
  - `.github/workflows/ci.yml`;
  - `ci/expect/sentinel-03.json` and `s03-bound-fill.tsv`;
  - `ci/plant-s03-bound.py`, `s03-expect.py` and `test-s03-expect.sh`;
  - `crates/aethelgard-cli/src/extract.rs` and `tests/monitor_tap_tier1.rs`;
  - `crates/aethelgard-eda/src/{route,schematic_power,supply,tap}.rs`;
  - `crates/aethelgard-ir/{README.md,src/{board,lib,power,supervisor,thermal}.rs,tests/…}`;
  - its FEEDBACK.
- **Stage 2** moves Sentinel-03's specification and board, `ci/expect/` and `check fill --rows`. It also makes
  `bench-package-s03` one `verify --fab-out` that writes the package.

4420 would move these files:
- in `crates/aethelgard-cli/src`: `run.rs`, `verdict.rs`, `main.rs`, `campaign.rs`, `verify.rs`, `analog.rs`,
  `doctor.rs`, `kicad.rs`, `fab.rs`, `fill.rs`, `firmware.rs`, `tviburi.rs` and `renode/foreign.rs`;
- `aethelgard-twin/src/{tviburi,platform}.rs` and `aethelgard-chaos/src/{event,campaign}.rs`;
- the tests in §4, plus the stand-in helpers (Q2);
- in `container/`: `Dockerfile`, `TVIBURI`, `check-tviburi.sh`, `IMAGE`, and the new tool manifest and its script;
- `.github/workflows/tools-image.yml` and `ci.yml`;
- `fab/sentinel-01-bench/package/MANIFEST.json`;
- `docs/work-orders/AET-WO-4420*`.

**Files both would move:**

| File | 4424 | 4420 | Conflict |
|---|---|---|---|
| `.github/workflows/ci.yml` | `bench-package-s03` and the S03 jobs | The test lanes' stand-in switch (Q2); none of the S03 steps | Different hunks; a merge, not a rewrite |
| A committed **Sentinel-03 package's `MANIFEST.json`**, if 4424's stage 2 commits one (`fab/sentinel-03/` holds only `BENCH.md` today) | Written by its first `--fab-out` | Its `verdict_sha256` line moves with the new fields | **Real.** Whichever lands second re-derives it |

4420 moves nothing in `examples/`, `crates/aethelgard-eda`, `crates/aethelgard-ir` or `ci/expect/`.

**Proposed order.** 4420's stage A (the image) runs **beside** 4424, because it changes no board, verdict or KiCad or
Renode byte. 4420's stage B (the verdicts) lands **after 4424's stage 2**, so that every package, Sentinel-03's
included, is re-derived once with the final board and the new fields.

## 8. Staging, and the rulings asked

**Stage A, the image (two PRs, as `4417b` did):**
1. The Dockerfile takes Tviburi v0.3.0 from its tarball and drops the ten restate fetches. `check-tviburi.sh` moves
   to format 3 and schema 3, with the plants in §3; the twin's `tviburi.rs` and `container/TVIBURI` move with it.
   The image writes **the tool manifest** at build: each tool's set as in §1, with its sha256, from a script in
   `container/`. `tools-image.yml` checks it against a committed copy.
2. The `container/IMAGE` bump, once the image publishes.

No verdict moves; mutants go on every check that is new or changed.

**Stage B, the binding and the twin (one PR, after 4424's stage 2):**
- `Tool::find` hashes the tool's set and refuses an unpinned one by name: a new kind, `ToolUnbound`, exit 4. The
  stock `.repl` files and ngspice's library are pinned too.
- `tool.sha256` and `twin` go on the verdicts, and the readers refuse a twin verdict without `twin`.
- Trace 22; foreign replay calls `check_archived`.
- The package is rebound once by the `write` dispatch.
- A plant and a mutant for each guard (WO §1 (2)).
- B is one PR so the package is rebound once and the trace version moves once. If the ruling prefers, it splits into
  B1 (the binding) and B2 (the twin), at the cost of a second rebind.

**Rulings asked:**
- **Q1, the binding's form.**
  - **(a) [lean]:** each tool's **set of files** (§1's last column), hashed as one tree, pinned **in the engine**
    beside `RENODE_BUILD` and Tviburi's pins. A tier-1 test and `tools-image.yml` hold the pins equal to the image's
    manifest.
  - (b) A hash of the path on `PATH` only. Measured to bind a launcher or a proxy for four of the six.
  - (c) The image's manifest read at run time with no pin in the engine. A stub could bring its own manifest.
  - Under (a), any image change to a tool is an engine change, as `RENODE_BUILD` already is.
- **Q2, the 274 stand-in tests.**
  - **(a) [lean]:** a cargo feature, `stand-ins`, off by default, under which an unpinned tool runs.
    - Every verdict of such a build carries `"stand_ins": true`.
    - Every reader, `--fab-out` and `--rebind` refuse such a verdict by name.
    - The release build has no feature. A tier-1 test pins that a build without it refuses a stub.
    - CI's tier-1 lanes, `gates` included, build with the feature.
  - (b) The same, switched by `cfg(debug_assertions)` instead of a feature.
  - (c) Rewrite the tests to run real tools. That is not possible for what they plant (§5).
  - Under any option, an environment variable or a pins file a caller can name is refused as an attacker's hook.
- **Q3, the twin in the trace.**
  - **(a) [lean]:** a header tool row `twin` plus the new hashes in the existing slots, as trace 22.
  - (b) A new header item: 14 `Header` literals and the decoder change.
- **Q4.** **No `format` line in `PINS`** (§3).
- **Q5.** The WO's §2 says "accepts Tviburi v0.2.0's format-3 release"; the amendment pins v0.3.0. Read it as
  **v0.3.0**, with v0.1.0's real tarball as the planted format-2 case?
- **Q6, the bridge.** It is built from the checkout, not installed in the image, so no image pin can hold it.
  - **Lean:** keep its source-sha256 identity check, and add its file sha256 to the verdict, recorded and not pinned.
- **Q7.** Do 4419's kickoff rules carry over: no `unsafe`, and a new dependency is a stop? The lean needs neither
  (`sha2` is already a dependency). The residuals in §1 are named, not closed.
- **Q8, the order (§7).** Stage A beside 4424; stage B after 4424's stage 2.
- **Q9.** Foreign replay's missing `check_archived` (§2) is folded into stage B?

## 9. The predictions, scored

| | Predicted | Measured |
|---|---|---|
| P1 | 6 programs and 1 library, all through `Tool::find` but the bridge; nothing outside the CLI and the bridge starts one | **Held.** `rustc` is campaign-only; the bridge also runs Renode by an absolute path. The CLI's other `Command`s run the CLI itself (reaper, guardian, gate) or are tests |
| P2 | Names and versions only; hashes for ngspice's library and the sysroot; the stock `.repl` only in tests | **Held.** Tier 2 (`twin_tier2.rs:302`) also hashes the installed stock files |
| P3 | A path hash binds the real code of at most 2 of 6 | **Held.** It binds the code of only `cargo-kani`'s front end and the bridge. `renode` is a .NET apphost, not a shell launcher, but the conclusion holds |
| P4 | No binary-hash manifest in the image | **Held** |
| P5 | Only `gates` runs on the runner; no real tool there; the runner's hashes unmeasured | **Held.** `gates` uses empty `PATH`s and stand-ins |
| P6 | About 40 stand-in tests | **Wrong by 7×:** 339 with a stand-in, 274 that run it |
| P7 | No twin on stock; `tool_sha256` exists; trace bump, no spec bump | **Held** |
| P8 | Refused at the member list; about 14 members; schema 3; `build` lines match; `PINS` needs a format line; offsets move | **Held, except `PINS`:** no format line is needed, because the release hash binds the MANIFEST's format line. It refuses at **two** checks only; with them relaxed it binds |
| P9 | About 6–10 committed files move; no ordered file | **One** committed file moves (`MANIFEST.json`, one line), plus the version-pinning tests. **No ordered file moves (held)** |
| P10 | The overlap is `ci/expect/sentinel-03.json` | **Wrong.** `ci/expect/` doesn't move (read by key). The overlap is `ci.yml`'s hunks and a committed S03 package's `MANIFEST.json`, if 4424 commits one |
