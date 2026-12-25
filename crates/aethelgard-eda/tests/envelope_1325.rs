//! `AET-WO-1325`: the placer inside a declared envelope. The outline is the
//! declared one exactly, each mounting hole and fixed part is where it is
//! declared, and each refusal that needs a footprint has a plant here.
//!
//! Reads committed specifications at run time; excluded from the package.

use std::path::{Path, PathBuf};

use aethelgard_eda::schematic::EmitError;
use aethelgard_eda::sexpr::{self, Sx};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn spec(path: &str) -> Value {
    serde_json::from_slice(&std::fs::read(root().join(path)).unwrap()).unwrap()
}

/// The board `v` emits, or the refusal.
fn emit(v: &Value) -> Result<String, EmitError> {
    let bytes = serde_json::to_vec_pretty(v).unwrap();
    let spec: aethelgard_ir::Specification = serde_json::from_slice(&bytes).unwrap();
    let table = aethelgard_svd_hal::pin_table(&spec.mcu.part).unwrap();
    let sha: String = Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let solved = aethelgard_ir::solve(&spec, &table, &sha).unwrap();
    aethelgard_eda::schematic::emit(&spec, &solved, &table).map(|e| e.board)
}

fn hole(reference: &str, x_um: u32, y_um: u32) -> Value {
    json!({"reference": reference, "x_um": x_um, "y_um": y_um, "drill_um": 3_200, "keep_out_um": 3_500})
}

/// The minimal reference inside a 60 x 60 mm envelope with an M3 hole near
/// each corner.
fn holed() -> Value {
    let mut v = spec("examples/sentinel-01-minimal.json");
    v["board"]["envelope"] = json!({
        "outline_um": {"width": 60_000, "height": 60_000},
        "mounting_holes": [
            hole("H1", 4_000, 4_000),
            hole("H2", 56_000, 4_000),
            hole("H3", 4_000, 56_000),
            hole("H4", 56_000, 56_000)
        ]
    });
    v
}

/// `mm` text as nanometres.
fn nm(text: &str) -> i64 {
    sexpr::nm(text).unwrap()
}

/// The outline's corners, from the board's one `gr_rect`.
fn outline(board: &Sx) -> ((i64, i64), (i64, i64)) {
    let r = board.child("gr_rect").unwrap();
    let xy = |head: &str| {
        let p = r.child(head).unwrap();
        (nm(p.arg(1).unwrap()), nm(p.arg(2).unwrap()))
    };
    (xy("start"), xy("end"))
}

/// A footprint's `(at x y [r])` from the outline's top-left corner, in
/// micrometres, and its rotation.
fn at(board: &Sx, reference: &str) -> (i64, i64, u16) {
    let ((x0, y0), _) = outline(board);
    let fp = board
        .children("footprint")
        .find(|f| f.property("Reference") == Some(reference))
        .unwrap_or_else(|| panic!("{reference} is not on the board"));
    let a = fp.child("at").unwrap();
    let r = a.arg(3).map_or(0, |r| r.parse().unwrap());
    (
        (nm(a.arg(1).unwrap()) - x0) / 1000,
        (nm(a.arg(2).unwrap()) - y0) / 1000,
        r,
    )
}

#[test]
fn the_outline_and_every_hole_are_as_declared() {
    let board = sexpr::parse(&emit(&holed()).unwrap()).unwrap();
    let ((x0, y0), (x1, y1)) = outline(&board);
    assert_eq!((x1 - x0, y1 - y0), (60_000_000, 60_000_000));
    for (r, x, y) in [
        ("H1", 4_000, 4_000),
        ("H2", 56_000, 4_000),
        ("H3", 4_000, 56_000),
        ("H4", 56_000, 56_000),
    ] {
        assert_eq!(at(&board, r), (x, y, 0), "{r}");
        let fp = board
            .children("footprint")
            .find(|f| f.property("Reference") == Some(r))
            .unwrap();
        assert_eq!(fp.arg(1), Some("MountingHole:MountingHole_3.2mm_M3_Pad"));
    }
}

#[test]
fn a_fixed_part_is_where_it_is_declared() {
    let mut v = holed();
    v["board"]["envelope"]["fixed_parts"] = json!([
        {"reference": "U2", "x_um": 30_000, "y_um": 12_000, "rotation": 90, "side": "front"}
    ]);
    let board = sexpr::parse(&emit(&v).unwrap()).unwrap();
    assert_eq!(at(&board, "U2"), (30_000, 12_000, 90));
}

#[test]
fn a_fixed_mcu_sets_the_frame() {
    let mut v = holed();
    v["board"]["envelope"]["fixed_parts"] = json!([
        {"reference": "U1", "x_um": 32_000, "y_um": 31_000, "rotation": 0, "side": "front"}
    ]);
    let board = sexpr::parse(&emit(&v).unwrap()).unwrap();
    assert_eq!(at(&board, "U1"), (32_000, 31_000, 0));
}

fn refused(edit: impl FnOnce(&mut Value)) -> EmitError {
    let mut v = holed();
    edit(&mut v);
    emit(&v).expect_err("refused")
}

fn fixed(v: &mut Value, parts: Value) {
    v["board"]["envelope"]["fixed_parts"] = parts;
}

fn part(reference: &str, x_um: u32, y_um: u32, rotation: u16) -> Value {
    json!({"reference": reference, "x_um": x_um, "y_um": y_um, "rotation": rotation, "side": "front"})
}

#[test]
fn a_fixed_part_off_the_board_on_a_hole_on_a_keep_out_or_on_another_is_refused() {
    for (why, kind, edit) in [
        (
            "its courtyard past the left edge",
            "FixedPartOffBoard",
            Box::new(|v: &mut Value| fixed(v, json!([part("U2", 0, 30_000, 0)])))
                as Box<dyn FnOnce(&mut Value)>,
        ),
        (
            "on H1's keep-out",
            "FixedPartOnHole",
            Box::new(|v: &mut Value| fixed(v, json!([part("U2", 7_000, 7_000, 0)]))),
        ),
        (
            "on a keep-out rectangle",
            "FixedPartOnKeepOut",
            Box::new(|v: &mut Value| {
                fixed(v, json!([part("U2", 30_000, 12_000, 0)]));
                v["board"]["envelope"]["keep_outs"] = json!([
                    {"x0_um": 28_000, "y0_um": 10_000, "x1_um": 32_000, "y1_um": 14_000, "layers": ["B.Cu"]}
                ]);
            }),
        ),
        (
            "on another fixed part",
            "FixedPartsOverlap",
            Box::new(|v: &mut Value| {
                fixed(
                    v,
                    json!([part("U2", 30_000, 12_000, 0), part("U3", 31_000, 12_500, 0)]),
                );
            }),
        ),
        (
            "the MCU turned",
            "FixedPartRotation",
            Box::new(|v: &mut Value| fixed(v, json!([part("U1", 30_000, 30_000, 90)]))),
        ),
    ] {
        let e = refused(edit);
        assert_eq!(e.kind(), kind, "{why}: {e}");
    }
}

#[test]
fn an_envelope_too_small_for_its_parts_is_refused_by_name() {
    // The bound's own refusal: the parts' boxes cannot fit at all.
    let e = refused(|v| {
        v["board"]["envelope"] = json!({"outline_um": {"width": 5_000, "height": 5_000}});
    });
    assert_eq!(e.kind(), "OutlineTooSmall", "{e}");
    // Room for the parts' boxes, but not for the connectors' rows past them.
    let e = refused(|v| {
        v["board"]["envelope"] = json!({"outline_um": {"width": 36_000, "height": 36_000}});
    });
    assert_eq!(e.kind(), "EnvelopeUnreachable", "{e}");
}

#[test]
fn an_envelope_with_a_radio_module_is_refused_by_name() {
    let mut v = spec("crates/aethelgard-cli/tests/fixtures/sentinel-03-radio.json");
    v["board"]["envelope"] = json!({"outline_um": v["board"]["max_outline_um"].clone()});
    let e = emit(&v).expect_err("refused");
    assert_eq!(e.kind(), "EnvelopeUnsupported", "{e}");
}
