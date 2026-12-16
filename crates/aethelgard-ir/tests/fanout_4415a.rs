//! `AET-WO-4415a` (L-V1, ruled 2026-11-29T05:42Z): a voltage domain's
//! `fanout_max_um`, the longest routed exit to its plane a pin the supply gate
//! reads may take. It is optional and not written back when absent. Where
//! declared, it is a positive integer, on a domain the gate judges (a
//! `power.drop_limits` entry) that has a plane (`GND`'s is `PlaneLayout`'s);
//! anything else is refused by name, never ignored. Sentinel-03 is the clean
//! twin. Since `AET-WO-4423` A1 it declares `VDD_3V3`'s cap (1,500 µm), so the
//! absent case takes it away first.

use aethelgard_ir::Specification;
use serde_json::{Value, json};

#[path = "common/power_table.rs"]
mod power_table;
use power_table::{refused, sentinel_03, spec};

fn domain<'v>(v: &'v mut Value, id: &str) -> &'v mut Value {
    v["voltage_domains"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|d| d["id"] == id)
        .unwrap()
}

#[test]
fn a_cap_on_the_mcu_supply_validates_and_is_written_back() {
    let mut v = sentinel_03();
    domain(&mut v, "VDD_3V3")["fanout_max_um"] = json!(1500);
    let s = spec(&v);
    s.validate().unwrap();
    let d = s
        .voltage_domains
        .iter()
        .find(|d| d.id == "VDD_3V3")
        .unwrap();
    assert_eq!(d.fanout_max_um, Some(1500));
    let back = serde_json::to_value(&s).unwrap();
    assert_eq!(
        back["voltage_domains"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["id"] == "VDD_3V3")
            .unwrap()["fanout_max_um"],
        json!(1500)
    );
}

#[test]
fn an_absent_cap_is_none_and_not_written_back() {
    let mut v = sentinel_03();
    // The adopted board declares it (`AET-WO-4423` A1): the removal must find it.
    let declared = domain(&mut v, "VDD_3V3")
        .as_object_mut()
        .unwrap()
        .remove("fanout_max_um");
    assert_eq!(declared, Some(json!(1500)));
    let s = spec(&v);
    assert!(s.voltage_domains.iter().all(|d| d.fanout_max_um.is_none()));
    let back = serde_json::to_value(&s).unwrap();
    for d in back["voltage_domains"].as_array().unwrap() {
        assert!(d.get("fanout_max_um").is_none(), "{d}");
    }
}

#[test]
fn an_explicit_null_is_refused() {
    let mut v = sentinel_03();
    domain(&mut v, "VDD_3V3")["fanout_max_um"] = Value::Null;
    let e = serde_json::from_value::<Specification>(v).unwrap_err();
    assert!(e.to_string().contains("invalid type: null"), "{e}");
}

#[test]
fn a_zero_cap_is_refused() {
    let mut v = sentinel_03();
    domain(&mut v, "VDD_3V3")["fanout_max_um"] = json!(0);
    let e = refused(&v);
    assert_eq!(e.kind(), "ZeroFanoutCap", "{e}");
    assert_eq!(e.id(), Some("VDD_3V3"));
}

#[test]
fn a_cap_on_a_domain_the_gate_does_not_judge_is_refused() {
    // VDD_5V has no `power.drop_limits` entry on Sentinel-03.
    let mut v = sentinel_03();
    domain(&mut v, "VDD_5V")["fanout_max_um"] = json!(1500);
    let e = refused(&v);
    assert_eq!(e.kind(), "FanoutCapUnjudged", "{e}");
    assert_eq!(e.id(), Some("VDD_5V"));
}

#[test]
fn a_cap_on_a_domain_with_no_plane_is_refused() {
    // VDD_3V3_RF is judged (its own drop limit) and has no plane layer.
    let mut v = sentinel_03();
    domain(&mut v, "VDD_3V3_RF")["fanout_max_um"] = json!(1500);
    let e = refused(&v);
    assert_eq!(e.kind(), "FanoutCapNoPlane", "{e}");
    assert_eq!(e.id(), Some("VDD_3V3_RF"));
    assert!(e.to_string().contains("`VDD_3V3_RF` is no plane"), "{e}");
}
