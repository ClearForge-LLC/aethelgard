//! The mechanical half of the `INV-01` dependency direction and the `unsafe`
//! forbid: every member opts into the workspace lints and states the forbid at
//! its root, `aethelgard-ir` depends on no other member, and each library
//! crate's files, manifest keys and dependencies are fixed by its own test
//! below. The re-export stub checks retired when the last stub,
//! `aethelgard-evolve`, graduated in `AET-WO-3100`.

use std::fs;
use std::path::{Path, PathBuf};

use toml::{Table, Value};

const MEMBERS: [&str; 11] = [
    "crates/aethelgard-ir",
    "crates/aethelgard-eda",
    "crates/aethelgard-kicad-lib",
    "crates/aethelgard-svd-hal",
    "crates/aethelgard-twin",
    "crates/aethelgard-chaos",
    "crates/aethelgard-evolve",
    "crates/aethelgard-pincheck",
    "crates/aethelgard-hwdef",
    "crates/aethelgard-cli",
    "models/renode",
];

/// The per-crate copies of the root licences (`AET-WO-1800`); the byte-identity
/// check is `package_licences.rs`.
const LICENCE_FILES: [&str; 2] = ["LICENSE-APACHE", "LICENSE-MIT"];

const CHAOS: &str = "crates/aethelgard-chaos";
const SVD_HAL: &str = "crates/aethelgard-svd-hal";
const EDA: &str = "crates/aethelgard-eda";
const TWIN: &str = "crates/aethelgard-twin";
const KICAD_LIB: &str = "crates/aethelgard-kicad-lib";
const EVOLVE: &str = "crates/aethelgard-evolve";
const RENODE_MODELS: &str = "models/renode";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn manifest(member: &str) -> Table {
    let path = root().join(member).join("Cargo.toml");
    fs::read_to_string(&path).unwrap().parse().unwrap()
}

/// Every dependency's package name (after any `package =` rename) in every
/// dependency table, target-specific ones included.
fn dependency_names(manifest: &Table) -> Vec<String> {
    let mut tables = vec![manifest];
    if let Some(Value::Table(targets)) = manifest.get("target") {
        tables.extend(targets.values().filter_map(Value::as_table));
    }
    let mut names = Vec::new();
    for table in tables {
        for key in ["dependencies", "dev-dependencies", "build-dependencies"] {
            if let Some(Value::Table(deps)) = table.get(key) {
                names.extend(deps.iter().map(|(key, dep)| {
                    dep.get("package")
                        .and_then(Value::as_str)
                        .unwrap_or(key)
                        .to_owned()
                }));
            }
        }
    }
    names
}

/// Every file under `dir`, as paths relative to `dir`, sorted.
fn files(dir: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(next) = pending.pop() {
        for entry in fs::read_dir(next).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else {
                let relative = path.strip_prefix(dir).unwrap();
                found.push(relative.to_string_lossy().into_owned());
            }
        }
    }
    found.sort();
    found
}

fn crate_root(member: &str) -> syn::File {
    let src = root().join(member).join("src");
    let path = ["lib.rs", "main.rs"]
        .iter()
        .map(|name| src.join(name))
        .find(|path| path.exists())
        .unwrap_or_else(|| panic!("{member} has neither src/lib.rs nor src/main.rs"));
    syn::parse_file(&fs::read_to_string(path).unwrap()).unwrap()
}

fn forbids_unsafe(file: &syn::File) -> bool {
    file.attrs.iter().any(|attr| {
        attr.path().is_ident("forbid")
            && attr
                .parse_args::<syn::Ident>()
                .is_ok_and(|ident| ident == "unsafe_code")
    })
}

#[test]
fn members_are_exactly_the_eleven_parts() {
    let root = manifest("");
    let members: Vec<&str> = root["workspace"]["members"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m.as_str().unwrap())
        .collect();
    assert_eq!(members, MEMBERS);
    assert_eq!(
        root["workspace"]["lints"]["rust"]["unsafe_code"].as_str(),
        Some("forbid")
    );
}

#[test]
fn every_member_opts_into_workspace_lints() {
    for member in MEMBERS {
        let lints = manifest(member).get("lints").cloned();
        assert_eq!(
            lints.and_then(|l| l.get("workspace").and_then(Value::as_bool)),
            Some(true),
            "{member} lacks [lints] workspace = true"
        );
    }
}

#[test]
fn every_crate_root_forbids_unsafe() {
    for member in MEMBERS {
        assert!(
            forbids_unsafe(&crate_root(member)),
            "{member} lacks #![forbid(unsafe_code)]"
        );
    }
}

#[test]
fn no_member_has_a_build_script() {
    for member in MEMBERS {
        assert!(
            !root().join(member).join("build.rs").exists(),
            "{member} has build.rs"
        );
        assert!(
            manifest(member)["package"].get("build").is_none(),
            "{member} sets package.build"
        );
    }
}

#[test]
fn ir_depends_on_no_other_member() {
    for name in dependency_names(&manifest("crates/aethelgard-ir")) {
        assert!(
            !name.starts_with("aethelgard"),
            "aethelgard-ir depends on {name}"
        );
    }
}

/// `RUL-16` is a compiled fence (`AET-WO-1204`): a `clippy.toml` in `cli`,
/// `svd-hal` and `twin` disallows the specification's device accessors, and
/// `eda` is exempt. `pincheck` (`AET-WO-4400a`) reads only a `SolvedTopology`
/// and carries the same `clippy.toml`. A sixth member depending on
/// `aethelgard-ir` would sit outside the fence, so the dependants are fixed
/// here, dev and build dependencies included (`dependency_names` reads all
/// three tables).
#[test]
fn the_members_depending_on_ir_are_exactly_the_six_the_fence_knows() {
    let dependants: Vec<&str> = MEMBERS
        .into_iter()
        .filter(|m| {
            dependency_names(&manifest(m))
                .iter()
                .any(|n| n == "aethelgard-ir")
        })
        .collect();
    assert_eq!(
        dependants,
        [
            "crates/aethelgard-eda",
            "crates/aethelgard-svd-hal",
            "crates/aethelgard-twin",
            "crates/aethelgard-pincheck",
            "crates/aethelgard-hwdef",
            "crates/aethelgard-cli"
        ]
    );
}

/// `aethelgard-chaos` holds the trace archive (`AET-WO-0400`), so it is no
/// longer a re-export stub. It is held to a smaller rule instead: its files,
/// its manifest keys and its dependencies are fixed. `AET-WO-2300` added the
/// scenario format (`serde`, `serde_json`) and `rustix`, for the reader's
/// descriptor-relative opens (its adversarial A1). It does not depend on
/// `aethelgard-ir`: applying a scenario to a `Specification` is the CLI's
/// (`RUL-16`, `solved_devices.rs`).
#[test]
fn chaos_has_only_its_known_files_keys_and_dependencies() {
    for file in files(&root().join(CHAOS)) {
        let allowed = file == "Cargo.toml"
            || file == "clippy.toml"
            || file == "README.md"
            || LICENCE_FILES.contains(&file.as_str())
            || (file.starts_with("src/") && file.ends_with(".rs"))
            || (file.starts_with("tests/") && file.ends_with(".rs"))
            || (file.starts_with("tests/ui/") && file.ends_with(".stderr"));
        assert!(allowed, "chaos has a file outside the allowed set: {file}");
    }
    let chaos = manifest(CHAOS);
    for key in chaos.keys() {
        assert!(
            ["package", "dependencies", "lints"].contains(&key.as_str()),
            "chaos sets [{key}]"
        );
    }
    let mut names = dependency_names(&chaos);
    names.sort();
    assert_eq!(
        names,
        ["rustix", "serde", "serde_json", "sha2", "thiserror"]
    );
    for (name, dep) in chaos["dependencies"].as_table().unwrap() {
        assert_eq!(
            dep.get("workspace").and_then(Value::as_bool),
            Some(true),
            "chaos dependency {name} is not from the workspace table"
        );
    }
}

/// `aethelgard-svd-hal` holds the vendored pin data and its parser
/// (`AET-WO-1101`), so it is no longer a re-export stub. Its files, manifest
/// keys and dependencies are fixed. `AET-WO-1400` added ST's CMSIS header and
/// its licence and source note, the trybuild snapshots under `tests/ui/`, and
/// two dev-dependencies: `trybuild` and the generated reference board.
/// `AET-WO-2100` added a third, `aethelgard-twin`, so the regeneration guard
/// also covers the emitted platform description (ruled on PR #56, R6).
#[test]
fn svd_hal_has_only_its_known_files_keys_and_dependencies() {
    const DATA: [&str; 7] = [
        "data/st-cmsis-device-h7/LICENSE.md",
        "data/st-cmsis-device-h7/SOURCE.md",
        "data/st-cmsis-device-h7/stm32h753xx.h",
        "data/st-open-pin-data/GPIO-STM32H747_gpio_v1_0_Modes.xml",
        "data/st-open-pin-data/LICENSE",
        "data/st-open-pin-data/SOURCE.md",
        "data/st-open-pin-data/STM32H753ZITx.xml",
    ];
    for file in files(&root().join(SVD_HAL)) {
        let allowed = file == "Cargo.toml"
            || file == "clippy.toml"
            || file == "README.md"
            || LICENCE_FILES.contains(&file.as_str())
            || (file.starts_with("src/") && file.ends_with(".rs"))
            || (file.starts_with("tests/") && file.ends_with(".rs"))
            || (file.starts_with("tests/ui/") && file.ends_with(".stderr"))
            // `AET-WO-3303` §1.2: the motor fixture's solved topology, read by
            // the split's unit tests, held to `solve` by `tests/motor_outputs.rs`.
            || file == "tests/ui/motors-pwm/topology.json"
            // `AET-WO-4300j` D8: its copy with every motor pull `open`, held to
            // `solve` by the same test.
            || file == "tests/ui/motors-pwm-open/topology.json"
            // `AET-WO-4408`: DS12117's pads and AF rows, the third source
            // `tests/pin_table_sources.rs` holds ST's pin table against.
            || file == "tests/fixtures/ds12117/pads.tsv"
            || file == "tests/fixtures/ds12117/af.tsv"
            || DATA.contains(&file.as_str());
        assert!(
            allowed,
            "svd-hal has a file outside the allowed set: {file}"
        );
    }
    for file in DATA {
        assert!(root().join(SVD_HAL).join(file).exists(), "missing {file}");
    }
    let svd = manifest(SVD_HAL);
    for key in svd.keys() {
        assert!(
            ["package", "dependencies", "dev-dependencies", "lints"].contains(&key.as_str()),
            "svd-hal sets [{key}]"
        );
    }
    let table = |key: &str| -> Vec<String> {
        let mut names: Vec<String> = svd
            .get(key)
            .and_then(Value::as_table)
            .map(|deps| deps.keys().cloned().collect())
            .unwrap_or_default();
        names.sort();
        names
    };
    assert_eq!(
        table("dependencies"),
        ["aethelgard-ir", "roxmltree", "sha2", "thiserror"]
    );
    assert_eq!(
        table("dev-dependencies"),
        [
            "aethelgard-cli",
            "aethelgard-twin",
            "sentinel-01-board",
            "serde_json",
            "trybuild"
        ]
    );
    for key in ["dependencies", "dev-dependencies"] {
        for (name, dep) in svd[key].as_table().unwrap() {
            if key == "dev-dependencies"
                && ["aethelgard-twin", "aethelgard-cli"].contains(&name.as_str())
            {
                // `twin` and the CLI depend on `svd-hal`, so a versioned
                // dev-dependency back would make the first publish a cycle
                // (AET-WO-1800). Cargo strips a dev-dependency that is
                // path-only. The CLI's is the regeneration test's composition
                // function (AET-WO-3301 §1.5).
                assert_eq!(
                    dep.get("path").and_then(Value::as_str),
                    Some(format!("../{name}").as_str())
                );
                assert!(dep.get("version").is_none() && dep.get("workspace").is_none());
                continue;
            }
            assert_eq!(
                dep.get("workspace").and_then(Value::as_bool),
                Some(true),
                "svd-hal dependency {name} is not from the workspace table"
            );
        }
    }
}

/// `aethelgard-eda` holds the schematic emitter and the gate's rule files
/// (`AET-WO-1300`). The vendored KiCad files moved out in `AET-WO-1304`, so
/// it is `MIT OR Apache-2.0` and holds no `data/`. Its files, manifest keys,
/// licence and dependencies are fixed.
#[test]
fn eda_has_only_its_known_files_keys_and_dependencies() {
    for file in files(&root().join(EDA)) {
        let allowed = file == "Cargo.toml"
            || file == "README.md"
            || LICENCE_FILES.contains(&file.as_str())
            || (file.starts_with("src/") && file.ends_with(".rs"))
            || (file.starts_with("tests/") && file.ends_with(".rs"));
        assert!(allowed, "eda has a file outside the allowed set: {file}");
    }
    let eda = manifest(EDA);
    for key in eda.keys() {
        assert!(
            ["package", "dependencies", "dev-dependencies", "lints"].contains(&key.as_str()),
            "eda sets [{key}]"
        );
    }
    assert_eq!(
        eda["package"]["license"].as_str(),
        Some("MIT OR Apache-2.0")
    );
    let mut names = dependency_names(&eda);
    names.sort();
    assert_eq!(
        names,
        [
            "aethelgard-ir",
            "aethelgard-kicad-lib",
            "aethelgard-svd-hal",
            "serde_json",
            "sha2",
            "thiserror"
        ]
    );
    for (name, dep) in eda["dependencies"].as_table().unwrap() {
        assert_eq!(
            dep.get("workspace").and_then(Value::as_bool),
            Some(true),
            "eda dependency {name} is not from the workspace table"
        );
    }
    // `AET-WO-1325` Q4: the rename guard's two, `svd-hal` path-only so the
    // first publish has no cycle (AET-WO-1800).
    let dev = eda["dev-dependencies"].as_table().unwrap();
    assert_eq!(
        dev.keys().map(String::as_str).collect::<Vec<_>>(),
        ["aethelgard-svd-hal", "serde_json"]
    );
    let svd = &dev["aethelgard-svd-hal"];
    assert_eq!(
        svd.get("path").and_then(Value::as_str),
        Some("../aethelgard-svd-hal")
    );
    assert!(svd.get("version").is_none() && svd.get("workspace").is_none());
    assert_eq!(
        dev["serde_json"].get("workspace").and_then(Value::as_bool),
        Some(true)
    );
}

/// `aethelgard-kicad-lib` holds KiCad 10.0.7's vendored files and our own
/// symbols and footprints as bytes and nothing else (`AET-WO-1304`,
/// `RUL-11`, `AET-WO-4220b`): its files are named one by one, it has no
/// dependency, it is `CC-BY-SA-4.0 AND (MIT OR Apache-2.0)` (KiCad's files
/// and ours), and `src/lib.rs` is its only Rust.
#[test]
fn kicad_lib_has_only_its_known_files_keys_and_no_dependencies() {
    const DATA: [&str; 75] = [
        "data/aethelgard/README.md",
        "data/aethelgard/footprints/Aethelgard_RF.pretty/ESP32-C3-WROOM-02.kicad_mod",
        "data/aethelgard/footprints/Aethelgard_Sensor.pretty/Bosch_LGA-10_2x2mm_P0.5mm.kicad_mod",
        "data/aethelgard/footprints/Aethelgard_Sensor.pretty/TDK_LGA-14_3x2.5mm_P0.5mm.kicad_mod",
        "data/aethelgard/symbols/Aethelgard_Sensor.kicad_symdir/BMP581.kicad_sym",
        "data/aethelgard/symbols/Aethelgard_Sensor.kicad_symdir/ICM-42688-P.kicad_sym",
        "data/kicad-10.0.7/LICENSE.md",
        "data/kicad-10.0.7/README.md",
        "data/kicad-10.0.7/footprints/Capacitor_SMD.pretty/C_0402_1005Metric.kicad_mod",
        "data/kicad-10.0.7/footprints/Capacitor_SMD.pretty/C_0603_1608Metric.kicad_mod",
        "data/kicad-10.0.7/footprints/Capacitor_SMD.pretty/C_1210_3225Metric.kicad_mod",
        "data/kicad-10.0.7/footprints/Connector_AMASS.pretty/AMASS_XT30PW-M_1x02_P2.50mm_Horizontal.kicad_mod",
        "data/kicad-10.0.7/footprints/Connector_JST.pretty/JST_GH_SM04B-GHS-TB_1x04-1MP_P1.25mm_Horizontal.kicad_mod",
        "data/kicad-10.0.7/footprints/Connector_JST.pretty/JST_GH_SM06B-GHS-TB_1x06-1MP_P1.25mm_Horizontal.kicad_mod",
        "data/kicad-10.0.7/footprints/Connector_JST.pretty/JST_GH_SM10B-GHS-TB_1x10-1MP_P1.25mm_Horizontal.kicad_mod",
        "data/kicad-10.0.7/footprints/Connector_JST.pretty/JST_SH_SM06B-SRSS-TB_1x06-1MP_P1.00mm_Horizontal.kicad_mod",
        "data/kicad-10.0.7/footprints/Inductor_SMD.pretty/L_Vishay_IHLP-5050.kicad_mod",
        "data/kicad-10.0.7/footprints/Package_LGA.pretty/Bosch_LGA-8_2.5x2.5mm_P0.65mm_ClockwisePinNumbering.kicad_mod",
        "data/kicad-10.0.7/footprints/Package_QFP.pretty/LQFP-144_20x20mm_P0.5mm.kicad_mod",
        "data/kicad-10.0.7/footprints/Package_SO.pretty/SOIC-8_5.3x5.3mm_P1.27mm.kicad_mod",
        "data/kicad-10.0.7/footprints/Package_SO.pretty/TSSOP-14_4.4x5mm_P0.65mm.kicad_mod",
        "data/kicad-10.0.7/footprints/Package_SO.pretty/Texas_HSOP-8-1EP_3.9x4.9mm_P1.27mm.kicad_mod",
        "data/kicad-10.0.7/footprints/Package_SON.pretty/WSON-6-1EP_2x2mm_P0.65mm_EP1x1.6mm.kicad_mod",
        "data/kicad-10.0.7/footprints/Package_TO_SOT_SMD.pretty/SOT-23-5.kicad_mod",
        "data/kicad-10.0.7/footprints/Resistor_SMD.pretty/R_0402_1005Metric.kicad_mod",
        "data/kicad-10.0.7/footprints/Resistor_SMD.pretty/R_0603_1608Metric.kicad_mod",
        "data/kicad-10.0.7/footprints/Sensor_Motion.pretty/InvenSense_QFN-24_3x3mm_P0.4mm.kicad_mod",
        "data/kicad-10.0.7/symbols/Connector_Generic.kicad_symdir/Conn_01x02.kicad_sym",
        "data/kicad-10.0.7/symbols/Connector_Generic_MountingPin.kicad_symdir/Conn_01x04_MountingPin.kicad_sym",
        "data/kicad-10.0.7/symbols/Connector_Generic_MountingPin.kicad_symdir/Conn_01x06_MountingPin.kicad_sym",
        "data/kicad-10.0.7/symbols/Connector_Generic_MountingPin.kicad_symdir/Conn_01x10_MountingPin.kicad_sym",
        "data/kicad-10.0.7/symbols/Device.kicad_symdir/C.kicad_sym",
        "data/kicad-10.0.7/symbols/Device.kicad_symdir/L.kicad_sym",
        "data/kicad-10.0.7/symbols/Device.kicad_symdir/R.kicad_sym",
        "data/kicad-10.0.7/symbols/Logic_LevelTranslator.kicad_symdir/TXU0304PW.kicad_sym",
        "data/kicad-10.0.7/symbols/MCU_ST_STM32H7.kicad_symdir/STM32H753ZITx.kicad_sym",
        "data/kicad-10.0.7/symbols/Memory_Flash.kicad_symdir/W25Q32JVSS.kicad_sym",
        "data/kicad-10.0.7/symbols/RF_Module.kicad_symdir/ESP32-C3-WROOM-02.kicad_sym",
        "data/kicad-10.0.7/symbols/Regulator_Linear.kicad_symdir/TLV70012_SOT23-5.kicad_sym",
        "data/kicad-10.0.7/symbols/Regulator_Linear.kicad_symdir/TLV75518PDBV.kicad_sym",
        "data/kicad-10.0.7/symbols/Regulator_Switching.kicad_symdir/LMR33630ADDA.kicad_sym",
        "data/kicad-10.0.7/symbols/Regulator_Switching.kicad_symdir/LMR33640ADDA.kicad_sym",
        "data/kicad-10.0.7/symbols/Sensor.kicad_symdir/BME280.kicad_sym",
        "data/kicad-10.0.7/symbols/Sensor_Motion.kicad_symdir/ICM-20948.kicad_sym",
        "data/kicad-10.0.7/symbols/Sensor_Temperature.kicad_symdir/TMP102xxDRL.kicad_sym",
        "data/kicad-10.0.7/symbols/Sensor_Temperature.kicad_symdir/TMP117xxDRV.kicad_sym",
        "data/kicad-10.0.7/symbols/power.kicad_symdir/+3V3.kicad_sym",
        "data/kicad-10.0.7/symbols/power.kicad_symdir/GND.kicad_sym",
        "data/kicad-10.0.7/symbols/power.kicad_symdir/PWR_FLAG.kicad_sym",
        // `AET-WO-1312`: the test point and the reset switch.
        "data/kicad-10.0.7/footprints/Button_Switch_SMD.pretty/SW_SPST_PTS810.kicad_mod",
        "data/kicad-10.0.7/footprints/TestPoint.pretty/TestPoint_Pad_D1.0mm.kicad_mod",
        "data/kicad-10.0.7/symbols/Connector.kicad_symdir/TestPoint.kicad_sym",
        "data/kicad-10.0.7/symbols/Switch.kicad_symdir/SW_Push.kicad_sym",
        // `AET-WO-1325`: the mounting holes.
        "data/kicad-10.0.7/footprints/MountingHole.pretty/MountingHole_2.2mm_M2_Pad.kicad_mod",
        "data/kicad-10.0.7/footprints/MountingHole.pretty/MountingHole_2.7mm_M2.5_Pad.kicad_mod",
        "data/kicad-10.0.7/footprints/MountingHole.pretty/MountingHole_3.2mm_M3_Pad.kicad_mod",
        "data/kicad-10.0.7/symbols/Mechanical.kicad_symdir/MountingHole_Pad.kicad_sym",
        // `AET-WO-1315`: the hot-plug bulk capacitor.
        "data/kicad-10.0.7/footprints/Capacitor_SMD.pretty/CP_Elec_8x10.kicad_mod",
        "data/kicad-10.0.7/symbols/Device.kicad_symdir/C_Polarized.kicad_sym",
        // `AET-WO-4240c`: the crystal.
        "data/kicad-10.0.7/footprints/Crystal.pretty/Crystal_SMD_3225-4Pin_3.2x2.5mm.kicad_mod",
        "data/kicad-10.0.7/symbols/Device.kicad_symdir/Crystal_GND24.kicad_sym",
        // `AET-WO-1211d`: the two motor drivers.
        "data/kicad-10.0.7/footprints/Package_SO.pretty/HTSSOP-16-1EP_4.4x5mm_P0.65mm_EP3.4x5mm_Mask2.46x2.31mm.kicad_mod",
        "data/aethelgard/symbols/Aethelgard_Driver.kicad_symdir/DRV8833PWP.kicad_sym",
        "data/aethelgard/footprints/Aethelgard_Driver.pretty/TI_HTSSOP-16-1EP_4.4x5mm_P0.65mm_EP3.4x5mm_Mask3.3x3.3mm.kicad_mod",
        "data/aethelgard/symbols/Aethelgard_Driver.kicad_symdir/DRV8876PWP.kicad_sym",
        // `AET-WO-4300k`: the battery input's protection, the supply
        // switch's PFET and the reset supervisor.
        "data/kicad-10.0.7/symbols/Device.kicad_symdir/D_Zener.kicad_sym",
        "data/kicad-10.0.7/symbols/Device.kicad_symdir/Fuse.kicad_sym",
        "data/kicad-10.0.7/footprints/Diode_SMD.pretty/D_SOD-123.kicad_mod",
        "data/kicad-10.0.7/footprints/Fuse.pretty/Fuse_1206_3216Metric.kicad_mod",
        "data/kicad-10.0.7/footprints/Package_SO.pretty/SOIC-8_3.9x4.9mm_P1.27mm.kicad_mod",
        "data/kicad-10.0.7/footprints/Package_TO_SOT_SMD.pretty/SOT-23-3.kicad_mod",
        "data/aethelgard/symbols/Aethelgard_Power.kicad_symdir/DMP6023LSS.kicad_sym",
        "data/aethelgard/symbols/Aethelgard_Power.kicad_symdir/TLV803S.kicad_sym",
        "data/aethelgard/symbols/Aethelgard_Power.kicad_symdir/TPS3839.kicad_sym",
        // `AET-WO-4411`: the radio module's own regulator.
        "data/kicad-10.0.7/symbols/Regulator_Switching.kicad_symdir/LMR33620ADDA.kicad_sym",
    ];
    let mut expected: Vec<&str> = DATA.to_vec();
    expected.extend(["Cargo.toml", "README.md", "src/lib.rs"]);
    expected.extend(LICENCE_FILES);
    expected.sort();
    assert_eq!(files(&root().join(KICAD_LIB)), expected);
    let kicad = manifest(KICAD_LIB);
    for key in kicad.keys() {
        assert!(
            ["package", "lints"].contains(&key.as_str()),
            "kicad-lib sets [{key}]"
        );
    }
    assert_eq!(
        kicad["package"]["license"].as_str(),
        Some("CC-BY-SA-4.0 AND (MIT OR Apache-2.0)")
    );
    assert!(dependency_names(&kicad).is_empty());
}

/// `aethelgard-renode-models` holds Aethelgard's own Renode models as text and
/// nothing else (`AET-WO-4220` D6, `RUL-12` as amended): its files are named
/// one by one, it has no dependency, it is `MIT OR Apache-2.0` like every
/// published crate, and `src/lib.rs` is its only Rust.
#[test]
fn renode_models_has_only_its_known_files_keys_and_no_dependencies() {
    let mut expected = vec![
        // AET-WO-4412 D4: the DShot timer and the DMA that paces it.
        "AethelgardSTM32DMA.cs",
        "AethelgardSTM32Timer.cs",
        "BMP581.cs",
        "Cargo.toml",
        "ICM42688P.cs",
        "README.md",
        "src/lib.rs",
    ];
    expected.extend(LICENCE_FILES);
    expected.sort();
    assert_eq!(files(&root().join(RENODE_MODELS)), expected);
    let models = manifest(RENODE_MODELS);
    for key in models.keys() {
        assert!(
            ["package", "lints"].contains(&key.as_str()),
            "renode-models sets [{key}]"
        );
    }
    assert_eq!(
        models["package"]["license"]["workspace"].as_bool(),
        Some(true)
    );
    assert!(dependency_names(&models).is_empty());
}

/// No KiCad library file sits anywhere under `crates/` but in the data crate,
/// so no crate can carry a share-alike file the licence fields do not show.
#[test]
fn kicad_library_files_live_only_in_the_data_crate() {
    let crates = root().join("crates");
    let data = format!("{KICAD_LIB}/data/");
    for file in files(&crates) {
        if file.ends_with(".kicad_mod") || file.ends_with(".kicad_sym") {
            assert!(
                format!("crates/{file}").starts_with(&data),
                "a KiCad library file outside {KICAD_LIB}/data/: {file}"
            );
        }
    }
}

/// The Renode 1.17.0 files the twin's `tests/reserved_names.rs` parses at run
/// time (`AET-WO-2204` D5), with their licence and source note.
const TWIN_RENODE_DATA: [&str; 5] = [
    "tests/renode-1.17.0/LICENSE",
    "tests/renode-1.17.0/NOTICE",
    "tests/renode-1.17.0/platforms/cpus/stm32h7.repl",
    "tests/renode-1.17.0/platforms/cpus/stm32h743.repl",
    "tests/renode-1.17.0/platforms/cpus/stm32h753.repl",
];

/// The data files the twin reads at build time: the DMAMUX1 request tables,
/// transcribed with their citation from RM0433 Rev 9 Table 124 (`AET-WO-4400c2`;
/// the USARTs' since `AET-WO-4400i`), and since `AET-WO-4400i` the closed
/// MAVLink table and the barometer's rest, each with its citation.
const TWIN_DATA: [&str; 4] = [
    "data/dmamux1-spi-rx.tsv",
    "data/dmamux1-usart-rx.tsv",
    "data/mavlink-messages.tsv",
    "data/rest.tsv",
];

/// ArduPilot Copter 4.7.2's own USART1 transmissions, which the twin's
/// `mavlink` tests read (`AET-WO-4400i`, from `spike/4400i`'s runs; the
/// reboot run's since `AET-WO-4412` (4), from `spike/4412`'s `reboot-h`).
const TWIN_FIXTURES: [&str; 3] = [
    "tests/data/4400i/early-fill-tx.bin",
    "tests/data/4400i/reject-tx.bin",
    "tests/data/4412/reboot-tx.bin",
];

/// `aethelgard-twin` lowers a solved topology to a Renode platform and holds
/// the judge's half of a boot (`AET-WO-2100`, ruled on PR #56, R6), so it is
/// no longer a re-export stub. Its files, manifest keys and dependencies are
/// fixed: the new edge `twin -> svd-hal`, for the register facts, is the
/// ruled one, beside `twin -> ir`, and `twin -> chaos` (`AET-WO-4400g`).
#[test]
fn twin_has_only_its_known_files_keys_and_dependencies() {
    for file in files(&root().join(TWIN)) {
        let allowed = file == "Cargo.toml"
            || file == "clippy.toml"
            || file == "README.md"
            || LICENCE_FILES.contains(&file.as_str())
            || (file.starts_with("src/") && file.ends_with(".rs"))
            || (file.starts_with("tests/") && file.ends_with(".rs"))
            || TWIN_RENODE_DATA.contains(&file.as_str())
            || TWIN_DATA.contains(&file.as_str())
            || TWIN_FIXTURES.contains(&file.as_str());
        assert!(allowed, "twin has a file outside the allowed set: {file}");
    }
    for file in TWIN_RENODE_DATA
        .iter()
        .chain(&TWIN_DATA)
        .chain(&TWIN_FIXTURES)
    {
        assert!(root().join(TWIN).join(file).exists(), "missing {file}");
    }
    let twin = manifest(TWIN);
    for key in twin.keys() {
        assert!(
            ["package", "dependencies", "dev-dependencies", "lints"].contains(&key.as_str()),
            "twin sets [{key}]"
        );
    }
    let table = |key: &str| -> Vec<String> {
        let mut names: Vec<String> = twin
            .get(key)
            .and_then(Value::as_table)
            .map(|deps| deps.keys().cloned().collect())
            .unwrap_or_default();
        names.sort();
        names
    };
    // `aethelgard-renode-models`: the models the twin pins (`AET-WO-4220` D6).
    // `aethelgard-chaos`: the realized-period function replay checks the
    // twin's periods by, defined once with the trace format (`AET-WO-4400g`
    // §1.3).
    assert_eq!(
        table("dependencies"),
        [
            "aethelgard-chaos",
            "aethelgard-ir",
            "aethelgard-renode-models",
            "aethelgard-svd-hal",
            "sha2",
            "thiserror"
        ]
    );
    // `sha2` derives the serial frame (`AET-WO-4300b`), and checks the
    // vendored Renode files in tests (`AET-WO-2204` D5).
    assert_eq!(table("dev-dependencies"), ["serde_json"]);
    for key in ["dependencies", "dev-dependencies"] {
        for (name, dep) in twin[key].as_table().unwrap() {
            assert_eq!(
                dep.get("workspace").and_then(Value::as_bool),
                Some(true),
                "twin dependency {name} is not from the workspace table"
            );
        }
    }
}

/// `aethelgard-evolve` holds attribution (`AET-WO-3100`), so it is no longer
/// a re-export stub. It leaves the three stub checks (declares nothing, is
/// only a manifest and `src/lib.rs`, depends only on `ir`, `serde` and
/// `thiserror`), which retired with it, as the last stub. In their place: its
/// files, manifest keys and dependencies are fixed. It reads archived runs
/// (`aethelgard-chaos`) and the ST header (`aethelgard-svd-hal`), and has no
/// direct dependency on `aethelgard-ir` (it reaches it only through svd-hal,
/// whose API names no `Specification`), so it cannot name one (`RUL-16`).
#[test]
fn evolve_has_only_its_known_files_keys_and_dependencies() {
    for file in files(&root().join(EVOLVE)) {
        let allowed = file == "Cargo.toml"
            || file == "README.md"
            || LICENCE_FILES.contains(&file.as_str())
            || (file.starts_with("src/") && file.ends_with(".rs"))
            || (file.starts_with("tests/") && file.ends_with(".rs"));
        assert!(allowed, "evolve has a file outside the allowed set: {file}");
    }
    let evolve = manifest(EVOLVE);
    for key in evolve.keys() {
        assert!(
            ["package", "dependencies", "lints"].contains(&key.as_str()),
            "evolve sets [{key}]"
        );
    }
    let mut names = dependency_names(&evolve);
    names.sort();
    assert_eq!(names, ["aethelgard-chaos", "aethelgard-svd-hal"]);
    for (name, dep) in evolve["dependencies"].as_table().unwrap() {
        assert_eq!(
            dep.get("workspace").and_then(Value::as_bool),
            Some(true),
            "evolve dependency {name} is not from the workspace table"
        );
    }
}

fn manifest_name(dir: &Path) -> String {
    let manifest: Table = fs::read_to_string(dir.join("Cargo.toml"))
        .unwrap()
        .parse()
        .unwrap();
    manifest["package"]["name"].as_str().unwrap().to_owned()
}

/// Generated board crates (`AET-WO-1400`, ruled on PR #42, R1 and R3) live under
/// `boards/`, which the root excludes, so the workspace's lints never reach
/// their `unsafe` `mmio` module. Each is its own crate with no `[workspace]`
/// key, and depends on nothing, because `aethelgard prove` judges it with no
/// network and an empty cargo home.
#[test]
fn boards_are_excluded_and_dependency_free() {
    let root_manifest: Table = fs::read_to_string(root().join("Cargo.toml"))
        .unwrap()
        .parse()
        .unwrap();
    let exclude: Vec<&str> = root_manifest["workspace"]["exclude"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(exclude, ["boards", "bridge"]);
    // The trybuild suite judges the board the regeneration test owns, and no
    // other (adversarial E8).
    assert_eq!(
        root_manifest["workspace"]["dependencies"]["sentinel-01-board"]["path"].as_str(),
        Some("boards/sentinel-01")
    );
    let mut boards = Vec::new();
    for entry in fs::read_dir(root().join("boards")).unwrap() {
        let dir = entry.unwrap().path();
        let manifest: Table = fs::read_to_string(dir.join("Cargo.toml"))
            .unwrap()
            .parse()
            .unwrap();
        for key in manifest.keys() {
            assert!(
                ["package", "lints"].contains(&key.as_str()),
                "{} sets [{key}]",
                dir.display()
            );
        }
        // No host code runs when a board builds.
        let package = manifest["package"].as_table().unwrap();
        for key in ["build", "links"] {
            assert!(
                !package.contains_key(key),
                "{} sets package.{key}",
                dir.display()
            );
        }
        assert!(
            !dir.join("build.rs").exists(),
            "{} has a build.rs",
            dir.display()
        );
        // The reference firmware beside the board (`AET-WO-2100`, R1): its
        // own crate, no host code, and one dependency, the board beside it.
        let firmware = dir.join("firmware");
        let fw: Table = fs::read_to_string(firmware.join("Cargo.toml"))
            .unwrap()
            .parse()
            .unwrap();
        for key in fw.keys() {
            assert!(
                ["package", "dependencies", "profile"].contains(&key.as_str()),
                "{} sets [{key}]",
                firmware.display()
            );
        }
        let package = fw["package"].as_table().unwrap();
        for key in ["build", "links"] {
            assert!(
                !package.contains_key(key),
                "the firmware sets package.{key}"
            );
        }
        assert!(
            !firmware.join("build.rs").exists(),
            "the firmware has a build.rs"
        );
        let deps = fw["dependencies"].as_table().unwrap();
        let board = manifest_name(&dir);
        assert_eq!(deps.keys().collect::<Vec<_>>(), [&board]);
        assert_eq!(deps[&board]["path"].as_str(), Some(".."));
        boards.push(dir.file_name().unwrap().to_str().unwrap().to_owned());
    }
    // Exactly the boards `aethelgard-svd-hal/tests/board.rs` regenerates:
    // the reference and Sentinel-01 as ordered (`AET-WO-3401` §1.3).
    boards.sort();
    assert_eq!(boards, ["sentinel-01", "sentinel-01-bench"]);
}

/// The analog bridge (`AET-WO-2200`, `RUL-17`) is excluded with the boards, so
/// the workspace's `forbid(unsafe_code)` does not reach it. In its place: the
/// crate root denies `unsafe_code`, the one `allow` sits on `mod ffi`, the
/// keyword `unsafe` appears in `src/ffi.rs` and nowhere else, and the crate
/// depends on `serde_json` alone and is never published.
#[test]
fn the_bridge_keeps_its_unsafe_in_ffi_alone() {
    let dir = root().join("bridge");
    let manifest: Table = fs::read_to_string(dir.join("Cargo.toml"))
        .unwrap()
        .parse()
        .unwrap();
    assert!(
        !manifest.contains_key("workspace"),
        "bridge sets [workspace]"
    );
    assert_eq!(manifest["package"]["publish"].as_bool(), Some(false));
    assert_eq!(dependency_names(&manifest), ["serde_json"]);
    for key in ["dev-dependencies", "build-dependencies", "target"] {
        assert!(!manifest.contains_key(key), "bridge sets [{key}]");
    }

    let main = fs::read_to_string(dir.join("src/main.rs")).unwrap();
    let file = syn::parse_file(&main).unwrap();
    let denies = file.attrs.iter().any(|attr| {
        attr.path().is_ident("deny")
            && attr
                .parse_args::<syn::Ident>()
                .is_ok_and(|ident| ident == "unsafe_code")
    });
    assert!(denies, "bridge/src/main.rs does not deny unsafe_code");
    let allowed: Vec<String> = file
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Mod(m) => Some(m),
            _ => None,
        })
        .filter(|m| {
            m.attrs.iter().any(|attr| {
                attr.path().is_ident("allow")
                    && attr
                        .parse_args::<syn::Ident>()
                        .is_ok_and(|ident| ident == "unsafe_code")
            })
        })
        .map(|m| m.ident.to_string())
        .collect();
    assert_eq!(allowed, ["ffi"]);
    // That allow is the only one: an allow on a function would override the deny.
    assert_eq!(main.matches("allow(unsafe_code)").count(), 1);

    let mut with_unsafe = Vec::new();
    // Integration tests are crates of their own, outside the root's deny.
    let sources = ["src", "tests"]
        .into_iter()
        .flat_map(|d| {
            files(&dir.join(d))
                .into_iter()
                .map(move |f| format!("{d}/{f}"))
        })
        .chain(["build.rs".to_owned()]);
    for name in sources {
        let text = fs::read_to_string(dir.join(&name)).unwrap();
        if name != "src/main.rs" {
            assert!(!text.contains("unsafe_code"), "{name} names unsafe_code");
        }
        if has_unsafe_keyword(&text) {
            with_unsafe.push(name);
        }
    }
    assert_eq!(with_unsafe, ["src/ffi.rs"]);
}

/// The vendored header and licence are the bytes `SOURCE.md` pins (`AET-WO-2200`
/// §1.3), so `ffi.rs` and the header cannot drift together unseen.
#[test]
fn the_vendored_ngspice_files_are_the_pinned_ones() {
    use sha2::{Digest, Sha256};

    let dir = root().join("bridge/vendor/ngspice-44.2");
    let source = fs::read_to_string(dir.join("SOURCE.md")).unwrap();
    let mut files = files(&dir);
    files.retain(|f| f != "SOURCE.md");
    assert_eq!(files, ["COPYING", "sharedspice.h"]);
    for name in files {
        let digest = Sha256::digest(fs::read(dir.join(&name)).unwrap());
        let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
        let row = source
            .lines()
            .find(|l| l.starts_with(&format!("| `{name}` |")))
            .unwrap_or_else(|| panic!("SOURCE.md has no row for {name}"));
        assert!(row.contains(&format!("`{hex}`")), "{name} is {hex}: {row}");
    }
}

/// The keyword `unsafe` outside comments and string literals. `unsafe_code`
/// is another identifier, so it does not count.
fn has_unsafe_keyword(src: &str) -> bool {
    let b = src.as_bytes();
    let mut code = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i..].starts_with(b"//") {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else if b[i..].starts_with(b"/*") {
            i += 2;
            while i < b.len() && !b[i..].starts_with(b"*/") {
                i += 1;
            }
            i += 2;
        } else if let Some(hashes) = raw_string_at(b, i) {
            let close: Vec<u8> = std::iter::once(b'"')
                .chain(std::iter::repeat_n(b'#', hashes))
                .collect();
            i += 2 + hashes;
            while i < b.len() && !b[i..].starts_with(&close) {
                i += 1;
            }
            i += close.len();
        } else if b[i] == b'\'' && b.get(i + 1) == Some(&b'\\') {
            // An escaped char literal such as '\'' or '\\'.
            i += 3;
            while i < b.len() && b[i] != b'\'' {
                i += 1;
            }
            i += 1;
        } else if b[i] == b'\'' && b.get(i + 2) == Some(&b'\'') {
            i += 3;
        } else if b[i] == b'"' {
            i += 1;
            while i < b.len() && b[i] != b'"' {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            i += 1;
        } else {
            code.push(b[i]);
            i += 1;
            continue;
        }
        // What was skipped still separates the words around it.
        code.push(b' ');
    }
    let code = String::from_utf8_lossy(&code);
    code.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .any(|w| w == "unsafe")
}

/// `r"`, `r#"`, `r##"` … starting a raw string at `i`, as its count of `#`,
/// also after a `b` or `c` prefix; not `r#type`, a raw identifier, nor an `r`
/// ending a word.
fn raw_string_at(b: &[u8], i: usize) -> Option<usize> {
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let start = match i.checked_sub(1).map(|p| b[p]) {
        Some(b'b' | b'c') => i - 1,
        _ => i,
    };
    if b[i] != b'r' || (start > 0 && word(b[start - 1])) {
        return None;
    }
    let hashes = b[i + 1..].iter().take_while(|&&c| c == b'#').count();
    (b.get(i + 1 + hashes) == Some(&b'"')).then_some(hashes)
}

#[test]
fn the_unsafe_scan_sees_only_code() {
    assert!(has_unsafe_keyword("fn f() { unsafe { g() } }"));
    assert!(has_unsafe_keyword("unsafe extern \"C\" {}"));
    assert!(!has_unsafe_keyword("#![deny(unsafe_code)]"));
    assert!(!has_unsafe_keyword(
        "// unsafe\n/* unsafe */ let s = \"unsafe\";"
    ));
    assert!(!has_unsafe_keyword("let s = r#\"unsafe \"x\"\"#;"));
    assert!(has_unsafe_keyword("let q = b'\"'; unsafe {}"));
    assert!(has_unsafe_keyword("let q = '\\''; fn f<'a>() {} unsafe {}"));
    assert!(has_unsafe_keyword("pub r#type: u8, for\"x\"; unsafe {}"));
    // Adversarial A7: a raw byte string ending in a backslash.
    assert!(has_unsafe_keyword(
        "let _ = br\"\\\"; unsafe { f() } let _ = \"\";"
    ));
    assert!(has_unsafe_keyword("let _ = cr#\"x\"#; unsafe {}"));
}

/// `AET-WO-1900` (1300 D10): the tools image carries KiCad's library licence
/// text. The file is the one vendored in `aethelgard-kicad-lib`, byte for byte,
/// the Dockerfile copies it beside the libraries and the smoke checks it there.
#[test]
fn the_tools_image_carries_kicads_library_licence() {
    let r = root();
    let vendored = fs::read(r.join(KICAD_LIB).join("data/kicad-10.0.7/LICENSE.md")).unwrap();
    let shipped = fs::read(r.join("container/KICAD-LICENSE.md"))
        .expect("container/KICAD-LICENSE.md is the licence the image copies");
    assert_eq!(shipped, vendored, "not the vendored licence text");
    let dockerfile = fs::read_to_string(r.join("container/Dockerfile")).unwrap();
    assert!(
        dockerfile
            .lines()
            .any(|l| l == "COPY KICAD-LICENSE.md /usr/share/kicad/LICENSE.md"),
        "container/Dockerfile does not copy the licence beside the libraries"
    );
    let smoke = fs::read_to_string(r.join("container/smoke.sh")).unwrap();
    assert!(
        smoke.contains("/usr/share/kicad/LICENSE.md"),
        "the smoke does not check it"
    );
}

/// `AET-WO-1900` (1302 B9): the dev profile optimises `aethelgard-eda`, whose
/// router the suites run in debug builds.
#[test]
fn the_dev_profile_optimises_the_router_crate() {
    let text = fs::read_to_string(root().join("Cargo.toml")).unwrap();
    let table: Table = text.parse().unwrap();
    let level = table
        .get("profile")
        .and_then(|p| p.get("dev"))
        .and_then(|d| d.get("package"))
        .and_then(|p| p.get("aethelgard-eda"))
        .and_then(|e| e.get("opt-level"));
    assert_eq!(level, Some(&Value::Integer(2)));
}

/// `AET-WO-1900` (2200 F17): the bridge may depend on `serde_json` alone, so it
/// cannot share the twin's decimal formatter. The two copies are held equal
/// here, body for body, so neither can drift.
#[test]
fn the_bridge_and_the_twin_format_decimals_with_one_function() {
    fn decimal_fn(path: &str) -> String {
        let text = fs::read_to_string(root().join(path)).unwrap();
        let from = text
            .find("fn decimal(")
            .unwrap_or_else(|| panic!("{path} has no `fn decimal(`"));
        let len = text[from..].find("\n}\n").expect("the function ends");
        text[from..from + len].to_owned()
    }
    assert_eq!(
        decimal_fn("bridge/src/main.rs"),
        decimal_fn("crates/aethelgard-twin/src/analog.rs"),
        "the two `decimal` functions differ"
    );
}
