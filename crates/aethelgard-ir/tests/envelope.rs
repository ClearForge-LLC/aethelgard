//! `board.envelope` (`AET-WO-1325`): absent is today's board; each refusal
//! that needs no footprint has a plant here, by name and path.

use aethelgard_ir::{IrValidationError, Specification};
use serde_json::{Value, json};

fn reference() -> Value {
    serde_json::from_str(include_str!("../../../examples/sentinel-01-minimal.json")).unwrap()
}

fn verdict(v: &Value) -> Result<(), IrValidationError> {
    let spec: Specification = serde_json::from_value(v.clone()).expect("the shape parses");
    spec.validate()
}

/// The reference with a 60 x 50 mm envelope: one M3 hole near each of two
/// corners, a keep-out on the top copper and the MCU fixed.
fn declared() -> Value {
    let mut v = reference();
    v["board"]["envelope"] = json!({
        "outline_um": {"width": 60_000, "height": 50_000},
        "mounting_holes": [
            {"reference": "H1", "x_um": 4_000, "y_um": 4_000, "drill_um": 3_200, "keep_out_um": 3_500},
            {"reference": "H2", "x_um": 56_000, "y_um": 46_000, "drill_um": 3_200, "keep_out_um": 3_500}
        ],
        "fixed_parts": [
            {"reference": "U1", "x_um": 30_000, "y_um": 25_000, "rotation": 0, "side": "front"}
        ],
        "keep_outs": [
            {"x0_um": 0, "y0_um": 20_000, "x1_um": 5_000, "y1_um": 30_000, "layers": ["F.Cu"]}
        ]
    });
    v
}

fn refused(edit: impl FnOnce(&mut Value)) -> IrValidationError {
    let mut v = declared();
    edit(&mut v);
    verdict(&v).expect_err("refused")
}

fn named(e: &IrValidationError, kind: &str, path: &str) {
    assert_eq!(e.kind(), kind, "{e}");
    assert_eq!(e.path(), Some(path), "{e}");
}

#[test]
fn absent_is_todays_board_and_declared_holds() {
    let spec: Specification = serde_json::from_value(reference()).unwrap();
    assert_eq!(spec.board.envelope, None);
    assert!(
        serde_json::to_value(&spec).unwrap()["board"]
            .get("envelope")
            .is_none(),
        "absence is not written back"
    );
    verdict(&declared()).unwrap();
    let spec: Specification = serde_json::from_value(declared()).unwrap();
    assert_eq!(
        serde_json::to_value(&spec).unwrap()["board"]["envelope"],
        declared()["board"]["envelope"],
        "round trip"
    );
}

#[test]
fn null_unknown_keys_and_a_missing_outline_are_shape_errors() {
    for edit in [
        |v: &mut Value| v["board"]["envelope"] = Value::Null,
        |v: &mut Value| v["board"]["envelope"]["mounting_holes"] = Value::Null,
        |v: &mut Value| v["board"]["envelope"]["surprise"] = json!(1),
        |v: &mut Value| v["board"]["envelope"]["keep_outs"][0]["surprise"] = json!(1),
        |v: &mut Value| {
            v["board"]["envelope"]
                .as_object_mut()
                .unwrap()
                .remove("outline_um");
        },
        |v: &mut Value| v["board"]["envelope"]["fixed_parts"][0]["side"] = json!("top"),
    ] {
        let mut v = declared();
        edit(&mut v);
        assert!(serde_json::from_value::<Specification>(v).is_err());
    }
}

#[test]
fn the_outline_is_bounded_and_inside_the_declared_bound() {
    for (value, axis) in [(0, "width"), (1_000_001, "height")] {
        let e = refused(|v| v["board"]["envelope"]["outline_um"][axis] = json!(value));
        named(
            &e,
            "OutlineExactBound",
            &format!("board.envelope.outline_um.{axis}"),
        );
    }
    let e = refused(|v| v["board"]["max_outline_um"] = json!({"width": 59_999, "height": 50_000}));
    named(&e, "OutlineExactOverBound", "board.envelope.outline_um");
    let mut v = declared();
    v["board"]["max_outline_um"] = json!({"width": 60_000, "height": 50_000});
    verdict(&v).unwrap();
}

#[test]
fn a_hole_is_drawable_padded_on_the_board_and_apart() {
    let e = refused(|v| v["board"]["envelope"]["mounting_holes"][0]["drill_um"] = json!(3_000));
    named(
        &e,
        "MountingDrillUnsupported",
        "board.envelope.mounting_holes[0].drill_um",
    );
    assert_eq!(e.id(), Some("H1"));
    let e = refused(|v| v["board"]["envelope"]["mounting_holes"][1]["keep_out_um"] = json!(3_199));
    named(
        &e,
        "MountingKeepOutUnderPad",
        "board.envelope.mounting_holes[1].keep_out_um",
    );
    // 3_699: the keep-out is on the board, but the M3 pad (3.2 mm) is nearer
    // the edge than its 0.5 mm clearance
    for (field, value) in [
        ("x_um", 3_499),
        ("y_um", 46_501),
        ("x_um", 1_000_000),
        ("x_um", 3_699),
    ] {
        let e = refused(|v| v["board"]["envelope"]["mounting_holes"][1][field] = json!(value));
        named(&e, "EnvelopeOffBoard", "board.envelope.mounting_holes[1]");
    }
    let e = refused(|v| {
        v["board"]["envelope"]["mounting_holes"][1] = json!({"reference": "H2", "x_um": 10_999, "y_um": 4_000, "drill_um": 3_200, "keep_out_um": 3_500});
    });
    named(
        &e,
        "MountingKeepOutsOverlap",
        "board.envelope.mounting_holes[1]",
    );
    assert_eq!(e.id(), Some("H2"));
    // A pad whose edge clearance reaches the outline exactly is on the board
    // (adversarial: one micrometre further, above, is off it).
    let mut v = declared();
    v["board"]["envelope"]["mounting_holes"][1]["x_um"] = json!(3_700);
    v["board"]["envelope"]["mounting_holes"][1]["y_um"] = json!(46_300);
    verdict(&v).unwrap();
    // Discs that touch do not overlap.
    let mut v = declared();
    v["board"]["envelope"]["mounting_holes"][1]["x_um"] = json!(11_000);
    v["board"]["envelope"]["mounting_holes"][1]["y_um"] = json!(4_000);
    verdict(&v).unwrap();
}

#[test]
fn a_fixed_part_turns_square_sits_on_the_front_and_on_the_board() {
    let e = refused(|v| v["board"]["envelope"]["fixed_parts"][0]["rotation"] = json!(45));
    named(
        &e,
        "FixedPartRotation",
        "board.envelope.fixed_parts[0].rotation",
    );
    let e = refused(|v| v["board"]["envelope"]["fixed_parts"][0]["side"] = json!("back"));
    named(
        &e,
        "FixedPartSideUnsupported",
        "board.envelope.fixed_parts[0].side",
    );
    let e = refused(|v| v["board"]["envelope"]["fixed_parts"][0]["y_um"] = json!(50_001));
    named(&e, "EnvelopeOffBoard", "board.envelope.fixed_parts[0]");
    assert_eq!(e.id(), Some("U1"));
}

#[test]
fn a_keep_out_has_area_lies_on_the_board_and_names_the_stackups_copper() {
    let e = refused(|v| v["board"]["envelope"]["keep_outs"][0]["x1_um"] = json!(0));
    named(&e, "KeepOutShape", "board.envelope.keep_outs[0]");
    let e = refused(|v| v["board"]["envelope"]["keep_outs"][0]["y1_um"] = json!(50_001));
    named(&e, "EnvelopeOffBoard", "board.envelope.keep_outs[0]");
    let e = refused(|v| v["board"]["envelope"]["keep_outs"][0]["layers"] = json!([]));
    named(&e, "KeepOutShape", "board.envelope.keep_outs[0].layers");
    // The reference has two copper layers: `In1.Cu` is not its stackup's.
    for layers in [json!(["F.Cu", "In1.Cu"]), json!(["B.Cu", "B.Cu"])] {
        let e = refused(|v| v["board"]["envelope"]["keep_outs"][0]["layers"] = layers);
        named(&e, "KeepOutShape", "board.envelope.keep_outs[0].layers[1]");
    }
}

#[test]
fn the_references_are_holes_own_and_the_fixed_parts_declared() {
    for (reference, why) in [("H0", "zero"), ("H01", "leading zero"), ("M1", "prefix")] {
        let e = refused(|v| {
            v["board"]["envelope"]["mounting_holes"][0]["reference"] = json!(reference)
        });
        named(
            &e,
            "MountingReference",
            "board.envelope.mounting_holes[0].reference",
        );
        assert_eq!(e.id(), Some(reference), "{why}");
    }
    let e = refused(|v| v["board"]["envelope"]["mounting_holes"][1]["reference"] = json!("h1"));
    named(
        &e,
        "MountingReference",
        "board.envelope.mounting_holes[1].reference",
    );
    let e = refused(|v| v["board"]["envelope"]["fixed_parts"][0]["reference"] = json!("U99"));
    named(
        &e,
        "FixedPartUnknown",
        "board.envelope.fixed_parts[0].reference",
    );
    assert_eq!(e.id(), Some("U99"));
    let e = refused(|v| {
        let f = v["board"]["envelope"]["fixed_parts"][0].clone();
        v["board"]["envelope"]["fixed_parts"]
            .as_array_mut()
            .unwrap()
            .push(f);
    });
    named(
        &e,
        "FixedPartUnknown",
        "board.envelope.fixed_parts[1].reference",
    );
}
