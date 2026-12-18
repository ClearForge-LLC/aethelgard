//! `build`: the firmware ELF of a board crate (`AET-WO-3301` §1.2).
//!
//! The crate directory is the board crate `generate` writes, which holds its
//! firmware crate in `firmware/`: the firmware's one dependency is the board
//! crate at `..`, so the copy must hold both. Cargo runs as `prove` runs it,
//! on a copy, in the sandbox, with an empty environment but for `RUSTUP_HOME`,
//! `PATH`, `CARGO_TARGET_DIR` and, when the caller set it, `RUSTUP_TOOLCHAIN`.
//! The verdict names cargo's version and the rustc cargo ran, as cargo
//! recorded it in the target directory (`AET-WO-1606`).
//!
//! **Path independence (`AET-WO-3200` F11), for the generated crate.** Cargo
//! hashes a path dependency's absolute path into every symbol name, so the
//! same crate built at two paths gives two files that differ only in
//! `.strtab`. `--remap-path-prefix` does not reach those hashes (measured).
//! The build therefore strips symbols, with
//! `--config profile.release.strip="symbols"` on cargo's own command line,
//! which the crate's manifest profile does not override (measured). A
//! supplied crate can still make its ELF path-dependent: rustflags in its
//! `.cargo/config.toml` come after the profile's strip, and its code can
//! embed `env!("CARGO_MANIFEST_DIR")` (adversarial B6). The loaded image,
//! which is what `simulate` judges (`image_sha256`), is unchanged by the
//! strip (measured).

use std::ffi::OsString;
use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use crate::input::{self, MAX_INPUT_BYTES};
use crate::run::{self, Stop};
use crate::said::{self, Style};
use crate::verdict::{self, Finding};

/// The target every generated firmware is built for.
pub const TARGET: &str = "thumbv7em-none-eabihf";

/// The cargo configuration `build` adds: no symbols, so no build path.
pub const STRIP: &str = "profile.release.strip=\"symbols\"";

/// The arguments cargo is given, in order, after `build`.
pub fn cargo_args() -> Vec<OsString> {
    run::args([
        "build",
        "--release",
        "--offline",
        "--locked",
        "--target",
        TARGET,
        "--config",
        STRIP,
        "--message-format=json-render-diagnostics",
    ])
}

/// The lockfiles of a board crate and its firmware may name only path
/// packages: a `source` is a registry or git dependency (`RUL-04`).
fn dependency_free(copy: &Path) -> Result<(), Stop> {
    if !copy.join("firmware/Cargo.toml").is_file() {
        return Err(Stop::refused(
            "NotABoardCrate",
            "the crate holds no firmware/Cargo.toml: build takes the board crate directory `generate` writes"
                .to_owned(),
        ));
    }
    for lock in ["Cargo.lock", "firmware/Cargo.lock"] {
        let text = fs::read_to_string(copy.join(lock)).map_err(|e| {
            Stop::refused(
                "CrateHasDependency",
                format!("the crate's {lock} cannot be read ({e}), so its dependencies are unknown"),
            )
        })?;
        if let Some(line) = text.lines().find(|l| l.trim_start().starts_with("source")) {
            return Err(Stop::refused(
                "CrateHasDependency",
                format!(
                    "{lock} names a package from outside the crate (`{}`); a board crate has no dependencies (RUL-04)",
                    line.trim()
                ),
            ));
        }
    }
    Ok(())
}

/// The one Cargo configuration a crate may carry: the file `generate` writes
/// into the board crate's firmware (`svd-hal` `board/firmware.rs`), with
/// exactly its keys and values (`AET-WO-1603` D1).
const GENERATED_CONFIG: &str = "firmware/.cargo/config.toml";

/// A pre-flight refusal, exit 3 before any cargo runs. `id` names the file:
/// relative to the crate when it is in the copy, else absolute; `message`
/// follows it.
fn preflight_refused(kind: &'static str, root: &Path, path: &Path, message: &str) -> Stop {
    let shown = path
        .strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string();
    Stop {
        id: Some(shown.clone()),
        ..Stop::refused(kind, format!("{shown} {message}"))
    }
}

/// Whether `text` is exactly the configuration `generate` writes: `[build]`
/// with `target` (this target) and `target-dir` (a string; `CARGO_TARGET_DIR`
/// overrides it), and this target's `rustflags` naming the crate's
/// `link.x`. Comments aside, nothing else.
fn generated_config(text: &str) -> bool {
    let Ok(v) = text.parse::<toml::Table>() else {
        return false;
    };
    let build = v.get("build").and_then(toml::Value::as_table);
    let flags = v
        .get("target")
        .and_then(toml::Value::as_table)
        .filter(|t| t.len() == 1)
        .and_then(|t| t.get(TARGET))
        .and_then(toml::Value::as_table)
        .filter(|t| t.len() == 1)
        .and_then(|t| t.get("rustflags"))
        .and_then(toml::Value::as_array);
    v.len() == 2
        && build.is_some_and(|b| {
            b.len() == 2
                && b.get("target").and_then(toml::Value::as_str) == Some(TARGET)
                && b.get("target-dir").is_some_and(toml::Value::is_str)
        })
        && flags.is_some_and(|f| {
            f.iter().map(toml::Value::as_str).collect::<Vec<_>>()
                == [Some("-C"), Some("link-arg=-Tlink.x")]
        })
}

/// The tables of one manifest that can name a path dependency.
fn dependency_tables(m: &toml::Table) -> Vec<&toml::Table> {
    const KINDS: [&str; 5] = [
        "dependencies",
        "dev-dependencies",
        "dev_dependencies",
        "build-dependencies",
        "build_dependencies",
    ];
    fn table<'t>(v: &'t toml::Table, k: &str) -> Option<&'t toml::Table> {
        v.get(k).and_then(toml::Value::as_table)
    }
    let mut out: Vec<&toml::Table> = KINDS.iter().filter_map(|k| table(m, k)).collect();
    for platform in table(m, "target").into_iter().flat_map(|t| t.values()) {
        if let Some(p) = platform.as_table() {
            out.extend(KINDS.iter().filter_map(|k| table(p, k)));
        }
    }
    out.extend(table(m, "workspace").and_then(|w| table(w, "dependencies")));
    out.extend(table(m, "replace"));
    out.extend(
        table(m, "patch")
            .into_iter()
            .flat_map(|t| t.values())
            .filter_map(toml::Value::as_table),
    );
    out
}

/// Refuses `path`, named by `key` in `manifest`, unless it resolves inside
/// `root` (`WorkspaceAboveCrate`, adversarial A6).
fn inside(root: &Path, manifest: &Path, dir: &Path, key: &str, path: &str) -> Result<(), Stop> {
    match fs::canonicalize(dir.join(path)) {
        Ok(resolved) if resolved.starts_with(root) => Ok(()),
        _ => Err(preflight_refused(
            "WorkspaceAboveCrate",
            root,
            manifest,
            &format!("names `{key} = \"{path}\"`, which is not inside the crate"),
        )),
    }
}

/// One manifest of the copy: no unstable cargo features, no proc macro, no build script, and no path
/// dependency resolving outside `root`.
fn manifest_preflight(manifest: &Path, root: &Path) -> Result<(), Stop> {
    let dir = manifest.parent().unwrap_or(root);
    let m = fs::read_to_string(manifest)
        .ok()
        .and_then(|t| t.parse::<toml::Table>().ok())
        .ok_or_else(|| {
            preflight_refused(
                "MalformedManifest",
                root,
                manifest,
                "is not a TOML manifest",
            )
        })?;
    if m.contains_key("cargo-features") {
        return Err(preflight_refused(
            "CargoFeaturesRefused",
            root,
            manifest,
            "names unstable cargo features, which a nightly cargo (Kani's) would take",
        ));
    }
    // A proc macro by flag, or by crate type, which cargo accepts with only
    // a warning (adversarial A1).
    let lib = m.get("lib").and_then(toml::Value::as_table);
    if lib.is_some_and(|l| {
        ["proc-macro", "proc_macro"]
            .iter()
            .any(|k| l.get(*k).and_then(toml::Value::as_bool) == Some(true))
            || ["crate-type", "crate_type"].iter().any(|k| {
                l.get(*k)
                    .and_then(toml::Value::as_array)
                    .is_some_and(|types| {
                        types.iter().any(|t| {
                            t.as_str().is_some_and(|t| {
                                t.replace('_', "-").eq_ignore_ascii_case("proc-macro")
                            })
                        })
                    })
            })
    }) {
        return Err(preflight_refused(
            "CrateHasProcMacro",
            root,
            manifest,
            "is a proc-macro crate, whose code cargo would run at build time; a board crate has none (RUL-04)",
        ));
    }
    // `[project]` is `[package]`'s old name, still read by editions before
    // 2024 (adversarial A2).
    for package in ["package", "project"]
        .iter()
        .filter_map(|k| m.get(*k).and_then(toml::Value::as_table))
    {
        if let Some(workspace) = package.get("workspace").and_then(toml::Value::as_str) {
            inside(root, manifest, dir, "package.workspace", workspace)?;
        }
        let script = match package.get("build") {
            Some(toml::Value::Boolean(false)) => None,
            Some(toml::Value::String(s)) => Some(dir.join(s)),
            Some(_) => Some(dir.join("build.rs")),
            None => Some(dir.join("build.rs")).filter(|b| fs::symlink_metadata(b).is_ok()),
        };
        if let Some(script) = script {
            return Err(preflight_refused(
                "CrateHasBuildScript",
                root,
                manifest,
                &format!(
                    "has a build script ({}), which cargo would run; a board crate has none (RUL-04)",
                    script.strip_prefix(root).unwrap_or(&script).display()
                ),
            ));
        }
    }
    let members = m
        .get("workspace")
        .and_then(toml::Value::as_table)
        .into_iter()
        .flat_map(|w| ["members", "default-members", "exclude"].map(|k| w.get(k)))
        .flatten()
        .filter_map(toml::Value::as_array)
        .flatten();
    for member in members {
        let path = member.as_str().unwrap_or("");
        if path.is_empty()
            || Path::new(path).is_absolute()
            || Path::new(path)
                .components()
                .any(|c| c == std::path::Component::ParentDir)
        {
            return Err(preflight_refused(
                "CrateHasDependency",
                root,
                manifest,
                &format!(
                    "names the workspace member `{path}`, which may be outside the crate; a board crate has no dependencies (RUL-04)"
                ),
            ));
        }
    }
    for table in dependency_tables(&m) {
        for (name, dep) in table {
            let Some(path) = dep.get("path").and_then(toml::Value::as_str) else {
                continue;
            };
            match fs::canonicalize(dir.join(path)) {
                Ok(resolved) if resolved.starts_with(root) => {}
                resolved => {
                    return Err(preflight_refused(
                        "CrateHasDependency",
                        root,
                        manifest,
                        &format!(
                            "names `{name}` at {path}, {}; a board crate has no dependencies (RUL-04)",
                            match resolved {
                                Ok(r) => format!("which is outside the crate ({})", r.display()),
                                Err(e) => format!("which cannot be resolved ({e})"),
                            }
                        ),
                    ));
                }
            }
        }
    }
    Ok(())
}

/// `AET-WO-1603` §1.2: what `build` and `prove` refuse by name before any
/// cargo invocation, each being code cargo or rustup would run, or a setting
/// they would take, before anything else judges the crate (FEEDBACK §3):
///
/// - in any manifest of `copy`: unstable `cargo-features`; a proc-macro
///   crate (by flag or crate type); a build script (`[package]` or its old
///   name `[project]`); a path dependency, workspace member or
///   `package.workspace` that may resolve outside the copy;
/// - in `copy`: a `.cargo/config` or `.cargo/config.toml` other than the
///   generated one, exactly; a `rust-toolchain` or `rust-toolchain.toml`;
/// - in every ancestor of `cwd` above the copy, up to `/`: any of those
///   files, or a `Cargo.toml`, which cargo would take as a workspace root.
///
/// A registry proc macro (`cortex-m-rt`'s) is never reached here: a board
/// crate's lockfiles name no registry package (`dependency_free`). The
/// checks after the build (`built_from_the_copy`) still run.
pub fn preflight(copy: &Path, cwd: &Path) -> Result<(), Stop> {
    let root = fs::canonicalize(copy)
        .map_err(|e| Stop::unreadable(format!("cannot resolve the copy: {e}")))?;
    let mut files = Vec::new();
    input::walk(&root, &root, &mut files)?;
    files.sort();
    for rel in &files {
        let file = &root.join(rel);
        let rel = Path::new(rel);
        let name = rel.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let in_dot_cargo = rel
            .parent()
            .and_then(Path::file_name)
            .is_some_and(|d| d == ".cargo");
        if name == "Cargo.toml" {
            manifest_preflight(file, &root)?;
        } else if in_dot_cargo && (name == "config" || name == "config.toml") {
            let generated = rel == Path::new(GENERATED_CONFIG)
                && fs::read_to_string(file).is_ok_and(|t| generated_config(&t));
            if !generated {
                return Err(preflight_refused(
                    "CargoConfigRefused",
                    &root,
                    file,
                    "is a Cargo configuration other than the one `generate` writes, which cargo would take",
                ));
            }
        } else if name == "rust-toolchain" || name == "rust-toolchain.toml" {
            return Err(preflight_refused(
                "ToolchainFileRefused",
                &root,
                file,
                "names a toolchain, which rustup would take",
            ));
        }
    }
    let cwd = fs::canonicalize(cwd)
        .map_err(|e| Stop::unreadable(format!("cannot resolve the copy: {e}")))?;
    for dir in cwd.ancestors().filter(|d| !d.starts_with(&root)) {
        for (rel, kind) in [
            (".cargo/config", "CargoConfigRefused"),
            (".cargo/config.toml", "CargoConfigRefused"),
            ("rust-toolchain", "ToolchainFileRefused"),
            ("rust-toolchain.toml", "ToolchainFileRefused"),
            ("Cargo.toml", "WorkspaceAboveCrate"),
        ] {
            let path = dir.join(rel);
            match fs::symlink_metadata(&path) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                found => {
                    return Err(preflight_refused(
                        kind,
                        &root,
                        &path,
                        &format!(
                            "is above the crate's copy, where cargo or rustup would read it{}",
                            found.err().map(|e| format!(" ({e})")).unwrap_or_default()
                        ),
                    ));
                }
            }
        }
    }
    Ok(())
}

/// What cargo's JSON messages say: whether the build finished and succeeded
/// (`build-finished`), every manifest a unit was built from, and every
/// executable.
struct Messages {
    finished: Option<bool>,
    manifests: Vec<PathBuf>,
    executables: Vec<PathBuf>,
    /// The package of each build script cargo ran.
    build_scripts: Vec<String>,
}

fn messages(stdout: &[u8]) -> Messages {
    let mut m = Messages {
        finished: None,
        manifests: Vec::new(),
        executables: Vec::new(),
        build_scripts: Vec::new(),
    };
    for line in String::from_utf8_lossy(stdout).lines() {
        let Ok(message) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        match message["reason"].as_str() {
            Some("build-finished") => m.finished = message["success"].as_bool(),
            Some("build-script-executed") => m
                .build_scripts
                .push(message["package_id"].as_str().unwrap_or("?").to_owned()),
            Some("compiler-artifact") => {
                if let Some(manifest) = message["manifest_path"].as_str() {
                    m.manifests.push(PathBuf::from(manifest));
                }
                if let Some(exe) = message["executable"].as_str() {
                    m.executables.push(PathBuf::from(exe));
                }
            }
            _ => {}
        }
    }
    m
}

/// The sources cargo's dep-info for `exe` lists (`<exe>.d`, written beside
/// it): every file any unit read, `#[path]` modules and `include_bytes!`
/// targets included, the toolchain's own excluded. A space inside a path is
/// written `\ `.
fn dep_info(target: &Path, exe: &Path) -> Result<Vec<PathBuf>, Stop> {
    let mut d = exe.as_os_str().to_owned();
    d.push(".d");
    let text = read_beneath(target, Path::new(&d), MAX_INPUT_BYTES)
        .and_then(|bytes| String::from_utf8(bytes).map_err(std::io::Error::other))
        .map_err(|e| {
            Stop::tool_error(
                "cargo",
                format!("cargo wrote no dep-info beside the ELF ({e})"),
            )
        })?;
    let Some((_, deps)) = text.lines().next().and_then(|l| l.split_once(": ")) else {
        return Err(Stop::tool_error(
            "cargo",
            "cargo's dep-info names no source".to_owned(),
        ));
    };
    let mut out = Vec::new();
    let mut current = String::new();
    let mut chars = deps.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&' ') => current.push(chars.next().unwrap_or(' ')),
            ' ' => {
                if !current.is_empty() {
                    out.push(PathBuf::from(std::mem::take(&mut current)));
                }
            }
            c => current.push(c),
        }
    }
    if !current.is_empty() {
        out.push(PathBuf::from(current));
    }
    Ok(out)
}

/// Every unit cargo built came from the copy, and read only the copy's
/// files, each path resolved (`..` and symlinks) before it is compared: a
/// path dependency outside the crate, a `[patch]` or `paths` override, a
/// `#[path]` module, an `include_bytes!` or a `[lib] path` outside it is code
/// the crate hash does not cover (`RUL-04`, adversarial B5). No build script
/// may run: a board crate has none, and one reads what dep-info never lists.
/// Linker inputs named in rustflags are not in dep-info; they can come only
/// from what the sandbox lets cargo read (FEEDBACK F12).
fn built_from_the_copy(m: &Messages, sources: &[PathBuf], copy: &Path) -> Result<(), Stop> {
    let refuse = |message: String| Err(Stop::refused("CrateHasDependency", message));
    // belt-and-suspenders: the pre-flight refuses every build script it can
    // read from a manifest (`AET-WO-1603` §1.2); this is cargo's own word
    // that one ran, for any form the static check does not model.
    if let Some(package) = m.build_scripts.first() {
        return refuse(format!(
            "cargo ran a build script of {package}; a board crate has none (RUL-04)"
        ));
    }
    let root = fs::canonicalize(copy)
        .map_err(|e| Stop::tool_error("cargo", format!("cannot resolve the copy: {e}")))?;
    for path in m.manifests.iter().chain(sources) {
        match fs::canonicalize(path) {
            Ok(resolved) if resolved.starts_with(&root) => {}
            Ok(resolved) => {
                return refuse(format!(
                    "cargo built from {}, which is outside the crate; a board crate has no dependencies (RUL-04)",
                    resolved.display()
                ));
            }
            Err(e) => {
                return refuse(format!(
                    "cargo built from {}, which cannot be resolved ({e})",
                    path.display()
                ));
            }
        }
    }
    Ok(())
}

/// The build's outcome from its two witnesses: `Some(true)` built,
/// `Some(false)` the crate failed to build, `None` neither (`ToolError`).
fn classify(code: i32, finished: Option<bool>) -> Option<bool> {
    match (code, finished) {
        (0, Some(true)) => Some(true),
        (101, Some(false)) => Some(false),
        _ => None,
    }
}

/// Reads a file cargo wrote under `target`, at most `cap` bytes and one
/// more. As root, `target` belongs to the tool uid (`AET-WO-1601` §1.2), and
/// root must not read through a path that uid chose: the file is resolved
/// beneath `target` alone, with no `..`, no symlink at any component and no
/// magic link, and must be a regular file.
pub(crate) fn read_beneath(target: &Path, file: &Path, cap: u64) -> std::io::Result<Vec<u8>> {
    use rustix::fs::{CWD, Mode, OFlags, ResolveFlags, openat, openat2};
    let rel = file
        .strip_prefix(target)
        .map_err(|_| std::io::Error::other("not in the target directory"))?;
    let dir = openat(
        CWD,
        target,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )?;
    let fd = openat2(
        &dir,
        rel,
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
        Mode::empty(),
        ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_MAGICLINKS,
    )?;
    let file = fs::File::from(fd);
    if !file.metadata()?.is_file() {
        return Err(std::io::Error::other("not a regular file"));
    }
    let mut bytes = Vec::new();
    file.take(cap + 1).read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// More than any `.rustc_info.json` cargo writes (about 4 KiB, measured).
const RUSTC_INFO_CAP: u64 = 1 << 20;

/// The compiler cargo ran (`AET-WO-1606`): the one `-vV` answer in the
/// `.rustc_info.json` cargo writes into its target directory when it asks
/// its own compiler. The target is this run's, fresh, so the record is this
/// run's. A second `rustc -vV` is not a witness: a compiler cargo was told to
/// use, by configuration the CLI does not see, can differ from the one that
/// probe resolves (measured, `spike/1606` P4). No record, or one that does
/// not read so, is refused; nothing is asked twice.
fn rustc_ran(target: &Path) -> Result<verdict::RustcReport, Stop> {
    let unread = |why: String| {
        Stop::tool_error(
            "cargo",
            format!("cargo's record of the compiler it ran, {why}"),
        )
    };
    let bytes = read_beneath(target, &target.join(".rustc_info.json"), RUSTC_INFO_CAP)
        .map_err(|e| unread(format!("`.rustc_info.json`, cannot be read: {e}")))?;
    if bytes.len() as u64 > RUSTC_INFO_CAP {
        return Err(unread(format!("is over {RUSTC_INFO_CAP} bytes")));
    }
    rustc_info(&bytes).map_err(unread)
}

/// The release and commit of the one successful `-vV` answer in a
/// `.rustc_info.json`'s `outputs`.
fn rustc_info(bytes: &[u8]) -> Result<verdict::RustcReport, String> {
    let v: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|e| format!("is not JSON: {e}"))?;
    let outputs = v
        .get("outputs")
        .and_then(serde_json::Value::as_object)
        .ok_or("has no `outputs`")?;
    let answers: Vec<&str> = outputs
        .values()
        .filter(|o| o.get("success") == Some(&serde_json::Value::Bool(true)))
        .filter_map(|o| o.get("stdout").and_then(serde_json::Value::as_str))
        .filter(|out| out.starts_with("rustc ") && out.lines().any(|l| l.starts_with("release: ")))
        .collect();
    let [answer] = answers.as_slice() else {
        return Err(format!("holds {} -vV answers, not one", answers.len()));
    };
    let field = |key: &str| {
        let values: Vec<&str> = answer.lines().filter_map(|l| l.strip_prefix(key)).collect();
        match values.as_slice() {
            [one] if !one.is_empty() && !one.contains(char::is_whitespace) => Ok((*one).to_owned()),
            _ => Err(format!(
                "names no single `{key}` in `{}`",
                answer.escape_debug()
            )),
        }
    };
    Ok(verdict::RustcReport {
        release: field("release: ")?,
        commit_hash: field("commit-hash: ")?,
    })
}

/// The one executable cargo reports, which must be a regular file beneath
/// `target`, and its bytes.
fn artifact(m: &Messages, target: &Path) -> Result<(PathBuf, Vec<u8>), Stop> {
    match m.executables.as_slice() {
        [one] => match read_beneath(target, one, MAX_INPUT_BYTES) {
            Ok(bytes) => Ok((one.clone(), bytes)),
            Err(e) => Err(Stop::tool_error(
                "cargo",
                format!(
                    "cargo reported the executable {}, which is not a regular file beneath its target directory: {e}",
                    one.display()
                ),
            )),
        },
        many => Err(Stop::tool_error(
            "cargo",
            format!(
                "cargo exited 0 but reported {} executables, not one",
                many.len()
            ),
        )),
    }
}

/// Writes the built ELF's bytes to `out`, which must not exist, and returns
/// their sha256.
fn deliver(bytes: &[u8], out: &Path) -> Result<String, Stop> {
    if bytes.len() as u64 > MAX_INPUT_BYTES {
        return Err(Stop::tool_error(
            "cargo",
            format!("the built ELF exceeds {MAX_INPUT_BYTES} bytes"),
        ));
    }
    // Never a file that exists, never through a symlink.
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o644)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits() as i32)
        .open(out)
        .and_then(|mut f| f.write_all(bytes))
        .map_err(|e| unwritable(out, &e.to_string()))?;
    Ok(input::hex(<sha2::Sha256 as sha2::Digest>::digest(bytes)))
}

fn unwritable(out: &Path, why: &str) -> Stop {
    Stop::refused(
        "UnwritableOutput",
        format!("cannot write the ELF to {}: {why}", out.display()),
    )
}

/// The cargo `build` runs, with the variables and read grants it runs under:
/// one definition, which `doctor`'s version probe shares (`AET-WO-1604` §1.1).
pub struct Toolchain {
    pub cargo: run::Tool,
    pub env: Vec<(&'static str, OsString)>,
    pub read_only: Vec<PathBuf>,
}

/// Finds cargo and the variables `build` needs, `target` its target directory.
pub fn toolchain(target: &Path) -> Result<Toolchain, Stop> {
    let cargo = run::Tool::find("cargo")?;
    let rustup_home = run::required_var("RUSTUP_HOME", true)?;
    let path_var = run::required_var("PATH", false)?;
    let mut env = vec![
        ("RUSTUP_HOME", rustup_home.clone()),
        ("PATH", path_var),
        ("CARGO_TARGET_DIR", target.to_path_buf().into_os_string()),
    ];
    if let Some(toolchain) = std::env::var_os("RUSTUP_TOOLCHAIN").filter(|v| !v.is_empty()) {
        env.push(("RUSTUP_TOOLCHAIN", toolchain));
    }
    let mut read_only = cargo.dirs();
    read_only.push(PathBuf::from(&rustup_home));
    Ok(Toolchain {
        cargo,
        env,
        read_only,
    })
}

/// `aethelgard build --crate <dir> --out <file>`.
pub fn build(crate_dir: &Path, out: &Path) -> Result<verdict::Verdict, Stop> {
    input::dir_check(crate_dir)?;
    if fs::symlink_metadata(out).is_ok() {
        return Err(unwritable(out, "it exists"));
    }
    // The copy is checked before any tool is looked for, so a crate with a
    // dependency is refused whatever is installed.
    let scratch = crate::Scratch::new()?;
    let input = input::crate_dir(crate_dir, &scratch.tool.join("crate"))?;
    dependency_free(&input.copy)?;
    let firmware = input.copy.join("firmware");
    preflight(&input.copy, &firmware)?;
    let target = scratch.tool.join("target");
    let Toolchain {
        cargo,
        env,
        read_only,
    } = toolchain(&target)?;
    let invocation = |args: Vec<OsString>, status: &str| run::Invocation {
        tool: &cargo,
        args,
        env: env.clone(),
        workdir: &scratch.tool,
        cwd: firmware.clone(),
        status: scratch.root.join(status),
        read_only: read_only.clone(),
        // Cargo starts its own children with stdin from /dev/null, which
        // every tool may read and write (`run::confine`).
        read_write: Vec::new(),
        writable: Vec::new(),
    };
    let version = crate::version(invocation(run::args(["--version"]), "status-version"))?;
    let ran = invocation(cargo_args(), "status-run").run()?;
    let code = ran.code("cargo")?;
    // Two witnesses: cargo's exit code and its `build-finished` message. Exit
    // 101 is every cargo failure, a configuration it cannot load included, so
    // only 101 with a build that finished unsuccessfully is the crate's fault.
    let m = messages(&ran.stdout);
    let (findings, elf) = match classify(code, m.finished) {
        Some(true) => {
            let (elf, bytes) = artifact(&m, &target)?;
            built_from_the_copy(&m, &dep_info(&target, &elf)?, &input.copy)?;
            (Vec::new(), Some(bytes))
        }
        Some(false) => {
            let line = said::first_error(&String::from_utf8_lossy(&ran.stderr), Style::Cargo)
                .unwrap_or_else(|| "the crate did not build".to_owned());
            (vec![Finding::plain("build_failed", line)], None)
        }
        None => {
            return Err(Stop::tool_error(
                "cargo",
                format!(
                    "cargo exited {code} with build-finished {:?}, which is neither a build nor a failed one{}",
                    m.finished,
                    said::suffix(&ran.text(), Style::Cargo)
                ),
            ));
        }
    };
    // A build that finished, passed or failed, asked its compiler first.
    let rustc = rustc_ran(&target)?;
    let mut v = verdict::Verdict::new(
        "build",
        &input,
        &cargo,
        version,
        code,
        ran.sandbox,
        findings,
    );
    v.tool.rustc = Some(rustc);
    if let Some(built) = elf {
        let sha256 = deliver(&built, out)?;
        let path = fs::canonicalize(out).unwrap_or_else(|_| out.to_path_buf());
        v.elf = Some(verdict::InputReport {
            path: path.display().to_string(),
            sha256,
        });
    }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `AET-WO-1606`: the compiler is the one `-vV` answer cargo recorded,
    /// read whole, and anything else is refused rather than asked again.
    #[test]
    fn the_rustc_is_the_one_vv_answer_cargo_recorded() {
        let vv = "rustc 1.99.1 (58cf8f9c3 2026-10-13)\nbinary: rustc\ncommit-hash: 58cf8f9c35b355199727627d07ae34a4e2846d67\ncommit-date: 2026-10-13\nhost: x86_64-unknown-linux-gnu\nrelease: 1.99.1\nLLVM version: 23.1.1\n";
        let print = "___\nlib___.rlib\n/opt/rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu\n";
        let entry = |stdout: &str, success: bool| serde_json::json!({"success": success, "status": "", "code": 0, "stdout": stdout, "stderr": ""});
        let info = |entries: Vec<serde_json::Value>| {
            let outputs: serde_json::Map<String, serde_json::Value> = entries
                .into_iter()
                .enumerate()
                .map(|(i, e)| (i.to_string(), e))
                .collect();
            serde_json::json!({"rustc_fingerprint": 1, "outputs": outputs}).to_string()
        };
        assert_eq!(
            rustc_info(info(vec![entry(print, true), entry(vv, true)]).as_bytes()),
            Ok(verdict::RustcReport {
                release: "1.99.1".to_owned(),
                commit_hash: "58cf8f9c35b355199727627d07ae34a4e2846d67".to_owned(),
            })
        );
        let refused = [
            "not json".to_owned(),
            r#"{"rustc_fingerprint":1}"#.to_owned(),
            info(vec![entry(print, true)]),
            info(vec![entry(vv, false)]),
            info(vec![
                entry(vv, true),
                entry(&vv.replace("1.99.1", "1.98.0"), true),
            ]),
            info(vec![entry(&vv.replace("commit-hash: ", "commit: "), true)]),
            info(vec![entry(
                &vv.replace("release: 1.99.1", "release: "),
                true,
            )]),
            info(vec![entry(&format!("{vv}release: 1.98.0\n"), true)]),
        ];
        for r in refused {
            assert!(rustc_info(r.as_bytes()).is_err(), "accepted: {r}");
        }
    }

    /// Adversarial B5: a unit built from a manifest outside the copy, a
    /// source read from outside it (spelled absolute or through `..`), and a
    /// build script are each refused, whatever the lockfile says.
    #[test]
    fn a_unit_or_source_from_outside_the_copy_and_a_build_script_are_refused() {
        let base = std::env::temp_dir().join(format!("aet-3301-outside-{}", std::process::id()));
        let copy = base.join("crate");
        fs::create_dir_all(copy.join("src")).unwrap();
        fs::create_dir_all(base.join("evil")).unwrap();
        for f in ["Cargo.toml", "src/lib.rs"] {
            fs::write(copy.join(f), "").unwrap();
        }
        fs::write(base.join("evil/inject.rs"), "").unwrap();
        let built = format!(
            "{{\"reason\":\"compiler-artifact\",\"manifest_path\":\"{}\",\"executable\":null}}\n{{\"reason\":\"build-finished\",\"success\":true}}\n",
            copy.join("Cargo.toml").display()
        );
        let m = messages(built.as_bytes());
        assert_eq!(m.finished, Some(true));
        let inside = [copy.join("src/lib.rs")];
        assert!(built_from_the_copy(&m, &inside, &copy).is_ok());
        for outside in [
            base.join("evil/inject.rs"),
            copy.join("src/../../evil/inject.rs"),
        ] {
            let read = [inside[0].clone(), outside.clone()];
            let e = built_from_the_copy(&m, &read, &copy).unwrap_err();
            assert_eq!(e.kind, "CrateHasDependency", "{}", outside.display());
            assert!(e.message.contains("evil/inject.rs"), "{}", e.message);
        }
        let other = built.replace(
            &copy.join("Cargo.toml").display().to_string(),
            &base.join("evil/inject.rs").display().to_string(),
        );
        let e = built_from_the_copy(&messages(other.as_bytes()), &inside, &copy).unwrap_err();
        assert_eq!(e.kind, "CrateHasDependency");
        let script = format!(
            "{built}{{\"reason\":\"build-script-executed\",\"package_id\":\"path+file:///x#evil@0.0.0\"}}\n"
        );
        let e = built_from_the_copy(&messages(script.as_bytes()), &inside, &copy).unwrap_err();
        assert!(e.message.contains("build script"), "{}", e.message);
        fs::remove_dir_all(&base).unwrap();
    }

    /// Adversarial B7 and mutants M21, M22: only both witnesses agreeing is a
    /// build or a failed one.
    #[test]
    fn only_both_witnesses_agreeing_is_a_build_or_a_failure() {
        assert_eq!(classify(0, Some(true)), Some(true));
        assert_eq!(classify(101, Some(false)), Some(false));
        for (code, finished) in [
            (0, None),
            (0, Some(false)),
            (101, None),
            (101, Some(true)),
            (1, Some(false)),
        ] {
            assert_eq!(classify(code, finished), None, "{code} {finished:?}");
        }
    }

    /// Adversarial B7: no `build-finished` (cargo could not load its
    /// configuration) is not a finished build of either kind.
    #[test]
    fn build_finished_is_read_and_its_absence_is_none() {
        assert_eq!(
            messages(b"{\"reason\":\"build-finished\",\"success\":false}\n").finished,
            Some(false)
        );
        assert_eq!(messages(b"").finished, None);
        assert_eq!(
            messages(b"error: could not load Cargo configuration\n").finished,
            None
        );
    }

    /// As root, `target` is the tool uid's: a link or a `..` it planted is
    /// never followed (`AET-WO-1601` §1.2).
    #[test]
    fn a_file_is_read_beneath_target_only() {
        use std::os::unix::fs::symlink;
        let base = std::env::temp_dir().join(format!("aet-1601-beneath-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let target = base.join("target");
        fs::create_dir_all(target.join("release")).unwrap();
        fs::write(target.join("release/fw"), b"elf").unwrap();
        fs::write(base.join("secret"), b"not cargo's").unwrap();
        symlink(base.join("secret"), target.join("release/linked")).unwrap();
        symlink(target.join("release"), target.join("dirlink")).unwrap();
        let read = |p: &str| read_beneath(&target, &target.join(p), 16);
        assert_eq!(read("release/fw").unwrap(), b"elf");
        assert!(read("release/linked").is_err(), "a final symlink");
        assert!(read("dirlink/fw").is_err(), "a symlinked directory");
        assert!(
            read("release/../../secret").is_err(),
            "a `..` out of target"
        );
        assert!(read("release").is_err(), "a directory");
        assert!(read_beneath(&target, &base.join("secret"), 16).is_err());
        fs::remove_dir_all(&base).unwrap();
    }

    /// Cargo's dep-info, as measured: the output, then every source, with a
    /// space in a path escaped.
    #[test]
    fn dep_info_lists_every_source() {
        let dir = std::env::temp_dir().join(format!("aet-3301-depinfo-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("fw");
        fs::write(
            dir.join("fw.d"),
            "/t/fw: /x/inject.rs /s/crate/firmware/src/main.rs /s/my\\ dir/lib.rs\n\n/x/inject.rs:\n",
        )
        .unwrap();
        assert_eq!(
            dep_info(&dir, &exe).unwrap(),
            [
                PathBuf::from("/x/inject.rs"),
                PathBuf::from("/s/crate/firmware/src/main.rs"),
                PathBuf::from("/s/my dir/lib.rs"),
            ]
        );
        fs::remove_file(dir.join("fw.d")).unwrap();
        assert_eq!(dep_info(&dir, &exe).unwrap_err().kind, "ToolError");
        fs::remove_dir_all(&dir).unwrap();
    }
}
