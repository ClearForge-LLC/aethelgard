//! `AET-WO-1310`, tier 1 (no tool runs): escapes for pads the 125 µm grid
//! cannot reach at the 200 µm floor, judged by the router's exact `check` and
//! `connectivity`, on boards built from the vendored footprints' geometry.
//! One test per pad class: an escape on the pad's own axis, a run of
//! adjacent pads on lanes, a sealed pad's channel escape (at exactly the
//! width a track needs, and 1 nm under it), a pad the grid already reaches
//! (no escape), a turned part, and the refusal by name of a run that has no
//! escape. Plus the exact rounded-pad clearance `check` now judges by.

use std::fs;
use std::path::Path;

use aethelgard_eda::pcb::Rect;
use aethelgard_eda::route::{self, Board, Pad, Part, Routed};
use aethelgard_eda::stack::Stack;

const MM: i64 = 1_000_000;

fn stack() -> Stack {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/sentinel-01-minimal.json");
    let spec: aethelgard_ir::Specification =
        serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    Stack::of(&spec).unwrap()
}

fn rect(c: (i64, i64), w: i64, h: i64) -> Rect {
    Rect {
        x0: c.0 - w / 2,
        y0: c.1 - h / 2,
        x1: c.0 + w - w / 2,
        y1: c.1 + h - h / 2,
    }
}

fn pad(number: &str, net: Option<String>, r: Rect, corner: i64) -> Pad {
    Pad {
        number: number.into(),
        net,
        rect: r,
        corner_nm: corner,
        drill_nm: None,
        join: None,
    }
}

fn square(points: Rect) -> Vec<route::Edge> {
    let (a, b, c, d) = (
        (points.x0, points.y0),
        (points.x1, points.y0),
        (points.x1, points.y1),
        (points.x0, points.y1),
    );
    vec![(a, b), (b, c), (c, d), (d, a)]
}

/// The ICM-20948's land (vendored `InvenSense_QFN-24_3x3mm_P0.4mm`: 0.55 x
/// 0.2 mm pads, rounding ratio 0.25, centres at ±1.5 mm and 0.4 mm apart)
/// as U1 at `origin`, turned `theta`, each pad `wired` given its own net and
/// a partner pad 3 mm out along its axis, spread twice as wide.
fn qfn24(origin: (i64, i64), theta: u16, wired: &dyn Fn(usize) -> bool) -> Board {
    let along = [-1_000_000, -600_000, -200_000, 200_000, 600_000, 1_000_000];
    let mut spots: Vec<(i64, i64, bool)> = Vec::new();
    for &a in &along {
        spots.push((-1_500_000, a, true));
    }
    for &a in &along {
        spots.push((a, 1_500_000, false));
    }
    for &a in along.iter().rev() {
        spots.push((1_500_000, a, true));
    }
    for &a in along.iter().rev() {
        spots.push((a, -1_500_000, false));
    }
    let mut pads = Vec::new();
    let mut parts = Vec::new();
    for (i, &(x, y, wide)) in spots.iter().enumerate() {
        let (rx, ry) = route::rotate(theta, (x, y));
        let wide = wide != (theta % 180 == 90);
        let (w, h) = if wide {
            (550_000, 200_000)
        } else {
            (200_000, 550_000)
        };
        let net = wired(i).then(|| format!("N{}", i + 1));
        pads.push(pad(
            &(i + 1).to_string(),
            net.clone(),
            rect((origin.0 + rx, origin.1 + ry), w, h),
            50_000,
        ));
        if let Some(net) = net {
            let (ax, ay) = if rx.abs() > ry.abs() {
                (rx.signum(), 0)
            } else {
                (0, ry.signum())
            };
            let p = (
                origin.0 + 2 * rx + ax * 3 * MM,
                origin.1 + 2 * ry + ay * 3 * MM,
            );
            parts.push(Part {
                reference: format!("P{}", i + 1),
                rotation: 0,
                pads: vec![pad("1", Some(net), rect(p, 300_000, 300_000), 0)],
                courtyard: vec![],
                keepouts: vec![],
                inner_keepouts: Vec::new(),
            });
        }
    }
    let field = rect(origin, 3_550_000, 3_550_000);
    parts.insert(
        0,
        Part {
            reference: "U1".into(),
            rotation: theta,
            pads,
            courtyard: square(field),
            keepouts: vec![],
            inner_keepouts: Vec::new(),
        },
    );
    Board {
        outline: Rect {
            x0: origin.0 - 10 * MM,
            y0: origin.1 - 10 * MM,
            x1: origin.0 + 10 * MM,
            y1: origin.1 + 10 * MM,
        },
        parts,
        stack: stack(),
    }
}

/// Each segment of `routed` that starts or ends at the centre of U1's pad.
fn from_centre<'a>(b: &Board, routed: &'a Routed, number: &str) -> Vec<&'a route::Segment> {
    let p = b.parts[0].pads.iter().find(|p| p.number == number).unwrap();
    let c = ((p.rect.x0 + p.rect.x1) / 2, (p.rect.y0 + p.rect.y1) / 2);
    routed
        .segments
        .iter()
        .filter(|s| s.start == c || s.end == c)
        .collect()
}

/// Every track end of `r` is a node of `b`'s 125 µm grid: no escape was laid.
fn assert_on_grid(b: &Board, r: &Routed) {
    let ceil = |v: i64| -((-v).div_euclid(125_000)) * 125_000;
    let (gx, gy) = (ceil(b.outline.x0), ceil(b.outline.y0));
    for s in &r.segments {
        for (x, y) in [s.start, s.end] {
            assert!((x - gx) % 125_000 == 0 && (y - gy) % 125_000 == 0, "{s:?}");
        }
    }
}

fn judged(b: &Board) -> Routed {
    let r = route::route(b).unwrap_or_else(|e| panic!("{e:?}"));
    route::check(b, &r).unwrap();
    route::connectivity(b, &r).unwrap();
    r
}

/// Whether U1's pad `i` (from 0) has a neighbour on each side along its row:
/// such a pad of the QFN never has a grid node at the floor (FEEDBACK §3); a
/// row's end pad may.
fn inner(i: usize) -> bool {
    (1..=4).contains(&(i % 6))
}

/// A: every other pad of the QFN wired, at several of the placer's 25 µm
/// residues: each inner one leaves from its centre along its own axis, out
/// across the pad's outer end; an end pad may be reached on the grid.
#[test]
fn a_sub_grid_pad_escapes_along_its_own_axis() {
    for (dx, dy) in [(0, 0), (25_000, 50_000), (75_000, 100_000)] {
        let b = qfn24((50 * MM + dx, 50 * MM + dy), 0, &|i| i % 2 == 0);
        let r = judged(&b);
        for (i, p) in b.parts[0]
            .pads
            .iter()
            .enumerate()
            .filter(|(_, p)| p.net.is_some())
        {
            let first = from_centre(&b, &r, &p.number);
            if first.is_empty() && !inner(i) {
                continue;
            }
            assert_eq!(first.len(), 1, "pad {}: {first:?}", p.number);
            let s = first[0];
            let wide = p.rect.x1 - p.rect.x0 > p.rect.y1 - p.rect.y0;
            // Along the pad's long axis: y fixed for a pad long in x.
            assert_eq!(s.start.1 == s.end.1, wide, "pad {}: {s:?}", p.number);
            assert_eq!(s.layer, route::Layer::F);
        }
    }
}

/// A's lane plan: a run of four adjacent wired pads (0.4 mm apart, as on
/// the power fixture's U5) reaches the grid on lanes at least 500 µm apart,
/// each lane a grid line.
#[test]
fn a_run_of_adjacent_pads_reaches_the_grid_on_lanes() {
    let b = qfn24((50 * MM + 50_000, 50 * MM), 0, &|i| (7..11).contains(&i));
    let r = judged(&b);
    let mut lanes: Vec<i64> = (8..12)
        .map(|n| {
            let path: Vec<&route::Segment> = from_centre(&b, &r, &n.to_string());
            assert_eq!(path.len(), 1);
            // The pad is long in y: its escape leaves along y, then jogs in x
            // to its lane, which the next segment of its net runs down.
            let s = path[0];
            let far = if s.start.0 == s.end.0 && s.start != s.end {
                if (s.start.1 - 50 * MM).abs() > (s.end.1 - 50 * MM).abs() {
                    s.start
                } else {
                    s.end
                }
            } else {
                unreachable!("{s:?}")
            };
            r.segments
                .iter()
                .filter(|t| {
                    t.net == s.net
                        && t.start.1 == far.1
                        && t.end.1 == far.1
                        && (t.start == far || t.end == far)
                })
                .map(|t| if t.start == far { t.end.0 } else { t.start.0 })
                .next()
                .unwrap_or(far.0)
        })
        .collect();
    lanes.sort();
    for w in lanes.windows(2) {
        assert!(w[1] - w[0] >= 500_000, "{lanes:?}");
    }
    let x0 = b.outline.x0.div_euclid(125_000) * 125_000;
    assert!(lanes.iter().all(|l| (l - x0) % 125_000 == 0), "{lanes:?}");
}

/// A turned part: the same QFN at 90°, every other pad wired, routes.
#[test]
fn a_turned_part_escapes() {
    let b = qfn24((50 * MM + 25_000, 50 * MM + 75_000), 90, &|i| i % 2 == 1);
    let r = judged(&b);
    for (i, p) in b.parts[0]
        .pads
        .iter()
        .enumerate()
        .filter(|(i, p)| p.net.is_some() && inner(*i))
    {
        assert_eq!(
            from_centre(&b, &r, &p.number).len(),
            1,
            "pad {} ({i})",
            p.number
        );
    }
}

/// A pad the grid reaches gets no escape: on the reference board every
/// track end is a grid node (`AET-WO-1310`: today's boards are routed
/// exactly as before).
#[test]
fn a_pad_the_grid_reaches_gets_no_escape() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/sentinel-01-minimal.json");
    let spec: aethelgard_ir::Specification =
        serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    let table = aethelgard_svd_hal::pin_table(&spec.mcu.part).unwrap();
    let solved = aethelgard_ir::solve(&spec, &table, &"0".repeat(64)).unwrap();
    let e = aethelgard_eda::schematic::emit(&spec, &solved, &table).unwrap();
    let (b, r) = route::read(
        &aethelgard_eda::strict::board(&e.board).unwrap(),
        &Stack::of(&spec).unwrap(),
    )
    .unwrap();
    assert_on_grid(&b, &r);
}

/// A sealed pad (A′): an IC's pad whose way out is a channel between its row
/// and a foreign pad, `gap` wide. At exactly the width a track needs
/// (clearance + width + clearance, 600 µm) it escapes down the channel's
/// centreline; 1 nm narrower it does not, and the board is refused.
fn sealed(gap: i64) -> Board {
    pocket(gap, false)
}

/// [`sealed`]'s board; with `pair`, the pad above it is on its net too and the
/// far partner is gone, so the net is the two pads in one pocket.
fn pocket(gap: i64, pair: bool) -> Board {
    let o = (50 * MM + 43_822, 50 * MM);
    let mut ic = Vec::new();
    for (i, y) in [-625_000, 0, 625_000].iter().enumerate() {
        let net = (i == 1 || (pair && i == 0)).then(|| "N".to_owned());
        ic.push(pad(
            &(i + 4).to_string(),
            net,
            rect((o.0, o.1 + y), 375_000, 375_000),
            0,
        ));
        ic.push(pad(
            &(i + 1).to_string(),
            None,
            rect((o.0 - 3 * MM, o.1 + y), 375_000, 375_000),
            0,
        ));
    }
    let edge = o.0 + 187_500;
    // The wall in front of the pad; with `pair`, in front of both pads.
    let wall = match pair {
        false => rect((edge + gap + 250_000, o.1), 500_000, 900_000),
        true => rect((edge + gap + 250_000, o.1 - 312_500), 500_000, 2_300_000),
    };
    // With `pair`, a pad with no net above the two closes the pocket's top,
    // as the one below closes its bottom.
    if pair {
        ic.push(pad(
            "7",
            None,
            rect((o.0, o.1 - 1_250_000), 375_000, 375_000),
            0,
        ));
    }
    let yard = Rect {
        x0: o.0 - 3 * MM - 400_000,
        y0: o.1 - 1_000_000,
        x1: edge + 100_000,
        y1: o.1 + 1_000_000,
    };
    Board {
        outline: Rect {
            x0: o.0 - 10 * MM,
            y0: o.1 - 10 * MM,
            x1: o.0 + 10 * MM,
            y1: o.1 + 10 * MM,
        },
        parts: vec![
            Part {
                reference: "U3".into(),
                rotation: 0,
                pads: ic,
                courtyard: square(yard),
                keepouts: vec![],
                inner_keepouts: Vec::new(),
            },
            Part {
                reference: "W1".into(),
                rotation: 0,
                pads: vec![pad("1", None, wall, 0)],
                courtyard: vec![],
                keepouts: vec![],
                inner_keepouts: Vec::new(),
            },
            Part {
                reference: "P1".into(),
                rotation: 0,
                pads: if pair {
                    vec![]
                } else {
                    vec![pad(
                        "1",
                        Some("N".into()),
                        rect((o.0 + 6 * MM, o.1 + 4 * MM), 400_000, 400_000),
                        0,
                    )]
                },
                courtyard: vec![],
                keepouts: vec![],
                inner_keepouts: Vec::new(),
            },
        ],
        stack: stack(),
    }
}

/// A pocket that holds two terminals of the pad's net is not sealed: they
/// join on the grid, as they would without escapes, and no channel escape is
/// laid.
#[test]
fn a_pocket_with_two_terminals_of_one_net_routes_on_the_grid() {
    let b = pocket(600_000, true);
    let r = judged(&b);
    assert!(!r.segments.is_empty());
    assert_on_grid(&b, &r);
}

#[test]
fn a_sealed_pad_escapes_down_its_channel_at_exactly_the_width_a_track_needs() {
    let b = sealed(600_000);
    let r = judged(&b);
    let edge = 50 * MM + 43_822 + 187_500;
    // The run down the channel: on its centreline, 300 µm from each side.
    assert!(
        r.segments.iter().any(|s| s.start.0 == edge + 300_000
            && s.end.0 == edge + 300_000
            && s.start.1 != s.end.1),
        "{:?}",
        r.segments
    );
    let e = route::route(&sealed(599_999)).unwrap_err();
    assert_eq!(e.net, "N", "{e:?}");
    assert!(e.exhausted.is_none(), "{e:?}");
}

/// A run with no escape is refused by name (`PadEscapeExhausted`), naming the
/// part and the run's pads: here a foreign pad 300 µm in front of the QFN's
/// bottom side closes every lane.
#[test]
fn a_run_with_no_escape_is_refused_by_name() {
    let mut b = qfn24((50 * MM, 50 * MM), 0, &|i| (6..12).contains(&i));
    let field_bottom = 50 * MM + 1_775_000;
    b.parts.push(Part {
        reference: "W1".into(),
        rotation: 0,
        pads: vec![pad(
            "1",
            None,
            rect((50 * MM, field_bottom + 300_000 + 150_000), 5 * MM, 300_000),
            0,
        )],
        courtyard: vec![],
        keepouts: vec![],
        inner_keepouts: Vec::new(),
    });
    let e = route::route(&b).unwrap_err();
    assert_eq!(
        e.exhausted.as_deref().cloned(),
        Some((
            "U1".to_owned(),
            ["7", "8", "9", "10", "11", "12"].map(String::from).to_vec()
        )),
        "{e:?}"
    );
}

/// `check` judges a pad by its copper, a rounded rectangle: the ICM-20948's
/// corner pads 1 and 24 are 0.177 mm apart by their boxes and 0.218 mm as
/// copper, and pass; two square-cornered pads 199 µm apart do not.
#[test]
fn check_judges_pads_as_rounded_copper() {
    let one = |a: Pad, b: Pad| Board {
        outline: rect((50 * MM, 50 * MM), 10 * MM, 10 * MM),
        parts: vec![Part {
            reference: "U1".into(),
            rotation: 0,
            pads: vec![a, b],
            courtyard: vec![],
            keepouts: vec![],
            inner_keepouts: Vec::new(),
        }],
        stack: stack(),
    };
    let o = (50 * MM, 50 * MM);
    // Pad 1 (long in x, at (-1.5, -1.0)) and pad 24 (long in y, at (-1.0, -1.5)).
    let p1 = pad(
        "1",
        Some("A".into()),
        rect((o.0 - 1_500_000, o.1 - 1_000_000), 550_000, 200_000),
        50_000,
    );
    let p24 = pad(
        "24",
        Some("B".into()),
        rect((o.0 - 1_000_000, o.1 - 1_500_000), 200_000, 550_000),
        50_000,
    );
    route::check(&one(p1, p24), &Routed::default()).unwrap();
    let a = pad("1", Some("A".into()), rect(o, 400_000, 400_000), 0);
    let b = pad(
        "2",
        Some("B".into()),
        rect((o.0 + 599_000, o.1), 400_000, 400_000),
        0,
    );
    assert!(route::check(&one(a, b), &Routed::default()).is_err());
}

/// A's measured reach (FEEDBACK §8): the QFN with every one of its 24 pads
/// wired, a full run on each side, routes at each of the placer's 25 µm
/// residues, turned 0° and 90°; and where it could not, the run would be
/// refused by name, never left to the router.
#[test]
fn a_fully_wired_qfn_routes_at_every_residue() {
    for theta in [0u16, 90] {
        for dx in (0..125_000).step_by(25_000) {
            for dy in (0..125_000).step_by(25_000) {
                let b = qfn24((50 * MM + dx, 50 * MM + dy), theta, &|_| true);
                judged(&b);
            }
        }
    }
}

/// An escape never takes a reached pad's way out (the grid's own margin, not
/// the bare clearance). Pads 150 µm wide at 0.4 mm: pad A's grid terminal is
/// 5 µm off its centre, away from B, and B (no grid node) would escape on
/// its centreline 405 µm from A's terminal: inside a grid track's reach
/// (410 µm), though clear of the bare clearance (400 µm). B gets no escape
/// and is the pad the router names; A keeps its node.
#[test]
fn an_escape_never_takes_a_reached_pads_way_out() {
    let g = 50 * MM; // a grid line (the outline's corner is on the grid)
    let a = g + 5_000;
    let pads = vec![
        pad("0", None, rect((g, a - 400_000), 550_000, 150_000), 0),
        pad("1", Some("A".into()), rect((g, a), 550_000, 150_000), 0),
        pad(
            "2",
            Some("B".into()),
            rect((g, a + 400_000), 550_000, 150_000),
            0,
        ),
        pad("3", None, rect((g, a + 800_000), 550_000, 150_000), 0),
        pad(
            "4",
            None,
            rect((g + 3 * MM, a - 400_000), 550_000, 150_000),
            0,
        ),
        pad(
            "5",
            None,
            rect((g + 3 * MM, a + 800_000), 550_000, 150_000),
            0,
        ),
    ];
    let partner = |r: &str, net: &str, y: i64| Part {
        reference: r.into(),
        rotation: 0,
        pads: vec![pad(
            "1",
            Some(net.into()),
            rect((g - 4 * MM, y), 400_000, 400_000),
            0,
        )],
        courtyard: vec![],
        keepouts: vec![],
        inner_keepouts: Vec::new(),
    };
    let b = Board {
        outline: Rect {
            x0: g - 10 * MM,
            y0: g - 10 * MM,
            x1: g + 10 * MM,
            y1: g + 10 * MM,
        },
        parts: vec![
            Part {
                reference: "U1".into(),
                rotation: 0,
                pads,
                courtyard: vec![],
                keepouts: vec![],
                inner_keepouts: Vec::new(),
            },
            partner("PA", "A", g - 2 * MM),
            partner("PB", "B", g + 3 * MM),
        ],
        stack: stack(),
    };
    let e = route::route(&b).unwrap_err();
    assert_eq!(e.net, "B", "{e:?}");
    assert!(e.why.contains("U1 pad 2"), "{e:?}");
}

/// A quad part: `n` pads a side at `pitch`, pads `w` across and `len` along,
/// centres `span` from `origin`; each pad `wired` gets its own net and a
/// partner 3 mm out (the adversarial pass's harness).
#[allow(clippy::too_many_arguments)]
fn quad(
    origin: (i64, i64),
    n: usize,
    pitch: i64,
    w: i64,
    len: i64,
    span: i64,
    corner: i64,
    wired: &dyn Fn(usize) -> bool,
) -> Board {
    let along: Vec<i64> = (0..n)
        .map(|i| (2 * i as i64 - (n as i64 - 1)) * pitch / 2)
        .collect();
    let mut spots: Vec<(i64, i64, bool)> = Vec::new();
    spots.extend(along.iter().map(|&a| (-span, a, true)));
    spots.extend(along.iter().map(|&a| (a, span, false)));
    spots.extend(along.iter().rev().map(|&a| (span, a, true)));
    spots.extend(along.iter().rev().map(|&a| (a, -span, false)));
    let mut pads = Vec::new();
    let mut parts = Vec::new();
    for (i, &(x, y, wide)) in spots.iter().enumerate() {
        let (pw, ph) = if wide { (len, w) } else { (w, len) };
        let net = wired(i).then(|| format!("N{}", i + 1));
        pads.push(pad(
            &(i + 1).to_string(),
            net.clone(),
            rect((origin.0 + x, origin.1 + y), pw, ph),
            corner,
        ));
        if let Some(net) = net {
            let (ax, ay) = if x.abs() > y.abs() {
                (x.signum(), 0)
            } else {
                (0, y.signum())
            };
            let p = (
                origin.0 + 2 * x + ax * 3 * MM,
                origin.1 + 2 * y + ay * 3 * MM,
            );
            parts.push(Part {
                reference: format!("P{}", i + 1),
                rotation: 0,
                pads: vec![pad("1", Some(net), rect(p, 300_000, 300_000), 0)],
                courtyard: vec![],
                keepouts: vec![],
                inner_keepouts: Vec::new(),
            });
        }
    }
    let f = 2 * span + len;
    parts.insert(
        0,
        Part {
            reference: "U1".into(),
            rotation: 0,
            pads,
            courtyard: square(rect(origin, f, f)),
            keepouts: vec![],
            inner_keepouts: Vec::new(),
        },
    );
    Board {
        outline: rect(origin, 28 * MM, 28 * MM),
        parts,
        stack: stack(),
    }
}

/// Adversarial pass (high): a pocket that holds a through-hole pad of the
/// sealed pad's own net is not sealed; it routes on the grid, as before, and
/// gets no channel escape.
#[test]
fn a_through_hole_pad_in_the_pocket_is_a_way_out() {
    let mut b = sealed(600_000);
    let edge = 50 * MM + 43_822 + 187_500;
    b.parts[2].pads.clear();
    let at = (edge + 200_000, 50 * MM);
    b.parts.push(Part {
        reference: "J1".into(),
        rotation: 0,
        pads: vec![Pad {
            drill_nm: Some(200_000),
            ..pad("1", Some("N".into()), rect(at, 400_000, 400_000), 0)
        }],
        courtyard: square(rect(at, 500_000, 500_000)),
        keepouts: vec![],
        inner_keepouts: Vec::new(),
    });
    let r = judged(&b);
    assert!(r.vias.is_empty(), "{r:?}");
    assert_on_grid(&b, &r);
}

/// Adversarial pass (medium): a dual-row part at 0.4 mm with 0.2 mm pads,
/// every pad wired; each row's end pads meet two sides of the field and leave
/// along their long axis.
#[test]
fn a_dual_row_parts_end_pads_escape() {
    for theta in [0u16, 90] {
        for (dx, dy) in [(0, 0), (25_000, 50_000), (75_000, 0)] {
            let org = (50 * MM + dx, 50 * MM + dy);
            let n = 5i64;
            let mut pads = Vec::new();
            let mut parts = Vec::new();
            for side in [-1i64, 1] {
                for i in 0..n {
                    let a = (2 * i - (n - 1)) * 200_000;
                    let (x, y) = route::rotate(theta, (side * 2_200_000, a));
                    let (pw, ph) = if theta % 180 == 0 {
                        (1_450_000, 200_000)
                    } else {
                        (200_000, 1_450_000)
                    };
                    let num = if side < 0 { i + 1 } else { 2 * n - i };
                    let net = format!("D{num}");
                    pads.push(pad(
                        &num.to_string(),
                        Some(net.clone()),
                        rect((org.0 + x, org.1 + y), pw, ph),
                        50_000,
                    ));
                    let (px, py) = route::rotate(theta, (side * 6 * MM, 2 * a));
                    parts.push(Part {
                        reference: format!("P{num}"),
                        rotation: 0,
                        pads: vec![pad(
                            "1",
                            Some(net),
                            rect((org.0 + px, org.1 + py), 400_000, 400_000),
                            0,
                        )],
                        courtyard: vec![],
                        keepouts: vec![],
                        inner_keepouts: Vec::new(),
                    });
                }
            }
            parts.insert(
                0,
                Part {
                    reference: "U1".into(),
                    rotation: theta,
                    pads,
                    courtyard: vec![],
                    keepouts: vec![],
                    inner_keepouts: Vec::new(),
                },
            );
            let b = Board {
                outline: rect(org, 24 * MM, 24 * MM),
                parts,
                stack: stack(),
            };
            judged(&b);
        }
    }
}

/// Adversarial pass (low): an escape never crosses another part's pad field
/// (the router's rule for F.Cu): a two-pad part 200 µm past the QFN, whose
/// 600 µm gap would let pad 9's escape through, is not crossed.
#[test]
fn an_escape_never_crosses_another_parts_pad_field() {
    for dx in [0i64, 25_000, 50_000, 75_000, 100_000] {
        let org = (50 * MM + dx, 50 * MM + dx / 2);
        let mut b = qfn24(org, 0, &|i| i == 8 || i == 20);
        let c = org.0 - 200_000;
        let y = org.1 + 1_775_000 + 200_000 + 300_000;
        let (l, r) = (c - 300_000 - 75_000, c + 300_000 + 75_000);
        let field = Rect {
            x0: l - 75_000,
            y0: y - 300_000,
            x1: r + 75_000,
            y1: y + 300_000,
        };
        b.parts.push(Part {
            reference: "B1".into(),
            rotation: 0,
            pads: vec![
                pad("1", None, rect((l, y), 150_000, 600_000), 0),
                pad("2", None, rect((r, y), 150_000, 600_000), 0),
            ],
            courtyard: vec![],
            keepouts: vec![],
            inner_keepouts: Vec::new(),
        });
        if let Ok(routed) = route::route(&b) {
            for s in routed
                .segments
                .iter()
                .filter(|s| s.layer == route::Layer::F)
            {
                let sb = Rect {
                    x0: s.start.0.min(s.end.0) - 100_000,
                    y0: s.start.1.min(s.end.1) - 100_000,
                    x1: s.start.0.max(s.end.0) + 100_000,
                    y1: s.start.1.max(s.end.1) + 100_000,
                };
                let inside =
                    sb.x0 < field.x1 && field.x0 < sb.x1 && sb.y0 < field.y1 && field.y0 < sb.y1;
                assert!(!inside, "dx {dx}: {s:?}");
            }
        }
    }
}

/// The 0.45 mm boxing (adversarial pass, medium): a side of six 0.25 mm pads
/// at 0.45 mm, every pad wired, whose two end pads the grid reaches. Between
/// their straight exits four lanes cannot fit, so the run between them is
/// refused by name, not left to fail in the router on a pad it could reach.
#[test]
fn a_run_boxed_by_reached_pads_is_refused_by_name() {
    let b = quad(
        (50 * MM, 50 * MM),
        6,
        450_000,
        250_000,
        600_000,
        1_700_000,
        62_500,
        &|i| (18..24).contains(&i),
    );
    let e = route::route(&b).unwrap_err();
    assert_eq!(
        e.exhausted.as_deref().cloned(),
        Some((
            "U1".to_owned(),
            ["23", "22", "21", "20"].map(String::from).to_vec()
        )),
        "{e:?}"
    );
}

/// O1 applies only to a moved part below the connectors' edge: a part moved
/// within the board leaves the outline as the placer drew it.
#[test]
fn a_part_moved_inside_the_board_keeps_the_outline() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/sentinel-01-minimal.json");
    let spec: aethelgard_ir::Specification =
        serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    let table = aethelgard_svd_hal::pin_table(&spec.mcu.part).unwrap();
    let solved = aethelgard_ir::solve(&spec, &table, &"0".repeat(64)).unwrap();
    let outline = |board: &str| {
        route::read(
            &aethelgard_eda::strict::board(board).unwrap(),
            &Stack::of(&spec).unwrap(),
        )
        .unwrap()
        .0
        .outline
    };
    let plain = outline(
        &aethelgard_eda::schematic::emit(&spec, &solved, &table)
            .unwrap()
            .board,
    );
    for up in [1_200_000, 2_000_000, 2_800_000] {
        let moves = vec![("R1".to_owned(), (plain.x0 + 4 * MM, plain.y1 - up), 0)];
        let e = aethelgard_eda::schematic::emit_moved(&spec, &solved, &table, &moves).unwrap();
        assert_eq!(outline(&e.board), plain, "R1 up {up}");
    }
}

/// The same with the through-hole pad on the sealed pad's own part (no
/// other part's field in the way): the pad above it, drilled, on its net.
#[test]
fn a_through_hole_pad_of_its_own_part_in_the_pocket_is_a_way_out() {
    let mut b = pocket(600_000, true);
    let above = b.parts[0]
        .pads
        .iter_mut()
        .find(|p| p.net.is_some() && p.number == "4")
        .unwrap();
    above.drill_nm = Some(200_000);
    let r = judged(&b);
    assert_on_grid(&b, &r);
}
