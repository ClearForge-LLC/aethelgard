//! The Tviburi release beside Renode (`AET-WO-4417b`): read from
//! `<renode root>/tviburi/` and held to the engine's pin by
//! [`aethelgard_twin::tviburi::bind`]. Each file is read under the CLI's input
//! cap (`RUL-13`), and a missing directory is absent, never a default.

use std::io::Read;
use std::path::Path;

use aethelgard_twin::tviburi::{self, Bound, Release};

use crate::input::MAX_INPUT_BYTES;

/// What `<root>/tviburi` holds, judged.
pub enum Found {
    /// No release directory there.
    Absent,
    Bound(Bound),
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
    Ok(match tviburi::bind(&release) {
        Ok(b) => Found::Bound(b),
        Err(e) => Found::Unbound(e.to_string()),
    })
}
