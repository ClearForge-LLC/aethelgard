//! `AET-WO-4416` (2), ruled 2026-11-29T08:02Z: a rail monitor's tap at the
//! part it is bound to, judged on synthetic copper (`aethelgard_eda::tap`).
//! The planted cases are `spike/4416/STOP.md` §3's. The credited case is
//! synthetic only (ruled Q8): no committed board binds a monitor yet, and the
//! board follow-up re-proves it on Sentinel-03.

use std::path::Path;

use aethelgard_eda::pcb::Rect;
use aethelgard_eda::route::{self, Board, Layer, Pad, Part, Routed, Segment, Sense, Via};
use aethelgard_eda::stack::Stack;
use aethelgard_eda::tap::{self, Tap};
use aethelgard_ir::Specification;
use aethelgard_ir::supervisor::Binding;

const MM: i64 = 1_000_000;
const RF: &str = "VDD_3V3_RF";
const G: &str = "GND";

/// Sentinel-03's declared stack: `GND` a plane on In1, `VDD_3V3` on In2, and
/// `VDD_3V3_RF` laid by its class. The unsplit board's (`AET-WO-4423` A1):
/// on the adopted stack, which lays `VDD_3V3_RF` at 1 mm in `SUPPLY_RF`,
/// eight of these cases fail (`spike/4423/RESULTS.md` T1); which of its
/// inputs moves them is not measured.
fn stack() -> Stack {
    of(false)
}

/// [`stack`], with U30 declared bound to U32 (`monitor_bound`) when `bound`.
fn of(bound: bool) -> Stack {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sentinel-03-unsplit.json");
    let mut v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    if bound {
        v["radio_modules"][0]["enable"]["monitor_bound"] = true.into();
    }
    let spec: Specification = serde_json::from_value(v).unwrap();
    Stack::of(&spec).unwrap()
}

/// A pad at (x, y) tenths of a mm, 0.8 x 0.6 mm.
fn pad(n: &str, net: &str, x: i64, y: i64) -> Pad {
    let (x, y) = (x * MM / 10, y * MM / 10);
    Pad {
        number: n.into(),
        net: Some(net.into()),
        rect: Rect {
            x0: x - 400_000,
            y0: y - 300_000,
            x1: x + 400_000,
            y1: y + 300_000,
        },
        corner_nm: 0,
        drill_nm: None,
        join: None,
    }
}
fn part(r: &str, pads: Vec<Pad>) -> Part {
    Part {
        reference: r.into(),
        rotation: 0,
        pads,
        courtyard: vec![],
        keepouts: vec![],
        inner_keepouts: vec![],
    }
}
fn seg(net: &str, l: Layer, a: (i64, i64), b: (i64, i64)) -> Segment {
    Segment {
        net: net.into(),
        layer: l,
        start: (a.0 * MM / 10, a.1 * MM / 10),
        end: (b.0 * MM / 10, b.1 * MM / 10),
        width_nm: stack().rule(net).width_nm,
    }
}
fn via(net: &str, a: (i64, i64)) -> Via {
    Via {
        net: net.into(),
        at: (a.0 * MM / 10, a.1 * MM / 10),
    }
}

/// In tenths of a mm: the source L3.2 at (0,0); U30.1 at (200,0), its ground
/// pads 9 at (200,50) and 19 at (220,50); U32's sense (3) at (200,-30) and
/// ground (1) at (230,30); its bypass C95 at (210,-30) and (230,20); a load
/// X at (100,-30) and (100,30); a load Y at (250,-20). `m_net` is the net
/// U32's sense pin and C95's rail pad are drawn on.
fn board(m_net: &str) -> Board {
    let p = pad;
    Board {
        outline: Rect {
            x0: -10 * MM,
            y0: -10 * MM,
            x1: 120 * MM,
            y1: 20 * MM,
        },
        parts: vec![
            part("L3", vec![p("2", RF, 0, 0)]),
            part(
                "U30",
                vec![p("1", RF, 200, 0), p("9", G, 200, 50), p("19", G, 220, 50)],
            ),
            part("U32", vec![p("3", m_net, 200, -30), p("1", G, 230, 30)]),
            part("C95", vec![p("1", m_net, 210, -30), p("2", G, 230, 20)]),
            part("X", vec![p("1", RF, 100, -30), p("2", G, 100, 30)]),
            part("Y", vec![p("1", RF, 250, -20)]),
        ],
        stack: stack(),
    }
}

/// The copper every case shares: the supply trace, X's branch, and the
/// ground vias of U30's pads and X.
fn base() -> Routed {
    Routed {
        segments: vec![
            seg(RF, Layer::F, (0, 0), (200, 0)),
            seg(RF, Layer::F, (100, -30), (100, 0)),
            seg(G, Layer::F, (200, 50), (200, 70)),
            seg(G, Layer::F, (220, 50), (220, 70)),
            seg(G, Layer::F, (100, 30), (100, 40)),
        ],
        vias: vec![via(G, (200, 70)), via(G, (220, 70)), via(G, (100, 40))],
        ..Routed::default()
    }
}

/// U30.1 to U32.3 by its own trace, C95.1 beside it.
fn sense(r: &mut Routed, net: &str) {
    r.segments.push(seg(net, Layer::F, (200, 0), (200, -30)));
    r.segments.push(seg(net, Layer::F, (200, -30), (210, -30)));
}

/// U30.9 to U32.1 on F.Cu with no via of its own, C95.2 beside it.
fn ground(r: &mut Routed) {
    r.segments.push(seg(G, Layer::F, (200, 50), (200, 40)));
    r.segments.push(seg(G, Layer::F, (200, 40), (230, 40)));
    r.segments.push(seg(G, Layer::F, (230, 40), (230, 30)));
    r.segments.push(seg(G, Layer::F, (230, 30), (230, 20)));
}

/// (a): tapped on both sides.
fn tapped() -> Routed {
    let mut r = base();
    sense(&mut r, RF);
    ground(&mut r);
    r
}

fn binding() -> Binding {
    Binding {
        device: "U30".into(),
        part: "U30".into(),
        monitor: "U32".into(),
        monitor_vdd: "3".into(),
        monitor_gnd: "1".into(),
        bypass: "C95".into(),
        rail: RF.into(),
        part_supply: "1".into(),
        part_ground: vec!["9".into(), "19".into()],
    }
}

fn judge(m_net: &str, r: &Routed) -> Tap {
    tap::judge(&board(m_net), r, &binding())
}

fn why(s: &tap::Side) -> &str {
    s.why.as_deref().unwrap_or("")
}

#[test]
fn a_monitor_tapped_at_its_part_s_pads_is_credited_on_both_sides() {
    let t = judge(RF, &tapped());
    assert!(t.tapped(), "{t:?}");
    assert_eq!(t.rail.at.as_deref(), Some("1"));
    assert_eq!(t.ground.at.as_deref(), Some("9"));
    assert_eq!((t.rail.net.as_str(), t.ground.net.as_str()), (RF, G));
}

#[test]
fn a_monitor_joining_the_supply_trace_upstream_is_refused_on_both_sides_by_name() {
    // (b)/(d): U32.3 joins mid-track 10 mm upstream; its ground has its own via.
    let mut r = base();
    r.segments.push(seg(RF, Layer::F, (100, 0), (200, -30)));
    r.segments.push(seg(RF, Layer::F, (200, -30), (210, -30)));
    r.segments.push(seg(G, Layer::F, (230, 30), (240, 30)));
    r.vias.push(via(G, (240, 30)));
    r.segments.push(seg(G, Layer::F, (230, 30), (230, 20)));
    let t = judge(RF, &r);
    assert!(!t.tapped());
    assert!(
        why(&t.rail).contains(
            "U32.3's copper on `VDD_3V3_RF`, apart from U30.1, reaches 2 other pad(s), L3.2, X.1"
        ),
        "{t:?}"
    );
    assert!(
        why(&t.ground).contains("reaches `GND`'s fill on In1.Cu"),
        "{t:?}"
    );
}

#[test]
fn a_sense_pin_on_another_net_is_refused_by_name() {
    // (c)
    let mut r = base();
    sense(&mut r, "VDD_3V3");
    ground(&mut r);
    let t = judge("VDD_3V3", &r);
    assert_eq!(
        why(&t.rail),
        "U32.3 is on `VDD_3V3`, not `VDD_3V3_RF`, the net of U30's pad"
    );
    assert!(t.ground.at.is_some());
}

#[test]
fn a_sense_branch_that_also_feeds_a_load_is_refused_by_name() {
    // (e): X's own branch removed, X fed from the sense trace.
    let mut r = tapped();
    r.segments
        .retain(|s| !(s.net == RF && s.start == (10 * MM, -3 * MM)));
    r.segments.push(seg(RF, Layer::F, (200, -30), (100, -30)));
    let t = judge(RF, &r);
    assert!(
        why(&t.rail).contains("reaches 1 other pad(s), X.1"),
        "{t:?}"
    );
}

#[test]
fn a_ground_piece_reaching_another_of_the_part_s_pads_is_refused_by_name() {
    // (f): it can carry the part's own return current between its pads.
    let mut r = tapped();
    r.segments.push(seg(G, Layer::F, (230, 40), (220, 50)));
    let t = judge(RF, &r);
    assert!(t.rail.at.is_some());
    assert!(t.ground.at.is_none());
    assert!(
        why(&t.ground).contains("apart from U30.9, reaches 2 other pad(s), U30.19, X.2"),
        "{t:?}"
    );
}

#[test]
fn a_tap_through_two_vias_to_b_cu_is_credited() {
    // (h): no plane of `VDD_3V3_RF`, so its vias join nothing else.
    let mut r = base();
    r.segments.push(seg(RF, Layer::F, (200, 0), (200, -10)));
    r.vias.push(via(RF, (200, -10)));
    r.segments.push(seg(RF, Layer::B, (200, -10), (185, -25)));
    r.vias.push(via(RF, (185, -25)));
    r.segments.push(seg(RF, Layer::F, (185, -25), (200, -30)));
    r.segments.push(seg(RF, Layer::F, (200, -30), (210, -30)));
    ground(&mut r);
    assert!(judge(RF, &r).tapped());
}

#[test]
fn a_monitor_ground_on_its_own_via_is_refused_by_name() {
    // (i)
    let mut r = tapped();
    r.segments.push(seg(G, Layer::F, (230, 30), (240, 30)));
    r.vias.push(via(G, (240, 30)));
    let t = judge(RF, &r);
    assert!(
        why(&t.ground).contains("reaches `GND`'s fill on In1.Cu"),
        "{t:?}"
    );
}

#[test]
fn a_sense_trace_joining_1_mm_from_the_pad_is_refused_by_name() {
    // (k): near is not Kelvin.
    let mut r = base();
    r.segments.push(seg(RF, Layer::F, (190, 0), (200, -30)));
    r.segments.push(seg(RF, Layer::F, (200, -30), (210, -30)));
    ground(&mut r);
    let t = judge(RF, &r);
    assert!(why(&t.rail).contains("L3.2"), "{t:?}");
}

#[test]
fn an_83_mm_kelvin_tap_is_credited() {
    // (l): the test is independent of distance.
    let mut r = base();
    for (a, b) in [
        ((200, 0), (200, -10)),
        ((200, -10), (1030, -10)),
        ((1030, -10), (1030, -30)),
        ((1030, -30), (210, -30)),
        ((210, -30), (200, -30)),
    ] {
        r.segments.push(seg(RF, Layer::F, a, b));
    }
    ground(&mut r);
    assert!(judge(RF, &r).tapped());
}

#[test]
fn a_load_track_crossing_the_sense_trace_mid_body_is_refused_by_name() {
    // (m): no end of either inside the other; joined by overlap, which an
    // endpoint-only join (`route::connectivity`'s) would miss.
    let mut r = tapped();
    r.segments.push(seg(RF, Layer::F, (150, 0), (250, -20)));
    let t = judge(RF, &r);
    assert!(
        why(&t.rail).contains("reaches 3 other pad(s), L3.2, X.1, Y.1"),
        "{t:?}"
    );
}

#[test]
fn a_ground_tap_under_an_outer_ground_zone_is_refused_by_name() {
    // (n): the zone floods every item of the net on its layer.
    let mut r = tapped();
    // tap reads a fill over the whole board, its region aside
    r.zones.push(aethelgard_eda::route::Zone {
        net: G.into(),
        layer: "F.Cu".into(),
        region: Vec::new(),
    });
    let t = judge(RF, &r);
    assert!(t.rail.at.is_some());
    assert!(why(&t.ground).contains("F.Cu"), "{t:?}");
}

#[test]
fn a_ground_via_in_the_monitor_s_pad_is_refused_by_name() {
    // (p): a via in U32.1's pad, with no track of its own.
    let mut r = tapped();
    r.vias.push(via(G, (230, 30)));
    let t = judge(RF, &r);
    assert!(why(&t.ground).contains("In1.Cu"), "{t:?}");
}

#[test]
fn a_part_with_two_pads_on_the_rail_is_refused_by_name() {
    let mut b = board(RF);
    b.parts[1].pads.push(pad("2", RF, 210, 0));
    let t = tap::judge(&b, &tapped(), &binding());
    assert_eq!(
        why(&t.rail),
        "U30 has 2 pads on `VDD_3V3_RF`: a tap at one does not hold the others"
    );
}

#[test]
fn a_part_with_no_pad_on_the_rail_or_the_ground_net_is_refused_by_name() {
    let mut b = board(RF);
    b.parts[1].pads.retain(|p| p.number == "1");
    let t = tap::judge(&b, &tapped(), &binding());
    assert_eq!(
        why(&t.ground),
        "U30 has no ground pin (9, 19) on `GND`, the net of U32.1"
    );
    let mut b = board(RF);
    b.parts[1].pads.retain(|p| p.number != "1");
    let t = tap::judge(&b, &tapped(), &binding());
    assert_eq!(why(&t.rail), "U30 has no pad 1, its supply pin");
}

#[test]
fn a_sense_trace_not_reaching_the_part_is_refused_by_name() {
    // The monitor's piece holds only itself and its bypass, and never
    // reaches the part's pad.
    let mut r = base();
    r.segments.push(seg(RF, Layer::F, (200, -30), (210, -30)));
    ground(&mut r);
    let t = judge(RF, &r);
    assert!(why(&t.rail).contains("does not reach U30.1"), "{t:?}");
}

#[test]
fn a_load_track_passing_under_the_sense_trace_on_b_cu_is_not_joined() {
    // (q): X's branch to a via, under the sense trace on B.Cu, to another
    // via: copper on two layers meets only through a via.
    let mut r = tapped();
    r.segments.push(seg(RF, Layer::F, (100, -15), (190, -15)));
    r.vias.push(via(RF, (190, -15)));
    r.segments.push(seg(RF, Layer::B, (190, -15), (210, -15)));
    r.vias.push(via(RF, (210, -15)));
    assert!(judge(RF, &r).tapped(), "{:?}", judge(RF, &r));
}

#[test]
fn a_ground_tap_at_an_input_tied_to_ground_is_refused_by_name() {
    // (r): U30.5, an input strapped to ground beside its ground pins, is
    // not the part's return: U32.1 tapped there is not tapped at U30's
    // ground (`AET-WO-4416` adversarial pass).
    let mut b = board(RF);
    b.parts[1].pads.push(pad("5", G, 240, 50));
    let mut r = base();
    sense(&mut r, RF);
    r.segments.push(seg(G, Layer::F, (240, 50), (240, 30)));
    r.segments.push(seg(G, Layer::F, (240, 30), (230, 30)));
    r.segments.push(seg(G, Layer::F, (230, 30), (230, 20)));
    r.segments.push(seg(G, Layer::F, (240, 50), (240, 60)));
    r.vias.push(via(G, (240, 60)));
    let t = tap::judge(&b, &r, &binding());
    assert!(t.rail.at.is_some());
    assert!(t.ground.at.is_none(), "{t:?}");
    assert!(why(&t.ground).contains("U30.5"), "{t:?}");
}

#[test]
fn a_supply_pin_on_another_net_is_refused_by_name() {
    let mut b = board(RF);
    b.parts[1].pads[0].net = Some("VDD_3V3".into());
    let t = tap::judge(&b, &tapped(), &binding());
    assert_eq!(
        why(&t.rail),
        "U30.1, its supply pin, is on `VDD_3V3`, not `VDD_3V3_RF`"
    );
}

/// `AET-WO-4423` A4b: a bound monitor's stack carries its ground side alone.
/// The rail side waits for A4a (ruled 2026-12-16T20:25Z): until then U32.3
/// is laid as any pad of `VDD_3V3_RF`, not as a branch, and `tap` refuses it
/// by name.
#[test]
fn a_bound_monitor_s_ground_side_is_a_sense_and_its_rail_side_is_not_yet() {
    assert_eq!(stack().senses, vec![]);
    assert_eq!(
        of(true).senses,
        vec![Sense {
            monitor: "U32".into(),
            pin: "1".into(),
            bypass: "C95".into(),
            part: "U30".into(),
            at: vec!["9".into(), "19".into()],
        }]
    );
}

/// [`board`]'s parts and nets apart, for the router: their pad fields (the
/// box about each part's pads, closed to F.Cu but in them) would overlap.
/// In tenths of a mm: L3.2 at (0,0); X at (100,-30) and (100,30); U32.3 at
/// (300,-40) and U32.1 at (300,40); C95 at (330,-40) and (330,40); U30.1 at
/// (400,0), its ground pads 9 at (400,60) and 19 at (440,60); Y.1 at (500,0).
fn spaced() -> Board {
    let mut b = board(RF);
    let p = pad;
    b.parts = vec![
        part("L3", vec![p("2", RF, 0, 0)]),
        part(
            "U30",
            vec![p("1", RF, 400, 0), p("9", G, 400, 60), p("19", G, 440, 60)],
        ),
        part("U32", vec![p("3", RF, 300, -40), p("1", G, 300, 40)]),
        part("C95", vec![p("1", RF, 330, -40), p("2", G, 330, 40)]),
        part("X", vec![p("1", RF, 100, -30), p("2", G, 100, 30)]),
        part("Y", vec![p("1", RF, 500, 0)]),
    ];
    b
}

/// `AET-WO-4423` A4b, `spike/4423/STOP.md` row (c): the router lays the
/// ground side of [`spaced`] as a branch of its own, U32.1 by C95.2 to
/// U30.9 on F.Cu with no via (a via of `GND` meets its plane), kept off the
/// rest of `GND`
/// (U30.9's, U30.19's and X.2's plane vias), which joins it only in U30.9's
/// pad. `check` and `connectivity` accept the net so joined, and `tap`
/// credits the side at U30.9. Without the sense, the same board's ground
/// side is laid as any pad and refused; with U30.9 on another net, the
/// branch ends in U30.19.
#[test]
fn the_router_lays_a_ground_sense_that_joins_the_net_only_at_the_part_s_pad() {
    let laid = |bound: bool, nine: &str| {
        let mut b = spaced();
        b.parts[1].pads[1].net = Some(nine.into());
        b.stack = of(bound);
        // what names Sentinel-03's other parts and nets (`VDD_3V3`'s plane
        // among them), and its outer pours, which `tap` reads as joining
        // every item on their layer
        let s = &mut b.stack;
        (s.thermal, s.oscillator, s.imus, s.pairs) = (vec![], vec![], vec![], vec![]);
        (s.exits, s.joins, s.bounded, s.regions) = (vec![], vec![], vec![], vec![]);
        (s.pours, s.power_ground) = (vec![], None);
        s.planes.retain(|(_, net)| net == G);
        let r = route::route(&b).unwrap();
        (b, r)
    };
    let (b, r) = laid(true, G);
    route::check(&b, &r).unwrap();
    route::connectivity(&b, &r).unwrap();
    let t = tap::judge(&b, &r, &binding());
    assert_eq!(t.ground.at.as_deref(), Some("9"), "{t:?}");
    assert!(
        why(&t.rail).contains("U32.3's copper on `VDD_3V3_RF`"),
        "{t:?}"
    );
    let (b, r) = laid(false, G);
    let t = tap::judge(&b, &r, &binding());
    assert!(t.ground.at.is_none(), "{t:?}");
    // U30.9 on another net: the branch ends in the next of the part's
    // ground pins on the monitor's net
    let (b, r) = laid(true, "GND_X");
    let t = tap::judge(&b, &r, &binding());
    assert_eq!(t.ground.at.as_deref(), Some("19"), "{t:?}");
}
