//! The power tests' shared helpers (`tests/power.rs`, `tests/readiness_4300k.rs`,
//! `tests/radio_rail.rs`): Sentinel-03, a specification from JSON, its
//! refusal, a power refusal by kind and id, and
//! the embedded power parts table as JSON for a copy with one limit changed.

#![allow(dead_code)]

use aethelgard_ir::power::Refusal;
use aethelgard_ir::power_parts::POWER_PARTS_JSON;
use aethelgard_ir::{IrValidationError as E, Specification};
use serde_json::Value;

/// `examples/sentinel-03.json`, the committed power board, as JSON.
pub fn sentinel_03() -> Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/sentinel-03.json"
    );
    serde_json::from_str(&std::fs::read_to_string(path).expect("sentinel-03.json")).expect("json")
}

/// Sentinel-03 before `AET-WO-4424` stage 2 bound it: no tie on U32, neither
/// U30 nor U31.B bound, and neither's `monitor_tap_judged` acknowledgement.
/// For the tests that plant a binding themselves.
pub fn sentinel_03_unbound() -> Value {
    let mut v = sentinel_03();
    v["power"]["rail_monitors"][0]
        .as_object_mut()
        .expect("U32")
        .remove("tie")
        .expect("U32's tie");
    v["radio_modules"][0]["enable"]
        .as_object_mut()
        .expect("U30's enable")
        .remove("monitor_bound")
        .expect("U30 bound");
    v["power"]["uart_crossings"][0]["controls"][0]
        .as_object_mut()
        .expect("U31's OE")
        .remove("monitor_bound")
        .expect("U31.B bound");
    let acks = v["acknowledge_conditions"].as_array_mut().expect("acks");
    let n = acks.len();
    acks.retain(|a| {
        !a["id"]
            .as_str()
            .unwrap_or("")
            .starts_with("monitor_tap_judged:")
    });
    assert_eq!(acks.len(), n - 2, "U30's and U31.B's acknowledgements");
    v
}

/// Sentinel-03 before its ground split, neck and fanout cap: main
/// `e28b5518`'s `examples/sentinel-03.json` byte for byte, kept by
/// `AET-WO-4423` A1 as the CLI's `sentinel-03-unsplit.json`. For the tests that
/// plant those keys themselves.
pub fn sentinel_03_unsplit() -> Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../aethelgard-cli/tests/fixtures/sentinel-03-unsplit.json"
    );
    serde_json::from_str(&std::fs::read_to_string(path).expect("sentinel-03-unsplit.json"))
        .expect("json")
}

pub fn spec(v: &Value) -> Specification {
    serde_json::from_value(v.clone()).expect("a specification")
}

pub fn refused(v: &Value) -> E {
    spec(v).validate().expect_err("refused")
}

/// A power refusal of `kind` naming `id`, its `kind()` the refusal's name.
pub fn assert_power(err: &E, kind: Refusal, id: &str) {
    match err {
        E::Power { kind: k, id: i, .. } => {
            assert_eq!((*k, i.as_str()), (kind, id), "{err}");
            assert_eq!(err.kind(), kind.name(), "{err}");
        }
        other => panic!("not a power refusal: {other}"),
    }
}

/// The embedded table as JSON, for a copy with one limit changed.
pub fn table_json() -> Value {
    serde_json::from_str(POWER_PARTS_JSON).unwrap()
}

pub fn row<'v>(t: &'v mut Value, part: &str) -> &'v mut Value {
    t["parts"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|r| r["part"] == part)
        .unwrap()
}
