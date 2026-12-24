//! `AET-WO-4419` (ruled 2026-12-24T09:05Z): the reaper has no depth bound. It kills the tool's
//! whole tree, each pid pinned by a pidfd before its signal, until `wait(-1)` answers ECHILD;
//! the memory bound counts every generation.
//!
//! A tools-only target (`ci/tools-only.tsv`, Q2 (a)): each test forks a chain a thousand
//! processes deep, so it runs in the pinned image, inside a capped container, never on a bare
//! host. On Furnace, run it only through `~/bin/capped-run`. A refused `pidfd_open` fails here
//! by name and never skips: that is a stop (the ruling's Q1).

mod common;

use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use common::Scratch;

const BIN: &str = env!("CARGO_BIN_EXE_aethelgard");
const REAPER: &str = "--aethelgard-internal-reaper";
const SYSTEM_DIRS: [&str; 6] = ["/usr", "/lib", "/lib64", "/bin", "/sbin", "/etc"];

/// A chain `n` processes deep, each in a session of its own, so no group kill reaches past the
/// first: level `n` forks level `n - 1` and waits; the last runs `tip` with the ready file. Every
/// level carries `mark` in its arguments.
const CHAIN: &str = r#"n=$1; ready=$2; mark=$3; tip=$4
if [ "$n" -le 1 ]; then exec /bin/sh "$tip" "$ready" "$mark"; fi
/usr/bin/setsid /bin/sh "$0" $((n - 1)) "$ready" "$mark" "$tip" &
wait
"#;

/// The pids of live or zombie processes whose arguments hold `mark`.
fn marked(mark: &str) -> Vec<u32> {
    fs::read_dir("/proc")
        .unwrap()
        .flatten()
        .filter_map(|e| {
            let pid = e.file_name().to_str()?.parse::<u32>().ok()?;
            let cmdline = fs::read(e.path().join("cmdline")).ok()?;
            common::names(&cmdline, mark.as_bytes()).then_some(pid)
        })
        .collect()
}

/// The reaper on `/bin/sh -c tool`, its directory `dir`, with `bounds` as `--wall-ms` and
/// `--rss-kib`.
fn reaper(dir: &Path, tool: &str, bounds: Option<(u64, u64)>) -> Child {
    // As root the tool runs as the tool uid (AET-WO-1601 §1.2), and this test starts the reaper
    // directly, without the CLI's hand-over of the directory.
    if rustix::process::geteuid().is_root() {
        std::os::unix::fs::chown(dir, Some(65534), Some(65534)).unwrap();
        for e in fs::read_dir(dir).unwrap().flatten() {
            std::os::unix::fs::chown(e.path(), Some(65534), Some(65534)).unwrap();
        }
    }
    let mut args: Vec<OsString> = vec![REAPER.into()];
    args.extend(["--cli-pid".into(), std::process::id().to_string().into()]);
    args.extend(["--status".into(), dir.join("status").into()]);
    if let Some((ms, kib)) = bounds {
        args.extend(["--wall-ms".into(), ms.to_string().into()]);
        args.extend(["--rss-kib".into(), kib.to_string().into()]);
    }
    for d in SYSTEM_DIRS {
        args.extend(["--ro".into(), d.into()]);
    }
    args.extend(["--rw".into(), dir.into(), "--".into()]);
    args.extend(["/bin/sh".into(), "-c".into(), tool.into()]);
    Command::new(BIN)
        .args(args)
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap()
}

/// Waits at most `limit` for `child`; kills it and fails past that.
fn ended(mut child: Child, limit: Duration, what: &str) -> Option<i32> {
    let t = Instant::now();
    loop {
        if let Some(s) = child.try_wait().unwrap() {
            return s.code();
        }
        if t.elapsed() > limit {
            let _ = child.kill();
            let _ = child.wait();
            panic!("{what}: the reaper had not exited after {limit:?}");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Kills what `mark` names that is still alive, so a failing test leaves nothing behind. Every
/// pid it names is one this test started: the mark is unique to it.
fn clean(mark: &str) -> Vec<u32> {
    let left = marked(mark);
    for &pid in &left {
        let _ = rustix::process::kill_process(
            rustix::process::Pid::from_raw(pid as i32).unwrap(),
            rustix::process::Signal::KILL,
        );
    }
    left
}

/// The reaper's means: if `pidfd_open` is refused here (a seccomp profile that predates it),
/// the reaper ends every call with exit 70, and this says why.
#[test]
fn pidfd_open_is_permitted() {
    let mut child = Command::new("/bin/sleep").arg("30").spawn().unwrap();
    let pid = rustix::process::Pid::from_child(&child);
    let opened = rustix::process::pidfd_open(pid, rustix::process::PidfdFlags::empty());
    let _ = child.kill();
    let _ = child.wait();
    if let Err(e) = opened {
        panic!(
            "pidfd_open is refused here ({e}): the reaper cannot pin a pid, so it ends every call with 70. A stop (AET-WO-4419 Q1)"
        );
    }
}

/// S1x: a chain 1,000 deep, each level in its own session, left running after the tool exits
/// 0. On `main` the reaper's 100 passes left 900 alive (`spike/4419/out/main.txt`). Now the
/// reaper exits 0 with none left, live or zombie.
#[test]
fn a_thousand_deep_chain_is_reaped_before_the_reaper_exits() {
    let dir = Scratch::new("sandbox-chain");
    let mark = format!("aet4419chain{}", std::process::id());
    fs::write(dir.0.join("chain.sh"), CHAIN).unwrap();
    fs::write(dir.0.join("tip.sh"), ": > \"$1\"\nexec /bin/sleep 300\n").unwrap();
    let ready = dir.0.join("ready");
    let tool = format!(
        "/bin/sh '{chain}' 1000 '{ready}' {mark} '{tip}' & while [ ! -e '{ready}' ]; do /bin/sleep 0.05; done",
        chain = dir.0.join("chain.sh").display(),
        ready = ready.display(),
        tip = dir.0.join("tip.sh").display(),
    );
    let code = ended(
        reaper(&dir.0, &tool, None),
        Duration::from_secs(120),
        "a 1000-deep chain",
    );
    let left = clean(&mark);
    assert!(ready.exists(), "the chain never reached its tip");
    assert_eq!(
        code,
        Some(0),
        "the reaper exited {code:?}: 70 is its bound or a refused pidfd_open ({})",
        fs::read_to_string(dir.0.join("status")).unwrap_or_default()
    );
    assert!(
        left.is_empty(),
        "{} of the chain outlived the reaper",
        left.len()
    );
    let status = fs::read_to_string(dir.0.join("status")).unwrap();
    assert!(status.contains("ended code=0"), "{status}");
}

/// N2: the memory bound counts a process at any depth. A chain 100 deep whose tip holds 768 MiB;
/// the bound is 384 MiB. On `main`, the walk up stopped at 64 generations, so the tip was never
/// counted (`spike/4419/out/p5-p16.txt`) and the run ended by its wall bound instead. The chain's
/// shells alone peaked at 186 MiB here (the tip's input unreadable: `/dev` is outside Landlock).
#[test]
fn the_memory_bound_counts_a_process_a_hundred_generations_down() {
    let dir = Scratch::new("sandbox-rss");
    let mark = format!("aet4419rss{}", std::process::id());
    fs::write(dir.0.join("chain.sh"), CHAIN).unwrap();
    fs::write(
        dir.0.join("tip.sh"),
        "x=$(/usr/bin/yes | /usr/bin/head -c 805306368)\n: > \"$1\"\n/bin/sleep 300\necho \"${#x}\" >/dev/null\n",
    )
    .unwrap();
    let tool = format!(
        "exec /bin/sh '{chain}' 100 '{ready}' {mark} '{tip}'",
        chain = dir.0.join("chain.sh").display(),
        ready = dir.0.join("ready").display(),
        tip = dir.0.join("tip.sh").display(),
    );
    // The tip's `$(…)`: `sh` reads the whole output into one string, from tools under `/usr`.
    let code = ended(
        reaper(&dir.0, &tool, Some((60_000, 384 * 1024))),
        Duration::from_secs(120),
        "a 100-deep memory holder",
    );
    let left = clean(&mark);
    let status = fs::read_to_string(dir.0.join("status")).unwrap_or_default();
    assert_eq!(code, Some(0), "{status}");
    assert!(
        status.contains("ended bound=memory"),
        "the tip 100 generations down was not counted: {status}"
    );
    assert!(
        left.is_empty(),
        "{} of the chain outlived the reaper",
        left.len()
    );
}
