//! `AET-WO-4416` (2), ruled 2026-11-29T08:02Z Q1 (B), Q2 R1: a part binds
//! the rail monitor it names (`monitor_bound`), and is then judged by that
//! monitor's falling minimum at its own pins; the tap itself is judged on the
//! copper by `extract`. Sentinel-03 as it was before `AET-WO-4424` stage 2
//! (`sentinel_03_unbound`) declares no binding, so it stays named for U30
//! and U31.B; stage 2 binds both (`rail_monitor_tie_4424.rs`).

use aethelgard_ir::power::Refusal;
use aethelgard_ir::supervisor::{self, Binding, Judgement};
use serde_json::{Value, json};

#[path = "common/power_table.rs"]
mod power_table;
use power_table::{assert_power, refused, sentinel_03_unbound as sentinel_03, spec};

fn judgement(v: &Value, device: &str) -> Judgement {
    let j = supervisor::judged(&spec(v)).unwrap();
    j.into_iter()
        .find(|(p, _)| p.device == device)
        .map(|(_, j)| j)
        .unwrap()
}

fn bound_at_u30() -> Value {
    let mut v = sentinel_03();
    v["radio_modules"][0]["enable"]["monitor_bound"] = json!(true);
    v
}

fn bound_at_u31() -> Value {
    let mut v = sentinel_03();
    v["power"]["uart_crossings"][0]["controls"][0]["monitor_bound"] = json!(true);
    v
}

#[test]
fn sentinel_03_binds_nothing_and_stays_named_for_u30_and_u31_b() {
    let v = sentinel_03();
    let s = spec(&v);
    assert!(supervisor::bindings(&s).unwrap().is_empty());
    let c = supervisor::check(&s, aethelgard_ir::power::check(&s).unwrap().as_ref()).unwrap();
    assert!(
        !c.iter()
            .any(|(id, _)| id.starts_with("monitor_tap_judged:"))
    );
    for d in ["U30", "U31.B"] {
        assert!(
            matches!(judgement(&v, d), Judgement::Named(n) if n.why.contains("does not sense at")),
            "{d}"
        );
    }
}

#[test]
fn a_module_bound_to_its_monitor_is_judged_by_its_falling_minimum_at_its_pins() {
    let v = bound_at_u30();
    let s = spec(&v);
    s.validate().unwrap();
    // U30's 3,000 mV against U32's VIT− minimum of 3,003 mV, at U30's pins:
    // credited, on the condition `extract`'s tap judgement states (ruled
    // 2026-11-29T12:5xZ), never an unconditional pass.
    assert_eq!(
        judgement(&v, "U30"),
        Judgement::Conditional("monitor_tap_judged:U30".to_owned())
    );
    let c = supervisor::check(&s, aethelgard_ir::power::check(&s).unwrap().as_ref()).unwrap();
    let (_, text) = c
        .iter()
        .find(|(id, _)| id == "monitor_tap_judged:U30")
        .unwrap();
    assert!(
        text.starts_with("U30: credited at its own pins by U32's falling minimum, conditional on `extract`'s tap judgement")
            && text.contains("U32's sense at U30.1 and its ground at one of U30's ground pins (9, 19)"),
        "{text}"
    );
    // One monitor taps one part: U31.B stays named.
    assert!(
        matches!(judgement(&v, "U31.B"), Judgement::Named(n) if n.why.contains("U32 does not sense at U31's pin"))
    );
    assert_eq!(
        supervisor::bindings(&s).unwrap(),
        [Binding {
            device: "U30".into(),
            part: "U30".into(),
            monitor: "U32".into(),
            monitor_vdd: "3".into(),
            monitor_gnd: "1".into(),
            bypass: "C95".into(),
            rail: "VDD_3V3_RF".into(),
            part_supply: "1".into(),
            part_ground: vec!["9".into(), "19".into()],
            tie: None,
            margin_mv: Some(3),
            tap_part: "U30".into(),
            tap_ground: vec!["9".into(), "19".into()],
        }]
    );
    let line = &aethelgard_ir::radio::not_judged(&s)[0];
    assert!(
        line.contains("bound at U30's pins: its VDD minimum of 3000 mV")
            && line.contains("on the tap `extract` judges (AET-WO-4416 (2))"),
        "{line}"
    );
}

#[test]
fn a_translator_side_bound_to_its_monitor_is_judged_at_its_pins() {
    let v = bound_at_u31();
    let s = spec(&v);
    s.validate().unwrap();
    assert_eq!(
        judgement(&v, "U31.B"),
        Judgement::Conditional("monitor_tap_judged:U31.B".to_owned())
    );
    assert!(matches!(judgement(&v, "U30"), Judgement::Named(_)));
    let b = supervisor::bindings(&s).unwrap();
    assert_eq!(
        (b.len(), b[0].device.as_str(), b[0].part.as_str()),
        (1, "U31.B", "U31")
    );
    // Its side's supply pin (VCCB) and its ground pin, from its row: never
    // pins 3 and 4, inputs it ties to ground.
    assert_eq!(
        (b[0].part_supply.as_str(), b[0].part_ground.clone()),
        ("14", vec!["7".to_owned()])
    );
}

#[test]
fn a_bound_part_is_credited_by_the_floor_never_passed() {
    // `judged` on a specification `validate` would refuse (an open-drain
    // monitor): TLV803S's VIT− minimum of 2,870 mV is under U30's 3,000, so
    // the binding gives a floor, not a pass.
    let mut v = bound_at_u30();
    v["power"]["rail_monitors"][0]["part"] = json!("TLV803SDBZR");
    let Judgement::Floor(f) = judgement(&v, "U30") else {
        panic!("{:?}", judgement(&v, "U30"))
    };
    assert_eq!((f.vcc_min_millivolts, f.reset_min_millivolts), (3000, 2870));
    assert!(f.reset.starts_with("U32's VIT− minimum"), "{}", f.reset);
}

#[test]
fn a_binding_with_no_monitor_is_refused_by_name() {
    let mut v = sentinel_03();
    v["radio_modules"][0]["enable"] = json!({
        "resistor": {"reference": "R90", "part": "CRCW0603_F_K", "ohms": 10000, "to": "VDD_3V3_RF"},
        "capacitor": {"reference": "C90", "part": "GRM188R71C105KA12"},
        "monitor_bound": true});
    let e = refused(&v);
    assert_power(&e, Refusal::RailMonitorInvalid, "U30");
    assert!(
        format!("{e}").contains("declares `monitor_bound` with no `monitor`"),
        "{e}"
    );
    // On a regulator's control, which names no monitor.
    let mut v = sentinel_03();
    let r = v["power"]["regulators"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|r| !r["controls"].as_array().unwrap().is_empty())
        .unwrap();
    let reference = r["reference"].as_str().unwrap().to_owned();
    r["controls"][0]["monitor_bound"] = json!(true);
    let e = refused(&v);
    assert_power(&e, Refusal::RailMonitorInvalid, &reference);
    assert!(
        format!("{e}").contains("declares `monitor_bound` with no `monitor`"),
        "{e}"
    );
}

#[test]
fn two_parts_binding_one_monitor_are_refused_by_name() {
    let mut v = bound_at_u30();
    v["power"]["uart_crossings"][0]["controls"][0]["monitor_bound"] = json!(true);
    let e = refused(&v);
    assert_power(&e, Refusal::RailMonitorInvalid, "U31");
    assert!(
        format!("{e}")
            .contains("U30 and U31 both bind U32: a monitor is tapped at one part's pads"),
        "{e}"
    );
}

#[test]
fn a_binding_on_a_board_not_drawn_is_refused_by_name() {
    let mut v = bound_at_u30();
    v["board"]["drawn"] = json!(false);
    let e = refused(&v);
    assert_power(&e, Refusal::RailMonitorInvalid, "U30");
    assert!(format!("{e}").contains("`board.drawn` is false"), "{e}");
}

#[test]
fn false_is_not_written_back_and_true_round_trips() {
    let s = spec(&sentinel_03());
    assert!(!serde_json::to_string(&s).unwrap().contains("monitor_bound"));
    let s = spec(&bound_at_u30());
    let text = serde_json::to_string(&s).unwrap();
    assert_eq!(text.matches("\"monitor_bound\":true").count(), 1);
    let mut v = sentinel_03();
    v["radio_modules"][0]["enable"]["monitor_bound"] = json!(false);
    assert!(
        !serde_json::to_string(&spec(&v))
            .unwrap()
            .contains("monitor_bound")
    );
}
