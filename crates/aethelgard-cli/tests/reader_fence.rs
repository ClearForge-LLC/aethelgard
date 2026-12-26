//! `AET-WO-4419`: every file a tool could reach is read through `run::tool_file`, resolved
//! beneath the directory the CLI made for the tool, never through a link, never blocking, and to
//! a cap. This guard pins every other direct open or read in `aethelgard-cli`'s code (test
//! modules aside) to its role: a new one fails here until it goes through the reader or is
//! listed with the reason it reads no tool's file. A listed line no longer in the code fails too,
//! so the list stays the inventory (`spike/4419/STOP.md` §2).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// What opens or reads a file or a directory.
const OPENS: &[&str] = &[
    "fs::read(",
    "fs::read_to_string(",
    "File::open(",
    "OpenOptions::new()",
    "read_dir(",
    "openat(",
    "openat2(",
    // `rustix::fs::open` (change review: a spelling the list first missed).
    "fs::open(",
];

/// The role of each direct open or read, by file and trimmed line. A tool reaches none of
/// these files, or (for the last group) the path is one a tool named and the open is checked.
const ROLES: &[(&str, &str, &str)] = &[
    // The one reader.
    ("run.rs", "let at = openat(", "the reader: its directory"),
    (
        "run.rs",
        "let fd = openat2(",
        "the reader: beneath the directory",
    ),
    (
        "run.rs",
        "let fd = openat2(",
        "hand-over: a writable file, beneath, no link, to chmod",
    ),
    // The binder (AET-WO-4420): what binds a tool, read before that tool runs, so through no `run::tool_file`.
    (
        "run.rs",
        "let file = File::open(path).map_err(|e| format!(\"{path}: {e}\"))?;",
        "the binder: each file of a tool's set, hashed before the tool runs; the image's, not one a tool writes",
    ),
    (
        "run.rs",
        "File::open(path)?.take(cap + 1).read_to_string(&mut text)?;",
        "the binder: the image's /TOOLS-MANIFEST, a fixed path, read before any tool runs",
    ),
    // The sandbox's own bookkeeping, the reaper's status and /proc.
    (
        "run.rs",
        "fs::read_to_string(\"/proc/self/uid_map\").is_ok_and(|map| identity_map(&map))",
        "/proc",
    ),
    (
        "run.rs",
        "let Ok(entries) = fs::read_dir(&d) else {",
        "a TMPDIR's ancestry, before any tool",
    ),
    (
        "run.rs",
        "let status = fs::read_to_string(&self.status).unwrap_or_default();",
        "the status file, in scratch.root, which no tool can write",
    ),
    (
        "run.rs",
        "let dir = openat(",
        "hand-over: a directory, no content",
    ),
    (
        "run.rs",
        "let dir = openat(",
        "hand-over: a directory, no content",
    ),
    (
        "run.rs",
        "let fd = openat(",
        "add_only: a directory, no content",
    ),
    (
        "run.rs",
        "let fd = openat(",
        "seal: an entry, by type, no content",
    ),
    (
        "run.rs",
        "for entry in fs::read_dir(&d).into_iter().flatten().flatten() {",
        "at_the_cap: metadata only",
    ),
    (
        "run.rs",
        "let appended = fs::OpenOptions::new()",
        "a write to the status file",
    ),
    (
        "run.rs",
        "let appended = fs::OpenOptions::new()",
        "a write to the status file",
    ),
    (
        "run.rs",
        "for entry in fs::read_dir(\"/proc\").into_iter().flatten().flatten() {",
        "/proc",
    ),
    (
        "run.rs",
        "let stat = fs::read_to_string(format!(\"/proc/{pid}/stat\")).ok()?;",
        "/proc",
    ),
    (
        "run.rs",
        ".filter_map(|pid| fs::read_to_string(format!(\"/proc/{pid}/status\")).ok())",
        "/proc",
    ),
    (
        "run.rs",
        "for entry in fs::read_dir(\"/proc/self/fd\").map_err(|e| unreadable(\"/proc/self/fd\", e))? {",
        "/proc",
    ),
    (
        "run.rs",
        "let info = match fs::read_to_string(format!(\"/proc/self/fdinfo/{fd}\")) {",
        "/proc",
    ),
    (
        "run.rs",
        "let status = fs::read_to_string(\"/proc/thread-self/status\")",
        "/proc",
    ),
    (
        "verify.rs",
        "for e in std::fs::read_dir(\"/proc\").into_iter().flatten().flatten() {",
        "/proc",
    ),
    (
        "verify.rs",
        "let Ok(stat) = std::fs::read_to_string(e.path().join(\"stat\")) else {",
        "/proc",
    ),
    (
        "verify.rs",
        "let cmdline = std::fs::read(e.path().join(\"cmdline\")).unwrap_or_default();",
        "/proc",
    ),
    // The caller's inputs, and the copies the CLI made of them before any tool ran.
    (
        "input.rs",
        "let src = File::open(from).map_err(unreadable)?;",
        "an input",
    ),
    (
        "input.rs",
        "let entries = fs::read_dir(dir)",
        "an input crate",
    ),
    (
        "main.rs",
        "File::open(path).and_then(|f| f.take(MAX_INPUT_BYTES + 1).read_to_end(&mut input))",
        "an input",
    ),
    (
        "renode/foreign.rs",
        "let file = std::fs::File::open(&original).map_err(unreadable)?;",
        "an input",
    ),
    ("fill.rs", "fs::read(path)", "an input"),
    (
        "tree.rs",
        "for entry in fs::read_dir(&path).map_err(|e| unreadable(&path, e))? {",
        "the caller's --against directory",
    ),
    (
        "tree.rs",
        "let opened = fs::OpenOptions::new()",
        "tree::regular: the caller's --against or committed package",
    ),
    (
        "tviburi.rs",
        "let file = std::fs::File::open(path).map_err(|e| format!(\"{}: {e}\", path.display()))?;",
        "the installed Tviburi release",
    ),
    (
        "tviburi.rs",
        "for entry in std::fs::read_dir(&model).map_err(|e| format!(\"{}: {e}\", model.display()))? {",
        "the installed Tviburi release",
    ),
    (
        "verify.rs",
        "Ok(_) => match std::fs::read_dir(dir).map(|mut d| d.next()) {",
        "the caller's --out, empty or absent",
    ),
    (
        "verify.rs",
        "let have = std::fs::read(f).ok().map(|b| tree::sha256(&b));",
        "verify's own scratch, which gates copy and never write",
    ),
    (
        "firmware.rs",
        "let text = fs::read_to_string(copy.join(lock)).map_err(|e| {",
        "pre-flight, before cargo runs",
    ),
    (
        "firmware.rs",
        "let m = fs::read_to_string(manifest)",
        "pre-flight, before cargo runs",
    ),
    (
        "firmware.rs",
        "&& fs::read_to_string(file).is_ok_and(|t| generated_config(&t));",
        "pre-flight, before cargo runs",
    ),
    (
        "kicad.rs",
        "let text = std::fs::read(copy)",
        "pre-flight, before kicad-cli runs",
    ),
    (
        "kicad.rs",
        "let bytes = std::fs::read(path).map_err(|e| scratch_error(path, e))?;",
        "pre-flight, before kicad-cli runs",
    ),
    (
        "main.rs",
        "let text = fs::read(&board.copy)",
        "a copy in scratch.root, which no tool can write",
    ),
    (
        "main.rs",
        "let copied = fs::read(&platform.copy)",
        "pre-flight, in ready, before any tool",
    ),
    (
        "main.rs",
        "let bytes = fs::read(&firmware.copy)",
        "pre-flight, in ready, before any tool",
    ),
    (
        "main.rs",
        "same_overlay(&fs::read(&path).map_err(written)?, bound)?;",
        "written and read back before any tool",
    ),
    (
        "main.rs",
        "let bytes = fs::read(platform)",
        "pre-flight, before any tool",
    ),
    (
        "main.rs",
        "let back = fs::read(&path).map_err(written)?;",
        "written and read back before any tool",
    ),
    // A listing of a tool's directory: each entry it finds is read through the reader.
    (
        "main.rs",
        "let entries = match fs::read_dir(dir) {",
        "read_capture: a listing; each entry through run::tool_file",
    ),
    (
        "campaign.rs",
        "let file = rustix::fs::open(&resolved, flags, Mode::empty())",
        "a scenario's base, the caller's input",
    ),
    // Writes, never reads.
    (
        "tree.rs",
        "let root = rustix::fs::open(",
        "the caller's --out directory, to write into",
    ),
    (
        "fill.rs",
        "fs::OpenOptions::new()",
        "a write: create_new, NOFOLLOW",
    ),
    (
        "firmware.rs",
        "fs::OpenOptions::new()",
        "a write: create_new",
    ),
    ("hwdef.rs", "fs::OpenOptions::new()", "a write"),
    ("init.rs", "let written = fs::OpenOptions::new()", "a write"),
    (
        "main.rs",
        "let opened = fs::OpenOptions::new()",
        "a write: NOFOLLOW, NONBLOCK",
    ),
    (
        "tree.rs",
        "let fd = rustix::fs::openat(",
        "a directory it made, to write into",
    ),
    (
        "tree.rs",
        "let fd = rustix::fs::openat(",
        "a directory it made, to write into",
    ),
    // A path a tool named (N6, Q5 (a)): opened without blocking, a regular file checked on the
    // handle, read to a cap.
    (
        "analog.rs",
        "let file = fs::OpenOptions::new()",
        "the library the bridge names: NONBLOCK, is_file",
    ),
    (
        "campaign.rs",
        "for entry in fs::read_dir(dir).map_err(|e| format!(\"{}: {e}\", dir.display()))? {",
        "the sysroot rustc names: a listing",
    ),
    (
        "campaign.rs",
        "let mut f = fs::OpenOptions::new()",
        "the sysroot rustc names: NONBLOCK, is_file",
    ),
];

/// Each `.rs` file under `dir`, relative to `root`.
fn sources(root: &Path, dir: &Path, out: &mut Vec<String>) {
    for e in fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            sources(root, &p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p.strip_prefix(root).unwrap().to_str().unwrap().to_owned());
        }
    }
}

/// The trimmed lines of `text` outside its test code: a `#[cfg(test)]` at the start of a line
/// opens test code, and the next line that is `}` alone closes it.
fn code_lines(text: &str) -> Vec<(usize, &str)> {
    let mut test = false;
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        if line.starts_with("#[cfg(test)]") {
            test = true;
        } else if test && line == "}" {
            test = false;
        } else if !test {
            out.push((n + 1, line.trim()));
        }
    }
    out
}

#[test]
fn every_direct_read_has_a_role() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&src, &src, &mut files);
    files.sort();
    let mut found: BTreeMap<(String, String), Vec<usize>> = BTreeMap::new();
    for f in &files {
        let text = fs::read_to_string(src.join(f)).unwrap();
        for (n, line) in code_lines(&text) {
            if OPENS.iter().any(|o| line.contains(o)) && !line.starts_with("//") {
                found
                    .entry((f.clone(), line.to_owned()))
                    .or_default()
                    .push(n);
            }
        }
    }
    // Each listed line once per occurrence: a second copy of a listed line is a new read.
    let mut listed: BTreeMap<(String, String), usize> = BTreeMap::new();
    for (f, l, _) in ROLES {
        *listed
            .entry(((*f).to_owned(), (*l).to_owned()))
            .or_default() += 1;
    }
    let new: Vec<String> = found
        .iter()
        .filter(|(k, at)| listed.get(*k).copied().unwrap_or(0) < at.len())
        .map(|((f, l), at)| format!("src/{f}:{at:?}: {l}"))
        .collect();
    assert!(
        new.is_empty(),
        "a direct read with no role: read a tool's file through run::tool_file, or list the line in ROLES with why no tool reaches it:\n{}",
        new.join("\n")
    );
    let stale: Vec<String> = listed
        .iter()
        .filter(|(k, n)| found.get(*k).map_or(0, Vec::len) < **n)
        .map(|((f, l), _)| format!("src/{f}: {l}"))
        .collect();
    assert!(stale.is_empty(), "listed but gone:\n{}", stale.join("\n"));
}

/// The fence's own scan: a plant in test code is not counted; one in code is.
#[test]
fn the_scan_skips_test_code_only() {
    let text =
        "fn a() {\n    fs::read(x)\n}\n#[cfg(test)]\nmod tests {\n    fs::read(y)\n}\nfn b() {}\n";
    let lines: Vec<&str> = code_lines(text).into_iter().map(|(_, l)| l).collect();
    assert!(lines.contains(&"fs::read(x)"));
    assert!(!lines.contains(&"fs::read(y)"));
    assert!(lines.contains(&"fn b() {}"));
}
