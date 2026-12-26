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
    /// To another family: a stock model, tag or registration none of the H7 files has. (Another family's guard class
    /// falls to that class, which an H7 run does not load.) Amendment 1's second limit: a row names no family, so one
    /// on an H7 name falls to the H7.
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
/// run's `RENODE_FILES`. Refused by name: a row on a class no file or more than one declares and the consumer does
/// not retype, a guarded model row its member does not cancel, a model row without instances or on and off the H7,
/// a row on an H7 registration a member cancels, and a row of a kind schema 3 does not have.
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
    // A guard class falls to the one file that declares it, or to the consumer's retype; any other is refused,
    // as the probe stops on it.
    let class = |c: &str, n: usize| -> Result<Falls, String> {
        match declares.get(c).map(Vec::as_slice) {
            Some([_]) => Ok(Falls::Class(c.to_owned())),
            Some(files) => Err(format!(
                "ledger line {n}: `{c}` is declared by {} restate files",
                files.len()
            )),
            None if retyped.contains(c) => Ok(Falls::Class(c.to_owned())),
            None => Err(format!(
                "ledger line {n}: `{c}` is no class a restate file declares or the consumer retypes"
            )),
        }
    };
    let mut out = Vec::new();
    for (i, line) in l.ledger.lines().enumerate().skip(1) {
        let n = i + 1;
        let row: serde_json::Value =
            serde_json::from_str(line).map_err(|e| format!("ledger line {n}: {e}"))?;
        let field = |k: &str| row.get(k).and_then(serde_json::Value::as_str);
        let falls = match (field("row"), field("peripheral")) {
            (Some("field" | "bench"), Some(per)) => class(per, n)?,
            (Some("model"), Some(_)) => {
                let insts: Vec<&str> = row
                    .get("instances")
                    .and_then(serde_json::Value::as_array)
                    .and_then(|a| {
                        a.iter()
                            .map(serde_json::Value::as_str)
                            .collect::<Option<_>>()
                    })
                    .filter(|i: &Vec<&str>| !i.is_empty())
                    .ok_or_else(|| format!("ledger line {n}: a model row without its instances"))?;
                match field("guarded_by") {
                    Some(g) => {
                        let f = class(g, n)?;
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

    const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/tviburi-0.3.0");
    const STOCK: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../aethelgard-twin/tests/renode-1.17.0"
    );
    const RCC: &str = r#"{"row":"field","peripheral":"Tviburi.GuardedSTM32H7_RCC","register":"RCC_CR","field":"HSEON"}"#;
    const USART: &str = r#"{"row":"bench","peripheral":"Tviburi.GuardedSTM32F7_USART","register":"bench","field":"U1"}"#;
    const USART_MODEL: &str = r#"{"row":"model","peripheral":"UART.STM32F7_USART","instances":["usart1"],"guarded_by":"Tviburi.GuardedSTM32F7_USART"}"#;
    const SPI: &str = r#"{"row":"field","peripheral":"Tviburi.GuardedSTM32H7_SPI","register":"SPI_CR1","field":"SSI"}"#;
    const NVIC: &str = r#"{"row":"model","peripheral":"IRQControllers.NVIC","instances":["nvic"]}"#;
    const TAG: &str =
        r#"{"row":"tag","peripheral":"Tag","register":"RAMECC3","range":"0x58027000-0x580273FF"}"#;
    const CANNED: &str = r#"{"row":"canned","peripheral":"Miscellaneous.DWT","register":"dwt"}"#;
    const ROWS: [&str; 7] = [RCC, USART, USART_MODEL, SPI, NVIC, TAG, CANNED];

    /// The pinned release's `MANIFEST` and restate files, with a ledger of `rows`.
    fn fixture_release(rows: &[&str]) -> Loaded {
        let read = |f: &str| std::fs::read_to_string(Path::new(FIXTURE).join(f)).unwrap();
        let manifest = read("MANIFEST");
        let restates = aethelgard_twin::tviburi::restates(&manifest)
            .iter()
            .map(|(f, _)| ((*f).to_owned(), read(&format!("model/{f}"))))
            .collect();
        let mut ledger =
            "{\"ledger\":\"tviburi\",\"release\":\"sha256:r\",\"schema\":3}\n".to_owned();
        for r in rows {
            ledger.push_str(r);
            ledger.push('\n');
        }
        Loaded {
            bound: aethelgard_twin::tviburi::Bound {
                release: String::new(),
                ledger: String::new(),
                restates: 10,
            },
            manifest,
            overlay: Vec::new(),
            restates,
            ledger,
        }
    }

    /// What an H7 run loads of it: the retyped SPI class, then each H7 restate file's class, in order.
    fn loaded(l: &Loaded) -> Vec<(String, Option<String>)> {
        let mut out = vec![("Tviburi.GuardedSTM32H7_SPI".to_owned(), None)];
        for (f, _) in aethelgard_twin::tviburi::restates(&l.manifest) {
            if !f.starts_with("stm32h7-") {
                continue;
            }
            let text = &l.restates.iter().find(|(n, _)| n == f).unwrap().1;
            let class = text
                .lines()
                .find_map(|x| {
                    declared(x)
                        .and_then(|(_, t)| t)
                        .filter(|t| t.starts_with("Tviburi."))
                })
                .unwrap();
            out.push((class.to_owned(), Some(f.to_owned())));
        }
        out
    }

    fn stock() -> Vec<String> {
        stock_files(Path::new(STOCK)).unwrap()
    }

    fn entries_of(l: &Loaded) -> Vec<crate::verdict::TwinEntry> {
        entries(l, &loaded(l), &stock()).unwrap()
    }

    /// The entries whose hash or version moved from `a` to `b`, which name the same entries.
    fn moved(a: &[crate::verdict::TwinEntry], b: &[crate::verdict::TwinEntry]) -> Vec<String> {
        assert_eq!(
            a.iter().map(|e| &e.name).collect::<Vec<_>>(),
            b.iter().map(|e| &e.name).collect::<Vec<_>>()
        );
        a.iter()
            .zip(b)
            .filter(|(x, y)| x != y)
            .map(|(x, _)| x.name.clone())
            .collect()
    }

    /// `AET-WO-4420` Amendment 1: each row falls to its class's member, the retype, or the H7 group, and the entries
    /// are the overlay's code and template, each loaded class's file (none for the retype) and rows, and the group,
    /// in load order.
    #[test]
    fn the_ledger_falls_by_class_and_the_entries_are_in_load_order() {
        let l = fixture_release(&ROWS);
        let rows = attribute(&l, &stock()).unwrap();
        let class = |c: &str| Falls::Class(format!("Tviburi.{c}"));
        assert_eq!(
            rows.iter().map(|(f, _)| f.clone()).collect::<Vec<_>>(),
            [
                class("GuardedSTM32H7_RCC"),
                class("GuardedSTM32F7_USART"),
                class("GuardedSTM32F7_USART"),
                class("GuardedSTM32H7_SPI"),
                Falls::H7,
                Falls::H7,
                Falls::H7,
            ]
        );
        let e = entries_of(&l);
        let names: Vec<&str> = e.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names.len(), 2 + 1 + 2 * 10 + 1);
        assert_eq!(
            names[..5],
            [
                "tviburi-overlay",
                "tviburi-template",
                "tviburi-rows:GuardedSTM32H7_SPI",
                "tviburi-file:GuardedSTM32H7_RCC",
                "tviburi-rows:GuardedSTM32H7_RCC",
            ]
        );
        assert_eq!(names.last(), Some(&"tviburi-h7-group"));
        let at = |n: &str| e.iter().find(|e| e.name == n).unwrap();
        assert_eq!(
            at("tviburi-overlay").sha256,
            "ddf80e616ad51e9649d4b0c89a70631ec8e979688aa6847a7a0f8891fbc0d0d1"
        );
        assert_eq!(
            at("tviburi-template").sha256,
            "2a90d7e9e0a51983318663016d724bd493073d94a7f3b7be2e85ac721d36cabe"
        );
        assert_eq!(
            (
                at("tviburi-file:GuardedSTM32F7_USART").version.as_deref(),
                at("tviburi-file:GuardedSTM32F7_USART").sha256.as_str()
            ),
            (
                Some("stm32h7-usart-restate.repl"),
                "c3db8c7a15e32edb1f05f779a9b2842250e0d100e837d983680c1900314586e9"
            )
        );
        assert_eq!(
            at("tviburi-rows:GuardedSTM32F7_USART").sha256,
            rows_sha([USART, USART_MODEL].into_iter())
        );
        assert_eq!(
            at("tviburi-h7-group").sha256,
            rows_sha([NVIC, TAG, CANNED].into_iter())
        );
        // A class the run did not load binds nothing of its rows.
        let fewer: Vec<_> = loaded(&l)
            .into_iter()
            .filter(|(c, _)| c != "Tviburi.GuardedSTM32F7_USART")
            .collect();
        let without = entries(&l, &fewer, &stock()).unwrap();
        assert!(
            without
                .iter()
                .all(|e| !e.name.ends_with("GuardedSTM32F7_USART"))
        );
    }

    /// Refused by name: a row the guard's map does not place.
    #[test]
    fn a_row_the_map_does_not_place_is_refused_by_name() {
        for (row, why) in [
            (
                r#"{"row":"field","peripheral":"Tviburi.GuardedNone","register":"R","field":"F"}"#,
                "`Tviburi.GuardedNone` is no class a restate file declares or the consumer retypes",
            ),
            (
                r#"{"row":"model","peripheral":"P","instances":["nvic"],"guarded_by":"Tviburi.GuardedSTM32F7_USART"}"#,
                "file does not cancel [\"nvic\"]",
            ),
            (
                r#"{"row":"model","peripheral":"P","instances":["usart1"]}"#,
                "an unguarded model on an instance a member cancels",
            ),
            (
                r#"{"row":"model","peripheral":"P","instances":["nvic","elsewhere"]}"#,
                "instances on and off the H7 platform",
            ),
            (
                r#"{"row":"model","peripheral":"P","instances":[]}"#,
                "a model row without its instances",
            ),
            (
                r#"{"row":"canned","peripheral":"P","register":"usart1"}"#,
                "canned `usart1` is cancelled by a member",
            ),
            (r#"{"row":"other","peripheral":"P"}"#, "not a schema-3 row"),
        ] {
            let why_got = attribute(&fixture_release(&[RCC, row]), &stock()).unwrap_err();
            assert!(
                why_got.starts_with("ledger line 3: ") && why_got.contains(why),
                "{why_got}"
            );
        }
    }

    /// A second family: a member of its own, with its `MANIFEST` lines, its file and its ledger rows on names the
    /// H7 platform does not have.
    fn second_family(mut l: Loaded, class: &str) -> Loaded {
        let file = "stm32f4-rcc-restate.repl";
        let text = format!(
            "f4rcc: @none\n\ntviburiF4Rcc: Tviburi.{class} @ sysbus 0x40023800\n    as \"f4rcc\"\n"
        );
        let sha = crate::input::hex(Sha256::digest(text.as_bytes()));
        l.manifest.push_str(&format!(
            "file {sha} {file}\nclass Miscellaneous.STM32F4_RCC Tviburi.{class}\nrestate Miscellaneous.STM32F4_RCC f4rcc platforms/cpus/stm32f4.repl\n"
        ));
        l.restates.push((file.to_owned(), text));
        for row in [
            format!(r#"{{"row":"field","peripheral":"Tviburi.{class}","register":"RCC_CR","field":"HSEON"}}"#),
            format!(r#"{{"row":"model","peripheral":"Miscellaneous.STM32F4_RCC","instances":["f4rcc"],"guarded_by":"Tviburi.{class}"}}"#),
            r#"{"row":"model","peripheral":"Timers.STM32_Timer","instances":["f4timer9"]}"#.to_owned(),
            r#"{"row":"tag","peripheral":"Tag","register":"F4ONLY","range":"0x40007000-0x400073FF"}"#.to_owned(),
            r#"{"row":"canned","peripheral":"Memory.MappedMemory","register":"f4sram"}"#.to_owned(),
        ] {
            l.ledger.push_str(&row);
            l.ledger.push('\n');
        }
        l
    }

    /// The H7 stock files are read at their pins; one off its pin, or absent, is refused by name.
    #[test]
    fn a_stock_file_off_its_pin_or_absent_is_refused() {
        let root = std::env::temp_dir().join(format!("aet-4420-stock-{}", std::process::id()));
        let cpus = root.join("platforms/cpus");
        std::fs::create_dir_all(&cpus).unwrap();
        for (path, _) in aethelgard_twin::platform::RENODE_FILES {
            std::fs::copy(Path::new(STOCK).join(path), root.join(path)).unwrap();
        }
        assert_eq!(stock_files(&root).unwrap(), stock());
        let h7 = cpus.join("stm32h7.repl");
        let mut text = std::fs::read_to_string(&h7).unwrap();
        text.push('\n');
        std::fs::write(&h7, text).unwrap();
        assert_eq!(
            stock_files(&root).unwrap_err(),
            "platforms/cpus/stm32h7.repl is not at its pin"
        );
        std::fs::remove_file(&h7).unwrap();
        assert!(stock_files(&root).is_err());
        std::fs::remove_dir_all(&root).unwrap();
    }

    /// Plant (a): a release that only adds a second family's member moves no H7 entry, so no H7 header or verdict
    /// (`INV-08`); its file is among the restate files `bind` holds.
    #[test]
    fn plant_a_an_added_family_moves_no_h7_entry() {
        let base = fixture_release(&ROWS);
        let added = second_family(fixture_release(&ROWS), "GuardedSTM32F4_RCC");
        assert!(
            aethelgard_twin::tviburi::restates(&added.manifest)
                .iter()
                .any(|(f, _)| *f == "stm32f4-rcc-restate.repl")
        );
        let (a, b) = (entries_of(&base), entries_of(&added));
        assert_eq!(moved(&a, &b), Vec::<String>::new());
        // The header the twin's rows make, byte for byte.
        let header = |e: Vec<crate::verdict::TwinEntry>| {
            let mut h = aethelgard_chaos::Header {
                run_id: [1; 16],
                artifacts: Vec::new(),
                tools: vec![("renode".to_owned(), "1.17.0".to_owned())],
                tool_sha256: Vec::new(),
            };
            crate::campaign::twin_rows(
                &mut h,
                &crate::verdict::Twin::Guarded(e),
                Some(&"c".repeat(64)),
            )
            .unwrap();
            let mut bytes = Vec::new();
            aethelgard_chaos::cbor::encode(&h.to_value(), &mut bytes);
            bytes
        };
        assert_eq!(header(a), header(b));
    }

    /// Plant (b): one H7 member's file, or one of its rows, moves that member's entry, and nothing else.
    #[test]
    fn plant_b_an_h7_members_file_or_row_moves_it() {
        let base = entries_of(&fixture_release(&ROWS));
        let mut edited = fixture_release(&ROWS);
        let usart = "stm32h7-usart-restate.repl";
        let at = edited
            .restates
            .iter()
            .position(|(n, _)| n == usart)
            .unwrap();
        let old = crate::input::hex(Sha256::digest(edited.restates[at].1.as_bytes()));
        edited.restates[at].1.push_str("// edited\n");
        let new = crate::input::hex(Sha256::digest(edited.restates[at].1.as_bytes()));
        edited.manifest = edited.manifest.replace(&old, &new);
        assert_eq!(
            moved(&base, &entries_of(&edited)),
            ["tviburi-file:GuardedSTM32F7_USART"]
        );
        let row = USART.replace("U1", "U2");
        let rows = [RCC, &row, USART_MODEL, SPI, NVIC, TAG, CANNED];
        assert_eq!(
            moved(&base, &entries_of(&fixture_release(&rows))),
            ["tviburi-rows:GuardedSTM32F7_USART"]
        );
    }

    /// Plant (c): `Tviburi.cs`'s code, or its template, moves its entry, which every guarded run loads: every
    /// guarded H7 verdict and header moves (Amendment 1's first limit).
    #[test]
    fn plant_c_the_overlays_code_or_template_moves_every_guarded_run() {
        let base = fixture_release(&ROWS);
        for (line, entry) in [
            (
                "ddf80e616ad51e9649d4b0c89a70631ec8e979688aa6847a7a0f8891fbc0d0d1",
                "tviburi-overlay",
            ),
            (
                "2a90d7e9e0a51983318663016d724bd493073d94a7f3b7be2e85ac721d36cabe",
                "tviburi-template",
            ),
        ] {
            let mut l = fixture_release(&ROWS);
            l.manifest = l.manifest.replace(line, &"f".repeat(64));
            assert_eq!(moved(&entries_of(&base), &entries_of(&l)), [entry]);
        }
    }

    /// Plants (d) and (d2) (AQ2): another family's row on an H7 class, by class, and a stock model row on `usart1`
    /// move the H7 member they fall to (Amendment 1's second limit, made visible).
    #[test]
    fn plant_d_a_row_on_an_h7_class_or_instance_moves_its_member() {
        let base = entries_of(&fixture_release(&ROWS));
        let by_class = r#"{"row":"field","peripheral":"Tviburi.GuardedSTM32F7_USART","register":"USART_CR1","field":"F4ONLY"}"#;
        let on_usart1 = r#"{"row":"model","peripheral":"UART.STM32F4_USART","instances":["usart1"],"guarded_by":"Tviburi.GuardedSTM32F7_USART"}"#;
        for row in [by_class, on_usart1] {
            let mut rows = ROWS.to_vec();
            rows.push(row);
            assert_eq!(
                moved(&base, &entries_of(&fixture_release(&rows))),
                ["tviburi-rows:GuardedSTM32F7_USART"],
                "{row}"
            );
        }
    }

    /// AQ2's second-family reuse plant, its limit stated and not solved: a second family's file that declares an
    /// H7 guard class makes that class's rows fall to two members, and the release is refused by name.
    #[test]
    fn a_second_family_reusing_an_h7_class_is_refused_by_name() {
        let reused = second_family(fixture_release(&ROWS), "GuardedSTM32F7_USART");
        assert_eq!(
            entries(&reused, &loaded(&reused), &stock()).unwrap_err(),
            "ledger line 3: `Tviburi.GuardedSTM32F7_USART` is declared by 2 restate files"
        );
    }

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
