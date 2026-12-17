//! `check drc` and `check erc`: `kicad-cli` with `--exit-code-violations`
//! (`RUL-03`) and a JSON report. Two witnesses: the report's findings and the
//! exit code must agree (0 with none, 5 with some), and the report must name
//! the version that `kicad-cli version` printed and the default severities.

use std::fs::OpenOptions;
use std::io::Read;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use rustix::fs::OFlags;
use serde_json::Value;

use crate::run::{MAX_CAPTURE, Stop};
use crate::verdict::{Finding, Where};

#[derive(Clone, Copy)]
pub enum Check {
    Drc,
    Erc,
}

impl Check {
    pub fn name(self) -> &'static str {
        self.verb()[1]
    }
    /// The `kicad-cli` subcommand.
    pub fn verb(self) -> [&'static str; 2] {
        match self {
            Check::Drc => ["pcb", "drc"],
            Check::Erc => ["sch", "erc"],
        }
    }
    /// The file name the copy is given; KiCad reads the extension.
    pub fn copy_name(self) -> String {
        format!("input.kicad_{}", self.verb()[0])
    }
}

const TOOL: &str = "kicad-cli";

/// The one KiCad every gate that runs `kicad-cli` is written against:
/// `check drc`, `check erc` and `fab` refuse another (`AET-WO-1311`, the
/// Grok review's row 3 and 12: the strict reader passes a child it does not
/// know, which only another KiCad would read).
pub const KICAD_VERSION: &str = "10.0.7";

/// `kicad-cli version`'s first line, refused unless it is
/// [`KICAD_VERSION`]: a gate does not judge with a KiCad it was not
/// measured against (`ToolUnusable`, exit 4).
pub fn pinned(printed: String) -> Result<String, Stop> {
    if printed == KICAD_VERSION {
        return Ok(printed);
    }
    Err(Stop::unusable(
        TOOL,
        format!(
            "`{TOOL} version` printed {printed:?}; the gates are written against KiCad {KICAD_VERSION} and run no other"
        ),
    ))
}

/// The stem the gate gives the copy and every file it writes beside it.
pub const STEM: &str = "input";

/// Prepares the scratch copy for judging (`RUL-03` as amended, `INV-07`).
/// No rule is read from the input.
///
/// - **DRC:** the board's own rules are refused or replaced
///   (`aethelgard_eda::board`). The gate then writes `input.kicad_pro` and
///   `input.kicad_dru` from `rules`, plus project-local `sym-lib-table` and
///   `fp-lib-table` naming the vendored libraries, which it copies into
///   `lib/` (ruled D3 on PR #40).
/// - **ERC:** the gate writes `input.kicad_pro`, which ignores the library
///   checks.
///
/// A board carrying a rule of its own, or one the strict reader refuses
/// (`aethelgard_eda::strict`, `AET-WO-1306`), is refused with exit 3, before
/// any tool runs. For DRC, returns the strict reading of the copy, which
/// parity then reads; nothing re-parses it.
pub fn prepare(
    check: Check,
    copy: &Path,
    dir: &Path,
    rules: &aethelgard_eda::rules::Rules,
) -> Result<Option<aethelgard_eda::strict::Tree>, Stop> {
    let write = |name: &str, bytes: &[u8]| write_in(dir, name, bytes);
    match check {
        Check::Erc => {
            write(&format!("{STEM}.kicad_pro"), rules.project(STEM).as_bytes())?;
            Ok(None)
        }
        Check::Drc => {
            let text = std::fs::read(copy)
                .map_err(|e| scratch_error(copy, e))
                .and_then(|bytes| {
                    String::from_utf8(bytes).map_err(|_| Stop {
                        code: crate::EXIT_UNREADABLE,
                        kind: "MalformedBoard",
                        id: None,
                        message: "the board is not UTF-8".to_owned(),
                    })
                })?;
            let refused = |refusal: aethelgard_eda::board::BoardRefusal| Stop {
                code: crate::EXIT_UNREADABLE,
                kind: refusal.kind(),
                id: refusal.id().map(str::to_owned),
                message: refusal.to_string(),
            };
            let tree = aethelgard_eda::board::read(&text).map_err(refused)?;
            let board =
                aethelgard_eda::board::prepare_read(&tree, &text, aethelgard_eda::rules::SETUP)
                    .map_err(refused)?;
            std::fs::write(copy, board).map_err(|e| scratch_error(copy, e))?;
            project(dir, rules)?;
            Ok(Some(tree))
        }
    }
}

/// Writes `name` under `dir`, making its directories.
fn write_in(dir: &Path, name: &str, bytes: &[u8]) -> Result<(), Stop> {
    let path = dir.join(name);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| scratch_error(&path, e))?;
    }
    std::fs::write(&path, bytes).map_err(|e| scratch_error(&path, e))
}

/// The files KiCad reads beside a DRC copy, all written by the gate
/// (`RUL-03`): `input.kicad_pro` and `input.kicad_dru` from `rules`, the
/// vendored libraries under `lib/`, and project-local `sym-lib-table` and
/// `fp-lib-table` naming them (ruled D3 on PR #40).
pub fn project(dir: &Path, rules: &aethelgard_eda::rules::Rules) -> Result<(), Stop> {
    let write = |name: &str, bytes: &[u8]| write_in(dir, name, bytes);
    write(&format!("{STEM}.kicad_pro"), rules.project(STEM).as_bytes())?;
    write(
        &format!("{STEM}.kicad_dru"),
        rules.custom_rules().as_bytes(),
    )?;
    let library = |e: aethelgard_eda::library::LibraryError| {
        Stop::tool_error(
            "aethelgard",
            format!("the vendored library is unusable: {e}"),
        )
    };
    for (path, bytes) in aethelgard_eda::library::files().map_err(library)? {
        write(&format!("lib/{path}"), bytes)?;
    }
    let lib_dir = dir.join("lib");
    let lib_dir = lib_dir.to_str().ok_or_else(|| {
        Stop::tool_error(
            "aethelgard",
            "the temporary directory is not UTF-8".to_owned(),
        )
    })?;
    let (sym, fp) = aethelgard_eda::library::tables(lib_dir).map_err(library)?;
    write("sym-lib-table", sym.as_bytes())?;
    write("fp-lib-table", fp.as_bytes())?;
    Ok(())
}

/// Refuses, exit 3, a schematic copied in for parity that is not one flat
/// KiCad schematic, and a board carrying what would let KiCad's parity check
/// pass it unmatched (`aethelgard_eda::parity`). `board` is the strict
/// reading of the board's copy that `prepare` accepted.
pub fn prepare_parity(board: &aethelgard_eda::strict::Tree, schematic: &Path) -> Result<(), Stop> {
    let text = read_schematic(schematic)?;
    aethelgard_eda::parity::schematic(&text).map_err(parity_refused)?;
    aethelgard_eda::parity::board(board).map_err(parity_refused)
}

/// Refuses, exit 3 and before any tool runs, a schematic copied in for ERC
/// that names a hierarchical sheet: KiCad would read the file the sheet names,
/// which the gate has neither copied nor hashed (`AET-WO-1300` A8,
/// `AET-WO-1601` §1.5). The copy is read by the strict reader, so a schematic
/// it cannot read, or could read otherwise than KiCad, is refused too: a sheet
/// could hide in it. The emitter never writes a sheet.
pub fn refuse_sheets(schematic: &Path) -> Result<(), Stop> {
    let text = read_schematic(schematic)?;
    aethelgard_eda::parity::flat(&text)
        .map(drop)
        .map_err(parity_refused)
}

fn read_schematic(path: &Path) -> Result<String, Stop> {
    let bytes = std::fs::read(path).map_err(|e| scratch_error(path, e))?;
    String::from_utf8(bytes).map_err(|_| Stop {
        code: crate::EXIT_UNREADABLE,
        kind: "MalformedSchematic",
        id: None,
        message: "the schematic is not UTF-8".to_owned(),
    })
}

fn parity_refused(r: aethelgard_eda::parity::ParityRefusal) -> Stop {
    if let aethelgard_eda::parity::ParityRefusal::Library(_) = r {
        return Stop::tool_error("aethelgard", r.to_string());
    }
    Stop {
        code: crate::EXIT_UNREADABLE,
        kind: r.kind(),
        id: r.id().map(str::to_owned),
        message: r.to_string(),
    }
}

fn scratch_error(path: &Path, e: std::io::Error) -> Stop {
    Stop::tool_error(
        "aethelgard",
        format!(
            "cannot write {} in the temporary directory: {e}",
            path.display()
        ),
    )
}

/// The severities KiCad must report it included, and the only ones a finding may have.
pub const SEVERITIES: [&str; 2] = ["error", "warning"];

/// Judges a run from its exit code and its report file.
pub fn judge(check: Check, code: i32, report: &Path, version: &str) -> Result<Vec<Finding>, Stop> {
    let doc = read_report(report)?;
    let field = |key: &str| {
        doc.get(key)
            .ok_or_else(|| Stop::tool_error(TOOL, format!("the report has no `{key}`")))
    };
    let schema = format!("https://schemas.kicad.org/{}.v1.json", check.name());
    if field("$schema")?.as_str() != Some(&schema) {
        return Err(Stop::tool_error(
            TOOL,
            format!("the report's $schema is not {schema}"),
        ));
    }
    if field("kicad_version")?.as_str() != Some(version) {
        return Err(Stop::tool_error(
            TOOL,
            format!(
                "the report names kicad_version {}, but `{TOOL} version` printed {version}",
                field("kicad_version")?
            ),
        ));
    }
    let severities = field("included_severities")?;
    if *severities != serde_json::json!(SEVERITIES) {
        return Err(Stop::tool_error(
            TOOL,
            format!("the report's included_severities is {severities}, not {SEVERITIES:?}"),
        ));
    }
    let mut findings = Vec::new();
    match check {
        Check::Drc => {
            for key in ["violations", "unconnected_items", "schematic_parity"] {
                findings.extend(parse_findings(field(key)?)?);
            }
        }
        Check::Erc => {
            let sheets = field("sheets")?
                .as_array()
                .ok_or_else(|| Stop::tool_error(TOOL, "`sheets` is not an array".to_owned()))?;
            for sheet in sheets {
                let violations = sheet.get("violations").ok_or_else(|| {
                    Stop::tool_error(TOOL, "a sheet has no `violations`".to_owned())
                })?;
                findings.extend(parse_findings(violations)?);
            }
        }
    }
    match (code, findings.is_empty()) {
        (0, true) | (5, false) => Ok(findings),
        _ => Err(Stop::tool_error(
            TOOL,
            format!(
                "{TOOL} exited {code} with {} finding(s) in the report; the codes measured for it are 0 with none and 5 with some",
                findings.len()
            ),
        )),
    }
}

/// The tool wrote the report where it could also have put a symlink or a
/// FIFO; neither is followed or waited on, so only a regular file is read.
/// A file the tool wrote, in a directory it may change: opened without
/// following a link or blocking, a regular file of at most `limit` bytes.
pub fn tool_file(path: &Path, what: &str, limit: usize) -> Result<Vec<u8>, Stop> {
    let none = |e: std::io::Error| Stop::tool_error(TOOL, format!("no {what}: {e}"));
    let file = OpenOptions::new()
        .read(true)
        .custom_flags((OFlags::NOFOLLOW | OFlags::NONBLOCK).bits() as i32)
        .open(path)
        .map_err(none)?;
    if !file.metadata().map_err(none)?.is_file() {
        return Err(Stop::tool_error(
            TOOL,
            format!("the {what} is not a regular file"),
        ));
    }
    let mut bytes = Vec::new();
    file.take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(none)?;
    if bytes.len() > limit {
        return Err(Stop::tool_error(
            TOOL,
            format!("the {what} exceeds {limit} bytes"),
        ));
    }
    Ok(bytes)
}

fn read_report(path: &Path) -> Result<Value, Stop> {
    let bytes = tool_file(path, "report", MAX_CAPTURE)?;
    serde_json::from_slice(&bytes)
        .map_err(|e| Stop::tool_error(TOOL, format!("the report is not JSON: {e}")))
}

/// Each finding must have exactly the shape KiCad 10 writes; anything else is
/// a report this CLI does not understand, so not a verdict.
fn parse_findings(list: &Value) -> Result<Vec<Finding>, Stop> {
    let bad = |what: &str| Stop::tool_error(TOOL, format!("a finding has no valid {what}"));
    let items = list.as_array().ok_or_else(|| bad("list"))?;
    items
        .iter()
        .map(|f| {
            let text = |key: &str| {
                f.get(key)
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .ok_or_else(|| bad(key))
            };
            let severity = text("severity")?;
            if !SEVERITIES.contains(&severity.as_str()) {
                return Err(bad("severity"));
            }
            let location = f
                .get("items")
                .and_then(Value::as_array)
                .ok_or_else(|| bad("items"))?
                .iter()
                .map(|i| {
                    let pos = |axis: &str| {
                        i.get("pos")
                            .and_then(|p| p.get(axis))
                            .and_then(Value::as_f64)
                            .ok_or_else(|| bad("pos"))
                    };
                    Ok(Where {
                        description: i
                            .get("description")
                            .and_then(Value::as_str)
                            .ok_or_else(|| bad("item description"))?
                            .to_owned(),
                        x: pos("x")?,
                        y: pos("y")?,
                        uuid: i
                            .get("uuid")
                            .and_then(Value::as_str)
                            .ok_or_else(|| bad("uuid"))?
                            .to_owned(),
                    })
                })
                .collect::<Result<Vec<_>, Stop>>()?;
            Ok(Finding {
                kind: text("type")?,
                severity,
                message: text("description")?,
                location,
            })
        })
        .collect()
}
