//! `AET-WO-4415c` (c1): a declared neck at emit, before any routing. This
//! engine's router draws no neck yet (c2), so a neck is refused by name
//! (`NeckUndrawn`), never laid wider than declared; a neck at a part with no
//! pad on the class's nets is `NeckPartOffClass`. Sentinel-03 with
//! `VDD_3V3_RF` in a class of its own at 1,000 µm (L-RF2).

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

fn root() -> PathBuf {
    fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap()
}

/// Sentinel-03 with `VDD_3V3_RF` out of `POWER`, in `SUPPLY_RF` at 1,000 µm
/// necked at `parts`; its emit's JSON line and exit code.
fn emit_necked(label: &str, parts: &[&str]) -> (i32, Value) {
    let mut v: Value =
        serde_json::from_slice(&fs::read(root().join("examples/sentinel-03.json")).unwrap())
            .unwrap();
    for c in v["net_classes"].as_array_mut().unwrap() {
        if let Some(nets) = c["nets"].as_array_mut() {
            nets.retain(|n| n != "VDD_3V3_RF");
        }
    }
    v["net_classes"].as_array_mut().unwrap().push(json!({
        "name": "SUPPLY_RF", "track_width_um": 1000, "via": null, "nets": ["VDD_3V3_RF"],
        "neck": {"width_um": 200, "max_length_um": 1500, "parts": parts}
    }));
    let dir = std::env::temp_dir().join(format!("aet-4415c-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let spec = dir.join("spec.json");
    fs::write(&spec, serde_json::to_vec_pretty(&v).unwrap()).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_aethelgard"))
        .args(["emit", "--file"])
        .arg(&spec)
        .arg("--out")
        .arg(dir.join("out"))
        .current_dir(root())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let written = dir.join("out/sentinel-03.kicad_pcb").exists();
    let _ = fs::remove_dir_all(&dir);
    assert!(!written, "a refused emit writes no board");
    let line = String::from_utf8(out.stdout).unwrap();
    (
        out.status.code().unwrap(),
        serde_json::from_str(line.trim()).unwrap(),
    )
}

#[test]
fn a_declared_neck_is_refused_undrawn_naming_its_class_and_parts() {
    let (code, v) = emit_necked("undrawn", &["U31"]);
    assert_ne!(code, 0, "{v}");
    assert_eq!(v["error"]["kind"], "NeckUndrawn", "{v}");
    assert_eq!(v["error"]["id"], "SUPPLY_RF", "{v}");
    assert!(
        v["error"]["message"].as_str().unwrap().contains("U31"),
        "{v}"
    );
}

#[test]
fn a_neck_at_a_part_off_its_class_is_refused_by_name() {
    // U4, the flash, has no pad on VDD_3V3_RF
    let (code, v) = emit_necked("off", &["U31", "U4"]);
    assert_ne!(code, 0, "{v}");
    assert_eq!(v["error"]["kind"], "NeckPartOffClass", "{v}");
    assert!(
        v["error"]["message"].as_str().unwrap().contains("`U4`"),
        "{v}"
    );
}
