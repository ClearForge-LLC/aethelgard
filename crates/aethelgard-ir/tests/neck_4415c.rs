//! `AET-WO-4415c` (c1; ruled 2026-11-29T18:59Z, 19:47Z and 20:31Z): a net
//! class's `neck { width_um, max_length_um, parts }`. Optional and not
//! written back when absent; an explicit `null` is refused. Declared, its
//! width is at the class minimum or over and under the class's own width,
//! its length is not zero, and its parts are listed once each and at least
//! one; anything else is refused by name. Sentinel-03 is the clean twin.

use aethelgard_ir::Specification;
use serde_json::{Value, json};

#[path = "common/power_table.rs"]
mod power_table;
use power_table::{refused, sentinel_03, sentinel_03_unsplit, spec};

/// Sentinel-03's `POWER` class (500 µm, `VDD_3V3_RF` among its nets).
fn power(v: &mut Value) -> &mut Value {
    v["net_classes"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|c| c["name"] == "POWER")
        .unwrap()
}

fn necked(neck: Value) -> Value {
    let mut v = sentinel_03();
    power(&mut v)["neck"] = neck;
    v
}

#[test]
fn a_neck_validates_and_is_written_back() {
    let s = spec(&necked(
        json!({"width_um": 200, "max_length_um": 1500, "parts": ["U31"]}),
    ));
    s.validate().unwrap();
    let back = serde_json::to_value(&s).unwrap();
    let c = back["net_classes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "POWER")
        .unwrap();
    assert_eq!(c["neck"]["parts"], json!(["U31"]));
}

#[test]
fn an_absent_neck_is_none_and_not_written_back() {
    // Sentinel-03 declares U31's neck since `AET-WO-4423` A1: the board before it.
    let s = spec(&sentinel_03_unsplit());
    assert!(s.net_classes.iter().all(|c| c.neck.is_none()));
    let back = serde_json::to_value(&s).unwrap();
    for c in back["net_classes"].as_array().unwrap() {
        assert!(c.get("neck").is_none(), "{c}");
    }
}

#[test]
fn an_explicit_null_is_refused() {
    let e = serde_json::from_value::<Specification>(necked(Value::Null)).unwrap_err();
    assert!(e.to_string().contains("invalid type: null"), "{e}");
}

#[test]
fn each_malformed_neck_is_refused_by_name() {
    for (neck, kind) in [
        (
            json!({"width_um": 50, "max_length_um": 1500, "parts": ["U31"]}),
            "ClassBelowMinimum",
        ),
        (
            json!({"width_um": 500, "max_length_um": 1500, "parts": ["U31"]}),
            "NeckNotNarrower",
        ),
        (
            json!({"width_um": 200, "max_length_um": 0, "parts": ["U31"]}),
            "NeckLengthZero",
        ),
        (
            json!({"width_um": 200, "max_length_um": 1500, "parts": []}),
            "NeckNoParts",
        ),
        (
            json!({"width_um": 200, "max_length_um": 1500, "parts": ["U31", "U31"]}),
            "NeckPartTwice",
        ),
    ] {
        let e = refused(&necked(neck.clone()));
        assert_eq!(e.kind(), kind, "{neck}: {e}");
    }
    let e = refused(&necked(
        json!({"width_um": 200, "max_length_um": 1500, "parts": ["U31", "U31"]}),
    ));
    assert_eq!(e.id(), Some("POWER"));
    assert!(e.to_string().contains("`U31` twice"), "{e}");
}

#[test]
fn an_unknown_field_is_refused() {
    let e = serde_json::from_value::<Specification>(necked(
        json!({"width_um": 200, "max_length_um": 1500, "parts": ["U31"], "length_um": 1}),
    ))
    .unwrap_err();
    assert!(e.to_string().contains("unknown field"), "{e}");
}
