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

fn specification(v: &Value) -> aethelgard_ir::Specification {
    serde_json::from_slice(&serde_json::to_vec_pretty(v).unwrap()).unwrap()
}

/// The board `v` emits, or the refusal.
fn emit(v: &Value) -> Result<String, EmitError> {
    emission(v).map(|e| e.board)
}

fn emission(v: &Value) -> Result<aethelgard_eda::schematic::Emission, EmitError> {
    let bytes = serde_json::to_vec_pretty(v).unwrap();
    let spec = specification(v);
    let table = aethelgard_svd_hal::pin_table(&spec.mcu.part).unwrap();
    let sha: String = Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let solved = aethelgard_ir::solve(&spec, &table, &sha).unwrap();
    aethelgard_eda::schematic::emit(&spec, &solved, &table)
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
        // its reference off the silkscreen, which the edge would clip
        let text = fp
            .children("property")
            .find(|p| p.arg(1) == Some("Reference"))
            .unwrap();
        assert_eq!(
            text.child("layer").and_then(|l| l.arg(1)),
            Some("F.Fab"),
            "{r}"
        );
    }
    let bom = emission(&holed()).unwrap().bom;
    assert!(
        !bom.contains("MountingHole"),
        "a hole is no part to buy:\n{bom}"
    );
}

#[test]
fn an_anchored_part_the_envelope_displaces_is_refused_by_name() {
    // measured: a B.Cu keep-out 3 mm below the MCU moves C3 off VCAP pin 71,
    // past `check support`'s 2 mm
    let e = refused(|v| {
        v["board"]["envelope"]["keep_outs"] = json!([
            {"x0_um": 20_000, "y0_um": 44_000, "x1_um": 40_000, "y1_um": 52_000, "layers": ["B.Cu"]}
        ]);
    });
    assert_eq!(e.kind(), "EnvelopeUnreachable", "{e}");
    assert!(
        e.to_string().contains("`C3` cannot sit by U1's pins"),
        "{e}"
    );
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

/// `check drc --spec`'s read-back of `board` against `v`'s envelope: the
/// refusal's kind, or `None`.
fn declared(v: &Value, board: &str) -> Option<&'static str> {
    let stack = aethelgard_eda::stack::Stack::of(&specification(v)).unwrap();
    let tree = aethelgard_eda::strict::board(board).unwrap();
    aethelgard_eda::route::declared(&tree, &stack)
        .err()
        .map(|d| d.kind)
}

/// `board` with the one line holding `needle` edited by `edit`.
fn plant(board: &str, needle: &str, edit: impl Fn(&str) -> String) -> String {
    let mut hits = 0;
    let out: Vec<String> = board
        .lines()
        .map(|l| {
            if l.contains(needle) && hits == 0 {
                hits += 1;
                edit(l)
            } else {
                l.to_owned()
            }
        })
        .collect();
    assert_eq!(hits, 1, "{needle}");
    out.join("\n")
}

#[test]
fn a_board_file_that_differs_from_its_envelope_is_refused_by_name() {
    let mut v = holed();
    fixed(&mut v, json!([part("U2", 30_000, 12_000, 90)]));
    v["board"]["envelope"]["keep_outs"] = json!([
        {"x0_um": 24_000, "y0_um": 1_000, "x1_um": 36_000, "y1_um": 2_000, "layers": ["B.Cu"]}
    ]);
    let board = emit(&v).unwrap();
    assert_eq!(declared(&v, &board), None, "the board as emitted agrees");
    let tree = sexpr::parse(&board).unwrap();
    let ((x0, y0), _) = outline(&tree);
    let mm = |nm: i64| {
        format!("{}.{:06}", nm / 1_000_000, nm % 1_000_000)
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    };
    // the hole moved by 0.1 mm, as an edit after emit would
    let h1 = format!("(at {} {}", mm(x0 + 4_000_000), mm(y0 + 4_000_000));
    let moved = format!("(at {} {}", mm(x0 + 4_100_000), mm(y0 + 4_000_000));
    for (what, kind, planted) in [
        (
            "H1 moved",
            "MountingHoleDisagrees",
            plant(&board, &h1, |l| l.replacen(&h1, &moved, 1)),
        ),
        ("the outline a millimetre wider", "OutlineDisagrees", {
            let (end, wider) = (
                format!("(end {} {})", mm(x0 + 60_000_000), mm(y0 + 60_000_000)),
                format!("(end {} {})", mm(x0 + 61_000_000), mm(y0 + 60_000_000)),
            );
            plant(&board, &end, |l| l.replacen(&end, &wider, 1))
        }),
        (
            "U2 turned back",
            "FixedPartDisagrees",
            plant(
                &board,
                &format!("(at {} {} 90)", mm(x0 + 30_000_000), mm(y0 + 12_000_000)),
                |l| l.replacen(" 90)", ")", 1),
            ),
        ),
        (
            "a rectangle's rule area admitting tracks",
            "EnvelopeAreasDisagree",
            {
                let at = board.find("(name \"envelope keep_outs[0]\")").unwrap();
                let k = at + board[at..].find("(tracks not_allowed)").unwrap();
                format!(
                    "{}(tracks allowed){}",
                    &board[..k],
                    &board[k + "(tracks not_allowed)".len()..]
                )
            },
        ),
        (
            "a hole's rule area renamed",
            "EnvelopeAreasDisagree",
            plant(&board, "(name \"envelope H1\")", |l| {
                l.replacen("envelope H1", "envelope H9", 1)
            }),
        ),
    ] {
        assert_eq!(declared(&v, &planted), Some(kind), "{what}");
    }
    // the board holds a hole the specification no longer declares
    let mut fewer = v.clone();
    fewer["board"]["envelope"]["mounting_holes"]
        .as_array_mut()
        .unwrap()
        .pop();
    assert_eq!(declared(&fewer, &board), Some("MountingHoleDisagrees"));
}

#[test]
fn every_mounting_hole_is_a_drill_tool_hit_named_as_one() {
    let v = holed();
    let board = emit(&v).unwrap();
    let stack = aethelgard_eda::stack::Stack::of(&specification(&v)).unwrap();
    let tree = aethelgard_eda::strict::board(&board).unwrap();
    let (read, routed) = aethelgard_eda::route::read(&tree, &stack).unwrap();
    let drills = aethelgard_eda::fab::drills(&read, &routed).unwrap();
    let tool = drills
        .iter()
        .find(|d| d.drill_nm == 3_200_000)
        .expect("a 3.2 mm tool");
    let named: Vec<_> = tool.what.iter().map(|(d, n)| (d.clone(), *n)).collect();
    let want: Vec<_> = ["H1", "H2", "H3", "H4"]
        .iter()
        .map(|r| {
            (
                aethelgard_eda::fab::Drilled::MountingHole {
                    reference: (*r).to_owned(),
                },
                1,
            )
        })
        .collect();
    assert_eq!(named, want);
    assert_eq!(tool.hits(), 4);
}

/// The gate's judges on a board as `check drc --spec` runs them, connectivity
/// aside: the strict reader, the declared read-back, `route::read`, `check`.
fn judged(v: &Value, board: &str) -> Result<(), String> {
    let stack = aethelgard_eda::stack::Stack::of(&specification(v)).unwrap();
    let tree = aethelgard_eda::strict::board(board).map_err(|e| e.to_string())?;
    aethelgard_eda::route::declared(&tree, &stack).map_err(|d| d.message)?;
    let (b, r) = aethelgard_eda::route::read(&tree, &stack)?;
    aethelgard_eda::route::check(&b, &r)
}

#[test]
fn a_via_through_a_keep_out_on_one_layer_is_refused() {
    // adversarial: a keep-out on B.Cu alone, and a via passing through it
    let mut v = holed();
    v["board"]["envelope"]["keep_outs"] = json!([
        {"x0_um": 20_000, "y0_um": 49_000, "x1_um": 40_000, "y1_um": 54_000, "layers": ["B.Cu"]}
    ]);
    let board = emit(&v).unwrap();
    judged(&v, &board).unwrap();
    let mut tree = sexpr::parse(&board).unwrap();
    let ((x0, y0), _) = outline(&tree);
    let items = tree.items_mut().unwrap();
    let via = items.iter_mut().find(|i| i.head() == Some("via")).unwrap();
    for f in via.items_mut().unwrap() {
        if f.head() == Some("at") {
            *f = Sx::node(
                "at",
                &[&sexpr::mm(x0 + 30_000_000), &sexpr::mm(y0 + 51_500_000)],
            );
        }
    }
    let e = judged(&v, &sexpr::write(&tree)).unwrap_err();
    assert!(
        e.contains("inside the envelope keep_outs[0] on B.Cu"),
        "{e}"
    );
}

#[test]
fn a_part_whose_courtyard_reaches_a_holes_area_is_refused() {
    // adversarial: C1 moved so its courtyard is 0.1 mm into H1's area (the
    // square from 0.5 to 7.5 mm), its pads outside it
    let v = holed();
    let board = emit(&v).unwrap();
    let stack = aethelgard_eda::stack::Stack::of(&specification(&v)).unwrap();
    let (read, _) =
        aethelgard_eda::route::read(&aethelgard_eda::strict::board(&board).unwrap(), &stack)
            .unwrap();
    let c1 = read.parts.iter().find(|p| p.reference == "C1").unwrap();
    let x_min = c1
        .courtyard
        .iter()
        .flat_map(|&(a, b)| [a.0, b.0])
        .min()
        .unwrap();
    let mut tree = sexpr::parse(&board).unwrap();
    let ((x0, y0), _) = outline(&tree);
    let fp = tree
        .items_mut()
        .unwrap()
        .iter_mut()
        .find(|f| f.head() == Some("footprint") && f.property("Reference") == Some("C1"))
        .unwrap();
    for f in fp.items_mut().unwrap() {
        if f.head() == Some("at") {
            let x = nm(f.arg(1).unwrap()) + (x0 + 7_400_000 - x_min);
            let mut at = vec![sexpr::mm(x), sexpr::mm(y0 + 4_000_000)];
            at.extend(f.arg(3).map(str::to_owned));
            let at: Vec<&str> = at.iter().map(String::as_str).collect();
            *f = Sx::node("at", &at);
        }
    }
    let e = judged(&v, &sexpr::write(&tree)).unwrap_err();
    assert!(e.contains("courtyard reaches into the envelope H1"), "{e}");
}

#[test]
fn the_router_routes_around_a_keep_out_on_both_layers() {
    // A strip left of the MCU, across the nets to U2 and U3: measured, a
    // router that lays tracks, or vias, through it is refused by its own
    // judge at emit; this one routes around it.
    let mut v = holed();
    v["board"]["envelope"]["keep_outs"] = json!([
        {"x0_um": 10_000, "y0_um": 30_000, "x1_um": 18_000, "y1_um": 31_000, "layers": ["F.Cu", "B.Cu"]}
    ]);
    let board = emit(&v).unwrap();
    judged(&v, &board).unwrap();
}
