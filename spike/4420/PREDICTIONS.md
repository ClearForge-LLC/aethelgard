# AET-WO-4420 (1): predictions, committed before any measurement

Base: `main` at `401a0eca`. These predictions come from reading the source and the amended work order only. Nothing
was hashed, fetched, counted or run before this commit.

**P1. Which tools are executed.** Every external program the CLI runs is found by `run::Tool::find` on the caller's
`PATH`. There is one exception, the bridge, which `analog::bridge` takes from beside this executable.
- There are six programs: `kicad-cli`, `renode`, `cargo`, `cargo-kani`, `rustc` (campaign only, for `-V` and the
  sysroot hash) and `aethelgard-bridge`.
- One library: libngspice, which the bridge loads. It is not executed.
- The bridge also runs Renode for `simulate`, by an absolute path it is handed (`bridge/src/main.rs:429`).
- Nothing outside `crates/aethelgard-cli` and `bridge/` starts a tool.

**P2. What binds each one today.**
- **KiCad:** its `version` string, `10.0.7`, and nothing else.
- **Renode:** its version string plus its `build:` line (`RENODE_BUILD`). The MANIFEST's `build` lines hash
  `Renode.dll` and `Infrastructure.dll` only at image build, in `check-tviburi.sh`, never at run time.
- **cargo:** nothing pins it. The verdict records the rustc that cargo reports (`release`, `commit_hash`).
- **cargo-kani:** nothing at run time; `doctor` reports a version only.
- **rustc:** a campaign's header hashes its whole active sysroot (`campaign::tree_sha256`, AET-WO-2310).
- **The bridge:** nothing binds the bridge's own bytes. It reports the sha256 of the ngspice library
  (`analog::library_sha256`).
- **The stock `.repl` files:** only a tier-1 test hashes them, against a vendored copy. No run checks them.

**P3. What a sha256 of `Tool.path` would bind, in the pinned image.** This is the column that decides the design. A
hash of the found path binds the program's real code for **at most 2 of the 6** (cargo-kani's front end and the
bridge).
- `kicad-cli` is a small ELF over KiCad's shared libraries and `_pcbnew.kiface`, where the gates' logic lives.
- `renode` is a shell launcher over `dotnet` and the Renode assemblies.
- `cargo` and `rustc` are rustup proxies, so their hash binds rustup, not the toolchain.
- `cargo-kani` runs `kani-driver`, `cbmc`, `goto-cc` and others from `KANI_HOME`.

The binding therefore has to be a **set of files per tool**: a manifest of every file the tool loads, written at
image build and read at run time. A single binary's hash is not enough.

**P4. The image today.** The Dockerfile checks every input tarball's sha256 at build. The image carries no manifest
of its installed binaries' hashes; `check-tviburi.sh` is the only check that runs against the built image.

**P5. The image against CI's runner.** Only the `gates` job runs on the bare runner, with a rustup toolchain from
`rust-toolchain.toml`.
- KiCad, Renode and Kani are not on the runner. No `gates` test executes them.
- The runner's `cargo` and `rustc` proxies differ in bytes from the image's (another rustup). The toolchain binaries
  under `toolchains/<version>-x86_64-unknown-linux-gnu/` are byte-identical, because both come from the same dist
  tarball.
- I cannot measure the runner without a push. It stays **unmeasured** in the stop, with `gates` named as the job that
  would answer it.

**P6. Stand-ins.** Around **40** test functions put a stand-in on `PATH`, among them `tools_tier1`'s plants,
`lifecycle_tier1`, `sandbox_tier1` and `doctor`'s. "A stub with the right `--version` is refused by its hash" breaks
every one of them unless tests get a binding of their own. That binding is itself an attack surface, so the stop
asks how to do it.

**P7. The twin today.**
- A stock verdict names no twin. A guarded boot carries `boot.tviburi` (the release and its ledger), which is absent
  on every stock verdict.
- A campaign trace carries the header rows `tviburi` and `tviburi-ledger` only when the run archived kind 41.
- The header already has a per-tool `tool_sha256` (AET-WO-2310). The new hashes extend it; no second mechanism is
  added.
- The new fields need a `TRACE_VERSION` bump: a stock twin row, plus Renode's and KiCad's hashes in the header. They
  do **not** need a specification version bump.

**P8. `check-tviburi.sh` on v0.3.0.**
- The tarball's sha256 is `672842c2…4c1d`, as the amendment says.
- Today's script refuses it at the **first** content check: "the tarball's members are not exactly the four files".
  The MANIFEST is format 3 and names about **14** members, with the ten restate files inside the tarball.
- `LEDGER.jsonl`'s first line ends `"schema":3}`, so the schema-2 match would refuse it too.
- Its `build` lines name the same `Renode.dll` and `Infrastructure.dll` sha256s as the image's patched NVIC build,
  since v0.3.0 did not move Renode.
- `PINS` needs a `format` line.
- Every planted case's byte offset (600, 20068) and its `DIR/model` path must be recomputed for format 3.

**P9. Byte identity.** A new field on every verdict changes every verdict's bytes. Committed verdict and trace bytes
move: those in `fab/sentinel-01-bench/package` and `ci/expect/`, about **6–10 files**.
- **No ordered file moves.** The Gerbers, drill, placement and BOM are KiCad's and the emitter's output, not a
  verdict. So `ORDERED.sha256` still holds 10 of 10, and the stop condition "a committed ordered file moves" does not
  fire.
- No specification version bump. One trace version bump (P7).

**P10. The overlap with AET-WO-4424.** 4424 moves:
- Sentinel-03's specification and board (`examples/sentinel-03*`);
- `crates/aethelgard-eda`;
- `ci/expect/sentinel-03.json`;
- the `bench-package-s03` job's inputs.

The overlap is **`ci/expect/sentinel-03.json`**, plus any committed Sentinel-03 verdict. The predicted order is 4424
first, then 4420 re-derives every verdict once on the final boards.
