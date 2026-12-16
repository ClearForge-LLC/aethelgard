//! `AET-WO-4415c`: a declared neck at emit. The router draws it (c2): on
//! Sentinel-03 with `VDD_3V3_RF` in a class of its own at 1,000 µm (L-RF2),
//! necked at U31, the board reads back as KiCad's rule judges it. A neck at
//! a part with no pad on the class's nets is refused before routing,
//! `NeckPartOffClass` (c1).

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

fn root() -> PathBuf {
    fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap()
}

/// Sentinel-03, whose `SUPPLY_RF` class holds `VDD_3V3_RF` at 1,000 µm
/// (L-RF2, adopted at `AET-WO-4423` A1), necked at `parts`; its emit's exit
/// code and JSON line, and the board it wrote with the specification, if any.
fn emit_necked(label: &str, parts: &[&str]) -> (i32, Value, Option<(String, Value)>) {
    let mut v: Value =
        serde_json::from_slice(&fs::read(root().join("examples/sentinel-03.json")).unwrap())
            .unwrap();
    let classes = v["net_classes"].as_array_mut().unwrap();
    let mut rf: Vec<_> = classes
        .iter_mut()
        .filter(|c| c["name"] == "SUPPLY_RF")
        .collect();
    assert_eq!(rf.len(), 1);
    assert_eq!(
        (
            &rf[0]["nets"],
            &rf[0]["track_width_um"],
            &rf[0]["neck"]["parts"]
        ),
        (&json!(["VDD_3V3_RF"]), &json!(1000), &json!(["U31"])),
        "the committed class"
    );
    rf[0]["neck"]["parts"] = json!(parts);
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
    let board = fs::read_to_string(dir.join("out/sentinel-03.kicad_pcb")).ok();
    let _ = fs::remove_dir_all(&dir);
    let code = out.status.code().unwrap();
    assert_eq!(board.is_some(), code == 0, "a refused emit writes no board");
    let line = String::from_utf8(out.stdout).unwrap();
    (
        code,
        serde_json::from_str(line.trim()).unwrap(),
        board.map(|b| (b, v)),
    )
}

/// c2 (the 2026-11-29T22:46Z ruling): the neck is drawn at U31 pad 14
/// alone, one track at 0.2 mm straight out of the pad's centre and under its
/// 1.5 mm, and every other `VDD_3V3_RF` track at 1 mm; the board reads back
/// through `extract`'s reader, which judges each track's width where KiCad's
/// courtyard rule does, and the neck's length.
#[test]
fn sentinel_03_draws_its_rf_neck_at_u31_and_reads_back_as_kicad_judges_it() {
    let (code, v, board) = emit_necked("drawn", &["U31"]);
    assert_eq!(code, 0, "{v}");
    let (text, spec) = board.unwrap();
    let spec: aethelgard_ir::Specification = serde_json::from_value(spec).unwrap();
    let stack = aethelgard_eda::stack::Stack::of(&spec).unwrap();
    let read =
        aethelgard_eda::extract::read(&text, &stack).unwrap_or_else(|e| panic!("{}", e.message));
    let rf: Vec<_> = read
        .routed
        .segments
        .iter()
        .filter(|s| s.net == "VDD_3V3_RF")
        .collect();
    let necked: Vec<_> = rf.iter().filter(|s| s.width_nm == 200_000).collect();
    assert_eq!(necked.len(), 1, "{necked:?}");
    let u31 = read
        .board
        .parts
        .iter()
        .find(|p| p.reference == "U31")
        .unwrap();
    let pad = u31.pads.iter().find(|p| p.number == "14").unwrap();
    let r = pad.rect;
    assert_eq!(
        necked[0].start,
        ((r.x0 + r.x1) / 2, (r.y0 + r.y1) / 2),
        "{necked:?}"
    );
    let (dx, dy) = (
        necked[0].end.0 - necked[0].start.0,
        necked[0].end.1 - necked[0].start.1,
    );
    assert!(dx == 0 || dy == 0, "straight: {necked:?}");
    assert!(dx.abs() + dy.abs() <= 1_500_000, "{necked:?}");
    assert!(
        rf.iter()
            .all(|s| s.width_nm == 200_000 || s.width_nm == 1_000_000),
        "{rf:?}"
    );
}

/// c2, (A) as a check (20:31Z): U31 pad 14 needs a neck its class does not
/// declare there, so the emit is refused by name, naming the part and pad.
#[test]
fn a_neck_the_board_needs_at_an_unlisted_part_is_refused_by_name() {
    let (code, v, _) = emit_necked("undeclared", &["U30"]);
    assert_ne!(code, 0, "{v}");
    assert_eq!(v["error"]["kind"], "NeckUndeclared", "{v}");
    assert_eq!(v["error"]["id"], "SUPPLY_RF", "{v}");
    assert!(
        v["error"]["message"]
            .as_str()
            .unwrap()
            .contains("`U31` pad 14"),
        "{v}"
    );
}

#[test]
fn a_neck_at_a_part_off_its_class_is_refused_by_name_before_routing() {
    // U4, the flash, has no pad on VDD_3V3_RF; refused before routing, which
    // on Sentinel-03 takes over a minute
    let t = std::time::Instant::now();
    let (code, v, _) = emit_necked("off", &["U31", "U4"]);
    assert!(t.elapsed().as_secs() < 30, "{:?}", t.elapsed());
    assert_ne!(code, 0, "{v}");
    assert_eq!(v["error"]["kind"], "NeckPartOffClass", "{v}");
    assert!(
        v["error"]["message"].as_str().unwrap().contains("`U4`"),
        "{v}"
    );
}
