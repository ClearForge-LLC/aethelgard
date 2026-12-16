//! `AET-WO-4415` e (`spike/4415/DESIGN.md` §1): `power.ground_split`, a power
//! ground joined to `GND` by one declared tie. It is optional and not
//! written back when absent; declared, it is judged against the tree and
//! refused by name. Sentinel-03 with J6–J8's ground pins on the power ground
//! is the clean case: U10 and the input are members, and U11's and U13's
//! input currents cross the tie. Sentinel-03 adopted that split at
//! `AET-WO-4423` A1, so these tests plant it on the board before it
//! (`sentinel_03_unsplit`).

use aethelgard_ir::Specification;
use aethelgard_ir::power::Refusal;
use serde_json::{Value, json};

#[path = "common/power_table.rs"]
mod power_table;
use power_table::{assert_power, refused, sentinel_03, sentinel_03_unsplit, spec};

const N1: &str = "GND_PWR";

/// The block on `v`, with `members`; R70 the tie.
fn declare(v: &mut Value, members: Value) {
    let tie = json!({"reference": "R70", "part": "CRCW0402_Z_0"});
    v["power"]["ground_split"] =
        json!({"net": N1, "members": members, "tie": tie, "source": "planted"});
}

/// J9, an SM04B port: pin 1 on `rail`, pins 3 and 4 on `grounds`.
fn port(v: &mut Value, rail: &str, grounds: [Option<&str>; 2]) {
    let nets = [Some(rail), None, grounds[0], grounds[1]];
    let pins: Vec<Value> = (0..4)
        .map(|i| json!({"pin": (i + 1).to_string(), "net": nets[i], "offboard": null}))
        .collect();
    let j9 = json!({"reference": "J9", "part": "SM04B-GHS-TB", "standard": null, "pins": pins});
    v["connectors"].as_array_mut().unwrap().push(j9);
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
    let mut v = sentinel_03_unsplit();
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

/// The current the tie refuses, mA, from its refusal.
fn crossing(v: &Value) -> u64 {
    let e = refused(v);
    assert_power(&e, Refusal::GroundSplitTieOverRated, "R70");
    let m = e.to_string();
    m.split(" mA crosses")
        .next()
        .unwrap()
        .rsplit(' ')
        .next()
        .unwrap()
        .parse()
        .unwrap()
}

fn pins(v: &mut Value, reference: &str, from: &str, to: &str) {
    let c = v["connectors"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|c| c["reference"] == reference)
        .unwrap();
    for p in c["pins"].as_array_mut().unwrap() {
        if p["net"] == from {
            p["net"] = json!(to);
        }
    }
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
    let s = spec(&sentinel_03_unsplit());
    assert!(s.power.as_ref().unwrap().ground_split.is_none());
    assert_eq!(aethelgard_ir::ground_split::net(&s), None);
    assert!(
        serde_json::to_value(&s).unwrap()["power"]
            .get("ground_split")
            .is_none()
    );
    let mut v = sentinel_03_unsplit();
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

/// The crossing current is U11's and U13's inputs (613 mA, `DESIGN.md`
/// §1.1) under the tie's 1,500 mA. With J6–J8 still on `GND`, VDD_5V's
/// 2,000 mA crosses too; with the input off the members, U10's input crosses
/// and U11's and U13's do not.
#[test]
fn a_tie_the_crossing_current_overruns_is_refused_with_the_current() {
    assert_eq!(crossing(&split(false)), 613 + 2_000);
    let mut v = split(true);
    block(&mut v)["members"]["input"] = json!(false);
    spec(&v).validate().unwrap();
}

#[test]
fn each_malformed_block_is_refused_by_name() {
    // From the ports on `GND`: every refusal here comes before the tie's
    // rating, which that board overruns.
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
    // The input alone a member: every battery-fed input crosses, under the
    // tie's rating, so the block passes to step 20.
    let mut v = split(false);
    block(&mut v)["members"]["regulators"] = json!([]);
    block(&mut v)["net"] = json!("CRSF_TX");
    for l in v["power"]["loads"].as_array_mut().unwrap() {
        if l["domain"] == "VDD_5V" {
            l["milliamps"] = json!(100);
        }
    }
    let e = refused(&v);
    assert!(e.to_string().contains("CRSF_TX"), "{e}");
    assert_eq!(e.kind(), "ReservedName", "{e}");
}

/// Each other way a current crosses, from J6–J8 on `GND` (2,613 mA): J3's
/// 50 mA on `VDD_3V3`, when its ground pin is on the power ground; and U13
/// fed from U10's `VDD_5V`, a non-member under a member, at its domain's load
/// (measured: 2,857 mA, U13's battery input no longer among the sinks).
#[test]
fn a_port_and_a_child_each_cross_by_their_own_return() {
    let mut v = split(false);
    pins(&mut v, "J3", "GND", N1);
    assert_eq!(crossing(&v), 2_613 + 50);
    let mut v = split(false);
    v["power"]["regulators"][2]["input"] = json!("VDD_5V");
    assert_eq!(crossing(&v), 2_857);
}

/// A port on a member's rail with ground pins on both nets may return on
/// either, so its share of `VDD_5V`'s anonymous 2,000 mA crosses, as with
/// J6–J8 on `GND`: the tie is never credited a return the copper may not take.
#[test]
fn a_port_with_ground_pins_on_both_nets_crosses_whichever_its_source() {
    let mut v = split(true);
    port(&mut v, "VDD_5V", [Some("GND"), Some(N1)]);
    assert_eq!(crossing(&v), 613 + 2_000);
    // On a non-member's rail, `VDD_3V3`, a port with pins on both nets, or
    // with no ground pin at all, may return on the power ground: its 50 mA
    // crosses too, over the same port grounded on `GND` alone (whose load
    // raises U11's crossing input as much), from J6–J8 on `GND`.
    let on_3v3 = |grounds: [Option<&str>; 2]| {
        let mut v = split(false);
        port(&mut v, "VDD_3V3", grounds);
        let load =
            json!({"domain": "VDD_3V3", "milliamps": 50, "reference": "J9", "source": "planted"});
        v["power"]["loads"].as_array_mut().unwrap().push(load);
        crossing(&v)
    };
    let gnd = on_3v3([Some("GND"), None]);
    assert!(gnd > 2_613, "{gnd}");
    for grounds in [[Some("GND"), Some(N1)], [None, None]] {
        assert_eq!(on_3v3(grounds), gnd + 50, "{grounds:?}");
    }
}

/// Stage g2: the members whose ground pins the schematic draws on the power
/// ground, the input by its connector and each listed regulator, and no
/// other part; the tie is not a member. A block whose only grounds are ports
/// is no member, so still `GroundSplitNoMembers` (DESIGN §1.2's row).
#[test]
fn the_members_are_named_and_ports_alone_are_no_member() {
    let s = spec(&split(true));
    for (reference, on) in [("J4", true), ("U10", true), ("R70", false), ("U11", false)] {
        assert_eq!(
            aethelgard_ir::ground_split::member(&s, reference),
            on.then_some(N1),
            "{reference}"
        );
    }
    let mut v = split(true);
    block(&mut v)["members"]["input"] = json!(false);
    assert_eq!(aethelgard_ir::ground_split::member(&spec(&v), "J4"), None);
    assert_eq!(
        aethelgard_ir::ground_split::member(&spec(&sentinel_03_unsplit()), "U10"),
        None
    );
    let mut v = split(true);
    block(&mut v)["members"] = json!({"input": false, "regulators": []});
    assert_power(&refused(&v), Refusal::GroundSplitNoMembers, N1);
}

/// A member LDO under a non-member's rail (sentinel-02-power's U12, on
/// Sentinel-03's four layers, as the CLI's s024l): its input current crosses,
/// its domain's load plus its ground current (40 µA, 1 mA up), as the tree's
/// `loads` counts it; and `VDD_1V8`'s own loads return on `GND`, crossing
/// back. With `VDD_1V8`'s 20 + 4 mA, and J9, a 5 V port grounded on the
/// power ground under the non-member U10 (2,000 mA): (24 + 1) + 24 + 2,000.
#[test]
fn a_member_ldos_input_crosses_with_its_ground_current() {
    let mut v = sentinel_02_power();
    let s3 = sentinel_03_unsplit();
    for k in ["copper_layers", "layers", "stackup"] {
        v["board"][k] = s3["board"][k].clone();
    }
    port(&mut v, "VDD_5V", [None, Some(N1)]);
    declare(&mut v, json!({"input": false, "regulators": ["U12"]}));
    assert_eq!(crossing(&v), 24 + 1 + 24 + 2_000);
}

/// `AET-WO-4423` A1: the split's net is a ground, not a consumer of a rail's
/// absence. On the adopted Sentinel-03, J6–J8 carry the power ground beside
/// `VDD_5V`, and the twin renders `VDD_5V` below its band from
/// `rail_consumers`: their ground pins must be in none of its lists, as
/// `GND` is in none. The split's net is read from the specification.
#[test]
fn the_split_s_net_is_no_consumer_of_a_rail() {
    let s = spec(&sentinel_03());
    let net = aethelgard_ir::ground_split::net(&s).expect("the adopted board declares its split");
    assert_eq!(net, N1);
    let carriers: Vec<&str> = s
        .declared_connectors()
        .iter()
        .filter(|c| {
            let on = |n: &str| c.pins.iter().any(|p| p.net.as_deref() == Some(n));
            on("VDD_5V") && on(net)
        })
        .map(|c| c.reference.as_str())
        .collect();
    assert_eq!(carriers, ["J6", "J7", "J8"]);
    let c = aethelgard_ir::power::rail_consumers(&s, "VDD_5V");
    assert!(
        c.other_nets.iter().all(|(_, n)| n != net),
        "{:?}",
        c.other_nets
    );
    assert_eq!(c.other_nets, Vec::<(String, String)>::new());
}
