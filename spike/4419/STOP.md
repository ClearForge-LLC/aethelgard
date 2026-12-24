# AET-WO-4419 (1): measured. STOPPED for the ruling

2026-12-24, base `main` `11f5e5d2`. Predictions in `PREDICTIONS.md`, committed at `6c2f60da` (08:28Z), before
any stand-in ran. Raw output is in `out/`. Every run was inside `~/bin/capped-run` in the pinned image
(`container/IMAGE`), 8 GiB, swap 0, pids 8,192, read back each time. Each run's line carries the host's load average.

**In short:**
- **S1x reproduces exactly.** A deep `setsid` chain outlives `check drc`'s `pass`: 0 survivors at depth 100, 1 at
  101, 40 at 140 and 900 at 1,000, all uid 65534, reparented to pid 1.
- **S2x reproduces as root and as a plain user.** The CLI follows the tool's symlink and prints a file the tool itself
  could not read. A FIFO hangs it until the caller's timeout. A 20 MiB file is read whole before any refusal.
- **Two findings the audit did not have:**
  - **N1:** the reaper never reaps what it kills. In `rustix` 1.x, `waitpid(None, …)` is `waitpid(0)`, the caller's
    own process group. So every call whose tool left any descendant outside its group runs all 100 passes (about
    1 s).
  - **N2:** the memory bound (`RUL-13`) does not count a process more than 64 generations down.
- **The lean (§4):** keep the subreaper. Kill the **whole tree below the reaper on every pass**, each pid pinned by a
  pidfd first, to a fixed point that `wait(-1)` confirms, under a 10 s bound that ends in exit 70. Prototype B: 0
  survivors at 1,000 and 3,000 deep and under a fork storm, with no measurable reaping time. No new privilege, no new
  dependency, no `unsafe`.
- **Six questions** (§6). One of them is a fence question: where the 1,000-deep test may run, since `tools_tier1` runs
  on the bare host.

## 1. Predictions against measurements

| # | Predicted | Measured | |
|---|---|---|---|
| P1 | depth 100: `pass`, 0 survivors | `pass` exit 0, 0 survivors | held |
| P2 | depth 101: ≥ 1 survivor (1) | 1 | held |
| P3 | depth 140: `pass`, 40 ± 2, uid 65534, ppid 1 | `pass`, 40, uid 65534, the chain's head at ppid 1 | held |
| P4 | depth 1,000: `pass`, 900 ± 5, ≤ 5 s more than depth 1 | `pass`, 900; 2,657 ms against 1,200 ms at depth 1 (`out/main.txt`) | held |
| P5 | `tree_rss_kib` misses a process > 64 generations down | a tip holding 256 MiB is counted at generation 64 (386,836 KiB) and not at 65 (118,100 KiB), 66, 70 or 200 | held (N2) |
| P6a | one generation per pass to a fixed point: 0 survivors at 1,000, ≥ 10 s | 0 survivors at 1,000 in **4.2–4.3 s** (sleep cut to 1 ms). At **3,000 deep it hit the 10 s bound and left 2,363**; under a storm at 1,000 it left 2,684 | half held: faster than predicted, and it fails where depth × scan cost passes the bound |
| P6b | the whole tree per pass: 0 survivors, ≤ 3 passes, < 1 s | 0 survivors at 1, 140, 1,000 (×3), 3,000, and under both storms. Each call took what the stand-in needed to build its chain (1,000 deep: 828–893 ms against 2,657 on `main`; `out/s1x-protos.txt`) | held. Pass count not instrumented |
| P6c | cgroup: read-only in the image, the write not probed on the host | image: `/sys/fs/cgroup` mounted `ro`; host: `forge` owns its scope (`forge:forge 755`, delegated), write **not run** (Furnace forbids an agent any write under `/sys/fs/cgroup`) | held |
| P6d | pid namespace: `rustix` has no safe `unshare`; EPERM in the image | **failed in part.** `rustix` 1.1.5 still exports a safe `unshare`, **deprecated** since 1.1.0 ("should be unsafe"); `unshare_unsafe` is the supported one. In the image `unshare --pid` is EPERM, `unshare --user --pid` works under podman. The host has `kernel.apparmor_restrict_unprivileged_userns=1` | the cost stands (below) |
| P7 | root, symlink to a root-only file: followed, marker in stdout | `MalformedNetlist`: "net \`SECRETNET-4419628980819\` names \`U9\`, which is no component", exit 3. Control: the tool copying the same file itself gets "the exported netlist is unreadable" | held |
| P8 | FIFO: hangs to `timeout 15` | exit 124 at 15,005 ms as root, 15,010 ms as a user | held |
| P9 | 20 MiB: read whole, refused for content | read whole, refused "more than 1000000 tokens" at 150 ms (root), 155 ms (user) | held |
| P10 | plain user: the link reaches past Landlock's read set | yes: the secret (in the user's home, outside the tool's read set) is printed. Control: the tool's own `cp` of it fails | held |
| P11 | four reader functions; only `read_beneath` refuses a link at any component | four: `firmware::read_beneath` (`openat2` `BENEATH\|NO_SYMLINKS\|NO_MAGICLINKS`), `kicad::tool_file`, `fab::read_output`, `tree::regular` (each `O_NOFOLLOW\|O_NONBLOCK`, last component only) | held |
| P12–P15 | the inventory | §2 | held |
| P16 | S3x: two crates, one hash | both `dcbb371c…6d02` (`input::crate_dir`, a test in prototype A) | held |
| P18 | every example's verdicts identical across two runs | 19 verdicts (5 drawn examples × drc, erc, support, fill; `sentinel-02-bench-hse8` draws no board) identical, `out/hashes-main-{1,2}.txt` | held |

Reproduce: `bash spike/4419/measure.sh s1x|s2x …` and `bash spike/4419/hashes.sh BIN`, each inside
`capped-run … "$(cat container/IMAGE)"`. The prototypes are `proto-a.patch` and `proto-b.patch` (each `git apply`s
on `11f5e5d2`), built in their own target directories. `src/` is untouched.

## 2. Every read of a tool-reachable file

**The criterion:** a path in a directory the tool may write (its `workdir` and read-write set), read by the CLI
after a tool ran there.
- **As root:** the directory is root's, 1770, group 65533. The sticky bit keeps the tool from replacing a file root
  made there, though it can still plant any name root has not made.
- **As a plain user:** the tool shares the CLI's uid and can replace anything in the directory.

| Site on `11f5e5d2` | (on `3ac0c729`) | What | Route | Holds? |
|---|---|---|---|---|
| `main.rs:1665` | `main.rs:1566` | `check support`'s netlist | **`fs::read`** | **no**: S2x |
| `main.rs:3488` | — | `booted_is_emitted` re-reads `platform-booted.repl`, which the CLI wrote into the tool directory, after `renode --version` ran there (`main.rs:2709`, then `2822`) | **`fs::read`** | **as root yes** (sticky). **As a user no**: FIFO, link or size |
| `kicad.rs:314` | `kicad.rs:266-293` | DRC/ERC report | `tool_file` | last component only |
| `fill.rs:189` | — | the board KiCad saved | `tool_file` | last component only |
| `fab.rs:146` | — | the ELF (`verify`'s build) | `read_output` | last component only |
| `fab.rs:271, 295, 299` | — | Gerbers, drill, placement | `read_output` | last component only |
| `firmware.rs:438, 571, 617` | (`:527` the fn) | cargo's dep-info, `.rustc_info.json`, the ELF | `read_beneath` | yes |
| `main.rs:2451` | — | each Renode capture file | `read_beneath` | yes |
| `main.rs:3023` | — | a foreign run's transmission | `read_beneath` | yes |

**Walks of a tool directory:**
- `run.rs:1198` (`at_the_cap`) reads metadata only, with no entry cap.
- `main.rs:2430` (`read_capture`) reads **every** entry up to 64 KiB each, **with no cap on the count** (N3).

**Not content reads, so outside "one reader":**
- `firmware.rs:493` canonicalizes paths cargo named, to judge where they resolve.
- `run.rs:689` reads the status file in `scratch.root`. The tool cannot write there (Landlock, mode 0710).

**Read before any tool runs:**
- `main.rs:2153` and `2166` (in `ready`, called at `2581`);
- `main.rs:3392` and `3450` (written and read back "before any tool runs", `main.rs:2691`; the bridge has no
  read-write directory);
- `kicad.rs:97` and `190`, and `firmware.rs:67`, `183` and `342` (pre-flight).

No scratch path goes to another crate that opens it: the CLI reads the bytes and passes them (P15). Every other hit
of `fs::read`, `read_to_string`, `File::open` and `read_dir` in `aethelgard-cli/src` is an input, `/proc`, or test code.

## 3. New findings

| # | Finding | Where | Type |
|---|---|---|---|
| N1 | The reaper never reaps what it kills. `waitpid(None, NOHANG)` is `waitpid(0, …)` in `rustix` 1.1.5 ("any child process whose process group id matches that of the calling process"). The reaper is alone in its group, so killed descendants stay zombies, are found again as children on every pass, and the loop always runs its 100 passes. **Cost:** about 1 s per tool call whose tool left a process outside its group (`main` depth 1: 1,200 ms; either prototype with `wait(-1)`: 97–98 ms). The only `waitpid(None` in the workspace. | `run.rs:1512` | defect (cost) |
| N2 | `tree_rss_kib`'s ancestor walk stops at 64. A tool can hold any memory in a process 65 or more generations down, unseen by the 1 GiB (bridge) and 1.5 GiB (Renode) caps of `RUL-13`. | `run.rs:1466` | defect (security, `RUL-13`) |
| N3 | `read_capture` has no cap on the number of entries. Each is capped at `CAPTURE_MAX_BYTES` (64 KiB), but not their count, so memory is unbounded. | `main.rs:2430` | limit |
| N4 | Three readers (`tool_file`, `read_output`, `tree::regular`) duplicate one mechanism, and none refuses a link in a directory component. | `kicad.rs:287`, `fab.rs:575`, `tree.rs:241` | reduction |
| N5 | When prototype A gives up at its bound, its survivors remain, as `main`'s do now. Any bound can end that way. Prototype B never reached its bound here. | — | stated residual |

## 4. The reaping options and the lean

| Option | No depth bound? | Privilege it needs | New crate or `unsafe` | Measured |
|---|---|---|---|---|
| **A.** One generation per pass, to a fixed point (`wait(-1)` gives ECHILD), 10 s bound | no: time grows with depth (about 4.2 ms per generation here; more on a busy host, where each pass scans every host process) | none | no | 1,000: 0 left, 4.2 s; **3,000: bound hit, 2,363 left; storm: 2,684 left** |
| **B.** Whole tree per pass: snapshot `/proc`, walk down from the reaper with no depth limit, pin each pid with `pidfd_open`, check it is still below, `pidfd_send_signal`; fixed point and bound as A | **yes**: depth costs nothing; passes depend only on forks between a snapshot and its kills | none (the reaper is unconfined; the tool's seccomp `pidfd_*` refusal does not apply to it). `pidfd_open` needs Linux 5.3, below the Landlock V3 floor (6.2) | no (`rustix` `process` feature already on) | **0 left in every case, storms included** |
| **C.** A cgroup per call (`cgroup.kill`) | yes | a writable, delegated cgroup: **read-only in the image** (measured) and, from the workflow, in CI's `docker run` tools jobs. On Furnace the write is forbidden to agents | no | write not run: **§7 privilege condition** |
| **D.** A pid namespace whose init exits | yes | `CAP_SYS_ADMIN`, or an unprivileged user namespace. Podman allows one. **The host's AppArmor restricts it** (`apparmor_restrict_unprivileged_userns=1`, read). Docker's default seccomp refuses `unshare` without `CAP_SYS_ADMIN` (from memory, not measured). As root, the tool's uid drop would then happen inside a new user namespace: §6 item 5's boundary changes | the deprecated safe `unshare` (clippy `-D warnings` needs an `allow`) or `unshare_unsafe` (**`unsafe`**) | partial: §1 P6d |

**Lean: B.** It is the only option with no depth bound, no new privilege and no change to the boundary §6 describes.
- The pidfd step is there because B kills grandchildren, whose pids are not held as zombies. Without it, a pid
  recycled between snapshot and kill could be another process on the host: on Furnace, another builder's.
- N1's fix (`wait(-1)`) comes with B.
- B's walk replaces `tree_rss_kib`'s, which fixes N2.

## 5. What stage 2 would be (one PR, about 600 changed lines, a commit per item)

1. **One reader:** `run::tool_file(dir, name, cap, what)`, the `read_beneath` mechanism (`openat2` beneath the tool
   directory, no links at any component, `O_NONBLOCK`, a regular file, at most `cap`).
   - Its refusals name the plant: link, not a regular file (FIFO), over the cap.
   - `kicad::tool_file`, `fab::read_output` and `firmware::read_beneath` go.
   - It is used at `main.rs:1665` (S2x, capped at `MAX_CAPTURE`), at `main.rs:3488`, and at every row of §2.
2. **The reaper:** B, with the bound and exit 70 (a `ToolError`, through the existing "the reaper did not report how
   the tool ended" path). `tree_rss_kib` uses the same walk.
3. **Tests, each with a mutant** (the mutant named, run, and killed, as the work order's acceptance asks):
   - the 1,000-deep chain, with zero survivors counted from `/proc` by a marker unique to the run;
   - a symlink, a FIFO and an over-cap `input.net`, each refused by name in under 1 s;
   - a 70-deep memory holder counted by the bound (N2);
   - the `grep` test: every `fs::read`, `read_to_string`, `File::open` and `OpenOptions` in `aethelgard-cli/src`
     listed with its role, failing on a new one (as `strict_fence.rs` does for modules).
4. **The hash list:** §1 P18's 19 verdicts, byte-identical on the branch (`hashes.sh`).

## 6. Questions for the ruling

| # | Question | Options | Lean |
|---|---|---|---|
| Q1 | The reaper | A, B, C, D (§4) | **B** |
| Q2 | **Where the 1,000-deep test runs.** `tools_tier1` is not in `ci/tools-only.tsv`, so `gates.sh` runs it on the bare host: on Furnace, and on CI's `gates` runner. The kickoff allows a deep stand-in only under a pids cap. `ci/` is outside my fence. | (a) A new target, `sandbox_tier1`, holding the deep-chain and N2 tests, added as one row to `ci/tools-only.tsv` (an edit to `ci/` this ruling would allow). It then runs only in the tools shards (a container). The host keeps the depth-1 test and the reader tests, which fork nothing deep. (b) Depth 200 on the host and 1,000 only in the image, in one target, switched by `initial_root()`: the same code, but a pids-uncapped host still forks 200. (c) Something else. | **(a)** |
| Q3 | **S3x** (not in the work order's (1), (2) or acceptance; `input.rs` and `tree.rs` are outside the fence) | (a) Refuse a control character (U+0000–U+001F, U+007F) in any crate path, in `input::walk`: no hash changes, since no crate has one (P17). Fence widened to `input.rs`. (b) Length-prefix each record: every `input.sha256` changes, a verdict change. (c) A later work order. | **(a)**, one commit with its own test and mutant |
| Q4 | **Refusal text.** Merging the readers changes the message on the refusal paths of `check drc`/`erc`/`fill`/`fab` (for example "no report: …" becomes one shape naming the file and the plant). No passing verdict changes (§5.4). Tests that pin today's messages move with them. | accept / keep every caller's exact text | **accept**, the kind and exit code unchanged |
| Q5 | **N3, the capture count** | (a) Refuse past a fixed count, naming it (the count is a value to set: I would measure the largest capture any example writes and propose about 10× it). (b) A later work order. | **(a)** if the count is ruled now; otherwise (b) |
| Q6 | **The reaper's bound** | 10 s, as the guardian's (`GUARD_REMOVAL_BOUND`), then exit 70 | **10 s** |

Nothing here needs a new dependency or `unsafe`.
