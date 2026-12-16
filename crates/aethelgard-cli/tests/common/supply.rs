//! `AET-WO-4415c` c1 (ruled 2026-11-30T02:17Z): the supply gate's CLI helpers, shared by
//! `supply_tier1` (Sentinel-03's board) and `supply_four_layer_tier1` (s024l's), split so each
//! board family is its own block in the tools shards (FEEDBACK F14).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

pub const S03: &str = "examples/sentinel-03.json";

pub fn root() -> PathBuf {
    fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap()
}

pub fn scratch(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("aet-1303b-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

pub fn run(args: &[&str]) -> (i32, Value) {
    let out = Command::new(env!("CARGO_BIN_EXE_aethelgard"))
        .args(args)
        .current_dir(root())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert_eq!(stdout.lines().count(), 1, "{stdout}");
    (
        out.status.code().unwrap(),
        serde_json::from_str(&stdout).unwrap(),
    )
}

/// The gate's inputs, as a specification declares them.
/// A bound's `cites` is kept: a stackup that declares a fabricator (Sentinel-03
/// since `AET-WO-4300k` (b)) refuses an uncited bound.
pub fn gated(mut v: Value, limit_mv: u32) -> Value {
    let st = &mut v["board"]["stackup"];
    for (key, value, source) in [
        (
            "outer_copper_min_um",
            30,
            "test: 1 oz foil plus plating, at least",
        ),
        ("plane_copper_min_um", 15, "test: 1/2 oz foil, at least"),
        (
            "plating_min_um",
            18,
            "test: the fabricator's average hole plating",
        ),
        (
            "copper_temperature_max_c",
            125,
            "test: the load's junction maximum",
        ),
    ] {
        let cites = st[key]["cites"].clone();
        st[key] = json!({"value": value, "source": source});
        if !cites.is_null() {
            st[key]["cites"] = cites;
        }
    }
    // The MCU's supply's limit replaced; any other domain's kept (the radio
    // module's own rail's, `AET-WO-4411`).
    let mut limits =
        vec![json!({"domain": "VDD_3V3", "max_millivolts": limit_mv, "source": "test: the limit"})];
    limits.extend(
        v["power"]["drop_limits"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|l| l["domain"] != "VDD_3V3")
            .cloned(),
    );
    v["power"]["drop_limits"] = Value::Array(limits);
    v
}

pub fn write(label: &str, v: &Value) -> PathBuf {
    let path = scratch(label).join("spec.json");
    fs::write(&path, serde_json::to_string_pretty(v).unwrap()).unwrap();
    path
}

/// The board `emit` writes for `spec`, once per specification file.
pub fn emitted(label: &str, spec: &Path) -> PathBuf {
    let dir = scratch(&format!("{label}-board"));
    let (code, v) = run(&[
        "emit",
        "--file",
        spec.to_str().unwrap(),
        "--out",
        dir.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "{v}");
    fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.extension().is_some_and(|x| x == "kicad_pcb"))
        .unwrap()
}

pub fn s03() -> Value {
    serde_json::from_str(&fs::read_to_string(root().join(S03)).unwrap()).unwrap()
}

/// Sentinel-03's specification as committed before `AET-WO-4423` A1 adopted
/// its ground split (`main`'s `examples/sentinel-03.json` at `cf68de7f`,
/// sha256 `bb01baaf…`), frozen so the refusals and plants only that board
/// reaches keep failing when they should.
pub const UNSPLIT: &str = "crates/aethelgard-cli/tests/fixtures/sentinel-03-unsplit.json";

pub fn unsplit() -> Value {
    serde_json::from_str(&fs::read_to_string(root().join(UNSPLIT)).unwrap()).unwrap()
}

pub fn extract(board: &Path, spec: &Path) -> (i32, Value) {
    run(&[
        "extract",
        "--board",
        board.to_str().unwrap(),
        "--spec",
        spec.to_str().unwrap(),
    ])
}

/// One part's row of the gate's `ran` table (`AET-WO-1609`).
pub fn part<'v>(v: &'v Value, gate: &str) -> &'v Value {
    v["ran"]
        .as_array()
        .and_then(|rows| rows.iter().find(|r| r["gate"] == gate))
        .unwrap_or_else(|| panic!("no `{gate}` row: {v}"))
}

pub fn pins(s: &Value, side: &str) -> Vec<Value> {
    s[side].as_array().unwrap().clone()
}
