//! `AET-WO-4416` part (1), probe only: a prototype of the Kelvin-tap test
//! (PREDICTIONS P3.1) on a board `extract::read` has already accepted
//! (labels proven equal to the copper's connections). Copied into
//! `crates/aethelgard-cli/tests/` to run; never committed there.
//!
//! The test, per side: on the net of the guarded part's pad P, remove P,
//! and take the piece that holds the monitor's pin M. It may hold only the
//! monitor's and its bypass's pads, no plane or zone, and it must touch P.
//!
//! Env: `TAP_SPEC`, `TAP_BOARD` (a `.kicad_pcb`), `TAP_CASES` (lines
//! `label monitor.pin part.pad bypass`), prints one line per case.

use aethelgard_eda::extract;
use aethelgard_eda::route::{Board, Layer, Routed};
use aethelgard_eda::stack::Stack;
use aethelgard_ir::Specification;
use std::collections::BTreeSet;

fn find(p: &mut [usize], mut i: usize) -> usize {
    while p[i] != i {
        p[i] = p[p[i]];
        i = p[i];
    }
    i
}

#[derive(Debug)]
enum It {
    Pad(String, String, bool), // reference, number, through-hole
    Seg(usize),
    Via(usize),
    Plane,
}

pub struct Piece {
    pub pads: BTreeSet<String>,
    pub plane: bool,
    pub touches_p: bool,
    pub tracks: usize,
    pub vias: usize,
}

/// Squared distance between two segments' centrelines (f64; a probe).
fn d_seg_seg(a: ((f64, f64), (f64, f64)), b: ((f64, f64), (f64, f64))) -> f64 {
    let pd = |p: (f64, f64), s: ((f64, f64), (f64, f64))| {
        let (dx, dy) = (s.1 .0 - s.0 .0, s.1 .1 - s.0 .1);
        let l2 = dx * dx + dy * dy;
        let t = if l2 == 0.0 { 0.0 } else { (((p.0 - s.0 .0) * dx + (p.1 - s.0 .1) * dy) / l2).clamp(0.0, 1.0) };
        let (qx, qy) = (s.0 .0 + t * dx, s.0 .1 + t * dy);
        ((p.0 - qx).powi(2) + (p.1 - qy).powi(2)).sqrt()
    };
    // proper crossing
    let cross = |o: (f64, f64), p: (f64, f64), q: (f64, f64)| (p.0 - o.0) * (q.1 - o.1) - (p.1 - o.1) * (q.0 - o.0);
    let (d1, d2) = (cross(b.0, b.1, a.0), cross(b.0, b.1, a.1));
    let (d3, d4) = (cross(a.0, a.1, b.0), cross(a.0, a.1, b.1));
    if d1 * d2 < 0.0 && d3 * d4 < 0.0 {
        return 0.0;
    }
    pd(a.0, b).min(pd(a.1, b)).min(pd(b.0, a)).min(pd(b.1, a))
}

/// The parts of a centreline outside `r` (Liang-Barsky).
fn outside(a: (f64, f64), b: (f64, f64), r: &aethelgard_eda::pcb::Rect) -> Vec<((f64, f64), (f64, f64))> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for (p, q) in [(-dx, a.0 - r.x0 as f64), (dx, r.x1 as f64 - a.0), (-dy, a.1 - r.y0 as f64), (dy, r.y1 as f64 - a.1)] {
        if p == 0.0 {
            if q < 0.0 {
                return vec![(a, b)];
            }
        } else {
            let t = q / p;
            if p < 0.0 { t0 = t0.max(t) } else { t1 = t1.min(t) }
        }
    }
    if t0 > t1 {
        return vec![(a, b)];
    }
    let at = |t: f64| (a.0 + t * dx, a.1 + t * dy);
    let mut v = Vec::new();
    if t0 > 0.0 { v.push((a, at(t0))); }
    if t1 < 1.0 { v.push((at(t1), b)); }
    v
}

fn d_rect_seg(r: &aethelgard_eda::pcb::Rect, s: ((f64, f64), (f64, f64))) -> f64 {
    if outside(s.0, s.1, r).len() != 1 || outside(s.0, s.1, r)[0] != s {
        return 0.0;
    }
    let (x0, y0, x1, y1) = (r.x0 as f64, r.y0 as f64, r.x1 as f64, r.y1 as f64);
    let edges = [((x0, y0), (x1, y0)), ((x1, y0), (x1, y1)), ((x1, y1), (x0, y1)), ((x0, y1), (x0, y0))];
    edges.iter().map(|&e| d_seg_seg(e, s)).fold(f64::MAX, f64::min)
}

/// The piece of `net` holding `m` once `p` (reference, pad) is removed:
/// every track is clipped at P's pad (copper inside the pad is the pad),
/// and items join wherever their copper overlaps, not only at ends.
pub fn piece(board: &Board, routed: &Routed, net: &str, m: (&str, &str), p: (&str, &str)) -> Piece {
    let p_rect = board
        .parts
        .iter()
        .filter(|x| x.reference == p.0)
        .flat_map(|x| &x.pads)
        .find(|x| x.number == p.1)
        .map(|x| x.rect)
        .expect("P on the board");
    let rule = board.stack.rule(net);
    let half = rule.width_nm as f64 / 2.0;
    let via_r = rule.via_nm as f64 / 2.0;
    let f = |q: (i64, i64)| (q.0 as f64, q.1 as f64);
    let mut items: Vec<It> = Vec::new();
    let mut geo: Vec<Geo> = Vec::new();
    for part in &board.parts {
        for pad in &part.pads {
            if pad.net.as_deref() == Some(net) && !(part.reference == p.0 && pad.number == p.1) {
                items.push(It::Pad(part.reference.clone(), pad.number.clone(), pad.drill_nm.is_some()));
                geo.push(Geo::Pad(pad.rect, pad.drill_nm.is_some()));
            }
        }
    }
    let mut touches = Vec::new();
    for (i, s) in routed.segments.iter().enumerate().filter(|(_, s)| s.net == net) {
        let whole = (f(s.start), f(s.end));
        let t = d_rect_seg(&p_rect, whole) <= half;
        items.push(It::Seg(i));
        geo.push(Geo::Seg(whole, s.layer));
        touches.push((items.len() - 1, t));
    }
    for (i, v) in routed.vias.iter().enumerate().filter(|(_, v)| v.net == net) {
        items.push(It::Via(i));
        geo.push(Geo::Via(f(v.at)));
    }
    let has_plane = board.stack.planes.iter().any(|(a, b)| a == net || b == net)
        || routed.zones.iter().any(|(n, _)| n == net);
    items.push(It::Plane);
    geo.push(Geo::Plane);
    let plane_ix = items.len() - 1;
    let outer_zone = |l: Layer| routed.zones.iter().any(|(n, z)| n == net && z == l.name());
    let mut parent: Vec<usize> = (0..items.len()).collect();
    for i in 0..items.len() {
        for j in (i + 1)..items.len() {
            let joined = match (&geo[i], &geo[j]) {
                (Geo::Seg(a, la), Geo::Seg(b, lb)) => {
                    la == lb
                        && d_seg_seg(*a, *b) <= 2.0 * half + 2.0 * GROW
                        && meet(&geo[i], &geo[j], &p_rect, half, via_r)
                        && (std::env::var("TAP_ENDS_ONLY").is_err()
                            || [a.0, a.1].iter().any(|&e| d_seg_seg(*b, (e, e)) <= half)
                            || [b.0, b.1].iter().any(|&e| d_seg_seg(*a, (e, e)) <= half))
                }
                (Geo::Seg(s, l), Geo::Pad(r, tht)) | (Geo::Pad(r, tht), Geo::Seg(s, l)) => {
                    (*tht || *l == Layer::F) && d_rect_seg(r, *s) <= half + 2.0 * GROW && meet(&geo[i], &geo[j], &p_rect, half, via_r)
                }
                (Geo::Seg(s, _), Geo::Via(v)) | (Geo::Via(v), Geo::Seg(s, _)) => {
                    d_seg_seg(*s, (*v, *v)) <= half + via_r + 2.0 * GROW && meet(&geo[i], &geo[j], &p_rect, half, via_r)
                }
                // a via spans every layer: it meets any pad, via or track it
                // overlaps outside P (`meet` tests the copper itself)
                (Geo::Via(_), Geo::Pad(..)) | (Geo::Pad(..), Geo::Via(_)) | (Geo::Via(_), Geo::Via(_)) => {
                    meet(&geo[i], &geo[j], &p_rect, half, via_r)
                }
                // two pads meet where their copper overlaps on a shared layer
                (Geo::Pad(_, ta), Geo::Pad(_, tb)) => {
                    let _ = (ta, tb); // SMD pads are all F.Cu here; THT on every layer
                    meet(&geo[i], &geo[j], &p_rect, half, via_r)
                }
                (Geo::Via(_), Geo::Plane) | (Geo::Plane, Geo::Via(_)) => has_plane,
                (Geo::Pad(_, true), Geo::Plane) | (Geo::Plane, Geo::Pad(_, true)) => has_plane,
                // a zone of the net on an outer layer floods every item of
                // the net on that layer (KiCad's refill joins same-net
                // copper; its outline and keep-outs are not modelled here,
                // so this over-joins: it can only refuse more)
                (Geo::Seg(_, l), Geo::Plane) | (Geo::Plane, Geo::Seg(_, l)) => outer_zone(*l),
                (Geo::Pad(_, false), Geo::Plane) | (Geo::Plane, Geo::Pad(_, false)) => outer_zone(Layer::F),
                _ => false,
            };
            if joined {
                let (ra, rb) = (find(&mut parent, i), find(&mut parent, j));
                parent[ra] = rb;
            }
        }
    }
    for a in routed.arrays.iter().filter(|a| a.net == net) {
        if let Some(i) = items.iter().position(|it| matches!(it, It::Pad(r, n, _) if *r == a.reference && *n == a.pad)) {
            if has_plane {
                let (ra, rb) = (find(&mut parent, i), find(&mut parent, plane_ix));
                parent[ra] = rb;
            }
        }
    }
    let mi = items
        .iter()
        .position(|it| matches!(it, It::Pad(r, n, _) if r == m.0 && n == m.1))
        .expect("M on the net");
    let root = find(&mut parent, mi);
    let mut out = Piece { pads: BTreeSet::new(), plane: false, touches_p: false, tracks: 0, vias: 0 };
    let mut seen = BTreeSet::new();
    for i in 0..items.len() {
        if find(&mut parent, i) != root {
            continue;
        }
        match &items[i] {
            It::Pad(r, n, _) => {
                out.pads.insert(format!("{r}.{n}"));
            }
            It::Seg(si) => {
                if seen.insert(*si) {
                    out.tracks += 1;
                }
            }
            It::Via(_) => out.vias += 1,
            It::Plane => out.plane = has_plane,
        }
        out.touches_p |= touches.iter().any(|&(k, t)| k == i && t);
    }
    out
}

/// Over-approximation margin and sample step, nm.
const GROW: f64 = 8_000.0;
const STEP: f64 = 10_000.0;

fn holds(g: &Geo, q: (f64, f64), half: f64, via_r: f64) -> bool {
    match g {
        Geo::Seg(s, _) => d_seg_seg(*s, (q, q)) <= half + GROW,
        Geo::Pad(r, _) => {
            q.0 >= r.x0 as f64 - GROW && q.0 <= r.x1 as f64 + GROW && q.1 >= r.y0 as f64 - GROW && q.1 <= r.y1 as f64 + GROW
        }
        Geo::Via(v) => ((q.0 - v.0).powi(2) + (q.1 - v.1).powi(2)).sqrt() <= via_r + GROW,
        Geo::Plane => false,
    }
}

fn bbox(g: &Geo, half: f64, via_r: f64) -> (f64, f64, f64, f64) {
    let m = GROW;
    match g {
        Geo::Seg(s, _) => (
            s.0 .0.min(s.1 .0) - half - m,
            s.0 .1.min(s.1 .1) - half - m,
            s.0 .0.max(s.1 .0) + half + m,
            s.0 .1.max(s.1 .1) + half + m,
        ),
        Geo::Pad(r, _) => (r.x0 as f64 - m, r.y0 as f64 - m, r.x1 as f64 + m, r.y1 as f64 + m),
        Geo::Via(v) => (v.0 - via_r - m, v.1 - via_r - m, v.0 + via_r + m, v.1 + via_r + m),
        Geo::Plane => (0.0, 0.0, -1.0, -1.0),
    }
}

/// Whether the two items' copper (each grown by GROW) shares a point
/// outside P's pad (shrunk by GROW): copper inside the pad is the pad.
fn meet(a: &Geo, b: &Geo, p: &aethelgard_eda::pcb::Rect, half: f64, via_r: f64) -> bool {
    let (ax0, ay0, ax1, ay1) = bbox(a, half, via_r);
    let (bx0, by0, bx1, by1) = bbox(b, half, via_r);
    let (x0, y0, x1, y1) = (ax0.max(bx0), ay0.max(by0), ax1.min(bx1), ay1.min(by1));
    if x0 > x1 || y0 > y1 {
        return false;
    }
    let in_p = |q: (f64, f64)| {
        q.0 > p.x0 as f64 + GROW && q.0 < p.x1 as f64 - GROW && q.1 > p.y0 as f64 + GROW && q.1 < p.y1 as f64 - GROW
    };
    let mut y = y0;
    while y <= y1 {
        let mut x = x0;
        while x <= x1 {
            let q = (x, y);
            if !in_p(q) && holds(a, q, half, via_r) && holds(b, q, half, via_r) {
                return true;
            }
            x += STEP;
        }
        y += STEP;
    }
    false
}

enum Geo {
    Pad(aethelgard_eda::pcb::Rect, bool),
    Seg(((f64, f64), (f64, f64)), Layer),
    Via((f64, f64)),
    Plane,
}

fn pad_net(board: &Board, r: &str, n: &str) -> Option<String> {
    board.parts.iter().filter(|p| p.reference == r).flat_map(|p| &p.pads).find(|p| p.number == n)?.net.clone()
}

pub fn centre(board: &Board, r: &str) -> (f64, f64) {
    let pads: Vec<_> = board.parts.iter().filter(|p| p.reference == r).flat_map(|p| &p.pads).collect();
    let n = pads.len() as f64;
    let x = pads.iter().map(|p| (p.rect.x0 + p.rect.x1) as f64 / 2.0).sum::<f64>() / n / 1e6;
    let y = pads.iter().map(|p| (p.rect.y0 + p.rect.y1) as f64 / 2.0).sum::<f64>() / n / 1e6;
    (x, y)
}

/// One side's verdict: tapped, or why not.
pub fn judge(board: &Board, routed: &Routed, monitor: &str, m_pin: &str, part: &str, p_pad: &str, bypass: &str) -> String {
    let (Some(pn), Some(mn)) = (pad_net(board, part, p_pad), pad_net(board, monitor, m_pin)) else {
        return "refused: a pad has no net".into();
    };
    if pn != mn {
        return format!("refused WrongNet: {monitor}.{m_pin} is on `{mn}`, {part}.{p_pad} on `{pn}`");
    }
    let pc = piece(board, routed, &pn, (monitor, m_pin), (part, p_pad));
    let foreign: Vec<_> = pc
        .pads
        .iter()
        .filter(|x| !x.starts_with(&format!("{monitor}.")) && !x.starts_with(&format!("{bypass}.")))
        .cloned()
        .collect();
    let mut why = Vec::new();
    if !foreign.is_empty() {
        why.push(format!("its piece holds {} other pad(s): {}", foreign.len(), foreign.iter().take(200).cloned().collect::<Vec<_>>().join(", ")));
    }
    if pc.plane {
        why.push(format!("its piece reaches `{pn}`'s plane"));
    }
    if !pc.touches_p {
        why.push(format!("its piece does not touch {part}.{p_pad}"));
    }
    if why.is_empty() {
        format!("TAPPED on `{pn}` ({} tracks, {} vias)", pc.tracks, pc.vias)
    } else {
        format!("refused on `{pn}`: {} [{} tracks, {} vias]", why.join("; "), pc.tracks, pc.vias)
    }
}

#[test]
fn probe_4416_tap() {
    let Ok(spec_path) = std::env::var("TAP_SPEC") else { return };
    let board_path = std::env::var("TAP_BOARD").unwrap();
    let cases = std::env::var("TAP_CASES").unwrap();
    let spec: Specification = serde_json::from_str(&std::fs::read_to_string(&spec_path).unwrap()).unwrap();
    let stack = Stack::of(&spec).unwrap();
    let text = std::fs::read_to_string(&board_path).unwrap();
    let read = match extract::read(&text, &stack) {
        Ok(r) => r,
        Err(e) => {
            println!("READ REFUSED {e:?}");
            return;
        }
    };
    for line in cases.lines().filter(|l| !l.trim().is_empty()) {
        let f: Vec<&str> = line.split_whitespace().collect();
        let (mr, mp) = f[1].split_once('.').unwrap();
        let (pr, pp) = f[2].split_once('.').unwrap();
        println!(
            "CASE {} {}->{}: {}",
            f[0],
            f[1],
            f[2],
            judge(&read.board, &read.routed, mr, mp, pr, pp, f[3])
        );
    }
    for r in ["U32", "U30", "U31", "C95"] {
        if read.board.parts.iter().any(|p| p.reference == r) {
            let (x, y) = centre(&read.board, r);
            println!("AT {r} ({x:.2}, {y:.2}) mm");
        }
    }
}

// ---- planted cases on synthetic copper (P6) ----

mod planted {
    use super::*;
    use aethelgard_eda::pcb::Rect;
    use aethelgard_eda::route::{Pad, Part, Segment, Via};

    const MM: i64 = 1_000_000;
    fn pad(n: &str, net: &str, x: i64, y: i64) -> Pad {
        Pad {
            number: n.into(),
            net: Some(net.into()),
            rect: Rect { x0: x - 400_000, y0: y - 300_000, x1: x + 400_000, y1: y + 300_000 },
            corner_nm: 0,
            drill_nm: None,
            join: None,
        }
    }
    fn part(r: &str, pads: Vec<Pad>) -> Part {
        Part { reference: r.into(), rotation: 0, pads, courtyard: vec![], keepouts: vec![], inner_keepouts: vec![] }
    }
    fn seg(net: &str, l: Layer, a: (i64, i64), b: (i64, i64)) -> Segment {
        Segment { net: net.into(), layer: l, start: (a.0 * MM / 10, a.1 * MM / 10), end: (b.0 * MM / 10, b.1 * MM / 10) }
    }
    fn via(net: &str, a: (i64, i64)) -> Via {
        Via { net: net.into(), at: (a.0 * MM / 10, a.1 * MM / 10) }
    }
    const RF: &str = "VDD_3V3_RF";
    const G: &str = "GND";
    /// Coordinates in tenths of a mm. L3.2 the source at (0,0); U30.1 at
    /// (200,0), its grounds .9 (200,50) and .19 (220,50); U32 VDD .3 at
    /// (200,-30), GND .1 at (230,30); C95 .1 (210,-30) .2 (230,20);
    /// a load X: X.1 RF at (100,-30), X.2 GND at (100,30).
    pub fn board(stack: Stack, m_net: &str) -> Board {
        let p = |n: &str, net: &str, x: i64, y: i64| pad(n, net, x * MM / 10, y * MM / 10);
        Board {
            outline: Rect { x0: -10 * MM, y0: -10 * MM, x1: 120 * MM, y1: 20 * MM },
            parts: vec![
                part("L3", vec![p("2", RF, 0, 0)]),
                part("U30", vec![p("1", RF, 200, 0), p("9", G, 200, 50), p("19", G, 220, 50)]),
                part("U32", vec![p("3", m_net, 200, -30), p("1", G, 230, 30)]),
                part("C95", vec![p("1", m_net, 210, -30), p("2", G, 230, 20)]),
                part("X", vec![p("1", RF, 100, -30), p("2", G, 100, 30)]),
                part("Y", vec![p("1", RF, 250, -20)]),
            ],
            stack,
        }
    }
    /// The base copper every case shares: the supply trace and the
    /// grounds' own vias for L3-side parts and U30.9, X.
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
    fn sense_kelvin(r: &mut Routed, net: &str) {
        // U30.1 -> U32.3 by its own trace, C95.1 beside it
        r.segments.push(seg(net, Layer::F, (200, 0), (200, -30)));
        r.segments.push(seg(net, Layer::F, (200, -30), (210, -30)));
    }
    fn ground_kelvin(r: &mut Routed) {
        // U30.9 -> U32.1 on F.Cu, no via of its own; C95.2 to U32.1
        r.segments.push(seg(G, Layer::F, (200, 50), (200, 40)));
        r.segments.push(seg(G, Layer::F, (200, 40), (230, 40)));
        r.segments.push(seg(G, Layer::F, (230, 40), (230, 30)));
        r.segments.push(seg(G, Layer::F, (230, 30), (230, 20)));
    }
    pub fn cases() -> Vec<(&'static str, &'static str, Routed)> {
        let mut out = Vec::new();
        let mut a = base();
        sense_kelvin(&mut a, RF);
        ground_kelvin(&mut a);
        out.push(("a-tapped", RF, a.clone()));
        // (b)/(d): U32.3 joins the supply trace mid-track, 10 mm upstream;
        // its ground has its own via
        let mut b = base();
        b.segments.push(seg(RF, Layer::F, (100, 0), (200, -30)));
        b.segments.push(seg(RF, Layer::F, (200, -30), (210, -30)));
        b.segments.push(seg(G, Layer::F, (230, 30), (240, 30)));
        b.vias.push(via(G, (240, 30)));
        b.segments.push(seg(G, Layer::F, (230, 30), (230, 20)));
        out.push(("b-far-mid-track", RF, b));
        // (c): the sense pin on VDD_3V3 (the copper as (a))
        let mut c = base();
        sense_kelvin(&mut c, "VDD_3V3");
        ground_kelvin(&mut c);
        out.push(("c-wrong-net", "VDD_3V3", c));
        // (e): the sense branch also feeds X.1 (X's own branch removed)
        let mut e = a.clone();
        e.segments.retain(|s| !(s.net == RF && s.start == (10 * MM, -3 * MM)));
        e.segments.push(seg(RF, Layer::F, (200, -30), (100, -30)));
        out.push(("e-sense-feeds-load", RF, e));
        // (f): U32's ground piece also reaches U30.19
        let mut f = a.clone();
        f.segments.push(seg(G, Layer::F, (230, 40), (220, 50)));
        out.push(("f-ground-two-pads", RF, f));
        // (h): the sense branch dips to B.Cu and back (no RF plane): tapped
        let mut h = base();
        h.segments.push(seg(RF, Layer::F, (200, 0), (200, -10)));
        h.vias.push(via(RF, (200, -10)));
        h.segments.push(seg(RF, Layer::B, (200, -10), (185, -25)));
        h.vias.push(via(RF, (185, -25)));
        h.segments.push(seg(RF, Layer::F, (185, -25), (200, -30)));
        h.segments.push(seg(RF, Layer::F, (200, -30), (210, -30)));
        ground_kelvin(&mut h);
        out.push(("h-tap-via-bcu", RF, h));
        // (i): (a), but U32's ground also takes its own via
        let mut i = a.clone();
        i.segments.push(seg(G, Layer::F, (230, 30), (240, 30)));
        i.vias.push(via(G, (240, 30)));
        out.push(("i-ground-own-via", RF, i));
        // (k): the sense trace lands 1 mm short of U30.1, on the supply trace
        let mut k = base();
        k.segments.push(seg(RF, Layer::F, (190, 0), (200, -30)));
        k.segments.push(seg(RF, Layer::F, (200, -30), (210, -30)));
        ground_kelvin(&mut k);
        out.push(("k-joins-at-pad-edge", RF, k));
        // (l): the tap 83 mm long (far, but Kelvin)
        let mut l = base();
        for (u, v) in [((200, 0), (200, -10)), ((200, -10), (1030, -10)), ((1030, -10), (1030, -30)), ((1030, -30), (210, -30)), ((210, -30), (200, -30))] {
            l.segments.push(seg(RF, Layer::F, u, v));
        }
        ground_kelvin(&mut l);
        out.push(("l-long-kelvin", RF, l));
        // (m): (a), and a load Y fed by a track crossing the sense trace
        // mid-body (no end of either inside the other)
        let mut m = a.clone();
        m.segments.push(seg(RF, Layer::F, (150, 0), (250, -20)));
        out.push(("m-crossing-mid-body", RF, m));
        // (n): (a) on a board whose GND is also poured on F.Cu
        let mut n = a.clone();
        n.zones.push((G.into(), "F.Cu".into()));
        out.push(("n-ground-poured-fcu", RF, n));
        // (p): (a), and a GND via in U32.1's pad with no track of its own
        let mut q = a.clone();
        q.vias.push(via(G, (230, 30)));
        out.push(("p-ground-via-in-pad", RF, q));
        out
    }
}

#[test]
fn probe_4416_planted() {
    let Ok(spec_path) = std::env::var("TAP_SPEC") else { return };
    let spec: Specification = serde_json::from_str(&std::fs::read_to_string(&spec_path).unwrap()).unwrap();
    let stack = Stack::of(&spec).unwrap();
    for (name, m_net, r) in planted::cases() {
        let b = planted::board(stack.clone(), m_net);
        let rail = judge(&b, &r, "U32", "3", "U30", "1", "C95");
        let gnd = judge(&b, &r, "U32", "1", "U30", "9", "C95");
        println!("PLANT {name}: rail {rail} | ground {gnd}");
    }
}
