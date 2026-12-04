//! `AET-WO-4415` e (`spike/4415/DESIGN.md` §1): `power.ground_split`, a power
//! ground joined to `GND` by one declared tie. It is optional and not
//! written back when absent; declared, it is judged against the tree and
//! refused by name. Sentinel-03 with J6–J8's ground pins on the power ground
//! is the clean case: U10 and the input are members.

use aethelgard_ir::Specification;
use aethelgard_ir::power::Refusal;
use serde_json::{Value, json};

#[path = "common/power_table.rs"]
mod power_table;
use power_table::{assert_power, refused, sentinel_03, spec};

const N1: &str = "GND_PWR";

/// The block on `v`, with `members`; R70 the tie.
fn declare(v: &mut Value, members: Value) {
    let tie = json!({"reference": "R70", "part": "CRCW0402_Z_0"});
    v["power"]["ground_split"] =
        json!({"net": N1, "members": members, "tie": tie, "source": "planted"});
}

/// The IR's sentinel-02-power, on two layers.
fn sentinel_02_power() -> Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/sentinel-02-power.json"
    );
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// Sentinel-03 with the block (U10 and the input its members) and, when
/// `ports`, J6–J8's ground pins on it.
fn split(ports: bool) -> Value {
    let mut v = sentinel_03();
    declare(&mut v, json!({"input": true, "regulators": ["U10"]}));
    if ports {
        for c in v["connectors"].as_array_mut().unwrap() {
            if ["J6", "J7", "J8"].contains(&c["reference"].as_str().unwrap()) {
                for p in c["pins"].as_array_mut().unwrap() {
                    if p["net"] == "GND" {
                        p["net"] = json!(N1);
                    }
                }
            }
        }
    }
    v
}

/// A planted change, the refusal it draws and the id it names.
type Case = (fn(&mut Value), Refusal, &'static str);

fn block(v: &mut Value) -> &mut Value {
    &mut v["power"]["ground_split"]
}

#[test]
fn a_split_validates_with_its_ports_on_the_power_ground_and_is_written_back() {
    let v = split(true);
    let s = spec(&v);
    s.validate().unwrap();
    let g = s.power.as_ref().unwrap().ground_split.as_ref().unwrap();
    assert_eq!((g.net.as_str(), g.tie.reference.as_str()), (N1, "R70"));
    assert_eq!(aethelgard_ir::ground_split::net(&s), Some(N1));
    let back = serde_json::to_value(&s).unwrap();
    assert_eq!(back["power"]["ground_split"], v["power"]["ground_split"]);
    assert!(
        aethelgard_ir::names::own_nets(&s)
            .unwrap()
            .contains(&N1.to_owned())
    );
    assert!(
        aethelgard_ir::power::references(s.power.as_ref().unwrap()).contains(&&"R70".to_owned())
    );
}

#[test]
fn an_absent_split_is_none_and_not_written_back_and_a_null_is_refused() {
    let s = spec(&sentinel_03());
    assert!(s.power.as_ref().unwrap().ground_split.is_none());
    assert_eq!(aethelgard_ir::ground_split::net(&s), None);
    assert!(
        serde_json::to_value(&s).unwrap()["power"]
            .get("ground_split")
            .is_none()
    );
    let mut v = sentinel_03();
    v["power"]["ground_split"] = Value::Null;
    let e = serde_json::from_value::<Specification>(v).unwrap_err();
    assert!(e.to_string().contains("invalid type: null"), "{e}");
}

#[test]
fn a_port_on_an_undeclared_power_ground_is_an_unknown_net() {
    let mut v = split(true);
    v["power"].as_object_mut().unwrap().remove("ground_split");
    let e = refused(&v);
    assert_eq!(e.kind(), "ConnectorNetUnknown", "{e}");
}

#[test]
fn each_malformed_block_is_refused_by_name() {
    // From the ports on `GND`, so a renamed net leaves no port on a net that
    // no longer exists.
    let cases: [Case; 8] = [
        (
            |v| block(v)["net"] = json!("Gnd"),
            Refusal::GroundSplitNetName,
            "Gnd",
        ),
        (
            |v| block(v)["net"] = json!("VDD_3V3"),
            Refusal::GroundSplitPlaneNet,
            "VDD_3V3",
        ),
        (
            |v| block(v)["members"] = json!({"input": false, "regulators": []}),
            Refusal::GroundSplitNoMembers,
            N1,
        ),
        (
            |v| block(v)["members"]["regulators"] = json!(["U10", "U99"]),
            Refusal::GroundSplitMemberUnknown,
            "U99",
        ),
        (
            |v| block(v)["members"]["regulators"] = json!(["U10", "U10"]),
            Refusal::GroundSplitMemberTwice,
            "U10",
        ),
        (
            |v| block(v)["members"]["regulators"] = json!(["U10", "U13"]),
            Refusal::GroundSplitGateReturn,
            "U13",
        ),
        (
            |v| block(v)["tie"]["part"] = json!("LMR33630ADDA"),
            Refusal::GroundSplitTieUnheld,
            "R70",
        ),
        (
            |v| block(v)["tie"]["part"] = json!("NO_SUCH_PART"),
            Refusal::GroundSplitTieUnheld,
            "R70",
        ),
    ];
    for (f, kind, id) in cases {
        let mut v = split(false);
        f(&mut v);
        assert_power(&refused(&v), kind, id);
    }
}

#[test]
fn a_split_on_a_two_layer_board_is_refused() {
    let mut v = sentinel_02_power();
    declare(&mut v, json!({"input": true, "regulators": []}));
    let e = refused(&v);
    assert_power(&e, Refusal::GroundSplitTwoLayers, N1);
}

#[test]
fn a_power_ground_named_as_a_declared_net_is_refused_at_the_names() {
    let mut v = split(false);
    block(&mut v)["net"] = json!("CRSF_TX");
    let e = refused(&v);
    assert!(e.to_string().contains("CRSF_TX"), "{e}");
    assert_eq!(e.kind(), "ReservedName", "{e}");
}

/// Q-e1, ruled (b) at 2026-12-03T21:46Z: `emit` refuses a declared split
/// until stage g, naming what it does not draw, the tie first, then each
/// member (the input by its connector). A block whose only grounds are
/// ports is no member, so still `GroundSplitNoMembers` (DESIGN §1.2's row).
#[test]
fn what_emit_cannot_draw_is_named_and_ports_alone_are_no_member() {
    let s = spec(&split(true));
    assert_eq!(
        aethelgard_ir::ground_split::undrawn(&s),
        ["R70", "J4", "U10"]
    );
    assert!(aethelgard_ir::ground_split::undrawn(&spec(&sentinel_03())).is_empty());
    let mut v = split(true);
    block(&mut v)["members"] = json!({"input": false, "regulators": []});
    assert_power(&refused(&v), Refusal::GroundSplitNoMembers, N1);
}
