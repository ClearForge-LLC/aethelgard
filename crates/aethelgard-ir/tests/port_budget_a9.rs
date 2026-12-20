//! `AET-WO-4423` B, A9: `power.port_budgets`, ports sharing one domain's
//! current, each capped. Sentinel-03 states J6–J8 at most 1,000 mA each and
//! 2,000 mA together from `VDD_5V` (R3's default, `docs/roadmap.md`). The
//! block is optional and not written back when absent; declared, each port's
//! cap is judged against its contacts on the domain and on a ground at the
//! GH contact's 1,000 mA (eGH p. 1), and the total against the domain's
//! load. Each refusal by name.

use aethelgard_ir::power::Refusal;
use serde_json::{Value, json};

#[path = "common/power_table.rs"]
mod power_table;
use power_table::{assert_power, refused, sentinel_03, sentinel_03_unsplit, spec};

/// Sentinel-03 with its one budget edited by `f`.
fn budget(f: impl Fn(&mut Value)) -> Value {
    let mut v = sentinel_03();
    f(&mut v["power"]["port_budgets"][0]);
    v
}

/// The net of `reference`'s pin `pin`, set to `net`, the connector made an
/// explicit map (no DS-009 row judges its pins).
fn pin(v: &mut Value, reference: &str, pin: &str, net: Value) {
    let c = v["connectors"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|c| c["reference"] == reference)
        .unwrap();
    c["standard"] = Value::Null;
    let p = c["pins"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|p| p["pin"] == pin)
        .unwrap();
    p["net"] = net;
}

#[test]
fn sentinel_03_states_j6_to_j8_at_1000_each_and_2000_together_and_is_clean() {
    let v = sentinel_03();
    let mut b = v["power"]["port_budgets"].clone();
    b[0].as_object_mut().unwrap().remove("source");
    assert_eq!(
        b,
        json!([{"domain": "VDD_5V", "connectors": ["J6", "J7", "J8"],
                "port_milliamps": 1000, "milliamps": 2000}])
    );
    let s = spec(&v);
    s.validate().expect("Sentinel-03 is clean");
    let back = serde_json::to_value(&s).unwrap();
    assert_eq!(back["power"]["port_budgets"], v["power"]["port_budgets"]);
}

#[test]
fn absent_or_empty_the_block_judges_nothing_and_is_not_written_back() {
    for absent in [false, true] {
        let mut v = budget(|b| b["port_milliamps"] = json!(5000));
        refused(&v);
        let p = v["power"].as_object_mut().unwrap();
        if absent {
            p.remove("port_budgets");
        } else {
            p["port_budgets"] = json!([]);
        }
        let s = spec(&v);
        s.validate().expect("no block, nothing judged");
        let back = serde_json::to_value(&s).unwrap();
        assert!(back["power"].get("port_budgets").is_none(), "{absent}");
    }
    let mut v = sentinel_03();
    v["power"]["port_budgets"] = Value::Null;
    assert!(serde_json::from_value::<aethelgard_ir::Specification>(v).is_err());
}

#[test]
fn a_cap_over_one_contact_is_refused_at_the_port() {
    let e = refused(&budget(|b| b["port_milliamps"] = json!(1001)));
    assert_power(&e, Refusal::PortBudgetOverContact, "J6");
    let m = e.to_string();
    assert!(
        m.contains("J6 draws up to 1001 mA, and its 1 contact(s) on `VDD_5V` carry 1000 mA")
            && m.contains("eGH.pdf")
            && m.contains("p. 1"),
        "{m}"
    );
}

#[test]
fn the_return_is_judged_as_the_supply_is() {
    // The board before the power ground (J6–J8 return on `GND`), so that a
    // return moved off it crosses no tie, with Sentinel-03's budget.
    let unsplit = || {
        let mut v = sentinel_03_unsplit();
        v["power"]["port_budgets"] = sentinel_03()["power"]["port_budgets"].clone();
        v
    };
    spec(&unsplit()).validate().expect("`GND` is a ground");
    let mut v = unsplit();
    pin(&mut v, "J8", "4", Value::Null);
    let e = refused(&v);
    assert_power(&e, Refusal::PortBudgetOverContact, "J8");
    assert!(
        e.to_string()
            .contains("its 0 contact(s) on a ground carry 0 mA"),
        "{e}"
    );
}

#[test]
fn two_contacts_on_each_side_carry_twice_one() {
    let two = |grounds: u8| {
        let mut v = budget(|b| {
            b["connectors"] = json!(["J6"]);
            b["port_milliamps"] = json!(2000);
        });
        pin(&mut v, "J6", "4", json!("VDD_5V"));
        if grounds == 2 {
            pin(&mut v, "J6", "5", json!("GND_PWR"));
        }
        v
    };
    spec(&two(2)).validate().expect("2 contacts carry 2,000 mA");
    let e = refused(&two(1));
    assert_power(&e, Refusal::PortBudgetOverContact, "J6");
    assert!(
        e.to_string()
            .contains("1 contact(s) on a ground carry 1000 mA"),
        "{e}"
    );
}

/// One budget per domain, and a connector in one budget: otherwise each
/// total would pass alone while together they exceed the load (the
/// adversarial pass).
#[test]
fn a_domain_or_a_connector_in_two_budgets_is_refused() {
    let two = |second: Value| {
        let mut v = budget(|b| b["connectors"] = json!(["J6"]));
        v["power"]["port_budgets"]
            .as_array_mut()
            .unwrap()
            .push(second);
        v
    };
    let e = refused(&two(json!({"domain": "VDD_5V", "connectors": ["J7"],
        "port_milliamps": 1000, "milliamps": 2000, "source": "planted"})));
    assert_power(&e, Refusal::PortBudgetDomain, "VDD_5V");
    assert!(e.to_string().contains("named by two budgets"), "{e}");
    let e = refused(&two(json!({"domain": "VDD_3V3", "connectors": ["J6"],
        "port_milliamps": 1, "milliamps": 1, "source": "planted"})));
    assert_power(&e, Refusal::PortBudgetConnector, "J6");
}

#[test]
fn the_total_is_held_to_the_domain_s_load() {
    let e = refused(&budget(|b| b["milliamps"] = json!(2001)));
    assert_power(&e, Refusal::PortBudgetOverLoad, "VDD_5V");
    assert!(
        e.to_string()
            .contains("up to 2001 mA from `VDD_5V`, more than its load of 2000 mA"),
        "{e}"
    );
}

#[test]
fn each_other_refusal_by_name() {
    type Edit = fn(&mut Value);
    let cases: [(Edit, Refusal, &str); 7] = [
        (
            |b| b["domain"] = json!("VDD_9V"),
            Refusal::PortBudgetDomain,
            "VDD_9V",
        ),
        (
            |b| b["domain"] = json!("GND"),
            Refusal::PortBudgetDomain,
            "GND",
        ),
        (
            |b| b["milliamps"] = json!(0),
            Refusal::PowerValueInvalid,
            "VDD_5V",
        ),
        (
            |b| b["port_milliamps"] = json!(0),
            Refusal::PowerValueInvalid,
            "VDD_5V",
        ),
        (
            |b| b["connectors"] = json!([]),
            Refusal::PortBudgetConnector,
            "VDD_5V",
        ),
        (
            |b| b["connectors"] = json!(["J6", "J9"]),
            Refusal::PortBudgetConnector,
            "J9",
        ),
        (
            |b| b["connectors"] = json!(["J6", "J7", "J6"]),
            Refusal::PortBudgetConnector,
            "J6",
        ),
    ];
    for (edit, kind, id) in cases {
        assert_power(&refused(&budget(edit)), kind, id);
    }
    // An SH header holds no rating.
    let e = refused(&budget(|b| b["connectors"] = json!(["J2"])));
    assert_power(&e, Refusal::PortBudgetUnrated, "J2");
    assert!(
        e.to_string()
            .contains("`SM06B-SRSS-TB` holds no contact rating"),
        "{e}"
    );
    // The source is stated.
    assert!(
        refused(&budget(|b| b["source"] = json!("")))
            .to_string()
            .contains("port_budgets[0].source")
    );
}
