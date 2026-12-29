//! The router's own judgement of a routed board, exact: coupled pairs, clearance and connectivity (split from `route.rs`, roadmap §6; `AET-WO-1325`).

use super::*;

/// One straight piece of a conductor's path: its layer, from, to.
type Run = (Layer, (i64, i64), (i64, i64));

/// One conductor's copper as one path from pad to pad: its segments in
/// order, each as (layer, from, to), and its vias. Refused when the copper
/// branches, or does not run from one of the net's two pads to the other.
fn conductor(board: &Board, routed: &Routed, net: &str) -> Result<(Vec<Run>, usize), String> {
    let pads: Vec<&Pad> = board
        .parts
        .iter()
        .flat_map(|p| &p.pads)
        .filter(|p| p.net.as_deref() == Some(net))
        .collect();
    let [first, last] = pads[..] else {
        return Err(format!("`{net}` has {} pads, not two", pads.len()));
    };
    let mut first = first;
    let mut last = last;
    if yx(last) < yx(first) {
        std::mem::swap(&mut first, &mut last);
    }
    let mut left: Vec<&Segment> = routed.segments.iter().filter(|s| s.net == net).collect();
    let vias: BTreeSet<(i64, i64)> = routed
        .vias
        .iter()
        .filter(|v| v.net == net)
        .map(|v| v.at)
        .collect();
    let starts: Vec<usize> = (0..left.len())
        .filter(|&i| {
            let s = left[i];
            s.layer == Layer::F
                && [s.start, s.end]
                    .iter()
                    .any(|&e| first.reach().contains(Rect::point(e.0, e.1)))
        })
        .collect();
    let mut out = Vec::new();
    let (mut layer, mut at) = match starts.as_slice() {
        [] => return Err(format!("`{net}`: no track leaves its first pad")),
        _ => {
            // The track whose end in the pad is the path's start: the one the
            // rest of the path does not continue through.
            let s = left[starts[0]];
            let inside = |e: (i64, i64)| first.reach().contains(Rect::point(e.0, e.1));
            (
                s.layer,
                if inside(s.start) && !inside(s.end) {
                    s.start
                } else if inside(s.end) && !inside(s.start) {
                    s.end
                } else {
                    s.start
                },
            )
        }
    };
    // Walk: the next track on this layer from here, or a via to the other.
    let mut used_vias = 0;
    while !left.is_empty() {
        let here: Vec<usize> = (0..left.len())
            .filter(|&i| left[i].layer == layer && (left[i].start == at || left[i].end == at))
            .collect();
        match here.as_slice() {
            [i] => {
                let s = left.remove(*i);
                let to = if s.start == at { s.end } else { s.start };
                out.push((layer, at, to));
                at = to;
            }
            [] if vias.contains(&at) => {
                layer = layer.other();
                used_vias += 1;
                if !(0..left.len())
                    .any(|i| left[i].layer == layer && (left[i].start == at || left[i].end == at))
                {
                    return Err(format!("`{net}`: its via at {at:?} leads nowhere"));
                }
            }
            [] => {
                return Err(format!(
                    "`{net}`: its copper is not one path (it stops at {at:?})"
                ));
            }
            _ => return Err(format!("`{net}`: its copper branches at {at:?}")),
        }
    }
    // Copper that runs back over itself would count its length twice and
    // hide a length difference (adversarial pass A2): no two pieces of one
    // conductor on one layer share more than a point.
    for (i, &(la, a0, a1)) in out.iter().enumerate() {
        for &(lb, b0, b1) in &out[i + 1..] {
            let (ra, rb) = (span(a0, a1), span(b0, b1));
            let shared = Rect {
                x0: ra.x0.max(rb.x0),
                y0: ra.y0.max(rb.y0),
                x1: ra.x1.min(rb.x1),
                y1: ra.y1.min(rb.y1),
            };
            if la == lb
                && shared.x0 <= shared.x1
                && shared.y0 <= shared.y1
                && shared != Rect::point(shared.x0, shared.y0)
            {
                return Err(format!(
                    "`{net}`: its copper runs over itself from {:?} to {:?}",
                    (shared.x0, shared.y0),
                    (shared.x1, shared.y1)
                ));
            }
        }
    }
    if !last.reach().contains(Rect::point(at.0, at.1)) || layer != Layer::F {
        return Err(format!(
            "`{net}`: its path ends at {at:?}, not in its second pad"
        ));
    }
    if used_vias != vias.len() {
        return Err(format!("`{net}`: a via of it is not on its path"));
    }
    Ok((out, vias.len()))
}

/// The arc-length intervals of `a`'s path that run beside a segment of `b`
/// on the same layer, parallel at exactly `spacing` centre to centre, and
/// the side `b` stands on (+1 right of travel, −1 left), each interval's own.
fn beside(a: &[Run], b: &[Run], spacing: i64) -> Vec<(i64, i64, i64)> {
    let mut out = Vec::new();
    let mut s0 = 0;
    for &(la, p, q) in a {
        let len = (q.0 - p.0).abs() + (q.1 - p.1).abs();
        let horizontal = p.1 == q.1;
        let dir = if horizontal {
            (q.0 - p.0).signum()
        } else {
            (q.1 - p.1).signum()
        };
        for &(lb, u, v) in b {
            if lb != la || (u.1 == v.1) != horizontal || len == 0 {
                continue;
            }
            // Offset across, and the overlap along, in a's frame.
            let (off, lo, hi, base) = if horizontal {
                (u.1 - p.1, u.0.min(v.0), u.0.max(v.0), p.0)
            } else {
                (u.0 - p.0, u.1.min(v.1), u.1.max(v.1), p.1)
            };
            if off.abs() != spacing {
                continue;
            }
            let (t0, t1) = ((lo - base) * dir, (hi - base) * dir);
            let (t0, t1) = (t0.min(t1).max(0), t0.max(t1).min(len));
            if t0 < t1 {
                // Right of travel, Y down: +x has +y on its right; +y has −x.
                let side = if horizontal {
                    off.signum() * dir
                } else {
                    -off.signum() * dir
                };
                out.push((s0 + t0, s0 + t1, side));
            }
        }
        s0 += len;
    }
    out.sort();
    out
}

/// The coupled stretch of a path, given what runs beside it: one interval
/// once each outer corner's `2·spacing` is bridged (where the partner turns
/// `spacing` inside it), or the place it breaks.
fn coupled(
    path: &[Run],
    mut runs: Vec<(i64, i64, i64)>,
    spacing: i64,
) -> Result<(i64, i64), String> {
    let sides: BTreeSet<i64> = runs.iter().map(|r| r.2).collect();
    if sides.len() > 1 {
        return Err("its conductors change sides".to_owned());
    }
    // Each vertex's arc position, for the corner bridge.
    let mut corners = BTreeSet::new();
    let mut s = 0;
    for w in path.windows(2) {
        s += (w[0].2.0 - w[0].1.0).abs() + (w[0].2.1 - w[0].1.1).abs();
        let turns = (w[0].1.1 == w[0].2.1) != (w[1].1.1 == w[1].2.1);
        if turns && w[0].0 == w[1].0 {
            corners.insert(s);
        }
    }
    runs.sort();
    let Some(&(first, mut end, _)) = runs.first() else {
        return Err("no stretch runs coupled".to_owned());
    };
    for &(a, b, _) in &runs[1..] {
        let bridged = a == end + 2 * spacing && corners.contains(&(end + spacing));
        if a > end && !bridged {
            let at = point_at(path, end);
            return Err(format!(
                "the coupled run breaks at {at:?}: the gap is not the pair's there"
            ));
        }
        end = end.max(b);
    }
    Ok((first, end))
}

/// The point at arc length `t` along `path`.
fn point_at(path: &[Run], mut t: i64) -> (i64, i64) {
    for &(_, p, q) in path {
        let len = (q.0 - p.0).abs() + (q.1 - p.1).abs();
        if t <= len {
            return (
                p.0 + (q.0 - p.0).signum() * t,
                p.1 + (q.1 - p.1).signum() * t,
            );
        }
        t -= len;
    }
    path.last().map_or((0, 0), |s| s.2)
}

/// Judges every declared pair on the board's copper alone (§1.3): each
/// conductor one path from its pad to its other pad; both on the same
/// layers with the same number of vias; one coupled run each, its gap exactly
/// the declared one, bridged only at a corner; at most [`PAIR_BREAKOUT_NM`]
/// uncoupled at either end; and a length difference within
/// [`PAIR_SKEW_NM`]. The board's labels are trusted only once
/// [`check`] and [`connectivity`] have passed, as every caller runs them.
pub fn pairs(board: &Board, routed: &Routed) -> Result<Vec<PairReport>, String> {
    let mut out = Vec::new();
    for pair in &board.stack.pairs {
        let name = &pair.name;
        let fail = |why: String| format!("pair `{name}`: {why}");
        let (pos, vp) = conductor(board, routed, &pair.nets[0]).map_err(fail)?;
        let (neg, vn) = conductor(board, routed, &pair.nets[1]).map_err(fail)?;
        let spacing = pair.gap_nm + pair.width_nm;
        let length = |p: &[Run]| {
            p.iter()
                .map(|s| (s.2.0 - s.1.0).abs() + (s.2.1 - s.1.1).abs())
                .sum::<i64>()
        };
        let layers = |p: &[Run]| p.iter().map(|s| s.0.name()).collect::<BTreeSet<_>>();
        let (lp, ln) = (length(&pos), length(&neg));
        if layers(&pos) != layers(&neg) {
            return Err(fail(format!(
                "its conductors run on {:?} and {:?}",
                layers(&pos),
                layers(&neg)
            )));
        }
        if vp != vn {
            return Err(fail(format!(
                "`{}` has {vp} vias and `{}` has {vn}",
                pair.nets[0], pair.nets[1]
            )));
        }
        let (a0, a1) = coupled(&pos, beside(&pos, &neg, spacing), spacing)
            .map_err(|e| fail(format!("`{}`: {e}", pair.nets[0])))?;
        let (b0, b1) = coupled(&neg, beside(&neg, &pos, spacing), spacing)
            .map_err(|e| fail(format!("`{}`: {e}", pair.nets[1])))?;
        let uncoupled = [[a0, lp - a1], [b0, ln - b1]];
        if let Some(u) = uncoupled.iter().flatten().find(|&&u| u > PAIR_BREAKOUT_NM) {
            return Err(fail(format!(
                "a conductor runs {u} nm uncoupled at an end; at most {PAIR_BREAKOUT_NM} nm is allowed"
            )));
        }
        if (lp - ln).abs() > PAIR_SKEW_NM {
            return Err(fail(format!(
                "its conductors are {lp} and {ln} nm long, {} nm apart; at most {PAIR_SKEW_NM} nm is allowed",
                (lp - ln).abs()
            )));
        }
        out.push(PairReport {
            name: name.clone(),
            nets: pair.nets.clone(),
            gap_nm: pair.gap_nm,
            length_nm: [lp, ln],
            vias: [vp, vn],
            uncoupled_nm: uncoupled,
            layers: layers(&pos).into_iter().collect(),
        });
    }
    Ok(out)
}

// ---- the router's own judgement, exact ----

/// One copper item: what it is, its shape, net and layers.
pub(super) struct Item<'a> {
    what: String,
    kind: Copper<'a>,
    net: Option<&'a str>,
    shape: Shape,
    layers: [bool; 2],
}

/// What kind of copper an [`Item`] is, never read from its text, which for
/// a pad starts with its part's reference (`via1`, review 2, A16).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Copper<'a> {
    /// A pad of the part with this reference.
    Pad(&'a str),
    Thermal,
    Track,
    Via,
}

fn items<'a>(board: &'a Board, routed: &'a Routed) -> Vec<Item<'a>> {
    let mut out = Vec::new();
    for part in &board.parts {
        for pad in &part.pads {
            out.push(Item {
                what: format!("{} pad {}", part.reference, pad.number),
                kind: Copper::Pad(&part.reference),
                net: pad.net.as_deref(),
                shape: copper(pad),
                layers: [true, pad.drill_nm.is_some()],
            });
        }
    }
    for a in &routed.arrays {
        for &at in &a.at {
            out.push(Item {
                what: format!("thermal via {at:?} under {} pad {}", a.reference, a.pad),
                kind: Copper::Thermal,
                net: Some(&a.net),
                shape: Shape {
                    rect: Rect::point(at.0, at.1),
                    r: a.via_nm / 2,
                },
                layers: [true, true],
            });
        }
    }
    for s in &routed.segments {
        out.push(Item {
            what: format!("track {:?} {:?}-{:?}", s.layer, s.start, s.end),
            kind: Copper::Track,
            net: Some(&s.net),
            shape: Shape {
                rect: span(s.start, s.end),
                r: s.width_nm / 2,
            },
            layers: [s.layer == Layer::F, s.layer == Layer::B],
        });
    }
    for v in &routed.vias {
        out.push(Item {
            what: format!("via {:?}", v.at),
            kind: Copper::Via,
            net: Some(&v.net),
            shape: Shape {
                rect: Rect::point(v.at.0, v.at.1),
                r: board.rule(&v.net).via_nm / 2,
            },
            layers: [true, true],
        });
    }
    out
}

/// No copper a keepout forbids is inside it (`AET-WO-4300d2` D2 (a),
/// `RUL-03`): a track on its layer, a via or thermal via, another part's pad
/// on its layer, or a fill on its layer. Copper that touches its edge is not
/// inside it.
pub(super) fn keepouts(board: &Board, routed: &Routed, all: &[Item<'_>]) -> Result<(), String> {
    // `AET-WO-1325`: a declared envelope's areas. A via is drilled through
    // every layer, so it meets an area on any; a hole's area admits its own
    // pad only. A fill may share the layer: KiCad's refill keeps it out, and
    // the DRC gate judges the filled board.
    for e in envelope_areas(board.outline, &board.stack) {
        let own = e.name.strip_prefix("envelope ").filter(|_| !e.pads);
        for item in all {
            let on = e.routed_layer().is_some_and(|l| item.layers[l.index()]);
            let forbidden = match item.kind {
                Copper::Track => on,
                Copper::Via | Copper::Thermal => true,
                Copper::Pad(owner) => on && own != Some(owner),
            };
            if forbidden && item.shape.enters(e.rect) {
                return Err(format!(
                    "{} is inside the {} on {}",
                    item.what, e.name, e.layer
                ));
            }
        }
        // no other part's courtyard reaches into it
        for part in board
            .parts
            .iter()
            .filter(|p| own != Some(p.reference.as_str()))
        {
            let yard = part
                .courtyard
                .iter()
                .map(|&(a, b)| span(a, b))
                .reduce(|a, b| a.union(b));
            if yard.is_some_and(|y| y.overlaps(e.rect)) {
                return Err(format!(
                    "{}'s courtyard reaches into the {}",
                    part.reference, e.name
                ));
            }
        }
    }
    for part in &board.parts {
        for k in &part.keepouts {
            let l = k.layer.index();
            for item in all.iter().filter(|i| i.layers[l]) {
                let forbidden = match item.kind {
                    Copper::Track => k.tracks,
                    Copper::Via | Copper::Thermal => k.vias,
                    Copper::Pad(owner) => k.pads && owner != part.reference,
                };
                if forbidden && item.shape.enters(k.rect) {
                    return Err(format!(
                        "{} is inside {}'s keepout on {:?}",
                        item.what, part.reference, k.layer
                    ));
                }
            }
            let name = k.layer.name();
            // A fill covers its region, so it meets a keepout that reaches
            // inside it (`AET-WO-4411`: a radio module's lies off the board's
            // edge; `AET-WO-4415` f: a region is part of the board). A thermal
            // pour (`AET-WO-4300k` (a)) may share the layer: KiCad's refill
            // keeps it out of the keepout, the DRC gate judges the filled
            // board, and `pour` counts the keepout as no copper.
            if k.fill
                && routed.zones.iter().any(|z| {
                    z.layer == name
                        && !board.stack.is_pour(&z.net, &z.layer)
                        && z.region.iter().any(|r| k.rect.overlaps(*r))
                })
            {
                return Err(format!(
                    "a fill on {name} would meet {}'s keepout",
                    part.reference
                ));
            }
        }
        for k in &part.inner_keepouts {
            for item in all
                .iter()
                .filter(|i| matches!(i.kind, Copper::Via | Copper::Thermal))
            {
                if k.vias && item.shape.enters(k.rect) {
                    return Err(format!(
                        "{} is inside {}'s keepout on {}",
                        item.what, part.reference, k.layer
                    ));
                }
            }
            if k.fill
                && routed
                    .zones
                    .iter()
                    .any(|z| z.layer == k.layer && z.region.iter().any(|r| k.rect.overlaps(*r)))
            {
                return Err(format!(
                    "a fill on {} would meet {}'s keepout",
                    k.layer, part.reference
                ));
            }
        }
    }
    Ok(())
}

/// Every pair of copper items on a shared layer, of different nets (a pad
/// with no net differs from everything), keeps the declared clearance; every
/// track and via keeps [`EDGE_NM`] from the edge; holes keep
/// [`HOLE_GAP_NM`]; tracks run along an axis; no via touches a pad of any
/// net, and no via's copper is in a part's courtyard, but inside that part's
/// own ring interior (`AET-WO-1307` K1).
/// The pairs [`check`] judges: every two copper items, and every two
/// drilled holes (`AET-WO-1324` Q4).
pub(super) fn judge_work(board: &Board, routed: &Routed) -> u64 {
    let pairs = |n: usize| (n as u64) * (n as u64).saturating_sub(1) / 2;
    let holes = routed.vias.len()
        + routed.arrays.iter().map(|a| a.at.len()).sum::<usize>()
        + board
            .parts
            .iter()
            .flat_map(|p| &p.pads)
            .filter(|p| p.drill_nm.is_some())
            .count();
    pairs(items(board, routed).len()) + pairs(holes)
}

pub fn check(board: &Board, routed: &Routed) -> Result<(), String> {
    let all = items(board, routed);
    keepouts(board, routed, &all)?;
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            let shared = (a.layers[0] && b.layers[0]) || (a.layers[1] && b.layers[1]);
            let same = a.net.is_some() && a.net == b.net;
            if shared && !same && !a.shape.clear(b.shape, board.s()) {
                return Err(format!(
                    "{} ({:?}) is within {} nm of {} ({:?})",
                    a.what,
                    a.net,
                    board.s(),
                    b.what,
                    b.net
                ));
            }
        }
    }
    let o = board.outline;
    let inner = o.grow(-EDGE_NM);
    // Every track, via and thermal via: chosen by its kind, never by its
    // text (`via1`, review 2, A16).
    for item in all.iter().filter(|i| !matches!(i.kind, Copper::Pad(_))) {
        if !inner.contains(item.shape.rect.grow(item.shape.r)) {
            return Err(format!("{} is within {EDGE_NM} nm of the edge", item.what));
        }
    }
    for s in &routed.segments {
        if s.start.0 != s.end.0 && s.start.1 != s.end.1 || s.start == s.end {
            return Err(format!(
                "track {:?}-{:?} is not along an axis",
                s.start, s.end
            ));
        }
    }
    // Every drilled hole, edge to edge: vias, thermal vias and through-hole
    // pads (`AET-WO-1309`).
    let holes: Vec<((i64, i64), i64)> = routed
        .vias
        .iter()
        .map(|v| (v.at, board.rule(&v.net).drill_nm))
        .chain(
            routed
                .arrays
                .iter()
                .flat_map(|a| a.at.iter().map(|&at| (at, a.drill_nm))),
        )
        .chain(
            board
                .parts
                .iter()
                .flat_map(|p| &p.pads)
                .filter_map(|p| Some((p.rect.centre(), p.drill_nm?))),
        )
        .collect();
    for (i, &(a, da)) in holes.iter().enumerate() {
        for &(b, db) in &holes[i + 1..] {
            let need = hole_pitch(da, db);
            if gap2(Rect::point(a.0, a.1), Rect::point(b.0, b.1)) < need * need {
                return Err(format!("holes at {a:?} and {b:?} are too close"));
            }
        }
    }
    // Each thermal array exactly as its declared rule places it, and none
    // other; each through-hole pad of a filled net with a declared join.
    // The gate writes each declared reference and pad into a KiCad rule
    // between single quotes: only a literal KiCad reads as written may be
    // named there (the `AET-WO-1308` A1 lesson).
    let literal = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'+' | b'.'))
    };
    let names = board.stack.joins.iter().map(|(r, _)| r).chain(
        board
            .stack
            .thermal
            .iter()
            .flat_map(|t| [&t.reference, &t.pad]),
    );
    for name in names {
        if !literal(name) {
            return Err(format!(
                "`{name}` is named in a gate rule, and is not a plain literal"
            ));
        }
    }
    let want = arrays(board)?;
    if routed.arrays != want {
        return Err(array_disagrees(&want, &routed.arrays));
    }
    for part in &board.parts {
        for pad in &part.pads {
            join_of(board, part, pad)?;
        }
    }
    // Every declared join is a part's on the board, with a through-hole pad
    // (`INV-06`; `AET-WO-1309` adversarial F9).
    for (reference, _) in &board.stack.joins {
        let has = board
            .parts
            .iter()
            .filter(|p| p.reference == *reference)
            .flat_map(|p| &p.pads)
            .any(|p| p.drill_nm.is_some());
        if !has {
            return Err(format!(
                "the specification declares a join for {reference}, and the board has no through-hole pad of {reference}"
            ));
        }
    }
    for part in &board.parts {
        for pad in &part.pads {
            if let Some(v) = routed
                .vias
                .iter()
                .find(|v| touches(pad, v.at, board.rule(&v.net).via_nm / 2))
            {
                return Err(format!(
                    "via {:?} ({}) touches {} pad {}",
                    v.at, v.net, part.reference, pad.number
                ));
            }
        }
        let hole = ring_interior(part);
        if let Some(v) = routed
            .vias
            .iter()
            .find(|v| in_courtyard(part, hole, v.at, board.rule(&v.net).via_nm / 2))
        {
            return Err(format!(
                "via {:?} ({}) is in {}'s courtyard",
                v.at, v.net, part.reference
            ));
        }
    }
    Ok(())
}

/// Why the board's thermal arrays are not the declared ones: the first pad
/// whose array differs, by count, drill, size or sites.
fn array_disagrees(want: &[Array], got: &[Array]) -> String {
    let key = |a: &Array| (a.reference.clone(), a.pad.clone());
    for g in got {
        let Some(w) = want.iter().find(|w| key(w) == key(g)) else {
            return format!(
                "{} pad {} carries {} thermal vias, and the specification declares no array there",
                g.reference,
                g.pad,
                g.at.len()
            );
        };
        let what = format!("{} pad {}'s thermal array", w.reference, w.pad);
        if g.at.len() != w.at.len() {
            return format!(
                "{what} has {} vias; the rule declares {}",
                g.at.len(),
                w.at.len()
            );
        }
        if (g.via_nm, g.drill_nm) != (w.via_nm, w.drill_nm) {
            return format!(
                "{what}: vias {}/{} nm; the rule declares {}/{} nm",
                g.via_nm, g.drill_nm, w.via_nm, w.drill_nm
            );
        }
        if let Some(at) = g.at.iter().find(|at| !w.at.contains(at)) {
            return format!("{what}: a via at {at:?} is not at a site the rule's pitch gives");
        }
        if g.net != w.net {
            return format!("{what} is on {}; its pad is on {}", g.net, w.net);
        }
    }
    let w = want
        .iter()
        .find(|w| !got.iter().any(|g| key(g) == key(w)))
        .map_or_else(String::new, |w| format!("{} pad {}", w.reference, w.pad));
    format!("{w} has no thermal array; the specification declares one")
}

/// Every routed net's copper is one piece, as KiCad joins it: a track's end
/// inside a pad's copper, a via, or another track of the net; a stitched
/// net's vias by its fill, judged by the area the fill is sure to cover: at 2
/// layers ground's B.Cu zone, cut by foreign B.Cu copper and vias; at 4 each
/// declared plane, cut by foreign vias. The zones are exactly the declared
/// ones: at 2 layers none or ground's on B.Cu, at 4 every plane and nothing
/// else. Every via is joined on at least two of the copper layers it
/// crosses: tracks on F.Cu and B.Cu, or its net's fill; but a stitch
/// (`AET-WO-4427` (a), below), joined on its plane alone here. Returns the
/// stitches, whose `F.Cu` joins KiCad's fill credits (`check drc`).
pub fn connectivity(board: &Board, routed: &Routed) -> Result<Vec<Via>, String> {
    connectivity_given(board, routed, None)
}

/// [`connectivity`], with the stitches `given` in place of the ones the board
/// derives: the finder judges its own candidates by it
/// ([`crate::pour::stitches`]), which the derivation would otherwise call.
pub(crate) fn connectivity_given(
    board: &Board,
    routed: &Routed,
    given: Option<&[Via]>,
) -> Result<Vec<Via>, String> {
    let grid = Grid::new(board.outline).ok_or("the board is too large")?;
    let all = items(board, routed);
    let mut parent: Vec<usize> = (0..all.len()).collect();
    fn find(p: &mut [usize], mut i: usize) -> usize {
        while p[i] != i {
            p[i] = p[p[i]];
            i = p[i];
        }
        i
    }
    let ends = |s: &Segment| [s.start, s.end];
    // Per via, which copper meets it: F.Cu, B.Cu, its net's zone or plane.
    let mut via_layers: BTreeMap<(i64, i64), [bool; 3]> = BTreeMap::new();
    let first_seg = all.len() - routed.segments.len() - routed.vias.len();
    let first_via = all.len() - routed.vias.len();
    // Items: every pad, then every thermal via, then tracks, then vias.
    let pads: Vec<&Pad> = board.parts.iter().flat_map(|p| &p.pads).collect();
    let pad_count = pads.len();
    // A track's end that joins nothing, reported after every other judgement.
    let mut dangling = None;
    for (si, s) in routed.segments.iter().enumerate() {
        let a = first_seg + si;
        // Each end must join its net's pad, via or track (`AET-WO-1307`
        // §5.2: a stub that joins nothing is an escape lie).
        let mut end_joined = [false; 2];
        for (j, b) in all.iter().enumerate() {
            if j == a || b.net != Some(s.net.as_str()) || !b.layers[s.layer.index()] {
                continue;
            }
            let mut joined = false;
            for (k, &e) in ends(s).iter().enumerate() {
                let here = if j < pad_count {
                    // A pad: the track ends inside its copper ([`Pad::reach`]).
                    pads[j].reach().contains(Rect::point(e.0, e.1))
                } else {
                    b.shape.holds(e)
                };
                end_joined[k] |= here;
                joined |= here;
            }
            joined = joined
                || (j >= first_seg && j < first_via && {
                    let o = &routed.segments[j - first_seg];
                    ends(o).iter().any(|&e| all[a].shape.holds(e))
                });
            if joined {
                let (ra, rb) = (find(&mut parent, a), find(&mut parent, j));
                parent[ra] = rb;
                if j >= first_via {
                    via_layers.entry(routed.vias[j - first_via].at).or_default()[s.layer.index()] =
                        true;
                }
            }
        }
        if let Some(k) = end_joined.iter().position(|j| !j)
            && dangling.is_none()
        {
            dangling = Some(format!(
                "{}: track {:?} {:?}-{:?} ends at {:?}, joined to nothing",
                s.net,
                s.layer,
                s.start,
                s.end,
                ends(s)[k]
            ));
        }
    }

    // Each thermal via is joined to the pad it is under; the fill must
    // join it too (below).
    let pad_item = |reference: &str, number: &str| {
        board
            .parts
            .iter()
            .flat_map(|p| p.pads.iter().map(move |pad| (p, pad)))
            .position(|(p, pad)| p.reference == reference && pad.number == number)
    };
    let mut k = pad_count;
    let mut thermal: Vec<(usize, &Array, (i64, i64))> = Vec::new();
    for a in &routed.arrays {
        let pad = pad_item(&a.reference, &a.pad).ok_or_else(|| {
            format!(
                "a thermal array under {} pad {}, which the board does not have",
                a.reference, a.pad
            )
        })?;
        for &at in &a.at {
            let (ra, rb) = (find(&mut parent, k), find(&mut parent, pad));
            parent[ra] = rb;
            thermal.push((k, a, at));
            k += 1;
        }
    }
    let mut thermal_joined = vec![false; thermal.len()];
    let stack = &board.stack;
    let mut declared: Vec<(String, String)> = if stack.has_planes() {
        stack
            .planes
            .iter()
            .map(|(l, n)| (n.clone(), l.clone()))
            .collect()
    } else {
        vec![(GROUND.to_owned(), "B.Cu".to_owned())]
    };
    // `AET-WO-4300k` (a): the thermal pours are declared zones too; a board
    // the router has not yet poured holds only the planes.
    let planes = declared.len();
    declared.extend(stack.pour_zones());
    // each zone once, by its net and layer (`AET-WO-4415` f: two regions of
    // one net on one layer are refused as a repeat)
    let keys: Vec<(String, String)> = routed
        .zones
        .iter()
        .map(|z| (z.net.clone(), z.layer.clone()))
        .collect();
    let mut zones = keys.clone();
    zones.sort();
    zones.dedup();
    if zones.len() != keys.len() || zones.iter().any(|z| !declared.contains(z)) {
        return Err(format!(
            "zones {keys:?}; the specification declares {declared:?}"
        ));
    }
    let poured = zones.iter().filter(|(n, l)| stack.is_pour(n, l)).count();
    if stack.has_planes() && zones.len() - poured != planes {
        return Err(format!(
            "planes {keys:?}; the specification declares {declared:?}"
        ));
    }
    // A thermal pour (`AET-WO-4300k` (a)) joins nothing a plane does not:
    // KiCad drops its islands, and it adds only its own net's copper, so it
    // is not flooded here.
    for z in routed
        .zones
        .iter()
        .filter(|z| !stack.is_pour(&z.net, &z.layer))
    {
        let (net, layer) = (&z.net, &z.layer);
        let b_cu = layer == "B.Cu";
        let core = zone_core(
            &grid,
            &z.region,
            board.s(),
            routed
                .segments
                .iter()
                .filter(|s| b_cu && s.layer == Layer::B && s.net != *net)
                .map(|s| Shape {
                    rect: span(s.start, s.end),
                    r: s.width_nm / 2,
                }),
            routed
                .vias
                .iter()
                .filter(|v| v.net != *net)
                .map(|v| Shape {
                    rect: Rect::point(v.at.0, v.at.1),
                    r: board.rule(&v.net).via_nm / 2,
                })
                // Fixed copper on every layer cuts every other net's fill.
                .chain(
                    thermal
                        .iter()
                        .filter(|(_, a, _)| a.net != *net)
                        .map(|&(_, a, at)| Shape {
                            rect: Rect::point(at.0, at.1),
                            r: a.via_nm / 2,
                        }),
                )
                .chain(
                    board
                        .parts
                        .iter()
                        .flat_map(|p| &p.pads)
                        .filter(|p| p.drill_nm.is_some() && p.net.as_deref() != Some(net.as_str()))
                        .map(|p| Shape { rect: p.rect, r: 0 }),
                ),
        );
        // The fill's anchors: this net's thermal vias and its through-hole
        // pads by their declared joins, each where it meets sure fill.
        let mut anchors: Vec<(usize, usize)> = Vec::new();
        for (t, &(item, a, at)) in thermal.iter().enumerate() {
            if a.net == *net {
                let node = nearest(&grid, at).ok_or("a thermal via is off the grid")?;
                anchors.push((item, node));
                thermal_joined[t] = true;
            }
        }
        let mut pi = 0;
        for part in &board.parts {
            for pad in &part.pads {
                if pad.net.as_deref() == Some(net.as_str())
                    && let Some(join) = join_of(board, part, pad)?
                {
                    let node = meets(&grid, &core, pad, join).ok_or_else(|| {
                        format!(
                            "{} pad {} meets the {layer} fill of {net} nowhere it is sure to be filled ({join:?})",
                            part.reference, pad.number
                        )
                    })?;
                    anchors.push((pi, node));
                }
                pi += 1;
            }
        }
        let stitched: Vec<usize> = (0..routed.vias.len())
            .filter(|&i| routed.vias[i].net == *net)
            .collect();
        let seeds: Vec<usize> = stitched
            .iter()
            .map(|&i| {
                let (x, y) = routed.vias[i].at;
                grid.nodes(Rect::point(x, y)).next().unwrap_or(usize::MAX)
            })
            .collect();
        if seeds.contains(&usize::MAX) {
            return Err(format!("a {net} via is off the grid"));
        }
        if !b_cu && stitched.is_empty() && anchors.is_empty() {
            return Err(format!(
                "the {layer} plane of {net} reaches no via: no pad draws from it"
            ));
        }
        let mut all_seeds = seeds.clone();
        all_seeds.extend(anchors.iter().map(|&(_, n)| n));
        // The judge's flood is not the router's work.
        let labels = components(&grid, &core, &all_seeds, &mut 0);
        let main = labels.first().copied().flatten();
        for (k, &(item, node)) in anchors.iter().enumerate() {
            let label = labels[stitched.len() + k];
            if label.is_none() || label != main {
                return Err(format!(
                    "the {layer} fill of {net} does not reach {} at {:?}",
                    all[item].what,
                    grid.at(node)
                ));
            }
            let root = stitched.first().map_or(anchors[0].0, |&i| first_via + i);
            let (ra, rb) = (find(&mut parent, item), find(&mut parent, root));
            parent[ra] = rb;
        }
        for (k, &i) in stitched.iter().enumerate() {
            if labels[k].is_none() || labels[k] != labels[0] {
                let fill = if b_cu {
                    "zone".to_owned()
                } else {
                    format!("{layer} plane of {net}")
                };
                return Err(format!(
                    "the {fill} does not reach via {:?}",
                    routed.vias[i].at
                ));
            }
            // Ground's zone is B.Cu copper: a B.Cu stub and the zone are one
            // layer, as before planes. A plane is a layer of its own.
            via_layers.entry(routed.vias[i].at).or_default()[if b_cu { 1 } else { 2 }] = true;
            let (ra, rb) = (
                find(&mut parent, first_via + i),
                find(&mut parent, first_via + stitched[0]),
            );
            parent[ra] = rb;
        }
    }
    if let Some(t) = thermal_joined.iter().position(|j| !j) {
        return Err(format!(
            "{} joins no fill of its net",
            all[thermal[t].0].what
        ));
    }
    // `AET-WO-4427` (a), ruled 2026-12-26T15:10Z: a via joined on one layer
    // is refused unless it is a stitch: on an `F.Cu` pour's net (any of
    // them, `AET-WO-4433` (3)), outside
    // every sense keep-out, joined on that net's plane and nothing else
    // here (a derived stitch touches no track, and the plane's flood has
    // reached it), and one of the stitches the board as read derives
    // ([`crate::pour::stitches`]). Its `F.Cu` join is not credited here:
    // KiCad's fill, as measured, credits it or refuses it.
    let met = |v: &Via| via_layers.get(&v.at).copied().unwrap_or_default();
    let ones: Vec<Via> = routed
        .vias
        .iter()
        .filter(|v| met(v).iter().filter(|&&b| b).count() < 2)
        .cloned()
        .collect();
    if let Some(first) = ones.first() {
        let keep_outs = crate::route::sense::rects(board, routed);
        // any `F.Cu` pour's net (`AET-WO-4433` (3))
        let pours: Vec<&str> = crate::pour::f_cu_pours(&board.stack).collect();
        let (false, true) = (
            pours.is_empty(),
            keep_outs.iter().any(|(_, l, _)| *l == Layer::F),
        ) else {
            return Err(format!(
                "via {:?} is not joined on two of the layers it crosses",
                first.at
            ));
        };
        let derived = match given {
            Some(g) => g.to_vec(),
            None => {
                let at: Vec<(i64, i64)> = ones.iter().map(|v| v.at).collect();
                crate::pour::stitches(board, routed, &at)
            }
        };
        for v in &ones {
            if !pours.contains(&v.net.as_str()) {
                let named: Vec<String> = pours.iter().map(|n| format!("`{n}`")).collect();
                let whose = if pours.len() == 1 {
                    "the F.Cu pour's net"
                } else {
                    "an F.Cu pour's net"
                };
                return Err(format!(
                    "via {:?} on `{}` is joined on one layer: only a stitch of {}, {whose}, may be",
                    v.at,
                    v.net,
                    named.join(" or ")
                ));
            }
            let r = board.stack.rule(&v.net).via_nm / 2;
            if let Some(b) = crate::route::sense::stands_in(&keep_outs, v.at, r) {
                return Err(format!(
                    "stitch via {:?} stands in the pour keep-out `sense {}.{}`",
                    v.at, b.monitor, b.pin
                ));
            }
            if !derived.contains(v) {
                return Err(format!(
                    "via {:?} is joined on the `{}` plane alone and is not one of the board's stitches",
                    v.at, v.net
                ));
            }
        }
    }
    let index: BTreeMap<PadRef, usize> = board
        .parts
        .iter()
        .enumerate()
        .flat_map(|(pi, p)| (0..p.pads.len()).map(move |i| (pi, i)))
        .enumerate()
        .map(|(k, r)| (r, k))
        .collect();
    // The nets the router routes: two or more pads, `unconnected-` aside.
    let pads: BTreeMap<String, Vec<PadRef>> = net_pads(board)
        .into_iter()
        .filter(|(net, list)| list.len() > 1 && !net.starts_with(crate::parity::UNCONNECTED))
        .collect();
    for (net, list) in &pads {
        let root = find(&mut parent, index[&list[0]]);
        for p in &list[1..] {
            if find(&mut parent, index[p]) != root {
                let part = &board.parts[p.0];
                return Err(format!(
                    "{net}: {} pad {} is not joined to {} pad {}",
                    part.reference,
                    part.pads[p.1].number,
                    board.parts[list[0].0].reference,
                    board.parts[list[0].0].pads[list[0].1].number
                ));
            }
        }
    }
    // Every track and via is a routed net's, joined to that net's pads:
    // no copper on a net no two pads carry, and none left floating.
    for (k, item) in all.iter().enumerate().skip(first_seg) {
        let net = item.net.unwrap_or("");
        let list = pads.get(net).ok_or_else(|| {
            format!(
                "{} is on `{net}`, which the router does not route",
                item.what
            )
        })?;
        if find(&mut parent, k) != find(&mut parent, index[&list[0]]) {
            return Err(format!(
                "{} of `{net}` is joined to none of its pads",
                item.what
            ));
        }
    }
    dangling.map_or(Ok(ones), Err)
}
