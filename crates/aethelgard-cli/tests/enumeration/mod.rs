//! `AET-WO-4425` (Q4, ruled 2026-12-25T08:05Z): `verify` refuses what
//! `validate` refuses. Every refusal variant is listed once, below, by the
//! enum it is in, with how it is planted:
//!
//! - `plant`: `Specification::validate` returns it for the plant;
//! - `check`: the CLI's `drawable` check returns it (`PartNotDrawable`);
//! - `parse`: the parse refuses it, before `validate`;
//! - `unplantable("why")`: no specification reaches it, and why.
//!
//! The list generates each enum's exhaustive match (a variant added to the
//! enum fails to compile here until it is listed) and its iterable keys. The
//! plants are `tests/fixtures/refusal-plants.jsonl`, read at run time, each
//! keyed `module::Variant` (from `spike/4425/plants/enumerate.py`). Each plant
//! is refused by `validate` and by `verify` alike: the same exit code and the
//! same error object (kind, id, path, message). A plant's in-process refusal
//! is matched to its key, so it plants the variant it says. The CLI checks'
//! kinds are `aethelgard_cli::check_kinds::ALL`, the one list those checks
//! spell their kinds from.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

use aethelgard_ir::IrValidationError as Ir;
use aethelgard_ir::Specification;
use aethelgard_ir::clock::HseRefusal as Hse;
use aethelgard_ir::motor::PwmRefusal as Pwm;
use aethelgard_ir::offboard::OffboardKind as Offboard;
use aethelgard_ir::pin_devices::PinKindOfRefusal as PinDevice;
use aethelgard_ir::power::Refusal as Power;
use aethelgard_ir::radio::Kind as Radio;
use aethelgard_ir::speeds::Refusal as Speeds;
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    Plant,
    Check,
    Parse,
    Unplantable(&'static str),
}

macro_rules! kinds {
    ($m:ident: $e:ident, nested { $( $np:pat => $nx:expr ),* $(,)? },
     { $( $v:ident => $plan:ident $( ( $why:literal ) )? ),* $(,)? }) => {
        pub mod $m {
            #[allow(unused_imports)]
            use super::*;
            /// Every variant of the enum that is not another enum's, with its plan.
            pub const KEYS: &[(&str, Plan)] = &[ $( (stringify!($v), kinds!(@ $plan $( $why )?)) ),* ];
            /// The variant `e` is, as `(module, variant)`: exhaustive, with no wildcard.
            pub fn key(e: &$e) -> (&'static str, &'static str) {
                match e {
                    $( $np => $nx, )*
                    $( $e::$v { .. } => (stringify!($m), stringify!($v)), )*
                }
            }
        }
    };
    (@ plant) => { Plan::Plant };
    (@ check) => { Plan::Check };
    (@ parse) => { Plan::Parse };
    (@ unplantable $why:literal) => { Plan::Unplantable($why) };
}

/// Every module's keys, in the list's order.
fn modules() -> [(&'static str, &'static [(&'static str, Plan)]); 8] {
    [
        ("ir", ir::KEYS),
        ("power", power::KEYS),
        ("hse", hse::KEYS),
        ("pwm", pwm::KEYS),
        ("pin_device", pin_device::KEYS),
        ("radio", radio::KEYS),
        ("offboard", offboard::KEYS),
        ("speeds", speeds::KEYS),
    ]
}

/// The kinds refused before any check by the read and the parse that are not
/// `IrValidationError`s.
const READ: [&str; 4] = [
    "UnreadableInput",
    "InputTooLarge",
    "InvalidJson",
    "SchemaViolation",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture() -> &'static [Value] {
    static ROWS: OnceLock<Vec<Value>> = OnceLock::new();
    ROWS.get_or_init(|| {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/refusal-plants.jsonl");
        std::fs::read_to_string(path)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    })
}

fn rows(key: &str) -> Vec<&'static Value> {
    fixture().iter().filter(|r| r["key"] == key).collect()
}

/// One RFC 6902 `add`, `remove` or `replace`, as the plants spell them.
fn apply(doc: &mut Value, edit: &Value) {
    let path = edit["path"].as_str().unwrap();
    let (parent, last) = path.rsplit_once('/').unwrap();
    let last = last.replace("~1", "/").replace("~0", "~");
    let target = doc
        .pointer_mut(parent)
        .unwrap_or_else(|| panic!("no parent {path}"));
    let value = || edit["value"].clone();
    match (edit["op"].as_str().unwrap(), target) {
        ("add", Value::Array(a)) if last == "-" => a.push(value()),
        ("add", Value::Array(a)) => a.insert(last.parse().unwrap(), value()),
        ("replace", Value::Array(a)) => a[last.parse::<usize>().unwrap()] = value(),
        ("remove", Value::Array(a)) => {
            a.remove(last.parse().unwrap());
        }
        ("add", Value::Object(o)) => {
            o.insert(last, value());
        }
        ("replace", Value::Object(o)) => {
            assert!(o.contains_key(&last), "replace: no member {path}");
            o.insert(last, value());
        }
        ("remove", Value::Object(o)) => {
            o.remove(&last)
                .unwrap_or_else(|| panic!("remove: no member {path}"));
        }
        (op, _) => panic!("{op} {path}"),
    }
}

/// The plant's bytes, or `None` for a plant that is a directory.
fn bytes(row: &Value) -> Option<Vec<u8>> {
    if row["file"] == "dir" {
        return None;
    }
    if row["oversize"] == true {
        return Some(vec![b' '; 16 * 1024 * 1024 + 1]);
    }
    if let Some(raw) = row["raw"].as_str() {
        return Some(raw.as_bytes().to_vec());
    }
    let base = root().join(row["base"].as_str().unwrap());
    let mut doc: Value = serde_json::from_slice(&std::fs::read(&base).unwrap()).unwrap();
    for e in row["edits"].as_array().into_iter().flatten() {
        apply(&mut doc, e);
    }
    Some(serde_json::to_vec_pretty(&doc).unwrap())
}

fn aethelgard(args: &[&str]) -> (Option<i32>, Value) {
    let out = Command::new(env!("CARGO_BIN_EXE_aethelgard"))
        .args(args)
        .env("PATH", "")
        // A scenario's base must resolve inside the current directory.
        .current_dir(root())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert_eq!(stdout.lines().count(), 1, "{args:?}: {stdout}");
    (out.status.code(), serde_json::from_str(&stdout).unwrap())
}

/// The plant refused by `validate` and by `verify` alike: its exit code and
/// error object, and which refusal `Specification` itself gives it.
struct Judged {
    code: Option<i32>,
    error: Value,
    spec: Option<Result<Specification, ()>>,
}

fn judge(key: &str, n: usize, row: &Value) -> Judged {
    let dir = std::env::temp_dir().join(format!(
        "aet-4425-enum-{}-{}-{n}",
        std::process::id(),
        key.replace("::", "-")
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let bytes = bytes(row);
    let path = match &bytes {
        Some(b) => {
            let p = dir.join("plant.json");
            std::fs::write(&p, b).unwrap();
            p
        }
        None => dir.clone(),
    };
    let p = path.to_str().unwrap();
    let (code, v) = aethelgard(&["validate", "--file", p]);
    let (verify_code, w) = aethelgard(&["verify", "--spec", p]);
    assert_ne!(code, Some(0), "{key} #{n}: validate accepts its plant: {v}");
    assert_eq!(
        (code, &v["error"]),
        (verify_code, &w["error"]),
        "{key} #{n}: verify refuses its plant otherwise than validate"
    );
    // A check's plant under a fab mode too, whose `draws_a_board` the checks
    // precede (an undrawn board's `LoadPartOffRail` tells the two apart).
    if key.starts_with("cli::") {
        let out = dir.join("fab-out");
        let scenario = root().join("scenarios/sentinel-01/droop-bor3.json");
        let fab = aethelgard(&[
            "verify",
            "--spec",
            p,
            "--scenarios",
            scenario.to_str().unwrap(),
            "--fab-out",
            out.to_str().unwrap(),
        ]);
        assert_eq!(
            (code, &v["error"]),
            (fab.0, &fab.1["error"]),
            "{key} #{n}: verify --fab-out refuses its plant otherwise than validate"
        );
        assert!(!out.exists(), "{key} #{n}: a package was written");
    }
    let _ = std::fs::remove_dir_all(&dir);
    let spec = bytes.map(|b| serde_json::from_slice::<Specification>(&b).map_err(|_| ()));
    Judged {
        code,
        error: v["error"].clone(),
        spec,
    }
}

/// Every plant of `keys` judged, on four threads.
fn group(m: &str, keys: &[(&'static str, Plan)]) {
    let mut work = Vec::new();
    for (v, plan) in keys {
        let key = format!("{m}::{v}");
        let plants = match plan {
            Plan::Unplantable(_) => continue,
            Plan::Check => rows(&format!("cli::{v}")),
            Plan::Plant | Plan::Parse => rows(&key),
        };
        assert!(
            !plants.is_empty(),
            "{key}: listed as planted, and the fixture has no plant"
        );
        work.extend(
            plants
                .into_iter()
                .enumerate()
                .map(|(n, r)| (key.clone(), *v, *plan, n, r)),
        );
    }
    let failures: Vec<String> = std::thread::scope(|s| {
        let chunks: Vec<_> = work.chunks(work.len().div_ceil(4).max(1)).collect();
        let handles: Vec<_> = chunks
            .into_iter()
            .map(|chunk| {
                s.spawn(move || {
                    let mut failed = Vec::new();
                    for (key, v, plan, n, row) in chunk {
                        let r = std::panic::catch_unwind(|| one(m, key, v, *plan, *n, row));
                        if let Err(e) = r {
                            failed.push(panic_text(&e));
                        }
                    }
                    failed
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect()
    });
    assert!(
        failures.is_empty(),
        "{} failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

fn panic_text(e: &Box<dyn std::any::Any + Send>) -> String {
    e.downcast_ref::<String>()
        .cloned()
        .or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_owned()))
        .unwrap_or_default()
}

fn one(m: &str, key: &str, v: &str, plan: Plan, n: usize, row: &Value) {
    let j = judge(key, n, row);
    match plan {
        Plan::Parse => assert_eq!(j.error["kind"], v, "{key} #{n}: {}", j.error),
        Plan::Plant | Plan::Check => {
            let spec = j
                .spec
                .unwrap()
                .unwrap_or_else(|()| panic!("{key} #{n}: the plant does not parse"));
            let refused = match (plan, spec.validate()) {
                (Plan::Plant, Err(e)) => e,
                (Plan::Check, Ok(())) => {
                    let arms: Vec<&str> =
                        aethelgard_eda::schematic::KNOWN_PARTS.split(", ").collect();
                    spec.drawable_parts(&arms).expect_err(key)
                }
                (_, r) => panic!("{key} #{n}: Specification::validate gives {r:?}"),
            };
            assert_eq!(
                ir::key(&refused),
                (m, v),
                "{key} #{n}: the plant reaches another variant"
            );
            assert_eq!(j.error["kind"], refused.kind(), "{key} #{n}");
        }
        Plan::Unplantable(_) => unreachable!(),
    }
}

#[test]
fn every_ir_variant_planted_is_refused_alike() {
    group("ir", ir::KEYS);
}

#[test]
fn every_power_and_pin_device_variant_planted_is_refused_alike() {
    group("power", power::KEYS);
    group("pin_device", pin_device::KEYS);
}

#[test]
fn every_other_nested_variant_planted_is_refused_alike() {
    for (m, keys) in &modules()[2..] {
        if *m != "pin_device" {
            group(m, keys);
        }
    }
}

/// The CLI checks' kinds and the read's: each plant refused alike, by its
/// kind, and (for a check) a specification `Specification::validate` accepts.
#[test]
fn every_check_and_read_kind_is_refused_alike() {
    for (prefix, kinds) in [
        ("cli", &aethelgard_cli::check_kinds::ALL[..]),
        ("read", &READ[..]),
    ] {
        for kind in kinds {
            let key = format!("{prefix}::{kind}");
            let plants = rows(&key);
            assert!(!plants.is_empty(), "{key}: no plant");
            for (n, row) in plants.into_iter().enumerate() {
                let j = judge(&key, n, row);
                assert_eq!(j.error["kind"], *kind, "{key} #{n}: {}", j.error);
                if prefix == "cli" {
                    assert_eq!(j.code, Some(2), "{key} #{n}");
                    let spec = j.spec.unwrap().unwrap();
                    assert_eq!(spec.validate().map_err(|e| e.kind()), Ok(()), "{key} #{n}");
                }
            }
        }
    }
}

/// Every plant names a listed key, every reason is final, and the list holds
/// each enum whole (the matches are exhaustive by construction).
#[test]
fn every_plant_names_a_listed_key_and_no_reason_is_pending() {
    let mut keys: Vec<String> = Vec::new();
    for (m, ks) in modules() {
        for (v, plan) in ks {
            if let Plan::Unplantable(why) = plan {
                assert!(!why.starts_with("PENDING"), "{m}::{v}: {why}");
                assert!(!why.is_empty(), "{m}::{v}: no reason");
            }
            if matches!(plan, Plan::Plant | Plan::Parse) {
                keys.push(format!("{m}::{v}"));
            }
        }
    }
    keys.extend(
        aethelgard_cli::check_kinds::ALL
            .iter()
            .map(|k| format!("cli::{k}")),
    );
    keys.extend(READ.iter().map(|k| format!("read::{k}")));
    for row in fixture() {
        let key = row["key"].as_str().unwrap();
        assert!(
            keys.iter().any(|k| k == key),
            "{key}: a plant whose key is not listed"
        );
    }
}

/// `AET_4425_PROBE='<plant line>'`: a candidate plant's in-process refusal and
/// both commands' answers, for finding a plant. Not a test of anything.
#[test]
#[ignore]
fn probe() {
    let row: Value = serde_json::from_str(&std::env::var("AET_4425_PROBE").unwrap()).unwrap();
    let b = bytes(&row).unwrap();
    let spec: Result<Specification, _> = serde_json::from_slice(&b);
    match spec {
        Ok(s) => match s.validate() {
            Err(e) => println!("PROBE in-process {:?} kind {}", ir::key(&e), e.kind()),
            Ok(()) => println!("PROBE in-process Ok"),
        },
        Err(e) => println!("PROBE parse error {e}"),
    }
    let dir = std::env::temp_dir().join(format!("aet-4425-probe-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("plant.json");
    std::fs::write(&p, &b).unwrap();
    for cmd in [["validate", "--file"], ["verify", "--spec"]] {
        let (code, v) = aethelgard(&[cmd[0], cmd[1], p.to_str().unwrap()]);
        println!("PROBE {} {code:?} {}", cmd[0], v["error"]);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

kinds!(ir: Ir, nested {
    Ir::Power { kind, .. } => power::key(kind),
    Ir::Hse(r) => hse::key(r),
    Ir::Pwm(r) => pwm::key(r),
    Ir::PinDevice(r) => pin_device::key(&r.kind),
    Ir::Radio(r) => radio::key(&r.kind),
    Ir::Offboard(r) => offboard::key(&r.kind),
    Ir::PinSpeedUnserved { refusal, .. } => speeds::key(refusal),
}, {
    UnsupportedSchemaVersion => parse,
    VariantMissing => parse,
    UnsupportedLayerCount => plant,
    LayerTable => plant,
    LayerRole => plant,
    PlaneNet => plant,
    PlaneLayout => plant,
    DielectricTable => plant,
    FinishedThickness => plant,
    StackupValue => plant,
    StackupSourceUncited => plant,
    ConditionAcknowledgementMalformed => plant,
    StackupSourceForeign => plant,
    InvalidSource => plant,
    RuleBelowFloor => plant,
    ClearanceNotBelowReliefGap => plant,
    OutlineBound => plant,
    UnsupportedViaRule => plant,
    ClassBelowMinimum => plant,
    ClassAboveMaximum => plant,
    ViaRingUnderRules => plant,
    ThermalViasZero => unplantable("the rule is the buck row's thermal_vias in crates/aethelgard-ir/data/power-parts.json, not a spec field (thermal.rs:80 judges the table's row)"),
    ThermalViasUnsourced => unplantable("sources are the parts row's, not a spec field (thermal.rs:95)"),
    ThermalViaRingUnderRules => unplantable("board via rules are held to 300/600 um (board.rs:768), so the board ring is 150 um, equal to the table's 150 um ring (thermal.rs:109)"),
    ThermalViaPitch => unplantable("pitch and drill are the parts row's (1000/254), not a spec field (thermal.rs:118)"),
    ThermalViaLayers => unplantable("a validated board always has a GND plane (4 layers) or B.Cu (2 layers), so the joined layer list is never empty or invalid (thermal.rs:129; board.rs:565)"),
    DuplicateClassName => plant,
    ClassNoNets => plant,
    NeckNotNarrower => plant,
    NeckLengthZero => plant,
    NeckNoParts => plant,
    NeckPartTwice => plant,
    ClassUnknownNet => plant,
    ClassNetNotLiteral => plant,
    NetInTwoClasses => plant,
    PairNets => plant,
    PairOnRail => plant,
    InvalidIdentifier => plant,
    NoVoltageDomain => plant,
    DuplicateDomainId => plant,
    ZeroNominalVoltage => plant,
    ZeroFanoutCap => plant,
    FanoutCapUnjudged => plant,
    FanoutCapNoPlane => plant,
    ToleranceOutOfRange => plant,
    UnknownDomain => plant,
    SupplyMismatch => plant,
    DuplicateBusId => plant,
    UnsupportedI2cSpeed => plant,
    ZeroPullUp => plant,
    ZeroSpiSpeed => plant,
    DuplicateReference => plant,
    UnknownBus => plant,
    I2cAddressOutOfRange => plant,
    DuplicateI2cAddress => plant,
    DuplicateNetName => plant,
    NetShadowsDomain => plant,
    DuplicateNetConstraint => plant,
    UnknownNet => plant,
    ZeroCapacitance => plant,
    ZeroRiseTime => plant,
    ZeroImpedance => plant,
    MalformedSpecificationHash => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:4867(validate))"),
    AlternateFunctionOutOfRange => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:4965(validate))"),
    InvalidCeiling => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:4973(validate))"),
    NetAssignedTwice => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:4977(validate))"),
    DuplicatePin => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:4989(validate))"),
    AnalogPadPin => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:5000(validate))"),
    AnalogLineNotI2c => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:5543(validate_analog_lines))"),
    MissingAnalogLine => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:5577(validate_analog_lines))"),
    AnalogBusMismatch => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:5569(validate_analog_lines))"),
    I2cDeviceIndex => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:5509(validate_i2c_devices))"),
    I2cDevicePeripheral => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:5503(validate_i2c_devices))"),
    SpiDeviceIndex => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:5421(validate_spi_devices))"),
    SpiDevicePeripheral => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:5410(validate_spi_devices))"),
    SpiDeviceSelect => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:5415(validate_spi_devices))"),
    ReferenceCollision => plant,
    BorLevelOutOfRange => plant,
    PowerPartsTable => unplantable("unplantable: only from a malformed compiled-in table (power_parts.rs:3147(refused))"),
    PartsTable => unplantable("unplantable: only from a malformed compiled-in table (parts.rs:949(refused))"),
    OutputSpeedTable => unplantable("unplantable: only from a malformed compiled-in table (speeds.rs:255(refused))"),
    AmbiguousPartName => plant,
    PartNameCase => plant,
    SupplyOutsidePart => plant,
    IoOutsidePart => plant,
    UnjudgedSpiConstraint => plant,
    UnjudgedDomainConstraint => plant,
    LifecycleNotAccepted => plant,
    LifecycleStatusMismatch => plant,
    LifecycleAcceptedTwice => plant,
    LifecycleStatementInvalid => plant,
    LifecycleAcceptanceUnused => plant,
    UnwitnessedRegisterMalformed => plant,
    UnwitnessedClassUnknown => plant,
    UnwitnessedFieldsEmpty => plant,
    UnwitnessedFieldTwice => plant,
    UnwitnessedAcknowledgedTwice => plant,
    PartOnWrongBus => plant,
    I2cAddressNotOffered => plant,
    SpiClockAbovePart => plant,
    SpiLineMismatch => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:5349(validate_spi_lines))"),
    PinSpeedMismatch => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:5104(validate_pin_speeds); lib.rs:5107(validate_pin_speeds))"),
    PinSpeedNotSolved => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:5126(validate_pin_speeds))"),
    CeilingNotDerived => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:5598(validate_analog_lines); lib.rs:5613(validate_analog_lines))"),
    SpeedBusMismatch => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:5640(validate_i2c_speeds))"),
    BusTooFast => plant,
    PullUpBelowSinkFloor => plant,
    PullUpAboveRiseCeiling => plant,
    BusCapacitanceOverLimit => plant,
    MotorTimingShape => plant,
    ZeroMotorRate => plant,
    PulseRange => plant,
    PulseExceedsPeriod => plant,
    UnjudgedMotorConstraint => plant,
    MotorOutputMismatch => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:5261(validate_motor_outputs))"),
    MotorPullMismatch => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:5274(validate_motor_outputs))"),
    DuplicateSerialLabel => plant,
    SerialPeripheralLpuart => plant,
    UnknownSerialPeripheral => plant,
    SerialPeripheralTwice => plant,
    SerialFramingShape => plant,
    SerialFramingContradictsRole => plant,
    SerialNegotiatedOffCrsf => plant,
    SerialNegotiatedAtCitedBaud => plant,
    PeerDeviationBelowCited => plant,
    PeerDeviationNotCited => plant,
    ConsoleBaudNotRoundTrip => plant,
    SerialBaudReadAsKbaud => plant,
    UnjudgedSerialConstraint => plant,
    SerialPortMismatch => unplantable("unplantable: only from SolvedTopology::validate (serial.rs:839(validate_solved))"),
    SpiControllerMismatch => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:5170(validate_controllers))"),
    I2cTimingMismatch => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:5185(validate_controllers))"),
    TimerShared => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:5307(validate_motor_outputs))"),
    UnsupportedClock => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:5233(validate_motor_outputs))"),
    VosLimitExceeded => unplantable("only a SolvedTopology reaches lib.rs:5205; spec-side clock.rs:800 needs pll1_q fastest over 150 MHz but the solved tree is 64 MHz and the HSE budget is under 1e6 ppm (tried ppm to 999999 and hz 5-50 MHz on sentinel-02-bench-hse8: ok, HseBudgetUnbounded or HseTreeUnreachable)"),
    FlashWaitStatesBelowTable => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:5214(validate_motor_outputs))"),
    ForeignClockZero => plant,
    ForeignClockNotArduPilots => unplantable("unplantable: only from ardupilot_clock::hold (ardupilot_clock.rs:102(hold))"),
    ForeignClockOscillatorUnsupported => unplantable("unplantable: only from ardupilot_clock::hold (ardupilot_clock.rs:89(hold); ardupilot_clock.rs:97(hold))"),
    ForeignClockUsarts => plant,
    ForeignClockMuxSplit => plant,
    UnknownConnectorPart => plant,
    ConnectorPinUnknown => plant,
    ConnectorPinRepeated => plant,
    ConnectorPinMissing => plant,
    ConnectorNetUnknown => plant,
    TestPointNetUnknown => plant,
    TestPointReferenceTaken => plant,
    TestPointNetRepeated => plant,
    NoProgrammingPath => plant,
    SupplyHasNoSource => plant,
    SupplyHasTwoSources => plant,
    ConnectorBudgetMissing => plant,
    ConnectorBudgetNotApplicable => plant,
    ConnectorReferenceReserved => plant,
    ConnectorBudgetTooLarge => plant,
    UnknownConnectorStandard => plant,
    ConnectorPartContradictsStandard => plant,
    ConnectorSupplyContradictsStandard => plant,
    ConnectorPinContradictsStandard => plant,
    ConnectorSerialRoleContradictsStandard => plant,
    SerialPortNotAtConnector => plant,
    MissingBusConstraint => plant,
    EmitterReference => plant,
    ReservedName => plant,
    InvalidDeviceName => plant,
    LoadNamesNoPart => plant,
    LoadNamesCountedPart => plant,
    PartWithoutRow => plant,
    UnboundedPinCapacitance => plant,
    PartNotDrawable => check,
    ForwardUndeclared => plant,
    ImuAxesNotPerpendicular => plant,
    OrientationOnNonImu => plant,
    ImuAxesNotCited => unplantable("lib.rs:3809: needs an IMU row (ardupilot.kind=imu) with null axes or frame; the only such row, ICM42688P, cites both, and ICM20948 has ardupilot null so it refuses as OrientationOnNonImu first; the parts table is embedded, not a spec field"),
    RiseTimeTooSlow => plant,
    SupplyOutsideSpeedTable => plant,
    MissingSpiConstraint => plant,
    SpiModeNotDriven => unplantable("unreachable from a specification: every SPI row of crates/aethelgard-ir/data/parts.json (ICM20948, ICM42688P, W25Q64JVxIQ) lists mode 0 and the parts table is compiled in; lib.rs:4831 fires only for a test-built table (parts.rs:1757)"),
    PinCapacitanceOutOfRange => plant,
    PinCapacitanceBelowI2cCi => plant,
    PinCapacitanceAlreadyCited => plant,
    PinCapacitanceBelowTypical => plant,
    MotorTiming => plant,
    OffDomainAboveLimit => plant,
    SerialBaudOutOfRange => plant,
    SerialBaudTolerance => plant,
});
kinds!(power: Power, nested {}, {
    PowerPartUnknown => plant,
    BatterySideUnmodelled => unplantable("power.rs:5237 battery_side_against (via ground_split::check, ground_split.rs:184): each unmodelled guard sits behind an earlier refusal (battery-fed LDO is PowerPartUnknown, a buck with no junction is BuckJunctionOverLimit/earlier, tried on examples/sentinel-03.json); the rest need a non-positive table figure; no test exists."),
    PowerValueInvalid => plant,
    DomainWithoutSource => plant,
    DomainWithTwoSources => plant,
    PowerLoop => plant,
    BatteryOutsideRegulatorInput => plant,
    DomainOutsideConsumer => plant,
    RegulatorOutsideDomain => plant,
    DropoutViolated => plant,
    BuckHeadroomViolated => plant,
    OnTimeTooShort => unplantable("power.rs:3133-3137: LMR33630 ton_min_max is 108 ns, so VOUT,min/(VIN,max*fSW,max) < 108 ns needs VIN about 97 V on a 5 V output, or a VOUT under 0.86 V at 17.4 V; no spec edit reaches it (battery max cells 5-8 refuse DoubledPackOverAbsoluteMaximum first; the test changes the parts table copy)"),
    RegulatorOverloaded => plant,
    PowerInputOverloaded => plant,
    JunctionTooHot => plant,
    BoardOutsidePartTemperature => plant,
    ExternalPartMissing => plant,
    ExternalPartOutOfRange => plant,
    SenseFullScaleExceeded => plant,
    SenseSourceImpedance => plant,
    CrossingInvalid => plant,
    CrossingDomainMismatch => plant,
    CrossingPullUp => plant,
    CrossingTooFast => plant,
    MisoRoundTripTooSlow => plant,
    OutputDelayMissing => plant,
    BatteryInputUndamped => plant,
    BuckJunctionOverLimit => plant,
    EffectiveCapacitanceBelowMinimum => plant,
    SupplyFloorBelowBorRising => plant,
    ControlPinUnwired => plant,
    DcBiasBeyondCurve => unplantable("the only curve-bearing capacitor GCM32EC71H106KA03's curve (data/power-parts.json) ends at 50000 mV, its rated voltage; power.rs:4594 needs a working voltage past it, which the 36 V regulator inputs and the rating checks refuse first; the test shortens the curve in a table copy"),
    DropLimitUndeclared => plant,
    RegulatedDomainUnloaded => plant,
    SupplyCurrentNotCounted => plant,
    ControlAfterInvalid => plant,
    RadioRailUnsequenced => plant,
    LineLevelUnmet => plant,
    CrossingOeUnheld => plant,
    RadioSupplyBelowMinimum => plant,
    DoubledPackOverAbsoluteMaximum => plant,
    BatteryInputUnprotected => plant,
    ProtectionPartOutOfRange => plant,
    FuseMeltsOnHotPlug => plant,
    FuseInMotorPath => plant,
    EscUndeclared => plant,
    PeakCurrentOverLimit => plant,
    SupervisorBelowDeviceFloor => unplantable("unreachable from a specification: supervisor.rs:1351 needs a device VCC minimum above the supervisor's falling minimum (TLV803S 2870, TPS3839G33 3003 mV, power-parts.json), but the highest device minimum is the flash's 2700 mV (parts.json supply_by_read_clock) and its None case needs a bus clock past 133 MHz, which SpiClockAbovePart refuses first (lib.rs:4819); the existing test (readiness_4300k.rs:472) changes the table"),
    SupervisorAboveRail => plant,
    SupervisorOutOfRange => plant,
    RailMonitorInvalid => plant,
    RailMonitorTieInvalid => plant,
    GroundSplitNetName => plant,
    GroundSplitMemberUnknown => plant,
    GroundSplitMemberTwice => plant,
    GroundSplitGateReturn => plant,
    GroundSplitNoMembers => plant,
    GroundSplitTieUnheld => plant,
    GroundSplitTieOverRated => plant,
    GroundSplitPlaneNet => plant,
    GroundSplitTwoLayers => plant,
    PortBudgetDomain => plant,
    PortBudgetConnector => plant,
    PortBudgetUnrated => plant,
    PortBudgetOverContact => plant,
    PortBudgetOverLoad => plant,
});
kinds!(hse: Hse, nested {}, {
    HsePartNotCrystal => plant,
    HseDeclarationZero => plant,
    HseFrequencyOutOfRange => plant,
    HseTemperatureOutsidePart => plant,
    HseLifeBeyondAging => plant,
    HseGmCritExceeded => unplantable("clock.rs:580 gm_crit(row) reads only the crystal's table row, and data/power-parts.json holds one crystal (ABM8AIG-16.000MHZ-12-2Z-T3) which holds; no spec field moves it, the test swaps the row (hse.rs:352)"),
    HseBudgetUnbounded => plant,
    HseLoadCapsUnfit => plant,
    HseTreeUnreachable => plant,
    PllReferenceNotInsideRange => unplantable("unreachable from a specification: clock.rs judge_tree judges words from solve.rs h1_words (hse_clock), which a spec edit cannot reach; the declared HSE only yields HseTreeUnreachable (7 of 22 frequencies 4-50 MHz) or passes (15); only an edited SolvedTopology reaches it (tests/hse.rs judged())"),
    PllVcoSelectMismatch => unplantable("unreachable from a specification: clock.rs judge_tree judges words from solve.rs h1_words (hse_clock), which a spec edit cannot reach; the declared HSE only yields HseTreeUnreachable (7 of 22 frequencies 4-50 MHz) or passes (15); only an edited SolvedTopology reaches it (tests/hse.rs judged())"),
    PllVcoOutOfRange => unplantable("unreachable from a specification: clock.rs judge_tree judges words from solve.rs h1_words (hse_clock), which a spec edit cannot reach; the declared HSE only yields HseTreeUnreachable (7 of 22 frequencies 4-50 MHz) or passes (15); only an edited SolvedTopology reaches it (tests/hse.rs judged())"),
    PllOutputDisabled => unplantable("unreachable from a specification: clock.rs judge_tree judges words from solve.rs h1_words (hse_clock), which a spec edit cannot reach; the declared HSE only yields HseTreeUnreachable (7 of 22 frequencies 4-50 MHz) or passes (15); only an edited SolvedTopology reaches it (tests/hse.rs judged())"),
    PllWordsUndecodable => unplantable("unreachable from a specification: clock.rs judge_tree judges words from solve.rs h1_words (hse_clock), which a spec edit cannot reach; the declared HSE only yields HseTreeUnreachable (7 of 22 frequencies 4-50 MHz) or passes (15); only an edited SolvedTopology reaches it (tests/hse.rs judged())"),
    HseClockMismatch => unplantable("clock.rs:657,664,782 compare the solver's own tree with its declaration, derived in one pass by solve::solved_clock inside validate (lib.rs:4081); tried 8 external hz_num/hz_den pairs on hse8, each is ok, HseTreeUnreachable or HseFrequencyOutOfRange; the test edits a SolvedTopology by hand"),
    HseCopyNotSolved => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:5258(validate_motor_outputs))"),
});
kinds!(pwm: Pwm, nested {}, {
    IdleSpelledTwice => plant,
    ResolutionNotDerivable => plant,
    PulseNotOnTick => plant,
    IdleNotOnTick => plant,
    IdleExceedsPeriod => plant,
});
kinds!(pin_device: PinDevice, nested {}, {
    PartHasBus => plant,
    PartWithoutBus => plant,
    SupplyPinUndeclared => plant,
    UnknownDomain => plant,
    SupplyOutOfRange => plant,
    StrapUndeclared => plant,
    StrapLevelInvalid => plant,
    UnknownDevicePin => plant,
    DevicePinBoundTwice => plant,
    DevicePinUnbound => plant,
    SignalKindMismatch => plant,
    SignalShape => plant,
    LogicLevelIncompatible => plant,
    UnheldDuringReset => unplantable("pin_devices.rs:1255 needs an MCU-driven pin whose parts row lacks pull_down_ohms_typical; every driven pin of DRV8876/DRV8833 has one and other pins refuse as SignalKindMismatch; the committed test edits a copy of the table"),
    OpenDrainUnpulled => plant,
    PullOverDrive => plant,
    PartLimitUndeclared => plant,
    PartLimitDeclaredTwice => plant,
    TemperatureUndeclared => plant,
    TemperatureDeclaredTwice => plant,
    PassivePartUnknown => plant,
    AdcFullScaleExceeded => plant,
    AdcOutputCurrentExceeded => unplantable("pin_devices.rs:1461: the only current_output row (DRV8876PWPR IPROPI, parts.json) sources at most 2.1 mA at its highest banded full scale (2000 mA) against output_max_ua 3000; a larger full_scale is PartLimitUndeclared first. Only a table copy reaches it (pin_devices.rs test :420)."),
    AdcSourceImpedance => plant,
    BridgeModeUnknown => plant,
    BridgeModeStrapMismatch => plant,
    BridgeChannelUnknown => plant,
    BridgeInputUnknown => plant,
    BridgeInputShared => plant,
    BridgeIdlePulsed => plant,
    BridgeIdleDrives => plant,
    BridgeForbiddenState => unplantable("pin_devices.rs:1894: no committed parts.json mode row declares a non-empty `forbidden` list, so no specification edit reaches it; the test (pin_devices.rs:580) edits a table copy."),
    InputRateAbovePart => plant,
    PinDeviceUndeclared => unplantable("unplantable: only from SolvedTopology::validate (pin_devices.rs:2062(validate_solved); pin_devices.rs:2105(validate_solved))"),
    BridgeUndeclared => plant,
    SenseAdcMismatch => unplantable("unplantable: only from SolvedTopology::validate (pin_devices.rs:2073(validate_solved))"),
    PullAboveMcuTolerance => plant,
    McuPinStructureUnheld => plant,
    TripReferenceGrounded => plant,
    TripBelowFullScale => plant,
    TripSenseUnbound => plant,
    BulkUndeclared => plant,
    BulkNotAllowed => plant,
    BulkUnderRated => plant,
});
kinds!(radio: Radio, nested {}, {
    RadioTableMalformed => unplantable("unplantable: only from a malformed compiled-in table (radio.rs:316(table)*)"),
    RadioPartUnknown => plant,
    RadioPortUndeclared => plant,
    RadioPortRole => plant,
    RadioPortShared => plant,
    RadioSupplyUnknown => plant,
    RadioSupplyOutOfRange => plant,
    RadioEnableNotPulled => plant,
    RadioStrapUndeclared => plant,
    RadioStrapUnknown => plant,
    RadioStrapUndriven => plant,
    RadioStrapWrongLevel => plant,
    RadioStrapPullTo => plant,
    RadioDecouplingUndeclared => plant,
    RadioPassivePartUnknown => plant,
    RadioBoardLayers => plant,
    RadioModuleTwice => plant,
    RadioSupplyUnsourced => plant,
    RadioPullTooWeak => plant,
    RadioEnableTooFast => plant,
    RadioDecouplingShort => plant,
});
kinds!(offboard: Offboard, nested {}, {
    MotorPullNotDown => plant,
    MotorPullOutsideBound => plant,
    MotorPullFloorUnreachable => plant,
    MotorPullBoundEmpty => plant,
    PowerPartUnknown => plant,
    ReservedPinTwice => plant,
    ReservedPinEngineReserved => plant,
    ConnectorPinNotFt => plant,
    McuPinStructureUnheld => plant,
    MotorPinResetPull => plant,
});
kinds!(speeds: Speeds, nested {}, {
    SupplyOutsideTable => unplantable("unplantable: only from SolvedTopology::validate (speeds.rs:153, OutputSpeeds::band, through solve::pin_speed; wrapped as PinSpeedUnserved only at lib.rs:5116 in validate_pin_speeds); a specification's SPI supply outside the table is refused first by solve_static as the top-level SupplyOutsideSpeedTable (lib.rs:3656-3665)"),
    LoadAboveTable => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:5115(validate_pin_speeds))"),
    TooFastForPin => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:5115(validate_pin_speeds))"),
    RiseFasterThanPin => unplantable("unplantable: only from SolvedTopology::validate (lib.rs:5115(validate_pin_speeds))"),
});
