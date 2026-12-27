//! A bound monitor's sense branch on the routed board, and the pour keep-out
//! around it (`AET-WO-4423` A3, ruled 2026-12-17T02:55Z).
//!
//! **The branch.** Each [`crate::route::Sense`] side is laid as its own
//! branch from the monitor's pin through its bypass's pad on the net to the
//! part's pad (A4b). Read back from the board, it is the copper of that net
//! reached from the monitor's pin and the bypass's pad: every track with an
//! end in either pad, then every track or via of the net that shares an end
//! with one already reached, an end inside any other pad going no further.
//! Copper that so reaches none of the part's pads is no branch: the board
//! was not laid for that binding (an emitted one always is, or the emit is
//! refused, A4b F32), so it has no keep-out, and `tap.rs` refuses the
//! binding by name.
//!
//! **The keep-out.** No fill of any net may stand within the board's
//! clearance of the branch: a rule area forbidding copper pour, on each layer
//! the branch has copper on (a via or a drilled own pad is on both), over the
//! branch's tracks, vias and its two own pads grown by `clearance_nm`, less
//! the part's pad grown by the same clearance. So the fill keeps the
//! clearance to the branch, as it does to another net's copper, and always
//! reaches the part's pad, where the tap is. Two drilled own pads with no
//! track between them on a layer make two areas there, which is refused by
//! name ([`areas`]).
//!
//! The emitter writes these areas, each named for its monitor pin
//! ([`Area::name`]), and the reader holds the board's to them exactly
//! ([`areas`]); the pour estimate counts them as no copper ([`rects`]).

use std::collections::BTreeMap;

use crate::pcb::Rect;
use crate::route::{Board, Layer, Pad, Routed, region};

/// One branch's copper on the board: indices into `routed.segments` and
/// `routed.vias`, and its own pads (the monitor's pin, the bypass's pad) and
/// the part's pads it may end in, each a box and whether it is drilled (on
/// every layer) or front copper.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Branch {
    pub monitor: String,
    pub pin: String,
    pub net: String,
    pub segments: Vec<usize>,
    pub vias: Vec<usize>,
    pub own: Vec<(Rect, bool)>,
    pub taps: Vec<(Rect, bool)>,
}

/// What a sense keep-out forbids, by KiCad's five kinds: copper pour alone.
pub const FORBIDS: [(&str, bool); 5] = [
    ("tracks", false),
    ("vias", false),
    ("pads", false),
    ("copperpour", true),
    ("footprints", false),
];

/// One keep-out: the branch it guards (`monitor`, `pin`), its layer and its
/// region as canonical strips ([`region::strips`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Area {
    pub monitor: String,
    pub pin: String,
    pub layer: Layer,
    pub region: Vec<Rect>,
}

impl Area {
    /// The zone's name on the board, `sense U32.1`: the monitor pin whose
    /// branch it guards, which a reader of the board alone can name.
    pub fn name(&self) -> String {
        format!("sense {}.{}", self.monitor, self.pin)
    }
}

fn inside(r: Rect, q: (i64, i64)) -> bool {
    r.contains(Rect::point(q.0, q.1))
}

/// Each sense side's branch, in the stack's order; a side whose monitor pin
/// has no pad on a net, or whose copper reaches none of the part's pads, is
/// skipped.
pub fn branches(board: &Board, routed: &Routed) -> Vec<Branch> {
    let pads: Vec<Rect> = board
        .parts
        .iter()
        .flat_map(|p| &p.pads)
        .map(|p| p.rect)
        .collect();
    let mut out = Vec::new();
    for s in &board.stack.senses {
        let Some(m) =
            crate::tap::pads_of(board, &s.monitor).find(|p| p.number == s.pin && p.net.is_some())
        else {
            continue;
        };
        let net = m.net.clone().unwrap_or_default();
        let on = |p: &Pad| p.net.as_deref() == Some(net.as_str());
        let held = |p: &Pad| (p.rect, p.drill_nm.is_some());
        let mut own = vec![held(m)];
        own.extend(
            crate::tap::pads_of(board, &s.bypass)
                .find(|p| on(p))
                .map(held),
        );
        let taps: Vec<(Rect, bool)> = s
            .at
            .iter()
            .filter_map(|n| crate::tap::pads_of(board, &s.part).find(|p| p.number == *n && on(p)))
            .map(held)
            .collect();
        // the net's track ends by (layer, point), and its vias by point
        let mut ends: BTreeMap<(Layer, (i64, i64)), Vec<usize>> = BTreeMap::new();
        for (i, t) in routed.segments.iter().enumerate() {
            if t.net == net {
                ends.entry((t.layer, t.start)).or_default().push(i);
                ends.entry((t.layer, t.end)).or_default().push(i);
            }
        }
        let vias: BTreeMap<(i64, i64), usize> = routed
            .vias
            .iter()
            .enumerate()
            .filter(|(_, v)| v.net == net)
            .map(|(i, v)| (v.at, i))
            .collect();
        let mut b = Branch {
            monitor: s.monitor.clone(),
            pin: s.pin.clone(),
            net: net.clone(),
            own,
            taps,
            ..Branch::default()
        };
        let mut seen = vec![false; routed.segments.len()];
        let mut todo: Vec<(Layer, (i64, i64))> = Vec::new();
        let reach = |i: usize, seen: &mut Vec<bool>, todo: &mut Vec<_>| {
            if !seen[i] {
                seen[i] = true;
                let t = &routed.segments[i];
                for q in [t.start, t.end] {
                    if !pads.iter().any(|&r| inside(r, q)) {
                        todo.push((t.layer, q));
                    }
                }
            }
        };
        // a track seeds where it ends in an own pad on its layer
        for (i, t) in routed.segments.iter().enumerate() {
            let meets = |&(r, drilled): &(Rect, bool)| {
                (drilled || t.layer == Layer::F) && (inside(r, t.start) || inside(r, t.end))
            };
            if t.net == net && b.own.iter().any(meets) {
                reach(i, &mut seen, &mut todo);
            }
        }
        let mut via_seen = vec![false; routed.vias.len()];
        while let Some((layer, q)) = todo.pop() {
            for &i in ends.get(&(layer, q)).into_iter().flatten() {
                reach(i, &mut seen, &mut todo);
            }
            if let Some(&v) = vias.get(&q)
                && !via_seen[v]
            {
                via_seen[v] = true;
                for l in [Layer::F, Layer::B] {
                    for &i in ends.get(&(l, q)).into_iter().flatten() {
                        reach(i, &mut seen, &mut todo);
                    }
                }
            }
        }
        b.segments = (0..seen.len()).filter(|&i| seen[i]).collect();
        b.vias = (0..via_seen.len()).filter(|&i| via_seen[i]).collect();
        let ends_at_p = b.segments.iter().any(|&i| {
            let t = &routed.segments[i];
            b.taps.iter().any(|&(r, drilled)| {
                (drilled || t.layer == Layer::F) && (inside(r, t.start) || inside(r, t.end))
            })
        });
        if ends_at_p {
            out.push(b);
        }
    }
    out
}

/// The branch whose keep-out a via at `at`, `r` across its half, stands in:
/// its square, on every layer the keep-outs are drawn on (`AET-WO-4427` (a),
/// the independent review's B1). The judge refuses such a stitch by it, and
/// the finder keeps clear of it by it: one test, so the two cannot differ.
pub fn stands_in(
    keep_outs: &[(Branch, Layer, Vec<Rect>)],
    at: (i64, i64),
    r: i64,
) -> Option<&Branch> {
    let square = Rect::point(at.0, at.1).grow(r);
    keep_outs
        .iter()
        .find(|(_, _, boxes)| boxes.iter().any(|k| k.overlaps(square)))
        .map(|(b, ..)| b)
}

/// `r` less `cut`: at most four boxes, none meeting `cut`'s interior.
pub(crate) fn minus(r: Rect, cut: Rect) -> Vec<Rect> {
    if !r.overlaps(cut) {
        return vec![r];
    }
    let mut out = Vec::new();
    let mut push = |x: Rect| {
        if x.x0 < x.x1 && x.y0 < x.y1 {
            out.push(x);
        }
    };
    push(Rect { y1: cut.y0, ..r });
    push(Rect { y0: cut.y1, ..r });
    let (y0, y1) = (r.y0.max(cut.y0), r.y1.min(cut.y1));
    push(Rect {
        x1: cut.x0,
        y0,
        y1,
        ..r
    });
    push(Rect {
        x0: cut.x1,
        y0,
        y1,
        ..r
    });
    out
}

/// Each branch's keep-out as boxes, by layer: the boxes' union is the area,
/// before it is drawn as one polygon. A branch with no track has none.
pub fn rects(board: &Board, routed: &Routed) -> Vec<(Branch, Layer, Vec<Rect>)> {
    let c = board.stack.clearance_nm;
    let o = board.outline;
    let mut out = Vec::new();
    for b in branches(board, routed) {
        if b.segments.is_empty() {
            continue;
        }
        let via_r = board.stack.rule(&b.net).via_nm / 2;
        for layer in [Layer::F, Layer::B] {
            let mut boxes: Vec<Rect> = Vec::new();
            for &i in &b.segments {
                let t = &routed.segments[i];
                if t.layer == layer {
                    boxes.push(
                        Rect {
                            x0: t.start.0.min(t.end.0),
                            y0: t.start.1.min(t.end.1),
                            x1: t.start.0.max(t.end.0),
                            y1: t.start.1.max(t.end.1),
                        }
                        .grow(t.width_nm / 2 + c),
                    );
                }
            }
            for &v in &b.vias {
                let at = routed.vias[v].at;
                boxes.push(Rect::point(at.0, at.1).grow(via_r + c));
            }
            // its own pads there: a drilled one is the branch's copper on
            // every layer
            let here = |&(_, drilled): &(Rect, bool)| drilled || layer == Layer::F;
            let drilled = b.own.iter().any(|&(_, d)| d);
            // only where the branch has copper
            if boxes.is_empty() && !drilled {
                continue;
            }
            boxes.extend(b.own.iter().filter(|p| here(p)).map(|(r, _)| r.grow(c)));
            let mut cut: Vec<Rect> = boxes
                .into_iter()
                .map(|r| Rect {
                    x0: r.x0.max(o.x0),
                    y0: r.y0.max(o.y0),
                    x1: r.x1.min(o.x1),
                    y1: r.y1.min(o.y1),
                })
                .collect();
            for (t, _) in b.taps.iter().filter(|p| here(p)) {
                cut = cut.into_iter().flat_map(|r| minus(r, t.grow(c))).collect();
            }
            out.push((b.clone(), layer, cut));
        }
    }
    out
}

/// Each branch's keep-out on each layer, as one polygon's canonical strips;
/// refused by name when the union is not one polygon the reader can read.
pub fn areas(board: &Board, routed: &Routed) -> Result<Vec<Area>, String> {
    rects(board, routed)
        .into_iter()
        .map(|(b, layer, boxes)| {
            let region = region::boundary(&boxes)
                .filter(|p| p.len() <= crate::route::MAX_ZONE_POINTS)
                .and_then(|p| region::strips(&p))
                .ok_or_else(|| {
                    format!(
                        "the sense keep-out of {}.{} on {} is not one polygon of at most {} points",
                        b.monitor,
                        b.pin,
                        layer.name(),
                        crate::route::MAX_ZONE_POINTS
                    )
                })?;
            Ok(Area {
                monitor: b.monitor,
                pin: b.pin,
                layer,
                region,
            })
        })
        .collect()
}
