//! A rail monitor's tap at the part it is bound to, judged on the routed
//! board (`AET-WO-4416` (2), ruled 2026-11-29T08:02Z Q1–Q3; the definition is
//! `spike/4416/STOP.md` §2.2).
//!
//! **The test, per side.** On the net of the guarded part's pad P (its one pad
//! on the monitor's rail; on the ground side, any one of its pads on the net
//! of the monitor's ground pin, read from the board), remove P. The piece of
//! that net's copper still holding the monitor's pin may hold no pad but the
//! monitor's and its bypass's, no plane and no zone, and it must touch P.
//!
//! **Why that removes the drop.** Every current into the piece then enters
//! through P, and its only consumers are the monitor and its bypass, so by
//! the maximum principle the monitor sees at most what the part sees at its
//! pads: V(M) − G(M) ≤ V(P) − G(P). The part is judged by the monitor's
//! falling minimum at its own pins ([`aethelgard_ir::supervisor::judged`]).
//!
//! **Joins are by overlap, never by endpoints** (`spike/4416/F1-SCAN.md`):
//! [`crate::route::connectivity`] joins a track only where its end lies in
//! another item, which proves labels and openness but would certify a sense
//! trace a load's track crosses mid-body. Here two items of the net join
//! wherever their copper meets outside P's sure copper: copper inside the pad
//! is the pad.
//!
//! **An outer approximation, in exact integers.** Each item's copper is
//! taken at least as large as it is: a track the box of its two ends grown by
//! half its rule's width (exact for the axis tracks `route::check` admits), a
//! via a disc of its rule's diameter, a pad its whole box. An overlap counts
//! unless the box of the two items' boxes' intersection lies inside P's sure
//! copper. A plane of the net joins every via and drilled pad of it; a zone
//! of the net on an outer layer joins every item of the net on that layer,
//! its outline unread, save what its keep-outs shield (below). Each choice
//! can only join more, so the test can refuse a true tap, and never pass a
//! false one.
//!
//! **The pour keep-outs** (`AET-WO-4423` A5, ruled 2026-12-20). The read
//! board's pour keep-outs are exactly the ones its sense branches derive
//! ([`crate::route::sense::areas`]; the reader refuses any other), and an
//! outer fill keeps out of them. So the fill does not flood an item whose
//! copper, grown by the board's clearance, lies inside that layer's
//! keep-outs, save within the clearance of P on P's own layer, where the
//! keep-out stops short of P so that the fill reaches it. Fill there is
//! fill that meets P, so a join there is a join at P, F33's case below:
//! relieved, every zone's relief gap is [`crate::route::THERMAL_GAP_NM`]
//! (the reader refuses any other), wider than the clearance, so fill within
//! the clearance of P is P's own spokes; solid, the fill runs into P with no
//! gap. On a layer P is not on, nothing meets P, and the cut is not made;
//! nor at a clearance as wide as the relief gap, where the argument fails.
//!
//! **Its own net's clearance** (`AET-WO-4423` F33, ruled
//! 2026-12-17T02:05Z). Copper that does not meet the piece may still come
//! nearer than etch keeps apart, and join it upstream of P on the made
//! board. So no other copper of the net may stand within the board's
//! clearance of the piece, or the side is refused by name, unless that
//! copper meets P and the two come that near only within the clearance of
//! P, where a join is at P.

use std::collections::BTreeSet;

use aethelgard_ir::supervisor::Binding;

use crate::pcb::Rect;
use crate::route::{Board, Layer, Pad, Routed};

/// One side of a tap, judged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Side {
    /// The net the side is judged on, as the board's pads carry it.
    pub net: String,
    /// The guarded part's pad the monitor is tapped at, when it is; on a
    /// tied rail side, the tie's pad on the sense net ([`Side::via`]).
    pub at: Option<String>,
    /// A tied rail side's tie (`AET-WO-4424`): the monitor is tapped at the
    /// tie's sense pad, and the tie's rail pad joins the rail upstream of the
    /// part's, so the side is credited drop-bounded over that leg, never
    /// Kelvin (ruled 2026-12-24T09:53Z R2, R3).
    pub via: Option<String>,
    /// Why it is not, naming what the copper shows.
    pub why: Option<String>,
}

/// A binding's tap, judged on both sides.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tap {
    pub device: String,
    pub monitor: String,
    pub part: String,
    pub rail: Side,
    pub ground: Side,
}

impl Tap {
    /// Both sides tapped.
    pub fn tapped(&self) -> bool {
        self.rail.at.is_some() && self.ground.at.is_some()
    }
}

/// A rounded box: `rect` grown by a disc of radius `r`.
#[derive(Clone, Copy, Debug)]
struct Copper {
    rect: Rect,
    r: i64,
}

impl Copper {
    fn bbox(self) -> Rect {
        self.rect.grow(self.r)
    }
    /// Whether the two meet (touching counts).
    fn meets(self, o: Copper) -> bool {
        let r = i128::from(self.r) + i128::from(o.r);
        gap2(self.rect, o.rect) <= r * r
    }
}

/// The squared distance between two boxes (0 when they overlap).
fn gap2(a: Rect, b: Rect) -> i128 {
    let dx = i128::from((a.x0 - b.x1).max(b.x0 - a.x1).max(0));
    let dy = i128::from((a.y0 - b.y1).max(b.y0 - a.y1).max(0));
    dx * dx + dy * dy
}

/// Which copper layers an item is on: F.Cu, B.Cu, and whether it spans every
/// layer (a via or a drilled pad, which meets a plane).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum On {
    Front,
    Back,
    All,
}

impl On {
    fn shares(self, o: On) -> bool {
        self == On::All || o == On::All || self == o
    }
    fn of(layer: Layer) -> On {
        match layer {
            Layer::F => On::Front,
            Layer::B => On::Back,
        }
    }
    /// A drilled pad is on every layer; an SMD pad on F.Cu.
    fn of_pad(pad: &Pad) -> On {
        if pad.drill_nm.is_some() {
            On::All
        } else {
            On::Front
        }
    }
}

struct Item {
    /// A pad's `(reference, number)`; `None` for a track or a via.
    pad: Option<(String, String)>,
    /// As a refusal names it.
    what: String,
    copper: Copper,
    on: On,
}

fn find(p: &mut [usize], mut i: usize) -> usize {
    while p[i] != i {
        p[i] = p[p[i]];
        i = p[i];
    }
    i
}

/// The pads of `reference`, in board order.
pub(crate) fn pads_of<'a>(board: &'a Board, reference: &'a str) -> impl Iterator<Item = &'a Pad> {
    board
        .parts
        .iter()
        .filter(move |p| p.reference == reference)
        .flat_map(|p| &p.pads)
}

fn pad_of<'a>(board: &'a Board, reference: &'a str, number: &str) -> Option<&'a Pad> {
    pads_of(board, reference).find(|p| p.number == number)
}

/// The pads of `reference` on `net`, in board order.
pub(crate) fn pads_on<'a>(board: &'a Board, reference: &'a str, net: &str) -> Vec<&'a Pad> {
    pads_of(board, reference)
        .filter(|p| p.net.as_deref() == Some(net))
        .collect()
}

/// What the piece of `net` holding `m` reaches once `p` is removed.
struct Piece {
    /// Pads other than the monitor's and the bypass's, `reference.number`.
    foreign: BTreeSet<String>,
    /// A plane or zone of the net the piece reaches, by layer.
    fills: BTreeSet<String>,
    touches_p: bool,
    /// The nearest other copper of the net within the board's clearance of
    /// the piece, away from P: its gap, nm, and what it is.
    near: Option<(f64, String)>,
}

/// A point as a refusal names it, in mm, unit unwritten.
fn at_mm((x, y): (i64, i64)) -> String {
    format!("({:.3}, {:.3})", x as f64 / 1e6, y as f64 / 1e6)
}

fn piece(board: &Board, routed: &Routed, net: &str, m: &Pad, p: &Pad, b: &Binding) -> Piece {
    let rule = board.stack.rule(net);
    let mut items: Vec<Item> = Vec::new();
    for part in &board.parts {
        for pad in part.pads.iter().filter(|x| x.net.as_deref() == Some(net)) {
            if std::ptr::eq(pad, p) {
                continue;
            }
            items.push(Item {
                pad: Some((part.reference.clone(), pad.number.clone())),
                what: format!("{}.{}", part.reference, pad.number),
                copper: Copper {
                    rect: pad.rect,
                    r: 0,
                },
                on: On::of_pad(pad),
            });
        }
    }
    for s in routed.segments.iter().filter(|s| s.net == net) {
        items.push(Item {
            pad: None,
            what: format!(
                "the track {}-{} mm on {}",
                at_mm(s.start),
                at_mm(s.end),
                s.layer.name()
            ),
            copper: Copper {
                rect: Rect {
                    x0: s.start.0.min(s.end.0),
                    y0: s.start.1.min(s.end.1),
                    x1: s.start.0.max(s.end.0),
                    y1: s.start.1.max(s.end.1),
                },
                r: s.width_nm / 2,
            },
            on: On::of(s.layer),
        });
    }
    for v in routed.vias.iter().filter(|v| v.net == net) {
        items.push(Item {
            pad: None,
            what: format!("the via at {} mm", at_mm(v.at)),
            copper: Copper {
                rect: Rect::point(v.at.0, v.at.1),
                r: rule.via_nm / 2,
            },
            on: On::All,
        });
    }
    // Thermal vias: each sits inside its own pad's copper, so the overlap
    // test below joins it to that pad (none when the pad is P).
    for a in routed.arrays.iter().filter(|a| a.net == net) {
        for &at in &a.at {
            items.push(Item {
                pad: None,
                what: format!(
                    "{}.{}'s thermal via at {} mm",
                    a.reference,
                    a.pad,
                    at_mm(at)
                ),
                copper: Copper {
                    rect: Rect::point(at.0, at.1),
                    r: a.via_nm / 2,
                },
                on: On::All,
            });
        }
    }
    // The fills: each plane of the net, and each zone of it by layer.
    let mut fills: Vec<String> = board
        .stack
        .planes
        .iter()
        .filter(|(_, n)| n == net)
        .map(|(l, _)| l.clone())
        .collect();
    // A fill is taken over the whole board, its region aside (`AET-WO-4415`
    // f): it joins more, so the tap is refused more, never less.
    for z in &routed.zones {
        if z.net == *net && !fills.contains(&z.layer) {
            fills.push(z.layer.clone());
        }
    }
    // A5: what the pour keep-outs shield from an outer fill (the module
    // comment). A default unreachable from `extract` (`AET-WO-4424` §1 item
    // 3): there the tap judges only what `route::read::read` returned, and
    // that derived these areas from the same board with `?`, so a board they
    // fail on never gets here. Tests call `judge` on hand-built boards; for
    // them and anywhere else, no keep-out shields nothing, which only joins
    // more.
    let c = board.stack.clearance_nm;
    let keep_outs = crate::route::sense::areas(board, routed).unwrap_or_default();
    let shielded = |it: &Item, layer: Layer| -> bool {
        let mut cuts: Vec<Rect> = keep_outs
            .iter()
            .filter(|a| a.layer == layer)
            .flat_map(|a| a.region.iter().copied())
            .collect();
        // The cut rests on the relief gap exceeding the clearance (the
        // module comment); at a clearance as wide, nothing is cut at P.
        // belt-and-suspenders: `validate` refuses such a clearance
        // (`ClearanceNotBelowReliefGap`, `AET-WO-4424` F50 2), and F33's
        // exemption below rests on the same; this keeps the cut honest for
        // a board stack built without it.
        if c < crate::route::THERMAL_GAP_NM && On::of_pad(p).shares(On::of(layer)) {
            cuts.push(p.rect.grow(c));
        }
        let mut rest = vec![it.copper.bbox().grow(c)];
        for q in &cuts {
            rest = rest
                .into_iter()
                .flat_map(|r| crate::route::sense::minus(r, *q))
                .collect();
        }
        rest.is_empty()
    };
    let first_fill = items.len();
    let mut parent: Vec<usize> = (0..first_fill + fills.len()).collect();
    let union = |parent: &mut Vec<usize>, a: usize, b: usize| {
        let (ra, rb) = (find(parent, a), find(parent, b));
        parent[ra] = rb;
    };
    let sure = p.rect.grow(-p.corner_nm);
    for i in 0..first_fill {
        for j in (i + 1)..first_fill {
            let (a, c) = (&items[i], &items[j]);
            if !a.on.shares(c.on) || !a.copper.meets(c.copper) {
                continue;
            }
            let (ba, bc) = (a.copper.bbox(), c.copper.bbox());
            let overlap = Rect {
                x0: ba.x0.max(bc.x0),
                y0: ba.y0.max(bc.y0),
                x1: ba.x1.min(bc.x1),
                y1: ba.y1.min(bc.y1),
            };
            if !sure.contains(overlap) {
                union(&mut parent, i, j);
            }
        }
    }
    for (f, layer) in fills.iter().enumerate() {
        let node = first_fill + f;
        let on = match layer.as_str() {
            "F.Cu" => Some(Layer::F),
            "B.Cu" => Some(Layer::B),
            _ => None,
        };
        for (i, it) in items.iter().enumerate() {
            let joined = match on {
                // an outer zone floods every item of the net on its layer
                // that its keep-outs do not shield
                Some(l) => it.on.shares(On::of(l)) && !shielded(it, l),
                // a plane meets what spans every layer
                None => it.on == On::All,
            };
            if joined {
                union(&mut parent, i, node);
            }
        }
    }
    let own = |r: &str| r == b.monitor || r == b.bypass;
    let mi = items.iter().position(|it| {
        it.pad
            .as_ref()
            .is_some_and(|(r, n)| *r == b.monitor && *n == m.number)
    });
    let mut out = Piece {
        foreign: BTreeSet::new(),
        fills: BTreeSet::new(),
        touches_p: false,
        near: None,
    };
    let Some(mi) = mi else {
        return out;
    };
    let root = find(&mut parent, mi);
    let p_copper = Copper { rect: p.rect, r: 0 };
    let p_on = On::of_pad(p);
    for (i, it) in items.iter().enumerate() {
        if find(&mut parent, i) != root {
            continue;
        }
        if let Some((r, n)) = &it.pad
            && !own(r)
        {
            out.foreign.insert(format!("{r}.{n}"));
        }
        if it.on.shares(p_on) && it.copper.meets(p_copper) {
            out.touches_p = true;
        }
    }
    for (f, layer) in fills.iter().enumerate() {
        if find(&mut parent, first_fill + f) == root {
            out.fills.insert(layer.clone());
        }
    }
    // F33: the net's other copper within the clearance of the piece. Where
    // that copper meets P and the two come near only within the clearance
    // of P's copper, an etch that joins them joins them at P.
    let at_p = p.rect.grow(c);
    let roots: Vec<usize> = (0..first_fill).map(|i| find(&mut parent, i)).collect();
    for (_, a) in items.iter().enumerate().filter(|&(i, _)| roots[i] == root) {
        for (j, o) in items.iter().enumerate() {
            if roots[j] == root || !a.on.shares(o.on) {
                continue;
            }
            let reach = i128::from(a.copper.r) + i128::from(o.copper.r) + i128::from(c);
            let g2 = gap2(a.copper.rect, o.copper.rect);
            if g2 >= reach * reach {
                continue;
            }
            let (ba, bo) = (a.copper.bbox().grow(c), o.copper.bbox());
            let between = Rect {
                x0: ba.x0.max(bo.x0),
                y0: ba.y0.max(bo.y0),
                x1: ba.x1.min(bo.x1),
                y1: ba.y1.min(bo.y1),
            };
            if o.on.shares(p_on) && o.copper.meets(p_copper) && at_p.contains(between) {
                continue;
            }
            let gap = (g2 as f64).sqrt() - (a.copper.r + o.copper.r) as f64;
            if out.near.as_ref().is_none_or(|(g, _)| gap < *g) {
                out.near = Some((
                    gap,
                    format!("{}, within the board's {:.3} mm", o.what, c as f64 / 1e6),
                ));
            }
        }
    }
    out
}

/// Why a piece is not a tap at `p`, or `None` when it is.
fn verdict(pc: &Piece, net: &str, m: &str, p: &str) -> Option<String> {
    let mut why = Vec::new();
    if !pc.foreign.is_empty() {
        let shown: Vec<&str> = pc.foreign.iter().take(6).map(String::as_str).collect();
        let more = pc.foreign.len() - shown.len();
        why.push(format!(
            "reaches {} other pad(s), {}{}",
            pc.foreign.len(),
            shown.join(", "),
            if more > 0 {
                format!(" and {more} more")
            } else {
                String::new()
            }
        ));
    }
    if !pc.fills.is_empty() {
        why.push(format!(
            "reaches `{net}`'s fill on {}",
            pc.fills.iter().cloned().collect::<Vec<_>>().join(", ")
        ));
    }
    if !pc.touches_p {
        why.push(format!("does not reach {p}"));
    }
    if let Some((gap, what)) = &pc.near {
        why.push(format!(
            "comes {:.3} mm from the net's other copper ({what} clearance)",
            gap / 1e6
        ));
    }
    (!why.is_empty()).then(|| {
        format!(
            "{m}'s copper on `{net}`, apart from {p}, {}",
            why.join("; ")
        )
    })
}

/// Judges `b`'s tap on a board `crate::extract::read` accepted (its labels
/// proven equal to its copper), both sides.
pub fn judge(board: &Board, routed: &Routed, b: &Binding) -> Tap {
    let m_name = |pin: &str| format!("{}.{pin}", b.monitor);
    let refused = |net: &str, why: String| Side {
        net: net.to_owned(),
        at: None,
        via: None,
        why: Some(why),
    };
    // `owner`: whose pads the candidates are (the part's, or on a tied rail
    // side its monitor's tie's).
    let side = |pin: &str, net: Option<&str>, owner: &str, candidates: Vec<&Pad>| -> Side {
        let Some(m) = pad_of(board, &b.monitor, pin) else {
            return refused(
                net.unwrap_or_default(),
                format!("{} has no pad {pin} on the board", b.monitor),
            );
        };
        let Some(net) = net.map(str::to_owned).or_else(|| m.net.clone()) else {
            return refused("", format!("{} is on no net", m_name(pin)));
        };
        if m.net.as_deref() != Some(net.as_str()) {
            return refused(
                &net,
                format!(
                    "{} is on `{}`, not `{net}`, the net of {}'s pad",
                    m_name(pin),
                    m.net.as_deref().unwrap_or(""),
                    owner
                ),
            );
        }
        let mut whys = Vec::new();
        for p in &candidates {
            let pc = piece(board, routed, &net, m, p, b);
            let at = format!("{owner}.{}", p.number);
            match verdict(&pc, &net, &m_name(pin), &at) {
                None => {
                    return Side {
                        net,
                        at: Some(p.number.clone()),
                        via: (owner != b.part).then(|| owner.to_owned()),
                        why: None,
                    };
                }
                Some(w) => whys.push(w),
            }
        }
        refused(&net, whys.join("; and "))
    };
    // The rail side: the part's supply pin, by its row's number, on the
    // monitor's rail, and the part's only pad there.
    let supply = pad_of(board, &b.part, &b.part_supply);
    let on_rail = pads_on(board, &b.part, &b.rail).len();
    let rail = match supply {
        None => refused(
            &b.rail,
            format!("{} has no pad {}, its supply pin", b.part, b.part_supply),
        ),
        Some(p) if p.net.as_deref() != Some(b.rail.as_str()) => refused(
            &b.rail,
            format!(
                "{}.{}, its supply pin, is on `{}`, not `{}`",
                b.part,
                b.part_supply,
                p.net.as_deref().unwrap_or(""),
                b.rail
            ),
        ),
        Some(_) if on_rail > 1 => refused(
            &b.rail,
            format!(
                "{} has {on_rail} pads on `{}`: a tap at one does not hold the others",
                b.part, b.rail
            ),
        ),
        Some(p) => match &b.tie {
            None => side(&b.monitor_vdd, Some(&b.rail), &b.part, vec![p]),
            // `AET-WO-4424`: the monitor senses on its own net, joined to the
            // rail by its tie alone: one pad on each. The sense piece is
            // judged as a tap at the tie's sense pad; the leg from the tie's
            // rail pad to `p` is charged by the supply gate, which bounds it.
            Some(tie) => {
                let sense = aethelgard_ir::supervisor::sense_net(&b.monitor);
                let pads: Vec<&Pad> = pads_of(board, tie).collect();
                let on = |n: &str| -> Vec<&Pad> {
                    pads.iter()
                        .copied()
                        .filter(|q| q.net.as_deref() == Some(n))
                        .collect()
                };
                let sensed = on(&sense);
                // The whole sense net, not only the piece at the tie's pad:
                // copper meeting inside that pad is at the tie, not at the
                // part, so a second join or a load there would reach the
                // monitor unseen (`AET-WO-4424` §5). Its pads are the
                // monitor's, its bypass's and the tie's; it has no zone.
                let mut others: Vec<String> = board
                    .parts
                    .iter()
                    .filter(|q| {
                        q.reference != b.monitor && q.reference != b.bypass && &q.reference != tie
                    })
                    .flat_map(|q| {
                        q.pads
                            .iter()
                            .filter(|x| x.net.as_deref() == Some(sense.as_str()))
                            .map(|x| format!("{}.{}", q.reference, x.number))
                    })
                    .collect();
                others.extend(
                    routed
                        .zones
                        .iter()
                        .filter(|z| z.net == sense)
                        .map(|z| format!("a zone on {}", z.layer)),
                );
                match (pads.len(), on(&b.rail).len(), sensed.as_slice()) {
                    _ if !others.is_empty() => refused(
                        &sense,
                        format!(
                            "`{sense}` holds {}, beside {}, its bypass {} and its tie {tie}: the tie is its one join to the rail",
                            others.join(", "),
                            b.monitor,
                            b.bypass
                        ),
                    ),
                    (2, 1, [s]) => side(&b.monitor_vdd, Some(&sense), tie, vec![s]),
                    _ => refused(
                        &sense,
                        format!(
                            "{tie}, {}'s tie, is not one pad on `{}` and one on `{sense}` on the board ({} pad(s))",
                            b.monitor,
                            b.rail,
                            pads.len()
                        ),
                    ),
                }
            }
        },
    };
    // The ground side: the net of the monitor's ground pin, as the board
    // carries it, and any one of the tapped part's ground pins on it (never
    // an input tied to ground, whose pad is not the part's return). The
    // tapped part is the part's own, or its tied monitor's anchor
    // (`AET-WO-4424` A7), whose ground leg the supply gate charges.
    let ground_net = pad_of(board, &b.monitor, &b.monitor_gnd).and_then(|p| p.net.clone());
    let ground = match &ground_net {
        Some(n) => {
            let pins: Vec<&Pad> = pads_on(board, &b.tap_part, n)
                .into_iter()
                .filter(|p| b.tap_ground.contains(&p.number))
                .collect();
            if pins.is_empty() {
                refused(
                    n,
                    format!(
                        "{} has no ground pin ({}) on `{n}`, the net of {}",
                        b.tap_part,
                        b.tap_ground.join(", "),
                        m_name(&b.monitor_gnd)
                    ),
                )
            } else {
                side(&b.monitor_gnd, Some(n), &b.tap_part, pins)
            }
        }
        None => side(&b.monitor_gnd, None, &b.tap_part, Vec::new()),
    };
    Tap {
        device: b.device.clone(),
        monitor: b.monitor.clone(),
        part: b.part.clone(),
        rail,
        ground,
    }
}
