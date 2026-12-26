//! `check fill` (`AET-WO-4423` A3b, ruled 2026-12-17T15:30Z and 17:31Z (a)):
//! KiCad's fill of the board, under the board's own rules, measured exactly
//! and judged against the expectation file.
//!
//! The board is copied and prepared exactly as `check drc` prepares it
//! (`kicad::prepare`: the board's rules refused or replaced, the
//! specification's written beside it), so the fill measured is the copper DRC
//! judges and `fab` plots. `kicad-cli pcb drc --refill-zones --save-board`
//! then runs twice on that copy, in the gate's own scratch directory:
//!
//! - **always**, the board as emitted (every fill zone removing its islands):
//!   the DRC witness, judged as `check drc` judges it;
//! - **never**, each top-level fill zone keeping its islands
//!   (`aethelgard_eda::fill::never`): its `isolated_copper` warnings are the
//!   islands kept on purpose, so its findings are not judged, but its report
//!   and exit code must still agree.
//!
//! Each re-save is read for its fill alone (`aethelgard_eda::saved`) and
//! refused unless its zones are the emitted board's. With `--expect` or
//! `--rows`, the board is also read as `extract` reads it (its keep-outs held
//! to the ones its sense branches derive), so the rows carry its `sense` rows
//! (`AET-WO-4424` F7). `--expect` judges the measured facts
//! (`aethelgard_eda::fill::judge`); `--rows` writes the measured rows. That
//! is how `ci/expect/s03-bound-fill.tsv`'s `a3` block is written.
//!
//! `--base-rows` writes its `base` block (`AET-WO-4427`, ruled
//! 2026-12-25T20:10Z and 2026-12-26T07:35Z). The board is handed in as emitted
//! and read as `extract` reads it, so a board already stripped is refused
//! before any tool runs. This gate then strips, from its own prepared copy
//! alone, exactly the keep-outs the derived sense pins name
//! (`aethelgard_eda::fill::strip`), and fills that copy both ways too. The
//! base is the reference the keep-outs are judged against. Its rows carry no
//! `sense` row, its DRC findings are not judged, and the stripped copy never
//! leaves the scratch directory.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use rustix::fs::OFlags;

use aethelgard_eda::{fill, saved};

use crate::kicad::{self, Check};
use crate::run::{self, Stop};
use crate::verdict::{self, FillRecord, InputReport};
use crate::{EXIT_UNREADABLE, Scratch, input, read_spec, undeclared, version};

/// Why the never run's findings are not judged, in the verdict.
const NEVER_RUN: &str = "its isolated_copper warnings are the islands kept on purpose: report and exit code checked, findings not judged";

fn unreadable(kind: &'static str) -> impl Fn(String) -> Stop {
    move |message| Stop::refused(kind, message)
}

/// A file this gate reads whole, bounded as every input is.
fn text(path: &Path, kind: &'static str) -> Result<String, Stop> {
    let size = fs::metadata(path).map(|m| m.len()).unwrap_or(u64::MAX);
    if size > input::MAX_INPUT_BYTES {
        return Err(unreadable(kind)(format!(
            "{} is larger than {} bytes",
            path.display(),
            input::MAX_INPUT_BYTES
        )));
    }
    fs::read(path)
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .ok_or_else(|| unreadable(kind)(format!("{} is not readable UTF-8", path.display())))
}

pub fn check(
    board: &Path,
    spec: &Path,
    expect: Option<&Path>,
    rows_out: Option<&Path>,
    base_out: Option<&Path>,
) -> Result<verdict::Verdict, Stop> {
    let original = input::file_check(board)?;
    let (spec, sha256) = read_spec(Some(spec)).map_err(|(refusal, code)| Stop {
        code,
        kind: refusal.error.kind,
        id: refusal.error.id,
        message: refusal.error.message,
    })?;
    let stack = aethelgard_eda::stack::Stack::of(&spec).map_err(undeclared)?;
    let rules = aethelgard_eda::rules::Rules::from_stack(&stack);
    let expected = match expect {
        Some(path) => {
            let file = input::file_check(path)?;
            let body = text(&file, "ExpectUnreadable")?;
            let by = fill::expect(&body).map_err(unreadable("ExpectUnreadable"))?;
            let board = |b: &str| {
                by.get(b).cloned().ok_or_else(|| {
                    unreadable("ExpectUnreadable")(format!(
                        "{} states no `{b}` board",
                        file.display()
                    ))
                })
            };
            let report = InputReport {
                path: file.display().to_string(),
                sha256: input::hex(<sha2::Sha256 as sha2::Digest>::digest(body.as_bytes())),
            };
            Some((board("a3")?, board("base")?, report))
        }
        None => None,
    };
    // Prepared as `check drc` prepares it, before any tool is looked for: the
    // hashed copy in `always/`, the never copy beside its own project files in
    // `never/` (one stem each, so each run reads its own rules), and with
    // `--base-rows` the stripped copy's two in `base-always/` and `base-never/`.
    let scratch = Scratch::new()?;
    let mut runs = vec!["always", "never"];
    if base_out.is_some() {
        runs.extend(["base-always", "base-never"]);
    }
    let dirs: Vec<PathBuf> = runs.iter().map(|r| scratch.tool.join(r)).collect();
    let copies: Vec<PathBuf> = dirs
        .iter()
        .map(|d| d.join(Check::Drc.copy_name()))
        .collect();
    for d in &dirs {
        fs::create_dir(d).map_err(|e| {
            Stop::tool_error("aethelgard", format!("cannot create {}: {e}", d.display()))
        })?;
    }
    let input = input::file(&original, &copies[0])?;
    let tree = kicad::prepare(Check::Drc, &input.copy, &dirs[0], &rules)?
        .ok_or_else(|| Stop::tool_error("aethelgard", "the DRC copy was not read".to_owned()))?;
    aethelgard_eda::route::declared(&tree, &stack).map_err(|d| Stop::refused(d.kind, d.message))?;
    let zones = fill::zones(&tree).map_err(unreadable("BoardUnreadable"))?;
    let senses = if expected.is_some() || rows_out.is_some() || base_out.is_some() {
        let read = aethelgard_eda::extract::read_tree(&tree, &stack).map_err(|r| Stop {
            code: EXIT_UNREADABLE,
            kind: r.kind,
            id: r.id,
            message: r.message,
        })?;
        fill::senses(&read.board, &read.routed).map_err(unreadable("BoardUnreadable"))?
    } else {
        Default::default()
    };
    let prepared = text(&input.copy, "MalformedBoard")?;
    let never = fill::never(&prepared, &zones).map_err(unreadable("BoardUnreadable"))?;
    let scratch_error = |e: std::io::Error| {
        Stop::tool_error("aethelgard", format!("cannot write a run's copy: {e}"))
    };
    let mut written = vec![(1, never)];
    let base_zones = match base_out {
        Some(_) => {
            let (stripped, left) =
                fill::strip(&prepared, &zones, &senses).map_err(unreadable("BoardUnreadable"))?;
            let kept = fill::never(&stripped, &left).map_err(unreadable("BoardUnreadable"))?;
            written.extend([(2, stripped), (3, kept)]);
            left
        }
        None => Vec::new(),
    };
    for (i, copy) in written {
        fs::write(&copies[i], copy).map_err(scratch_error)?;
        kicad::project(&dirs[i], &rules)?;
    }
    // As root, the tool uid may add files to each run's directory, and is
    // given its board copy, which `--save-board` rewrites: `run.rs` gives it
    // by the descriptor held here, after the hand-over (ruled 18:33Z).
    let root = rustix::process::geteuid().is_root();
    let mut held = Vec::new();
    for (d, c) in dirs.iter().zip(&copies) {
        if root {
            run::add_only(d).map_err(|e| {
                Stop::sandbox(
                    "uid",
                    format!("cannot open {} to the tool: {e}", d.display()),
                )
            })?;
        }
        let rel = c.strip_prefix(&scratch.tool).unwrap_or(c);
        held.push(run::Writable::open(&scratch.tool, rel).map_err(|e| Stop::sandbox("uid", e))?);
    }

    let tool = run::Tool::find("kicad-cli")?;
    let invocation = |args: Vec<OsString>, cwd: &Path, status: &str, writable| run::Invocation {
        tool: &tool,
        args,
        env: Vec::new(),
        workdir: &scratch.tool,
        cwd: cwd.to_path_buf(),
        status: scratch.root.join(status),
        read_only: tool.dirs(),
        read_write: Vec::new(),
        writable,
    };
    let version = version(invocation(
        run::args(["version"]),
        &scratch.tool,
        "status-version",
        Vec::new(),
    ))?;
    // One refill of a run's copy, saved over it: its exit code, sandbox,
    // findings, and the re-save's zones, which must be the emitted board's.
    let refill = |i: usize, zones: &[fill::Zone]| -> Result<_, Stop> {
        let name = runs[i];
        let report = dirs[i].join("report.json");
        let mut args = run::args([
            "pcb",
            "drc",
            "--exit-code-violations",
            "--format",
            "json",
            "--refill-zones",
            "--save-board",
            "-o",
        ]);
        args.push(report.clone().into_os_string());
        args.push(copies[i].clone().into_os_string());
        let out = invocation(args, &dirs[i], &format!("status-{name}"), vec![&held[i]]).run()?;
        let code = out.code("kicad-cli")?;
        let findings = kicad::judge(Check::Drc, code, &scratch.tool, &report, &version)?;
        let bytes = run::tool_output(
            "kicad-cli",
            "saved board",
            &scratch.tool,
            &copies[i],
            input::MAX_INPUT_BYTES,
        )?;
        let saved = String::from_utf8(bytes)
            .map_err(|_| "the saved board is not UTF-8".to_owned())
            .and_then(|t| saved::zones(&t))
            .map_err(unreadable("SavedBoardUnreadable"))?;
        fill::matched(zones, &saved, name).map_err(unreadable("SavedBoardUnmatched"))?;
        Ok((code, out.sandbox, findings, saved))
    };
    // One copy's two refills, run `i` (always) then `i + 1` (never, whose
    // findings are the islands kept on purpose, `isolated_copper`: not
    // judged), measured as rows.
    let measure = |i: usize, zones: &[fill::Zone], senses: &BTreeSet<fill::Key>| {
        let (code, sandbox, findings, always) = refill(i, zones)?;
        let (_, _, _, kept) = refill(i + 1, zones)?;
        let islands = fill::islands(&kept, &always).map_err(unreadable("SavedBoardUnreadable"))?;
        let touches =
            fill::contacts(&tree, zones, &always).map_err(unreadable("BoardUnreadable"))?;
        let rows = fill::rows(zones, senses, &islands, &touches);
        Ok::<_, Stop>((code, sandbox, findings, islands, rows))
    };
    let (code, sandbox, mut findings, islands, rows) = measure(0, &zones, &senses)?;
    let mut out = Vec::new();
    if let Some(path) = rows_out {
        out.push((path, rows.clone()));
    }
    if let Some(path) = base_out {
        // the reference: its findings are not judged, and it derives no sense
        out.push((path, measure(2, &base_zones, &BTreeSet::new())?.4));
    }
    for (path, rows) in out {
        let tsv: String = rows.iter().map(|r| r.join("\t") + "\n").collect();
        // Created, never overwritten (as `emit` and `init` write).
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .custom_flags(OFlags::NOFOLLOW.bits() as i32)
            .open(path)
            .and_then(|mut f| f.write_all(tsv.as_bytes()))
            .map_err(|e| {
                Stop::refused(
                    "UnwritableOutput",
                    format!("cannot create {}: {e}", path.display()),
                )
            })?;
    }
    let now = fill::Facts::of(&rows).map_err(unreadable("BoardUnreadable"))?;
    let mut record = FillRecord {
        expect: None,
        zones: now.modes.len(),
        islands: islands.len(),
        island_mm2: fill::mm2(islands.iter().map(|i| i.area2).sum()),
        islands_by_layer: now
            .islands
            .iter()
            .map(|((n, l), c)| (format!("{n} {l}"), *c))
            .collect(),
        sense_pins: senses.iter().map(|(p, _, l)| format!("{p} {l}")).collect(),
        contact_lost: Vec::new(),
        contact_gained: Vec::new(),
        never_run: NEVER_RUN,
    };
    if let Some((a3, base, report)) = expected {
        record.expect = Some(report);
        match fill::judge(&now, &a3, &base) {
            Ok(j) => {
                let name = |k: &fill::Key| format!("{} {} {}", k.0, k.1, k.2);
                record.contact_lost = j.lost.iter().map(name).collect();
                record.contact_gained = j.gained.iter().map(name).collect();
            }
            Err(fails) => findings.extend(fails.into_iter().map(|message| verdict::Finding {
                kind: "fill".to_owned(),
                severity: "error".to_owned(),
                message,
                location: Vec::new(),
            })),
        }
    }
    let mut v = verdict::Verdict::new("fill", &input, &tool, version, code, sandbox, findings);
    v.included_severities = Some(&kicad::SEVERITIES);
    v.rules = Some(rules.source.name());
    v.lifecycle = spec.lifecycle_banner().unwrap_or_default();
    v.specification_sha256 = Some(sha256);
    v.fill = Some(record);
    Ok(v)
}
