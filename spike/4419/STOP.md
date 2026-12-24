# AET-WO-4419 (1): measured. STOPPED for the ruling

2026-12-24, base `main` `11f5e5d2`. Predictions in `PREDICTIONS.md`, committed at `6c2f60da` (08:28Z), before
any stand-in ran. Raw output is in `out/`. Every run was inside `~/bin/capped-run` in the pinned image
(`container/IMAGE`), with 8 GiB (4 GiB for the fleas), swap 0 and pids 8,192 (2,048), read back each time. Each run's
line carries the host's load average.

The container's root is not in the initial user namespace (rootless podman). So "as root" below is the CLI's root
path: the tool runs as uid 65534 (measured: the survivors' uid). Every verdict here reports
`uid_boundary: false, uid_boundary_unmet: "user_namespace"`, as §6 item 5 says it must.

**In short:**
- **S1x reproduces exactly.** A deep `setsid` chain outlives `check drc`'s `pass`: 0 survivors at depth 100, 1 at
  101, 40 at 140 and 900 at 1,000, all uid 65534, reparented to pid 1.
- **S2x reproduces as root and as a plain user.** The CLI follows the tool's symlink and prints a file the tool
  itself could not read. A FIFO hangs it until the caller's timeout. A 20 MiB file is read whole before any refusal.
- **Findings the audit did not have:**
  - **N1:** the reaper never reaps what it kills (`rustix` 1.x's `waitpid(None, …)` is `waitpid(0)`), so it always
    runs its 100 passes: about 1 s a call.
  - **N2:** the memory bound (`RUL-13`) does not count a process more than 64 generations down.
  - **N6:** two paths that a tool *names* in its output are opened by the CLI with no `O_NONBLOCK`.
- **The lean (§4):** keep the subreaper. On every pass, kill the **whole tree below the reaper**, each pid pinned by a
  pidfd first. Go on until `wait(-1)` reports no child at all, under a 10 s bound that ends in exit 70. A verdict
  can then be issued only once no descendant is alive.
  - Prototype B: 0 survivors at 1,000 and 3,000 deep, under a fork storm and under two fleas, with no measurable
    reaping time.
  - No new privilege, no new dependency, no `unsafe`.
- **Seven questions** (§6). One is a fence question: where the 1,000-deep test may run, since `tools_tier1` runs on
  the bare host.

## 1. Predictions against measurements

| # | Predicted | Measured | |
|---|---|---|---|
| P1 | depth 100: `pass`, 0 survivors | `pass` exit 0, 0 survivors | held |
| P2 | depth 101: ≥ 1 survivor (1) | 1 | held |
| P3 | depth 140: `pass`, 40 ± 2, uid 65534, ppid 1 | `pass`, 40, uid 65534, the chain's head at ppid 1 | held |
| P4 | depth 1,000: `pass`, 900 ± 5, ≤ 5 s more than depth 1 | `pass`, 900; 2,657 ms against 1,200 ms at depth 1 (`out/main.txt`) | held |
| P5 | `tree_rss_kib` misses a process > 64 generations down | a bash tip holding 256 MiB is counted at generation 64 (381,496 KiB) and not at 65 (118,364 KiB), 66, 70 or 200 (`out/p5-p16.txt`) | held (N2) |
| P6a | one generation per pass to a fixed point: 0 survivors at 1,000, ≥ 10 s | 0 survivors at 1,000 in **4.2–4.3 s** (sleep cut to 1 ms). At **3,000 deep it hit the 10 s bound and left 2,363**; under a storm at 1,000 it left 2,684 (`out/s1x-protos.txt`) | half held: faster than predicted, and it fails where depth × scan cost passes the bound |
| P6b | the whole tree per pass: 0 survivors, ≤ 3 passes, < 1 s | 0 survivors at 1, 140, 1,000 (×3) and 3,000, under the storms, and under two fleas (below). Each call took what the stand-in needed to build its chain (1,000 deep: 828–893 ms against 2,657 on `main`) | held. Pass count not instrumented |
| P6c | cgroup: read-only in the image, the write not probed on the host | image: `/sys/fs/cgroup` mounted `ro`; host: `forge` owns its scope (`forge:forge 755`, delegated); the write was **not run** (Furnace forbids an agent any write under `/sys/fs/cgroup`) | held |
| P6d | pid namespace: `rustix` has no safe `unshare`; EPERM in the image | **failed in part.** `rustix` 1.1.5 still exports a safe `unshare`, **deprecated** since 1.1.0 ("should be unsafe"); `unshare_unsafe` is the supported one. In the image `unshare --pid` is EPERM, and `unshare --user --pid` works under podman. The host has `kernel.apparmor_restrict_unprivileged_userns=1` | the cost stands (§4) |
| P7 | root, symlink to a root-only file: followed, marker in stdout | `MalformedNetlist`: "net \`SECRETNET-4419628980819\` names \`U9\`, which is no component", exit 3. Control: the tool copying the same file itself gets "the exported netlist is unreadable" | held |
| P8 | FIFO: hangs to `timeout 15` | exit 124 at 15,005 ms as root, 15,010 ms as a user | held |
| P9 | 20 MiB: read whole, refused for content | read whole, refused "more than 1000000 tokens" at 150 ms (root), 155 ms (user) | held |
| P10 | plain user: the link reaches past Landlock's read set | yes: the secret (in the user's home, outside the tool's read set) is printed. Control: the tool's own `cp` of it fails | held |
| P11 | four reader functions; only `read_beneath` refuses a link at any component | four: `firmware::read_beneath` (`openat2` `BENEATH\|NO_SYMLINKS\|NO_MAGICLINKS`), `kicad::tool_file`, `fab::read_output`, `tree::regular` (each `O_NOFOLLOW\|O_NONBLOCK`, last component only) | held |
| P12 | two direct tool-reachable reads | two (`main.rs:1665`, `3488`), but a class the prediction did not have: paths a tool *names* (N6) | **missed a class** |
| P13–P15 | walks; metadata uses; no scratch path to another crate | §2 | held |
| P16 | S3x: two crates, one hash | both `dcbb371c…6d02` (`input::crate_dir`, a test in prototype A) | held |
| P18 | every example's verdicts identical across two runs | **25** verdicts identical (`out/hashes-main-{1,2}.txt`): 5 drawn examples × `drc`, `drc --spec`, `erc`, `support` and `fill`. `sentinel-02-bench-hse8` draws no board. `sentinel-03`'s `drc` without `--spec` is a real `fail` (36 `drill_out_of_range` under KiCad's default rules); with `--spec` it passes. A verdict names its input path, so the list runs in a fixed directory (`/opt/h`) | held |

**The fleas** (`out/flea.txt`). Neither is a chain. Each is one process that starts its successor and exits:
- `flea`: `setsid sh`, about 1–3 ms a generation;
- `fastflea`: a bash function forking itself with no exec, about 0.6 ms a generation (measured alone: about 1,700
  pids in 1 s).

Both `main` and B caught both: `pass`, 0 survivors. That is a race either can lose. The difference is in what each
issues:
- `main` issues a verdict after 100 passes whatever is still alive.
- B issues one only once `wait(-1)` reports ECHILD. A live descendant always leaves the reaper at least one child, so
  no verdict comes with a survivor. If the bound passes first, the call ends exit 70 (`ToolError`), and what is still
  alive escapes (N5).

B was measured only under podman's seccomp profile. CI's tools jobs run under Docker's default profile, where
`pidfd_open` for an unconfined process is unmeasured (allowed there, from memory).

Reproduce:
- `bash spike/4419/measure.sh s1x|s2x …` and `bash spike/4419/hashes.sh BIN`, each inside
  `capped-run … "$(cat container/IMAGE)"`.
- The prototypes are `proto-a.patch` (which also carries the P5 and P16 tests) and `proto-b.patch`. Each applies with
  `git apply` on `11f5e5d2` and is built in its own target directory.
- `src/` is untouched.

## 2. Every read of a tool-reachable file

**The criterion:** a path in a directory the tool may write, or a path the tool named, read by the CLI after the
tool ran.
- **What a tool may write** (`run.rs:645`): its `workdir`, always read-write and its `HOME` and `TMPDIR`, plus its
  `read_write` list.
- **As root:** the directory is root's, 1770, group 65533. The sticky bit keeps the tool from replacing a file root
  made there, though it can still plant any name root has not made.
- **As a plain user:** the tool shares the CLI's uid and can replace anything in the directory.

| Site on `11f5e5d2` | (on `3ac0c729`) | What | Route | Holds? |
|---|---|---|---|---|
| `main.rs:1665` | `main.rs:1566` | `check support`'s netlist | **`fs::read`** | **no**: S2x |
| `main.rs:3488` | — | `booted_is_emitted` re-reads `platform-booted.repl`, which the CLI wrote into `scratch.tool`, after `renode --version` ran there (`main.rs:2709`, then `2822`) | **`fs::read`** | **as root yes** (sticky). **As a user no**: FIFO, link or size |
| `analog.rs:112` | — | the ngspice library **the bridge names** in its output | **`File::open`** (`canonicalize` first; the regular-file check comes after the open) | **no**: the bridge can name a FIFO in its own `workdir` (`scratch.root/bridge`), and the open blocks. As root, it hashes any file the bridge names (N6) |
| `campaign.rs:1773`, `1830` | — | the sysroot **`rustc --print sysroot` names**, hashed by `tree_sha256` | **`File::open`** on regular files and on symlinks' targets | **no**: a symlink to a FIFO blocks the open (N6) |
| `kicad.rs:314` | `kicad.rs:266-293` | DRC/ERC report | `tool_file` | last component only |
| `fill.rs:189` | — | the board KiCad saved | `tool_file` | last component only |
| `fab.rs:146` | — | the ELF (`verify`'s build) | `read_output` | last component only |
| `fab.rs:271, 295, 299` | — | Gerbers, drill, placement | `read_output` | last component only |
| `firmware.rs:438, 571, 617` | (`:527` the fn) | cargo's dep-info, `.rustc_info.json`, the ELF | `read_beneath` | yes |
| `main.rs:2451` | — | each Renode capture file | `read_beneath` | yes |
| `main.rs:3023` | — | a foreign run's transmission | `read_beneath` | yes |

**Walks of a tool directory:**
- `run.rs:1198` (`at_the_cap`): metadata only, with no entry cap.
- `main.rs:2430` (`read_capture`): reads **every** entry up to 64 KiB each, **with no cap on the count** (N3).

**Not tool-reachable:**
- `run.rs:689` reads the status file in `scratch.root`. It is a content read, but the reaper writes the file and
  the tool cannot (Landlock; mode 0710).
- `verify.rs:640` (`changed`) re-reads verify's own scratch. Gates copy those files into their own scratch (§6
  step 1) and never write the originals.

**Path resolution, not content:**
- `firmware.rs:493` canonicalizes the paths cargo named, to judge where they resolve.
- `stat`-only uses (`exists`, `is_file`, `metadata`) neither open a file nor read it, so they are not inventoried.

**Read before any tool runs:**
- `main.rs:2153` and `2166`, in `ready`, called at `2581`.
- `main.rs:3392` and `3450`: written into `scratch.tool` and read back "before any tool runs" (`main.rs:2691`). The
  bridge, which runs earlier, has its own `workdir`, `scratch.root/bridge`, and no other write rights.
- `kicad.rs:97` and `190`, and `firmware.rs:67`, `183` and `342`: pre-flight.

**User inputs, not tool output:**
- `campaign.rs:2653`: `aethelgard_chaos::replay_dir` opens the archive directory the user names. No scratch path
  goes to another crate (P15).
- `renode/foreign.rs:3066` reads the user's input file, and `tviburi.rs:33` and `70` the installed Tviburi
  release.

Every other hit of `fs::read`, `read_to_string`, `File::open` and `read_dir` in `aethelgard-cli/src` is an input,
`/proc`, or test code.

## 3. New findings

| # | Finding | Where | Type |
|---|---|---|---|
| N1 | The reaper never reaps what it kills. `waitpid(None, NOHANG)` is `waitpid(0, …)` in `rustix` 1.1.5 ("any child process whose process group id matches that of the calling process"). The reaper is alone in its group. So every descendant alive when the tool ends, once killed, stays a zombie, is found again as a child on every pass, and keeps the loop to its 100 passes. **Cost:** about 1 s per call whose tool left anything running (`main` depth 1: 1,200 ms; either prototype with `wait(-1)`: 97–98 ms). It is the only `waitpid(None` in the workspace. | `run.rs:1512` | defect (cost) |
| N2 | `tree_rss_kib`'s ancestor walk stops at 64. A tool can hold any memory in a process 65 or more generations down, unseen by `RUL-13`'s caps of 1 GiB (bridge) and 1.5 GiB (Renode). | `run.rs:1466` | defect (security, `RUL-13`) |
| N3 | `read_capture` has no cap on the number of entries. Each is capped at `CAPTURE_MAX_BYTES` (64 KiB), but their count is not, so memory is unbounded. | `main.rs:2430` | limit |
| N4 | Three readers (`tool_file`, `read_output`, `tree::regular`) duplicate one mechanism, and none refuses a link in a directory component. | `kicad.rs:287`, `fab.rs:575`, `tree.rs:241` | reduction |
| N5 | A reaper that gives up at its bound leaves what is still alive, as `main` does now after 100 passes, but with exit 70 and no verdict. Only C or D (§4) close that, and each needs a privilege the CLI lacks. | — | stated residual |
| N6 | Two tool-named paths are opened with no `O_NONBLOCK`: the bridge's ngspice library (`analog.rs:112`) and `rustc`'s sysroot tree (`campaign.rs:1773`, `1830`). A compromised tool hangs the CLI with a FIFO. As root, the CLI then records a hash over a file the tool could not read itself: the bridge identity's `ngspice_library_sha256` (`analog.rs:89`), and campaign's `tool_sha256` for the sysroot (`campaign.rs:1776`). The tool learns a hash, never the bytes. | `analog.rs:112`, `campaign.rs:1830` | defect (outside the fence: `analog.rs`, `campaign.rs`) |

## 4. The reaping options and the lean

| Option | No depth bound? | Privilege it needs | New crate or `unsafe` | Measured |
|---|---|---|---|---|
| **A.** One generation per pass, to a fixed point (`wait(-1)` gives ECHILD), 10 s bound | no: time grows with depth (about 4.2 ms per generation here; more on a busy host, where each pass scans every host process) | none | no | 1,000: 0 left, 4.2 s. **3,000: bound hit, 2,363 left. Storm: 2,684 left** |
| **B.** Whole tree per pass: snapshot `/proc`, walk down from the reaper with no depth limit, pin each pid with `pidfd_open`, check it is still below, `pidfd_send_signal`; fixed point and bound as A | **yes**: depth costs nothing; the number of passes depends only on forks between a snapshot and its kills | none. The reaper is unconfined, so the tool's seccomp refusal of `pidfd_*` does not apply to it. `pidfd_open` needs Linux 5.3, below the Landlock V3 floor of 6.2 (both versions from memory) | no (`rustix`'s `process` feature is already on) | **0 left in every case, storms and fleas included** (podman only) |
| **C.** A cgroup per call (`cgroup.kill`) | yes | a writable, delegated cgroup: **read-only in the image** (measured), and in CI's `docker run` tools jobs (from the workflow). On Furnace the write is forbidden to agents | no | write not run: **§7 privilege condition** |
| **D.** A pid namespace whose init exits | yes | `CAP_SYS_ADMIN`, or an unprivileged user namespace. Podman allows one. **The host's AppArmor restricts it** (`apparmor_restrict_unprivileged_userns=1`, read). Docker's default seccomp refuses `unshare` without `CAP_SYS_ADMIN` (from memory, not measured). As root, the tool's uid drop would then happen inside a new user namespace, which changes §6 item 5's boundary | the deprecated safe `unshare` (clippy `-D warnings` needs an `allow`) or `unshare_unsafe` (**`unsafe`**) | partial: §1 P6d |

**Lean: B.** It is the only option with no depth bound, no new privilege and no change to the boundary §6 describes.
- **The pidfd step:** B kills grandchildren, whose pids are not held as zombies. Without the pidfd, a pid recycled
  between snapshot and kill could belong to another process on the host: on Furnace, another builder's.
- **A `pidfd_open` failure other than `ESRCH`** (the process has gone) is not skipped. It ends the call exit 70: no
  verdict without a kill that could be made safely.
- N1's fix (`wait(-1)`) comes with B.
- B's walk replaces `tree_rss_kib`'s, which fixes N2.

## 5. What stage 2 would be (one PR, about 600 changed lines, a commit per item)

1. **One reader:** `run::tool_file(dir, name, cap, what)`, the `read_beneath` mechanism: `openat2` beneath the tool
   directory, no link at any component, `O_NONBLOCK`, a regular file, at most `cap`.
   - Its refusals name the plant: a link, not a regular file (a FIFO), over the cap.
   - `kicad::tool_file`, `fab::read_output` and `firmware::read_beneath` go.
   - It is used at `main.rs:1665` (S2x, capped at `MAX_CAPTURE`), at `main.rs:3488`, and at every row of §2 that
     sits in the fence. N6 is Q5.
2. **The reaper:** B, with the bound and exit 70, which becomes a `ToolError` through the existing "the reaper did not
   report how the tool ended" path. `tree_rss_kib` uses the same walk.
3. **Tests, each with a mutant** (the mutant named, run and killed, as the work order's acceptance asks):
   - the 1,000-deep chain, with zero survivors counted from `/proc` by a marker unique to the run;
   - a symlink, a FIFO and an over-cap `input.net`, each refused by name in under 1 s;
   - a 70-deep memory holder (in bash) counted by the bound (N2);
   - the `grep` test: every `fs::read`, `read_to_string`, `File::open` and `OpenOptions` in `aethelgard-cli/src`,
     listed with its role, fails on a new one (as `strict_fence.rs` does for modules).
4. **The hash list:** §1 P18's 25 verdicts, byte-identical on the branch (`hashes.sh`), plus whatever Q7 rules.

## 6. Questions for the ruling

| # | Question | Options | Lean |
|---|---|---|---|
| Q1 | The reaper | A, B, C, D (§4) | **B** |
| Q2 | **Where the 1,000-deep test runs.** `tools_tier1` is not in `ci/tools-only.tsv`, so `gates.sh` runs it on the bare host: on Furnace, and on CI's `gates` runner. The kickoff allows a deep stand-in only under a pids cap. `ci/` is outside my fence | (a) A new target, `sandbox_tier1`, holding the deep-chain and N2 tests, added as one row to `ci/tools-only.tsv` (an edit to `ci/` that this ruling would allow). It then runs only in the tools shards, which are containers. The host keeps the depth-1 test and the reader tests, which fork nothing deep. (b) Depth 200 on the host and 1,000 only in the image, in one target, switched by `initial_root()`: the same code, but a host with no pids cap still forks 200. (c) Something else | **(a)** |
| Q3 | **S3x.** It is not in the work order's (1), (2) or acceptance, and `input.rs` and `tree.rs` are outside the fence | (a) Refuse a control character (U+0000–U+001F, U+007F) in any crate path, in `input::walk`, widening the fence to `input.rs`. No hash changes, since no crate has such a name (P17). (b) Length-prefix each record: every `input.sha256` changes, which is a verdict change. (c) A later work order | **(a)**, one commit with its own test and mutant |
| Q4 | **Refusal text.** Merging the readers changes the message on the refusal paths of `check drc`, `erc` and `fill`, and of `fab`. For example, "no report: …" becomes one shape naming the file and the plant. No passing verdict changes (§5.4). Tests that pin today's messages move with them | accept / keep every caller's exact text | **accept**, with the kind and exit code unchanged |
| Q5 | **N3 and N6** (N6 is outside the fence) | (a) In this PR: a count cap for `read_capture` (a value to set: I would measure the largest capture any example writes and propose about 10× it), and `O_NONBLOCK` plus a regular-file check before reading at `analog.rs:112` and in `tree_sha256`, widening the fence to those two files. (b) A later work order | **(a)** for N6, which is small. **(a)** for N3 if the count is ruled now, otherwise (b) |
| Q6 | **The reaper's bound** | 10 s, as the guardian's (`GUARD_REMOVAL_BOUND`), then exit 70 | **10 s** |
| Q7 | **What "every board's verdict" covers.** The reader and the reaper sit under `build`, `prove`, `simulate`, `fab` and `verify` too, and none of them is in §1's list | (a) The 25 `check` verdicts plus `verify` on `sentinel-01-minimal` and `sentinel-03` (every gate, `fab` included; run under the suite lock). (b) The 25 only; CI's tier 2 covers the rest | **(a)** |

Nothing here needs a new dependency or `unsafe`.
