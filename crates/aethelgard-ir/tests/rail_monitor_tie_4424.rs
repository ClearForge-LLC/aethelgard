//! `AET-WO-4424`, ruled 2026-12-24T09:53Z R1–R6: a rail monitor's tie, a
//! held 0 Ω jumper row that joins the monitor's own sense net to its rail
//! beside the part it binds, so that part's credit is drop-bounded, not
//! Kelvin; and (§1 item 3, F50 2) a board clearance at or above the relief
//! gap is refused by name.

use aethelgard_ir::power::Refusal;
use aethelgard_ir::supervisor::{self, Judgement};
use serde_json::{Value, json};

#[path = "common/power_table.rs"]
mod power_table;
use power_table::{assert_power, refused, sentinel_03_unbound as sentinel_03, spec};

/// Sentinel-03 before stage 2, with U30 bound to U32 and U32 tied by R92
/// (`AET-WO-4424` A6, stage 1's plant).
fn tied() -> Value {
    let mut v = sentinel_03();
    v["radio_modules"][0]["enable"]["monitor_bound"] = json!(true);
    v["power"]["rail_monitors"][0]["tie"] = json!({"reference": "R92", "part": "CRCW0402_Z_0"});
    v
}

#[test]
fn a_tied_binding_is_credited_drop_bounded_on_the_margin_its_rows_give() {
    let v = tied();
    let s = spec(&v);
    s.validate().unwrap();
    let b = supervisor::bindings(&s).unwrap();
    assert_eq!(b.len(), 1);
    assert_eq!(b[0].tie.as_deref(), Some("R92"));
    // U32's VIT− minimum of 3,003 mV less U30's 3,000 mV, from the rows
    assert_eq!(b[0].margin_mv, Some(3));
    assert_eq!(supervisor::sense_net("U32"), "U32_SENSE");
    let j = supervisor::judged(&s).unwrap();
    let (_, u30) = j.iter().find(|(p, _)| p.device == "U30").unwrap();
    assert_eq!(
        *u30,
        Judgement::Conditional("monitor_tap_judged:U30".to_owned())
    );
    let c = supervisor::check(&s, aethelgard_ir::power::check(&s).unwrap().as_ref()).unwrap();
    let (_, text) = c
        .iter()
        .find(|(id, _)| id == "monitor_tap_judged:U30")
        .unwrap();
    // U32's VIT− minimum of 3,003 mV less U30's 3,000 mV (SBVS193D p. 7;
    // the WROOM-02's row)
    assert!(
        text.starts_with(
            "U30: credited drop-bounded, not Kelvin, by U32's falling minimum less the leg's drop"
        ) && text.contains(
            "U32 senses on `U32_SENSE`, which its tie R92 alone joins to the rail, beside U30.1"
        ) && text.contains("that pad taken as an equipotential as each terminal pad is")
            && text.contains("refuses the credit when the drop reaches the 3 mV margin")
            && text.contains("(`monitor_leg_over_margin`)"),
        "{text}"
    );
}

#[test]
fn an_absent_tie_is_never_written_back_and_a_null_one_is_refused() {
    let v = sentinel_03();
    let back = serde_json::to_value(spec(&v)).unwrap();
    assert!(back["power"]["rail_monitors"][0].get("tie").is_none());
    let v = tied();
    let back = serde_json::to_value(spec(&v)).unwrap();
    assert_eq!(back["power"]["rail_monitors"][0]["tie"]["reference"], "R92");
    let mut v = tied();
    v["power"]["rail_monitors"][0]["tie"] = Value::Null;
    assert!(serde_json::from_value::<aethelgard_ir::Specification>(v).is_err());
}

#[test]
fn a_tie_that_is_no_held_jumper_row_is_refused_by_name() {
    let mut v = tied();
    // C95's own row: held, and not a jumper
    v["power"]["rail_monitors"][0]["tie"]["part"] =
        v["power"]["rail_monitors"][0]["bypass"]["part"].clone();
    let e = refused(&v);
    assert_power(&e, Refusal::RailMonitorTieInvalid, "R92");
    assert!(
        e.to_string()
            .contains("is not a jumper row of the power parts table"),
        "{e}"
    );
    v["power"]["rail_monitors"][0]["tie"]["part"] = json!("NOT_A_ROW");
    assert_power(&refused(&v), Refusal::RailMonitorTieInvalid, "R92");
}

#[test]
fn a_tie_on_a_monitor_that_binds_no_part_is_refused_by_name() {
    let mut v = tied();
    v["radio_modules"][0]["enable"]["monitor_bound"] = json!(false);
    let e = refused(&v);
    assert_power(&e, Refusal::RailMonitorTieInvalid, "R92");
    assert!(
        e.to_string()
            .contains("U32 binds no part, so no part's supply pad anchors its tie"),
        "{e}"
    );
}

#[test]
fn a_tie_on_another_parts_reference_is_refused() {
    let mut v = tied();
    v["power"]["rail_monitors"][0]["tie"]["reference"] = json!("R70");
    let e = refused(&v);
    assert!(e.to_string().contains("R70"), "{e}");
}

#[test]
fn a_clearance_at_the_relief_gap_is_refused_by_name_and_one_under_it_is_not() {
    let gap = aethelgard_ir::thermal::THERMAL_GAP_UM;
    let mut v = sentinel_03();
    v["board"]["rules"]["clearance_um"] = json!(gap);
    let e = refused(&v);
    assert_eq!(e.kind(), "ClearanceNotBelowReliefGap", "{e}");
    assert!(
        e.to_string()
            .contains("`board.rules.clearance_um` is 500 um, not below the 500 um relief gap"),
        "{e}"
    );
    v["board"]["rules"]["clearance_um"] = json!(gap - 1);
    let s = spec(&v);
    assert!(
        !matches!(s.validate(), Err(ref e) if e.kind() == "ClearanceNotBelowReliefGap"),
        "{:?}",
        s.validate()
    );
}

#[test]
fn a_second_source_on_the_tied_rail_is_refused_by_name() {
    // R3, ruled 2026-12-24T10:43Z: a second source in the specification is
    // `DomainWithTwoSources`, as on any domain
    let mut v = tied();
    let regs = v["power"]["regulators"].as_array().unwrap().clone();
    let mut second = regs
        .iter()
        .find(|r| r["output"] == "VDD_3V3_RF")
        .unwrap()
        .clone();
    second["reference"] = json!("U14");
    second["external"] = json!([]);
    second["controls"] = json!([]);
    second["feedback"]["top"]["reference"] = json!("R96");
    second["feedback"]["bottom"]["reference"] = json!("R97");
    v["power"]["regulators"]
        .as_array_mut()
        .unwrap()
        .push(second);
    assert_power(&refused(&v), Refusal::DomainWithTwoSources, "VDD_3V3_RF");
}

/// `tied()` with U31's OE bound to U32 too: Sentinel-03 as stage 2 binds it
/// (`AET-WO-4424` A7).
fn tied_both() -> Value {
    let mut v = tied();
    v["power"]["uart_crossings"][0]["controls"][0]["monitor_bound"] = json!(true);
    v
}

/// `AET-WO-4424` A7: a tied monitor binds several parts, each tapped at the
/// one with the least margin, its anchor; the rest are credited off that tap
/// through two legs, by name.
#[test]
fn a_tied_monitor_binds_two_parts_tapped_at_its_least_margin_anchor() {
    let v = tied_both();
    let s = spec(&v);
    s.validate().unwrap();
    let b = supervisor::bindings(&s).unwrap();
    let got: Vec<_> = b
        .iter()
        .map(|b| {
            (
                b.device.as_str(),
                b.tap_part.as_str(),
                b.tap_ground.clone(),
                b.margin_mv,
            )
        })
        .collect();
    // U30: 3,003 less 3,000 mV; U31.B: 3,003 less its 1,080 mV (`power-parts.json`)
    assert_eq!(
        got,
        [
            ("U30", "U30", vec!["9".to_owned(), "19".to_owned()], Some(3)),
            (
                "U31.B",
                "U30",
                vec!["9".to_owned(), "19".to_owned()],
                Some(1_923)
            ),
        ]
    );
    let c = supervisor::check(&s, aethelgard_ir::power::check(&s).unwrap().as_ref()).unwrap();
    let text = |id: &str| {
        c.iter()
            .find(|(i, _)| i == id)
            .map(|(_, t)| t.clone())
            .unwrap()
    };
    assert!(
        text("monitor_tap_judged:U30")
            .starts_with("U30: credited drop-bounded, not Kelvin, by U32's")
    );
    let u31 = text("monitor_tap_judged:U31.B");
    assert!(
        u31.starts_with("U31.B: credited drop-bounded, not Kelvin, off U32's tap at its anchor U30 (the bound part with the least margin), by U32's falling minimum less two legs' drops")
            && u31.contains("which its tie R92 alone joins to the rail beside U30, and its ground at one of U30's ground pins (9, 19)")
            && u31.contains("the rail leg from R92's rail pad to U31.14, charged with the domain's whole load, and the ground leg from that ground pin to U31's ground pin (7)")
            && u31.contains("refuses the credit when the two drops reach the 1923 mV margin (U32's falling minimum less U31.B's)"),
        "{u31}"
    );
}

/// An untied monitor binding two parts is still refused: two cuts at two
/// parts' pads cannot both hold (`AET-WO-4416` (2)).
#[test]
fn an_untied_monitor_binding_two_parts_is_still_refused() {
    let mut v = tied_both();
    v["power"]["rail_monitors"][0]
        .as_object_mut()
        .unwrap()
        .remove("tie");
    let e = refused(&v);
    assert_power(&e, Refusal::RailMonitorInvalid, "U31");
    assert!(
        e.to_string()
            .contains("U30 and U31 both bind U32: a monitor is tapped at one part's pads"),
        "{e}"
    );
}

/// `AET-WO-4424` stage 2: Sentinel-03 as committed ties U32 by R92 and binds
/// U30 and U31.B, tapped at U30, each credited on its condition.
#[test]
fn sentinel_03_binds_u30_and_u31_b_through_its_tie() {
    let v = power_table::sentinel_03();
    let s = spec(&v);
    s.validate().unwrap();
    let b: Vec<_> = supervisor::bindings(&s)
        .unwrap()
        .into_iter()
        .map(|b| (b.device, b.tap_part, b.tie))
        .collect();
    assert_eq!(
        b,
        [
            ("U30".to_owned(), "U30".to_owned(), Some("R92".to_owned())),
            ("U31.B".to_owned(), "U30".to_owned(), Some("R92".to_owned())),
        ]
    );
    let j = supervisor::judged(&s).unwrap();
    for d in ["U30", "U31.B"] {
        let (_, got) = j.iter().find(|(p, _)| p.device == d).unwrap();
        assert_eq!(
            *got,
            Judgement::Conditional(format!("monitor_tap_judged:{d}")),
            "{d}"
        );
    }
}
