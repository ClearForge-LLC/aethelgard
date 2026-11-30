//! The Tviburi release beside Renode (`AET-WO-4417b`): read from
//! `<renode root>/tviburi/` and held to the engine's pin by
//! [`aethelgard_twin::tviburi::bind`]. Each file is read under the CLI's input
//! cap (`RUL-13`), and a missing directory is absent, never a default.

use std::io::Read;
use std::path::Path;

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
    Ok(Found::Bound(Loaded {
        bound,
        // `bind` held the MANIFEST to be UTF-8.
        manifest: String::from_utf8_lossy(&manifest).into_owned(),
        overlay,
        restates,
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
