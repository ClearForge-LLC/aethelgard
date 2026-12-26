//! The Tviburi release beside Renode (`AET-WO-4417b`): read from
//! `<renode root>/tviburi/` and held to the engine's pin by
//! [`aethelgard_twin::tviburi::bind`]. Each file is read under the CLI's input
//! cap (`RUL-13`), and a missing directory is absent, never a default.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::Path;

use sha2::{Digest, Sha256};

use aethelgard_twin::tviburi::{self, Bound, Release};

use crate::input::MAX_INPUT_BYTES;

/// A bound release's bytes, as a guarded run uses them (`AET-WO-4417d2b`):
/// the class map's `MANIFEST` and restate files, and the overlay it includes.
pub struct Loaded {
    pub bound: Bound,
    pub manifest: String,
    pub overlay: Vec<u8>,
    /// Each file of the release's `model/`, by its name there.
    pub restates: Vec<(String, String)>,
    /// `LEDGER.jsonl`, whose rows [`entries`] attributes.
    pub ledger: String,
}

/// What `<root>/tviburi` holds, judged.
pub enum Found {
    /// No release directory there.
    Absent,
    Bound(Loaded),
    /// It is there, and the first part that does not bind.
    Unbound(String),
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut bytes = Vec::new();
    file.take(MAX_INPUT_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if bytes.len() as u64 > MAX_INPUT_BYTES {
        return Err(format!(
            "{} exceeds {MAX_INPUT_BYTES} bytes",
            path.display()
        ));
    }
    Ok(bytes)
}

/// The release under Renode's `root`, read and bound.
pub fn find(root: &Path) -> Found {
    let dir = root.join(tviburi::DIR);
    if !dir.is_dir() {
        return Found::Absent;
    }
    match read_release(root, &dir) {
        Ok(found) => found,
        Err(why) => Found::Unbound(why),
    }
}

fn read_release(root: &Path, dir: &Path) -> Result<Found, String> {
    let [manifest, overlay, template, ledger] = [
        "MANIFEST",
        "Tviburi.cs",
        "TviburiRelease.cs.template",
        "LEDGER.jsonl",
    ]
    .map(|f| read(&dir.join(f)));
    let assemblies = ["Renode.dll", "Infrastructure.dll"].map(|f| read(&root.join(f)));
    let mut restates = Vec::new();
    let model = dir.join("model");
    for entry in std::fs::read_dir(&model).map_err(|e| format!("{}: {e}", model.display()))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| format!("{}: a name that is not UTF-8", path.display()))?
            .to_owned();
        restates.push((name, read(&path)?));
    }
    let (manifest, overlay, template, ledger) = (manifest?, overlay?, template?, ledger?);
    let [renode, infrastructure] = assemblies;
    let (renode, infrastructure) = (renode?, infrastructure?);
    let release = Release {
        manifest: &manifest,
        overlay: &overlay,
        template: &template,
        ledger: &ledger,
        restates: restates
            .iter()
            .map(|(n, b)| (n.clone(), b.as_slice()))
            .collect(),
        assemblies: [&renode, &infrastructure],
    };
    let bound = match tviburi::bind(&release) {
        Ok(b) => b,
        Err(e) => return Ok(Found::Unbound(e.to_string())),
    };
    let text = |(name, bytes): (String, Vec<u8>)| {
        String::from_utf8(bytes)
            .map(|t| (name.clone(), t))
            .map_err(|_| format!("{name} is not UTF-8"))
    };
    let restates = restates.into_iter().map(text).collect::<Result<_, _>>()?;
    let (_, ledger) = text(("LEDGER.jsonl".to_owned(), ledger))?;
    Ok(Found::Bound(Loaded {
        bound,
        // `bind` held the MANIFEST to be UTF-8.
        manifest: String::from_utf8_lossy(&manifest).into_owned(),
        overlay,
        restates,
        ledger,
    }))
}

/// The release a guarded run needs (Q8, ruled 2026-11-29T18:59Z), or the
/// run stops as an unusable tool, exit 4, as a Renode of another build does:
/// `TviburiAbsent` when there is none, `TviburiUnbound` when it does not
/// bind. A guarded run never runs stock in its place.
pub fn release(root: &Path) -> Result<Loaded, crate::run::Stop> {
    let stop = |kind, message| crate::run::Stop {
        code: crate::EXIT_TOOL_UNAVAILABLE,
        kind,
        id: Some(tviburi::DIR.to_owned()),
        message,
    };
    match find(root) {
        Found::Bound(l) => Ok(l),
        Found::Unbound(why) => Err(stop("TviburiUnbound", why)),
        Found::Absent => Err(stop(
            "TviburiAbsent",
            format!(
                "a guarded run needs the Tviburi release at {}, and there is none",
                root.join(tviburi::DIR).display()
            ),
        )),
    }
}

/// Where a ledger row falls (`AET-WO-4420` Amendment 1).
#[derive(Clone, Debug, PartialEq, Eq)]
enum Falls {
    /// To a guard class (`Tviburi.<guard>`): the member that declares it, or the consumer's retype.
    Class(String),
    /// To the H7 group: a stock model, tag or registration of the H7 platform's own files.
    H7,
    /// To another family: a guard class no H7 file declares or a registration outside the H7 files. Amendment 1's
    /// second limit: a row names no family, so one on an H7 name falls to the H7.
    Other,
}

/// `name: <type> @` (a declaration) or `name: @none` (a cancel): the name, and the type or `None`.
fn declared(line: &str) -> Option<(&str, Option<&str>)> {
    let (name, rest) = line.split_once(':')?;
    let ident = |s: &str| {
        s.chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    };
    if !ident(name) {
        return None;
    }
    let rest = rest.trim_start();
    if rest.trim_end() == "@none" {
        return Some((name, None));
    }
    let end = rest
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.'))
        .unwrap_or(rest.len());
    let ty = &rest[..end];
    (ty.starts_with(|c: char| c.is_ascii_alphabetic()) && rest[end..].trim_start().starts_with('@'))
        .then_some((name, Some(ty)))
}

/// Each `Tag <0xA, 0xB> "name"` in `text`.
fn tags(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (at, _) in text.match_indices("Tag <") {
        let rest = &text[at + 5..];
        let Some((range, rest)) = rest.split_once("> \"") else {
            continue;
        };
        let Some((name, _)) = rest.split_once('"') else {
            continue;
        };
        let hex = |s: &str| {
            s.trim()
                .strip_prefix("0x")
                .and_then(|h| u64::from_str_radix(h, 16).ok())
        };
        if let Some((a, b)) = range.split_once(',')
            && let (Some(a), Some(b)) = (hex(a), hex(b))
        {
            out.push((name.to_owned(), format!("{a:x}-{b:x}")));
        }
    }
    out
}

/// Each row of `l`'s ledger, in file order, with where it falls; `stock` is the H7 platform's own Renode files, the
/// run's `RENODE_FILES`. A row that falls to more than one member, a guarded model row its member does not cancel, a
/// row on an H7 registration a member cancels, and a row of a kind schema 3 does not have are refused by name.
fn attribute<'l>(l: &'l Loaded, stock: &[String]) -> Result<Vec<(Falls, &'l str)>, String> {
    // What each restate file declares: its guard classes, and the stock instances it cancels.
    let mut declares: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut cancels: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (file, _) in aethelgard_twin::tviburi::restates(&l.manifest) {
        let text = l
            .restates
            .iter()
            .find(|(n, _)| n == file)
            .map(|(_, t)| t.as_str())
            .ok_or_else(|| format!("no restate file `{file}`"))?;
        for line in text.lines() {
            match declared(line) {
                Some((_, Some(ty))) if ty.starts_with("Tviburi.") => {
                    let at = declares.entry(ty).or_default();
                    if !at.contains(&file) {
                        at.push(file);
                    }
                }
                Some((name, None)) => {
                    cancels.entry(file).or_default().insert(name);
                }
                _ => {}
            }
        }
    }
    let cancelled: BTreeSet<&str> = cancels.values().flatten().copied().collect();
    // The guard classes the consumer's platform retypes its own instances to.
    let pair: BTreeMap<&str, &str> = l
        .manifest
        .lines()
        .filter_map(|x| match x.split(' ').collect::<Vec<_>>()[..] {
            ["class", stock, guard] => Some((stock, guard)),
            _ => None,
        })
        .collect();
    let retyped: BTreeSet<&str> = l
        .manifest
        .lines()
        .filter_map(|x| match x.split(' ').collect::<Vec<_>>()[..] {
            ["retype", stock, _] => pair.get(stock).copied(),
            _ => None,
        })
        .collect();
    // The H7 platform's own registrations and tags.
    let instances: BTreeSet<&str> = stock
        .iter()
        .flat_map(|t| t.lines())
        .filter_map(|x| match declared(x) {
            Some((name, Some(_))) => Some(name),
            _ => None,
        })
        .collect();
    let stock_tags: BTreeSet<(String, String)> = stock.iter().flat_map(|t| tags(t)).collect();
    let class = |c: &str, n: usize| -> Result<Option<Falls>, String> {
        match declares.get(c).map(Vec::as_slice) {
            Some([_]) => Ok(Some(Falls::Class(c.to_owned()))),
            Some(files) => Err(format!(
                "ledger line {n}: `{c}` is declared by {} restate files",
                files.len()
            )),
            None => Ok(retyped.contains(c).then(|| Falls::Class(c.to_owned()))),
        }
    };
    let mut out = Vec::new();
    for (i, line) in l.ledger.lines().enumerate().skip(1) {
        let n = i + 1;
        let row: serde_json::Value =
            serde_json::from_str(line).map_err(|e| format!("ledger line {n}: {e}"))?;
        let field = |k: &str| row.get(k).and_then(serde_json::Value::as_str);
        let falls = match (field("row"), field("peripheral")) {
            (Some("field" | "bench"), Some(per)) => class(per, n)?.unwrap_or(Falls::Other),
            (Some("model"), Some(_)) => {
                let insts: Vec<&str> = row
                    .get("instances")
                    .and_then(serde_json::Value::as_array)
                    .map(|a| a.iter().filter_map(serde_json::Value::as_str).collect())
                    .unwrap_or_default();
                match field("guarded_by") {
                    Some(g) => match class(g, n)? {
                        Some(f) => {
                            let file = declares.get(g).and_then(|f| f.first());
                            let uncancelled: Vec<&&str> = insts
                                .iter()
                                .filter(|i| {
                                    file.is_some_and(|f| {
                                        !cancels.get(f).is_some_and(|c| c.contains(**i))
                                    })
                                })
                                .collect();
                            if !uncancelled.is_empty() {
                                return Err(format!(
                                    "ledger line {n}: `{g}`'s file does not cancel {uncancelled:?}"
                                ));
                            }
                            f
                        }
                        None => Falls::Other,
                    },
                    None => {
                        let ours = insts.iter().filter(|i| instances.contains(**i)).count();
                        if ours == 0 {
                            Falls::Other
                        } else if ours < insts.len() {
                            return Err(format!(
                                "ledger line {n}: instances on and off the H7 platform"
                            ));
                        } else if insts.iter().any(|i| cancelled.contains(i)) {
                            return Err(format!(
                                "ledger line {n}: an unguarded model on an instance a member cancels"
                            ));
                        } else {
                            Falls::H7
                        }
                    }
                }
            }
            (Some("tag"), Some(_)) => {
                let range = field("range").and_then(|r| {
                    let (a, b) = r.split_once('-')?;
                    let hex = |s: &str| {
                        s.strip_prefix("0x")
                            .and_then(|h| u64::from_str_radix(h, 16).ok())
                    };
                    Some(format!("{:x}-{:x}", hex(a)?, hex(b)?))
                });
                match (field("register"), range) {
                    (Some(reg), Some(range))
                        if stock_tags.contains(&(reg.to_owned(), range.clone())) =>
                    {
                        Falls::H7
                    }
                    (Some(_), Some(_)) => Falls::Other,
                    _ => {
                        return Err(format!(
                            "ledger line {n}: a tag row without its register and range"
                        ));
                    }
                }
            }
            (Some("canned"), Some(_)) => match field("register") {
                Some(reg) if cancelled.contains(reg) => {
                    return Err(format!(
                        "ledger line {n}: canned `{reg}` is cancelled by a member"
                    ));
                }
                Some(reg) if instances.contains(reg) => Falls::H7,
                Some(_) => Falls::Other,
                None => {
                    return Err(format!(
                        "ledger line {n}: a canned row without its register"
                    ));
                }
            },
            _ => return Err(format!("ledger line {n}: not a schema-3 row")),
        };
        out.push((falls, line));
    }
    Ok(out)
}

/// The sha256 of `rows`, each with its newline, in order.
fn rows_sha<'r>(rows: impl Iterator<Item = &'r str>) -> String {
    let mut h = Sha256::new();
    for r in rows {
        h.update(r.as_bytes());
        h.update(b"\n");
    }
    crate::input::hex(h.finalize())
}

/// The twin a guarded run loaded (`AET-WO-4420` Amendment 1, BQ3), in load order: `Tviburi.cs`, as its code (the
/// `MANIFEST`'s `overlay` line's sha256) and its template (the template's `file` line's), never its whole bytes, which
/// carry the release's stamp (BQ5 (b)); per guard class the
/// guard loaded (`loaded`, the guard's own list: the consumer's retypes, then the restate files in order), its
/// restate file by the `MANIFEST`'s `file` sha256 (none for a retype) and its ledger rows; then the H7 group's rows.
/// `stock` is the H7 platform's Renode files. Rows of a class the run did not load, and another family's, bind
/// nothing here.
pub fn entries(
    l: &Loaded,
    loaded: &[(String, Option<String>)],
    stock: &[String],
) -> Result<Vec<crate::verdict::TwinEntry>, String> {
    use aethelgard_chaos::campaign::{
        TVIBURI_FILE, TVIBURI_H7_GROUP, TVIBURI_OVERLAY, TVIBURI_ROWS, TVIBURI_TEMPLATE,
    };
    let rows = attribute(l, stock)?;
    let entry = |name: String, version: Option<&str>, sha256: String| crate::verdict::TwinEntry {
        name,
        version: version.map(str::to_owned),
        sha256,
    };
    let files = aethelgard_twin::tviburi::restates(&l.manifest);
    // `bind` held both lines to the bytes they name.
    let line = |kind: &str, file: &str| {
        l.manifest
            .lines()
            .map(|x| x.split(' ').collect::<Vec<_>>())
            .find(|f| f.first() == Some(&kind) && f.last() == Some(&file))
            .and_then(|f| f.get(1).map(|s| (*s).to_owned()))
            .ok_or_else(|| format!("the MANIFEST has no {kind} line for {file}"))
    };
    let mut out = vec![
        entry(
            TVIBURI_OVERLAY.to_owned(),
            Some("Tviburi.cs"),
            line("overlay", "Tviburi.cs")?,
        ),
        entry(
            TVIBURI_TEMPLATE.to_owned(),
            Some("TviburiRelease.cs.template"),
            line("file", "TviburiRelease.cs.template")?,
        ),
    ];
    for (class, file) in loaded {
        let name = class
            .strip_prefix("Tviburi.")
            .ok_or_else(|| format!("`{class}` is not Tviburi.<guard>"))?;
        if let Some(file) = file {
            let (_, sha) = files
                .iter()
                .find(|(f, _)| f == file)
                .ok_or_else(|| format!("the MANIFEST has no `file` line for `{file}`"))?;
            out.push(entry(
                format!("{TVIBURI_FILE}{name}"),
                Some(file),
                (*sha).to_owned(),
            ));
        }
        let mine = Falls::Class(class.clone());
        out.push(entry(
            format!("{TVIBURI_ROWS}{name}"),
            None,
            rows_sha(rows.iter().filter(|(f, _)| *f == mine).map(|(_, r)| *r)),
        ));
    }
    out.push(entry(
        TVIBURI_H7_GROUP.to_owned(),
        None,
        rows_sha(
            rows.iter()
                .filter(|(f, _)| *f == Falls::H7)
                .map(|(_, r)| *r),
        ),
    ));
    Ok(out)
}

/// The H7 platform's own Renode files under `root`, each held to its pin (`RENODE_FILES`), read under the input cap.
pub fn stock_files(root: &Path) -> Result<Vec<String>, String> {
    aethelgard_twin::platform::RENODE_FILES
        .iter()
        .map(|(path, pin)| {
            let bytes = read(&root.join(path))?;
            if crate::input::hex(Sha256::digest(&bytes)) != *pin {
                return Err(format!("{path} is not at its pin"));
            }
            String::from_utf8(bytes).map_err(|_| format!("{path} is not UTF-8"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Q8 (`AET-WO-4417d2b`): a guarded run with no release is refused as
    /// `TviburiAbsent`, and one with a release that does not bind as
    /// `TviburiUnbound`, each an unusable tool (exit 4), never a stock run.
    #[test]
    fn a_guarded_run_refuses_an_absent_or_unbound_release_by_name() {
        let root = std::env::temp_dir().join(format!("aet-4417d2b-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let absent = release(&root).err().unwrap();
        assert_eq!(
            (absent.kind, absent.code, absent.id.as_deref()),
            (
                "TviburiAbsent",
                crate::EXIT_TOOL_UNAVAILABLE,
                Some("tviburi")
            )
        );
        assert!(absent.message.ends_with("tviburi, and there is none"));
        std::fs::create_dir_all(root.join("tviburi/model")).unwrap();
        for f in [
            "MANIFEST",
            "Tviburi.cs",
            "TviburiRelease.cs.template",
            "LEDGER.jsonl",
        ] {
            std::fs::write(root.join("tviburi").join(f), "x").unwrap();
        }
        for f in ["Renode.dll", "Infrastructure.dll"] {
            std::fs::write(root.join(f), "x").unwrap();
        }
        let unbound = release(&root).err().unwrap();
        assert_eq!(
            (unbound.kind, unbound.code),
            ("TviburiUnbound", crate::EXIT_TOOL_UNAVAILABLE)
        );
        assert!(
            unbound.message.contains("not the pinned"),
            "{}",
            unbound.message
        );
        std::fs::remove_dir_all(&root).unwrap();
    }
}
