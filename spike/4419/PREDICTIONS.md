# AET-WO-4419 stage 1: predictions

Written 2026-12-24, before any stand-in ran. Base: `main` at `11f5e5d2`.
The code reading behind the inventory (P6) was done before this file. So P6 predicts what a
mechanical check will count, not what the code says. Every run below is inside `~/bin/capped-run`
(the pinned image, rootless podman), so "root" here is the container's root, which is not the
initial user namespace (§2 says what that changes).

## 1. Where the work order's citations are now

The work order and the audit cite `main` at `3ac0c729` (the audit's tree, 2026-11-30T05:02Z).
Each line was checked with `git show 3ac0c729:<path> | sed -n <line>p`.

| Audit | At `3ac0c729` | On `11f5e5d2` |
|---|---|---|
| S1x, the reaper's loop | `run.rs:1343` `for _ in 0..100 {` | `run.rs:1492`, in `kill_descendants` |
| S2x, the netlist read | `main.rs:1566` `let netlist = fs::read(&net)` | `main.rs:1665`, in `check_support` (`main.rs:1594`) |
| The DRC report reader | `kicad.rs:266-293` `read_report` | `kicad.rs:287-311` `tool_file`, called by `read_report` at `kicad.rs:313` |
| `read_beneath` | `firmware.rs:527` | `firmware.rs:527` (unchanged) |
| The only survivor test | `tests/tools_tier1.rs:1854` | `tests/tools_tier1.rs:1854` (unchanged) |
| S3x, the crate tree record | `input.rs:167` | `input.rs:167` (unchanged) |
| S3x, the expected tree record | `tree.rs:277` | `tree.rs:277` (unchanged) |

## 2. S1x: the reaper

`kill_descendants` (`run.rs:1490`) kills the reaper's *direct* children, waits, sleeps 10 ms and
repeats, at most 100 times. Under `PR_SET_CHILD_SUBREAPER`, killing a child reparents its children to
the reaper, so each pass removes one generation of a chain. Survivors stay children of the reaper
until it exits, then go to the container's (or host's) init.

The stand-in `kicad-cli` writes a passing DRC report, then starts a chain of `D` processes, each
`setsid`, each forking the next and waiting on it. The last one sleeps. Every process carries a
marker unique to the run, and survivors are counted from `/proc` inside the container after the
CLI returns.

| # | Prediction |
|---|---|
| P1 | Depth 100: `check drc` returns `pass`, exit 0, with **0** survivors. The 100 passes cover exactly 100 generations, plus the tool group kill. |
| P2 | Depth 101: **≥ 1** survivor. The exact count (1 or 0) depends on whether the tool-group kill takes the chain head. I predict 1. |
| P3 | Depth 140 (the audit's): `pass`, exit 0, **40 ± 2** survivors (audit: 41), uid 65534, parent pid 1 inside the container. |
| P4 | Depth 1,000: `pass`, exit 0, **900 ± 5** survivors. The call takes ≤ 5 s more than depth 1 (100 passes × (10 ms + one `/proc` scan of ~1,000 entries)). |
| P5 | `tree_rss_kib` (`run.rs:1441`) walks at most 64 ancestors (`for _ in 0..64`). A process more than 64 generations below the reaper counts 0 KiB toward the memory bound. Measured only if a bounded stand-in is cheap to build (the bound applies to Renode and the bridge, not to `check`). Otherwise it is stated from the code. |

### The reaping options and their cost

| # | Option | Prediction |
|---|---|---|
| P6a | **One generation per pass, to a fixed point** (the current loop without its count, under a time bound) | 0 survivors at 1,000 deep. ≥ 10 s for 1,000 deep (1,000 × 10 ms sleep alone), so it needs a time bound. A tool's tree that keeps forking makes "until no child remains" unbounded without one. |
| P6b | **The whole descendant set per pass, to a fixed point** (snapshot `/proc`, build the ppid tree, kill every process below the reaper, wait, repeat until it is empty, under a time bound with exit 70) | 0 survivors at 1,000 deep, in **≤ 3 passes** and **< 1 s**. No depth bound: depth costs nothing, only the number of processes forked between a scan and its kills. No new privilege and no new dependency (`rustix` already has `set_child_subreaper`, `kill_process` and `waitpid`). |
| P6c | **A cgroup per tool call** (`cgroup.kill`) | Unavailable where verdicts are made. In the pinned image under `capped-run`, `/sys/fs/cgroup` is mounted read-only. On CI's `tools` jobs (plain `docker run`, no `--privileged`), it is read-only too (from the workflow, not measured). On the host, `forge`'s scope directory is owned by `forge` under systemd's delegation, but an agent on Furnace may never write under `/sys/fs/cgroup`, so **the write probe is not run**. That is the §7 condition: a privilege the CLI does not have in the image or on CI. |
| P6d | **A pid namespace whose init exits** | `rustix` 1.1.5 has no safe `unshare` (it is `unshare_unsafe`), so this needs `unsafe` or a new crate: a §3 stop either way. In the image, `unshare --pid --fork` fails `EPERM` (no `CAP_SYS_ADMIN`). With a user namespace it may work under podman's profile and fails under Docker's default seccomp (CI). A tool in a new user namespace is not the uid boundary `RUL`/§6 item 5 describes. |

**Lean (predicted): P6b.** It has no depth bound and needs no new privilege. It keeps the subreaper
already armed and the existing exit-70 path. The same descendant walk replaces `tree_rss_kib`'s
64-deep one (P5).

## 3. S2x: the netlist

`check_support` runs `kicad-cli sch export netlist -o <scratch.tool>/input.net` and reads the file
with `fs::read` (`main.rs:1665`). The stand-in exports nothing real. It plants `input.net` and exits 0.

| # | Plant | Prediction (container root, tool uid 65534) |
|---|---|---|
| P7 | A symlink to a root-only (0600) file holding a netlist-shaped line with a marker | The link is followed. The marker reaches stdout inside a `MalformedNetlist` (or strict-reader) message, as the audit saw. |
| P8 | A FIFO | The call hangs until the outer `timeout 15` (exit 124). |
| P9 | A regular file of 20 MiB (over `MAX_CAPTURE`, under `RLIMIT_FSIZE`'s 64 MiB) | Read whole. Refused for its content (strict reader or UTF-8), never for its size, after the whole read. |
| P10 | The symlink, as a plain user (the host's path: the tool shares the CLI's uid), pointing at a file outside the tool's Landlock read set | Followed: the CLI reads what Landlock denied the tool. No uid boundary is crossed, but the sandbox's read set is. |

## 4. Every read of a tool-reachable file

**The criterion:** a path in a directory a tool could write (the invocation's Landlock read-write
set), read by the CLI after a tool has run there. Who wrote the file does not matter. The two modes
differ:
- As root, the tool directory is root's, mode 1770, group 65533. The sticky bit keeps the tool from
  replacing a file root made there.
- As a plain user, the tool shares the CLI's uid. It can replace any file in its directory.

| # | Prediction |
|---|---|
| P11 | Exactly **four** reader functions exist: `firmware::read_beneath` (`openat2` `BENEATH \| NO_SYMLINKS \| NO_MAGICLINKS`, the only one that refuses a link at any component), `kicad::tool_file`, `fab::read_output` and `tree::regular` (each `O_NOFOLLOW \| O_NONBLOCK` on the last component only). The last three differ only in their refusal text. |
| P12 | Tool-reachable reads after a tool ran, by route: **5** through `read_beneath` (`firmware.rs:438, 571, 617`, `main.rs:2451, 3023`); **6** through `tool_file`/`read_output` (`kicad.rs:314`, `fill.rs:189`, `fab.rs:146, 271, 295, 299`); **2** direct: `main.rs:1665` (S2x) and `main.rs:3488` (`booted_is_emitted` re-reads `platform-booted.repl` in the tool directory after `renode --version` ran there: safe as root by the sticky bit, open to a FIFO or link as a plain user). `tree::regular`'s one caller (`rebind.rs:65`) reads a committed package, not a tool directory. |
| P13 | Two walks of a tool directory have no entry cap: `run.rs:1198` (`at_the_cap`, metadata only) and `main.rs:2430` (`read_capture`: reads every entry, each up to `CAPTURE_MAX_BYTES` (64 KiB), with no cap on the count, so a tool's capture directory can make the CLI hold any number of 64 KiB files). |
| P14 | Metadata-only or resolution-only uses of tool paths (`firmware.rs:493` `canonicalize` on paths cargo named, `run.rs:1203` `metadata`) read no content and stay outside "one reader". |
| P15 | No scratch path is handed to another crate that opens it by path: the CLI reads the bytes and passes them. A hit outside `aethelgard-cli` would be a fence stop. |

## 5. S3x: the crate tree hash

| # | Prediction |
|---|---|
| P16 | Two crates collide: A holds `x` and `y`; B holds one file named `x\n<sha256(y)>  y` with `x`'s bytes. `input::crate_dir` gives both one `sha256`. Shown by calling the library function from a test in the spike's own target, not by `prove`. |
| P17 | Refusing a control character (U+0000–U+001F, U+007F) in any crate path removes the ambiguity, since each record is 64 hex digits, two spaces, a name with no newline, and a newline. It changes no existing hash: no committed crate has such a name. Length-prefixing would change every `input.sha256`, which is a verdict change and outside the fence. |

S3x is a question for the stop, not a build item. It is not in the work order's (1), (2) or
acceptance, and `input.rs` and `tree.rs` are not named in the fence.

## 6. What holds already (the baseline the build must keep)

| # | Prediction |
|---|---|
| P18 | Every example board's verdicts (`check drc`, `check erc`, `check support` where it applies) hash identically across two runs on `main`. That is the hash list acceptance needs. |
| P19 | (Read before this file, so not a prediction.) `tools_tier1` is **not** in `ci/tools-only.tsv`, so host `gates.sh` runs it on the bare host (Furnace and CI's `gates` runner). A 1,000-deep planted test there breaks the kickoff's rule that a deep stand-in runs only under a pids cap. Where that test lives is a stop question. |
