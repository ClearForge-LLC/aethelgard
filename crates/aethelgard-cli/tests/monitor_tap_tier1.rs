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
        tie: None,
        margin_mv: Some(3),
        tap_part: "U30".into(),
        tap_ground: vec!["9".into(), "19".into()],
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
    let r = flooded(tapped());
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
    // `AET-WO-4423` A3: the branch keeps the board's clearance to the rest
    // of its net (F33), or `tap` would refuse it, and its pour keep-out is
    // one area, on F.Cu, the layer of its copper, named for U32.1
    assert_eq!(
        route::sense::areas(&b, &r)
            .unwrap()
            .iter()
            .map(|a| (a.name(), a.layer))
            .collect::<Vec<_>>(),
        [("sense U32.1".to_owned(), Layer::F)]
    );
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

/// [`board`] with U30 bound to U32, so its ground side is a sense branch.
fn bound() -> Board {
    let mut b = board(RF);
    b.stack = of(true);
    b
}

/// `AET-WO-4423` A3, ruled 2026-12-17T02:55Z (1): a sense branch's pour
/// keep-out stands on each layer the branch has copper on, a via adding both
/// of its layers, and on no other: [`tapped`]'s branch is all F.Cu; the same
/// branch hopping to B.Cu between (21.5, 4) and (22.5, 4) has both.
#[test]
fn a_sense_keep_out_is_on_the_layers_of_its_branch_s_copper_and_a_via_adds_both() {
    let b = bound();
    let layers = |r: &Routed| {
        route::sense::areas(&b, r)
            .unwrap()
            .iter()
            .map(|a| (a.name(), a.layer))
            .collect::<Vec<_>>()
    };
    let name = || "sense U32.1".to_owned();
    assert_eq!(layers(&tapped()), [(name(), Layer::F)]);
    let mut r = base();
    sense(&mut r, RF);
    r.segments.push(seg(G, Layer::F, (200, 50), (200, 40)));
    r.segments.push(seg(G, Layer::F, (200, 40), (215, 40)));
    r.vias.push(via(G, (215, 40)));
    r.segments.push(seg(G, Layer::B, (215, 40), (225, 40)));
    r.vias.push(via(G, (225, 40)));
    r.segments.push(seg(G, Layer::F, (225, 40), (230, 40)));
    r.segments.push(seg(G, Layer::F, (230, 40), (230, 30)));
    r.segments.push(seg(G, Layer::F, (230, 30), (230, 20)));
    assert_eq!(layers(&r), [(name(), Layer::F), (name(), Layer::B)]);
}

/// `AET-WO-4423` A3, ruled 2026-12-17T02:55Z (3): the keep-out stops the
/// board's clearance short of the part's pad, where the tap is, and never
/// overlaps it, so the fill always reaches the pad; it does reach that
/// line, along the branch's track into the pad.
#[test]
fn a_sense_keep_out_stops_the_board_s_clearance_short_of_the_tap_pad() {
    let b = bound();
    let c = b.stack.clearance_nm;
    let nine = b.parts[1].pads[1].rect;
    let rects = route::sense::rects(&b, &tapped());
    assert_eq!(rects.len(), 1);
    let boxes = &rects[0].2;
    assert!(boxes.iter().all(|r| !r.overlaps(nine.grow(c))), "{boxes:?}");
    let gap = |r: &Rect| {
        (r.x0 - nine.x1)
            .max(nine.x0 - r.x1)
            .max(r.y0 - nine.y1)
            .max(nine.y0 - r.y1)
    };
    assert_eq!(boxes.iter().map(gap).min(), Some(c), "{boxes:?}");
}

/// `AET-WO-4423` F33, ruled 2026-12-17T02:05Z: copper of the net that does
/// not meet the ground branch, but stands nearer it than the board's
/// clearance, may join it upstream of the pad on the made board, so the
/// side is refused, naming that copper. At the clearance it is credited.
#[test]
fn a_ground_branch_nearer_its_own_net_than_the_clearance_is_refused_by_name() {
    let s = stack();
    let (w, c) = (s.rule(G).width_nm, s.clearance_nm);
    // a track of the net beside the branch's run along y = 4 mm, `gap` clear
    let beside = |gap: i64| {
        let mut r = tapped();
        let y = 4 * MM + w + gap;
        r.segments.push(Segment {
            net: G.into(),
            layer: Layer::F,
            start: (21 * MM, y),
            end: (22 * MM, y),
            width_nm: w,
        });
        judge(RF, &r)
    };
    let t = beside(c);
    assert_eq!(t.ground.at.as_deref(), Some("9"), "{t:?}");
    let t = beside(c - 1);
    assert!(t.ground.at.is_none(), "{t:?}");
    let y = (4 * MM + w + c - 1) as f64 / 1e6;
    let want = format!(
        "comes 0.200 mm from the net's other copper (the track (21.000, {y:.3})-(22.000, {y:.3}) mm on F.Cu, within the board's 0.200 mm clearance)"
    );
    assert!(why(&t.ground).contains(&want), "{want}\n{t:?}");
}

/// `AET-WO-4423` A3: a branch is the copper that meets its own pads on their
/// layer. A `GND` track on B.Cu ending under U32.1, an F.Cu pad, does not
/// meet it, so it is no part of the branch and gets no keep-out.
#[test]
fn a_track_under_a_sense_pin_on_another_layer_is_no_part_of_its_branch() {
    let mut r = tapped();
    r.segments.push(seg(G, Layer::B, (230, 30), (260, 30)));
    let areas = route::sense::areas(&bound(), &r).unwrap();
    assert_eq!(
        areas.iter().map(|a| a.layer).collect::<Vec<_>>(),
        [Layer::F]
    );
}

/// `AET-WO-4423` A3: copper from the sense pin that reaches none of the
/// part's pads is no branch (a board not laid for the binding): it has no
/// keep-out, and the side is refused by name. U32.1 on its own via, as the
/// committed Sentinel-03 board has it.
#[test]
fn copper_that_never_reaches_the_part_is_no_branch_and_has_no_keep_out() {
    let mut r = base();
    sense(&mut r, RF);
    r.segments.push(seg(G, Layer::F, (230, 30), (240, 30)));
    r.vias.push(via(G, (240, 30)));
    assert_eq!(route::sense::areas(&bound(), &r).unwrap(), []);
    assert!(route::sense::rects(&bound(), &r).is_empty());
    let t = judge(RF, &r);
    assert!(t.ground.at.is_none(), "{t:?}");
}

/// `AET-WO-4423` A3: a drilled own pad is the branch's copper on every
/// layer, so with U32.1 drilled, [`tapped`]'s all-F.Cu branch gets a
/// keep-out on B.Cu too, about the pad.
#[test]
fn a_drilled_sense_pin_gets_a_keep_out_on_every_layer() {
    let mut b = bound();
    b.parts[2].pads[1].drill_nm = Some(300_000);
    let areas = route::sense::areas(&b, &tapped()).unwrap();
    assert_eq!(
        areas.iter().map(|a| a.layer).collect::<Vec<_>>(),
        [Layer::F, Layer::B]
    );
}

/// `AET-WO-4423` F33: the exemption at P ends at P's box grown by the
/// clearance. A track of the net running into U30.9 beside the branch's stub,
/// half the clearance from it, is credited when it starts on that box's edge
/// and refused when it starts one nanometre past it, though it still meets P.
#[test]
fn f33_exempts_copper_at_p_only_up_to_the_edge_of_p_s_clearance() {
    let s = stack();
    let (w, c) = (s.rule(G).width_nm, s.clearance_nm);
    // U30.9 spans x 19.6 to 20.4 mm, y 4.7 to 5.3 mm; its stub runs x = 20 mm
    let x = 20 * MM - w - c / 2;
    assert!(x + w / 2 >= 19_600_000, "the track must meet U30.9");
    let edge = 4_700_000 - c;
    let beside = |y0: i64| {
        let mut r = tapped();
        r.segments.push(Segment {
            net: G.into(),
            layer: Layer::F,
            start: (x, y0),
            end: (x, 5 * MM),
            width_nm: w,
        });
        judge(RF, &r)
    };
    let t = beside(edge + w / 2);
    assert_eq!(t.ground.at.as_deref(), Some("9"), "{t:?}");
    let t = beside(edge + w / 2 - 1);
    assert!(t.ground.at.is_none(), "{t:?}");
    assert!(
        why(&t.ground).contains("from the net's other copper (the track"),
        "{t:?}"
    );
}

/// `AET-WO-4423` F33: the exemption at P is copper that meets P and comes
/// near the branch only within the clearance of P. A track of the net from
/// inside U30.9 up beside the branch's stub, past that line, is refused; so
/// is a pad of the net that comes near the stub inside that line but does
/// not meet P.
#[test]
fn f33_exempts_only_copper_meeting_p_and_near_only_within_its_clearance() {
    let s = stack();
    let (w, c) = (s.rule(G).width_nm, s.clearance_nm);
    // U30.9's ground stub runs x = 20 mm, y 4 to 5 mm; this track one
    // nanometre nearer it than the clearance, from y 3 mm into the pad
    let mut r = tapped();
    r.segments.push(Segment {
        net: G.into(),
        layer: Layer::F,
        start: (20 * MM - w - (c - 1), 3 * MM),
        end: (20 * MM - w - (c - 1), 5 * MM),
        width_nm: w,
    });
    let t = judge(RF, &r);
    assert!(t.ground.at.is_none(), "{t:?}");
    assert!(
        why(&t.ground).contains("comes 0.200 mm from the net's other copper (the track"),
        "{t:?}"
    );
    // 0.1 mm beside the stub and 0.05 mm below U30.9, inside P grown by
    // the clearance, not meeting P
    let mut b = board(RF);
    b.parts.push(part(
        "Z",
        vec![Pad {
            number: "1".into(),
            net: Some(G.into()),
            rect: Rect {
                x0: 19_750_000,
                y0: 4_550_000,
                x1: 19_800_000,
                y1: 4_650_000,
            },
            corner_nm: 0,
            drill_nm: None,
            join: None,
        }],
    ));
    let t = tap::judge(&b, &tapped(), &binding());
    assert!(t.ground.at.is_none(), "{t:?}");
    assert!(
        why(&t.ground).contains("comes 0.100 mm from the net's other copper (Z.1, within"),
        "{t:?}"
    );
}

/// A `GND` fill over the whole board on `layer` (tap reads its region aside).
fn fill(mut r: Routed, layer: &str) -> Routed {
    r.zones.push(aethelgard_eda::route::Zone {
        net: G.into(),
        layer: layer.into(),
        region: Vec::new(),
    });
    r
}

/// `AET-WO-4423` A5: an outer `GND` fill over the whole bound board.
fn flooded(r: Routed) -> Routed {
    fill(r, "F.Cu")
}

/// `AET-WO-4423` A5, ruled 2026-12-20: the fill keeps out of the branch's
/// pour keep-out, so the ground side under a whole-board `GND` fill on F.Cu
/// is credited at U30.9. Without the binding there is no keep-out, and the
/// same fill refuses it, as (n) above.
#[test]
fn a_ground_tap_under_a_ground_fill_is_credited_inside_its_keep_out() {
    let t = tap::judge(&bound(), &flooded(tapped()), &binding());
    assert_eq!(t.ground.at.as_deref(), Some("9"), "{t:?}");
    assert!(t.ground.why.is_none(), "{t:?}");
    let t = tap::judge(&board(RF), &flooded(tapped()), &binding());
    assert!(
        why(&t.ground).contains("reaches `GND`'s fill on F.Cu"),
        "{t:?}"
    );
}

/// `AET-WO-4423` A5: the keep-out stops one clearance short of P, where the
/// fill reaches P and a join is at P, but only on P's own layer. On a board
/// with no plane, a branch drops from U30.9, an F.Cu pad, through a via
/// beside it to B.Cu and back. Under a `GND` fill on either layer the side
/// is credited: on B.Cu the keep-out covers the via whole. A B.Cu track
/// overlapping that via toward U30.9, ending at no end of the branch, is
/// joined to it by overlap and has no keep-out of its own; its clearance
/// reaches past the via's into P's box, where the B.Cu fill reaches it, not
/// at P, so the side is refused.
#[test]
fn the_cut_at_p_is_made_only_on_p_s_own_layer() {
    let mut r = base();
    sense(&mut r, RF);
    r.segments.push(seg(G, Layer::F, (200, 50), (200, 44)));
    r.vias.push(via(G, (200, 44)));
    r.segments.push(seg(G, Layer::B, (200, 44), (200, 40)));
    r.vias.push(via(G, (200, 40)));
    r.segments.push(seg(G, Layer::F, (200, 40), (230, 40)));
    r.segments.push(seg(G, Layer::F, (230, 40), (230, 30)));
    r.segments.push(seg(G, Layer::F, (230, 30), (230, 20)));
    let mut b = bound();
    b.stack.planes.clear();
    assert_eq!(
        route::sense::areas(&b, &r)
            .unwrap()
            .iter()
            .map(|a| a.layer)
            .collect::<Vec<_>>(),
        [Layer::F, Layer::B]
    );
    let t = tap::judge(&b, &flooded(r.clone()), &binding());
    assert_eq!(t.ground.at.as_deref(), Some("9"), "{t:?}");
    r = fill(r, "B.Cu");
    let t = tap::judge(&b, &r, &binding());
    assert_eq!(t.ground.at.as_deref(), Some("9"), "{t:?}");
    r.segments.push(seg(G, Layer::B, (200, 45), (200, 47)));
    let t = tap::judge(&b, &r, &binding());
    assert!(
        why(&t.ground).contains("reaches `GND`'s fill on B.Cu"),
        "{t:?}"
    );
}

/// `AET-WO-4423` A5: a keep-out shields only on its own layer. On a board
/// with no plane, a `GND` via mid-track on the branch beside U32.1, at no
/// end of it, is joined to the branch by overlap but is no part of it. On F.Cu it lies
/// inside the keep-out about U32.1; on B.Cu the all-F.Cu branch has none, so
/// a `GND` fill there reaches it, and the side is refused.
#[test]
fn a_keep_out_shields_only_on_its_own_layer() {
    let mut b = bound();
    b.stack.planes.clear();
    let mut r = tapped();
    r.vias.push(via(G, (230, 29)));
    let t = tap::judge(&b, &flooded(r.clone()), &binding());
    assert_eq!(t.ground.at.as_deref(), Some("9"), "{t:?}");
    r = fill(r, "B.Cu");
    let t = tap::judge(&b, &r, &binding());
    assert!(
        why(&t.ground).contains("reaches `GND`'s fill on B.Cu"),
        "{t:?}"
    );
}

/// `AET-WO-4423` A5: an item is shielded only with its clearance. A `GND`
/// track overlapping the branch mid-body, half a clearance off its centre,
/// is joined to the piece by overlap but is no branch (no shared end), so
/// no keep-out is drawn for it: its copper lies inside the branch's
/// keep-out, its clearance does not, and the side is refused.
#[test]
fn an_item_whose_clearance_leaves_the_keep_out_is_flooded() {
    let s = stack();
    let (w, c) = (s.rule(G).width_nm, s.clearance_nm);
    let mut r = tapped();
    // the branch runs (20, 4) to (23, 4) mm
    let y = 4 * MM + c / 2;
    assert!(c / 2 < w, "the track must overlap the branch");
    r.segments.push(Segment {
        net: G.into(),
        layer: Layer::F,
        start: (21 * MM, y),
        end: (22 * MM, y),
        width_nm: w,
    });
    let t = tap::judge(&bound(), &flooded(r.clone()), &binding());
    assert!(t.ground.at.is_none(), "{t:?}");
    assert!(
        why(&t.ground).contains("reaches `GND`'s fill on F.Cu"),
        "{t:?}"
    );
    // the same track on the branch's centre line is shielded
    r.segments.last_mut().unwrap().start.1 = 4 * MM;
    r.segments.last_mut().unwrap().end.1 = 4 * MM;
    let t = tap::judge(&bound(), &flooded(r), &binding());
    assert_eq!(t.ground.at.as_deref(), Some("9"), "{t:?}");
}

/// `AET-WO-4424`: U32 tied by R92, its pad 1 on the supply trace at (190,0)
/// and pad 2 on `U32_SENSE` at (190,-15); U32.3 and C95.1 on `U32_SENSE`.
const SENSE: &str = "U32_SENSE";
fn tied_board() -> Board {
    let mut b = board(SENSE);
    b.parts.push(part(
        "R92",
        vec![pad("1", RF, 190, 0), pad("2", SENSE, 190, -15)],
    ));
    b
}
fn tied_binding() -> Binding {
    Binding {
        tie: Some("R92".into()),
        ..binding()
    }
}
/// The supply trace and grounds as [`tapped`], and R92.2 to U32.3 and C95.1
/// on the sense net.
fn tied_copper() -> Routed {
    let mut r = base();
    ground(&mut r);
    r.segments
        .push(seg(SENSE, Layer::F, (190, -15), (190, -30)));
    r.segments
        .push(seg(SENSE, Layer::F, (190, -30), (210, -30)));
    r
}

#[test]
fn a_tied_monitor_is_tapped_at_its_tie_s_sense_pad_and_named_through_it() {
    let t = tap::judge(&tied_board(), &tied_copper(), &tied_binding());
    assert!(t.tapped(), "{t:?}");
    assert_eq!(
        (
            t.rail.net.as_str(),
            t.rail.at.as_deref(),
            t.rail.via.as_deref()
        ),
        (SENSE, Some("2"), Some("R92"))
    );
    assert_eq!(
        (t.ground.at.as_deref(), t.ground.via.as_deref()),
        (Some("9"), None)
    );
    // untied, the same copper is refused as before: the pin is off the rail
    let t = tap::judge(&tied_board(), &tied_copper(), &binding());
    assert_eq!(
        why(&t.rail),
        "U32.3 is on `U32_SENSE`, not `VDD_3V3_RF`, the net of U30's pad"
    );
}

/// `AET-WO-4424` A7: a tied monitor binding U30 and U31.B has one ground
/// branch, at its anchor U30's ground pins; untied, each binding had one.
#[test]
fn a_tied_monitor_binding_two_parts_has_one_ground_branch_at_its_anchor() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sentinel-03-unsplit.json");
    let mut v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    v["radio_modules"][0]["enable"]["monitor_bound"] = true.into();
    v["power"]["uart_crossings"][0]["controls"][0]["monitor_bound"] = true.into();
    v["power"]["rail_monitors"][0]["tie"] =
        serde_json::json!({"reference": "R92", "part": "CRCW0402_Z_0"});
    let spec: Specification = serde_json::from_value(v).unwrap();
    let senses: Vec<(String, String, Vec<String>)> = Stack::of(&spec)
        .unwrap()
        .senses
        .into_iter()
        .map(|s| (s.monitor, s.part, s.at))
        .collect();
    assert_eq!(
        senses,
        [(
            "U32".to_owned(),
            "U30".to_owned(),
            vec!["9".to_owned(), "19".to_owned()]
        )]
    );
}

/// `AET-WO-4424` A7: a device off its tied monitor's anchor (Y here, U31.B's
/// stand-in, its supply pad alone on the rail) is tapped at the tie's sense
/// pad and at the anchor's ground, named through each; at its own ground
/// pins, which the monitor's ground branch never reaches, it would not be.
#[test]
fn a_device_off_the_anchor_is_tapped_at_the_anchor_s_ground() {
    let off = Binding {
        device: "Y".into(),
        part: "Y".into(),
        part_supply: "1".into(),
        part_ground: vec!["7".into()],
        margin_mv: Some(1_923),
        ..tied_binding()
    };
    assert_eq!((off.tap_part.as_str(), off.tap_ground.len()), ("U30", 2));
    let t = tap::judge(&tied_board(), &tied_copper(), &off);
    assert!(t.tapped(), "{t:?}");
    assert_eq!(
        (t.rail.at.as_deref(), t.rail.via.as_deref()),
        (Some("2"), Some("R92"))
    );
    assert_eq!(
        (t.ground.at.as_deref(), t.ground.via.as_deref()),
        (Some("9"), Some("U30"))
    );
    let own = Binding {
        tap_part: "Y".into(),
        tap_ground: vec!["7".into()],
        ..off
    };
    let t = tap::judge(&tied_board(), &tied_copper(), &own);
    assert!(!t.tapped(), "{t:?}");
}

#[test]
fn a_sense_net_joined_to_the_rail_at_two_points_is_refused_by_name() {
    // §5: a second tie, R93, from the rail to the sense trace
    let mut b = tied_board();
    b.parts.push(part(
        "R93",
        vec![pad("1", RF, 100, 0), pad("2", SENSE, 100, -15)],
    ));
    let mut r = tied_copper();
    r.segments
        .push(seg(SENSE, Layer::F, (100, -15), (190, -15)));
    let t = tap::judge(&b, &r, &tied_binding());
    assert!(!t.tapped());
    assert_eq!(
        why(&t.rail),
        "`U32_SENSE` holds R93.2, beside U32, its bypass C95 and its tie R92: the tie is its one join to the rail"
    );
    // its branch met the sense copper only inside R92.2, where the piece
    // cannot see it, so the whole net is held to its own parts; a zone of
    // the sense net, anywhere, likewise
    let mut r = tied_copper();
    r.zones.push(route::Zone {
        net: SENSE.into(),
        layer: "B.Cu".into(),
        region: vec![],
    });
    let t = tap::judge(&tied_board(), &r, &tied_binding());
    assert_eq!(
        why(&t.rail),
        "`U32_SENSE` holds a zone on B.Cu, beside U32, its bypass C95 and its tie R92: the tie is its one join to the rail"
    );
}

#[test]
fn a_sense_net_with_no_join_or_a_tie_not_across_it_is_refused_by_name() {
    // §5: no join; the tie left out of the board
    let mut b = tied_board();
    b.parts.retain(|p| p.reference != "R92");
    let t = tap::judge(&b, &tied_copper(), &tied_binding());
    assert_eq!(
        why(&t.rail),
        "R92, U32's tie, is not one pad on `VDD_3V3_RF` and one on `U32_SENSE` on the board (0 pad(s))"
    );
    // both its pads on the sense net
    let mut b = tied_board();
    b.parts.last_mut().unwrap().pads[0].net = Some(SENSE.into());
    let t = tap::judge(&b, &tied_copper(), &tied_binding());
    assert_eq!(
        why(&t.rail),
        "R92, U32's tie, is not one pad on `VDD_3V3_RF` and one on `U32_SENSE` on the board (2 pad(s))"
    );
    // its rail pad on another net: the tie joins the sense net to no rail
    let mut b = tied_board();
    b.parts.last_mut().unwrap().pads[0].net = Some(G.into());
    let t = tap::judge(&b, &tied_copper(), &tied_binding());
    assert_eq!(
        why(&t.rail),
        "R92, U32's tie, is not one pad on `VDD_3V3_RF` and one on `U32_SENSE` on the board (2 pad(s))"
    );
}

#[test]
fn a_sense_net_that_does_not_reach_its_tie_or_feeds_a_load_is_refused_by_name() {
    // the sense trace stops short of R92.2
    let mut r = tied_copper();
    r.segments.remove(r.segments.len() - 2);
    let t = tap::judge(&tied_board(), &r, &tied_binding());
    assert_eq!(
        why(&t.rail),
        "U32.3's copper on `U32_SENSE`, apart from R92.2, does not reach R92.2"
    );
    // a load on the sense net
    let mut b = tied_board();
    b.parts.push(part("Z", vec![pad("1", SENSE, 230, -30)]));
    let mut r = tied_copper();
    r.segments
        .push(seg(SENSE, Layer::F, (210, -30), (230, -30)));
    let t = tap::judge(&b, &r, &tied_binding());
    assert_eq!(
        why(&t.rail),
        "`U32_SENSE` holds Z.1, beside U32, its bypass C95 and its tie R92: the tie is its one join to the rail"
    );
}

#[test]
fn a_sense_branch_meeting_the_rail_upstream_is_refused_by_the_reader() {
    // §5: the sense trace runs on to the supply trace upstream of R92; two
    // nets' copper meet, which `extract`'s reader refuses (`route::check`,
    // `ClearanceViolated`) before any tap is judged
    let mut r = tied_copper();
    r.segments
        .push(seg(SENSE, Layer::F, (190, -30), (150, -30)));
    r.segments.push(seg(SENSE, Layer::F, (150, -30), (150, 0)));
    let e = route::check(&tied_board(), &r).unwrap_err();
    assert!(e.contains(SENSE) && e.contains(RF), "{e}");
}
