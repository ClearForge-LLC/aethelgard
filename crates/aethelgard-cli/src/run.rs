//! Running an external tool: finding it, sandboxing it, and capturing what it
//! did (`docs/architecture.md` §6, ruled on PR #12).
//!
//! The CLI never runs a tool directly. It starts a copy of itself as a
//! *reaper*, in a new process group (so a signal to the CLI's group does not
//! reach it), with an empty environment, stdin from `/dev/null` (Renode's, a
//! held pipe: [`HELD_STDIN`]) and its working directory inside the call's
//! private temporary directory. The reaper
//! starts a *trampoline*, a third copy, in a process group of its own; the
//! trampoline confines itself with Landlock, installs the seccomp filter that
//! refuses every socket Landlock cannot see (AET-WO-0300a) and the non-socket
//! channels to other processes (AET-WO-1600), drops every capability it can
//! (AET-WO-1600), records the sandbox it achieved, and becomes the tool. The reaper waits. If the CLI
//! dies, by any signal, the reaper sees its parent change and kills the tool's
//! group and every descendant; a guardian removes the temporary directory.
//! Both are told the CLI's pid (`--cli-pid`) rather than sampling their parent,
//! so a CLI that dies before they look is seen at once (AET-WO-0300c).
//!
//! The status file the CLI reads (the sandbox line, then how the tool ended)
//! lives outside the tool's read-write directory, so the tool cannot forge it.

use std::env;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::os::unix::process::{CommandExt, ExitStatusExt, parent_id};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio, exit};
use std::thread;
use std::time::{Duration, Instant};

use landlock::{
    ABI, Access, AccessFs, AccessNet, CompatLevel, Compatible, LandlockStatus, Ruleset,
    RulesetAttr, RulesetCreatedAttr, RulesetStatus, Scope, path_beneath_rules,
};
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};

use rustix::fs::{
    AtFlags, CWD, Dir, FileType, Mode, OFlags, ResolveFlags, fchmod, fchown, fstat, openat,
    openat2, statat,
};
use rustix::io::Errno;
use rustix::process::{
    Gid, Pid, Resource, Rlimit, Signal, Uid, WaitOptions, geteuid, getpid, kill_process_group,
    set_child_subreaper, setrlimit,
};
use rustix::thread::{
    CapabilitySet, CapabilitySets, capabilities, capability_is_in_ambient_set,
    capability_is_in_bounding_set, clear_ambient_capability_set, no_new_privs,
    remove_capability_from_bounding_set, set_capabilities, set_thread_groups, set_thread_res_gid,
    set_thread_res_uid,
};
use seccompiler::{BpfProgram, apply_filter, sock_filter};

use crate::{EXIT_TOOL_ERROR, EXIT_TOOL_UNAVAILABLE, EXIT_UNREADABLE};

/// The argument that tells the reaper and the guardian the CLI's pid.
pub const CLI_PID_ARG: &str = "--cli-pid";

/// The variable through which `mcp` tells each CLI it starts its own pid, so a
/// CLI whose parent died before it armed its parent-death signal sees that at
/// once. Internal, like the first arguments: not part of the contract.
pub const PARENT_PID_VAR: &str = "AETHELGARD_INTERNAL_PARENT_PID";

/// The first argument that turns this binary into a reaper. It is not a
/// subcommand, so it never appears in the command tree.
pub const REAPER_ARG: &str = "--aethelgard-internal-reaper";

/// The first argument that turns this binary into the trampoline.
pub const CONFINE_ARG: &str = "--aethelgard-internal-confine";

/// The tools whose stdin is a pipe the CLI holds open until the reaper has
/// been waited for, not `/dev/null` (`AET-WO-4400j` D1, ruled
/// 2026-11-25T18:49Z): Renode, and the analog bridge, whose Renode inherits
/// its stdin. Started with `--console`, Renode 1.17.0's `ConsoleIOSource`
/// reads a redirected stdin and queues every byte, `-1` at its end
/// included, in an unbounded `BlockingCollection<int>` that nothing drains:
/// at `/dev/null`'s end, about 6 million `-1`s and 48 MiB of live heap per
/// wall second, 100.0 % of the heap's growth between two dumps of a
/// Sentinel-03 run (`spike/4400j/RESULTS.md` §2.3). A held pipe is never at
/// its end, so the reader blocks. Every other tool keeps `/dev/null`: one
/// that reads its stdin would wait on a held pipe until the wall bound.
pub const HELD_STDIN: [&str; 2] = ["renode", crate::analog::BRIDGE];

/// All a held stdin ever carries, written before the tool starts. Renode's
/// monitor reads it only at its prompt, which it reaches when a command of
/// `-e` fails and the rest, the commands' own `quit` included, is skipped. At
/// `/dev/null` the prompt read the end and Renode quit; on a pipe held empty
/// it waited for ever (CI run 45709090931, a failed platform load). This
/// quits it as the end did, adding the two lines `(machine-0) quit` and
/// `Renode is quitting` to its output, which no judge reads. A run whose
/// commands all succeed quits by its own `quit` and never reads it
/// (`spike/4400j/sh/quit.sh`, measured 2026-11-25).
pub const HELD_STDIN_LINE: &[u8] = b"quit\n";

/// Captured stdout, stderr and reports are bounded; more is a `ToolError`.
pub const MAX_CAPTURE: usize = 16 * 1024 * 1024;

/// Read-only for every tool: the system's executables, libraries and config.
const SYSTEM_DIRS: [&str; 6] = ["/usr", "/lib", "/lib64", "/bin", "/sbin", "/etc"];

/// The uid and gid every tool runs under when the CLI's effective uid is 0
/// (`AET-WO-1601` §1.2): `nobody` and `nogroup`. Measured, not chosen: the
/// analog bridge's libngspice reads `getpwuid(getuid())->pw_dir` unchecked, so
/// it dies under any uid without a passwd entry (65533 and 65520 measured), and
/// the pinned image lists only 0, 1000 (`kicad`, a login user) and 65534.
pub const TOOL_UID: u32 = 65534;
/// The gid every tool runs under when the CLI runs as root, and the group of
/// the directories only it and root may enter. Not 65534: `sync` and `_apt`
/// have that as their primary group in the image (adversarial F2). 65533 is
/// no passwd entry's group and has no group entry, so no other process holds
/// it, and no tool looks the group up (tier 2 runs every tool under it).
pub const TOOL_GID: u32 = 65533;

/// `RLIMIT_FSIZE`, soft and hard, for every tool (`AET-WO-1601` §1.6, review
/// A12.1). A file a tool leaves at this size is the witness that it was cut
/// off, whatever the tool's own exit status says.
pub const MAX_TOOL_FILE: u64 = 64 * 1024 * 1024;

/// A refusal: the call stops here and prints `{"ok":false,"error":…}`.
#[derive(Debug)]
pub struct Stop {
    pub code: u8,
    pub kind: &'static str,
    pub id: Option<String>,
    pub message: String,
}

impl Stop {
    pub fn unreadable(message: String) -> Self {
        Self {
            code: EXIT_UNREADABLE,
            kind: "UnreadableInput",
            id: None,
            message,
        }
    }
    /// A tool input over a cap (`RUL-13`); `message` names the input and the cap.
    pub fn too_large(message: String) -> Self {
        Self {
            code: EXIT_UNREADABLE,
            kind: "InputTooLarge",
            id: None,
            message,
        }
    }
    /// An input read but refused by name before any tool runs (exit 3), such
    /// as `simulate`'s `MalformedFirmware`.
    pub fn refused(kind: &'static str, message: String) -> Self {
        Self {
            code: EXIT_UNREADABLE,
            kind,
            id: None,
            message,
        }
    }
    pub fn missing(tool: &str) -> Self {
        Self {
            code: EXIT_TOOL_UNAVAILABLE,
            kind: "ToolMissing",
            id: Some(tool.to_owned()),
            message: format!("`{tool}` is not on PATH"),
        }
    }
    pub fn unusable(id: &str, message: String) -> Self {
        Self {
            code: EXIT_TOOL_UNAVAILABLE,
            kind: "ToolUnusable",
            id: Some(id.to_owned()),
            message,
        }
    }
    /// A required sandbox layer that cannot be enforced: exit 4,
    /// `SandboxUnavailable`, never a run without it (`INV-06`).
    pub fn sandbox(layer: &str, message: String) -> Self {
        Self {
            code: EXIT_TOOL_UNAVAILABLE,
            kind: "SandboxUnavailable",
            id: Some(layer.to_owned()),
            message,
        }
    }
    pub fn tool_error(tool: &str, message: String) -> Self {
        Self {
            code: EXIT_TOOL_ERROR,
            kind: "ToolError",
            id: Some(tool.to_owned()),
            message,
        }
    }
}

/// A tool found on the caller's `PATH`.
pub struct Tool {
    pub name: &'static str,
    /// The path as found on `PATH`; this is what is executed.
    pub path: PathBuf,
    /// What the verdict records the tool as (`AET-WO-4420` B2): its set's hash as [`bind`] records it, or a
    /// stand-in's own file's sha256 ([`admit`]); `None` for the engine itself.
    pub sha256: Option<String>,
}

impl Tool {
    /// Searches the caller's `PATH`, in order, for an executable `name`.
    pub fn find(name: &'static str) -> Result<Self, Stop> {
        let path_var = env::var_os("PATH").unwrap_or_default();
        if path_var.is_empty() {
            return Err(Stop::missing(name));
        }
        for dir in env::split_paths(&path_var) {
            // A relative entry (an empty one is the working directory) would run
            // whatever the caller happens to stand beside (review A12.2).
            if !dir.is_absolute() {
                return Err(Stop::unusable(
                    name,
                    format!("PATH entry {:?} is not an absolute path", dir),
                ));
            }
            let candidate = dir.join(name);
            let Ok(meta) = fs::metadata(&candidate) else {
                continue;
            };
            if !meta.is_file() {
                continue;
            }
            if meta.permissions().mode() & 0o111 == 0 {
                return Err(Stop::unusable(
                    name,
                    format!("{} is not executable", candidate.display()),
                ));
            }
            let sha256 = admit(name, Some(&candidate))?;
            return Ok(Self {
                name,
                path: candidate,
                sha256,
            });
        }
        Err(Stop::missing(name))
    }

    /// The directories Landlock must let the tool read: where it was found and,
    /// through any symlink, where it really lives.
    pub fn dirs(&self) -> Vec<PathBuf> {
        let mut dirs = Vec::new();
        if let Some(d) = self.path.parent() {
            dirs.push(d.to_path_buf());
        }
        if let Ok(real) = fs::canonicalize(&self.path)
            && let Some(d) = real.parent()
        {
            dirs.push(d.to_path_buf());
        }
        dirs
    }
}

/// The tools image's manifest of every file each executed tool runs or loads, written at image build by
/// `container/tool-manifest.sh` (AET-WO-4420, Q1 (a)). A fixed path: no caller names another (Q2).
pub const TOOLS_MANIFEST: &str = "/TOOLS-MANIFEST";

/// The manifest's cap (`RUL-13`): the pinned image's is 0.4 MiB.
const MAX_TOOLS_MANIFEST: u64 = 4 * 1024 * 1024;

/// Each tool's set as the image built from this commit's `container/Dockerfile` holds it: its sha256 and file count,
/// `container/TOOLS`'s set lines, held to that file by `tool_sets_are_container_tools`. Any change to a tool in the
/// image is an engine change (Q1 (a)), as `RENODE_BUILD` is. Until `container/IMAGE` names that image,
/// [`PREVIOUS_SETS`] holds the sets of the one it names (`AET-WO-5108` R1 (b)).
pub const TOOL_SETS: [(&str, &str, usize); 6] = [
    (
        "kicad-cli",
        "bb9ec40fbccec9b355366d4d1089c314faceff2eb767e4df1f46c8cdffe16a51",
        285,
    ),
    (
        "renode",
        "15f74329e280f4af198313f6e3adb2e8198dab706af00431e329c6d8ce35951b",
        1972,
    ),
    (
        "cargo",
        "6b46df4f825020128323a115a6a5ec34085e9faabe1e570c9714c3181aec5e5a",
        189,
    ),
    (
        "rustc",
        "a9f38ad0566ce1c8e178f76ce4e61be5ce84f8980122a83d94cce7dc398600d0",
        189,
    ),
    (
        "cargo-kani",
        "9644c45cf00210a220bda9826dabc576efd220c4a07dc7a02b31757ebd5df4f9",
        327,
    ),
    (
        "ngspice-library",
        "20a763b43e0e6f6c7a41e0753b50481715829adc72c33adf853500e025e0386a",
        14,
    ),
];

/// The sets of the image `container/IMAGE` names until the IMAGE bump that follows a `TOOL_SETS` change, each still
/// admitted beside its tool's current pin (`AET-WO-5108` R1 (b), ruled 2026-12-28T21:50Z). A new set can only be
/// published from `main` once `TOOL_SETS` pins it, and until `container/IMAGE` names that image every job on the
/// pinned image runs this engine against the old set. The IMAGE bump empties this, and
/// `previous_sets_are_exactly_the_pinned_image_s` holds it to `container/IMAGE`. Here: Renode as `8fa6db49` holds it,
/// before the two files `AET-WO-5108` adds (1970 files, now 1972).
pub const PREVIOUS_SETS: &[(&str, &str, usize)] = &[(
    "renode",
    "9b527137b13da6881d12348226439a1e834a4594fa5ab683d1233d47b4a0b1e0",
    1970,
)];

/// Every pin [`bound`] admits: [`TOOL_SETS`], then [`PREVIOUS_SETS`].
pub fn admitted() -> Vec<(&'static str, &'static str, usize)> {
    TOOL_SETS.iter().chain(PREVIOUS_SETS).copied().collect()
}

/// `tool` bound by what it is, or `ToolUnbound` (exit 4) naming it: `entry`, the path found on `PATH`, is one of its
/// set's files, and the set's files, hashed now, are a set this engine admits ([`admitted`], [`bind`]). A test build
/// (the `stand-ins` feature, which only `cargo test` turns on) runs an unbound tool, so its stand-ins can plant what
/// no real tool does; a release build never does (Q2 (a)). The hash to record: the set's ([`bind`]), or a stand-in's
/// own file's.
pub fn admit(tool: &'static str, entry: Option<&Path>) -> Result<Option<String>, Stop> {
    match bound(tool, entry) {
        Ok(recorded) => Ok(Some(recorded)),
        Err(_) if cfg!(feature = "stand-ins") => {
            // Noted on every admit, not in `bound`'s cache, so a second run in one process is noted too.
            STOOD_IN
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .insert(tool);
            Ok(entry.and_then(|e| file_sha256(&e.to_string_lossy()).ok()))
        }
        Err(message) => Err(Stop {
            code: EXIT_TOOL_UNAVAILABLE,
            kind: "ToolUnbound",
            id: Some(tool.to_owned()),
            message,
        }),
    }
}

/// Each tool [`admit`] ran unbound: only a `stand-ins` build can, and its verdicts say so (`"stand_ins": true`,
/// Q2 (a)) and its archives hold kind 42 (BQ4 (a)).
static STOOD_IN: std::sync::Mutex<std::collections::BTreeSet<&'static str>> =
    std::sync::Mutex::new(std::collections::BTreeSet::new());

/// The tools this process ran as stand-ins, sorted: [`admit`] admitted them unbound.
pub fn stood_in() -> Vec<&'static str> {
    STOOD_IN
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .iter()
        .copied()
        .collect()
}

/// `Ok` where stand-ins are `allowed` (a `stand-ins` build) or none ran; else why `what` is refused (Q2 (a): a
/// build without the feature refuses a stand-ins verdict or archive in every reader).
pub fn refuse_stand_ins(what: &str, stood: bool, allowed: bool) -> Result<(), String> {
    if stood && !allowed {
        Err(format!(
            "{what} ran a tool its set's hash does not bind (a stand-ins test build's); this build judges only bound tools"
        ))
    } else {
        Ok(())
    }
}

/// [`bind`] against [`TOOLS_MANIFEST`] and every [`admitted`] pin, once per tool and entry in a process: a set is up to
/// 2.6 GiB, hashed in about a second.
pub fn bound(tool: &'static str, entry: Option<&Path>) -> Result<String, String> {
    use std::collections::BTreeMap;
    use std::sync::{Mutex, OnceLock};
    type Seen = BTreeMap<(&'static str, Option<PathBuf>), Result<String, String>>;
    static SEEN: OnceLock<Mutex<Seen>> = OnceLock::new();
    let key = (tool, entry.map(Path::to_path_buf));
    let mut seen = SEEN
        .get_or_init(|| Mutex::new(BTreeMap::new()))
        .lock()
        .unwrap_or_else(|p| p.into_inner());
    seen.entry(key)
        .or_insert_with(|| bind(tool, entry, Path::new(TOOLS_MANIFEST), &admitted()))
        .clone()
}

/// Whether `tool`'s set binds: `manifest` names its files (`file <tool> <sha256> <path>` lines, in the order they
/// are hashed), `entry` (when given) is one of them, and their bytes now, as `sha256sum` lines, hash to a set line
/// `pins` holds for `tool` (more than one only while [`PREVIOUS_SETS`] holds one). Only the paths are taken from the
/// manifest; every hash is computed here. The reason, when it does not bind, names the first file that differs from
/// the manifest, or the set and every pin it is not.
///
/// What it returns is what a verdict records the tool as (`AET-WO-4420` B2, ruled BQ2): the same `sha256sum` lines
/// less every `*.repl`, hashed. For every tool but Renode that is the set's own hash. For Renode it leaves out the
/// stock platform files, which a run records one by one (`RENODE_FILES`), so another family's file moves no H7
/// verdict.
pub fn bind(
    tool: &str,
    entry: Option<&Path>,
    manifest: &Path,
    pins: &[(&str, &str, usize)],
) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    let wanted: Vec<(&str, usize)> = pins
        .iter()
        .filter(|(t, _, _)| *t == tool)
        .map(|&(_, pin, count)| (pin, count))
        .collect();
    if wanted.is_empty() {
        return Err(format!("this engine pins no set for `{tool}`"));
    }
    let text = read_capped(manifest, MAX_TOOLS_MANIFEST)
        .map_err(|e| format!("{}: {e}", manifest.display()))?;
    let mut lines = text.lines();
    if lines.next() != Some("aethelgard-tools-manifest 1") {
        return Err(format!(
            "{}'s first line is not the format",
            manifest.display()
        ));
    }
    let mut files = Vec::new();
    for l in lines {
        let mut f = l.splitn(4, ' ');
        if (f.next(), f.next()) == (Some("file"), Some(tool))
            && let (Some(listed), Some(path)) = (f.next(), f.next())
        {
            files.push((listed, path));
        }
    }
    if let Some(e) = entry
        && !files.iter().any(|(_, p)| Path::new(p) == e)
    {
        return Err(format!(
            "{} is not a file of the image's `{tool}` set ({})",
            e.display(),
            manifest.display()
        ));
    }
    let (mut set, mut recorded) = (Sha256::new(), Sha256::new());
    for (listed, path) in &files {
        let got = file_sha256(path).map_err(|e| {
            if e.ends_with(NOT_REGULAR) {
                format!("{path}, listed in the image's `{tool}` set, is not a regular file")
            } else {
                e
            }
        })?;
        if got != *listed {
            return Err(format!(
                "{path}'s bytes hash to {got}, not the {listed} the image's manifest lists for `{tool}`"
            ));
        }
        let line = format!("{got}  {path}\n");
        set.update(&line);
        if !path.ends_with(".repl") {
            recorded.update(&line);
        }
    }
    let got = crate::input::hex(set.finalize());
    if !wanted.contains(&(got.as_str(), files.len())) {
        let pinned: Vec<String> = wanted
            .iter()
            .map(|(pin, count)| format!("the {pin} ({count} files)"))
            .collect();
        return Err(format!(
            "the image's `{tool}` set is {got} ({} files), not {} this engine pins",
            files.len(),
            pinned.join(" or ")
        ));
    }
    Ok(crate::input::hex(recorded.finalize()))
}

/// [`file_sha256`]'s reason for a path that is not a regular file.
const NOT_REGULAR: &str = "is not a regular file";

/// A regular file's sha256, as hex. A device, FIFO or other non-file would never end its read: only a regular file
/// is hashed, and only as far as the length it had when opened.
pub fn file_sha256(path: &str) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    let file = File::open(path).map_err(|e| format!("{path}: {e}"))?;
    let len = file.metadata().map_err(|e| format!("{path}: {e}"))?;
    if !len.is_file() {
        return Err(format!("{path} {NOT_REGULAR}"));
    }
    let mut file = file.take(len.len());
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        match file.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => h.update(&buf[..n]),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(format!("{path}: {e}")),
        }
    }
    Ok(crate::input::hex(h.finalize()))
}

/// A file's text, refused past `cap` bytes.
fn read_capped(path: &Path, cap: u64) -> io::Result<String> {
    let mut text = String::new();
    File::open(path)?.take(cap + 1).read_to_string(&mut text)?;
    if text.len() as u64 > cap {
        return Err(io::Error::other(format!("over its {cap}-byte cap")));
    }
    Ok(text)
}

/// What the sandbox achieved, as the verdict reports it.
#[derive(Clone, Copy, Debug, serde::Serialize)]
pub struct SandboxReport {
    pub landlock_abi: i32,
    /// TCP bind and connect denied (Landlock ABI 4+). UDP is not covered.
    pub tcp_confined: bool,
    /// Signals and abstract Unix sockets scoped to the tool's own processes
    /// (Landlock ABI 6+).
    pub scoped: bool,
    /// `socket()` refused for every family, and `io_uring` refused, by the
    /// seccomp filter. Always true: the filter is required, so no verdict
    /// exists without it.
    pub sockets_denied: bool,
    /// True only when all three hold (`AET-WO-1601` §1.2, ruled on PR #96,
    /// `RUL-19`): the tool ran under [`TOOL_UID`] and [`TOOL_GID`], switched
    /// to and read back by the trampoline; the CLI's root is the initial user
    /// namespace's; and every path its read grant adds beyond the system set
    /// is root's and writable by no group or other. False otherwise, and
    /// `uid_boundary_unmet` names the first that failed.
    pub uid_boundary: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid_boundary_unmet: Option<Unmet>,
}

/// The first condition of `uid_boundary` that did not hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Unmet {
    /// The tool ran as the caller, because the CLI did not run as root.
    ToolUid,
    /// The CLI's root is not the initial namespace's: under rootless podman
    /// the namespace's owner can reach every process in it (`AET-WO-1601` R4).
    UserNamespace,
    /// A path the tool may read, beyond the system directories, is not root's
    /// alone (`AET-WO-1601` A1: Kani's kit in the pinned image).
    Toolchain,
}

impl SandboxReport {
    /// Filesystem rights are required and everything else is requested
    /// best-effort, so what was enforced follows from the effective ABI.
    fn from_abi(landlock_abi: i32, uid_boundary: bool) -> Self {
        Self {
            landlock_abi,
            tcp_confined: landlock_abi >= 4,
            scoped: landlock_abi >= 6,
            sockets_denied: true,
            uid_boundary,
            uid_boundary_unmet: (!uid_boundary).then_some(Unmet::ToolUid),
        }
    }

    /// `uid_boundary` false for `unmet`, unless an earlier condition already
    /// failed. A verdict with several tools takes each tool's report.
    pub fn unmet(&mut self, unmet: Option<Unmet>) {
        if self.uid_boundary && unmet.is_some() {
            self.uid_boundary = false;
            self.uid_boundary_unmet = unmet;
        }
    }
}

/// The CLI's user namespace is the initial one: its uid map is the identity
/// over every uid (`0 0 4294967295`), which only the initial namespace, or one
/// the real root made, can have. Read once per process.
fn initial_user_namespace() -> bool {
    static INITIAL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *INITIAL.get_or_init(|| {
        fs::read_to_string("/proc/self/uid_map").is_ok_and(|map| identity_map(&map))
    })
}

fn identity_map(map: &str) -> bool {
    map.split_whitespace().collect::<Vec<_>>() == ["0", "0", "4294967295"]
}

/// Whether an entry may stand in a toolchain, by the rule the image check
/// shares (`AET-WO-1602`, ruled on PR #96): owned by uid 0, not writable by
/// others, and writable by its group only when that group is gid 0, which
/// grants nothing beyond root. An ancestor of a granted path may also be a
/// sticky directory, such as `/tmp`, where no one but root can rename what
/// root put.
fn entry_ok(uid: u32, gid: u32, mode: u32, ancestor: bool) -> bool {
    let writable = mode & 0o002 != 0 || (mode & 0o020 != 0 && gid != 0);
    uid == 0 && (!writable || (ancestor && mode & 0o1000 != 0))
}

/// Whether `dir`, a path a tool's read grant adds beyond [`SYSTEM_DIRS`],
/// `/proc` and `/dev`, is root's alone: every ancestor of its real path, and
/// everything beneath it, links not followed (ruled on PR #96, condition 3).
/// Checked once per path per process.
fn toolchain_clean(dir: &Path) -> bool {
    static SEEN: std::sync::Mutex<std::collections::BTreeMap<PathBuf, bool>> =
        std::sync::Mutex::new(std::collections::BTreeMap::new());
    let Ok(real) = fs::canonicalize(dir) else {
        return false;
    };
    let exempt = SYSTEM_DIRS
        .iter()
        .chain(&["/proc", "/dev"])
        .any(|s| real.starts_with(s));
    if exempt {
        return true;
    }
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(&clean) = seen.get(&real) {
        return clean;
    }
    let ok = |p: &Path, ancestor: bool| {
        fs::symlink_metadata(p).is_ok_and(|m| {
            m.file_type().is_symlink() || entry_ok(m.uid(), m.gid(), m.mode(), ancestor)
        })
    };
    let mut clean = real.ancestors().skip(1).all(|a| ok(a, true));
    let mut stack = vec![real.clone()];
    while clean && let Some(d) = stack.pop() {
        clean = ok(&d, false);
        let Ok(entries) = fs::read_dir(&d) else {
            clean = false;
            break;
        };
        for entry in entries {
            let Ok(entry) = entry else {
                clean = false;
                break;
            };
            match entry.metadata() {
                Ok(m) if m.is_dir() => stack.push(entry.path()),
                Ok(m) if m.file_type().is_symlink() => {}
                Ok(m) => clean &= entry_ok(m.uid(), m.gid(), m.mode(), false),
                Err(_) => clean = false,
            }
        }
    }
    seen.insert(real, clean);
    clean
}

/// How a tool run ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended {
    Code(i32),
    Signal(i32),
    /// The reaper killed the tool at a bound (`run_bounded` only).
    Bounded(Bound),
}

/// Which bound a bounded run exceeded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bound {
    Wall,
    Memory,
}

/// A wall-clock bound and a resident-memory cap on a tool's process tree,
/// which the reaper enforces (`RUL-13` as amended for `simulate --firmware`,
/// ruled on PR #56, B1). Only `Invocation::run_bounded` sets them.
#[derive(Debug, Clone, Copy)]
pub struct Bounds {
    pub wall: Duration,
    pub rss_kib: u64,
}

pub struct Output {
    pub ended: Ended,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub sandbox: SandboxReport,
    /// Log lines a [`LogFilter`] dropped from stdout; 0 without one.
    pub dropped_log_lines: u64,
    /// A bounded run's peak tree RSS in KiB, sampled with the memory bound
    /// every 100 ms (`AET-WO-2302` D6); `None` for an unbounded run.
    pub peak_rss_kib: Option<u64>,
    /// The lines a [`LogFilter`]'s `summarise` took, one per key, in the order
    /// first seen; empty without one (`AET-WO-4400e` D7 (a)).
    pub summaries: Vec<Summary>,
    /// The occurrences a [`Summarise`] noted, one per key, in the order first
    /// seen; empty without one (`AET-WO-4400j` D2).
    pub noted: Vec<Summary>,
    /// Whether that [`Summarise`] reached its cap of keys, past which it keeps
    /// every line as written.
    pub summary_capped: bool,
    /// A guarded run's record lines cut past the log budget
    /// ([`LogFilter::records`]); 0 for every other run.
    pub records_cut: u64,
}

/// Identical log lines summarised (`AET-WO-4400e` D7 (a)): the first is kept
/// as any line is; every later one with the same key is counted here,
/// uncounted against the budget, with the first and last line's timestamp
/// (Renode's `hh:mm:ss.nnnnnnnnn`, as written).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    pub key: String,
    /// Every occurrence; the first is kept as written, the rest dropped.
    pub count: u64,
    pub first: String,
    pub last: String,
}

/// What a [`Summarise`] says of the log lines it has read (`AET-WO-4400j` D2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Emit {
    /// A whole log line, without its newline, kept as any line is: against
    /// the budget, and in the order emitted.
    Keep(String),
    /// One occurrence of `key`, at Renode's timestamp text `stamp`: the
    /// first, whose lines are kept as written, or a later one, whose lines are
    /// dropped, uncounted against the budget.
    Note { key: String, stamp: String },
}

/// A summary with state, reading in order every line the capture would keep
/// without it, after [`LogFilter`]'s `discard` and `summarise`
/// (`AET-WO-4400j` D2): a log line it may hold until a later one says what it
/// was, and keep, note or drop. A line `summarise` dropped never reaches it.
pub trait Summarise: Send {
    /// One whole log line, without its newline; what is kept and noted, in
    /// order, into `out`.
    fn line(&mut self, line: &str, out: &mut Vec<Emit>);
    /// A line that is not a log line (a marker, a read), which the capture
    /// keeps as written after `out`: what is held is released into `out`.
    fn other(&mut self, line: &str, out: &mut Vec<Emit>);
    /// The end: what is held, released into `out`.
    fn flush(&mut self, out: &mut Vec<Emit>);
    /// Whether it reached its cap of keys.
    fn capped(&self) -> bool;
}

/// A bounded reading of a tool's stdout for a tool whose log can flood it
/// (`AET-WO-2100` F23, `AET-WO-2301` P5): every byte up to `budget` is kept
/// as written, so a run that fits is read exactly as without a filter. Past
/// the budget, a log line (one that starts with `[`, Renode's timestamp) is
/// counted and dropped, except the first after the budget that contains each
/// of `keep`; every other line is kept. A log line `discard` takes is dropped
/// wherever it falls, uncounted and before the budget: one the judge never
/// reads (`AET-WO-4300b` fix 1, Renode's access log of a read). What is kept
/// is still capped at [`MAX_CAPTURE`].
#[derive(Clone, Copy)]
pub struct LogFilter {
    pub budget: usize,
    pub keep: &'static [&'static str],
    pub discard: fn(&str) -> bool,
    /// A log line's summary key, or `None` for a line kept as written
    /// (`AET-WO-4400e` D7 (a)): the first line of a key is kept; each later
    /// one is counted in [`Output::summaries`] and dropped uncounted.
    pub summarise: fn(&str) -> Option<String>,
    /// A guarded run's (`AET-WO-4417d2`): Tviburi's records
    /// ([`aethelgard_cli::records`]) pass no `discard`, summary or budget, so
    /// every witness and end reaches the judge, and every other record (a
    /// refusal) under the budget and the first past it, up to
    /// [`MAX_RECORDS_PAST_BUDGET`] (`D6`). The rest are cut and counted in
    /// [`Output::records_cut`], which the judge refuses by name: a refusal
    /// flood cannot pass [`MAX_CAPTURE`], and no record goes silently.
    /// `false` everywhere else.
    pub records: bool,
}

/// Never summarise: every line is kept as written.
pub fn summarise_none(_: &str) -> Option<String> {
    None
}

impl Output {
    /// stdout then stderr, as text, for tools whose answer is in their output.
    pub fn text(&self) -> String {
        let mut s = String::from_utf8_lossy(&self.stdout).into_owned();
        s.push('\n');
        s.push_str(&String::from_utf8_lossy(&self.stderr));
        s
    }

    /// The exit code; a tool killed by a signal gave no verdict (`ToolError`).
    pub fn code(&self, tool: &str) -> Result<i32, Stop> {
        match self.ended {
            Ended::Code(code) => Ok(code),
            Ended::Signal(sig) => Err(Stop::tool_error(
                tool,
                format!("{tool} was killed by signal {sig}"),
            )),
            Ended::Bounded(bound) => Err(Stop::tool_error(
                tool,
                format!("{tool} was killed at its {bound:?} bound"),
            )),
        }
    }

    /// The first non-empty line of stdout, trimmed: a tool's version string.
    pub fn first_line(&self) -> Option<String> {
        String::from_utf8_lossy(&self.stdout)
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .map(str::to_owned)
    }
}

/// One tool invocation.
pub struct Invocation<'a> {
    pub tool: &'a Tool,
    pub args: Vec<OsString>,
    /// Variables beyond `HOME` and `TMPDIR`, which always point at `workdir`.
    pub env: Vec<(&'static str, OsString)>,
    /// `HOME` and `TMPDIR`, and read-write for the tool.
    pub workdir: &'a Path,
    /// The tool's working directory, inside `workdir`.
    pub cwd: PathBuf,
    /// Where the reaper writes its status; must be outside `workdir`.
    pub status: PathBuf,
    pub read_only: Vec<PathBuf>,
    pub read_write: Vec<PathBuf>,
    /// Files the CLI made in `workdir` that the tool must rewrite in place,
    /// each held by descriptor ([`Writable`]). As root, each is given to the
    /// tool uid after the hand-over; empty for every tool but `check fill`'s.
    pub writable: Vec<&'a Writable>,
}

impl Invocation<'_> {
    /// Runs the tool through the reaper and waits for it.
    pub fn run(&self) -> Result<Output, Stop> {
        self.start(None, None, None)
    }

    /// As `run`, with the reaper killing the tool's tree past `bounds`, which
    /// it then reports as `Ended::Bounded`.
    pub fn run_bounded(&self, bounds: Bounds) -> Result<Output, Stop> {
        self.start(Some(bounds), None, None)
    }

    /// As [`run_bounded`](Self::run_bounded), reading stdout through `filter`.
    pub fn run_bounded_filtered(&self, bounds: Bounds, filter: LogFilter) -> Result<Output, Stop> {
        self.start(Some(bounds), Some(filter), None)
    }

    /// As [`run_bounded_filtered`](Self::run_bounded_filtered), with `summary`
    /// reading the log after the filter (`AET-WO-4400j` D2).
    pub fn run_bounded_summarised(
        &self,
        bounds: Bounds,
        filter: LogFilter,
        summary: Box<dyn Summarise>,
    ) -> Result<Output, Stop> {
        self.start(Some(bounds), Some(filter), Some(summary))
    }

    fn start(
        &self,
        bounds: Option<Bounds>,
        filter: Option<LogFilter>,
        summary: Option<Box<dyn Summarise>>,
    ) -> Result<Output, Stop> {
        let me = env::current_exe().map_err(|e| {
            Stop::tool_error(self.tool.name, format!("cannot find this executable: {e}"))
        })?;
        if geteuid().is_root() {
            hand_over(self.workdir, &self.writable).map_err(|e| {
                Stop::sandbox(
                    "uid",
                    format!(
                        "cannot hand {} to the tool uid: {e}",
                        self.workdir.display()
                    ),
                )
            })?;
        }
        let mut cmd = Command::new(me);
        cmd.arg(REAPER_ARG)
            .arg(CLI_PID_ARG)
            .arg(std::process::id().to_string())
            .arg("--status")
            .arg(&self.status);
        if let Some(b) = bounds {
            cmd.arg("--wall-ms")
                .arg(b.wall.as_millis().to_string())
                .arg("--rss-kib")
                .arg(b.rss_kib.to_string());
        }
        let system = SYSTEM_DIRS.iter().map(PathBuf::from);
        for p in system.chain(self.read_only.iter().cloned()) {
            cmd.arg("--ro").arg(p);
        }
        for p in std::iter::once(self.workdir.to_path_buf()).chain(self.read_write.iter().cloned())
        {
            cmd.arg("--rw").arg(p);
        }
        cmd.arg("--").arg(&self.tool.path).args(&self.args);
        // The write end lives until this call returns, after the reaper is
        // waited for; it is close-on-exec, so no child holds it. The line is
        // far below a pipe's buffer, so the write never waits for a reader.
        let (stdin, _held) = if HELD_STDIN.contains(&self.tool.name) {
            let pipe = |e: io::Error| {
                Stop::tool_error(self.tool.name, format!("cannot open its stdin pipe: {e}"))
            };
            let (read, mut write) = io::pipe().map_err(pipe)?;
            write.write_all(HELD_STDIN_LINE).map_err(pipe)?;
            (Stdio::from(read), Some(write))
        } else {
            (Stdio::null(), None)
        };
        cmd.env_clear()
            .env("HOME", self.workdir)
            .env("TMPDIR", self.workdir)
            .envs(self.env.iter().map(|(k, v)| (k, v)))
            .current_dir(&self.cwd)
            .stdin(stdin)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0);
        let mut child = cmd.spawn().map_err(|e| {
            Stop::tool_error(self.tool.name, format!("cannot start the reaper: {e}"))
        })?;
        let stdout = capture(child.stdout.take().expect("piped stdout"), filter, summary);
        let stderr = capture(child.stderr.take().expect("piped stderr"), None, None);
        let reaper = child.wait();
        let stdout = stdout.join().expect("stdout reader");
        let stderr = stderr.join().expect("stderr reader");
        let reaper = reaper.map_err(|e| {
            Stop::tool_error(self.tool.name, format!("waiting for the reaper: {e}"))
        })?;
        let (Some(stdout), Some(stderr)) = (stdout, stderr) else {
            return Err(Stop::tool_error(
                self.tool.name,
                format!("output exceeded {MAX_CAPTURE} bytes"),
            ));
        };
        let status = fs::read_to_string(&self.status).unwrap_or_default();
        let (sandbox, ended) =
            parse_status(&status, self.tool.name).map_err(|stop| match reaper.signal() {
                Some(sig) if stop.code == EXIT_TOOL_ERROR => Stop::tool_error(
                    self.tool.name,
                    format!("{} (the reaper died by signal {sig})", stop.message),
                ),
                _ => stop,
            })?;
        // A tool cut off at the cap may have exited on its own terms (a child
        // killed by SIGXFSZ under cargo, or EFBIG handled): its output then
        // cannot be read as pass or fail (AET-WO-1601 §1.6).
        if let Some(file) = at_the_cap(self.workdir) {
            return Err(Stop::tool_error(
                self.tool.name,
                format!(
                    "{} reached the {MAX_TOOL_FILE}-byte file-size cap (RLIMIT_FSIZE)",
                    file.display()
                ),
            ));
        }
        let mut sandbox = sandbox;
        if sandbox.uid_boundary {
            if !initial_user_namespace() {
                sandbox.unmet(Some(Unmet::UserNamespace));
            } else if !self.read_only.iter().all(|p| toolchain_clean(p)) {
                sandbox.unmet(Some(Unmet::Toolchain));
            }
        }
        Ok(stdout.into_output(ended, stderr.kept, sandbox, peak_of(&status)))
    }
}

/// Reads a pipe to its end, keeping at most `MAX_CAPTURE` bytes. Past that it
/// keeps draining, so the tool never blocks on a full pipe, and yields `None`.
/// A tool that prints forever is ended by the caller's timeout (`RUL-13`).
/// With a filter, what is kept is [`Filtered`]'s, with the dropped count.
fn capture(
    mut pipe: impl Read + Send + 'static,
    filter: Option<LogFilter>,
    summary: Option<Box<dyn Summarise>>,
) -> thread::JoinHandle<Option<Captured>> {
    thread::spawn(move || {
        let mut kept = Filtered::new(filter);
        kept.summary = summary;
        let mut chunk = [0u8; 64 * 1024];
        loop {
            match pipe.read(&mut chunk) {
                Ok(0) => return kept.finish(),
                Ok(n) => kept.push(&chunk[..n]),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(_) => return kept.finish(),
            }
        }
    })
}

/// A capture's kept bytes, the log lines it dropped, its summaries, its
/// [`Summarise`]'s notes, and whether that reached its cap.
struct Captured {
    kept: Vec<u8>,
    dropped: u64,
    summaries: Vec<Summary>,
    noted: Vec<Summary>,
    capped: bool,
    records_cut: u64,
}

impl Captured {
    /// A run's [`Output`]: this capture as its stdout, with what it dropped,
    /// summarised, noted and cut.
    fn into_output(
        self,
        ended: Ended,
        stderr: Vec<u8>,
        sandbox: SandboxReport,
        peak_rss_kib: Option<u64>,
    ) -> Output {
        Output {
            ended,
            stdout: self.kept,
            stderr,
            sandbox,
            dropped_log_lines: self.dropped,
            peak_rss_kib,
            summaries: self.summaries,
            noted: self.noted,
            summary_capped: self.capped,
            records_cut: self.records_cut,
        }
    }
}

/// The bytes a capture keeps: all of them without a filter; with one, every
/// whole line until the budget, then [`LogFilter`]'s rule line by line.
struct Filtered {
    filter: Option<LogFilter>,
    buf: Vec<u8>,
    /// A line not yet ended by a newline, once past the budget.
    partial: Vec<u8>,
    kept_once: Vec<bool>,
    /// Whether a record other than a witness or an end was kept past the
    /// budget.
    other_record_past_budget: bool,
    /// Records kept past the budget, and those cut there.
    records_past_budget: usize,
    records_cut: u64,
    dropped: u64,
    overflow: bool,
    summaries: Vec<Summary>,
    /// Each summary's index by key.
    summarised: std::collections::HashMap<String, usize>,
    /// A summary with state (`AET-WO-4400j` D2), its notes and each note's
    /// index by key; its own cap bounds the keys.
    summary: Option<Box<dyn Summarise>>,
    noted: Vec<Summary>,
    noted_at: std::collections::HashMap<String, usize>,
}

/// The most record lines a guarded run keeps past its log budget
/// ([`LogFilter::records`]): its witnesses and ends, two per guarded instance
/// (34 under Tviburi v0.3.0), and one other record, with room to spare. Past it a
/// record is cut, counted, and the run refused by name.
pub const MAX_RECORDS_PAST_BUDGET: usize = 256;

/// The most kinds a capture summarises (`AET-WO-4400e` adversarial pass,
/// F5); a line of a further kind is kept or dropped as any other line, so
/// a firmware writing ever new values cannot grow the CLI's memory.
const MAX_SUMMARIES: usize = 1024;

impl Filtered {
    fn new(filter: Option<LogFilter>) -> Self {
        let keep = filter.map_or(0, |f| f.keep.len());
        Self {
            filter,
            buf: Vec::new(),
            partial: Vec::new(),
            kept_once: vec![false; keep],
            other_record_past_budget: false,
            records_past_budget: 0,
            records_cut: 0,
            dropped: 0,
            overflow: false,
            summaries: Vec::new(),
            summarised: std::collections::HashMap::new(),
            summary: None,
            noted: Vec::new(),
            noted_at: std::collections::HashMap::new(),
        }
    }

    fn keep(&mut self, bytes: &[u8]) {
        if self.overflow || self.buf.len() + bytes.len() > MAX_CAPTURE {
            self.overflow = true;
            self.buf = Vec::new();
        } else {
            self.buf.extend_from_slice(bytes);
        }
    }

    fn push(&mut self, mut bytes: &[u8]) {
        let Some(filter) = self.filter else {
            return self.keep(bytes);
        };
        // Whole lines, so that `discard` reads each one whole.
        while !bytes.is_empty() {
            match bytes.iter().position(|&b| b == b'\n') {
                Some(i) => {
                    self.partial.extend_from_slice(&bytes[..=i]);
                    bytes = &bytes[i + 1..];
                    self.line(filter);
                }
                None => {
                    // A line longer than the cap is an overflow, not a hang.
                    if self.partial.len() + bytes.len() > MAX_CAPTURE {
                        self.overflow = true;
                        self.partial.clear();
                    } else {
                        self.partial.extend_from_slice(bytes);
                    }
                    bytes = &[];
                }
            }
        }
    }

    /// One whole line: discarded if `discard` takes it, kept under the
    /// budget, past it by [`LogFilter`]'s rule.
    fn line(&mut self, filter: LogFilter) {
        let line = std::mem::take(&mut self.partial);
        if !line.starts_with(b"[") {
            // What a summary holds is released before a marker or a read.
            let mut out = Vec::new();
            if let Some(s) = self.summary.as_mut() {
                s.other(&String::from_utf8_lossy(&line), &mut out);
            }
            self.emitted(filter, out);
            return self.keep(&line);
        }
        let text = String::from_utf8_lossy(&line);
        if filter.records && aethelgard_cli::records::is_record(&text) {
            return self.record(filter, &line);
        }
        if (filter.discard)(text.trim_end_matches(['\n', '\r'])) {
            return;
        }
        if let Some(key) = (filter.summarise)(text.trim_end_matches(['\n', '\r'])) {
            let stamp = text.get(1..19).unwrap_or_default().to_owned();
            if let Some(&i) = self.summarised.get(&key) {
                let s = &mut self.summaries[i];
                s.count += 1;
                s.last = stamp;
                return;
            }
            if self.summaries.len() < MAX_SUMMARIES {
                self.summarised.insert(key.clone(), self.summaries.len());
                self.summaries.push(Summary {
                    key,
                    count: 1,
                    first: stamp.clone(),
                    last: stamp,
                });
            }
        }
        if let Some(s) = self.summary.as_mut() {
            let mut out = Vec::new();
            s.line(text.trim_end_matches(['\n', '\r']), &mut out);
            return self.emitted(filter, out);
        }
        self.admit(filter, &line);
    }

    /// A record line of a guarded run, by [`LogFilter::records`]' rule.
    fn record(&mut self, filter: LogFilter, line: &[u8]) {
        if self.buf.len() < filter.budget {
            return self.keep(line);
        }
        let lasting = aethelgard_cli::records::lasting(&String::from_utf8_lossy(line));
        if self.records_past_budget < MAX_RECORDS_PAST_BUDGET
            && (lasting || !self.other_record_past_budget)
        {
            self.other_record_past_budget |= !lasting;
            self.records_past_budget += 1;
            return self.keep(line);
        }
        self.records_cut += 1;
        self.dropped += 1;
    }

    /// What a [`Summarise`] emitted: each kept line admitted, in order, and
    /// each note counted.
    fn emitted(&mut self, filter: LogFilter, out: Vec<Emit>) {
        for e in out {
            match e {
                Emit::Keep(mut l) => {
                    l.push('\n');
                    self.admit(filter, l.as_bytes());
                }
                Emit::Note { key, stamp } => match self.noted_at.get(&key) {
                    Some(&i) => {
                        let n = &mut self.noted[i];
                        n.count += 1;
                        n.last = stamp;
                    }
                    None => {
                        self.noted_at.insert(key.clone(), self.noted.len());
                        self.noted.push(Summary {
                            key,
                            count: 1,
                            first: stamp.clone(),
                            last: stamp,
                        });
                    }
                },
            }
        }
    }

    /// Releases what a [`Summarise`] holds.
    fn flush_summary(&mut self, filter: LogFilter) {
        let mut out = Vec::new();
        if let Some(s) = self.summary.as_mut() {
            s.flush(&mut out);
        }
        self.emitted(filter, out);
    }

    /// One log line kept under the budget, past it by [`LogFilter`]'s rule.
    fn admit(&mut self, filter: LogFilter, line: &[u8]) {
        if self.buf.len() < filter.budget {
            return self.keep(line);
        }
        let text = String::from_utf8_lossy(line);
        if let Some(i) = filter
            .keep
            .iter()
            .enumerate()
            .position(|(i, k)| !self.kept_once[i] && text.contains(k))
        {
            self.kept_once[i] = true;
            return self.keep(line);
        }
        self.dropped += 1;
    }

    fn finish(mut self) -> Option<Captured> {
        // Only a filter fills `partial`.
        if let Some(filter) = self.filter.filter(|_| !self.partial.is_empty()) {
            self.line(filter);
        }
        if let Some(filter) = self.filter {
            self.flush_summary(filter);
        }
        let capped = self.summary.as_ref().is_some_and(|s| s.capped());
        (!self.overflow).then_some(Captured {
            kept: self.buf,
            dropped: self.dropped,
            summaries: self.summaries,
            noted: self.noted,
            capped,
            records_cut: self.records_cut,
        })
    }
}

/// The mode a root CLI's `workdir` has once the tool uid owns it: root's,
/// writable by [`TOOL_GID`] alone, and sticky, so the tool uid can create
/// entries but cannot rename or remove one root made (`AET-WO-1601` §1.2).
const HANDED_OVER: u32 = 0o1770;

/// As root, hands `workdir` to the tool uid the first time a tool runs in it
/// (`AET-WO-1601` §1.2). Until then it is root's alone (0700), and everything
/// in it is the CLI's: the hashed copies and the files the CLI wrote beside
/// them. Those are sealed (files 0444, directories 0555), all by descriptor
/// and never following a link; then the directory becomes root's, group
/// [`TOOL_GID`], mode [`HANDED_OVER`]. A later call on the same directory
/// finds it handed over and touches nothing in it: the tool uid has had it
/// since, so root acts there by no path. Then each of `writable` is given
/// to the tool uid by its descriptor ([`Writable::give`]).
fn hand_over(workdir: &Path, writable: &[&Writable]) -> Result<(), String> {
    seal_once(workdir)?;
    for w in writable {
        w.give()?;
    }
    Ok(())
}

/// [`hand_over`]'s first part: the seal and the directory's new owner, once.
fn seal_once(workdir: &Path) -> Result<(), String> {
    let dir = openat(
        CWD,
        workdir,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map_err(|e| errno("open", e))?;
    let st = fstat(&dir).map_err(|e| errno("stat", e))?;
    let perm = st.st_mode & 0o7777;
    match (st.st_uid, st.st_gid, perm) {
        (0, TOOL_GID, HANDED_OVER) => Ok(()),
        (0, 0, 0o700) => {
            seal(dir.as_fd(), 0)?;
            fchown(&dir, None, Some(Gid::from_raw(TOOL_GID))).map_err(|e| errno("chown", e))?;
            fchmod(&dir, Mode::from_raw_mode(HANDED_OVER)).map_err(|e| errno("chmod", e))
        }
        (uid, gid, mode) => Err(format!(
            "it is {uid}:{gid} mode {mode:o}, neither the CLI's own nor handed over"
        )),
    }
}

/// A file the CLI made in a `workdir` no tool has had yet, which the tool
/// must rewrite in place (`check fill`'s `--save-board`, `AET-WO-4423` A3b,
/// ruled 18:33Z). It is held by descriptor from the moment it is opened,
/// so once the tool uid has the directory, root gives it the file by that
/// descriptor alone, never by its path.
#[derive(Debug)]
pub struct Writable {
    fd: OwnedFd,
    shown: String,
}

impl Writable {
    /// Opens `rel` beneath `workdir`. Refused, by name, unless `workdir` is
    /// the CLI's own and not yet handed over (its user's, mode 0700), and
    /// `rel` is a regular file of the CLI's user with one link, reached with
    /// no `..`, no symlink at any component and no magic link.
    pub fn open(workdir: &Path, rel: &Path) -> Result<Writable, String> {
        let shown = rel.display().to_string();
        let refuse = |why: String| format!("{shown} is not a file the CLI made in this run: {why}");
        let me = geteuid().as_raw();
        let dir = openat(
            CWD,
            workdir,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .map_err(|e| refuse(errno("open its directory", e)))?;
        let d = fstat(&dir).map_err(|e| refuse(errno("stat its directory", e)))?;
        if (d.st_uid, d.st_mode & 0o7777) != (me, 0o700) {
            return Err(refuse(format!(
                "its directory is {}:{} mode {:o}, not the CLI's own before any tool ran",
                d.st_uid,
                d.st_gid,
                d.st_mode & 0o7777
            )));
        }
        let fd = openat2(
            &dir,
            rel,
            OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC,
            Mode::empty(),
            ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_MAGICLINKS,
        )
        .map_err(|e| refuse(errno("open it beneath its directory, following no link", e)))?;
        let st = fstat(&fd).map_err(|e| refuse(errno("stat it", e)))?;
        if FileType::from_raw_mode(st.st_mode) != FileType::RegularFile {
            return Err(refuse("not a regular file".to_owned()));
        }
        if (st.st_uid, st.st_nlink) != (me, 1) {
            return Err(refuse(format!(
                "uid {} with {} link(s), not the CLI's with one",
                st.st_uid, st.st_nlink
            )));
        }
        Ok(Writable { fd, shown })
    }

    /// As root, gives the file to the tool uid by its descriptor:
    /// [`TOOL_UID`]:[`TOOL_GID`], mode 0600.
    fn give(&self) -> Result<(), String> {
        fchown(
            &self.fd,
            Some(Uid::from_raw(TOOL_UID)),
            Some(Gid::from_raw(TOOL_GID)),
        )
        .and_then(|()| fchmod(&self.fd, Mode::from_raw_mode(0o600)))
        .map_err(|e| errno(&format!("give the tool {}", self.shown), e))
    }
}

/// As root, makes `dir`, which the CLI made and no tool has had, a directory
/// the tool uid may add to but not change: root's, group [`TOOL_GID`], mode
/// [`HANDED_OVER`]. [`seal`] keeps that mode. `prove` marks the crate's root
/// so, where cargo writes the `Cargo.lock` a crate without one needs
/// (adversarial F4a: sealed 0555, every such `prove` became exit 5).
pub fn add_only(dir: &Path) -> io::Result<()> {
    let fd = openat(
        CWD,
        dir,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )?;
    fchown(&fd, None, Some(Gid::from_raw(TOOL_GID)))?;
    fchmod(&fd, Mode::from_raw_mode(HANDED_OVER))?;
    Ok(())
}

/// Seals everything below `dir` read-only, by descriptor. Every entry must be
/// root's, and a file or a directory: nothing else has had the directory yet,
/// and the CLI copies no link. A directory [`add_only`] marked keeps its mode.
fn seal(dir: BorrowedFd<'_>, depth: usize) -> Result<(), String> {
    if depth > 64 {
        return Err("the copy is more than 64 directories deep".to_owned());
    }
    let mut names = Vec::new();
    for entry in Dir::read_from(dir).map_err(|e| errno("read a directory", e))? {
        let entry = entry.map_err(|e| errno("read a directory", e))?;
        let name = entry.file_name().to_owned();
        if name.as_bytes() != b"." && name.as_bytes() != b".." {
            names.push(name);
        }
    }
    for name in names {
        let shown = String::from_utf8_lossy(name.as_bytes()).into_owned();
        let st = statat(dir, name.as_c_str(), AtFlags::SYMLINK_NOFOLLOW)
            .map_err(|e| errno(&format!("stat {shown}"), e))?;
        if st.st_uid != 0 {
            return Err(format!("{shown} is not root's before any tool ran"));
        }
        let (flags, mode) = match FileType::from_raw_mode(st.st_mode) {
            FileType::Directory => (OFlags::DIRECTORY, 0o555),
            FileType::RegularFile => (OFlags::NONBLOCK | OFlags::NOCTTY, 0o444),
            _ => return Err(format!("{shown} is not a file or a directory")),
        };
        let fd = openat(
            dir,
            name.as_c_str(),
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | flags,
            Mode::empty(),
        )
        .map_err(|e| errno(&format!("open {shown}"), e))?;
        let opened = fstat(&fd).map_err(|e| errno(&format!("stat {shown}"), e))?;
        if mode == 0o555 {
            seal(fd.as_fd(), depth + 1)?;
            if (opened.st_gid, opened.st_mode & 0o7777) == (TOOL_GID, HANDED_OVER) {
                continue;
            }
        }
        fchmod(&fd, Mode::from_raw_mode(mode)).map_err(|e| errno(&format!("chmod {shown}"), e))?;
    }
    Ok(())
}

/// A regular file under `dir` at [`MAX_TOOL_FILE`] bytes or more: what a write
/// cut off by `RLIMIT_FSIZE` leaves. Links are not followed.
fn at_the_cap(dir: &Path) -> Option<PathBuf> {
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for entry in fs::read_dir(&d).into_iter().flatten().flatten() {
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_dir() {
                stack.push(entry.path());
            } else if meta.is_file() && meta.len() >= MAX_TOOL_FILE {
                return Some(entry.path());
            }
        }
    }
    None
}

/// Why a file a tool could reach was not read. Each names what the tool could
/// have planted there.
#[derive(Debug)]
pub enum Unread {
    /// A symbolic link at its name, or at any directory on the way to it.
    Link,
    /// It resolves outside the directory it must be beneath.
    Outside,
    /// A FIFO, socket, device or directory.
    NotRegular,
    /// Larger than the cap, which is named.
    OverCap(u64),
    /// Absent, or unreadable for another reason.
    Io(io::Error),
}

impl std::fmt::Display for Unread {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Unread::Link => f.write_str("is a symbolic link, or is reached through one"),
            Unread::Outside => f.write_str("is not beneath the tool's directory"),
            Unread::NotRegular => f.write_str("is not a regular file"),
            Unread::OverCap(cap) => write!(f, "is over {cap} bytes"),
            Unread::Io(e) => write!(f, "cannot be read: {e}"),
        }
    }
}

/// The one reader of a file a tool could reach (`AET-WO-4419`): `file`,
/// resolved beneath `dir` alone, with no `..` out of it, no symlink at any
/// component and no magic link. It is opened without blocking, so a FIFO is
/// refused rather than waited on, must be a regular file, and is read to at
/// most `cap` bytes. As root, `dir` may belong to the tool uid (`AET-WO-1601`
/// §1.2), and root must not read through a path that uid chose. Every read
/// of a tool-reachable file in this crate goes through here
/// (`tests/reader_fence.rs` holds the rest to their roles).
pub fn tool_file(dir: &Path, file: &Path, cap: u64) -> Result<Vec<u8>, Unread> {
    let rel = file.strip_prefix(dir).map_err(|_| Unread::Outside)?;
    let unread = |e: Errno| match e {
        Errno::LOOP => Unread::Link,
        Errno::XDEV => Unread::Outside,
        e => Unread::Io(e.into()),
    };
    let at = openat(
        CWD,
        dir,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map_err(unread)?;
    let fd = openat2(
        &at,
        rel,
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
        Mode::empty(),
        ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_MAGICLINKS,
    )
    .map_err(unread)?;
    let opened = File::from(fd);
    if !opened.metadata().map_err(Unread::Io)?.is_file() {
        return Err(Unread::NotRegular);
    }
    let mut bytes = Vec::new();
    opened
        .take(cap + 1)
        .read_to_end(&mut bytes)
        .map_err(Unread::Io)?;
    if bytes.len() as u64 > cap {
        return Err(Unread::OverCap(cap));
    }
    Ok(bytes)
}

/// [`tool_file`] for a caller whose every refusal is `tool`'s `ToolError`:
/// "the `what` …", naming the plant.
pub fn tool_output(
    tool: &str,
    what: &str,
    dir: &Path,
    file: &Path,
    cap: u64,
) -> Result<Vec<u8>, Stop> {
    tool_file(dir, file, cap).map_err(|e| Stop::tool_error(tool, format!("the {what} {e}")))
}

/// The status file holds one line about the sandbox, then one about how the
/// tool ended: `sandbox abi=8 uid_boundary=1` then `ended code=0` or `ended signal=9`;
/// or a single `unavailable …` or `spawn-error …` line. A bounded run's
/// reaper adds `peak rss_kib=N` after it: the highest tree RSS its samples
/// saw (`AET-WO-2302` D6), read by [`peak_of`].
fn parse_status(status: &str, tool: &str) -> Result<(SandboxReport, Ended), Stop> {
    let mut lines = status.lines();
    let first = lines.next().unwrap_or_default();
    if let Some(rest) = first.strip_prefix("unavailable ") {
        // Only the trampoline writes this line: `descriptors`, `uid`,
        // `landlock`, `seccomp`, `capabilities` or `fsize`.
        let (layer, reason) = rest.split_once(' ').unwrap_or((rest, ""));
        return Err(Stop::sandbox(
            layer,
            format!("the required {layer} sandbox layer cannot be enforced: {reason}"),
        ));
    }
    let sandbox = first
        .strip_prefix("sandbox abi=")
        .and_then(|rest| rest.split_once(" uid_boundary="))
        .and_then(|(abi, uid)| {
            let uid_boundary = match uid {
                "1" => true,
                "0" => false,
                _ => return None,
            };
            Some(SandboxReport::from_abi(abi.parse().ok()?, uid_boundary))
        })
        .ok_or_else(|| Stop::tool_error(tool, "the reaper reported no sandbox".to_owned()))?;
    let second = lines.next().unwrap_or_default();
    if let Some(reason) = second.strip_prefix("spawn-error ") {
        return Err(Stop::unusable(
            tool,
            format!("cannot start {tool}: {reason}"),
        ));
    }
    let ended = second
        .strip_prefix("ended ")
        .and_then(|rest| match rest.split_once('=') {
            Some(("code", v)) => v.parse().ok().map(Ended::Code),
            Some(("signal", v)) => v.parse().ok().map(Ended::Signal),
            Some(("bound", "wall")) => Some(Ended::Bounded(Bound::Wall)),
            Some(("bound", "memory")) => Some(Ended::Bounded(Bound::Memory)),
            _ => None,
        })
        .ok_or_else(|| {
            Stop::tool_error(
                tool,
                "the reaper did not report how the tool ended".to_owned(),
            )
        })?;
    Ok((sandbox, ended))
}

/// A bounded run's peak tree RSS in KiB, from its status file's third line
/// (`peak rss_kib=N`); `None` without one, or when it is not exactly that.
fn peak_of(status: &str) -> Option<u64> {
    let digits = status.lines().nth(2)?.strip_prefix("peak rss_kib=")?;
    let ok = !digits.is_empty()
        && digits.bytes().all(|b| b.is_ascii_digit())
        && (digits == "0" || !digits.starts_with('0'));
    ok.then(|| digits.parse().ok()).flatten()
}

/// The internal arguments shared by the reaper and the trampoline:
/// `--cli-pid N --status F [--ro P]… [--rw P]… -- TOOL ARGS…`.
struct Internal {
    cli_pid: u32,
    status: PathBuf,
    bounds: Option<Bounds>,
    read_only: Vec<PathBuf>,
    read_write: Vec<PathBuf>,
    tool: Vec<OsString>,
}

/// A pid exactly as this binary writes one: decimal digits with no sign and no
/// leading zero, at most `i32::MAX`. Anything else is `None`, a refusal.
pub(crate) fn pid_arg(arg: &OsStr) -> Option<u32> {
    let s = arg.to_str()?;
    if s.starts_with('0') || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse::<i32>().ok().map(i32::unsigned_abs)
}

fn parse_internal(args: &[OsString]) -> Internal {
    let (mut cli_pid, mut status) = (None, None);
    let (mut wall_ms, mut rss_kib) = (None, None);
    let number = |a: Option<&OsString>| -> u64 {
        a.and_then(|a| a.to_str())
            .filter(|s| !s.starts_with('0') && s.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|s| s.parse().ok())
            .unwrap_or_else(|| exit(64))
    };
    let (mut read_only, mut read_write, mut tool) = (Vec::new(), Vec::new(), Vec::new());
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.to_str() {
            // Once only: a second pid could only contradict the first.
            Some(CLI_PID_ARG) if cli_pid.is_none() => {
                cli_pid = Some(
                    it.next()
                        .and_then(|a| pid_arg(a))
                        .unwrap_or_else(|| exit(64)),
                );
            }
            Some("--status") => status = it.next().map(PathBuf::from),
            Some("--wall-ms") if wall_ms.is_none() => wall_ms = Some(number(it.next())),
            Some("--rss-kib") if rss_kib.is_none() => rss_kib = Some(number(it.next())),
            Some("--ro") => read_only.extend(it.next().map(PathBuf::from)),
            Some("--rw") => read_write.extend(it.next().map(PathBuf::from)),
            Some("--") => {
                tool = it.cloned().collect();
                break;
            }
            _ => exit(64),
        }
    }
    let bounds = match (wall_ms, rss_kib) {
        (Some(ms), Some(kib)) => Some(Bounds {
            wall: Duration::from_millis(ms),
            rss_kib: kib,
        }),
        (None, None) => None,
        _ => exit(64),
    };
    match (cli_pid, status) {
        (Some(cli_pid), Some(status)) if !tool.is_empty() => Internal {
            cli_pid,
            status,
            bounds,
            read_only,
            read_write,
            tool,
        },
        _ => exit(64),
    }
}

/// The reaper: `aethelgard --aethelgard-internal-reaper <internal args>`.
/// Unconfined, so it can clean up; never returns. It never sets a death signal
/// on itself: it has to outlive the CLI to clean up after it.
pub fn reaper_main(args: &[OsString]) -> ! {
    let internal = parse_internal(args);
    if parent_id() != internal.cli_pid {
        // The CLI died before this process looked: start nothing.
        exit(70);
    }
    // Orphans the tool leaves, a double-forked daemon in its own session
    // included, are reparented here, so none outlives the call.
    if set_child_subreaper(Some(getpid())).is_err() {
        exit(70);
    }
    let Ok(me) = env::current_exe() else { exit(70) };
    let Ok(mut child) = Command::new(me)
        .arg(CONFINE_ARG)
        .args(args)
        .process_group(0)
        .spawn()
    else {
        exit(70);
    };
    let tool_group = Pid::from_child(&child);
    let started = Instant::now();
    let mut tick: u32 = 0;
    // The highest tree RSS the bound's samples saw (`AET-WO-2302` D6),
    // reported after how the tool ended.
    let mut peak: u64 = 0;
    loop {
        match child.try_wait() {
            Ok(Some(ended)) => {
                // Whatever the tool left running dies with it.
                let _ = kill_process_group(tool_group, Signal::KILL);
                if !kill_descendants() {
                    exit(70);
                }
                let line = match (ended.code(), ended.signal()) {
                    (Some(code), _) => format!("ended code={code}"),
                    (None, Some(sig)) => format!("ended signal={sig}"),
                    (None, None) => "ended unknown".to_owned(),
                };
                let appended = fs::OpenOptions::new()
                    .append(true)
                    .open(&internal.status)
                    .and_then(|mut f| {
                        writeln!(f, "{line}")?;
                        match internal.bounds {
                            Some(_) => writeln!(f, "peak rss_kib={peak}"),
                            None => Ok(()),
                        }
                    });
                exit(if appended.is_ok() { 0 } else { 70 });
            }
            Ok(None) => {}
            Err(_) => exit(70),
        }
        if parent_id() != internal.cli_pid {
            // The CLI is gone: take everything the tool started. The guardian
            // removes the temporary directory.
            let _ = kill_process_group(tool_group, Signal::KILL);
            let _ = child.wait();
            if !kill_descendants() {
                exit(70);
            }
            exit(70);
        }
        if let Some(b) = internal.bounds {
            // The memory is read every fifth tick (100 ms): a full /proc scan.
            let over = if started.elapsed() > b.wall {
                Some("wall")
            } else if tick.is_multiple_of(5) && {
                peak = peak.max(tree_rss_kib());
                peak > b.rss_kib
            } {
                Some("memory")
            } else {
                None
            };
            if let Some(which) = over {
                let _ = kill_process_group(tool_group, Signal::KILL);
                let _ = child.wait();
                if !kill_descendants() {
                    exit(70);
                }
                let appended = fs::OpenOptions::new()
                    .append(true)
                    .open(&internal.status)
                    .and_then(|mut f| writeln!(f, "ended bound={which}\npeak rss_kib={peak}"));
                exit(if appended.is_ok() { 0 } else { 70 });
            }
            tick = tick.wrapping_add(1);
        }
        thread::sleep(Duration::from_millis(20));
    }
}

/// Every process below `me`, from one snapshot of `/proc`, walked down from
/// `me` with no depth bound (`AET-WO-4419`: the walk up it replaced stopped at
/// 64 generations, so the memory bound missed anything deeper).
fn below(me: u32) -> Vec<u32> {
    let mut children: std::collections::BTreeMap<u32, Vec<u32>> = Default::default();
    for entry in fs::read_dir("/proc").into_iter().flatten().flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|n| n.parse::<u32>().ok())
        else {
            continue;
        };
        if let Some(ppid) = ppid_of(pid) {
            children.entry(ppid).or_default().push(pid);
        }
    }
    let mut out = Vec::new();
    let mut stack = vec![me];
    while let Some(p) = stack.pop() {
        for &c in children.get(&p).into_iter().flatten() {
            out.push(c);
            stack.push(c);
        }
    }
    out
}

/// `pid`'s parent, from `/proc/<pid>/stat` (`pid (comm) state ppid …`; comm
/// may hold spaces or parens).
fn ppid_of(pid: u32) -> Option<u32> {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    stat.rsplit_once(')')?
        .1
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()
}

/// The resident memory, in KiB, of every process descended from this one: the
/// tool's whole tree, since this process is its subreaper.
fn tree_rss_kib() -> u64 {
    below(std::process::id())
        .into_iter()
        .filter_map(|pid| fs::read_to_string(format!("/proc/{pid}/status")).ok())
        .filter_map(|status| {
            status
                .lines()
                .find_map(|l| l.strip_prefix("VmRSS:"))
                .and_then(|v| v.split_whitespace().next()?.parse::<u64>().ok())
        })
        .sum()
}

/// How long the reaper keeps killing the tool's tree before it gives up
/// (`AET-WO-4419` Q6): the guardian's bound.
const REAP_BOUND: Duration = Duration::from_secs(10);

/// Kills every process below this one until none is left, live or zombie:
/// `wait(-1)` answers ECHILD. As a child subreaper, this process inherits
/// every orphan of the tool's tree, so while any descendant lives it has a
/// child, and no verdict follows a survivor (`AET-WO-4419`, ruling B).
///
/// Each pass kills the whole tree its snapshot holds, at any depth. A
/// grandchild's pid is not held by a zombie of ours, so each pid is pinned by
/// a pidfd and checked to be still below before it is signalled: a pid
/// recycled since the snapshot, another user's process on a shared host, is
/// never touched.
///
/// False, and the reaper exits 70 with no verdict, when [`REAP_BOUND`] has
/// passed, or when a pidfd cannot be had for a process that still exists.
fn kill_descendants() -> bool {
    use rustix::process::{PidfdFlags, pidfd_open, pidfd_send_signal, wait};
    let me = std::process::id();
    let give_up = Instant::now() + REAP_BOUND;
    loop {
        // `wait`, not `waitpid(None, …)`: in rustix that is `waitpid(0)`,
        // this process's own group, which holds no descendant.
        if matches!(wait(WaitOptions::NOHANG), Err(Errno::CHILD)) {
            return true;
        }
        // Parents come before their children in `below`'s order. A pid is
        // the tool's while its parent is: this process, or a pid this pass has
        // pinned and kept, signalled again after the child's parent was read.
        // That signal fails once the parent is reaped, so a parent pid that
        // passes has not been recycled since the read (adversarial F1).
        let mut kept: std::collections::BTreeMap<u32, rustix::fd::OwnedFd> = Default::default();
        for pid in below(me) {
            let Some(p) = Pid::from_raw(pid as i32) else {
                continue;
            };
            let fd = match pidfd_open(p, PidfdFlags::empty()) {
                Ok(fd) => fd,
                Err(Errno::SRCH) => continue,
                Err(_) => return false,
            };
            let ours = ppid_of(pid).is_some_and(|pp| {
                pp == me
                    || kept
                        .get(&pp)
                        .is_some_and(|parent| pidfd_send_signal(parent, Signal::KILL).is_ok())
            });
            if ours {
                let _ = pidfd_send_signal(&fd, Signal::KILL);
                kept.insert(pid, fd);
            }
        }
        while let Ok(Some(_)) = wait(WaitOptions::NOHANG) {}
        if Instant::now() >= give_up {
            return false;
        }
        thread::sleep(Duration::from_millis(1));
    }
}

/// How long the guardian keeps trying to remove its directory once the CLI is gone.
const GUARD_REMOVAL_BOUND: Duration = Duration::from_secs(10);

/// Removes `dir` with `remove`, retrying every 20 ms while a writer can still be racing it (the
/// trampoline's status file, a tool stub the reaper has not killed yet), so the last `rmdir` may
/// lose. Returns the guardian's exit code: 0 once the directory is gone (`remove` succeeded, or
/// failed `NotFound` with the directory absent), 70 once `bound` has passed.
fn remove_with_retry(
    dir: &Path,
    bound: Duration,
    mut remove: impl FnMut(&Path) -> io::Result<()>,
) -> i32 {
    let give_up = Instant::now() + bound;
    loop {
        match remove(dir) {
            Ok(()) => return 0,
            Err(e) if e.kind() == io::ErrorKind::NotFound && !dir.exists() => return 0,
            Err(_) => {}
        }
        if Instant::now() >= give_up {
            return 70;
        }
        thread::sleep(Duration::from_millis(20));
    }
}

/// The guardian: `aethelgard --aethelgard-internal-guard --cli-pid N <dir>`.
/// Started, in its own process group, before the call's temporary directory
/// exists, it removes the directory if the CLI dies before removing it itself,
/// whatever the CLI was doing then, retrying while a writer races it, and exits 70
/// (directory left) after the bound. It never sets a death signal on itself.
/// Never returns.
pub fn guard_main(args: &[OsString]) -> ! {
    let (cli_pid, dir) = match args {
        [flag, pid, dir] if flag == CLI_PID_ARG => (pid_arg(pid), PathBuf::from(dir)),
        _ => exit(64),
    };
    let Some(cli_pid) = cli_pid else { exit(64) };
    // The path must end in its own `aethelgard-*` name: `file_name` reads past a
    // trailing `/` or `/.`, and with either `remove_dir_all` follows a symlink.
    let raw = dir.as_os_str().as_encoded_bytes();
    if raw.ends_with(b"/")
        || raw.ends_with(b"/.")
        || !dir
            .file_name()
            .and_then(OsStr::to_str)
            .is_some_and(|n| n.starts_with("aethelgard-"))
    {
        exit(64);
    }
    let mut seen = false;
    loop {
        // The parent first: once it is gone, nothing can create the directory.
        if parent_id() != cli_pid {
            exit(remove_with_retry(&dir, GUARD_REMOVAL_BOUND, |d| {
                fs::remove_dir_all(d)
            }));
        }
        if dir.exists() {
            seen = true;
        } else if seen {
            // The CLI removed it.
            exit(0);
        }
        thread::sleep(Duration::from_millis(50));
    }
}

/// The first argument that turns this binary into the guardian.
pub const GUARD_ARG: &str = "--aethelgard-internal-guard";

/// The trampoline: `aethelgard --aethelgard-internal-confine <internal args>`.
/// Confines itself with Landlock, records the sandbox, and becomes the tool.
pub fn confine_main(args: &[OsString]) -> ! {
    let internal = parse_internal(args);
    // Opened before Landlock applies; close-on-exec, so the tool never has it.
    let Ok(mut status) = File::create(&internal.status) else {
        exit(70)
    };
    // Checked before Landlock, which denies /proc to most tools. Nothing
    // opened from here to exec is inheritable: Rust opens close-on-exec.
    match inherited_descriptors() {
        Ok(leaked) if leaked.is_empty() => {}
        Ok(leaked) => {
            let _ = writeln!(
                status,
                "unavailable descriptors inherited without close-on-exec: {leaked:?}"
            );
            exit(0);
        }
        Err(reason) => {
            let _ = writeln!(status, "unavailable descriptors {reason}");
            exit(0);
        }
    }
    // As root, the tool runs under its own uid (AET-WO-1601 §1.2), set here,
    // before Landlock and the filter, while this process is single-threaded.
    // There is no fallback to root: a switch that fails refuses the call.
    let separate = geteuid().is_root();
    if separate && let Err(reason) = separate_uid() {
        let _ = writeln!(status, "unavailable uid {reason}");
        exit(0);
    }
    let abi = match confine(&internal.read_only, &internal.read_write) {
        Ok(s) => s,
        Err(reason) => {
            let _ = writeln!(status, "unavailable landlock {reason}");
            exit(0);
        }
    };
    // Required like Landlock (INV-06): no filter, no tool.
    let installed = seccomp_filter(std::process::id())
        .ok_or_else(|| "no filter for this architecture".to_owned())
        .and_then(|program| apply_filter(&program).map_err(|e| e.to_string()));
    if let Err(e) = installed {
        let _ = writeln!(status, "unavailable seccomp {e}");
        exit(0);
    }
    // Required too (INV-06): a tool never starts holding a capability.
    if let Err(e) = drop_capabilities() {
        let _ = writeln!(status, "unavailable capabilities {e}");
        exit(0);
    }
    // Soft and hard alike, so the tool cannot raise it (AET-WO-1601 §1.6).
    let cap = Rlimit {
        current: Some(MAX_TOOL_FILE),
        maximum: Some(MAX_TOOL_FILE),
    };
    if let Err(e) = setrlimit(Resource::Fsize, cap) {
        let _ = writeln!(
            status,
            "unavailable fsize setrlimit: errno {}",
            e.raw_os_error()
        );
        exit(0);
    }
    let _ = writeln!(
        status,
        "sandbox abi={abi} uid_boundary={}",
        u8::from(separate)
    );
    let (program, tool_args) = internal
        .tool
        .split_first()
        .expect("parse_internal checked the tool");
    let err = Command::new(program).args(tool_args).exec();
    let _ = writeln!(status, "spawn-error {err}");
    exit(127);
}

/// Every descriptor above 2 this process holds without close-on-exec: each
/// would reach the tool, a channel no sandbox layer sees (ruled on PR #15,
/// B2). Read from /proc/self/fdinfo; any doubt is an error, never a pass.
pub(crate) fn inherited_descriptors() -> Result<Vec<u32>, String> {
    const O_CLOEXEC: u32 = 0o2_000_000;
    let unreadable = |what: &str, e: io::Error| format!("cannot read {what}: {e}");
    let mut leaked = Vec::new();
    for entry in fs::read_dir("/proc/self/fd").map_err(|e| unreadable("/proc/self/fd", e))? {
        let entry = entry.map_err(|e| unreadable("/proc/self/fd", e))?;
        let Some(fd) = entry
            .file_name()
            .to_str()
            .and_then(|n| n.parse::<u32>().ok())
        else {
            return Err(format!(
                "unexpected entry {:?} in /proc/self/fd",
                entry.file_name()
            ));
        };
        if fd <= 2 {
            continue;
        }
        let info = match fs::read_to_string(format!("/proc/self/fdinfo/{fd}")) {
            Ok(info) => info,
            // The directory listing's own descriptor, closed once read.
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(unreadable(&format!("/proc/self/fdinfo/{fd}"), e)),
        };
        let flags = info
            .lines()
            .find_map(|l| l.strip_prefix("flags:"))
            .and_then(|v| u32::from_str_radix(v.trim(), 8).ok())
            .ok_or_else(|| format!("no flags for descriptor {fd}"))?;
        if flags & O_CLOEXEC == 0 {
            leaked.push(fd);
        }
    }
    leaked.sort_unstable();
    Ok(leaked)
}

/// The system calls the filter refuses with `EPERM`: `socket` and `io_uring`
/// (AET-WO-0300a), then (AET-WO-1600, ruled on PR #51) every non-socket channel to
/// another process of the same uid that the spike found open on a host, and
/// the kernel surfaces beside them. No tool needs any of them (the spike ran
/// the whole tier-2 suite with each refused); Kani's `cargo` calls
/// `pidfd_open` and carries on without it. The POSIX message queues were added
/// by the adversarial pass under the ruling's F10 clause: Landlock refuses to
/// open one, but `O_CREAT` still creates it in the host's namespace, and
/// `mq_unlink` deletes another process's.
const DENIED: [(&str, u32); 37] = [
    ("socket", 41),
    ("io_uring_setup", 425),
    ("io_uring_enter", 426),
    ("io_uring_register", 427),
    // System V IPC: on a host, the host's IPC namespace.
    ("shmget", 29),
    ("shmat", 30),
    ("shmctl", 31),
    ("shmdt", 67),
    ("semget", 64),
    ("semop", 65),
    ("semctl", 66),
    ("msgget", 68),
    ("msgsnd", 69),
    ("msgrcv", 70),
    ("msgctl", 71),
    ("semtimedop", 220),
    // Namespaces; `clone` is refused only with a namespace bit, below.
    ("unshare", 272),
    ("setns", 308),
    // pidfds and cross-process access.
    ("pidfd_open", 434),
    ("pidfd_getfd", 438),
    ("pidfd_send_signal", 424),
    ("ptrace", 101),
    ("process_vm_readv", 310),
    ("process_vm_writev", 311),
    ("kcmp", 312),
    // Other kernel surfaces.
    ("keyctl", 250),
    ("add_key", 248),
    ("request_key", 249),
    ("bpf", 321),
    ("perf_event_open", 298),
    ("userfaultfd", 323),
    // POSIX message queues (F10).
    ("mq_open", 240),
    ("mq_unlink", 241),
    ("mq_timedsend", 242),
    ("mq_timedreceive", 243),
    ("mq_notify", 244),
    ("mq_getsetattr", 245),
];

/// Calls that reach another process by pid and that the tools make only on
/// themselves, with pid 0 (the spike's census: `prlimit64` 1925 of 1925 calls,
/// `sched_setaffinity` 54 of 54). Allowed for pid 0 and for the tool's own pid,
/// baked in when the trampoline installs the filter; refused for any other.
/// `prlimit64` on another pid can kill it (`RLIMIT_CPU`) past Landlock's
/// signal scoping, which the adversarial pass measured (F10).
const PID_TESTED: [(&str, u32); 2] = [("prlimit64", 302), ("sched_setaffinity", 203)];

/// Every `CLONE_NEW*` bit `clone(2)`'s 32-bit flags word can carry: NEWNS,
/// NEWCGROUP, NEWUTS, NEWIPC, NEWUSER, NEWPID and NEWNET. `CLONE_NEWTIME`
/// (0x80) lies inside `CSIGNAL`, which the kernel strips from `clone`'s
/// flags, so only `unshare` and `clone3` could carry it, and both are refused.
const CLONE_NEW_MASK: u32 = 0x7e02_0000;

/// The seccomp filter (AET-WO-0300a, ruled on PR #15; grown by AET-WO-1600,
/// ruled on PR #51): a fixed, default-allow program, assembled here rather than
/// by `seccompiler::SeccompFilter`, whose compiled rules match system-call
/// numbers under `AUDIT_ARCH_X86_64` and so would let an x32 call
/// (number | 0x4000_0000) through a default-allow filter.
///
/// - Any other architecture, and any x32 call, kills the process.
/// - `socket` is refused for every family because no tool needs one (measured
///   in the AET-WO-0300a spike). `socketpair` is allowed only as an `AF_UNIX`
///   stream or seqpacket pair: such a pair is born connected to itself and
///   cannot be redirected. A datagram pair (`SOCK_DGRAM`, or `SOCK_RAW`, which
///   `AF_UNIX` treats as datagram) can `connect` or `sendto` any pathname
///   datagram socket outside, which the adversarial pass showed by writing to
///   the systemd journal, so it is refused like `socket`.
/// - `io_uring` and every call in [`DENIED`] are refused with `EPERM`, and so
///   is `clone` with any bit of [`CLONE_NEW_MASK`].
/// - [`PID_TESTED`]'s `self_pid` is the trampoline's, which the exec keeps;
///   `setpriority`
///   and `ioprio_set` are refused only in their every-process-of-the-user
///   forms (`PRIO_USER`, `IOPRIO_WHO_USER`). Their per-pid forms stay open:
///   the tools call them on their own threads' ids, which no filter can name.
/// - `clone3` returns `ENOSYS`, never `EPERM`. Its flags sit in user memory,
///   where seccomp cannot read them; `ENOSYS` makes glibc fall back to `clone`,
///   whose flags the filter tests, and is what Docker's default profile already
///   returns. `EPERM` would stop every tool from starting a thread or a child.
#[cfg(target_arch = "x86_64")]
pub fn seccomp_filter(self_pid: u32) -> Option<BpfProgram> {
    const LD_W_ABS: u16 = 0x20; // BPF_LD | BPF_W | BPF_ABS
    const AND_K: u16 = 0x54; // BPF_ALU | BPF_AND | BPF_K
    const JEQ_K: u16 = 0x15; // BPF_JMP | BPF_JEQ | BPF_K
    const JSET_K: u16 = 0x45; // BPF_JMP | BPF_JSET | BPF_K
    const RET_K: u16 = 0x06; // BPF_RET | BPF_K
    const AUDIT_ARCH_X86_64: u32 = 0xc000_003e;
    const X32_SYSCALL_BIT: u32 = 0x4000_0000;
    const OFFSET_NR: u32 = 0;
    const OFFSET_ARCH: u32 = 4;
    const OFFSET_ARG0: u32 = 16; // low 32 bits, little-endian
    const OFFSET_ARG1: u32 = 24;
    const NR_SOCKETPAIR: u32 = 53;
    const NR_CLONE: u32 = 56;
    const NR_SETPRIORITY: u32 = 141;
    const NR_IOPRIO_SET: u32 = 251;
    const NR_CLONE3: u32 = 435;
    const AF_UNIX: u32 = 1;
    const SOCK_TYPE_MASK: u32 = 0xf;
    const SOCK_STREAM: u32 = 1;
    const SOCK_SEQPACKET: u32 = 5;
    const PRIO_USER: u32 = 2; // linux/resource.h
    const IOPRIO_WHO_USER: u32 = 3; // linux/ioprio.h
    const RET_ALLOW: u32 = 0x7fff_0000;
    const RET_ERRNO: u32 = 0x0005_0000;
    const EPERM: u32 = 1;
    const ENOSYS: u32 = 38;
    const RET_KILL_PROCESS: u32 = 0x8000_0000;
    use Label::{Allow, Clone, Enosys, Eperm, Ioprio, Kill, Next, Pid, Priority, Socketpair};
    // (label of this instruction, code, k, jump if true, jump if false)
    let mut prog: Vec<(Label, u16, u32, Label, Label)> = vec![
        (Next, LD_W_ABS, OFFSET_ARCH, Next, Next),
        (Next, JEQ_K, AUDIT_ARCH_X86_64, Next, Kill),
        (Next, LD_W_ABS, OFFSET_NR, Next, Next),
        (Next, JSET_K, X32_SYSCALL_BIT, Kill, Next),
    ];
    for &(_, nr) in &DENIED {
        prog.push((Next, JEQ_K, nr, Eperm, Next));
    }
    prog.push((Next, JEQ_K, NR_CLONE3, Enosys, Next));
    for &(_, nr) in &PID_TESTED {
        prog.push((Next, JEQ_K, nr, Pid, Next));
    }
    prog.extend([
        (Next, JEQ_K, NR_SETPRIORITY, Priority, Next),
        (Next, JEQ_K, NR_IOPRIO_SET, Ioprio, Next),
        (Next, JEQ_K, NR_CLONE, Clone, Socketpair),
        // clone: refused with any namespace bit in its flags.
        (Clone, LD_W_ABS, OFFSET_ARG0, Next, Next),
        (Next, JSET_K, CLONE_NEW_MASK, Eperm, Allow),
        // socketpair: only an AF_UNIX stream or seqpacket pair.
        (Socketpair, JEQ_K, NR_SOCKETPAIR, Next, Allow),
        (Next, LD_W_ABS, OFFSET_ARG0, Next, Next),
        (Next, JEQ_K, AF_UNIX, Next, Eperm),
        (Next, LD_W_ABS, OFFSET_ARG1, Next, Next),
        (Next, AND_K, SOCK_TYPE_MASK, Next, Next),
        (Next, JEQ_K, SOCK_STREAM, Allow, Next),
        (Next, JEQ_K, SOCK_SEQPACKET, Allow, Eperm),
        // PID_TESTED: pid 0 or the tool's own.
        (Pid, LD_W_ABS, OFFSET_ARG0, Next, Next),
        (Next, JEQ_K, 0, Allow, Next),
        (Next, JEQ_K, self_pid, Allow, Eperm),
        // setpriority and ioprio_set: never every process of the user.
        (Priority, LD_W_ABS, OFFSET_ARG0, Next, Next),
        (Next, JEQ_K, PRIO_USER, Eperm, Allow),
        (Ioprio, LD_W_ABS, OFFSET_ARG0, Next, Next),
        (Next, JEQ_K, IOPRIO_WHO_USER, Eperm, Allow),
        (Eperm, RET_K, RET_ERRNO | EPERM, Next, Next),
        (Enosys, RET_K, RET_ERRNO | ENOSYS, Next, Next),
        (Kill, RET_K, RET_KILL_PROCESS, Next, Next),
        (Allow, RET_K, RET_ALLOW, Next, Next),
    ]);
    // Jumps name labels; each becomes the forward offset BPF counts from the
    // next instruction.
    let at = |want: Label| {
        prog.iter()
            .position(|i| i.0 == want)
            .expect("every label is placed")
    };
    let mut p = Vec::with_capacity(prog.len());
    for (i, &(_, code, k, jt, jf)) in prog.iter().enumerate() {
        let off = |t: Label| match t {
            Next => 0,
            t => u8::try_from(at(t) - i - 1).expect("a forward jump that fits in 8 bits"),
        };
        p.push(sock_filter {
            code,
            jt: off(jt),
            jf: off(jf),
            k,
        });
    }
    Some(p)
}

/// Jump targets in `seccomp_filter`'s program; `Next` falls through.
#[cfg(target_arch = "x86_64")]
#[derive(Clone, Copy, PartialEq, Eq)]
enum Label {
    Next,
    Eperm,
    Enosys,
    Kill,
    Allow,
    Clone,
    Socketpair,
    Pid,
    Priority,
    Ioprio,
}

/// No filter exists for other architectures, so the call refuses with
/// `SandboxUnavailable`, `id` `seccomp`, rather than running unfiltered.
#[cfg(not(target_arch = "x86_64"))]
pub fn seccomp_filter(_self_pid: u32) -> Option<BpfProgram> {
    None
}

/// Drops every capability it can, then checks (AET-WO-1600, ruled on PR #51):
///
/// 1. With `CAP_SETPCAP` effective (root in the image), empties the bounding
///    set. This must come before step 3, which takes `CAP_SETPCAP` away; the
///    reverse order leaves the bounding set full (measured in the spike). A
///    user on a host cannot empty it and need not: under `no_new_privs` an
///    exec gains nothing from it.
/// 2. Clears the ambient set.
/// 3. Clears the effective, permitted and inheritable sets.
/// 4. Verifies that those four sets are empty and `no_new_privs` is set
///    (Landlock and the filter both set it). Step 1 verifies itself.
///
/// Any failure is an error, and the call refuses (`INV-06`). A trampoline
/// that started as root emptied the bounding set in [`separate_uid`], before
/// the uid change took `CAP_SETPCAP` away.
fn drop_capabilities() -> Result<(), String> {
    let before = capabilities(None).map_err(|e| errno("capget", e))?;
    let setpcap = before.effective.contains(CapabilitySet::SETPCAP);
    if setpcap {
        empty_bounding_set()?;
    }
    clear_ambient_capability_set().map_err(|e| errno("clearing the ambient set", e))?;
    let none = CapabilitySets {
        effective: CapabilitySet::empty(),
        permitted: CapabilitySet::empty(),
        inheritable: CapabilitySet::empty(),
    };
    set_capabilities(None, none).map_err(|e| errno("capset", e))?;
    let after = capabilities(None).map_err(|e| errno("capget", e))?;
    if !(after.effective.is_empty() && after.permitted.is_empty() && after.inheritable.is_empty()) {
        return Err(format!("capabilities still held: {after:?}"));
    }
    let left = each_capability(capability_is_in_ambient_set)
        .map_err(|e| errno("reading the ambient set", e))?;
    if !left.is_empty() {
        return Err(format!("ambient capabilities still held: {left:?}"));
    }
    match no_new_privs() {
        Ok(true) => Ok(()),
        Ok(false) => Err("no_new_privs is not set".to_owned()),
        Err(e) => Err(errno("reading no_new_privs", e)),
    }
}

fn errno(what: &str, e: Errno) -> String {
    format!("{what}: errno {}", e.raw_os_error())
}

/// Every capability `test` says is held. Capability numbers run from 0 to the
/// kernel's last; past it, `EINVAL`.
fn each_capability(
    test: fn(CapabilitySet) -> rustix::io::Result<bool>,
) -> rustix::io::Result<Vec<CapabilitySet>> {
    let mut held = Vec::new();
    for n in 0..64 {
        let cap = CapabilitySet::from_bits_retain(1 << n);
        match test(cap) {
            Ok(true) => held.push(cap),
            Ok(false) => {}
            Err(Errno::INVAL) if n > 0 => break,
            Err(e) => return Err(e),
        }
    }
    Ok(held)
}

/// Empties the bounding set, then reads it back; needs `CAP_SETPCAP` effective.
fn empty_bounding_set() -> Result<(), String> {
    let read = || {
        each_capability(capability_is_in_bounding_set)
            .map_err(|e| errno("reading the bounding set", e))
    };
    for cap in read()? {
        remove_capability_from_bounding_set(cap)
            .map_err(|e| errno(&format!("dropping {cap:?} from the bounding set"), e))?;
    }
    match read()? {
        left if left.is_empty() => Ok(()),
        left => Err(format!("bounding capabilities still held: {left:?}")),
    }
}

/// The trampoline, started as root, becomes [`TOOL_UID`] and [`TOOL_GID`]
/// with no supplementary group (`AET-WO-1601` §1.2), then reads every id back
/// from the kernel. The bounding set is emptied first: the uid change clears
/// the effective set, and `CAP_SETPCAP` with it. Each call is the thread's own
/// system call (`rustix::thread`), and this process has one thread here.
fn separate_uid() -> Result<(), String> {
    empty_bounding_set()?;
    let (uid, gid) = (Uid::from_raw(TOOL_UID), Gid::from_raw(TOOL_GID));
    set_thread_groups(&[]).map_err(|e| errno("setgroups", e))?;
    set_thread_res_gid(gid, gid, gid).map_err(|e| errno("setresgid", e))?;
    set_thread_res_uid(uid, uid, uid).map_err(|e| errno("setresuid", e))?;
    let status = fs::read_to_string("/proc/thread-self/status")
        .map_err(|e| format!("cannot read back the ids: {e}"))?;
    ids_are_the_tool_s(&status)
}

/// `/proc/<pid>/status` says the real, effective, saved and filesystem uid
/// and gid are all the tool's, and there is no supplementary group.
fn ids_are_the_tool_s(status: &str) -> Result<(), String> {
    let field = |name: &str| {
        status
            .lines()
            .find_map(|l| l.strip_prefix(name))
            .map(|v| v.split_whitespace().collect::<Vec<_>>())
            .ok_or_else(|| format!("no {name} line in the read-back"))
    };
    let uid = TOOL_UID.to_string();
    let gid = TOOL_GID.to_string();
    let (uids, gids, groups) = (field("Uid:")?, field("Gid:")?, field("Groups:")?);
    if uids.len() != 4 || uids.iter().any(|u| *u != uid) {
        return Err(format!("uids read back as {uids:?}"));
    }
    if gids.len() != 4 || gids.iter().any(|g| *g != gid) {
        return Err(format!("gids read back as {gids:?}"));
    }
    if !groups.is_empty() {
        return Err(format!("supplementary groups read back as {groups:?}"));
    }
    Ok(())
}

/// The one device every tool may open, for reading and writing only:
/// `Stdio::null()` opens it, and without it every child a Rust tool starts
/// that way fails with `EACCES` (`AET-WO-2301` B2, `AET-WO-1603` §1.5).
const DEV_NULL: &str = "/dev/null";

/// Applies Landlock to this process: filesystem rights through ABI 3 are
/// required; where the kernel can, TCP bind and connect are denied (ABI 4+)
/// and signals and abstract Unix sockets are scoped to the tool (ABI 6+).
/// [`DEV_NULL`] is read and written by every tool.
fn confine(read_only: &[PathBuf], read_write: &[PathBuf]) -> Result<i32, String> {
    let fs_rights = AccessFs::from_all(ABI::V3);
    let status = Ruleset::default()
        .set_compatibility(CompatLevel::HardRequirement)
        .handle_access(fs_rights)
        .and_then(|r| {
            r.set_compatibility(CompatLevel::BestEffort)
                .handle_access(AccessNet::from_all(ABI::V4))
        })
        .and_then(|r| r.scope(Scope::from_all(ABI::V6)))
        .and_then(|r| r.create())
        .and_then(|r| r.add_rules(path_beneath_rules(read_only, AccessFs::from_read(ABI::V3))))
        .and_then(|r| r.add_rules(path_beneath_rules(read_write, fs_rights)))
        .and_then(|r| {
            r.add_rules(path_beneath_rules(
                [DEV_NULL],
                AccessFs::ReadFile | AccessFs::WriteFile,
            ))
        })
        .and_then(|r| r.restrict_self())
        .map_err(|e| e.to_string())?;
    let abi = match status.landlock {
        LandlockStatus::Available { effective_abi, .. } => effective_abi as i32,
        other => return Err(format!("{other:?}")),
    };
    match status.ruleset {
        RulesetStatus::NotEnforced => Err("the ruleset was not enforced".to_owned()),
        RulesetStatus::PartiallyEnforced | RulesetStatus::FullyEnforced => Ok(abi),
    }
}

/// The value of a variable the caller must provide, as an existing directory
/// when `dir` is set.
pub fn required_var(name: &'static str, dir: bool) -> Result<OsString, Stop> {
    let value = env::var_os(name).filter(|v| !v.is_empty());
    match value {
        Some(v) if !dir || Path::new(&v).is_dir() => Ok(v),
        Some(v) => Err(Stop::unusable(
            name,
            format!("{name}={} is not a directory", Path::new(&v).display()),
        )),
        None => Err(Stop::unusable(name, format!("{name} is not set"))),
    }
}

/// Builds the OS-string argument list for a tool.
pub fn args<I, S>(items: I) -> Vec<OsString>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    items.into_iter().map(|s| s.as_ref().to_owned()).collect()
}

#[cfg(test)]
mod tests {
    /// `AET-WO-4420` Q1 (a): the engine's pins are `container/TOOLS`'s set lines, in its order, so the engine binds
    /// exactly the image this commit's Dockerfile builds (tools-image.yml holds that image to the same file), and
    /// `container/IMAGE`'s through [`PREVIOUS_SETS`] until the two are one.
    #[test]
    fn tool_sets_are_container_tools() {
        let at = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../container/TOOLS");
        let text = fs::read_to_string(&at).unwrap();
        let mut lines = text.lines();
        assert_eq!(lines.next(), Some("aethelgard-tools-manifest 1"));
        let sets: Vec<(String, String, usize)> = lines
            .map(|l| {
                let f: Vec<&str> = l.split(' ').collect();
                assert!(f.len() == 4 && f[0] == "set", "{l}");
                (f[1].to_owned(), f[2].to_owned(), f[3].parse().unwrap())
            })
            .collect();
        let pins: Vec<(String, String, usize)> = TOOL_SETS
            .iter()
            .map(|(t, s, n)| ((*t).to_owned(), (*s).to_owned(), *n))
            .collect();
        assert_eq!(pins, sets, "run::TOOL_SETS against {}", at.display());
    }

    /// A manifest of `files` for `tool` in a fresh directory, as `tool-manifest.sh write` writes one, and the pin
    /// its set line would be.
    fn planted_set(tool: &str, files: &[(&str, &[u8])]) -> (PathBuf, PathBuf, String, usize) {
        use sha2::{Digest, Sha256};
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("aet-bind-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let mut set = Sha256::new();
        let mut manifest = String::from("aethelgard-tools-manifest 1\n");
        for (name, bytes) in files {
            let path = dir.join(name);
            fs::write(&path, bytes).unwrap();
            let sha = crate::input::hex(Sha256::digest(bytes));
            set.update(format!("{sha}  {}\n", path.display()));
            manifest += &format!("file {tool} {sha} {}\n", path.display());
        }
        let m = dir.join("TOOLS-MANIFEST");
        fs::write(&m, manifest).unwrap();
        (dir, m, crate::input::hex(set.finalize()), files.len())
    }

    /// A stub that answers `--version` as the real tool would.
    const STUB_VERSION: &[u8] = b"#!/bin/sh\necho 10.0.7\n";

    #[test]
    fn a_set_whose_files_hash_to_its_pin_binds() {
        let (dir, m, pin, n) =
            planted_set("kicad-cli", &[("kicad-cli", b"real"), ("lib.so", b"lib")]);
        let pins = [("kicad-cli", pin.as_str(), n)];
        // A set with no `*.repl` is recorded as its own pin.
        assert_eq!(
            bind("kicad-cli", Some(&dir.join("kicad-cli")), &m, &pins),
            Ok(pin.clone())
        );
        assert_eq!(bind("kicad-cli", None, &m, &pins), Ok(pin));
    }

    /// Q2 (a): a stand-ins verdict or archive is refused where stand-ins are not allowed, and only there.
    #[test]
    fn a_stand_in_is_refused_only_where_stand_ins_are_not_allowed() {
        assert!(refuse_stand_ins("run", false, false).is_ok());
        assert!(refuse_stand_ins("run", true, true).is_ok());
        let why = refuse_stand_ins("run 01", true, false).unwrap_err();
        assert!(
            why.starts_with("run 01 ran a tool its set's hash does not bind"),
            "{why}"
        );
    }

    /// BQ2's plant: Renode is recorded less its stock platform files. In one directory, a set that changes only a
    /// `.repl` file binds to its own new pin and records the same hash; one that changes its code records another.
    #[test]
    fn renode_is_recorded_less_its_repl_files() {
        use sha2::{Digest, Sha256};
        let (dir, _, _, _) = planted_set("renode", &[]);
        let recorded = |files: &[(&str, &[u8])]| {
            let (mut set, mut manifest) =
                (Sha256::new(), String::from("aethelgard-tools-manifest 1\n"));
            for (name, bytes) in files {
                let path = dir.join(name);
                fs::write(&path, bytes).unwrap();
                let sha = crate::input::hex(Sha256::digest(bytes));
                set.update(format!("{sha}  {}\n", path.display()));
                manifest += &format!("file renode {sha} {}\n", path.display());
            }
            let m = dir.join("TOOLS-MANIFEST");
            fs::write(&m, manifest).unwrap();
            let pin = crate::input::hex(set.finalize());
            let got = bind("renode", None, &m, &[("renode", pin.as_str(), files.len())]).unwrap();
            (got, pin)
        };
        let (base, pin) = recorded(&[("renode", b"code"), ("stm32h7.repl", b"h7")]);
        let (repl, repl_pin) = recorded(&[("renode", b"code"), ("stm32h7.repl", b"another edit")]);
        assert_ne!(pin, repl_pin, "admission binds the whole set");
        assert_eq!(base, repl, "the record leaves the .repl out");
        let (code, _) = recorded(&[("renode", b"other code"), ("stm32h7.repl", b"h7")]);
        assert_ne!(base, code);
    }

    /// The plant per tool (WO §2): a stub with the right `--version`, its own manifest naming it, is refused by its
    /// hash against each of this engine's real pins.
    #[test]
    fn a_stub_of_each_tool_is_refused_by_its_hash() {
        for (tool, pin, _) in TOOL_SETS {
            let (dir, m, _, _) = planted_set(tool, &[(tool, STUB_VERSION)]);
            let why = bind(tool, Some(&dir.join(tool)), &m, &TOOL_SETS).unwrap_err();
            assert!(why.contains(&format!("not the {pin}")), "{tool}: {why}");
        }
    }

    /// `AET-WO-5108` R1 (b): a set binds to any of its tool's pins, and a set that matches none is refused naming each.
    #[test]
    fn a_set_binds_to_any_of_its_tool_s_pins() {
        let (dir, m, pin, n) = planted_set("renode", &[("renode", b"real"), ("added", b"added")]);
        let other = "0".repeat(64);
        let either = [
            ("renode", other.as_str(), n + 1),
            ("renode", pin.as_str(), n),
        ];
        assert_eq!(
            bind("renode", Some(&dir.join("renode")), &m, &either),
            Ok(pin.clone())
        );
        let neither = [
            ("renode", other.as_str(), n),
            ("renode", other.as_str(), n + 1),
        ];
        let why = bind("renode", None, &m, &neither).unwrap_err();
        let want = format!(
            "not the {other} ({n} files) or the {other} ({} files) this engine pins",
            n + 1
        );
        assert!(why.ends_with(&want), "{why}");
    }

    /// `AET-WO-5108` R1 (b): the engine admits its own pins and the previous image's, and no other.
    #[test]
    fn the_engine_admits_its_pins_and_the_previous_image_s() {
        let mut want = TOOL_SETS.to_vec();
        want.extend_from_slice(PREVIOUS_SETS);
        assert_eq!(admitted(), want);
    }

    /// `AET-WO-5108` R1 (b): while `container/IMAGE` names `8fa6db49`, the image before the two files `AET-WO-5108`
    /// adds, `PREVIOUS_SETS` is exactly that image's Renode set and nothing else (review, 2026-12-29T01:35Z); once it
    /// names another, `PREVIOUS_SETS` is empty, so the IMAGE bump empties it or this fails. Each is an old pin of a
    /// tool this engine pins, never its current one.
    #[test]
    fn previous_sets_are_exactly_the_pinned_image_s() {
        let at = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../container/IMAGE");
        let image = fs::read_to_string(&at).unwrap();
        let previous = "ghcr.io/clearforge-llc/aethelgard-tools@sha256:8fa6db499afb6997d318c8ea3433fc5dcce5521933227794209dca140e0b44d3";
        let want: &[(&str, &str, usize)] = if image.trim() == previous {
            &[(
                "renode",
                "9b527137b13da6881d12348226439a1e834a4594fa5ab683d1233d47b4a0b1e0",
                1970,
            )]
        } else {
            &[]
        };
        assert_eq!(PREVIOUS_SETS, want, "{}: {image}", at.display());
        for (tool, pin, count) in PREVIOUS_SETS {
            let now = TOOL_SETS
                .iter()
                .find(|(t, _, _)| t == tool)
                .unwrap_or_else(|| panic!("{tool}: no current pin"));
            assert_ne!((now.1, now.2), (*pin, *count), "{tool}");
        }
    }

    /// `AET-WO-5108` review: through [`admitted`], a set that matches none of its tool's pins is refused, for every
    /// tool the engine admits, the previous image's included.
    #[test]
    fn the_engine_refuses_a_set_it_does_not_admit() {
        let pins = admitted();
        for (tool, _, _) in &pins {
            let (_, m, _, _) = planted_set(tool, &[(tool, b"unknown"), ("added", b"added")]);
            let why = bind(tool, None, &m, &pins).unwrap_err();
            assert!(why.ends_with("this engine pins"), "{tool}: {why}");
        }
    }

    /// `AET-WO-5108` review (F4): a release's bump takes `-dev` off the version (`docs/releasing.md`), so while
    /// `PREVIOUS_SETS` admits a set this fails on the bump's pull request, and no release admits two pins of a tool.
    #[test]
    fn a_release_admits_no_previous_set() {
        let version = env!("CARGO_PKG_VERSION");
        assert!(
            PREVIOUS_SETS.is_empty() || version.ends_with("-dev"),
            "{version}: a release while PREVIOUS_SETS holds {PREVIOUS_SETS:?}"
        );
    }

    #[test]
    fn a_tool_found_outside_its_set_is_refused_before_any_hash() {
        let (dir, m, pin, n) = planted_set("kicad-cli", &[("kicad-cli", b"real")]);
        let stub = dir.join("elsewhere");
        fs::write(&stub, STUB_VERSION).unwrap();
        let why = bind(
            "kicad-cli",
            Some(&stub),
            &m,
            &[("kicad-cli", pin.as_str(), n)],
        )
        .unwrap_err();
        assert!(
            why.contains("is not a file of the image's `kicad-cli` set"),
            "{why}"
        );
    }

    #[test]
    fn a_file_changed_after_the_manifest_is_named() {
        let (dir, m, pin, n) =
            planted_set("renode", &[("renode", b"real"), ("Renode.dll", b"dll")]);
        fs::write(dir.join("Renode.dll"), b"planted").unwrap();
        let why = bind("renode", None, &m, &[("renode", pin.as_str(), n)]).unwrap_err();
        assert!(why.contains("Renode.dll's bytes hash to"), "{why}");
    }

    /// A manifest rewritten to list a stub's own hash still hashes to a set that is not the pin.
    #[test]
    fn a_manifest_rewritten_for_a_stub_is_refused_by_the_pin() {
        let (_, _, pin, n) = planted_set("cargo", &[("cargo", b"real")]);
        let (dir, m, _, _) = planted_set("cargo", &[("cargo", STUB_VERSION)]);
        let why = bind(
            "cargo",
            Some(&dir.join("cargo")),
            &m,
            &[("cargo", pin.as_str(), n)],
        )
        .unwrap_err();
        assert!(why.contains(&format!("not the {pin} (1 files)")), "{why}");
    }

    #[test]
    fn a_file_dropped_from_the_manifest_is_refused_by_the_pin() {
        let (dir, m, pin, n) = planted_set("rustc", &[("rustc", b"real"), ("std.rlib", b"std")]);
        let text = fs::read_to_string(&m).unwrap();
        let kept: Vec<&str> = text.lines().filter(|l| !l.ends_with("std.rlib")).collect();
        fs::write(&m, kept.join("\n") + "\n").unwrap();
        let why = bind(
            "rustc",
            Some(&dir.join("rustc")),
            &m,
            &[("rustc", pin.as_str(), n)],
        )
        .unwrap_err();
        assert!(why.contains("(1 files), not the"), "{why}");
    }

    #[test]
    fn a_manifest_of_another_format_absent_or_over_its_cap_is_refused() {
        let (dir, m, pin, n) = planted_set("cargo-kani", &[("cargo-kani", b"real")]);
        let pins = [("cargo-kani", pin.as_str(), n)];
        let text = fs::read_to_string(&m).unwrap();
        fs::write(&m, text.replacen(" 1\n", " 2\n", 1)).unwrap();
        assert!(
            bind("cargo-kani", None, &m, &pins)
                .unwrap_err()
                .contains("first line is not the format")
        );
        let why = bind("cargo-kani", None, &dir.join("absent"), &pins).unwrap_err();
        assert!(why.contains("absent"), "{why}");
        fs::write(&m, vec![b'#'; MAX_TOOLS_MANIFEST as usize + 1]).unwrap();
        assert!(
            bind("cargo-kani", None, &m, &pins)
                .unwrap_err()
                .contains("cap")
        );
        assert!(
            bind("ngspice", None, &m, &pins)
                .unwrap_err()
                .contains("pins no set for `ngspice`")
        );
    }

    #[test]
    fn a_manifest_listing_a_device_is_refused_without_reading_it() {
        let (_, m, pin, n) = planted_set("renode", &[("renode", b"real")]);
        let text = fs::read_to_string(&m).unwrap() + "file renode 00 /dev/zero\n";
        fs::write(&m, text).unwrap();
        let why = bind("renode", None, &m, &[("renode", pin.as_str(), n)]).unwrap_err();
        assert!(
            why.contains("/dev/zero, listed in the image's `renode` set, is not a regular file"),
            "{why}"
        );
    }

    /// Q2 (a): only a test build runs an unbound tool. This is one, so `admit` lets the stand-in through; the
    /// release build's refusal is proven on its binary (`container/engine-smoke.sh`).
    #[test]
    fn a_test_build_admits_an_unbound_tool() {
        const { assert!(cfg!(feature = "stand-ins")) };
        assert!(bound("kicad-cli", Some(Path::new("/nowhere/kicad-cli"))).is_err());
        assert!(admit("kicad-cli", Some(Path::new("/nowhere/kicad-cli"))).is_ok());
    }

    const FILTER: LogFilter = LogFilter {
        budget: 64,
        keep: &["aborted", "locked"],
        discard: |l| l.ends_with("discarded"),
        summarise: summarise_none,
        records: false,
    };

    fn read(filter: Option<LogFilter>, chunks: &[&[u8]]) -> Option<(Vec<u8>, u64)> {
        let mut f = Filtered::new(filter);
        for c in chunks {
            f.push(c);
        }
        f.finish().map(|c| (c.kept, c.dropped))
    }

    /// As root, the tool's directory is the tool uid's: a link or a `..` it
    /// planted is never followed (`AET-WO-1601` §1.2), a FIFO is never waited
    /// on, and nothing past the cap is kept (`AET-WO-4419`). Each refusal names
    /// the plant.
    #[test]
    fn a_tool_file_is_read_beneath_its_directory_only() {
        use std::os::unix::fs::{OpenOptionsExt, symlink};
        let base = std::env::temp_dir().join(format!("aet-4419-beneath-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let target = base.join("target");
        fs::create_dir_all(target.join("release")).unwrap();
        fs::write(target.join("release/fw"), b"elf").unwrap();
        fs::write(target.join("release/big"), [0u8; 17]).unwrap();
        fs::write(base.join("secret"), b"not cargo's").unwrap();
        symlink(base.join("secret"), target.join("release/linked")).unwrap();
        symlink(target.join("release"), target.join("dirlink")).unwrap();
        rustix::fs::mknodat(
            CWD,
            target.join("fifo"),
            rustix::fs::FileType::Fifo,
            Mode::from_raw_mode(0o600),
            0,
        )
        .unwrap();
        let read = |p: &str| tool_file(&target, &target.join(p), 16);
        assert_eq!(read("release/fw").unwrap(), b"elf");
        assert!(
            matches!(read("release/linked"), Err(Unread::Link)),
            "a final symlink"
        );
        assert!(
            matches!(read("dirlink/fw"), Err(Unread::Link)),
            "a symlinked directory"
        );
        assert!(
            matches!(read("release/../../secret"), Err(Unread::Outside)),
            "a `..` out of target"
        );
        assert!(
            matches!(read("release"), Err(Unread::NotRegular)),
            "a directory"
        );
        // A reader that waits on the FIFO is let go after 3 s, and fails here.
        let started = Instant::now();
        let fifo = target.join("fifo");
        let writer = thread::spawn(move || {
            thread::sleep(Duration::from_secs(3));
            let _ = fs::OpenOptions::new()
                .write(true)
                .custom_flags(OFlags::NONBLOCK.bits() as i32)
                .open(fifo);
        });
        assert!(matches!(read("fifo"), Err(Unread::NotRegular)), "a FIFO");
        assert!(
            started.elapsed() < Duration::from_secs(2),
            "the FIFO was waited on"
        );
        writer.join().unwrap();
        assert!(
            matches!(read("release/big"), Err(Unread::OverCap(16))),
            "past the cap"
        );
        assert!(matches!(read("absent"), Err(Unread::Io(_))));
        assert!(matches!(
            tool_file(&target, &base.join("secret"), 16),
            Err(Unread::Outside)
        ));
        assert_eq!(
            read("fifo").unwrap_err().to_string(),
            "is not a regular file"
        );
        fs::remove_dir_all(&base).unwrap();
    }

    /// `AET-WO-4417d2` (`D6`): a guarded run's records pass `discard`, the
    /// summary and the budget. Every witness and end is kept, a refusal
    /// under the budget and the first past it; later ones are dropped and
    /// counted. A stock filter reads the same lines as any other.

    #[test]
    fn a_guarded_filter_keeps_every_witness_and_end_and_one_refusal_past_the_budget() {
        let rec = |level: &str, kind: &str, seq: u32| {
            format!(
                "[00:00:00.000000001] [{level}] spi1: {{\"tviburi\":\"{kind}\",\"seq\":{seq}}}\n"
            )
        };
        let filler = "[00:00:00.000000000] [INFO] cpu: filler past the budget\n".repeat(4);
        let lines = [
            rec("INFO", "witness", 0),
            filler.clone(),
            rec("ERROR", "refusal", 1),
            rec("ERROR", "refusal", 2),
            rec("INFO", "end", 3),
        ]
        .concat();
        let filter = |records| LogFilter {
            budget: 64,
            keep: &[],
            discard: |l| l.contains("discarded") || l.contains("tviburi"),
            summarise: |l| l.contains("tviburi").then(|| "t".to_owned()),
            records,
        };
        let run = |records| {
            let mut f = Filtered::new(Some(filter(records)));
            f.push(lines.as_bytes());
            let c = f.finish().unwrap();
            (
                String::from_utf8(c.kept).unwrap(),
                c.dropped,
                c.summaries.len(),
                c.records_cut,
            )
        };
        let (kept, dropped, summaries, cut) = run(true);
        assert_eq!(
            kept,
            [
                rec("INFO", "witness", 0),
                rec("ERROR", "refusal", 1),
                rec("INFO", "end", 3)
            ]
            .concat()
        );
        assert_eq!(summaries, 0, "no record is summarised");
        // The four fillers past the budget, and the second refusal, cut.
        assert_eq!((dropped, cut), (5, 1));
        // Stock: the same `discard` takes every record, and none is kept.
        let (kept, _, _, cut) = run(false);
        assert!(!kept.contains("tviburi"), "{kept}");
        assert_eq!(cut, 0);
        // A flood past the budget: the first `MAX_RECORDS_PAST_BUDGET` kept,
        // every one past them cut and counted.
        let mut f = Filtered::new(Some(filter(true)));
        f.push(filler.as_bytes());
        f.push(filler.as_bytes());
        for seq in 0..300 {
            f.push(rec("INFO", "witness", seq).as_bytes());
        }
        let c = f.finish().unwrap();
        let kept = String::from_utf8(c.kept.clone()).unwrap();
        assert_eq!(kept.matches("tviburi").count(), MAX_RECORDS_PAST_BUDGET);
        assert_eq!(c.records_cut, 300 - MAX_RECORDS_PAST_BUDGET as u64);
        // The run's output carries the count to the judge, which refuses it.
        let sandbox = SandboxReport {
            landlock_abi: 0,
            tcp_confined: false,
            scoped: false,
            sockets_denied: true,
            uid_boundary: false,
            uid_boundary_unmet: None,
        };
        let out = c.into_output(Ended::Code(0), Vec::new(), sandbox, None);
        assert_eq!(out.records_cut, 300 - MAX_RECORDS_PAST_BUDGET as u64);
        // Dropped counts the fillers past the budget too.
        assert!(out.dropped_log_lines > out.records_cut);
    }

    /// `AET-WO-4400e` D7 (a): lines with one summary key are kept once and
    /// counted after, with their first and last stamps, uncounted against the
    /// budget; a line with no key is kept as written.
    #[test]
    fn identical_lines_are_summarised_once_with_their_count_and_stamps() {
        let filter = LogFilter {
            budget: 1 << 20,
            keep: &[],
            discard: |_| false,
            summarise: |l| l.contains("Unhandled").then(|| "u".to_owned()),
            records: false,
        };
        let mut f = Filtered::new(Some(filter));
        f.push(
            b"[00:00:00.000000001] [WARNING] a: Unhandled 1\n[00:00:00.000000002] [INFO] b: kept\n",
        );
        f.push(b"[00:00:00.000000003] [WARNING] a: Unhandled 2\n[00:00:00.000000004] [WARNING] a: Unhandled 3\n");
        let c = f.finish().unwrap();
        let (buf, dropped, summaries) = (c.kept, c.dropped, c.summaries);
        assert_eq!(
            String::from_utf8(buf).unwrap(),
            "[00:00:00.000000001] [WARNING] a: Unhandled 1\n[00:00:00.000000002] [INFO] b: kept\n"
        );
        assert_eq!(dropped, 0);
        assert_eq!(
            summaries.clone(),
            [Summary {
                key: "u".to_owned(),
                count: 3,
                first: "00:00:00.000000001".to_owned(),
                last: "00:00:00.000000004".to_owned(),
            }]
        );
    }

    /// Past [`MAX_SUMMARIES`] kinds, a line of a new kind is kept or dropped
    /// as any other line: counted against the budget, never summarised.
    #[test]
    fn past_the_most_kinds_a_new_kind_is_an_ordinary_line() {
        let filter = LogFilter {
            budget: 1 << 30,
            keep: &[],
            discard: |_| false,
            summarise: |l| Some(l.get(21..).unwrap_or_default().to_owned()),
            records: false,
        };
        let mut f = Filtered::new(Some(filter));
        for k in 0..=MAX_SUMMARIES {
            let line = format!("[00:00:00.000000001] k{k}\n");
            f.push(line.as_bytes());
            f.push(line.as_bytes());
        }
        let c = f.finish().unwrap();
        let (buf, summaries) = (c.kept, c.summaries);
        assert_eq!(summaries.len(), MAX_SUMMARIES);
        assert!(summaries.iter().all(|s| s.count == 2));
        let text = String::from_utf8(buf).unwrap();
        let last = format!("k{MAX_SUMMARIES}\n");
        assert_eq!(text.matches(&last).count(), 2, "both of the new kind kept");
    }

    /// `AET-WO-2301` P5: what fits the budget is kept byte for byte, however
    /// it arrives, so a run that fits is read exactly as without the filter.
    #[test]
    fn under_its_budget_the_filter_keeps_every_byte() {
        let text: &[u8] = b"[1] [WARNING] a\nvalue 0x1\n[2] [INFO] b";
        for split in 0..text.len() {
            let (a, b) = text.split_at(split);
            assert_eq!(
                read(Some(FILTER), &[a, b]),
                Some((text.to_vec(), 0)),
                "{split}"
            );
        }
        assert_eq!(read(None, &[text]), Some((text.to_vec(), 0)));
    }

    /// Past the budget a log line is counted and dropped, unless it is the
    /// first to name a kept kind; every other line is kept, in order.
    #[test]
    fn past_its_budget_log_lines_are_counted_and_the_first_of_each_kept_kind_stays() {
        let head = format!("{}\n", "x".repeat(70));
        let tail = "[t] [WARNING] noise\nAETHELGARD-BOOT-BEGIN\n[t] [WARNING] locked 1\n0x2100B007\n[t] [WARNING] locked 2\n[t] [ERROR] aborted\n[t] [WARNING] noise\nAETHELGARD-BOOT-END";
        let (kept, dropped) = read(Some(FILTER), &[head.as_bytes(), tail.as_bytes()]).unwrap();
        let want = format!(
            "{head}AETHELGARD-BOOT-BEGIN\n[t] [WARNING] locked 1\n0x2100B007\n[t] [ERROR] aborted\nAETHELGARD-BOOT-END"
        );
        assert_eq!(String::from_utf8(kept).unwrap(), want);
        assert_eq!(dropped, 3);
        // The same bytes one at a time give the same reading.
        let all = format!("{head}{tail}");
        let bytes: Vec<&[u8]> = all.as_bytes().chunks(1).collect();
        assert_eq!(read(Some(FILTER), &bytes).unwrap().1, 3);
    }

    /// A line `discard` takes is dropped under the budget and past it,
    /// uncounted, however it arrives; only a whole log line is taken.
    #[test]
    fn a_discarded_line_is_dropped_wherever_it_falls_and_never_counted() {
        let text = "[1] read discarded\n[2] [INFO] b\nvalue discarded\n[3] discarded";
        for split in 0..text.len() {
            let (a, b) = text.as_bytes().split_at(split);
            let (kept, dropped) = read(Some(FILTER), &[a, b]).unwrap();
            assert_eq!(
                String::from_utf8(kept).unwrap(),
                "[2] [INFO] b\nvalue discarded\n",
                "{split}"
            );
            assert_eq!(dropped, 0);
        }
        let head = format!("{}\n", "x".repeat(70));
        let all = format!("{head}[t] discarded\n[t] noise\n");
        assert_eq!(
            read(Some(FILTER), &[all.as_bytes()]),
            Some((head.into_bytes(), 1))
        );
    }

    /// Without a filter, and with one for lines it keeps, the cap still holds.
    #[test]
    fn the_capture_cap_holds_with_and_without_the_filter() {
        let big = vec![b'v'; MAX_CAPTURE + 1];
        assert_eq!(read(None, &[&big]), None);
        assert_eq!(read(Some(FILTER), &[&big]), None);
        let mut lines = Vec::new();
        while lines.len() <= MAX_CAPTURE {
            lines.extend_from_slice(b"0x1\n");
        }
        assert_eq!(read(Some(FILTER), &[&lines]), None);
    }

    use std::collections::BTreeMap;

    use super::*;

    const TEST_BOUND: Duration = Duration::from_millis(200);

    #[test]
    fn a_removal_that_always_fails_gives_up_with_70_after_the_bound() {
        let mut calls = 0;
        let started = Instant::now();
        let code = remove_with_retry(Path::new("/nonexistent/aethelgard-x"), TEST_BOUND, |_| {
            calls += 1;
            Err(io::Error::from_raw_os_error(39)) // ENOTEMPTY
        });
        let took = started.elapsed();
        assert_eq!(code, 70);
        assert!(calls > 1, "never retried");
        assert!(took >= TEST_BOUND, "gave up early: {took:?}");
        assert!(took < TEST_BOUND * 2, "gave up late: {took:?}");
    }

    #[test]
    fn a_removal_that_fails_3_times_then_succeeds_returns_0_after_4_calls() {
        let mut calls = 0;
        let code = remove_with_retry(Path::new("/nonexistent/aethelgard-x"), TEST_BOUND, |_| {
            calls += 1;
            if calls <= 3 {
                Err(io::Error::from_raw_os_error(39))
            } else {
                Ok(())
            }
        });
        assert_eq!((code, calls), (0, 4));
    }

    #[test]
    fn not_found_with_the_directory_absent_returns_0_on_the_first_call() {
        let mut calls = 0;
        let code = remove_with_retry(Path::new("/nonexistent/aethelgard-x"), TEST_BOUND, |_| {
            calls += 1;
            Err(io::ErrorKind::NotFound.into())
        });
        assert_eq!((code, calls), (0, 1));
    }

    #[test]
    fn not_found_while_the_directory_exists_keeps_retrying() {
        let mut calls = 0;
        // `/` exists, so a `NotFound` from the remover is a lost race, not a clean exit.
        let code = remove_with_retry(Path::new("/"), TEST_BOUND, |_| {
            calls += 1;
            Err(io::ErrorKind::NotFound.into())
        });
        assert_eq!(code, 70);
        assert!(calls > 1, "returned on the first NotFound");
    }

    /// The three conditions (ruled on PR #96): the identity map is the only
    /// initial namespace; an entry is clean only when root's and writable by
    /// no group or other (a sticky ancestor allowed); a path a user owns is
    /// never clean, a system directory is not walked; and the first failed
    /// condition is the one named.
    #[test]
    fn uid_boundary_holds_only_when_all_three_conditions_do() {
        assert!(identity_map("         0          0 4294967295\n"));
        assert!(!identity_map("0 1001 1\n1 165536 65536\n"));
        assert!(!identity_map("0 0 65536\n"));
        assert!(!identity_map("0 0 4294967295\n1 1 1\n"));
        assert!(entry_ok(0, 0, 0o40755, false));
        assert!(
            entry_ok(0, 0, 0o40775, false),
            "root's group writing grants nothing"
        );
        assert!(!entry_ok(0, 50, 0o40775, false), "another group writing");
        assert!(!entry_ok(0, 0, 0o40757, false));
        assert!(!entry_ok(1001, 0, 0o40755, false));
        assert!(
            entry_ok(0, 0, 0o41777, true),
            "a sticky ancestor such as /tmp"
        );
        assert!(
            !entry_ok(0, 0, 0o41777, false),
            "a sticky directory in a toolchain"
        );
        assert!(
            toolchain_clean(Path::new("/usr/bin")),
            "the system set is not walked"
        );
        let mine = env::temp_dir().join(format!("aet-1601-clean-{}", std::process::id()));
        fs::create_dir_all(&mine).unwrap();
        assert_eq!(toolchain_clean(&mine), geteuid().is_root());
        fs::remove_dir_all(&mine).unwrap();
        // Where the kit and the toolchain are set (the image), the walk agrees
        // with `find` (in the pinned image, Kani's kit is uid 1001's: A1).
        for var in ["KANI_HOME", "RUSTUP_HOME"] {
            let Some(home) = env::var_os(var) else {
                continue;
            };
            let find = std::process::Command::new("find")
                .arg(&home)
                .args([
                    "!", "-type", "l", "(", "!", "-uid", "0", "-o", "-perm", "-002", "-o", "(",
                    "-perm", "-020", "!", "-gid", "0", ")", ")",
                ])
                .args(["-print", "-quit"])
                .output()
                .unwrap();
            assert_eq!(
                toolchain_clean(Path::new(&home)),
                find.stdout.is_empty(),
                "{var}"
            );
        }
        let mut s = SandboxReport::from_abi(6, true);
        assert_eq!((s.uid_boundary, s.uid_boundary_unmet), (true, None));
        s.unmet(None);
        assert!(s.uid_boundary);
        s.unmet(Some(Unmet::UserNamespace));
        s.unmet(Some(Unmet::Toolchain));
        assert_eq!(
            (s.uid_boundary, s.uid_boundary_unmet),
            (false, Some(Unmet::UserNamespace))
        );
        let s = SandboxReport::from_abi(6, false);
        assert_eq!(s.uid_boundary_unmet, Some(Unmet::ToolUid));
        let json = serde_json::to_value(s).unwrap();
        assert_eq!(json["uid_boundary_unmet"], "tool_uid");
    }

    /// `uid_boundary` is read only from the trampoline's own line, and only
    /// as `0` or `1`; anything else is no sandbox report at all.
    #[test]
    fn the_status_line_says_uid_boundary_exactly() {
        let ended = "\nended code=0\n";
        let sandbox = |first: &str| parse_status(&format!("{first}{ended}"), "t").map(|r| r.0);
        assert!(
            sandbox("sandbox abi=6 uid_boundary=1")
                .unwrap()
                .uid_boundary
        );
        assert!(
            !sandbox("sandbox abi=6 uid_boundary=0")
                .unwrap()
                .uid_boundary
        );
        for bad in [
            "sandbox abi=6",
            "sandbox abi=6 uid_boundary=",
            "sandbox abi=6 uid_boundary=true",
            "sandbox abi=6 uid_boundary=2",
            "sandbox abi=6 uid_boundary=1 x",
            "sandbox abi=x uid_boundary=1",
            "sandbox uid_boundary=1 abi=6",
        ] {
            let stop = sandbox(bad).unwrap_err();
            assert_eq!(stop.kind, "ToolError", "{bad}");
        }
        let stop = parse_status("unavailable uid setresuid: errno 1\n", "t").unwrap_err();
        assert_eq!((stop.code, stop.kind), (4, "SandboxUnavailable"));
        assert_eq!(stop.id.as_deref(), Some("uid"));
    }

    /// The read-back accepts only every id the tool's and no group at all.
    #[test]
    fn the_read_back_needs_all_four_ids_and_no_group() {
        let status = |uid: &str, gid: &str, groups: &str| {
            format!("Name:\tx\nUid:\t{uid}\nGid:\t{gid}\nGroups:\t{groups}\n")
        };
        let four = |id: u32| [id; 4].map(|i| i.to_string()).join("\t");
        let (u, g) = (four(TOOL_UID), four(TOOL_GID));
        assert!(ids_are_the_tool_s(&status(&u, &g, "")).is_ok());
        let one_off = |id: u32, at: usize| {
            let mut ids = [
                id.to_string(),
                id.to_string(),
                id.to_string(),
                id.to_string(),
            ];
            ids[at] = "0".to_owned();
            ids.join("\t")
        };
        for (uid, gid, groups) in [
            (one_off(TOOL_UID, 3), g.clone(), String::new()),
            (one_off(TOOL_UID, 0), g.clone(), String::new()),
            (u.clone(), one_off(TOOL_GID, 2), String::new()),
            (u.clone(), g.clone(), "0".to_owned()),
            (u.clone(), g.clone(), TOOL_GID.to_string()),
            (u.clone(), u.clone(), String::new()),
            (
                [TOOL_UID; 3].map(|i| i.to_string()).join("\t"),
                g.clone(),
                String::new(),
            ),
        ] {
            assert!(
                ids_are_the_tool_s(&status(&uid, &gid, &groups)).is_err(),
                "{uid} / {gid} / {groups}"
            );
        }
        assert!(ids_are_the_tool_s(&format!("Uid:\t{u}\n")).is_err());
    }

    /// As root (tier 1 in the image), a directory is handed over once: its
    /// entries sealed and the directory made root's, group [`TOOL_GID`],
    /// mode [`HANDED_OVER`]; an entry not root's before then refuses the
    /// hand-over; a second call changes nothing. As a user there is nothing
    /// to hand over, and the CLI never calls it.
    #[test]
    fn a_directory_is_handed_over_once_and_only_if_root_made_everything_in_it() {
        use std::os::unix::fs::{DirBuilderExt, MetadataExt};
        if !geteuid().is_root() {
            return;
        }
        let base = env::temp_dir().join(format!("aet-1601-handover-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let make = |name: &str| {
            let d = base.join(name);
            fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(&d)
                .unwrap();
            fs::set_permissions(&d, fs::Permissions::from_mode(0o700)).unwrap();
            fs::create_dir(d.join("crate")).unwrap();
            fs::write(d.join("crate/lib.rs"), b"x").unwrap();
            d
        };
        let mode = |p: &Path| fs::symlink_metadata(p).unwrap().mode() & 0o7777;
        let ok = make("ok");
        hand_over(&ok, &[]).unwrap();
        let meta = fs::metadata(&ok).unwrap();
        assert_eq!(
            (meta.uid(), meta.gid(), mode(&ok)),
            (0, TOOL_GID, HANDED_OVER)
        );
        assert_eq!(mode(&ok.join("crate")), 0o555);
        assert_eq!(mode(&ok.join("crate/lib.rs")), 0o444);
        // A second call finds it handed over and seals nothing new.
        fs::write(ok.join("later"), b"y").unwrap();
        hand_over(&ok, &[]).unwrap();
        assert_eq!(mode(&ok.join("later")), 0o644);
        // A directory the CLI made add-only keeps its mode; its files are sealed.
        let marked = make("marked");
        add_only(&marked.join("crate")).unwrap();
        hand_over(&marked, &[]).unwrap();
        let crate_dir = fs::metadata(marked.join("crate")).unwrap();
        assert_eq!(
            (
                crate_dir.uid(),
                crate_dir.gid(),
                mode(&marked.join("crate"))
            ),
            (0, TOOL_GID, HANDED_OVER)
        );
        assert_eq!(mode(&marked.join("crate/lib.rs")), 0o444);
        // The CLI copies no link, so a link in the directory refuses the hand-over.
        let linked = make("linked");
        std::os::unix::fs::symlink("/etc/passwd", linked.join("crate/link")).unwrap();
        assert!(
            hand_over(&linked, &[])
                .unwrap_err()
                .contains("not a file or a directory")
        );
        let theirs = make("theirs");
        std::os::unix::fs::chown(theirs.join("crate/lib.rs"), Some(4242), None).unwrap();
        assert!(hand_over(&theirs, &[]).unwrap_err().contains("not root's"));
        assert_eq!(mode(&theirs), 0o700, "a refused directory was handed over");
        fs::remove_dir_all(&base).unwrap();
    }

    /// `AET-WO-4423` A3b, ruled 18:33Z: as root, a file the CLI made and
    /// listed is given to the tool uid by its descriptor after the hand-over,
    /// and nothing else is; a name that is not such a file is refused by name.
    #[test]
    fn only_a_listed_file_the_cli_made_is_given_to_the_tool_uid() {
        use std::os::unix::fs::{DirBuilderExt, MetadataExt, symlink};
        if !geteuid().is_root() {
            return;
        }
        let base = env::temp_dir().join(format!("aet-4423-writable-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let make = |name: &str| {
            let d = base.join(name);
            fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(d.join("run"))
                .unwrap();
            fs::set_permissions(&d, fs::Permissions::from_mode(0o700)).unwrap();
            fs::write(d.join("run/board"), b"x").unwrap();
            fs::write(d.join("run/rules"), b"y").unwrap();
            d
        };
        let owner = |p: &Path| {
            let m = fs::symlink_metadata(p).unwrap();
            (m.uid(), m.gid(), m.mode() & 0o7777)
        };
        let open = |d: &Path, rel: &str| Writable::open(d, Path::new(rel));
        let ok = make("ok");
        let w = open(&ok, "run/board").unwrap();
        hand_over(&ok, &[&w]).unwrap();
        assert_eq!(owner(&ok.join("run/board")), (TOOL_UID, TOOL_GID, 0o600));
        assert_eq!(owner(&ok.join("run/rules")), (0, 0, 0o444), "unlisted");
        // handed over, the directory is the tool's too: nothing more is opened there
        let late = open(&ok, "run/rules").unwrap_err();
        assert!(
            late.contains("not the CLI's own before any tool ran"),
            "{late}"
        );
        // a symlink planted in place of a listed name, or on the way to it
        let bad = make("bad");
        fs::rename(bad.join("run/board"), bad.join("run/real")).unwrap();
        symlink("real", bad.join("run/board")).unwrap();
        symlink("run", bad.join("via")).unwrap();
        fs::hard_link(bad.join("run/rules"), bad.join("run/twin")).unwrap();
        for (rel, why) in [
            ("run/board", "following no link"),
            ("via/real", "following no link"),
            ("../ok/run/board", "following no link"),
            ("run", "not a regular file"),
            ("run/rules", "with 2 link(s)"),
        ] {
            let e = open(&bad, rel).err().unwrap_or_default();
            assert!(
                e.starts_with(&format!("{rel} is not a file the CLI made in this run"))
                    && e.contains(why),
                "{rel}: {e}"
            );
        }
        assert!(open(&bad, "run/real").is_ok());
        fs::remove_dir_all(&base).unwrap();
    }

    /// The filter as an exact instruction sequence: any edit to it must show
    /// up here (ruled on PR #15, extended by AET-WO-1600). (code, jt, jf, k),
    /// with 4242 standing for the tool's pid.
    #[test]
    fn seccomp_filter_is_exactly_this_program() {
        let got: Vec<(u16, u8, u8, u32)> = seccomp_filter(4242)
            .unwrap()
            .iter()
            .map(|i| (i.code, i.jt, i.jf, i.k))
            .collect();
        let want = vec![
            (0x20, 0, 0, 4),             // 0: load arch
            (0x15, 0, 63, 0xc000_003e),  // 1: x86_64, else kill
            (0x20, 0, 0, 0),             // 2: load nr
            (0x45, 61, 0, 0x4000_0000),  // 3: x32 bit: kill
            (0x15, 58, 0, 41),           // 4: socket: EPERM
            (0x15, 57, 0, 425),          // 5: io_uring_setup: EPERM
            (0x15, 56, 0, 426),          // 6: io_uring_enter: EPERM
            (0x15, 55, 0, 427),          // 7: io_uring_register: EPERM
            (0x15, 54, 0, 29),           // 8: shmget: EPERM
            (0x15, 53, 0, 30),           // 9: shmat: EPERM
            (0x15, 52, 0, 31),           // 10: shmctl: EPERM
            (0x15, 51, 0, 67),           // 11: shmdt: EPERM
            (0x15, 50, 0, 64),           // 12: semget: EPERM
            (0x15, 49, 0, 65),           // 13: semop: EPERM
            (0x15, 48, 0, 66),           // 14: semctl: EPERM
            (0x15, 47, 0, 68),           // 15: msgget: EPERM
            (0x15, 46, 0, 69),           // 16: msgsnd: EPERM
            (0x15, 45, 0, 70),           // 17: msgrcv: EPERM
            (0x15, 44, 0, 71),           // 18: msgctl: EPERM
            (0x15, 43, 0, 220),          // 19: semtimedop: EPERM
            (0x15, 42, 0, 272),          // 20: unshare: EPERM
            (0x15, 41, 0, 308),          // 21: setns: EPERM
            (0x15, 40, 0, 434),          // 22: pidfd_open: EPERM
            (0x15, 39, 0, 438),          // 23: pidfd_getfd: EPERM
            (0x15, 38, 0, 424),          // 24: pidfd_send_signal: EPERM
            (0x15, 37, 0, 101),          // 25: ptrace: EPERM
            (0x15, 36, 0, 310),          // 26: process_vm_readv: EPERM
            (0x15, 35, 0, 311),          // 27: process_vm_writev: EPERM
            (0x15, 34, 0, 312),          // 28: kcmp: EPERM
            (0x15, 33, 0, 250),          // 29: keyctl: EPERM
            (0x15, 32, 0, 248),          // 30: add_key: EPERM
            (0x15, 31, 0, 249),          // 31: request_key: EPERM
            (0x15, 30, 0, 321),          // 32: bpf: EPERM
            (0x15, 29, 0, 298),          // 33: perf_event_open: EPERM
            (0x15, 28, 0, 323),          // 34: userfaultfd: EPERM
            (0x15, 27, 0, 240),          // 35: mq_open: EPERM
            (0x15, 26, 0, 241),          // 36: mq_unlink: EPERM
            (0x15, 25, 0, 242),          // 37: mq_timedsend: EPERM
            (0x15, 24, 0, 243),          // 38: mq_timedreceive: EPERM
            (0x15, 23, 0, 244),          // 39: mq_notify: EPERM
            (0x15, 22, 0, 245),          // 40: mq_getsetattr: EPERM
            (0x15, 22, 0, 435),          // 41: clone3: ENOSYS
            (0x15, 13, 0, 302),          // 42: prlimit64: the pid test
            (0x15, 12, 0, 203),          // 43: sched_setaffinity: the pid test
            (0x15, 14, 0, 141),          // 44: setpriority: the which test
            (0x15, 15, 0, 251),          // 45: ioprio_set: the which test
            (0x15, 0, 2, 56),            // 46: clone? else to socketpair
            (0x20, 0, 0, 16),            // 47: load clone's flags
            (0x45, 14, 17, 0x7e02_0000), // 48: a CLONE_NEW* bit: EPERM, else allow
            (0x15, 0, 16, 53),           // 49: socketpair? else allow
            (0x20, 0, 0, 16),            // 50: load family
            (0x15, 0, 11, 1),            // 51: AF_UNIX, else EPERM
            (0x20, 0, 0, 24),            // 52: load type
            (0x54, 0, 0, 0xf),           // 53: type & SOCK_TYPE_MASK
            (0x15, 11, 0, 1),            // 54: SOCK_STREAM: allow
            (0x15, 10, 7, 5),            // 55: SOCK_SEQPACKET: allow, else EPERM
            (0x20, 0, 0, 16),            // 56: load the pid
            (0x15, 8, 0, 0),             // 57: pid 0: allow
            (0x15, 7, 4, 4242),          // 58: the tool's own pid: allow, else EPERM
            (0x20, 0, 0, 16),            // 59: load setpriority's which
            (0x15, 2, 5, 2),             // 60: PRIO_USER: EPERM, else allow
            (0x20, 0, 0, 16),            // 61: load ioprio_set's which
            (0x15, 0, 3, 3),             // 62: IOPRIO_WHO_USER: EPERM, else allow
            (0x06, 0, 0, 0x0005_0001),   // 63: errno EPERM
            (0x06, 0, 0, 0x0005_0026),   // 64: errno ENOSYS
            (0x06, 0, 0, 0x8000_0000),   // 65: kill process
            (0x06, 0, 0, 0x7fff_0000),   // 66: allow
        ];
        assert_eq!(got, want);
    }

    /// A classic-BPF interpreter for exactly the opcodes the filter uses, run
    /// over `seccomp_data` built here: the oracle for the exhaustive test
    /// (ruled on PR #51, F8). Anything else it meets is a failure.
    fn run_bpf(p: &[sock_filter], nr: u32, arch: u32, args: [u64; 6]) -> u32 {
        let mut data = [0u8; 64];
        data[0..4].copy_from_slice(&nr.to_le_bytes());
        data[4..8].copy_from_slice(&arch.to_le_bytes());
        for (i, a) in args.iter().enumerate() {
            data[16 + 8 * i..24 + 8 * i].copy_from_slice(&a.to_le_bytes());
        }
        let (mut pc, mut acc) = (0usize, 0u32);
        for _ in 0..p.len() {
            let op = &p[pc];
            let jump = |taken: bool| pc + 1 + usize::from(if taken { op.jt } else { op.jf });
            pc = match op.code {
                0x20 => {
                    let k = op.k as usize;
                    acc = u32::from_le_bytes(data[k..k + 4].try_into().unwrap());
                    pc + 1
                }
                0x54 => {
                    acc &= op.k;
                    pc + 1
                }
                0x15 => jump(acc == op.k),
                0x45 => jump(acc & op.k != 0),
                0x06 => return op.k,
                other => panic!("opcode {other:#x} at {pc}"),
            };
            assert!(pc < p.len(), "fell off the end of the program");
        }
        panic!("no return within {} steps", p.len());
    }

    /// `#define NAME VALUE` lines from a kernel header, as name → value.
    fn header(path: &str, prefix: &str) -> BTreeMap<String, u64> {
        let text = fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("{path}: {e} (the kernel headers are the oracle)"));
        text.lines()
            .filter_map(|l| {
                let mut w = l.split_whitespace();
                (w.next()? == "#define").then_some(())?;
                let name = w.next()?.strip_prefix(prefix)?;
                let v = w.next()?;
                let v = match v.strip_prefix("0x") {
                    Some(hex) => u64::from_str_radix(hex, 16).ok()?,
                    None => v.parse().ok()?,
                };
                Some((name.to_owned(), v))
            })
            .collect()
    }

    /// Every number, both ABIs, every `clone` flag bit and every
    /// `socketpair` family and type, against what the rulings say, with the
    /// numbers taken from the kernel's own headers rather than from the filter.
    #[test]
    fn the_filter_refuses_exactly_what_was_ruled_for_every_number() {
        const X86_64: u32 = 0xc000_003e;
        const ALLOW: u32 = 0x7fff_0000;
        const EPERM: u32 = 0x0005_0001;
        const ENOSYS: u32 = 0x0005_0026;
        const KILL: u32 = 0x8000_0000;
        let refused = [
            "socket",
            "io_uring_setup",
            "io_uring_enter",
            "io_uring_register",
            "shmget",
            "shmat",
            "shmdt",
            "shmctl",
            "msgget",
            "msgsnd",
            "msgrcv",
            "msgctl",
            "semget",
            "semop",
            "semtimedop",
            "semctl",
            "unshare",
            "setns",
            "pidfd_open",
            "pidfd_getfd",
            "pidfd_send_signal",
            "ptrace",
            "process_vm_readv",
            "process_vm_writev",
            "kcmp",
            "keyctl",
            "add_key",
            "request_key",
            "bpf",
            "perf_event_open",
            "userfaultfd",
            "mq_open",
            "mq_unlink",
            "mq_timedsend",
            "mq_timedreceive",
            "mq_notify",
            "mq_getsetattr",
        ];
        let nrs = header("/usr/include/x86_64-linux-gnu/asm/unistd_64.h", "__NR_");
        let nr = |name: &str| u32::try_from(nrs[name]).unwrap();
        let refused: BTreeMap<u32, &str> = refused.iter().map(|&n| (nr(n), n)).collect();
        assert_eq!(refused.len(), 37, "37 distinct numbers");
        let (clone, clone3, socketpair) = (nr("clone"), nr("clone3"), nr("socketpair"));
        let pid_tested = [nr("prlimit64"), nr("sched_setaffinity")];
        let (setpriority, ioprio_set) = (nr("setpriority"), nr("ioprio_set"));
        let me = 4242u64;
        let p = seccomp_filter(4242).unwrap();
        for n in 0..0x1_0000u32 {
            for arch in [0x4000_0003, 0xc000_00b7, 0x4000_003e, 0] {
                assert_eq!(run_bpf(&p, n, arch, [0; 6]), KILL, "arch {arch:#x} nr {n}");
            }
            assert_eq!(
                run_bpf(&p, n | 0x4000_0000, X86_64, [0; 6]),
                KILL,
                "x32 {n}"
            );
            if [clone, socketpair, setpriority, ioprio_set].contains(&n) || pid_tested.contains(&n)
            {
                continue;
            }
            let want = if refused.contains_key(&n) {
                EPERM
            } else if n == clone3 {
                ENOSYS
            } else {
                ALLOW
            };
            assert_eq!(run_bpf(&p, n, X86_64, [!0; 6]), want, "nr {n}");
        }
        for n in [
            0x8000_0000 | 41,
            0x8000_0000 | clone3,
            0x3fff_ffff,
            0xffff_ffff,
        ] {
            let want = if n & 0x4000_0000 != 0 { KILL } else { ALLOW };
            assert_eq!(run_bpf(&p, n, X86_64, [0; 6]), want, "nr {n:#x}");
        }
        // clone: refused exactly when a CLONE_NEW* bit that fits its 32-bit
        // flags word is set; the high word is never read.
        let sched = header("/usr/include/linux/sched.h", "CLONE_NEW");
        let mask = sched
            .values()
            .filter(|&&v| v & 0xff == 0 && v <= u64::from(u32::MAX))
            .fold(0u64, |m, v| m | v);
        assert_eq!(sched.len(), 8, "CLONE_NEW* in linux/sched.h: {sched:?}");
        for flags in [0x11u64, 0x003d_0f00, 0x0120_0011, 0x4111] {
            assert_eq!(
                run_bpf(&p, clone, X86_64, [flags, 0, 0, 0, 0, 0]),
                ALLOW,
                "{flags:#x}"
            );
        }
        for bit in 0..64 {
            let flags = 0x11u64 | (1 << bit);
            let want = if bit < 32 && mask & (1 << bit) != 0 {
                EPERM
            } else {
                ALLOW
            };
            assert_eq!(
                run_bpf(&p, clone, X86_64, [flags, 0, 0, 0, 0, 0]),
                want,
                "clone bit {bit}"
            );
        }
        // prlimit64 and sched_setaffinity: pid 0 and the tool's own; the pid
        // is an int, so only the low word counts, for the kernel too.
        for n in pid_tested {
            for pid in [
                0,
                me,
                me - 1,
                me + 1,
                1,
                0xffff_ffff,
                me | (1 << 32),
                1 << 32,
            ] {
                let ok = pid & 0xffff_ffff == 0 || pid & 0xffff_ffff == me;
                let got = run_bpf(&p, n, X86_64, [pid, 0, 0, 0, 0, 0]);
                assert_eq!(got, if ok { ALLOW } else { EPERM }, "nr {n} pid {pid:#x}");
            }
        }
        // setpriority's PRIO_USER (linux/resource.h) and ioprio_set's
        // IOPRIO_WHO_USER (an enum in linux/ioprio.h, so a literal here):
        // refused for any who; every other which allowed.
        let prio_user = header("/usr/include/linux/resource.h", "PRIO_")["USER"];
        for (n, user) in [(setpriority, prio_user), (ioprio_set, 3)] {
            for which in (0..8u64).chain([user | (1 << 32)]) {
                for who in [0, me, 1, u64::MAX] {
                    let refused = which & 0xffff_ffff == user;
                    let got = run_bpf(&p, n, X86_64, [which, who, 19, 0, 0, 0]);
                    assert_eq!(
                        got,
                        if refused { EPERM } else { ALLOW },
                        "nr {n} {which:#x} {who}"
                    );
                }
            }
        }
        // socketpair: an AF_UNIX stream or seqpacket pair, with any flags.
        for family in 0..64u64 {
            for kind in 0..16u64 {
                for flags in [0u64, 0x800, 0x8_0000, 0x8_0800] {
                    let ok = family == 1 && (kind == 1 || kind == 5);
                    let got = run_bpf(&p, socketpair, X86_64, [family, kind | flags, 0, 0, 0, 0]);
                    assert_eq!(
                        got,
                        if ok { ALLOW } else { EPERM },
                        "{family} {kind} {flags:#x}"
                    );
                }
            }
        }
    }

    #[test]
    fn an_unavailable_line_is_sandbox_unavailable_naming_its_layer() {
        for layer in ["seccomp", "landlock", "capabilities"] {
            let stop = parse_status(&format!("unavailable {layer} some reason\n"), "kicad-cli")
                .unwrap_err();
            assert_eq!(
                (stop.code, stop.kind, stop.id.as_deref()),
                (4, "SandboxUnavailable", Some(layer))
            );
        }
    }
}
