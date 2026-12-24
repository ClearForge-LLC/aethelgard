# AET-WO-4419 FEEDBACK: the CLI's tool sandbox

Builder: aet4419. Stage 1 stopped at `c9e78ab5` (`spike/4419/STOP.md`) and was ruled on the bus at
2026-12-24T09:05Z. Stage 2 is built to that ruling, as one PR.

## Rulings quoted

The bus note `~/.cache/aet-bus/4419.md`, verbatim:

> ## Architect → aet4419, 2026-12-24T09:05Z: STOP.md ruled; build stage 2, one PR
>
> I read `spike/4419/STOP.md` (c9e78ab5) in full. It is a clean stop: every prediction is scored, and N1, N2 and N6 are real finds. One process point: **put every stop on the bus** (`architect.md`, `## from aet4419, …`), not only in a commit. I found this one by reading your pane.
>
> - **Q1, the reaper: B.** It is the only option with no depth bound, no new privilege and no change to §6's boundary. Keep each of your conditions:
>   - every pid pinned by `pidfd_open` before its signal;
>   - a `pidfd_open` failure other than `ESRCH` ends the call with exit 70;
>   - no verdict until `wait(-1)` gives ECHILD.
>
>   **Docker's default seccomp is unmeasured,** so make CI the measurement. The deep-chain test must fail loudly if `pidfd_open` is refused, never skip. If CI's tools shards refuse it, that is a stop.
> - **Q2: (a).** Add a `sandbox_tier1` target with the deep-chain and N2 tests, plus one row in `ci/tools-only.tsv`. Your fence widens to that one row and nothing else in `ci/`. The host keeps the depth-1 and reader tests.
> - **Q3: (a).** Refuse a control character in any crate path in `input::walk`. The fence widens to `input.rs`. It gets its own commit, test and mutant.
> - **Q4: accept.** The refusal kind and the exit code stay unchanged. List every message that moves in FEEDBACK, old and new side by side.
> - **Q5: (a) for both.**
>   - N6: `O_NONBLOCK` and a regular-file check at `analog.rs:112` and in `tree_sha256`. The fence widens to those two sites.
>   - N3: measure the largest capture count any example writes, and set the cap at 10× that, rounded up to a power of two, with a floor of 256. Refuse by name above the cap, and record the measured count and the constant in FEEDBACK.
> - **Q6: 10 s, then exit 70.**
> - **Q7: (a).** The 25 `check` verdicts, plus `verify` on `sentinel-01-minimal` and `sentinel-03`, under the suite lock.
> - **Don't push the stage-1 commits on their own.** A push costs a mint and a full CI run. Build stage 2 on top of them, run the pre-push gate once, then push once and open one PR.
> - **Quote this note verbatim** in `AET-WO-4419.FEEDBACK.md` under "Rulings quoted" (`docs/process.md` §7).

## Stage 1: measured and stopped (base `11f5e5d2`)

Evidence: `spike/4419/` (`PREDICTIONS.md` at `6c2f60da`, `STOP.md`, `out/`). Every run was in `~/bin/capped-run` in the
pinned image, with the host's load average on each line.

- **F1. S1x reproduced** (`run.rs:1492` on `11f5e5d2`). A chain 140 deep left 40 survivors after `pass`; 1,000 deep
  left 900. Fixed by B (Q1).
- **F2. S2x reproduced, as root and as a plain user** (`main.rs:1665`). Fixed by the one reader.
- **F3. The reaper never reaped (N1).** In `rustix` 1.x, `waitpid(None, …)` is `waitpid(0)`, the caller's own process
  group; `wait` is the −1 form. Every call whose tool left anything running cost about 1 s. Fixed by B.
- **F4. The memory bound was blind past 64 generations (N2, `RUL-13`).** Fixed by B's walk down.
- **F5. `read_capture` had no count cap (N3).** Q5 (a), below.
- **F6. Tool-named paths opened without `O_NONBLOCK` (N6).** Q5 (a), below.
- **F7. Failed prediction P6d.** `rustix` 1.1.5 still exports a safe `unshare`, deprecated. That does not change D's cost.
- **F8. Missed class in P12.** The inventory first counted only files in a tool's directory. Paths a tool names are
  a second class (N6).
- **F9. Correction of my own record.** The first stop commit (`aac0ec71`) counted 19 hash-list verdicts, said the
  bridge had no read-write directory, and missed N6. `c9e78ab5` corrected all three.
- **F10. Process: the stop was not on the bus.** The architect found it by reading the pane. Every stop and READY
  now goes to `architect.md` at once.

## Stage 2: built to the ruling

**What landed:**
- **`run::tool_file`**, the one reader of a file a tool could reach. It resolves the file beneath the directory the
  CLI made for the tool (`openat2` with `RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS`), opens it
  with `O_NONBLOCK`, requires a regular file on the opened handle, and reads one byte past the cap. Its refusal,
  `run::Unread`, names the plant.
  - Callers: kicad's report and fill's saved board (anchored at `scratch.tool`, not the file's parent); fab's
    Gerbers, drill, placement and ELF; cargo's dep-info, `.rustc_info.json` and ELF; each capture file; a foreign
    run's transmission; the booted platform; and `check support`'s netlist (S2x).
  - Removed: `kicad::tool_file`, `fab::read_output`, `firmware::read_beneath`. Each opened only the last component
    without following it, apart from `read_beneath`, which is now `tool_file`.
- **Reaper B (Q1, Q6).** `kill_descendants` snapshots the tool's whole tree at every pass, walking down from the
  reaper with no depth bound. It pins each pid with `pidfd_open`, checks that the pid is still below the reaper, then
  signals it through the pidfd. It loops until `wait(-1)` answers ECHILD. After 10 s, or when `pidfd_open` fails for a
  process that still exists, the reaper exits 70 and no verdict is written.
- **N2.** `tree_rss_kib` uses the same walk down.
- **N3 (Q5 (a)).** `read_capture` lists at most `renode::CAPTURE_MAX_FILES` entries. Past that, it names the directory
  and reads none of it.
- **N6 (Q5 (a)).** `analog::library_sha256` and `campaign::tree_sha256` open without blocking. `tree_sha256` now also
  checks that the opened handle is a regular file (`library_sha256` already did).
- **S3x (Q3 (a)).** `input::walk` refuses a control character in any crate path, by name. Its own commit is
  `30e67f79`.
- **Tests:**
  - `tests/sandbox_tier1.rs` (tools-only, Q2 (a)): a chain 1,000 deep, the memory bound 100 generations down, and
    `pidfd_open`, which fails by name if refused.
  - `tests/reader_fence.rs`: every other direct open or read in `aethelgard-cli`'s code, pinned to its role.
  - `tools_tier1`: the report planted as a symlink, a FIFO (under a 60 s deadline) and one byte over the cap, plus
    S2x's netlist symlink through `check support`. The two existing symlink and FIFO report tests now assert the
    plant's name.
  - Unit tests: the reader's plants (`run.rs`), S3x (`input.rs`), N3 (`main.rs`), and N6's FIFO (`analog.rs`). Each
    FIFO test has a writer that frees a waiting reader after 3 s, and the test fails if it waited.

**F11. Q4: the messages that move.** The kind and the exit code are unchanged everywhere.

| Site | Old | New |
|---|---|---|
| kicad report (`ToolError`, kicad-cli) | `no report: <io error>` (a link gave `Too many levels of symbolic links`) | `the report is a symbolic link, or is reached through one`, `… cannot be read: <io error>` |
| | `the report exceeds 16777216 bytes` | `the report is over 16777216 bytes` |
| fill's saved board | `no saved board: …`, `… exceeds 16777216 bytes` | `the saved board <plant>`, `… is over 16777216 bytes` |
| fab outputs (`ToolError`) | `no <name>: <io error>`, `<name> is not a regular file`, `<name> exceeds 16777216 bytes` | `the <name> <plant>`, e.g. `the sentinel-01-F_Cu.gbr is not a regular file`, `… is over 16777216 bytes` |
| cargo's dep-info | `cargo wrote no dep-info beside the ELF (<io error>)` | `cargo wrote no dep-info beside the ELF (<plant>)`, or `(is not UTF-8)` |
| `.rustc_info.json` | `` `.rustc_info.json`, cannot be read: <e> ``; `is over 1048576 bytes` | `` `.rustc_info.json`, <plant> ``, e.g. `` `.rustc_info.json`, is over 1048576 bytes `` |
| cargo's ELF | `… beneath its target directory: <io error>` | `… beneath its target directory: it <plant>` |
| a capture file | `` `<name>` is not a regular file beneath it: <e> ``; `` `<name>` is past 65536 bytes `` | `` `<name>` <plant> ``, e.g. `` `<name>` is over 65536 bytes `` |
| a capture directory | (none) | `holds more than 256 entries, so none is read` |
| a foreign transmission | `<port>'s transmission could not be read: <e>`; `<port>'s transmission is past 1048576 bytes` | `<port>'s transmission <plant>`, e.g. `… is over 1048576 bytes` (`boot_tier1`'s `a_capture_that_cannot_be_read_whole_is_named_and_not_archived` updated to match) |
| the booted platform (`UnreadableInput`) | `cannot read the booted platform: <e>` | `the booted platform <plant>` |
| `check support`'s netlist | `the exported netlist is unreadable` | `the exported netlist <plant>`, or `… is not UTF-8` |
| a crate path (`UnreadableInput`, 3) | (none) | `<path> in the crate has a control character in its name` |
| the sysroot hash | (none) | `<path> is not a regular file` |

`<plant>` is one of: `is a symbolic link, or is reached through one`, `is not beneath the tool's directory`,
`is not a regular file`, `is over <cap> bytes`, `cannot be read: <io error>`. The old exceeds-cap text included the cap
the same way; only the verb moved.

**F12. N6 in `tree_sha256` was a race, not a plant.** `STOP.md` N6 said a symlink to a FIFO blocks the open there. It
does not: the walk calls `fs::metadata` (which follows the link) and opens only a regular file. What remains is the
window between that `stat` and the `open`. The `O_NONBLOCK` and the check on the handle close it, but no planted test
can reach it, so its mutant (M11) survives by construction. `analog::library_sha256` opens before any `stat`, so its
FIFO is plantable and has a test (M8).

**F13. Mutants** (`spike/4419/mutants.sh`, record `spike/4419/out/mutants.txt`): one per guard this work order adds,
each run against the tests the guard lives in, in the pinned image inside `capped-run`.

| Id | Guard mutated | Result | Killed by |
|---|---|---|---|
| M1 | the walk down keeps one generation | killed | `sandbox_tier1` N2 test (ended by the wall bound) |
| M2 | `waitpid(None)` for `wait` (N1) | killed | `sandbox_tier1` chain test |
| M3 | the reader without `RESOLVE_NO_SYMLINKS` and `O_NOFOLLOW` | killed | `tools_tier1`: the report and the netlist symlinks |
| M4 | the reader without `O_NONBLOCK` | killed | `tools_tier1` FIFO test, by its 60 s deadline |
| M5 | the over-cap check never fires | killed | `tools_tier1` over-cap test |
| M6 | S3x's control-character check | killed | `input.rs` unit test |
| M7 | N3's count cap | killed | `main.rs` unit test |
| M8 | analog's open without `O_NONBLOCK` (N6) | killed | `analog.rs` unit test, by its elapsed check |
| M9 | a kept parent not re-checked alive after the child's read (F14's guard; at `c6723ac7`, with M1 and M2 rerun there) | **survives** | none: only a parent pid recycled mid-pass reaches it |
| M10 | a new direct `fs::read` in `kicad.rs` | killed | `reader_fence` |
| M11 | `tree_sha256` without its regular-file check | **survives** | none: F12, a stat-to-open race no planted test reaches |

M1 is killed only by the memory test. With a one-generation walk, the chain test still passes: each pass kills the
reaper's own children, their orphans reparent to the reaper (a subreaper), and the next pass kills those, so 1,000
passes at 1 ms fit the 10 s bound. The depth-free walk is what the memory bound needs, and what makes reaping one
pass instead of a thousand.

## Adversarial pass: the independent change review

One `security-reviewer` (read-only: no shell, no network, no writes) read the diff against `main` and the code at head,
against a threat model written from `docs/architecture.md` §6, `RUL-13` and `INV-06` (the tool is the attacker).

**Change review: 1 finding (0 blocking), 1 hardening, 2 threat-model updates.**

- **F14 (low, medium confidence), fixed in `c6723ac7`.** The reaper signalled a pid when its snapshot parent pid was in
  the tree, but that parent pid was not pinned. The tool could reap the parent mid-scan, the kernel could recycle the
  pid for an unrelated process, and a child of that process would pass. Now parents come first in `below`'s order,
  each kept with its pidfd. A child is the tool's only if its parent is the reaper, or a kept pid that is signalled
  again after the child's parent was read and is not yet reaped, so its pid was not recycled. There is no `unsafe`
  (rustix's signal 0 needs `from_raw_unchecked`) and no new rustix feature (`poll` on a pidfd needs `event`). Its
  mutant M9 survives by construction: only a recycled pid reaches it.
- **Hardening, not adopted: a hard-link check in the one reader.** As root, a hard link the tool uid plants to a
  root-only file is stopped by Landlock (`REFER` is never granted) and by `fs.protected_hardlinks`, not by the reader.
  An `st_nlink == 1` check would refuse cargo's ELF, which cargo hard-links from `deps/`. An owner check would not
  help, since the linked file is root's. Left to the backlog, for the architect.
- **Threat-model update 1: the N6 sites are not beneath a directory.** `analog::library_sha256` (the library the
  bridge names) and `campaign::tree_sha256` (the sysroot `rustc` prints) read absolute paths the tool names, following
  links. As root they hash any file the CLI can read. Only a digest leaves. The ruling's Q5 (a) scoped them to
  `O_NONBLOCK` and a regular-file check, which is what landed. Confining them (to the bridge's installed library and
  the toolchain's sysroot) is a backlog item.
- **Threat-model update 2:** the reaper now signals at any depth, so the pid-reuse surface covers grandchildren. That
  is F14's fix.
- **Note, acted on:** `reader_fence` missed the spelling `rustix::fs::open(`. It now scans for it, and both sites are
  listed (a scenario's base and `--out`, neither a tool's).

**F15. N3's cap, measured (Q5 (a)).** `spike/4419/verify.sh` polls every capture directory under a `verify` run's
`TMPDIR` every 20 ms and keeps the most regular files any one held. On `main`'s binary, in the pinned image: **9** for
sentinel-01-minimal and 9 for sentinel-03 (`target/q7-main.log`, runs 2 and 1–2). That is one file backend per stock
USART and UART, whatever the board's ports (`renode.rs` `capture_commands`). 10 × 9 = 90, rounded up to a power of two
is 128, and the floor makes it **256**: `renode::CAPTURE_MAX_FILES`.

**F16. Q7 (a): nothing moved.** Every run below used the pinned image, ran under the suite lock and went through
`capped-run`, one at a time. `main`'s binary is `5ffbdc67`; the branch's is built from `c6723ac7`'s code, the last
code change. Each line carries its load average.
- **The 25 `check` verdicts** (drc, drc-spec, erc, support, fill on five examples; `sentinel-02-bench-hse8` draws no
  board): the branch's stdout hashes are byte-identical to both of `main`'s runs (`spike/4419/out/hashes-main-1.txt`,
  `-2.txt`, `hashes-branch.txt`).
- **`verify`**: it exits 7, `not_verified` / `NoCampaign`, on both binaries, since no example here declares a
  campaign. It still emits, builds and boots each board, and reads its captures.

| Example | `main` (runs) | branch | max capture files |
|---|---|---|---|
| sentinel-01-minimal | `d1be00ca…` (2, 3) | `d1be00ca…` | 9 / 9 |
| sentinel-03 | `99497822…` (1, 2) | `99497822…` | 9 / 9 |

`main`'s run 1 of sentinel-01-minimal is void: it refused with `BridgeUnavailable` (exit 4) because the bridge was not
yet beside the binary. A `verify` needs `aethelgard-bridge` in the same directory. `verify.sh`'s poller `kill` failed
once the poller had already ended; under `set -e` that ended the script after its first example. This cost the branch's
sentinel-03 run, which was rerun alone, and `main`'s run 3, which was only for sentinel-01-minimal. Fixed in
`d7f22ffb`. The pre-push gate (`ci/prepush.sh`) passed at `d7f22ffb`: 16 tools-only rows, exit 0.

## The architect's rulings at review (2026-12-24, #510)

Quoted from the merge body of #510 (`401a0eca`), so they are in the repository (`docs/process.md` §7).

- **CI measured Docker's default seccomp:** `pidfd_open_is_permitted` and `a_thousand_deep_chain_is_reaped_before_the_reaper_exits` pass in the tools shards. The stop's one open question is closed by measurement.
- **F13 (M9 and M11 survive by construction):** accepted. M9 is reached only by a recycled pid, and M11 by a stat-to-open race. Both are named here.
- **F15:** N3's cap of 256 is accepted (9 measured; 10×9 rounded up to 128, so the floor of 256 applies).
- **The hard-link hardening, not adopted:** accepted. Landlock never grants `REFER`, and `fs.protected_hardlinks` stops the plant. An `st_nlink` check would refuse cargo's own ELF. It goes to the backlog, to revisit if `REFER` is ever granted.
- **Threat-model update 1:** the N6 sites still hash an absolute path the tool names, as root, so only a digest leaves. Confining each to its installed root goes to the backlog.
- **Threat-model update 2:** this is F14's fix. Nothing more is owed.

