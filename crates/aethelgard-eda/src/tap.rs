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
//! its outline and keep-outs unread. Each choice can only join more, so the
//! test can refuse a true tap, and never pass a false one.

use std::collections::BTreeSet;

use aethelgard_ir::supervisor::Binding;

use crate::pcb::Rect;
use crate::route::{Board, Layer, Pad, Routed};

/// One side of a tap, judged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Side {
    /// The net the side is judged on, as the board's pads carry it.
    pub net: String,
    /// The guarded part's pad the monitor is tapped at, when it is.
    pub at: Option<String>,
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

/// Whether `inner` lies inside `outer`.
fn inside(inner: Rect, outer: Rect) -> bool {
    inner.x0 >= outer.x0 && inner.x1 <= outer.x1 && inner.y0 >= outer.y0 && inner.y1 <= outer.y1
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
}

#[derive(Clone, Debug)]
enum What {
    /// A pad, `reference.number`.
    Pad(String, String),
    Track,
    Via,
}

struct Item {
    what: What,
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

fn pad_of<'a>(board: &'a Board, reference: &str, number: &str) -> Option<&'a Pad> {
    board
        .parts
        .iter()
        .filter(|p| p.reference == reference)
        .flat_map(|p| &p.pads)
        .find(|p| p.number == number)
}

/// The pads of `reference` on `net`, in board order.
fn pads_on<'a>(board: &'a Board, reference: &str, net: &str) -> Vec<&'a Pad> {
    board
        .parts
        .iter()
        .filter(|p| p.reference == reference)
        .flat_map(|p| &p.pads)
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
                what: What::Pad(part.reference.clone(), pad.number.clone()),
                copper: Copper {
                    rect: pad.rect,
                    r: 0,
                },
                on: if pad.drill_nm.is_some() {
                    On::All
                } else {
                    On::Front
                },
            });
        }
    }
    for s in routed.segments.iter().filter(|s| s.net == net) {
        items.push(Item {
            what: What::Track,
            copper: Copper {
                rect: Rect {
                    x0: s.start.0.min(s.end.0),
                    y0: s.start.1.min(s.end.1),
                    x1: s.start.0.max(s.end.0),
                    y1: s.start.1.max(s.end.1),
                },
                r: rule.width_nm / 2,
            },
            on: On::of(s.layer),
        });
    }
    for v in routed.vias.iter().filter(|v| v.net == net) {
        items.push(Item {
            what: What::Via,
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
                what: What::Via,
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
    for (n, l) in &routed.zones {
        if n == net && !fills.contains(l) {
            fills.push(l.clone());
        }
    }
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
            if !inside(overlap, sure) {
                union(&mut parent, i, j);
            }
        }
    }
    for (f, layer) in fills.iter().enumerate() {
        let node = first_fill + f;
        let on = match layer.as_str() {
            "F.Cu" => Some(On::Front),
            "B.Cu" => Some(On::Back),
            _ => None,
        };
        for (i, it) in items.iter().enumerate() {
            let joined = match on {
                // an outer zone floods every item of the net on its layer
                Some(o) => it.on.shares(o),
                // a plane meets what spans every layer
                None => it.on == On::All,
            };
            if joined {
                union(&mut parent, i, node);
            }
        }
    }
    let own = |r: &str| r == b.monitor || r == b.bypass;
    let mi = items
        .iter()
        .position(|it| matches!(&it.what, What::Pad(r, n) if *r == b.monitor && *n == m.number));
    let mut out = Piece {
        foreign: BTreeSet::new(),
        fills: BTreeSet::new(),
        touches_p: false,
    };
    let Some(mi) = mi else {
        return out;
    };
    let root = find(&mut parent, mi);
    let p_copper = Copper { rect: p.rect, r: 0 };
    let p_on = if p.drill_nm.is_some() {
        On::All
    } else {
        On::Front
    };
    for (i, it) in items.iter().enumerate() {
        if find(&mut parent, i) != root {
            continue;
        }
        if let What::Pad(r, n) = &it.what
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
    let side = |pin: &str, net: Option<&str>, candidates: Vec<&Pad>| -> Side {
        let Some(m) = pad_of(board, &b.monitor, pin) else {
            return Side {
                net: net.unwrap_or_default().to_owned(),
                at: None,
                why: Some(format!("{} has no pad {pin} on the board", b.monitor)),
            };
        };
        let Some(net) = net.map(str::to_owned).or_else(|| m.net.clone()) else {
            return Side {
                net: String::new(),
                at: None,
                why: Some(format!("{} is on no net", m_name(pin))),
            };
        };
        if m.net.as_deref() != Some(net.as_str()) {
            return Side {
                net: net.clone(),
                at: None,
                why: Some(format!(
                    "{} is on `{}`, not `{net}`, the net of {}'s pad",
                    m_name(pin),
                    m.net.as_deref().unwrap_or(""),
                    b.part
                )),
            };
        }
        let mut whys = Vec::new();
        for p in &candidates {
            let pc = piece(board, routed, &net, m, p, b);
            let at = format!("{}.{}", b.part, p.number);
            match verdict(&pc, &net, &m_name(pin), &at) {
                None => {
                    return Side {
                        net,
                        at: Some(p.number.clone()),
                        why: None,
                    };
                }
                Some(w) => whys.push(w),
            }
        }
        Side {
            net,
            at: None,
            why: Some(whys.join("; and ")),
        }
    };
    let refused = |net: &str, why: String| Side {
        net: net.to_owned(),
        at: None,
        why: Some(why),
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
        Some(p) => side(&b.monitor_vdd, Some(&b.rail), vec![p]),
    };
    // The ground side: the net of the monitor's ground pin, as the board
    // carries it, and any one of the part's ground pins on it (never an
    // input tied to ground, whose pad is not the part's return).
    let ground_net = pad_of(board, &b.monitor, &b.monitor_gnd).and_then(|p| p.net.clone());
    let ground = match &ground_net {
        Some(n) => {
            let pins: Vec<&Pad> = pads_on(board, &b.part, n)
                .into_iter()
                .filter(|p| b.part_ground.contains(&p.number))
                .collect();
            if pins.is_empty() {
                refused(
                    n,
                    format!(
                        "{} has no ground pin ({}) on `{n}`, the net of {}",
                        b.part,
                        b.part_ground.join(", "),
                        m_name(&b.monitor_gnd)
                    ),
                )
            } else {
                side(&b.monitor_gnd, Some(n), pins)
            }
        }
        None => side(&b.monitor_gnd, None, Vec::new()),
    };
    Tap {
        device: b.device.clone(),
        monitor: b.monitor.clone(),
        part: b.part.clone(),
        rail,
        ground,
    }
}
