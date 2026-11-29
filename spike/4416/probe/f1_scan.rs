//! `AET-WO-4416` F1 scan (architect 2026-11-29T08:02Z): plants showing what an
//! endpoint-only join does to `route::connectivity`'s callers. Run as a
//! scratch integration test of `aethelgard-cli`; never committed there.
//! Env: `F1_SPEC` (a two-layer specification, for its declared stack).

use aethelgard_eda::pcb::Rect;
use aethelgard_eda::route::{self, Board, Layer, Pad, Part, Routed, Segment};
use aethelgard_eda::stack::Stack;
use aethelgard_ir::Specification;

const MM: i64 = 1_000_000;
fn pad(n: &str, net: &str, x: i64, y: i64) -> Pad {
    let (x, y) = (x * MM, y * MM);
    Pad {
        number: n.into(),
        net: Some(net.into()),
        rect: Rect { x0: x - 400_000, y0: y - 400_000, x1: x + 400_000, y1: y + 400_000 },
        corner_nm: 0,
        drill_nm: None,
        join: None,
    }
}
fn part(r: &str, pads: Vec<Pad>) -> Part {
    Part { reference: r.into(), rotation: 0, pads, courtyard: vec![], keepouts: vec![], inner_keepouts: vec![] }
}
fn seg(net: &str, a: (i64, i64), b: (i64, i64)) -> Segment {
    Segment { net: net.into(), layer: Layer::F, start: (a.0 * MM, a.1 * MM), end: (b.0 * MM, b.1 * MM) }
}

#[test]
fn f1_scan_plants() {
    let Ok(p) = std::env::var("F1_SPEC") else { return };
    let spec: Specification = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    let stack = Stack::of(&spec).unwrap();
    let zones: Vec<(String, String)> = vec![("GND".into(), "B.Cu".into())];
    let board = |parts: Vec<Part>| Board {
        outline: Rect { x0: 0, y0: 0, x1: 40 * MM, y1: 40 * MM },
        parts,
        stack: stack.clone(),
    };
    // (a) two nets: A from P1.1 (10,10) to P2.1 (30,10); B from P3.1 (20,5)
    // to P4.1 (20,15), crossing A mid-body, no end of either in the other.
    let b = board(vec![
        part("P1", vec![pad("1", "A", 10, 10)]),
        part("P2", vec![pad("1", "A", 30, 10)]),
        part("P3", vec![pad("1", "B", 20, 5)]),
        part("P4", vec![pad("1", "B", 20, 15)]),
    ]);
    let r = Routed {
        segments: vec![seg("A", (10, 10), (30, 10)), seg("B", (20, 5), (20, 15))],
        zones: zones.clone(),
        ..Routed::default()
    };
    println!("F1a different-net mid-body crossing: connectivity {:?} | check {:?}", route::connectivity(&b, &r).map(|_| "ok"), route::check(&b, &r).map(|_| "ok"));
    // (b) one net A, P1.1 (10,10) to P2.1 (30,20): a track from P1 east to
    // (30,10) and a track from P2 south past it to (30,5), so the two touch
    // only mid-body (the second's end is past the first's end).
    let b2 = board(vec![part("P1", vec![pad("1", "A", 10, 10)]), part("P2", vec![pad("1", "A", 30, 20)])]);
    let r2 = Routed {
        segments: vec![seg("A", (10, 10), (31, 10)), seg("A", (30, 20), (30, 5)), seg("A", (31, 10), (31, 10))],
        zones: zones.clone(),
        ..Routed::default()
    };
    let r2b = Routed { segments: r2.segments[..2].to_vec(), ..r2.clone() };
    println!("F1b same-net join by mid-body overlap only: connectivity {:?} | check {:?}", route::connectivity(&b2, &r2b).map(|_| "ok"), route::check(&b2, &r2b).map(|_| "ok"));
}
