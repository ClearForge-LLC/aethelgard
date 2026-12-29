//! `AET-WO-4415b` (L-V1 in the router, ruled 2026-11-29T13:56Z): Sentinel-03
//! with `fanout_max_um` declared on `VDD_3V3`, as `AET-WO-4423` A1 adopted
//! it. At 1.5 mm, as committed, the router meets the cap on every pin the
//! supply gate reads, its terminals included, judged on the written board by
//! the gate's own walk. At 1.0 mm, which Sentinel-03 as placed before its
//! ground split could not meet (FEEDBACK F4), the emit refuses `FanoutUnmet`
//! and names each pin over it. That board is the frozen
//! `fixtures/sentinel-03-unsplit.json`; on the split board a 1.0 mm cap
//! refuses earlier, `Unroutable` at `/FLASH_CS` (`spike/4423/RESULTS.md` T1).

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use sha2::Digest;

fn root() -> PathBuf {
    fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap()
}

/// The adopted board, and the one frozen before its ground split.
const S03: &str = "examples/sentinel-03.json";
const UNSPLIT: &str = "crates/aethelgard-cli/tests/fixtures/sentinel-03-unsplit.json";

/// `spec` with `VDD_3V3`'s cap, written to its own scratch directory.
fn capped(spec: &str, cap_um: u32) -> (PathBuf, Value) {
    let mut v: Value = serde_json::from_slice(&fs::read(root().join(spec)).unwrap()).unwrap();
    let d = v["voltage_domains"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|d| d["id"] == "VDD_3V3")
        .unwrap();
    d["fanout_max_um"] = json!(cap_um);
    let dir = std::env::temp_dir().join(format!("aet-4415b-{cap_um}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let spec = dir.join("sentinel-03.json");
    fs::write(&spec, serde_json::to_vec_pretty(&v).unwrap()).unwrap();
    (dir, v)
}

/// Sentinel-03's routed copper, digested (see the 1.5 mm test): the adopted
/// board, whose file hashes to `b650df4d…` (`spike/4423/RESULTS.md` M2;
/// `27e07879…` is T1's reading of this digest). Before `AET-WO-4423` A1 it
/// was the unsplit board with the cap planted, `bb0745e6…`; before
/// `AET-WO-4427` (a), the board without its stitch vias, `5e025b56…`;
/// before `AET-WO-4432` (a), ruled 2026-12-29T06:45Z, the board without its
/// seventh stitch, at (88.625, 86.375), `d42ed64b…`.
const COPPER: &str = "c0333c3667153ed1f0ee71037d5cb7a4a76473f6bfe981c24750f315f0e408d6";

fn emit(dir: &Path) -> (i32, Value) {
    let out = Command::new(env!("CARGO_BIN_EXE_aethelgard"))
        .args(["emit", "--file"])
        .arg(dir.join("sentinel-03.json"))
        .arg("--out")
        .arg(dir.join("out"))
        .current_dir(root())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    (
        out.status.code().unwrap(),
        serde_json::from_str(stdout.trim()).unwrap(),
    )
}

/// The pins a refusal names, `REF.PAD`, in its order.
fn named(message: &str) -> Vec<String> {
    message
        .split(": ")
        .nth(1)
        .unwrap()
        .split("; ")
        .map(|p| p.split(' ').next().unwrap().to_owned())
        .collect()
}

#[test]
fn a_1_5_mm_cap_is_met_on_every_pin_the_gate_reads() {
    let (dir, v) = capped(S03, 1500);
    let committed: Value = serde_json::from_slice(&fs::read(root().join(S03)).unwrap()).unwrap();
    assert_eq!(v, committed, "Sentinel-03 commits the 1.5 mm cap");
    let (code, out) = emit(&dir);
    assert_eq!(code, 0, "{out}");
    let spec: aethelgard_ir::Specification = serde_json::from_value(v).unwrap();
    let stack = aethelgard_eda::stack::Stack::of(&spec).unwrap();
    let text = fs::read_to_string(dir.join("out/sentinel-03.kicad_pcb")).unwrap();
    let read = aethelgard_eda::extract::read(&text, &stack).unwrap();
    let covered = aethelgard_eda::supply::fanout(&spec, &read.board, "U1").unwrap();
    // U1's 26 power pins and both of the gate's terminals
    let pins: Vec<String> = covered
        .iter()
        .map(|c| format!("{}.{}", c.reference, c.pad))
        .collect();
    assert_eq!(pins.len(), 28, "{pins:?}");
    assert!(pins.contains(&"L2.2".to_owned()) && pins.contains(&"U11.1".to_owned()));
    let judged = |cap_um: u32| {
        let at: Vec<_> = covered
            .iter()
            .map(|c| aethelgard_eda::supply::Covered {
                cap_um,
                ..c.clone()
            })
            .collect();
        aethelgard_eda::supply::fanout_unmet(&read.board, &read.routed, &at).unwrap()
    };
    assert!(judged(1500).is_none());
    // the routed copper itself, every track and via as read back (no
    // specification hash in it)
    let copper = format!("{:?}{:?}", read.routed.segments, read.routed.vias);
    let digest: String = sha2::Sha256::digest(copper.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(digest, COPPER, "the capped board's copper moved");
    // the longest exits, 1.25 mm: U1.30 on `VDD_3V3` and U1.16 on `GND`
    assert!(judged(1250).is_none());
    let over = judged(1249).unwrap();
    assert_eq!(over.kind, "FanoutUnmet");
    assert_eq!(named(&over.message), ["U1.30", "U1.16"], "{}", over.message);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_1_0_mm_cap_is_refused_at_emit_naming_each_pin_over_it() {
    let (dir, _) = capped(UNSPLIT, 1000);
    let (code, out) = emit(&dir);
    assert_ne!(code, 0, "{out}");
    let e = &out["error"];
    assert_eq!(e["kind"], "FanoutUnmet", "{out}");
    assert_eq!(e["id"], "VDD_3V3", "{out}");
    // FEEDBACK F4's ten: the second via row a 0.5 mm pitch pair forces
    assert_eq!(
        named(e["message"].as_str().unwrap()),
        [
            "U1.30", "U1.16", "U1.38", "U1.51", "U1.61", "U1.83", "U1.94", "U1.120", "U1.130",
            "U11.1"
        ],
        "{out}"
    );
    assert!(!dir.join("out/sentinel-03.kicad_pcb").exists());
    let _ = fs::remove_dir_all(&dir);
}
