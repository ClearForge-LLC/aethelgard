//! `AET-WO-4100`, tier 1 (no tool runs): a specification declares 2 or 4
//! copper layers, its stackup and its rules, and the writer, the router, the
//! reader and extraction follow that declaration and never the board's own
//! claims. The KiCad half (DRC, the package) is `stackups_tier2.rs`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

const SPEC: &str = "examples/sentinel-01-minimal.json";
const FOUR: &str = "crates/aethelgard-cli/tests/fixtures/four-layer.json";
const D1: &str = "crates/aethelgard-cli/tests/fixtures/d1-24-i2c.json";

fn root() -> PathBuf {
    fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap()
}

fn scratch(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("aet-4100-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(args: &[&str]) -> (i32, Value) {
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

fn load(path: &str) -> Value {
    serde_json::from_slice(&fs::read(root().join(path)).unwrap()).unwrap()
}

/// Writes `spec` into `dir` and returns its path.
fn write_spec(dir: &Path, name: &str, spec: &Value) -> String {
    let path = dir.join(name);
    fs::write(&path, serde_json::to_vec_pretty(spec).unwrap()).unwrap();
    path.to_str().unwrap().to_owned()
}

/// `emit` of `spec` into `dir`: the exit code, the verdict and the board text.
fn emit(dir: &Path, spec: &str) -> (i32, Value, String) {
    let out = dir.join("out");
    let (code, v) = run(&["emit", "--file", spec, "--out", out.to_str().unwrap()]);
    let board = match v["board"]["path"].as_str() {
        Some(p) => fs::read_to_string(p).unwrap(),
        None => String::new(),
    };
    (code, v, board)
}

fn extract(dir: &Path, board: &str, spec: &str) -> (i32, Value) {
    let path = dir.join("judged.kicad_pcb");
    fs::write(&path, board).unwrap();
    run(&["extract", "--board", path.to_str().unwrap(), "--spec", spec])
}

#[test]
fn a_version_one_specification_is_refused_by_name() {
    let dir = scratch("v1");
    let mut v1 = load(SPEC);
    v1["schema_version"] = json!(1);
    v1.as_object_mut().unwrap().remove("board");
    let path = write_spec(&dir, "v1.json", &v1);
    for sub in ["validate", "emit"] {
        let args: Vec<&str> = if sub == "validate" {
            vec![sub, "--file", &path]
        } else {
            vec![sub, "--file", &path, "--out", "/nonexistent-aet-4100"]
        };
        let (code, v) = run(&args);
        assert_eq!(code, 2, "{sub}: {v}");
        assert_eq!(v["error"]["kind"], "UnsupportedSchemaVersion", "{sub}: {v}");
        let want = format!("not {}", aethelgard_ir::SPECIFICATION_SCHEMA_VERSION);
        assert!(v["error"]["message"].as_str().unwrap().contains(&want));
    }
    fs::remove_dir_all(&dir).unwrap();
}

/// `AET-WO-1215`: an older specification's refusal lists every version
/// change it lacks in `error.entries`, one row each with its work order and
/// paths, from every command that prints the refusal body; a newer one, and
/// version 0, are refused as before, with no `entries` key at all.
#[test]
fn an_older_specification_lists_every_change_it_lacks() {
    let dir = scratch("entries");
    for (version, rows) in [
        (
            20,
            vec![
                21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37,
            ],
        ),
        (1, (2..=37).collect()),
        (aethelgard_ir::SPECIFICATION_SCHEMA_VERSION + 1, vec![]),
        (0, vec![]),
    ] {
        let mut v = load(SPEC);
        v["schema_version"] = json!(version);
        let path = write_spec(&dir, &format!("v{version}.json"), &v);
        for args in [
            vec!["validate", "--file", &path],
            vec!["solve", "--file", &path],
            vec!["emit", "--file", &path, "--out", "/nonexistent-aet-1215"],
            vec!["verify", "--spec", &path],
        ] {
            let (code, r) = run(&args);
            assert_eq!(code, 2, "{args:?}: {r}");
            let e = &r["error"];
            assert_eq!(e["kind"], "UnsupportedSchemaVersion", "{args:?}: {r}");
            assert_eq!(e["id"], Value::Null);
            if rows.is_empty() {
                assert_eq!(
                    *e,
                    json!({"kind": "UnsupportedSchemaVersion", "id": null,
                           "message": format!("schema_version is {version}, not {}", aethelgard_ir::SPECIFICATION_SCHEMA_VERSION)}),
                    "{args:?}"
                );
                continue;
            }
            let entries = e["entries"].as_array().unwrap();
            let got: Vec<u64> = entries
                .iter()
                .map(|x| x["version"].as_u64().unwrap())
                .collect();
            assert_eq!(
                got,
                rows.iter().map(|&n| n as u64).collect::<Vec<_>>(),
                "{args:?}"
            );
            for x in entries {
                let keys: Vec<&str> = x.as_object().unwrap().keys().map(String::as_str).collect();
                assert_eq!(
                    keys,
                    [
                        "optional",
                        "removed",
                        "replaced",
                        "requires",
                        "rules",
                        "version",
                        "work_order"
                    ],
                    "{x}"
                );
            }
            if version == 20 {
                assert_eq!(entries[0]["work_order"], "AET-WO-1210");
                assert_eq!(entries[0]["optional"], json!(["board.drawn"]));
                assert_eq!(entries[2]["work_order"], "AET-WO-4240b");
            }
            if version == 1 {
                assert_eq!(
                    entries[18]["replaced"],
                    json!([{"path": "mcu.hse_hz", "by": "mcu.hse"}])
                );
            }
            assert!(
                e["message"].as_str().unwrap().starts_with(&format!(
                    "schema_version is {version}, not {}; ",
                    aethelgard_ir::SPECIFICATION_SCHEMA_VERSION
                )),
                "{e}"
            );
        }
    }
    fs::remove_dir_all(&dir).unwrap();
}

/// The four-layer fixture (OSH Park's published stackup, ruled D2) is the
/// board it declares: KiCad's inner layers, a GND plane on In1.Cu and the
/// domain's plane on In2.Cu, both unfilled, no B.Cu zone, through vias, the
/// declared thickness. Extraction passes with the dielectric stated.
#[test]
fn the_four_layer_board_is_the_declared_one_and_extracts() {
    let dir = scratch("four");
    let (code, v, board) = emit(&dir, FOUR);
    assert_eq!(code, 0, "{v}");
    for want in [
        "\t\t(0 \"F.Cu\" signal)\n\t\t(4 \"In1.Cu\" signal)\n\t\t(6 \"In2.Cu\" signal)\n\t\t(2 \"B.Cu\" signal)\n",
        "(thickness 1.6)",
        "(net \"GND\")\n\t\t(layer \"In1.Cu\")",
        "(net \"VDD_3V3\")\n\t\t(layer \"In2.Cu\")",
    ] {
        assert!(board.contains(want), "{want}");
    }
    assert_eq!(board.matches("\t(zone\n").count(), 2);
    assert!(!board.contains("\t(zone\n\t\t(net \"GND\")\n\t\t(layer \"B.Cu\")"));
    assert!(
        !board.contains("(filled_polygon"),
        "planes are emitted unfilled"
    );
    for via in board.split("\t(via\n").skip(1) {
        assert!(via.contains("(layers \"F.Cu\" \"B.Cu\")"), "{via}");
    }
    // No track on an inner layer. A plane net's tracks are F.Cu stubs from a
    // pad to its via; none runs on B.Cu, which is routing copper only.
    for seg in board.split("\t(segment\n").skip(1) {
        let seg = seg.split("\n\t)").next().unwrap();
        assert!(!seg.contains("In1.Cu") && !seg.contains("In2.Cu"), "{seg}");
        if seg.contains("(net \"VDD_3V3\")") || seg.contains("(net \"GND\")") {
            assert!(seg.contains("(layer \"F.Cu\")"), "{seg}");
        }
    }
    let (code, x) = extract(&dir, &board, FOUR);
    assert_eq!(code, 0, "{x}");
    assert_eq!(x["verdict"], "pass");
    let conditions: Vec<&str> = x["conditions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap())
        .collect();
    assert!(conditions.contains(
        &"each dielectric at least its declared minimum: F.Cu to In1.Cu 0.179 mm, In1.Cu to In2.Cu 0.891 mm, In2.Cu to B.Cu 0.179 mm"
    ));
    assert!(conditions.contains(
        &"finished copper at most 70 um thick; finished board from 1.25 mm to 1.851 mm thick"
    ));
    // Measured with the integer path (FEEDBACK §2): evidence for Sentinel-02.
    // AET-WO-1307 (its FEEDBACK, K1 and K2): the escape and the order moved
    // the fixture's copper; were 45_857 and 48_827. AET-WO-4300g (the MCU's
    // support network on the board): were 49_641, 45_671, 15_264 and 16_439.
    let bounds: Vec<(String, u64)> = x["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            (
                l["net"].as_str().unwrap().to_owned(),
                l["c_bound_femtofarads"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        bounds,
        [
            ("I2C_SDA".to_owned(), 44_924),
            ("I2C_SCL".to_owned(), 48_334),
            // `AET-WO-4300c`: SCK and MOSI, the flash's pin at 8 pF; on
            // AET-WO-1307's routes (were 18_470 and 17_114).
            ("SPI_SCK".to_owned(), 16_656),
            ("SPI_MOSI".to_owned(), 17_729)
        ],
        "re-measure FEEDBACK §2 (and AET-WO-4300c's) before changing this line"
    );
    fs::remove_dir_all(&dir).unwrap();
}

/// The reader follows the specification, never the board (ruling, further
/// requirements; `RUL-03`): a board whose copper layers, plane nets or
/// thickness disagree with the declaration is refused by name, and an
/// inner-layer track where a plane is declared is refused.
#[test]
fn the_reader_refuses_a_board_that_disagrees_with_the_specification() {
    let dir = scratch("disagree");
    let (code, v, four) = emit(&dir, FOUR);
    assert_eq!(code, 0, "{v}");
    let ref_dir = dir.join("ref");
    fs::create_dir_all(&ref_dir).unwrap();
    let (code, v, two) = emit(&ref_dir, SPEC);
    assert_eq!(code, 0, "{v}");
    let kind = |board: &str, spec: &str| {
        let (code, v) = extract(&dir, board, spec);
        assert_eq!(code, 3, "{v}");
        v["error"]["kind"].as_str().unwrap().to_owned()
    };
    // Each board against the other's specification.
    assert_eq!(kind(&four, SPEC), "LayersDisagree");
    assert_eq!(kind(&two, FOUR), "LayersDisagree");
    // A plane on the wrong net; a plane dropped; a zone on B.Cu at 4 layers.
    let swapped = four.replace(
        "(net \"VDD_3V3\")\n\t\t(layer \"In2.Cu\")",
        "(net \"GND\")\n\t\t(layer \"In2.Cu\")",
    );
    assert_ne!(swapped, four);
    assert_eq!(kind(&swapped, FOUR), "PlanesDisagree");
    let moved = four.replace(
        "(net \"VDD_3V3\")\n\t\t(layer \"In2.Cu\")",
        "(net \"VDD_3V3\")\n\t\t(layer \"B.Cu\")",
    );
    assert_eq!(kind(&moved, FOUR), "PlanesDisagree");
    // A thickness the specification does not declare.
    let thick = four.replace("(thickness 1.6)", "(thickness 1.2)");
    assert_eq!(kind(&thick, FOUR), "ThicknessDisagrees");
    // A layer table renamed (KiCad reads copper by id).
    let renamed = four.replace("(4 \"In1.Cu\" signal)", "(4 \"In1.Cu\" power)");
    assert_eq!(kind(&renamed, FOUR), "LayersDisagree");
    // An inner-layer track where the specification declares a plane.
    let track = four.replacen(
        "\t(via\n",
        "\t(segment\n\t\t(start 80 80)\n\t\t(end 81 80)\n\t\t(width 0.2)\n\t\t(layer \"In1.Cu\")\n\t\t(net \"/I2C_SDA\")\n\t\t(uuid \"00000000-0000-0000-0000-000000004100\")\n\t)\n\t(via\n",
        1,
    );
    let (code, v) = extract(&dir, &track, FOUR);
    assert_eq!(code, 3, "{v}");
    assert!(
        v["error"]["message"].as_str().unwrap().contains("In1.Cu"),
        "{v}"
    );
    fs::remove_dir_all(&dir).unwrap();
}

/// 1302 B10 (ruled D3): the reviewer's `D1` (24 I2C devices, short
/// references) routes at 4 layers, and since `AET-WO-1307`'s inward escape
/// (K1) at 2 as well, where `4100` measured it failing closed. `D3` (the same
/// with 4 SPI buses of 3 flashes), which failed closed at 4, now routes there:
/// `escape_tier1.rs`.
#[test]
fn d1_routes_at_four_layers_and_at_two() {
    let dir = scratch("d1");
    let (code, v, board) = emit(&dir, D1);
    assert_eq!(code, 0, "{v}");
    assert!(board.contains("(4 \"In1.Cu\" signal)"));
    // `AET-WO-4300c`, ruled D1: the fixture's declarations are true. Every
    // line, its eight I2C lines and its SCK and MOSI, is within its declared
    // bound on its own routed board. No number is pinned: `1307` reroutes D1.
    let (code, x) = extract(&dir, &board, D1);
    assert_eq!(code, 0, "{x}");
    let lines = x["lines"].as_array().unwrap();
    assert_eq!(lines.len(), 10, "{x}");
    for l in lines {
        assert_eq!(l["verdict"], "pass", "{l}");
        assert!(l["c_bound_femtofarads"].as_u64() <= l["declared_femtofarads"].as_u64());
    }
    let mut two = load(D1);
    two["board"] = load(SPEC)["board"].clone();
    let path = write_spec(&dir, "d1-two.json", &two);
    let two_dir = dir.join("two");
    fs::create_dir_all(&two_dir).unwrap();
    let (code, v, board) = emit(&two_dir, &path);
    assert_eq!(code, 0, "{v}");
    assert!(!board.contains("In1.Cu"));
    fs::remove_dir_all(&dir).unwrap();
}

/// The rules field (ruled): the router routes with the declared track width
/// and the reader requires it; a width or clearance the reference's parts
/// cannot meet fails closed rather than being built at the floor.
#[test]
fn the_declared_rules_are_the_ones_routed() {
    let dir = scratch("rules");
    let mut wide = load(FOUR);
    wide["board"]["rules"]["track_width_um"] = json!(210);
    let path = write_spec(&dir, "w210.json", &wide);
    let (code, v, board) = emit(&dir, &path);
    assert_eq!(code, 0, "{v}");
    let tracks: Vec<&str> = board.split("\t(segment\n").skip(1).collect();
    assert!(!tracks.is_empty());
    for t in &tracks {
        assert!(t.contains("(width 0.21)"), "{t}");
    }
    let (code, x) = extract(&dir, &board, &path);
    assert_eq!(code, 0, "{x}");
    // The same board judged by the floor's width is refused.
    let (code, x) = extract(&dir, &board, FOUR);
    assert_eq!(code, 3, "{x}");
    // A clearance the LQFP's own 0.2 mm pad gaps break fails closed.
    let mut wider = load(SPEC);
    wider["board"]["rules"]["clearance_um"] = json!(250);
    let path = write_spec(&dir, "c250.json", &wider);
    let out = dir.join("c250");
    fs::create_dir_all(&out).unwrap();
    let (code, v, _) = emit(&out, &path);
    assert_eq!(code, 2, "{v}");
    assert_eq!(v["error"]["kind"], "Unroutable", "{v}");
    fs::remove_dir_all(&dir).unwrap();
}

/// Ruled D5: on the reference (a 200 µm dielectric, `h = S`), today's integer
/// path and the cap path give equal integers for every term of every line.
#[test]
fn the_old_and_new_paths_agree_on_the_reference() {
    use aethelgard_eda::{extract, stack::Stack};
    let bytes = fs::read(root().join(SPEC)).unwrap();
    let spec: aethelgard_ir::Specification = serde_json::from_slice(&bytes).unwrap();
    spec.validate().unwrap();
    let table = aethelgard_svd_hal::pin_table(&spec.mcu.part).unwrap();
    let solved = aethelgard_ir::solve(&spec, &table, &"0".repeat(64)).unwrap();
    let lines = extract::lines(&spec, &solved, &table).unwrap();
    let dir = scratch("paths");
    let (code, v, board) = emit(&dir, SPEC);
    assert_eq!(code, 0, "{v}");
    let stack = Stack::of(&spec).unwrap();
    let read = extract::read(&board, &stack).unwrap();
    let old = extract::bound(&read, &lines).unwrap();
    let new = extract::bound_by_cap_path(&read, &lines).unwrap();
    assert_eq!(old, new);
    assert_eq!(
        old.iter()
            .map(|l| l.c_bound_femtofarads)
            .collect::<Vec<_>>(),
        // AET-WO-1307 K2 (ruled): the reference's routed board changed with
        // the inward escape, order B and the courtyard rule; was
        // [46_800, 58_235, 18_521, 17_188] (AET-WO-1305 §3, AET-WO-4300c).
        // AET-WO-4300b: the console's nets reroute SCK and MOSI; SPI was
        // [16_972, 13_772] (extract_tier1 says how).
        [43_317, 46_927, 16_498, 17_023],
        "the reference's bounds (AET-WO-1305 §3, AET-WO-4300c, AET-WO-1307 K2) moved"
    );
    fs::remove_dir_all(&dir).unwrap();
}

/// The reference declares today's two-layer board (ruled D5), and this is
/// the literal `aethelgard_eda::stack::reference()` the eda unit tests use.
#[test]
fn the_reference_declares_todays_two_layer_board() {
    use aethelgard_eda::stack::{Stack, Thickness};
    let spec: aethelgard_ir::Specification =
        serde_json::from_slice(&fs::read(root().join(SPEC)).unwrap()).unwrap();
    spec.validate().unwrap();
    let s = Stack::of(&spec).unwrap();
    let thickness_source = "AET-WO-1305 conditions: 1.6 mm declared; 0.34 mm = 2 x 70 um + 0.2 mm; 2.0 mm = 1.6 mm + 25 %";
    assert_eq!(
        s,
        Stack {
            fanout: aethelgard_eda::route::Fanout::default(),
            senses: vec![],
            via_nm: aethelgard_eda::route::VIA_NM,
            drill_nm: aethelgard_eda::route::DRILL_NM,
            bounded: vec![
                "/I2C_SDA".into(),
                "/I2C_SCL".into(),
                "/SPI_SCK".into(),
                "/SPI_MOSI".into(),
            ],
            notes: vec![],
            copper: vec!["F.Cu".into(), "B.Cu".into()],
            planes: vec![],
            thickness: Thickness {
                nominal_nm: 1_600_000,
                min_nm: 340_000,
                max_nm: 2_000_000,
                source: thickness_source.into(),
            },
            dielectrics: vec![(
                "F.Cu".into(),
                "B.Cu".into(),
                200_000,
                "implied: the finished minimum 340 um less twice the copper maximum 70 um".into(),
            )],
            dielectric_max_nm: vec![None],
            copper_max_nm: 70_000,
            copper_source: "AET-WO-1305 condition: twice KiCad's default 35 um (2 oz)".into(),
            permittivity_permille: 5400,
            permittivity_source: "the IPC-4101 FR-4 maximum, specified at 1 MHz".into(),
            clearance_nm: 200_000,
            width_nm: 200_000,
            classes: vec![],
            pairs: vec![],
            oscillator: vec![],
            joins: vec![],
            thermal: vec![],
            imus: vec![],
            pours: vec![],
            exits: vec![],
            junction: None,
            regions: Vec::new(),
            power_ground: None,
            envelope: None,
        }
    );
}

/// Adversarial A1 (`AET-WO-4100` §5.1): `check drc --spec` judges the board
/// against the declared board before any tool runs, so a board that is not
/// the specification's is refused by name, whatever KiCad would say: the
/// 2-layer reference under the 4-layer specification and the reverse, the
/// planes swapped, and a GND via made blind or micro.
#[test]
fn check_drc_with_spec_refuses_a_board_that_is_not_the_declared_one() {
    let dir = scratch("drc-declared");
    let (code, v, four) = emit(&dir, FOUR);
    assert_eq!(code, 0, "{v}");
    let ref_dir = dir.join("ref");
    fs::create_dir_all(&ref_dir).unwrap();
    let (code, v, two) = emit(&ref_dir, SPEC);
    assert_eq!(code, 0, "{v}");
    let drc = |board: &str, spec: &str| {
        let path = dir.join("judged.kicad_pcb");
        fs::write(&path, board).unwrap();
        let (code, v) = run(&[
            "check",
            "drc",
            "--board",
            path.to_str().unwrap(),
            "--spec",
            spec,
        ]);
        assert_eq!(code, 3, "{v}");
        v["error"]["kind"].as_str().unwrap().to_owned()
    };
    assert_eq!(drc(&two, FOUR), "LayersDisagree");
    assert_eq!(drc(&four, SPEC), "LayersDisagree");
    let swapped = four
        .replace(
            "(net \"GND\")\n\t\t(layer \"In1.Cu\")",
            "(net \"GND\")\n\t\t(layer \"In9\")",
        )
        .replace(
            "(net \"VDD_3V3\")\n\t\t(layer \"In2.Cu\")",
            "(net \"VDD_3V3\")\n\t\t(layer \"In1.Cu\")",
        )
        .replace(
            "(net \"GND\")\n\t\t(layer \"In9\")",
            "(net \"GND\")\n\t\t(layer \"In2.Cu\")",
        );
    assert_ne!(swapped, four);
    assert_eq!(drc(&swapped, FOUR), "PlanesDisagree");
    for kind in ["blind", "micro"] {
        let typed = four.replacen("\t(via\n", &format!("\t(via {kind}\n"), 1);
        assert_eq!(drc(&typed, FOUR), "ViaNotThrough", "{kind}");
    }
    let skipping = four.replacen(
        "(layers \"F.Cu\" \"B.Cu\")",
        "(layers \"F.Cu\" \"In1.Cu\")",
        1,
    );
    assert_eq!(drc(&skipping, FOUR), "ViaNotThrough");
    // `extract` refuses the same boards.
    let (code, x) = extract(&dir, &four.replacen("\t(via\n", "\t(via blind\n", 1), FOUR);
    assert_eq!(code, 3, "{x}");
    fs::remove_dir_all(&dir).unwrap();
}

// ---- `AET-WO-1323` ----

/// `spec`'s emitted board as the router reads it.
fn routed_board(label: &str, spec: &str) -> aethelgard_eda::route::Board {
    let dir = scratch(label);
    let (code, v, text) = emit(&dir, spec);
    assert_eq!(code, 0, "{label}: {v}");
    let spec: aethelgard_ir::Specification = serde_json::from_value(load(spec)).unwrap();
    let stack = aethelgard_eda::stack::Stack::of(&spec).unwrap();
    let tree = aethelgard_eda::strict::board(&text).unwrap();
    let (board, _) = aethelgard_eda::route::read(&tree, &stack).unwrap();
    fs::remove_dir_all(&dir).unwrap();
    board
}

/// D1: the heaviest committed specification's routing (§1.1:
/// `sentinel-02-power`, 119.0 M; 136.2 M with `AET-WO-1324`'s charges for
/// seeds, the nearest-pad index and the final check) does at most half the
/// work the bound allows, the margin stated with `route::WORK`.
#[test]
fn the_heaviest_committed_board_routes_within_half_the_work_bound() {
    use aethelgard_eda::route;
    let spec = "crates/aethelgard-ir/tests/fixtures/sentinel-02-power.json";
    let board = routed_board("heaviest", spec);
    let (_, work) = route::route_measured(&board, route::Rung::TODAY, route::WORK).unwrap();
    assert!(2 * work <= route::WORK, "{work}");
}

/// D2 (`1310` D3's U1): d3 with every part of at most 8 pads shifted by
/// seed 13's whole-pitch offsets (`spike/1323/u1hunt.rs`) routes only when
/// a soft search's hop is judged on the hard maps, as the search judged it;
/// with bans alone it is refused (`/SCK2 … after 500 rip-ups`). Seed 16 is
/// the reverse trade (FEEDBACK).
#[test]
fn a_shifted_d3_routes_with_its_soft_hops_judged_on_the_hard_maps() {
    use aethelgard_eda::route;
    let mix = |mut z: u64| {
        z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    };
    let mut board = routed_board(
        "d3-13",
        "crates/aethelgard-cli/tests/fixtures/d3-24-i2c-12-spi.json",
    );
    let mut z = 13 * 7919 + 1;
    for p in &mut board.parts {
        z = mix(z);
        if p.pads.len() > 8 {
            continue;
        }
        let dx = ((z % 9) as i64 - 4) * 125_000;
        let dy = (((z >> 16) % 9) as i64 - 4) * 125_000;
        let shift = |r: &mut aethelgard_eda::pcb::Rect| {
            *r = aethelgard_eda::pcb::Rect {
                x0: r.x0 + dx,
                y0: r.y0 + dy,
                x1: r.x1 + dx,
                y1: r.y1 + dy,
            };
        };
        p.pads.iter_mut().for_each(|pad| shift(&mut pad.rect));
        p.keepouts.iter_mut().for_each(|k| shift(&mut k.rect));
        for e in &mut p.courtyard {
            *e = ((e.0.0 + dx, e.0.1 + dy), (e.1.0 + dx, e.1.1 + dy));
        }
    }
    route::route(&board).unwrap();
}
