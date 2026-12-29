//! The placed board, `.kicad_pcb`: every part of the schematic as its
//! vendored footprint, placed without overlap, with each pad on the net
//! KiCad's own netlist gives its pin (`AET-WO-1301`). No tracks, vias or
//! zones; routing is `AET-WO-1302`.
//!
//! - **Footprints** are the vendored `.kicad_mod` trees, given the
//!   schematic's reference, value and symbol fields, the symbol's
//!   `(path "/<uuid>")`, a net on each pad that has a symbol pin, and UUIDs
//!   derived from content. KiCad's parity check (10.0.7,
//!   `drc_test_provider_schematic_parity.cpp`) matches footprints by
//!   reference and needs the library id, the value, every symbol field but
//!   Reference, Value and Footprint, and each pad's net as the netlist names
//!   it. A pad with no symbol pin carries no net: the check refuses a netted
//!   one. That is WSON-6's exposed pad 7, which TI's TMP117 datasheet
//!   (SNOSD82D §9) lets float.
//! - **Net names** follow KiCad's: a local label on the root sheet is
//!   `/<label>`, a power symbol's net is its value, and an unconnected pin's
//!   is `unconnected-(<ref>-<pin name>-Pad<number>)`
//!   (`SCH_PIN::GetDefaultNetName`).
//! - **Placement** is integer-only and a function of the parts alone
//!   ([`place`]).
//!
//! Every coordinate is nanometres, board Y down; every footprint sits on the
//! front. The placer gives every footprint rotation 0 but an anchored part,
//! a connector on a side edge (`AET-WO-1313`) and an IMU turned to its
//! declared orientation (`AET-WO-4400d`); a placement may carry
//! 90, 180 or 270 (`AET-WO-1308` §1.5, [`write_moved`]), which rotates the
//! footprint's pads, graphics and text positions about its origin
//! ([`route::rotate`]) and adds the rotation to each pad's and property's own
//! angle, which KiCad's file holds absolute (measured): the footprint turns
//! whole.

use std::collections::{BTreeMap, BTreeSet};

use aethelgard_ir::board::OutlineBound;

use crate::library;
use crate::parity;
use crate::route;
use crate::rules::FLOOR_NM;
use crate::schematic::{self, Conn, EmitError, GND, Part};
use crate::sexpr::{self, Sx, mm};

/// KiCad 10's board format, the version the vendored footprints are in and
/// `kicad-cli pcb upgrade` writes (`AET-WO-1300` B7).
pub const VERSION: &str = "20260206";

/// Where the MCU's footprint origin goes.
pub const ORIGIN: (i64, i64) = (100_000_000, 100_000_000);
/// The least distance between two parts' keep-out boxes (courtyard and
/// silkscreen together).
pub const GAP_NM: i64 = 500_000;
/// The least distance between two ICs' keep-out boxes: room for the router
/// between their pads (`AET-WO-1302`). At [`GAP_NM`], the reference board's
/// U1 pad 34 and U4 pad 7 faced each other across one track's width.
pub const IC_GAP_NM: i64 = 1_000_000;

/// From the outermost keep-out box to the board edge.
pub const MARGIN_NM: i64 = 2_000_000;
/// The candidate positions' pitch.
const STEP: i64 = 250_000;
/// Every footprint origin and the outline are on this grid.
const SNAP: i64 = 50_000;
/// How many rings of candidates the placer tries around its target: 1 m.
const RINGS: i64 = 4_000;

// The courtyard keeps the board-edge clearance (`AET-WO-1301` §1.2).
const _: () = assert!(MARGIN_NM >= FLOOR_NM);

/// KiCad 10's two-layer layer table, as `kicad-cli pcb upgrade` writes it.
const LAYERS: [(&str, &str, &str, Option<&str>); 20] = [
    ("0", "F.Cu", "signal", None),
    ("2", "B.Cu", "signal", None),
    ("9", "F.Adhes", "user", Some("F.Adhesive")),
    ("11", "B.Adhes", "user", Some("B.Adhesive")),
    ("13", "F.Paste", "user", None),
    ("15", "B.Paste", "user", None),
    ("5", "F.SilkS", "user", Some("F.Silkscreen")),
    ("7", "B.SilkS", "user", Some("B.Silkscreen")),
    ("1", "F.Mask", "user", None),
    ("3", "B.Mask", "user", None),
    ("17", "Dwgs.User", "user", Some("User.Drawings")),
    ("19", "Cmts.User", "user", Some("User.Comments")),
    ("21", "Eco1.User", "user", Some("User.Eco1")),
    ("23", "Eco2.User", "user", Some("User.Eco2")),
    ("25", "Edge.Cuts", "user", None),
    ("27", "Margin", "user", None),
    ("31", "F.CrtYd", "user", Some("F.Courtyard")),
    ("29", "B.CrtYd", "user", Some("B.Courtyard")),
    ("35", "F.Fab", "user", None),
    ("33", "B.Fab", "user", None),
];

/// An axis-aligned box, `[x0, x1) × [y0, y1)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Rect {
    pub x0: i64,
    pub y0: i64,
    pub x1: i64,
    pub y1: i64,
}

impl Rect {
    pub(crate) fn point(x: i64, y: i64) -> Rect {
        Rect {
            x0: x,
            y0: y,
            x1: x,
            y1: y,
        }
    }
    pub(crate) fn union(self, o: Rect) -> Rect {
        Rect {
            x0: self.x0.min(o.x0),
            y0: self.y0.min(o.y0),
            x1: self.x1.max(o.x1),
            y1: self.y1.max(o.y1),
        }
    }
    pub fn grow(self, d: i64) -> Rect {
        Rect {
            x0: self.x0 - d,
            y0: self.y0 - d,
            x1: self.x1 + d,
            y1: self.y1 + d,
        }
    }
    fn shift(self, (dx, dy): (i64, i64)) -> Rect {
        Rect {
            x0: self.x0 + dx,
            y0: self.y0 + dy,
            x1: self.x1 + dx,
            y1: self.y1 + dy,
        }
    }
    /// True when the interiors meet; touching edges do not.
    pub fn overlaps(self, o: Rect) -> bool {
        self.x0 < o.x1 && o.x0 < self.x1 && self.y0 < o.y1 && o.y0 < self.y1
    }
    /// True when `o` lies inside this box, edges included.
    pub fn contains(self, o: Rect) -> bool {
        self.x0 <= o.x0 && self.y0 <= o.y0 && o.x1 <= self.x1 && o.y1 <= self.y1
    }
    pub(crate) fn centre(self) -> (i64, i64) {
        (
            self.x0 + (self.x1 - self.x0) / 2,
            self.y0 + (self.y1 - self.y0) / 2,
        )
    }
}

fn internal(reference: &str, what: impl std::fmt::Display) -> EmitError {
    EmitError::Internal(format!("{reference}: {what}"))
}

/// `(head x y …)`'s first two arguments, in nanometres.
fn xy(item: &Sx, reference: &str) -> Result<(i64, i64), EmitError> {
    let coord = |i| {
        item.arg(i)
            .and_then(sexpr::nm)
            .ok_or_else(|| internal(reference, format!("unreadable `{:?}`", item.head())))
    };
    Ok((coord(1)?, coord(2)?))
}

fn layer(item: &Sx) -> Option<&str> {
    item.child("layer").and_then(|l| l.arg(1))
}

/// The box around a graphic's points: `fp_line`, `fp_rect` or `fp_poly`,
/// and half its stroke on every side; for an `fp_circle` or an `fp_arc`, the box of its whole
/// circle, which holds the arc whatever its sweep (`AET-WO-4300d2`: the
/// XT30PW-M's silkscreen rings its pegs with arcs). Anything else is refused.
fn graphic_box(item: &Sx, reference: &str, theta: u16) -> Result<Rect, EmitError> {
    let mut points = Vec::new();
    match item.head() {
        Some("fp_arc") => {
            let mut at = [(0, 0); 3];
            for (i, end) in ["start", "mid", "end"].into_iter().enumerate() {
                let p = item
                    .child(end)
                    .ok_or_else(|| internal(reference, "an arc without its three points"))?;
                at[i] = xy(p, reference)?;
            }
            let (c, r) = circle(at)
                .ok_or_else(|| internal(reference, "an arc whose three points are in line"))?;
            points.push((c.0 - r, c.1 - r));
            points.push((c.0 + r, c.1 + r));
        }
        // A circle's box, from its centre and a point on it (`AET-WO-1312`: the
        // test pad's courtyard and silkscreen are circles).
        Some("fp_circle") => {
            let at = |end: &str| -> Result<(i64, i64), EmitError> {
                xy(
                    item.child(end).ok_or_else(|| {
                        internal(reference, "a circle without its centre and end")
                    })?,
                    reference,
                )
            };
            let (c, e) = (at("center")?, at("end")?);
            let (dx, dy) = (
                i128::from(e.0) - i128::from(c.0),
                i128::from(e.1) - i128::from(c.1),
            );
            let r = i64::try_from(isqrt_up(dx * dx + dy * dy))
                .map_err(|_| internal(reference, "a circle too large to place"))?;
            points.push((c.0 - r, c.1 - r));
            points.push((c.0 + r, c.1 + r));
        }
        Some("fp_line" | "fp_rect") => {
            for end in ["start", "end"] {
                let at = item
                    .child(end)
                    .ok_or_else(|| internal(reference, "a graphic without its ends"))?;
                points.push(xy(at, reference)?);
            }
        }
        Some("fp_poly") => {
            let pts = item
                .child("pts")
                .ok_or_else(|| internal(reference, "a polygon without points"))?;
            for p in pts.children("xy") {
                points.push(xy(p, reference)?);
            }
        }
        other => {
            return Err(internal(
                reference,
                format!("a courtyard or silkscreen `{other:?}`, which the placer does not measure"),
            ));
        }
    }
    let half = item
        .child("stroke")
        .and_then(|s| s.child("width"))
        .and_then(|w| w.arg(1))
        .and_then(sexpr::nm)
        .unwrap_or(0)
        / 2;
    let first = route::rotate(
        theta,
        *points
            .first()
            .ok_or_else(|| internal(reference, "a graphic with no points"))?,
    );
    Ok(points
        .iter()
        .map(|&p| route::rotate(theta, p))
        .fold(Rect::point(first.0, first.1), |r, (x, y)| {
            r.union(Rect::point(x, y))
        })
        .grow(half))
}

/// The least `d` with `d * d >= n`: an integer square root rounded up, so a
/// distance from it is never understated.
pub(crate) fn isqrt_up(n: i128) -> i128 {
    let mut d = (n as f64).sqrt() as i128;
    while d * d < n {
        d += 1;
    }
    while d > 0 && (d - 1) * (d - 1) >= n {
        d -= 1;
    }
    d
}

/// The circle through three points, in nanometres: its centre rounded to the
/// nearest, and a radius that reaches every point from that centre plus 2 nm,
/// so the rounding can only grow it. `None` when the points are in line.
fn circle(p: [(i64, i64); 3]) -> Option<((i64, i64), i64)> {
    let [(ax, ay), (bx, by), (cx, cy)] = p.map(|(x, y)| (i128::from(x), i128::from(y)));
    let d = 2 * (ax * (by - cy) + bx * (cy - ay) + cx * (ay - by));
    if d == 0 {
        return None;
    }
    let (a2, b2, c2) = (ax * ax + ay * ay, bx * bx + by * by, cx * cx + cy * cy);
    let ux = a2 * (by - cy) + b2 * (cy - ay) + c2 * (ay - by);
    let uy = a2 * (cx - bx) + b2 * (ax - cx) + c2 * (bx - ax);
    // Round half away from zero, whatever the signs.
    let round = |n: i128| {
        let (q, r) = (n / d, n % d);
        if 2 * r.abs() >= d.abs() {
            q + if (r < 0) == (d < 0) { 1 } else { -1 }
        } else {
            q
        }
    };
    let (x, y) = (round(ux), round(uy));
    let far = [(ax, ay), (bx, by), (cx, cy)]
        .iter()
        .map(|&(px, py)| (px - x) * (px - x) + (py - y) * (py - y))
        .max()?;
    // The integer square root, rounded up.
    Some((
        (i64::try_from(x).ok()?, i64::try_from(y).ok()?),
        i64::try_from(isqrt_up(far) + 2).ok()?,
    ))
}

/// A visible silkscreen text's box: every glyph as wide as KiCad 10.0.7's
/// widest, `m`, whose advance is 4/3 of the font width (measured by Gerber
/// plot in the tools image, `AET-WO-1301` adversarial pass F3), plus the
/// stroke all round.
fn text_box(item: &Sx, text: &str, reference: &str, theta: u16) -> Result<Rect, EmitError> {
    let at = item
        .child("at")
        .ok_or_else(|| internal(reference, "a text without `at`"))?;
    // The text turns whole with the footprint ([`turn`]).
    let (x, y) = route::rotate(theta, xy(at, reference)?);
    let font = item
        .child("effects")
        .and_then(|e| e.child("font"))
        .ok_or_else(|| internal(reference, "a text without a font"))?;
    let size = font
        .child("size")
        .ok_or_else(|| internal(reference, "a font without a size"))?;
    let (w, h) = xy(size, reference)?;
    let thick = font
        .child("thickness")
        .and_then(|t| t.arg(1))
        .and_then(sexpr::nm)
        .unwrap_or(h / 8);
    let chars = i64::try_from(text.chars().count()).unwrap_or(i64::MAX / 4);
    let (mut hw, mut hh) = (chars.saturating_mul(w) * 2 / 3 + thick, h / 2 + thick);
    let own = route::angle(at.arg(3)).ok_or_else(|| {
        internal(
            reference,
            format!("a text at angle {}", at.arg(3).unwrap_or("?")),
        )
    })?;
    if matches!((own + theta) % 360, 90 | 270) {
        std::mem::swap(&mut hw, &mut hh);
    }
    Ok(Rect {
        x0: x - hw,
        y0: y - hh,
        x1: x + hw,
        y1: y + hh,
    })
}

/// What the placer needs of a footprint, relative to its origin.
#[derive(Clone, Copy, Debug)]
pub struct Geometry {
    /// The front courtyard's box.
    pub courtyard: Rect,
    /// The courtyard, the silkscreen graphics and the visible silkscreen
    /// text, the reference as this part writes it.
    pub keep: Rect,
}

/// `fp`'s geometry with `reference` as its reference text.
pub fn geometry(fp: &Sx, reference: &str) -> Result<Geometry, EmitError> {
    geometry_at(fp, reference, 0)
}

/// [`geometry`] of the footprint rotated by `theta` about its origin.
pub fn geometry_at(fp: &Sx, reference: &str, theta: u16) -> Result<Geometry, EmitError> {
    let mut courtyard: Option<Rect> = None;
    let mut silk: Option<Rect> = None;
    let join = |acc: &mut Option<Rect>, r: Rect| *acc = Some(acc.map_or(r, |a| a.union(r)));
    for item in fp.items() {
        let hidden = item.child("hide").and_then(|h| h.arg(1)) == Some("yes");
        match (item.head(), layer(item)) {
            (Some("fp_line" | "fp_rect" | "fp_poly" | "fp_arc" | "fp_circle"), Some("F.CrtYd")) => {
                join(&mut courtyard, graphic_box(item, reference, theta)?);
            }
            (Some("fp_line" | "fp_rect" | "fp_poly" | "fp_arc" | "fp_circle"), Some("F.SilkS")) => {
                join(&mut silk, graphic_box(item, reference, theta)?);
            }
            (Some("property"), Some("F.SilkS")) if !hidden => {
                let text = if item.arg(1) == Some("Reference") {
                    reference
                } else {
                    item.arg(2).unwrap_or("")
                };
                join(&mut silk, text_box(item, text, reference, theta)?);
            }
            (Some("fp_text"), Some("F.SilkS")) if !hidden => {
                join(
                    &mut silk,
                    text_box(item, item.arg(2).unwrap_or(""), reference, theta)?,
                );
            }
            _ => {}
        }
    }
    let courtyard =
        courtyard.ok_or_else(|| internal(reference, "a footprint with no courtyard"))?;
    Ok(Geometry {
        courtyard,
        keep: silk.map_or(courtyard, |s| s.union(courtyard)),
    })
}

/// KiCad's escaping of a net name (`EscapeString`, `CTX_NETNAME`): `/` is
/// `{slash}`, line breaks are dropped.
pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '/' => out.push_str("{slash}"),
            '\n' | '\r' => {}
            c => out.push(c),
        }
    }
    out
}

/// Each pin number's net, as KiCad's netlist names it.
pub(crate) fn pin_nets(part: &Part) -> Result<BTreeMap<String, String>, EmitError> {
    let sym = library::symbol(part.lib_id)?;
    let pins = schematic::pins(&sym).map_err(EmitError::Internal)?;
    let mut at_point: BTreeMap<(i64, i64), usize> = BTreeMap::new();
    for p in &pins {
        *at_point.entry(p.at).or_default() += 1;
    }
    let mut out = BTreeMap::new();
    for p in &pins {
        let net = match part.conns.get(&p.number) {
            // KiCad's parity check matches an `unconnected-` net by prefix,
            // so the gate refuses a schematic naming one (`parity`).
            Some(Conn::Net(name) | Conn::Rail(name)) if name.starts_with(parity::UNCONNECTED) => {
                return Err(EmitError::ReservedName(name.clone()));
            }
            Some(Conn::Net(label)) => format!("/{}", escape(label)),
            Some(Conn::Rail(rail)) => escape(rail),
            Some(Conn::NoConnect) | None => {
                // KiCad names stacked unconnected pins after one of them;
                // which one is not modelled here, so it is refused.
                if at_point[&p.at] > 1 {
                    return Err(internal(
                        &part.reference,
                        format!("pin {} is a stacked unconnected pin", p.number),
                    ));
                }
                let shown = if p.name == "~" { "" } else { p.name.as_str() };
                if !shown.is_empty() && shown != p.number {
                    format!(
                        "unconnected-({}-{}-Pad{})",
                        part.reference,
                        escape(shown),
                        escape(&p.number)
                    )
                } else {
                    format!("unconnected-({}-Pad{})", part.reference, escape(&p.number))
                }
            }
        };
        // belt-and-suspenders: no vendored symbol repeats a pin number (so no
        // test reaches this), but one that did would give two pins one pad.
        if out.insert(p.number.clone(), net).is_some() {
            return Err(internal(
                &part.reference,
                format!("pin number {} twice", p.number),
            ));
        }
    }
    Ok(out)
}

/// One footprint on the board.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    pub reference: String,
    pub origin: (i64, i64),
    /// 0, 90, 180 or 270 degrees ([`route::rotate`]); 0 from the placer.
    pub rotation: u16,
    /// Board coordinates.
    pub courtyard: Rect,
    pub keep: Rect,
}

#[derive(Clone)]
struct Item<'a> {
    part: &'a Part,
    fp: Sx,
    /// The footprint's turn: an IMU's from its seat (`AET-WO-4400d`), else 0.
    rotation: u16,
    /// At `rotation`.
    geometry: Geometry,
    /// By pad number, the pads that carry a net: (position at `rotation`,
    /// net).
    pads: BTreeMap<String, ((i64, i64), String)>,
}

/// A pad number's order: numerically where it is a number, then as text.
fn pad_order(n: &str) -> (u64, &str) {
    (n.parse().unwrap_or(u64::MAX), n)
}

impl Item<'_> {
    /// The nets this part shares with `other`, ground and unconnected nets
    /// aside: label nets first, then rails, each by name. A part placed
    /// beside a net it does not carry ([`Part::beside`]) shares that net too.
    fn shared(&self, other: &Item<'_>) -> Vec<String> {
        let mut mine = self.nets();
        if let Some(label) = &self.part.beside {
            mine.insert(format!("/{}", escape(label)));
        }
        let mut shared: Vec<String> = other.nets().intersection(&mine).cloned().collect();
        shared.sort_by_key(|n| (!n.starts_with('/'), n.clone()));
        shared
    }

    fn nets(&self) -> BTreeSet<String> {
        self.pads
            .values()
            .map(|(_, n)| n.clone())
            .filter(|n| n != GND && !n.starts_with("unconnected-"))
            .collect()
    }

    /// The lowest-numbered pad on `net`, relative to the origin.
    fn pad_on(&self, net: &str) -> Option<(i64, i64)> {
        self.pads
            .iter()
            .filter(|(_, (_, n))| n == net)
            .min_by_key(|(number, _)| pad_order(number))
            .map(|(_, (at, _))| *at)
    }
}

/// The MCU, by its symbol's library.
fn is_mcu(part: &Part) -> bool {
    part.lib_id.starts_with("MCU_")
}

/// Whether `part` is anchored to the IC whose reference is `ic`.
fn anchored_to(part: &Part, ic: &str) -> bool {
    part.owner
        .as_ref()
        .is_some_and(|o| o.anchor.is_some() && o.ic == ic)
}

fn is_ic(part: &Part) -> bool {
    !part.lib_id.starts_with("Device:") && !is_bench(part)
}

/// A test point or the reset switch (`AET-WO-1312`): never an anchor, and
/// placed after every other part but the connectors, so that declaring one
/// moves no other part.
fn is_bench(part: &Part) -> bool {
    part.lib_id == schematic::TEST_POINT || part.lib_id == schematic::SWITCH
}

/// The integer placer (`AET-WO-1301` §1.2), a function of the parts alone:
/// 1. the MCU's origin goes at [`ORIGIN`];
/// 2. every other IC, in reference order, goes beside the placed IC it
///    shares most nets with;
/// 3. every passive, in reference order, goes beside the IC it shares most
///    nets with, or a decoupling capacitor beside the IC it decouples;
/// 4. the reset switch and every test point, in reference order, the same
///    way (`AET-WO-1312`).
///
/// Ground and unconnected nets are not counted, and ties go to the lower
/// reference. "Beside" means: the first free spot, in rings of [`STEP`] out
/// from the target, where the part's keep-out box clears every placed one
/// by [`GAP_NM`]. The target is the anchor's lowest-numbered pad on the
/// first shared net (label nets before rails), so a decoupling capacitor
/// sits by the power pin its rail names; with no shared net, the anchor's
/// courtyard centre.
///
/// Connectors are left to [`place_connectors`], after every other part, so
/// none is an anchor; the board's bottom edge is returned when there is one.
///
/// Under a declared bound (`AET-WO-1313c`), and only there, three things
/// change, so that no name and no list position decides a placement:
/// - (k) the canonical rank ([`canonical_rank`]) takes the place of
///   reference order everywhere above, and in the connectors' edges;
/// - (m) the target is the centroid of the anchor's pads on every shared
///   net ([`centroid_target`]);
/// - (s) the placed parts are compacted toward the MCU ([`compact`]) before
///   the connectors go on.
fn place(
    items: &[Item<'_>],
    pairs: &[[String; 2]],
    bounded: bool,
    seed: u64,
    power: Option<&str>,
    frame: Option<&Frame>,
) -> Result<(Vec<Placed>, Edges), EmitError> {
    // Under a declared bound only, every choice that reference order makes
    // below is the canonical rank's instead (`AET-WO-1313c`, (k)); a radio
    // module's group is ranked apart, so the rest rank as on the board
    // without it (`AET-WO-4411`, ruled 2 (a)).
    let radio = radio_group(items)?;
    // `AET-WO-4415` h2: a declared power ground's group is ranked apart as
    // the radio's is, and placed after the rest; with none, it is empty and
    // nothing below changes (INV-08)
    let (power, ties) = power_group(items, power);
    // `AET-WO-1325`: a radio module's corner and a power ground's strip each
    // set an edge of the outline, which an envelope fixes
    if frame.is_some() {
        let what = match (radio.is_empty(), power.is_empty()) {
            (false, _) => Some("a radio module, whose corner sets the outline's top-right"),
            (true, false) => Some("a power ground, whose strip sets the outline's west edge"),
            (true, true) => None,
        };
        if let Some(what) = what {
            return Err(EmitError::EnvelopeUnsupported { what: what.into() });
        }
    }
    let apart: Vec<usize> = radio.iter().chain(&power).copied().collect();
    let rank = bounded.then(|| rank_apart(items, &apart, seed));
    let rank = rank.as_deref();
    // Inside an envelope a part with no free spot is the envelope's refusal.
    let no_spot = |reference: &str| match frame {
        Some(_) => EmitError::EnvelopeUnreachable {
            reference: Some(reference.to_owned()),
            why: format!(
                "`{reference}` finds no free spot inside the outline, clear of its holes, keep-outs, fixed parts and connector rows"
            ),
        },
        None => internal(reference, "no free spot within a metre"),
    };
    let mut blocked = frame.map(Frame::blocked).unwrap_or_default();
    if let Some(f) = frame {
        blocked.extend(connector_bands(items, f, rank)?);
    }
    let order = placing_order(items, rank);
    // An anchored part goes straight after its IC, in drawing order, before
    // any other part can crowd the pins it serves (`AET-WO-4300d2` §1.3). A
    // design with no anchor keeps the order above. Drawing order is the
    // anchor's own sequence, never the part's place in the list
    // (`AET-WO-1313c` F1). A part whose anchor carries a loop rule goes
    // before the IC's unbounded ones (`AET-WO-4300k`: Sentinel-03's crystal,
    // drawn first and bound by no distance, took the room its battery
    // sense's reservoir is bound to within 3 mm of).
    let anchored = |i: usize| {
        let o = items[i].part.owner.as_ref()?;
        o.anchor
            .as_ref()
            .map(|a| (o.ic.as_str(), a.loop_rule.is_none(), a.seq))
    };
    let mut grouped = Vec::with_capacity(order.len());
    for &i in order.iter().filter(|&&i| anchored(i).is_none()) {
        grouped.push(i);
        let reference = items[i].part.reference.as_str();
        // `seq` is unique among one IC's anchored parts (the emitter counts
        // them), so the reference never decides here: it only keeps a
        // hand-built design that repeats a `seq` deterministic.
        let mut own: Vec<(bool, usize, &str, usize)> = (0..items.len())
            .filter_map(|j| match anchored(j) {
                Some((ic, unbounded, seq)) if ic == reference => {
                    Some((unbounded, seq, items[j].part.reference.as_str(), j))
                }
                _ => None,
            })
            .collect();
        own.sort_unstable();
        grouped.extend(own.into_iter().map(|(_, _, _, j)| j));
    }
    if grouped.len() != order.len() {
        return Err(EmitError::Internal(
            "a part is anchored to an IC that is not drawn".into(),
        ));
    }
    // `AET-WO-4411` D2: a radio module and its anchored parts go last, so
    // no other part is placed around them, and they are held out of
    // compaction and the connectors' edges: [`radio_corner`] sets them at
    // the board's top-right corner afterwards.
    let (order, mut last): (Vec<usize>, Vec<usize>) =
        grouped.into_iter().partition(|i| !radio.contains(i));
    // the power group after the rest, in the order grouped above (each IC
    // straight before the parts anchored to it: a second IC placed between
    // them took their room: C63 past its 5 mm on Sentinel-03, PROBE-h2d.md),
    // then the parts no IC owns, which go beside the first IC.
    let (mut order, group): (Vec<usize>, Vec<usize>) =
        order.into_iter().partition(|i| !power.contains(i));
    let (head, loose): (Vec<usize>, Vec<usize>) = group
        .into_iter()
        .partition(|&i| is_ic(items[i].part) || anchored(i).is_some());
    let power_ic = head.first().copied().filter(|&i| is_ic(items[i].part));
    order.extend(head);
    order.extend(loose);
    // in the group's own order (a regulator the module owns before its
    // block), each IC's anchored parts in their draw sequence as grouped
    let key = |i: &usize| {
        let o = items[*i].part.owner.as_ref();
        let ic = o.map_or(items[*i].part.reference.as_str(), |o| o.ic.as_str());
        let head = radio
            .iter()
            .position(|&j| items[j].part.reference == ic)
            .unwrap_or(0);
        (head, o.is_some(), o.is_some_and(|o| o.anchor.is_none()))
    };
    last.sort_by_key(key);
    order.extend(last);
    let mut placed: Vec<Option<Placed>> = vec![None; items.len()];
    // What compaction needs of each placed part: the IC it went beside, and
    // the gap it kept from the parts placed before it.
    let mut anchor_of: Vec<Option<usize>> = vec![None; items.len()];
    let mut rule: Vec<Rule> = vec![Rule::default(); items.len()];
    // The approach to each declared pair's MCU pins, kept clear of every
    // part placed after the MCU (`AET-WO-4300g` D5, lever 2; `AET-WO-1310`).
    let mut approach: Vec<Rect> = Vec::new();
    // `AET-WO-1325`: each fixed part where it is declared, before any other
    for (i, p) in frame.iter().flat_map(|f| &f.fixed) {
        placed[*i] = Some(p.clone());
        rule[*i] = Rule {
            reserve: None,
            ic: is_ic(items[*i].part),
            step: 0,
        };
    }
    for (step, &i) in order.iter().enumerate() {
        let item = &items[i];
        let g = item.geometry;
        if step == 0 {
            if !is_mcu(item.part) {
                return Err(EmitError::Internal("the design has no MCU".into()));
            }
            // Inside an envelope, at ORIGIN unless that is blocked: the
            // outline's centre, or a fixed MCU's own place.
            let fixed: Vec<(Rect, i64)> = frame
                .iter()
                .flat_map(|f| &f.fixed)
                .filter(|(j, _)| *j != i)
                .map(|(_, p)| (p.keep, GAP_NM))
                .chain(blocked.iter().map(|&r| (r, 0)))
                .collect();
            let origin = match &placed[i] {
                Some(p) => p.origin,
                None if fixed
                    .iter()
                    .all(|&(t, gap)| !t.overlaps(g.keep.shift(ORIGIN).grow(gap))) =>
                {
                    ORIGIN
                }
                None => spot(g, ORIGIN, &fixed).ok_or_else(|| no_spot(&item.part.reference))?,
            };
            placed[i] = Some(Placed {
                reference: item.part.reference.clone(),
                origin,
                rotation: item.rotation,
                courtyard: g.courtyard.shift(origin),
                keep: g.keep.shift(origin),
            });
            approach = approaches(item, g.courtyard.shift(origin), pairs);
            rule[i] = Rule {
                reserve: None,
                ic: true,
                step,
            };
            continue;
        }
        if placed[i].is_some() {
            // fixed (`AET-WO-1325`)
            continue;
        }
        // The anchor: an IC already placed.
        let candidates =
            (0..items.len()).filter(|&j| j != i && placed[j].is_some() && is_ic(items[j].part));
        let to_group = power_ic.filter(|&p| p != i && power.contains(&i) && placed[p].is_some());
        let anchor = match (item.part.owner.as_ref().map(|o| &o.ic), to_group) {
            (None, Some(p)) => p,
            (Some(ic), _) => (0..items.len())
                .find(|&j| placed[j].is_some() && &items[j].part.reference == ic)
                .ok_or_else(|| {
                    internal(
                        &item.part.reference,
                        format!("decouples {ic}, which is not placed"),
                    )
                })?,
            (None, None) => candidates
                .max_by(|&a, &b| {
                    let count = |j: usize| item.shared(&items[j]).len();
                    count(a).cmp(&count(b)).then_with(|| match rank {
                        Some(rank) => rank[b].cmp(&rank[a]),
                        None => items[b].part.reference.cmp(&items[a].part.reference),
                    })
                })
                .ok_or_else(|| internal(&item.part.reference, "no IC to place beside"))?,
        };
        let at = placed[anchor].as_ref().map(|p| p.origin).unwrap_or(ORIGIN);
        // An IC that owns anchored parts keeps its loop's room from every part
        // placed before it (`AET-WO-4300d2` §1.3): the longest side of its
        // largest anchored part, plus [`IC_GAP_NM`], so that part can sit on
        // any side of the pins it serves. ICs packed at [`IC_GAP_NM`] took
        // that room on the Sentinel-02 fixture (measured: FEEDBACK §1.4).
        let reference = item.part.reference.as_str();
        let reserve = items
            .iter()
            .filter(|x| anchored_to(x.part, reference))
            .map(|x| {
                let k = x.geometry.keep;
                (k.x1 - k.x0).max(k.y1 - k.y0) + IC_GAP_NM
            })
            .max();
        anchor_of[i] = Some(anchor);
        rule[i] = Rule {
            reserve,
            ic: is_ic(item.part),
            step,
        };
        let taken: Vec<(Rect, i64)> = (0..items.len())
            .filter_map(|j| {
                placed[j]
                    .as_ref()
                    .map(|p| (p.keep, Rule::gap(rule[i], rule[j])))
            })
            .chain(approach.iter().map(|&r| (r, 0)))
            // `AET-WO-4411` D2: no part of a radio module's group lands
            // beside or above its antenna edge, so the group moves to the
            // board's top-right corner ([`radio_corner`]) with nothing left
            // beyond the edge.
            .chain(
                radio_band_at(
                    items,
                    &placed,
                    if radio.contains(&i) { radio[0] } else { anchor },
                    i,
                )
                .into_iter()
                .flatten(),
            )
            // `AET-WO-4415` h2: a power ground's block lies flat in its band
            .chain(
                power_ic
                    .filter(|&p| p != i && power.contains(&i))
                    .and_then(|p| placed[p].as_ref())
                    .map(|p| power_band(p.keep.centre().1))
                    .into_iter()
                    .flatten(),
            )
            .collect();
        // `AET-WO-1325`: the envelope's holes, keep-outs and edges, last
        let free = taken.len();
        let taken: Vec<_> = taken
            .into_iter()
            .chain(blocked.iter().map(|&r| (r, 0)))
            .collect();
        if let Some(a) = item.part.owner.as_ref().and_then(|o| o.anchor.as_ref()) {
            let p = place_anchored(item, &items[anchor], at, a, &taken, &no_spot)?;
            // An anchored part keeps the spot it takes with no envelope: one
            // the envelope pushes from its pins would fail the rule it is
            // anchored for (`check support`'s 2 mm, measured on a keep-out
            // beside the MCU's VCAP pin), so it is refused here by name.
            if frame.is_some() && free < taken.len() {
                let want = place_anchored(item, &items[anchor], at, a, &taken[..free], &no_spot)?;
                if (want.origin, want.rotation) != (p.origin, p.rotation) {
                    return Err(EmitError::EnvelopeUnreachable {
                        reference: Some(item.part.reference.clone()),
                        why: format!(
                            "`{}` cannot sit by {}'s pins as it is anchored to: a hole, keep-out, fixed part or edge of the envelope takes its spot",
                            item.part.reference, items[anchor].part.reference
                        ),
                    });
                }
            }
            placed[i] = Some(p);
            continue;
        }
        // A radio module is placed apart, a metre above the MCU, so its
        // anchored parts find room by its pins before [`radio_corner`]
        // moves the group (`AET-WO-4411` D2).
        let target = if radio.first() == Some(&i) {
            Some(RADIO_APART)
        } else if let Some(row) = (radio.first() == Some(&anchor) && is_ic(item.part))
            .then(|| radio_row(&items[anchor].part.footprint))
            .flatten()
        {
            // `AET-WO-4411` (a): the module's regulator, level with its
            // supply pin and at the foot of the module, so the room above
            // it in the module's strip holds the parts its inductor's side
            // leaves no room for
            items[anchor]
                .pads
                .get(&row.supply.number)
                .map(|((x, _), _)| (at.0 + x, at.1 + items[anchor].geometry.courtyard.y1))
        } else if bounded {
            centroid_target(item, &items[anchor], at)
        } else {
            item.shared(&items[anchor])
                .first()
                .and_then(|net| items[anchor].pad_on(net))
                .map(|(x, y)| (at.0 + x, at.1 + y))
        }
        .unwrap_or_else(|| {
            placed[anchor]
                .as_ref()
                .map_or(ORIGIN, |p| p.courtyard.centre())
        });
        let origin = spot(g, target, &taken).ok_or_else(|| no_spot(&item.part.reference))?;
        placed[i] = Some(Placed {
            reference: item.part.reference.clone(),
            origin,
            rotation: item.rotation,
            courtyard: g.courtyard.shift(origin),
            keep: g.keep.shift(origin),
        });
    }
    let held: Vec<(usize, Option<Placed>)> = radio
        .iter()
        .chain(&power)
        .chain(&ties)
        .map(|&i| (i, placed[i].take()))
        .collect();
    if let Some(rank) = rank {
        let fixed: Vec<usize> = frame
            .iter()
            .flat_map(|f| &f.fixed)
            .map(|(i, _)| *i)
            .collect();
        compact(
            items,
            &mut placed,
            &anchor_of,
            &rule,
            &approach,
            rank,
            (&blocked, &fixed),
        )?;
    }
    // with a power ground, its strip takes the west edge, so every other
    // connector goes east, bound or not
    let plan = if !power.is_empty() {
        EdgePlan::East
    } else if bounded {
        BOUNDED_PLAN
    } else {
        EdgePlan::Bottom { gap: IC_GAP_NM }
    };
    // a fixed connector is placed already (`AET-WO-1325`)
    let skip: Vec<usize> = power
        .iter()
        .copied()
        .chain(frame.iter().flat_map(|f| &f.fixed).map(|(i, _)| *i))
        .collect();
    let mut edges = place_connectors(
        items,
        &mut placed,
        plan,
        rank,
        &skip,
        frame.map(|f| f.board),
    )?;
    for (i, p) in held {
        placed[i] = p;
    }
    if !power.is_empty() {
        edges.strip = Some(power_strip(
            items,
            &mut placed,
            &power,
            &ties,
            power_ic,
            rank,
            &radio,
        )?);
    }
    let placed = placed
        .into_iter()
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| EmitError::Internal("a part was not placed".into()))?;
    Ok((placed, edges))
}

/// Where the connectors go (`AET-WO-1313` D1). With no bound declared, the
/// one row along the bottom edge, [`IC_GAP_NM`] apart (`AET-WO-4300f`).
/// Under a bound, [`BOUNDED_PLAN`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EdgePlan {
    /// Every connector on the bottom edge, cable down, `gap` apart.
    Bottom { gap: i64 },
    /// The left and right edges, cable out: each connector, in the
    /// canonical rank's order ([`canonical_rank`]), to the side with less
    /// length so far (ties left).
    Sides,
    /// Every connector on the right edge, cable out (`AET-WO-4415` h2: a
    /// power ground's strip holds the left edge).
    East,
    /// Every connector on the left edge, cable out: a power ground's input,
    /// on its strip's edge.
    West,
}

/// The plan under a declared bound: (c), ruled. Every cable on the bottom
/// edge instead, if Scotty rules it (Q1), is (d): `EdgePlan::Bottom { gap:
/// GAP_NM }`.
const BOUNDED_PLAN: EdgePlan = EdgePlan::Sides;

/// Each connector's rotation under `plan`, cable side out: 0 on the bottom
/// edge (the cable toward +y), 90 on the right, 270 on the left
/// ([`route::rotate`]); and the gap between neighbours on one edge.
fn connector_edges(
    items: &[Item<'_>],
    plan: EdgePlan,
    rank: Option<&[usize]>,
) -> (Vec<(usize, u16)>, i64) {
    let mut row: Vec<usize> = (0..items.len())
        .filter(|&i| schematic::is_connector(items[i].part))
        .collect();
    match rank {
        Some(rank) => row.sort_by_key(|&i| rank[i]),
        None => row.sort_by(|&a, &b| items[a].part.reference.cmp(&items[b].part.reference)),
    }
    match plan {
        EdgePlan::Bottom { gap } => (row.into_iter().map(|i| (i, 0)).collect(), gap),
        EdgePlan::East => (row.into_iter().map(|i| (i, 90)).collect(), IC_GAP_NM),
        EdgePlan::West => (row.into_iter().map(|i| (i, 270)).collect(), IC_GAP_NM),
        EdgePlan::Sides => {
            let (mut left, mut right) = (0i64, 0i64);
            let sides = row
                .into_iter()
                .map(|i| {
                    let k = items[i].geometry.keep;
                    let length = k.x1 - k.x0 + IC_GAP_NM;
                    if left <= right {
                        left += length;
                        (i, 270)
                    } else {
                        right += length;
                        (i, 90)
                    }
                })
                .collect();
            (sides, IC_GAP_NM)
        }
    }
}

/// The edges the connectors set, each where its row's cable side is.
#[derive(Clone, Copy, Debug, Default)]
struct Edges {
    bottom: Option<i64>,
    left: Option<i64>,
    right: Option<i64>,
    /// A declared power ground's strip ([`power_strip`]).
    strip: Option<Strip>,
}

/// Where a power ground's group went (`AET-WO-4415` h2): its strip's west
/// edge, the middle of the gap east of it, and the rectangle of its port
/// row along the bottom edge, whose bottom is the board's.
#[derive(Clone, Copy, Debug)]
struct Strip {
    west: i64,
    east: i64,
    south: Option<Rect>,
}

/// A bounded attempt judged (`AET-WO-4423` A0c) on its true extent: the
/// outline joined with every keep-out box as it lands on the board
/// (`boxes`). Over the bound is [`EmitError::OutlineUnreachable`] at that
/// extent, so a refusal never understates what the board would need, and the
/// reseed loop goes on. On an attempt with every box inside its outline the
/// extent is the outline, as before.
fn judge_bound(outline: Rect, boxes: &[(&str, Rect)], b: OutlineBound) -> Result<(), EmitError> {
    let extent = boxes.iter().fold(outline, |r, (_, k)| r.union(*k));
    let (w, h) = (extent.x1 - extent.x0, extent.y1 - extent.y0);
    let (bw, bh) = bound_nm(b);
    if w > bw || h > bh {
        return Err(EmitError::OutlineUnreachable {
            width_um: b.width,
            height_um: b.height,
            reached_um_w: w / 1000,
            reached_um_h: h / 1000,
            over_um_w: (w - bw).max(0) / 1000,
            over_um_h: (h - bh).max(0) / 1000,
        });
    }
    // belt-and-suspenders: an attempt that fits the bound has every keep-out
    // box inside its outline by construction (the core within its margin,
    // each connector row inside its own edge), so no board trips this and
    // its mutant survives (FEEDBACK §5.7, M5). One over the bound can: on
    // Sentinel-03's power strip, size sample 6's long references put TP22's
    // box past the side row's edge (A0c), and that is judged above.
    if let Some((reference, _)) = boxes.iter().find(|(_, k)| !outline.contains(*k)) {
        return Err(internal(reference, "a keep-out box outside the outline"));
    }
    Ok(())
}

/// A bound's width and height in nanometres.
fn bound_nm(b: OutlineBound) -> (i64, i64) {
    (i64::from(b.width) * 1000, i64::from(b.height) * 1000)
}

/// `AET-WO-1313` §2.1: whether `bound` can hold `parts` at all, before any
/// placement. Inside the bound less [`MARGIN_NM`] on each side, every
/// keep-out box must fit at one of its right angles, and their areas must
/// fit together. Passing says nothing of whether the placer reaches it:
/// that is [`EmitError::OutlineUnreachable`].
pub(crate) fn bound_holds(parts: &[Part], bound: OutlineBound) -> Result<(), EmitError> {
    let items = items(parts)?;
    let (bw, bh) = bound_nm(bound);
    let inner = (bw - 2 * MARGIN_NM, bh - 2 * MARGIN_NM);
    let refuse = |reference: Option<String>, why: String| EmitError::OutlineTooSmall {
        width_um: bound.width,
        height_um: bound.height,
        reference,
        why,
    };
    let (short, long) = (inner.0.min(inner.1), inner.0.max(inner.1));
    if short <= 0 {
        return Err(refuse(
            None,
            format!("less its {MARGIN_NM} nm margin on each side, nothing fits"),
        ));
    }
    let mut sum: i128 = 0;
    for it in &items {
        let k = it.geometry.keep;
        let (w, h) = (k.x1 - k.x0, k.y1 - k.y0);
        if w.min(h) > short || w.max(h) > long {
            return Err(refuse(
                Some(it.part.reference.clone()),
                format!(
                    "`{}`'s keep-out box, {} x {} nm, does not fit inside {} x {} nm (the bound less its margins) at any right angle",
                    it.part.reference, w, h, inner.0, inner.1
                ),
            ));
        }
        sum += i128::from(w) * i128::from(h);
    }
    let room = i128::from(inner.0) * i128::from(inner.1);
    if sum > room {
        return Err(refuse(
            None,
            format!(
                "the parts' keep-out boxes take {} mm2 together, more than the {} mm2 inside the bound less its margins",
                sum / 1_000_000_000_000,
                room / 1_000_000_000_000
            ),
        ));
    }
    Ok(())
}

/// `AET-WO-1325`: a declared envelope in the placer's coordinates. The
/// outline is fixed before anything is placed: a fixed MCU's declared
/// origin lands at [`ORIGIN`], else the outline is centred on it.
#[derive(Clone, Debug)]
struct Frame {
    /// The exact outline.
    board: Rect,
    /// Each fixed part, every mounting hole included, by item index, at its
    /// declared place.
    fixed: Vec<(usize, Placed)>,
    /// Each mounting hole's keep-out, as the square its disc fits in, and
    /// its reference: what the board carries on every copper layer.
    holes: Vec<(String, Rect)>,
    /// Each keep-out rectangle, on every layer it names; the placer keeps
    /// every part off it whatever its layers.
    keep_outs: Vec<Rect>,
}

impl Frame {
    /// What a placed part's keep-out box may not enter: the holes' squares,
    /// the keep-out rectangles, and the board beyond its outline less
    /// [`MARGIN_NM`].
    fn blocked(&self) -> Vec<Rect> {
        let b = self.board.grow(-MARGIN_NM);
        let far = FAR_NM;
        let beyond = [
            Rect {
                x0: -far,
                y0: -far,
                x1: b.x0,
                y1: far,
            },
            Rect {
                x0: b.x1,
                y0: -far,
                x1: far,
                y1: far,
            },
            Rect {
                x0: -far,
                y0: -far,
                x1: far,
                y1: b.y0,
            },
            Rect {
                x0: -far,
                y0: b.y1,
                x1: far,
                y1: far,
            },
        ];
        self.holes
            .iter()
            .map(|(_, r)| *r)
            .chain(self.keep_outs.iter().copied())
            .chain(beyond)
            .collect()
    }

    fn is_fixed(&self, i: usize) -> bool {
        self.fixed.iter().any(|(j, _)| *j == i)
    }
}

/// The frame of `e` for `items`, and the refusals that need only the
/// declaration and the footprints ([`EmitError::FixedPartRefused`]), in
/// this order: each fixed part's courtyard on the outline; each part fixed
/// by `fixed_parts` off every hole's keep-out and every keep-out rectangle;
/// no two fixed parts' keep-out boxes meeting. `validate` has refused what
/// needs no footprint ([`aethelgard_ir::envelope`]).
fn frame(items: &[Item<'_>], e: &aethelgard_ir::envelope::Envelope) -> Result<Frame, EmitError> {
    let refuse = |kind: &'static str, reference: &str, why: String| EmitError::FixedPartRefused {
        kind,
        reference: reference.to_owned(),
        why,
    };
    let (w, h) = (
        route::nm_of(e.outline_um.width),
        route::nm_of(e.outline_um.height),
    );
    let index = |r: &str| items.iter().position(|it| it.part.reference == r);
    let mcu = items.iter().position(|it| is_mcu(it.part));
    let mcu_fixed = e
        .fixed()
        .iter()
        .find(|f| mcu.is_some_and(|m| items[m].part.reference == f.reference));
    let top_left = match mcu_fixed {
        Some(f) => (
            ORIGIN.0 - route::nm_of(f.x_um),
            ORIGIN.1 - route::nm_of(f.y_um),
        ),
        None => (ORIGIN.0 - w / 2, ORIGIN.1 - h / 2),
    };
    let board = Rect {
        x0: top_left.0,
        y0: top_left.1,
        x1: top_left.0 + w,
        y1: top_left.1 + h,
    };
    let at = |x: u32, y: u32| (top_left.0 + route::nm_of(x), top_left.1 + route::nm_of(y));
    let placed_at = |i: usize, origin: (i64, i64), rotation: u16| -> Result<Placed, EmitError> {
        let reference = &items[i].part.reference;
        let g = geometry_at(&items[i].fp, reference, rotation)?;
        Ok(Placed {
            reference: reference.clone(),
            origin,
            rotation,
            courtyard: g.courtyard.shift(origin),
            keep: g.keep.shift(origin),
        })
    };
    let mut fixed = Vec::new();
    for hole in e.holes() {
        let i = index(&hole.reference)
            .ok_or_else(|| internal(&hole.reference, "a declared mounting hole is not drawn"))?;
        fixed.push((i, placed_at(i, at(hole.x_um, hole.y_um), 0)?));
    }
    let (holes, keep_outs) = route::envelope_rects(top_left, e);
    let declared = fixed.len();
    for f in e.fixed() {
        // `validate` refuses a reference no declared part has (step 28)
        let i = index(&f.reference)
            .ok_or_else(|| internal(&f.reference, "a declared fixed part is not drawn"))?;
        // The MCU's turn is the placer's 0, and an oriented IMU's is its seat's.
        if (Some(i) == mcu || items[i].part.seat.is_some()) && f.rotation != items[i].rotation {
            return Err(refuse(
                "FixedPartRotation",
                &f.reference,
                format!(
                    "is turned by {} degrees; the board turns it by {} only (the MCU's frame, or the IMU's declared orientation)",
                    f.rotation, items[i].rotation
                ),
            ));
        }
        fixed.push((i, placed_at(i, at(f.x_um, f.y_um), f.rotation)?));
    }
    for (_, p) in &fixed {
        if !board.contains(p.courtyard) {
            return Err(refuse(
                "FixedPartOffBoard",
                &p.reference,
                format!(
                    "has its courtyard ({}) outside the {} x {} mm outline",
                    span(p.courtyard, board),
                    mm(w),
                    mm(h)
                ),
            ));
        }
    }
    for (_, p) in &fixed[declared..] {
        if let Some((hole, _)) = holes.iter().find(|(_, r)| r.overlaps(p.courtyard)) {
            return Err(refuse(
                "FixedPartOnHole",
                &p.reference,
                format!("has its courtyard on mounting hole `{hole}`'s keep-out"),
            ));
        }
    }
    for (_, p) in &fixed {
        if let Some(k) = keep_outs.iter().position(|r| r.overlaps(p.courtyard)) {
            return Err(refuse(
                "FixedPartOnKeepOut",
                &p.reference,
                format!("has its courtyard on board.envelope.keep_outs[{k}]"),
            ));
        }
    }
    for (n, (_, a)) in fixed.iter().enumerate() {
        if let Some((_, b)) = fixed[n + 1..].iter().find(|(_, b)| b.keep.overlaps(a.keep)) {
            return Err(refuse(
                "FixedPartsOverlap",
                &b.reference,
                format!("has its keep-out box on `{}`'s, also fixed", a.reference),
            ));
        }
    }
    Ok(Frame {
        board,
        fixed,
        holes,
        keep_outs,
    })
}

/// `AET-WO-1325`: inside an envelope, the band along each edge that its
/// connectors' row takes ([`BOUNDED_PLAN`], as [`place_connectors`] lays
/// it), kept clear of every other part: the deepest connector of the row,
/// cable side on the edge, and [`IC_GAP_NM`] beyond it. A fixed connector
/// takes no band.
fn connector_bands(
    items: &[Item<'_>],
    f: &Frame,
    rank: Option<&[usize]>,
) -> Result<Vec<Rect>, EmitError> {
    let (sides, _) = connector_edges(items, BOUNDED_PLAN, rank);
    let mut depth: BTreeMap<u16, i64> = BTreeMap::new();
    for (i, rot) in sides.into_iter().filter(|(i, _)| !f.is_fixed(*i)) {
        let item = &items[i];
        let mut deepest = 0;
        for turn in [0u16, 180] {
            let g = geometry_at(&item.fp, &item.part.reference, turn)?;
            deepest = deepest.max(g.keep.union(g.courtyard).y1 - g.keep.union(g.courtyard).y0);
        }
        let d = depth.entry(rot).or_default();
        *d = (*d).max(deepest + IC_GAP_NM + SNAP);
    }
    let (b, far) = (f.board, FAR_NM);
    Ok(depth
        .into_iter()
        .map(|(rot, d)| match rot {
            0 => Rect {
                x0: -far,
                y0: b.y1 - d,
                x1: far,
                y1: far,
            },
            90 => Rect {
                x0: b.x1 - d,
                y0: -far,
                x1: far,
                y1: far,
            },
            _ => Rect {
                x0: -far,
                y0: -far,
                x1: b.x0 + d,
                y1: far,
            },
        })
        .collect())
}

/// `r` in millimetres from the outline's top-left corner, for a message.
fn span(r: Rect, board: Rect) -> String {
    format!(
        "{}, {} to {}, {} mm",
        mm(r.x0 - board.x0),
        mm(r.y0 - board.y0),
        mm(r.x1 - board.x0),
        mm(r.y1 - board.y0)
    )
}

/// `AET-WO-1325`: the finished layout against its frame, whatever path set
/// each position, so a path that ignored an obstacle fails closed: every
/// fixed part at its declared place, and every other part's courtyard and
/// keep-out box on the outline and its keep-out box off each hole's keep-out
/// and each keep-out rectangle.
fn judge_frame(f: &Frame, placed: &[Placed]) -> Result<(), EmitError> {
    let unreachable = |reference: &str, why: String| EmitError::EnvelopeUnreachable {
        reference: Some(reference.to_owned()),
        why: format!("`{reference}` {why}"),
    };
    for (i, p) in &f.fixed {
        if placed[*i] != *p {
            return Err(unreachable(&p.reference, "is fixed, and was moved".into()));
        }
    }
    for (i, p) in placed.iter().enumerate() {
        // A fixed part was judged as declared ([`frame`]); its silkscreen
        // past the edge is DRC's to judge.
        if f.is_fixed(i) {
            continue;
        }
        if !f.board.contains(p.courtyard) || !f.board.contains(p.keep) {
            return Err(unreachable(
                &p.reference,
                format!(
                    "lands at {}, off the outline",
                    span(p.keep.union(p.courtyard), f.board)
                ),
            ));
        }
        if let Some((hole, _)) = f.holes.iter().find(|(_, r)| r.overlaps(p.keep)) {
            return Err(unreachable(
                &p.reference,
                format!("lands on mounting hole `{hole}`'s keep-out"),
            ));
        }
        if let Some(k) = f.keep_outs.iter().position(|r| r.overlaps(p.keep)) {
            return Err(unreachable(
                &p.reference,
                format!("lands on board.envelope.keep_outs[{k}]"),
            ));
        }
    }
    Ok(())
}

/// The order [`place`] takes every part but the connectors in, before an
/// anchored part is moved to follow its IC. With no bound declared: the MCU,
/// the other ICs, the passives, the bench parts, each in reference order.
/// Under a declared bound, the canonical rank ([`canonical_rank`]), which
/// keeps those four classes and puts an IC that owns anchored parts before
/// the other ICs (`AET-WO-1313` D1, (r)).
fn placing_order(items: &[Item<'_>], rank: Option<&[usize]>) -> Vec<usize> {
    let mut order: Vec<usize> = (0..items.len())
        .filter(|&i| !schematic::is_connector(items[i].part))
        .collect();
    match rank {
        Some(rank) => order.sort_by_key(|&i| rank[i]),
        None => order.sort_by(|&a, &b| {
            let key = |i: usize| {
                let p = items[i].part;
                (!is_mcu(p), !is_ic(p), is_bench(p), p.reference.as_str())
            };
            key(a).cmp(&key(b))
        }),
    }
    order
}

/// FNV-1a, 64 bits: the canonical rank's colours. Any fixed hash would do;
/// this one is a few lines and needs no dependency.
const FNV_BASIS: u64 = 0xcbf2_9ce4_8422_2325;

fn fnv(mut h: u64, bytes: &[u8]) -> u64 {
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// How many rounds of colour refinement the canonical rank takes: each
/// round sees one net further. Three is the prototype's, which `AET-WO-1313b`
/// measured (§2.2). The colours' values order parts, not only tell them
/// apart, so another count places differently: at four, the Sentinel-03
/// fixture and every size sample move (measured, `AET-WO-1313c` FEEDBACK
/// §3).
const COLOUR_ROUNDS: usize = 3;

/// `AET-WO-1313c`, (k): each item's canonical rank, a total order computed
/// from footprints, ownership, the draw sequence ([`schematic::Anchor`]'s
/// `seq`) and the net graph alone. A net's kind (a label net, a rail,
/// ground, unconnected) is read from the form of its name, never its text;
/// a reference decides only a tie that remains.
///
/// Each item's colour starts as a hash of its symbol and footprint, and is
/// refined [`COLOUR_ROUNDS`] times from the colours on each of its pads'
/// nets, its owner's colour, whether it decouples, and its anchor's
/// sequence and pad pairs (Weisfeiler-Lehman colour refinement). The rank
/// is by: the MCU; the other ICs; the passives; the bench parts, a `GND`
/// test point last; an IC that owns anchored parts first (`AET-WO-1313`
/// (r)); the larger courtyard first; the nearer to the MCU over label nets;
/// the colour; the colours of the parts it owns; and last, the reference.
///
/// `seed` 0 is the rank as `AET-WO-1313c` built it. Any other seed is hashed
/// in ahead of every symbol and footprint ([`layout_of`]'s retries,
/// `AET-WO-1317`): two items' colours are equal under every seed or under
/// none (a 64-bit collision aside), so a seed reorders only what the colours
/// order, and the reference decides the same ties it did.
/// [`canonical_rank`] with `apart` (a radio module's group) ranked last, by
/// reference, and the rest ranked as on the board without it: its pads are
/// left out, and a net it leaves with one pad is unconnected, as that pin is
/// with no module (`AET-WO-4411`, ruled 2 (a): the group added parts and
/// nets, whose colours reordered the side connectors, so U11's pour lost
/// copper to the nets that then crossed it).
fn rank_apart(items: &[Item<'_>], apart: &[usize], seed: u64) -> Vec<usize> {
    if apart.is_empty() {
        return canonical_rank(items, seed);
    }
    let kept: Vec<usize> = (0..items.len()).filter(|i| !apart.contains(i)).collect();
    let mut pads: BTreeMap<&str, (bool, usize)> = BTreeMap::new();
    for (i, it) in items.iter().enumerate() {
        for (_, net) in it.pads.values() {
            let e = pads.entry(net.as_str()).or_default();
            if apart.contains(&i) {
                e.0 = true;
            } else {
                e.1 += 1;
            }
        }
    }
    let sub: Vec<Item<'_>> = kept
        .iter()
        .map(|&i| {
            let mut it = items[i].clone();
            for (number, (_, net)) in it.pads.iter_mut() {
                if pads[net.as_str()] == (true, 1) {
                    *net = format!("unconnected-({}-{number})", it.part.reference);
                }
            }
            it
        })
        .collect();
    let mut rank = vec![0; items.len()];
    for (p, r) in canonical_rank(&sub, seed).into_iter().enumerate() {
        rank[kept[p]] = r;
    }
    let mut last: Vec<usize> = apart.to_vec();
    last.sort_by(|&a, &b| items[a].part.reference.cmp(&items[b].part.reference));
    for (k, i) in last.into_iter().enumerate() {
        rank[i] = kept.len() + k;
    }
    rank
}

fn canonical_rank(items: &[Item<'_>], seed: u64) -> Vec<usize> {
    let real = |n: &str| !n.starts_with("unconnected-");
    let mut nets: BTreeMap<&str, Vec<(usize, &str)>> = BTreeMap::new();
    for (i, it) in items.iter().enumerate() {
        for (number, (_, net)) in &it.pads {
            if real(net) {
                nets.entry(net.as_str())
                    .or_default()
                    .push((i, number.as_str()));
            }
        }
    }
    let start = match seed {
        0 => FNV_BASIS,
        s => fnv(FNV_BASIS, &s.to_le_bytes()),
    };
    let base: Vec<u64> = items
        .iter()
        .map(|it| {
            fnv(
                fnv(start, it.part.lib_id.as_bytes()),
                it.part.footprint.as_bytes(),
            )
        })
        .collect();
    let owner_of: Vec<Option<usize>> = items
        .iter()
        .map(|it| {
            let o = it.part.owner.as_ref()?;
            items.iter().position(|x| x.part.reference == o.ic)
        })
        .collect();
    let mut colour = base.clone();
    for _ in 0..COLOUR_ROUNDS {
        // A net's colour: its pads' colours and pad numbers, as a multiset.
        let mut net_colour: BTreeMap<&str, u64> = BTreeMap::new();
        for (name, pads) in &nets {
            let mut v: Vec<(u64, &str)> = pads.iter().map(|&(i, n)| (colour[i], n)).collect();
            v.sort_unstable();
            let mut h = FNV_BASIS;
            for (c, n) in v {
                h = fnv(fnv(fnv(h, &c.to_le_bytes()), n.as_bytes()), b"|");
            }
            net_colour.insert(name, h);
        }
        colour = items
            .iter()
            .enumerate()
            .map(|(i, it)| {
                let mut v: Vec<(&str, u64)> = it
                    .pads
                    .iter()
                    .filter(|(_, (_, n))| real(n))
                    .map(|(number, (_, n))| (number.as_str(), net_colour[n.as_str()]))
                    .collect();
                v.sort_unstable();
                let mut h = base[i];
                for (number, c) in v {
                    h = fnv(fnv(h, number.as_bytes()), &c.to_le_bytes());
                }
                // Ownership: the owner's colour, whether it decouples, the
                // anchor's sequence and pad pairs; never the owner's name.
                if let Some(o) = it.part.owner.as_ref() {
                    if let Some(j) = owner_of[i] {
                        h = fnv(h, &colour[j].to_le_bytes());
                    }
                    h = fnv(h, if o.decouples { b"d" } else { b"-" });
                    if let Some(a) = o.anchor.as_ref() {
                        h = fnv(h, &a.seq.to_le_bytes());
                        for (own, theirs) in &a.pads {
                            h = fnv(fnv(fnv(h, own.as_bytes()), b":"), theirs.as_bytes());
                        }
                    }
                }
                h
            })
            .collect();
    }
    // Each item's distance from the MCU in the net graph, over label nets
    // only: a rail or ground reaches every part at once.
    let mut distance = vec![usize::MAX; items.len()];
    if let Some(m) = items.iter().position(|it| is_mcu(it.part)) {
        distance[m] = 0;
        let mut frontier = vec![m];
        let mut d = 0;
        while !frontier.is_empty() {
            d += 1;
            let mut next = Vec::new();
            for &i in &frontier {
                for (_, net) in items[i].pads.values() {
                    if !net.starts_with('/') {
                        continue;
                    }
                    for &(j, _) in &nets[net.as_str()] {
                        if distance[j] == usize::MAX {
                            distance[j] = d;
                            next.push(j);
                        }
                    }
                }
            }
            frontier = next;
        }
    }
    let owns_anchored = |i: usize| {
        items
            .iter()
            .any(|x| anchored_to(x.part, &items[i].part.reference))
    };
    // What each item owns: its owned parts' colours, as a multiset. An IC's
    // own colour never sees them, so two ICs alike in footprint and nets,
    // owning different parts, would otherwise tie to their references.
    let owned: Vec<u64> = (0..items.len())
        .map(|i| {
            let mut v: Vec<u64> = (0..items.len())
                .filter(|&j| owner_of[j] == Some(i))
                .map(|j| colour[j])
                .collect();
            v.sort_unstable();
            v.iter().fold(FNV_BASIS, |h, c| fnv(h, &c.to_le_bytes()))
        })
        .collect();
    let ground_test_point = |i: usize| {
        items[i].part.lib_id == schematic::TEST_POINT
            && items[i].pads.values().all(|(_, n)| n == GND)
    };
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|&a, &b| {
        let key = |i: usize| {
            let p = items[i].part;
            let c = items[i].geometry.courtyard;
            (
                !is_mcu(p),
                !is_ic(p),
                is_bench(p),
                ground_test_point(i),
                !owns_anchored(i),
                std::cmp::Reverse(i128::from(c.x1 - c.x0) * i128::from(c.y1 - c.y0)),
                distance[i],
                colour[i],
                owned[i],
            )
        };
        key(a)
            .cmp(&key(b))
            .then_with(|| items[a].part.reference.cmp(&items[b].part.reference))
    });
    let mut rank = vec![0; items.len()];
    for (r, &i) in order.iter().enumerate() {
        rank[i] = r;
    }
    rank
}

/// `AET-WO-1313c`, (m): a part's target under a declared bound, the
/// centroid of its anchor's pads on every net they share, from no pad's
/// number or net's name; `None` when they share none.
fn centroid_target(item: &Item<'_>, anchor: &Item<'_>, at: (i64, i64)) -> Option<(i64, i64)> {
    let shared = item.shared(anchor);
    let pads: Vec<(i64, i64)> = anchor
        .pads
        .values()
        .filter(|(_, n)| shared.contains(n))
        .map(|(p, _)| *p)
        .collect();
    let n = i64::try_from(pads.len()).ok().filter(|&n| n > 0)?;
    let (sx, sy) = pads.iter().fold((0, 0), |s, p| (s.0 + p.0, s.1 + p.1));
    Some((at.0 + sx / n, at.1 + sy / n))
}

/// The gap a placed part kept from the parts placed before it ([`place`]):
/// its loop's reserve if it owns anchored parts, else [`IC_GAP_NM`] between
/// two ICs, else [`GAP_NM`]; and when it was placed.
#[derive(Clone, Copy, Default)]
struct Rule {
    reserve: Option<i64>,
    ic: bool,
    step: usize,
}

impl Rule {
    /// The gap between two placed parts: the one placed later set it.
    fn gap(a: Rule, b: Rule) -> i64 {
        let later = if a.step >= b.step { a } else { b };
        match (later.reserve, a.ic && b.ic) {
            (Some(r), _) => r,
            (None, true) => IC_GAP_NM,
            (None, false) => GAP_NM,
        }
    }
}

/// Moves a placed part by `d`.
fn shift(p: &mut Placed, d: (i64, i64)) {
    p.origin = (p.origin.0 + d.0, p.origin.1 + d.1);
    p.keep = p.keep.shift(d);
    p.courtyard = p.courtyard.shift(d);
}

/// How far a group may step sideways, in [`STEP`]s, to find a free column
/// for its step toward the MCU: 10 mm, the prototype's measured setting
/// (`AET-WO-1313b` §2.2).
const SIDESTEP_STEPS: i64 = 40;

/// `AET-WO-1313c`, (s): sidestep compaction, under a declared bound only.
/// A group is an IC other than the MCU with every non-IC part placed beside
/// it, moved rigidly, so every anchored part keeps its place by its pins.
/// In rank order, each group takes one [`STEP`] toward the MCU's courtyard
/// centre in y, or, when that is blocked, the same step together with the
/// nearest free sideways offset (left first, up to [`SIDESTEP_STEPS`]); or,
/// with no step in y to take, one step in x. A step never overshoots the
/// centre. A move must keep every member:
/// - at the gap the placer kept ([`Rule::gap`]) from every part outside the
///   group;
/// - out of every approach strip ([`approaches`]);
/// - inside the x-range the parts had before compaction, so the core never
///   widens.
///
/// `AET-WO-1313d`: compaction checks its own termination argument as it runs.
/// Each move must lower the moving group's potential strictly, and the moves
/// may not pass [`move_bound`], computed before the first move. Either
/// failure is [`EmitError::CompactionUnbounded`], with nothing written.
fn compact(
    items: &[Item<'_>],
    placed: &mut [Option<Placed>],
    anchor_of: &[Option<usize>],
    rule: &[Rule],
    approach: &[Rect],
    rank: &[usize],
    (blocked, fixed): (&[Rect], &[usize]),
) -> Result<(), EmitError> {
    // How a member moves: [`shift`]; a unit test may put a broken mover in
    // its own thread's place (the seam, test builds only).
    #[cfg(not(test))]
    let mv = shift;
    #[cfg(test)]
    let mv = tests::MOVE.with(std::cell::Cell::get);
    let mcu = items.iter().position(|it| is_mcu(it.part));
    let Some(target) = mcu
        .and_then(|i| placed[i].as_ref())
        .map(|p| p.courtyard.centre())
    else {
        return Ok(());
    };
    // Connectors are not placed yet, so none is a group.
    let mut groups: Vec<Vec<usize>> = (0..items.len())
        .filter(|&i| {
            Some(i) != mcu && is_ic(items[i].part) && placed[i].is_some() && !fixed.contains(&i)
        })
        .map(|i| {
            let mut members = vec![i];
            members.extend((0..items.len()).filter(|&j| {
                anchor_of[j] == Some(i) && !is_ic(items[j].part) && !fixed.contains(&j)
            }));
            members
        })
        .collect();
    groups.sort_by_key(|members| rank[members[0]]);
    let Some(core) = placed.iter().flatten().map(|p| p.keep).reduce(Rect::union) else {
        return Ok(());
    };
    let clear = |placed: &[Option<Placed>], members: &[usize], d: (i64, i64)| {
        members.iter().all(|&m| {
            let Some(p) = placed[m].as_ref() else {
                return true;
            };
            let k = p.keep.shift(d);
            k.x0 >= core.x0
                && k.x1 <= core.x1
                && approach.iter().all(|a| !a.overlaps(k))
                && blocked.iter().all(|b| !b.overlaps(k))
                && (0..items.len()).all(|o| {
                    members.contains(&o)
                        || placed[o]
                            .as_ref()
                            .is_none_or(|q| !q.keep.overlaps(k.grow(Rule::gap(rule[m], rule[o]))))
                })
        })
    };
    let toward = |v: i64| {
        if v.abs() >= STEP {
            v.signum() * STEP
        } else {
            0
        }
    };
    let centre = |placed: &[Option<Placed>], members: &[usize]| {
        members
            .iter()
            .filter_map(|&m| placed[m].as_ref().map(|p| p.keep))
            .reduce(Rect::union)
            .map(Rect::centre)
    };
    // This ends: a group's potential, (|dy|, |dx|) from its keep-out box's
    // centre to the target, falls strictly (lexicographically) with every
    // move it makes, since a move in y takes one STEP off |dy| with no
    // overshoot, and a move in x alone takes one STEP off |dx|; |dy| is
    // bounded, and |dx| by the core's fixed x-range. A pass in which no
    // group moves is the last.
    let bound = move_bound(
        groups
            .iter()
            .filter_map(|members| centre(placed, members).map(|c| potential(c, target))),
        core.x1 - core.x0,
    );
    let mut moves = 0u64;
    loop {
        let mut moved = false;
        for members in &groups {
            let Some(c) = centre(placed, members) else {
                continue;
            };
            let sy = toward(target.1 - c.1);
            let mut d = None;
            if sy != 0 {
                d = std::iter::once((0, sy))
                    .chain((1..=SIDESTEP_STEPS).flat_map(|j| [-1, 1].map(|s| (s * j * STEP, sy))))
                    .find(|&d| clear(placed, members, d));
            }
            if d.is_none() {
                let sx = toward(target.0 - c.0);
                if sx != 0 && clear(placed, members, (sx, 0)) {
                    d = Some((sx, 0));
                }
            }
            if let Some(d) = d {
                for &m in members {
                    if let Some(p) = placed[m].as_mut() {
                        mv(p, d);
                    }
                }
                moved = true;
                moves += 1;
                let before = potential(c, target);
                let after = centre(placed, members).map_or(before, |c| potential(c, target));
                let why = if after >= before {
                    Some("the move did not lower its potential")
                } else if moves > bound {
                    Some("the moves passed the bound its termination argument gives")
                } else {
                    None
                };
                if let Some(why) = why {
                    return Err(EmitError::CompactionUnbounded {
                        reference: items[members[0]].part.reference.clone(),
                        dy_nm: after.0,
                        dx_nm: after.1,
                        moves,
                        bound,
                        why,
                    });
                }
            }
        }
        if !moved {
            return Ok(());
        }
    }
}

/// A group's potential, `(|dy|, |dx|)` from its keep-out box's centre `c` to
/// the target, compared lexicographically ([`compact`]).
fn potential(c: (i64, i64), target: (i64, i64)) -> (i64, i64) {
    ((target.1 - c.1).abs(), (target.0 - c.0).abs())
}

/// `AET-WO-1313d`: the most moves [`compact`] can make, from each group's
/// starting potential `(|dy0|, |dx0|)` and the core's width `w`.
///
/// Proof, from the termination argument:
/// - A move in y is taken only when `|dy| >= STEP`, and takes exactly one
///   `STEP` off `|dy|`, so a group makes at most `ny = |dy0| / STEP` of them.
/// - A move in x leaves `|dy|` alone and takes exactly one `STEP` off `|dx|`,
///   which is never below 0. So the moves in x number at most `|dx0| / STEP`
///   plus every step a move in y adds to `|dx|`.
/// - A move in y moves sideways by at most [`SIDESTEP_STEPS`] steps, so it
///   adds at most that many: the moves in x number at most
///   `|dx0| / STEP + ny * SIDESTEP_STEPS`.
/// - Also, the group's centre and the target (the MCU's courtyard centre)
///   both stay inside the core's x-range, which no move leaves, so
///   `|dx| <= w` after every move in y: the moves in x after each of the `ny`
///   number at most `w / STEP`, so they total at most
///   `|dx0| / STEP + ny * (w / STEP)`.
/// - Both bounds hold, so the smaller does. A group makes at most
///   `ny + |dx0| / STEP + ny * min(SIDESTEP_STEPS, w / STEP)` moves, and
///   compaction at most their sum. That is tighter than the work order's
///   `(ny + 1) * (w / STEP + 1)`, by this proof.
///
/// Every term comes from the geometry before the first move or from the move
/// rule itself; none is typed in for the bound.
fn move_bound(starts: impl Iterator<Item = (i64, i64)>, w: i64) -> u64 {
    let n = |v: i64| u64::try_from(v / STEP).unwrap_or(0);
    let per_y = n(w).min(n(SIDESTEP_STEPS * STEP));
    starts.map(|(dy, dx)| n(dy) + n(dx) + n(dy) * per_y).sum()
}

/// How far past the MCU's courtyard a pair's approach is kept clear, and how
/// far to each side of its outermost pins (`AET-WO-4300g` D5, lever 2): engine
/// choices, measured to route `pair-standin` around the MCU's support ring.
const APPROACH_DEPTH_NM: i64 = 5_000_000;
const APPROACH_SIDE_NM: i64 = 500_000;

/// For each side of the MCU that carries a declared pair's pins, the strip in
/// front of them: from the pins out past the courtyard by
/// [`APPROACH_DEPTH_NM`], as wide as the pins plus [`APPROACH_SIDE_NM`] each
/// way. A pair is routed first, whole, coupled on F.Cu; it leaves its pins
/// through this strip, so no part placed after the MCU takes it.
fn approaches(mcu: &Item<'_>, courtyard: Rect, pairs: &[[String; 2]]) -> Vec<Rect> {
    let mut by_side: BTreeMap<u8, Vec<(i64, i64)>> = BTreeMap::new();
    for net in pairs.iter().flatten() {
        for &(at, ref n) in mcu.pads.values() {
            if n != net && n.strip_prefix('/') != Some(net.as_str()) {
                continue;
            }
            let (x, y) = (ORIGIN.0 + at.0, ORIGIN.1 + at.1);
            let d = [
                (x - courtyard.x0, 0u8),
                (courtyard.x1 - x, 1),
                (y - courtyard.y0, 2),
                (courtyard.y1 - y, 3),
            ];
            let side = d.iter().min().map_or(0, |&(_, s)| s);
            by_side.entry(side).or_default().push((x, y));
        }
    }
    by_side
        .into_iter()
        .map(|(side, pins)| {
            let xs = pins.iter().map(|p| p.0);
            let ys = pins.iter().map(|p| p.1);
            let (lx, hx) = (xs.clone().min().unwrap_or(0), xs.max().unwrap_or(0));
            let (ly, hy) = (ys.clone().min().unwrap_or(0), ys.max().unwrap_or(0));
            let s = APPROACH_SIDE_NM;
            match side {
                0 => Rect {
                    x0: courtyard.x0 - APPROACH_DEPTH_NM,
                    y0: ly - s,
                    x1: lx,
                    y1: hy + s,
                },
                1 => Rect {
                    x0: hx,
                    y0: ly - s,
                    x1: courtyard.x1 + APPROACH_DEPTH_NM,
                    y1: hy + s,
                },
                2 => Rect {
                    x0: lx - s,
                    y0: courtyard.y0 - APPROACH_DEPTH_NM,
                    x1: hx + s,
                    y1: ly,
                },
                _ => Rect {
                    x0: lx - s,
                    y0: hy,
                    x1: hx + s,
                    y1: courtyard.y1 + APPROACH_DEPTH_NM,
                },
            }
        })
        .collect()
}

/// An anchored part (`AET-WO-4300d2` §1.3), placed at whichever of the four
/// right angles brings its pads nearest the IC pads they serve: for each
/// angle, the free spot nearest the origin that would put each own pad, on
/// average, on its IC pad; then the angle with the least sum of squared
/// centre distances, ties to the smaller angle.
fn place_anchored(
    item: &Item<'_>,
    ic: &Item<'_>,
    at: (i64, i64),
    a: &schematic::Anchor,
    taken: &[(Rect, i64)],
    no_spot: &dyn Fn(&str) -> EmitError,
) -> Result<Placed, EmitError> {
    let reference = &item.part.reference;
    let mut pairs = Vec::new();
    for (own, theirs) in &a.pads {
        let (mine, _) = item
            .pads
            .get(own)
            .ok_or_else(|| internal(reference, format!("anchored by pad {own}, which it lacks")))?;
        let (pin, _) = ic.pads.get(theirs).ok_or_else(|| {
            internal(
                reference,
                format!(
                    "anchored to {} pad {theirs}, which it lacks",
                    ic.part.reference
                ),
            )
        })?;
        pairs.push((*mine, (at.0 + pin.0, at.1 + pin.1)));
    }
    let n = i64::try_from(pairs.len().max(1)).unwrap_or(1);
    let mut best: Option<(i128, Placed)> = None;
    for theta in [0u16, 90, 180, 270] {
        let g = geometry_at(&item.fp, reference, theta)?;
        let turned: Vec<_> = pairs
            .iter()
            .map(|&(mine, pin)| (route::rotate(theta, mine), pin))
            .collect();
        let ideal = turned
            .iter()
            .fold((0, 0), |s, &(m, p)| (s.0 + p.0 - m.0, s.1 + p.1 - m.1));
        let (kx, ky) = g.keep.centre();
        let target = (ideal.0 / n + kx, ideal.1 / n + ky);
        let Some(origin) = spot(g, target, taken) else {
            continue;
        };
        let score: i128 = turned
            .iter()
            .map(|&(m, p)| {
                let dx = i128::from(origin.0 + m.0 - p.0);
                let dy = i128::from(origin.1 + m.1 - p.1);
                dx * dx + dy * dy
            })
            .sum();
        if best.as_ref().is_none_or(|(s, _)| score < *s) {
            best = Some((
                score,
                Placed {
                    reference: reference.clone(),
                    origin,
                    rotation: theta,
                    courtyard: g.courtyard.shift(origin),
                    keep: g.keep.shift(origin),
                },
            ));
        }
    }
    best.map(|(_, p)| p).ok_or_else(|| no_spot(reference))
}

/// The connectors, on the edges `plan` names (`AET-WO-4300f`, ruled D7: a
/// side-entry header at rotation 0 takes its cable toward +y; `AET-WO-1313`:
/// the left and right edges at 270 and 90, cable out). Each edge's row is
/// laid out in that edge's own frame, the board turned so the edge is the
/// bottom: in reference order, in one row centred on every part already
/// placed, each keep-out box `gap` from the next and [`IC_GAP_NM`] from
/// every box inside. The edge is the first [`SNAP`] line that leaves
/// [`MARGIN_NM`] past the other parts and lets every connector sit there:
/// each courtyard's cable side is within one [`SNAP`] of the edge and inside
/// it, and every pad keeps [`route::EDGE_NM`] from it. The housing body
/// (`F.Fab`) sits about 0.8 mm inside, by the courtyard's own clearance.
/// Returns the edges set; none with no connector.
fn place_connectors(
    items: &[Item<'_>],
    placed: &mut [Option<Placed>],
    plan: EdgePlan,
    rank: Option<&[usize]>,
    skip: &[usize],
    board: Option<Rect>,
) -> Result<Edges, EmitError> {
    let (mut sides, gap) = connector_edges(items, plan, rank);
    sides.retain(|(i, _)| !skip.contains(i));
    let mut edges = Edges::default();
    if sides.is_empty() {
        return Ok(edges);
    }
    // Inside an envelope, the parts the placer placed: a fixed part (a hole
    // in a corner) is the frame's to judge, not the row's to clear.
    let core = placed
        .iter()
        .enumerate()
        .filter(|(i, _)| board.is_none() || !skip.contains(i))
        .filter_map(|(_, p)| p.as_ref())
        .map(|p| p.keep)
        .reduce(Rect::union)
        .ok_or_else(|| EmitError::Internal("connectors with no other part".into()))?;
    let down = |v: i64| v.div_euclid(SNAP) * SNAP;
    let up = |v: i64| -((-v).div_euclid(SNAP) * SNAP);
    // `AET-WO-4300k` (4): each connector's opening, from its row (cited by
    // the drawing's page), goes on the edge. A row opening toward -y is
    // placed by its geometry turned 180 degrees, so the frame's +y is its
    // opening, and drawn at the edge's rotation plus 180.
    let mut frame: BTreeMap<usize, (Geometry, u16)> = BTreeMap::new();
    for &(i, _) in &sides {
        let item = &items[i];
        let Some(o) = aethelgard_ir::connectors::opening(&item.part.value) else {
            return Err(internal(
                &item.part.reference,
                format!(
                    "`{}` has no opening in the connector tables",
                    item.part.value
                ),
            ));
        };
        let turn = match o.toward {
            aethelgard_ir::connectors::Toward::PlusY => 0u16,
            aethelgard_ir::connectors::Toward::MinusY => 180,
        };
        let g = if turn == 0 {
            item.geometry
        } else {
            geometry_at(&item.fp, &item.part.reference, turn)?
        };
        frame.insert(i, (g, turn));
    }
    for rot in [0u16, 90, 270] {
        let row: Vec<usize> = sides
            .iter()
            .filter(|&&(_, r)| r == rot)
            .map(|&(i, _)| i)
            .collect();
        if row.is_empty() {
            continue;
        }
        // The frame: a board point p is rotate(360 - rot, p) in it, and a
        // frame point q is rotate(rot, q) on the board.
        let back = (360 - rot) % 360;
        let turned = |r: Rect| {
            let a = route::rotate(back, (r.x0, r.y0));
            let b = route::rotate(back, (r.x1, r.y1));
            Rect {
                x0: a.0.min(b.0),
                y0: a.1.min(b.1),
                x1: a.0.max(b.0),
                y1: a.1.max(b.1),
            }
        };
        let fcore = turned(core);
        let mut edge = up(fcore.y1 + MARGIN_NM);
        for &i in &row {
            let g = frame[&i].0;
            if g.keep.y1 > g.courtyard.y1 {
                return Err(internal(
                    &items[i].part.reference,
                    "silkscreen below the courtyard would cross the board edge",
                ));
            }
            edge = edge.max(up(up(fcore.y1 + IC_GAP_NM - g.keep.y0) + g.courtyard.y1));
        }
        let width = row
            .iter()
            .map(|&i| frame[&i].0.keep.x1 - frame[&i].0.keep.x0 + gap)
            .sum::<i64>()
            - gap;
        let mut x = fcore.centre().0 - width / 2;
        // `AET-WO-1325`: inside an envelope the edge is the outline's own,
        // which must leave the row its room past the parts, and the row
        // lies along it, inside its margins
        if let Some(fb) = board.map(turned) {
            let unreachable = |why: String| EmitError::EnvelopeUnreachable {
                reference: items.get(row[0]).map(|it| it.part.reference.clone()),
                why,
            };
            if fb.y1 < edge {
                return Err(unreachable(format!(
                    "the connectors' row needs {} mm from the parts to its edge, and the outline leaves {}",
                    mm(edge - fcore.y1),
                    mm(fb.y1 - fcore.y1)
                )));
            }
            if width > fb.x1 - fb.x0 - 2 * MARGIN_NM {
                return Err(unreachable(format!(
                    "the connectors' row is {} mm long, more than its edge less its margins",
                    mm(width)
                )));
            }
            edge = fb.y1;
            x = x.clamp(fb.x0 + MARGIN_NM, fb.x1 - MARGIN_NM - width);
        }
        for &i in &row {
            let (item, (g, turn)) = (&items[i], frame[&i]);
            let at = (up(x - g.keep.x0), down(edge - g.courtyard.y1));
            // belt-and-suspenders: every vendored connector's pads sit inside its
            // courtyard by more than EDGE_NM, so no shipped part trips this (a
            // mutation that loosens it survives); a footprint added later might.
            for pad in item.fp.children("pad") {
                let r = pad_box(pad, &item.part.reference)?;
                let r = if turn == 0 {
                    r
                } else {
                    Rect {
                        x0: -r.x1,
                        y0: -r.y1,
                        x1: -r.x0,
                        y1: -r.y0,
                    }
                };
                if at.1 + r.y1 + route::EDGE_NM > edge {
                    return Err(internal(
                        &item.part.reference,
                        format!(
                            "pad {} would be nearer the edge than {} nm",
                            pad.arg(1).unwrap_or(""),
                            route::EDGE_NM
                        ),
                    ));
                }
            }
            let origin = route::rotate(rot, at);
            let rotation = (rot + turn) % 360;
            let turned = geometry_at(&item.fp, &item.part.reference, rotation)?;
            placed[i] = Some(Placed {
                reference: item.part.reference.clone(),
                origin,
                rotation,
                courtyard: turned.courtyard.shift(origin),
                keep: turned.keep.shift(origin),
            });
            x = at.0 + g.keep.x1 + gap;
        }
        let e = route::rotate(rot, (0, edge));
        match rot {
            0 => edges.bottom = Some(e.1),
            90 => edges.right = Some(e.0),
            _ => edges.left = Some(e.0),
        }
    }
    Ok(edges)
}

/// A pad's box relative to its footprint's origin, from its `at` and `size`.
/// A rotated pad is refused: the box would be wrong.
fn pad_box(pad: &Sx, reference: &str) -> Result<Rect, EmitError> {
    let at = pad
        .child("at")
        .ok_or_else(|| internal(reference, "a pad without `at`"))?;
    if at.arg(3).is_some_and(|a| a != "0") {
        return Err(internal(reference, "a rotated pad"));
    }
    let (x, y) = xy(at, reference)?;
    let size = pad
        .child("size")
        .ok_or_else(|| internal(reference, "a pad without `size`"))?;
    let (w, h) = xy(size, reference)?;
    Ok(Rect {
        x0: x - w / 2,
        y0: y - h / 2,
        x1: x + w - w / 2,
        y1: y + h - h / 2,
    })
}

/// The first origin, in rings out from `target`, where `g`'s keep-out box
/// clears every box in `taken` by [`GAP_NM`]. Within a ring, candidates go
/// by squared distance, then y, then x.
fn spot(g: Geometry, target: (i64, i64), taken: &[(Rect, i64)]) -> Option<(i64, i64)> {
    let (cx, cy) = g.keep.centre();
    let snap = |v: i64| v.div_euclid(SNAP) * SNAP;
    for r in 0..=RINGS {
        let mut ring: Vec<(i64, i64)> = Vec::new();
        for d in -r..=r {
            ring.extend([(d, -r), (d, r)]);
            if d != -r && d != r {
                ring.extend([(-r, d), (r, d)]);
            }
        }
        ring.sort_by_key(|&(dx, dy)| (dx * dx + dy * dy, dy, dx));
        ring.dedup();
        for (dx, dy) in ring {
            let origin = (
                snap(target.0 + dx * STEP - cx),
                snap(target.1 + dy * STEP - cy),
            );
            let keep = g.keep.shift(origin);
            if taken.iter().all(|&(t, gap)| !t.overlaps(keep.grow(gap))) {
                return Some(origin);
            }
        }
    }
    None
}

fn uuid_sx(key: &str) -> Sx {
    Sx::List(vec![Sx::atom("uuid"), Sx::str(schematic::uuid(key))])
}

fn at_sx(head: &str, (x, y): (i64, i64)) -> Sx {
    Sx::node(head, &[&mm(x), &mm(y)])
}

/// Every `(uuid …)` under `sx`, derived from `key` and its order.
fn rekey(sx: &mut Sx, key: &str, n: &mut usize) {
    if sx.head() == Some("uuid") {
        *n += 1;
        *sx = uuid_sx(&format!("{key}/item/{n}"));
        return;
    }
    if let Some(items) = sx.items_mut() {
        for c in items {
            rekey(c, key, n);
        }
    }
}

/// The footprint as the board holds it.
fn footprint(
    project: &str,
    item: &Item<'_>,
    origin: (i64, i64),
    rotation: u16,
) -> Result<Sx, EmitError> {
    let part = item.part;
    let key = format!("{project}/footprint/{}", part.reference);
    let sym = library::symbol(part.lib_id)?;
    let fields: Vec<(&str, &str)> = sym
        .children("property")
        .filter(|p| !library::private(p))
        .filter_map(|p| Some((p.arg(1)?, p.arg(2).unwrap_or(""))))
        .filter(|(name, _)| !matches!(*name, "Reference" | "Value" | "Footprint"))
        .collect();
    let lib_props: BTreeSet<&str> = item
        .fp
        .children("property")
        .filter_map(|p| p.arg(1))
        .collect();
    let mut out = vec![
        Sx::atom("footprint"),
        Sx::str(part.footprint.clone()),
        Sx::List(vec![Sx::atom("layer"), Sx::str("F.Cu")]),
        uuid_sx(&key),
        match rotation {
            0 => at_sx("at", origin),
            r => Sx::node("at", &[&mm(origin.0), &mm(origin.1), &r.to_string()]),
        },
    ];
    // F17: written on `F.Fab` after placement, whose keep-out box still holds
    // the text where the library puts it, so no part moves for it.
    let fab = descends_onto_own_silk(&item.fp, &part.reference)?;
    let body = item.fp.items().get(2..).unwrap_or(&[]);
    let last_prop = body
        .iter()
        .rposition(|c| c.head() == Some("property"))
        .ok_or_else(|| internal(&part.reference, "a footprint without properties"))?;
    let mut n = 0;
    let mut dnp_written = false;
    for (index, child) in body.iter().enumerate() {
        let mut c = child.clone();
        match child.head() {
            Some("version" | "generator" | "generator_version" | "layer") => continue,
            // A footprint's zone stands in board coordinates in a board file,
            // where its library file has it about the footprint's origin
            // (measured, `AET-WO-1310` D4: written unshifted, KiCad read the
            // ICM-20948's keepout at the board's origin and reported
            // `lib_footprint_mismatch`). It turns with the footprint by the
            // same `route::rotate` its pads do (`AET-WO-4400d` D2, replacing
            // the refusal of a turned zone; the tier-2
            // `a_turned_keepout_is_where_kicad_draws_it` holds it).
            // A part drawn but not fitted carries KiCad's `dnp` flag in its
            // footprint's attributes (`AET-WO-4300j` D7), as its symbol
            // carries `(dnp yes)`: KiCad's parity check holds the two equal.
            Some("attr") if part.dnp => {
                if let Some(items) = c.items_mut() {
                    items.push(Sx::atom("dnp"));
                    dnp_written = true;
                }
            }
            Some("zone") => to_board(&mut c, origin, rotation, &part.reference)?,
            Some("fp_text") if rotation != 0 => turn(&mut c, rotation, &part.reference)?,
            Some("property") => {
                if rotation != 0 {
                    turn(&mut c, rotation, &part.reference)?;
                }
                let text = match child.arg(1) {
                    Some("Reference") => Some(part.reference.as_str()),
                    Some("Value") => Some(part.value.as_str()),
                    Some(name) => fields.iter().find(|(f, _)| *f == name).map(|(_, v)| *v),
                    None => None,
                };
                if let (Some(text), Some(items)) = (text, c.items_mut()) {
                    items[2] = Sx::str(text);
                }
                if fab && child.arg(1) == Some("Reference") {
                    on_fab(&mut c);
                }
            }
            Some("pad") => {
                let number = child.arg(1).unwrap_or("");
                if rotation != 0 {
                    turn(&mut c, rotation, &part.reference)?;
                }
                if let Some((_, net)) = item.pads.get(number)
                    && let Some(items) = c.items_mut()
                {
                    let net = Sx::List(vec![Sx::atom("net"), Sx::str(net.clone())]);
                    match items.iter().position(|i| i.head() == Some("uuid")) {
                        Some(u) => items.insert(u, net),
                        None => items.push(net),
                    }
                }
            }
            _ => {}
        }
        rekey(&mut c, &key, &mut n);
        out.push(c);
        if index == last_prop {
            for (i, (name, value)) in fields.iter().enumerate() {
                if lib_props.contains(name) {
                    continue;
                }
                out.push(Sx::List(vec![
                    Sx::atom("property"),
                    Sx::str(*name),
                    Sx::str(*value),
                    Sx::node("at", &["0", "0", "0"]),
                    Sx::List(vec![Sx::atom("layer"), Sx::str("F.Fab")]),
                    Sx::node("hide", &["yes"]),
                    uuid_sx(&format!("{key}/field/{i}")),
                    Sx::List(vec![
                        Sx::atom("effects"),
                        Sx::List(vec![
                            Sx::atom("font"),
                            Sx::node("size", &["1", "1"]),
                            Sx::node("thickness", &["0.15"]),
                        ]),
                    ]),
                ]));
            }
            out.push(Sx::List(vec![
                Sx::atom("path"),
                Sx::str(format!(
                    "/{}",
                    schematic::symbol_uuid(project, &part.reference)
                )),
            ]));
            out.push(Sx::List(vec![Sx::atom("sheetname"), Sx::str("/")]));
            out.push(Sx::List(vec![
                Sx::atom("sheetfile"),
                Sx::str(format!("{project}.kicad_sch")),
            ]));
        }
    }
    // belt-and-suspenders: every vendored SMD footprint carries `attr`, so
    // no test reaches this; one without would put a fitted pad under a
    // `dnp` symbol, which KiCad's parity check refuses at DRC (tier 2).
    if part.dnp && !dnp_written {
        return Err(internal(
            &part.reference,
            "a footprint without `attr` to mark `dnp`",
        ));
    }
    Ok(Sx::List(out))
}

use aethelgard_ir::names::reference_key;

/// Each part's footprint, pads and geometry.
fn items(parts: &[Part]) -> Result<Vec<Item<'_>>, EmitError> {
    let mut keys = BTreeMap::new();
    for part in parts {
        if let Some(other) = keys.insert(reference_key(&part.reference), &part.reference) {
            let mut pair = [other.as_str(), part.reference.as_str()];
            pair.sort();
            return Err(EmitError::DuplicateReference(pair.join(" and ")));
        }
    }
    let mut out = Vec::new();
    for part in parts {
        let mut fp = library::footprint(&part.footprint)?;
        // The MCU's own reference too, when its support network rings it: on
        // the silkscreen, its box above the top row of pins pushed that row's
        // capacitors 2.49 mm out (`AET-WO-4300g` §3, measured).
        let rings = parts.iter().any(|x| anchored_to(x, &part.reference));
        // A connector turned 180 degrees to put its opening on the edge
        // (`AET-WO-4300k` (4)): a footprint whose reference text sits past its
        // courtyard at the opening's end (the XT30PW-M's, at y -14.5 against
        // -13.6) would print it across the edge.
        let turned = schematic::is_connector(part)
            && aethelgard_ir::connectors::opening(&part.value)
                .is_some_and(|o| o.toward == aethelgard_ir::connectors::Toward::MinusY);
        // A mounting hole sits by the edge, where its reference, above it on
        // the silkscreen, would be clipped (`AET-WO-1325`, measured: KiCad's
        // `silk_edge_clearance` on H1 at 4 mm from a corner).
        if part.owner.as_ref().is_some_and(|o| o.anchor.is_some())
            || (rings && part.lib_id == schematic::MCU)
            || turned
            || part.lib_id == schematic::MOUNTING_HOLE
        {
            reference_on_fab(&mut fp);
        }
        let nets = pin_nets(part)?;
        let rotation = match &part.seat {
            Some(seat) => seat_rotation(&fp, seat, &part.reference)?,
            None => module_regulator_turn(parts, part, &fp)?.unwrap_or(0),
        };
        let mut pads = BTreeMap::new();
        let mut numbers = BTreeSet::new();
        for pad in fp.children("pad") {
            let number = pad.arg(1).unwrap_or("");
            numbers.insert(number.to_owned());
            if let Some(net) = nets.get(number) {
                let at = pad
                    .child("at")
                    .ok_or_else(|| internal(&part.reference, "a pad without `at`"))?;
                let at = route::rotate(rotation, xy(at, &part.reference)?);
                pads.insert(number.to_owned(), (at, net.clone()));
            }
        }
        if let Some(missing) = nets.keys().find(|n| !numbers.contains(*n)) {
            return Err(internal(
                &part.reference,
                format!("pin {missing} has no pad in {}", part.footprint),
            ));
        }
        if radio_row(&part.footprint).is_some() && rotation != 0 {
            return Err(internal(&part.reference, "a turned radio module"));
        }
        out.push(Item {
            geometry: geometry_at(&fp, &part.reference, rotation)?,
            rotation,
            part,
            fp,
            pads,
        });
    }
    Ok(out)
}

/// `AET-WO-4411` (a): the turn of a radio module's regulator, an IC the
/// module owns, that points the pin its largest anchored part (a buck's
/// inductor, on its switch node) serves away from the module, toward the
/// board's left ([`radio_corner`] sets the module at the right), so that
/// part has the open board beside it and the input side, held by the IC's
/// reserve, faces the module. `None` for every other part.
fn module_regulator_turn(parts: &[Part], part: &Part, fp: &Sx) -> Result<Option<u16>, EmitError> {
    let Some(o) = part.owner.as_ref().filter(|o| o.anchor.is_none()) else {
        return Ok(None);
    };
    if !is_ic(part)
        || !parts
            .iter()
            .any(|m| m.reference == o.ic && radio_row(&m.footprint).is_some())
    {
        return Ok(None);
    }
    let mut largest: Option<(i64, &str)> = None;
    for x in parts.iter().filter(|x| anchored_to(x, &part.reference)) {
        let c = geometry(&library::footprint(&x.footprint)?, &x.reference)?.courtyard;
        let area = (c.x1 - c.x0) * (c.y1 - c.y0);
        let pad = x
            .owner
            .as_ref()
            .and_then(|o| o.anchor.as_ref())
            .and_then(|a| a.pads.first());
        if let Some((_, theirs)) = pad
            && largest.is_none_or(|(a, _)| area > a)
        {
            largest = Some((area, theirs.as_str()));
        }
    }
    let Some((_, number)) = largest else {
        return Ok(None);
    };
    let at = fp
        .children("pad")
        .find(|p| p.arg(1) == Some(number))
        .and_then(|p| p.child("at"))
        .ok_or_else(|| internal(&part.reference, format!("no pad {number}")))?;
    let at = xy(at, &part.reference)?;
    Ok([0u16, 90, 180, 270]
        .into_iter()
        .min_by_key(|&r| route::rotate(r, at).0))
}

/// The turn that puts an IMU's cited axes where its seat declares them
/// (`AET-WO-4400d`), or `ImuRotationUnplaceable`. The part's +Z is out of
/// its top and every footprint sits on F.Cu, so Z must point up. Each axis
/// on the footprint runs from the package's centre (its pads' mean) to the
/// mean of the pins the parts table names for it, and must lie along one
/// footprint axis. In the board file seen from F.Cu (y down), forward is the
/// declared edge, right is forward turned clockwise, and with Z up, Y = Z × X
/// is X turned a quarter counter-clockwise, `route::rotate(90, X)`. The turn
/// is the right angle that takes both footprint axes to those directions.
fn seat_rotation(fp: &Sx, seat: &schematic::Seat, reference: &str) -> Result<u16, EmitError> {
    use aethelgard_ir::orientation::{Edge, Toward};
    let o = seat.orientation;
    let unplaceable = |why: String| EmitError::ImuRotationUnplaceable {
        reference: reference.to_owned(),
        x: o.x.name(),
        z: o.z.name(),
        why,
    };
    if o.z != Toward::Up {
        return Err(unplaceable(
            "the part's +Z is out of its top and this engine places every footprint on F.Cu, so Z points up".into(),
        ));
    }
    let mut centres = BTreeMap::new();
    for pad in fp.children("pad") {
        let at = pad
            .child("at")
            .ok_or_else(|| internal(reference, "a pad without `at`"))?;
        centres.insert(pad.arg(1).unwrap_or("").to_owned(), xy(at, reference)?);
    }
    let mean = |pts: &[(i64, i64)]| {
        let n = i64::try_from(pts.len().max(1)).unwrap_or(1);
        let (x, y) = pts.iter().fold((0, 0), |s, p| (s.0 + p.0, s.1 + p.1));
        (x / n, y / n)
    };
    let all: Vec<(i64, i64)> = centres.values().copied().collect();
    let centre = mean(&all);
    let along = |pins: &[String], axis: &str| -> Result<(i64, i64), EmitError> {
        let mut pts = Vec::new();
        for pin in pins {
            pts.push(*centres.get(pin).ok_or_else(|| {
                unplaceable(format!(
                    "the part's {axis} axis names pin {pin}, which its footprint has no pad for"
                ))
            })?);
        }
        let (x, y) = mean(&pts);
        match (x - centre.0, y - centre.1) {
            (dx, 0) if dx != 0 => Ok((dx.signum(), 0)),
            (0, dy) if dy != 0 => Ok((0, dy.signum())),
            _ => Err(unplaceable(format!(
                "the part's {axis} axis (pins {}) does not lie along one footprint axis",
                pins.join(", ")
            ))),
        }
    };
    let fx = along(&seat.x_toward_pins, "X")?;
    let fy = along(&seat.y_toward_pins, "Y")?;
    let forward = match seat.forward {
        Edge::Top => (0, -1),
        Edge::Right => (1, 0),
        Edge::Bottom => (0, 1),
        Edge::Left => (-1, 0),
    };
    let right = (-forward.1, forward.0);
    let want_x = match o.x {
        Toward::Forward => forward,
        Toward::Aft => (-forward.0, -forward.1),
        Toward::Right => right,
        Toward::Left => (-right.0, -right.1),
        Toward::Up | Toward::Down => {
            return Err(unplaceable(
                "X up or down would stand the part on its edge, which this engine does not place"
                    .into(),
            ));
        }
    };
    let want_y = route::rotate(90, want_x);
    [0u16, 90, 180, 270]
        .into_iter()
        .find(|&t| route::rotate(t, fx) == want_x && route::rotate(t, fy) == want_y)
        .ok_or_else(|| {
            unplaceable(
                "the part's cited axes are not right-handed with +Z out of its footprint's top, so no turn on F.Cu agrees".into(),
            )
        })
}

/// Each `(xy x y)` under `sx`, turned by `rotation` and moved by `origin`:
/// a footprint zone's polygon from the library's coordinates to the board's.
fn to_board(
    sx: &mut Sx,
    origin: (i64, i64),
    rotation: u16,
    reference: &str,
) -> Result<(), EmitError> {
    if sx.head() == Some("xy") {
        let (x, y) = route::rotate(rotation, xy(sx, reference)?);
        *sx = at_sx("xy", (origin.0 + x, origin.1 + y));
        return Ok(());
    }
    for c in sx.items_mut().into_iter().flatten() {
        to_board(c, origin, rotation, reference)?;
    }
    Ok(())
}

/// An anchored part's reference text moves from the silkscreen to `F.Fab`
/// (`AET-WO-4300d2` §1.3): on the silkscreen it would hold the part's keep-out
/// box a text's width from the pin it must sit beside. The board's
/// fabrication notes and the placement file still name every reference.
fn reference_on_fab(fp: &mut Sx) {
    let Some(items) = fp.items_mut() else { return };
    for c in items.iter_mut() {
        if c.head() == Some("property") && c.arg(1) == Some("Reference") {
            on_fab(c);
        }
    }
}

/// A text's layer, set to `F.Fab`.
fn on_fab(text: &mut Sx) {
    if let Some(fields) = text.items_mut() {
        for f in fields.iter_mut() {
            if f.head() == Some("layer") {
                *f = Sx::List(vec![Sx::atom("layer"), Sx::str("F.Fab")]);
            }
        }
    }
}

/// How far a glyph of KiCad 10.0.7's stroke font reaches below a capital's
/// foot, in thousandths of the font height (`AET-WO-4423` A1b, F24):
/// measured in the tools image from `pcbnew`'s drawn text shape at 1 mm with
/// a 0.15 mm stroke, against `H`. Every other printable ASCII glyph stops at
/// the capitals' foot.
fn descent(c: char) -> i64 {
    match c {
        'Q' | '_' => 95,
        ',' | ';' | '$' | '@' => 143,
        '#' | '\\' => 190,
        '/' => 238,
        '[' | ']' | '|' | 'g' | 'j' | 'p' | 'q' | 'y' => 333,
        '(' | ')' | '{' | '}' => 381,
        _ => 0,
    }
}

/// A capital's foot below its text's centre, in thousandths of the font
/// height (the same measurement).
const CAP_FOOT: i64 = 530;

/// Whether `reference`, as `fp`'s visible silkscreen reference, reaches one of
/// `fp`'s own silkscreen graphics below its capitals (`AET-WO-4423` A1b, F17).
/// KiCad's library places `REF**`, which has no glyph below the capitals'
/// foot, that close to a mark: the 2 x 2 mm WSON-6's pin-1 triangle is 0.05 mm
/// under it, and a `Q` or `_` over the triangle reaches 0.095 mm. The band
/// judged is the text's width as [`text_box`] takes it (every glyph an `m`),
/// from the capitals' foot to the deepest glyph's, on both sides of the
/// text's centre: KiCad turns a text to read upright, so either side may be
/// its foot. Judged about the footprint's origin, where the text and the
/// graphics turn together.
fn descends_onto_own_silk(fp: &Sx, reference: &str) -> Result<bool, EmitError> {
    let deepest = reference.chars().map(descent).max().unwrap_or(0);
    let field = fp.children("property").find(|p| {
        p.arg(1) == Some("Reference")
            && layer(p) == Some("F.SilkS")
            && p.child("hide").and_then(|h| h.arg(1)) != Some("yes")
    });
    let Some(field) = field.filter(|_| deepest > 0) else {
        return Ok(false);
    };
    let at = field
        .child("at")
        .ok_or_else(|| internal(reference, "a text without `at`"))?;
    let (x, y) = xy(at, reference)?;
    let font = field
        .child("effects")
        .and_then(|e| e.child("font"))
        .ok_or_else(|| internal(reference, "a text without a font"))?;
    let size = font
        .child("size")
        .ok_or_else(|| internal(reference, "a font without a size"))?;
    let (w, h) = xy(size, reference)?;
    let thick = font
        .child("thickness")
        .and_then(|t| t.arg(1))
        .and_then(sexpr::nm)
        .unwrap_or(h / 8);
    let chars = i64::try_from(reference.chars().count()).unwrap_or(i64::MAX / 4);
    let along = chars.saturating_mul(w) * 2 / 3 + thick;
    let (near, far) = (h * CAP_FOOT / 1000, h * (CAP_FOOT + deepest) / 1000);
    let own = route::angle(at.arg(3)).ok_or_else(|| {
        internal(
            reference,
            format!("a text at angle {}", at.arg(3).unwrap_or("?")),
        )
    })?;
    let bands = [(near, far), (-far, -near)].map(|(a, b)| {
        if matches!(own % 360, 90 | 270) {
            Rect {
                x0: x + a,
                y0: y - along,
                x1: x + b,
                y1: y + along,
            }
        } else {
            Rect {
                x0: x - along,
                y0: y + a,
                x1: x + along,
                y1: y + b,
            }
        }
    });
    for item in fp.items() {
        if matches!(
            item.head(),
            Some("fp_line" | "fp_rect" | "fp_poly" | "fp_arc" | "fp_circle")
        ) && layer(item) == Some("F.SilkS")
        {
            let g = graphic_box(item, reference, 0)?;
            if bands.iter().any(|b| b.overlaps(g)) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// The placed board: what `write` emits, for tests and the outline.
pub struct Layout {
    pub placed: Vec<Placed>,
    pub outline: Rect,
    /// `(reference, pad number) → net` for every pad that carries one.
    pub pad_nets: BTreeMap<(String, String), String>,
    /// A declared power ground's region, a union of rectangles
    /// (`AET-WO-4415` h2, [`power_strip`]); empty with none.
    pub region: Vec<Rect>,
}

/// A part the caller places itself (`AET-WO-1308` §1.5): its reference, its
/// origin and its rotation. Every other part is placed by [`place`] first.
pub type Move = (String, (i64, i64), u16);

/// How many reseeded canonical ranks [`layout_of`] tries, after the first
/// placement, when that placement misses a declared bound (`AET-WO-1317`).
/// Eight, frozen before the held-out runs: on the one-part-removed sweep over
/// Sentinel-03's bounded variants it removed as many cases as sixteen (its
/// FEEDBACK §3).
const RESEEDS: u64 = 8;

/// The placement and its outline. Under a declared bound, when the placement
/// misses it (`AET-WO-1317`), the placer tries again with the canonical rank
/// reseeded ([`canonical_rank`]), seeds 1 to [`RESEEDS`] in turn, and keeps
/// the first that fits. A placement that fits the first time is the one
/// returned, so no board that fits today moves. Removing a part re-rolls
/// every colour tie the rank breaks by hash, and a greedy placer turns a
/// re-rolled order into an outline some millimetres wider or narrower
/// (FEEDBACK §2); a reseeded rank re-rolls those ties with nothing removed.
/// A seed is a number, never a name, so no reference decides (`AET-WO-1313c`).
///
/// When no seed fits, the refusal names the least-over attempt (the larger
/// overrun, then the sum, then the earlier seed): the placer's best outline.
/// Any other refusal, on any attempt, is returned as it is.
///
/// It returns the seed of the layout too (`AET-WO-4431`: the placement
/// search goes on from the next).
fn layout_seeded(
    items: &[Item<'_>],
    moves: &[Move],
    pairs: &[[String; 2]],
    bound: Option<OutlineBound>,
    power: Option<&str>,
    frame: Option<&Frame>,
) -> Result<(Layout, u64), EmitError> {
    let over = |e: &EmitError| match *e {
        EmitError::OutlineUnreachable {
            over_um_w,
            over_um_h,
            ..
        } => Some((over_um_w.max(over_um_h), over_um_w + over_um_h)),
        _ => None,
    };
    // `AET-WO-1325`: inside an envelope, a placement that leaves a part no
    // room is tried again as a missed bound is; the first such refusal is
    // kept when no seed fits.
    let retry =
        |e: &EmitError| over(e).is_some() || matches!(e, EmitError::EnvelopeUnreachable { .. });
    let mut best = match attempt(items, moves, pairs, bound, 0, power, frame) {
        Err(e) if retry(&e) => e,
        done => return done.map(|l| (l, 0)),
    };
    for seed in 1..=RESEEDS {
        match attempt(items, moves, pairs, bound, seed, power, frame) {
            Err(e) if retry(&e) => {
                if over(&e) < over(&best) {
                    best = e;
                }
            }
            done => return done.map(|l| (l, seed)),
        }
    }
    Err(best)
}

/// [`layout_seeded`]'s layout alone: the tests' path.
#[cfg(test)]
fn layout_of(
    items: &[Item<'_>],
    moves: &[Move],
    pairs: &[[String; 2]],
    bound: Option<OutlineBound>,
    power: Option<&str>,
    frame: Option<&Frame>,
) -> Result<Layout, EmitError> {
    layout_seeded(items, moves, pairs, bound, power, frame).map(|(l, _)| l)
}

/// A declared power ground `net`'s group (`AET-WO-4415` h2, DESIGN §3): each
/// part with a pad on it and none on `GND`, and each part an IC of those
/// owns; and its ties apart, each part but a connector on both nets. Both
/// empty with no power ground, so nothing the placer does changes.
fn power_group(items: &[Item<'_>], net: Option<&str>) -> (Vec<usize>, Vec<usize>) {
    let Some(net) = net else {
        return (Vec::new(), Vec::new());
    };
    let on = |i: usize, n: &str| items[i].pads.values().any(|(_, m)| m == n);
    let ties: Vec<usize> = (0..items.len())
        .filter(|&i| on(i, net) && on(i, aethelgard_ir::GND))
        .filter(|&i| !schematic::is_connector(items[i].part))
        .collect();
    let mut group: Vec<usize> = (0..items.len())
        .filter(|&i| on(i, net) && !on(i, aethelgard_ir::GND))
        .collect();
    let ics: Vec<&str> = group
        .iter()
        .filter(|&&i| is_ic(items[i].part))
        .map(|&i| items[i].part.reference.as_str())
        .collect();
    // a tie is placed in its gap, even when a member IC owns it
    let owned: Vec<usize> = (0..items.len())
        .filter(|i| !group.contains(i) && !ties.contains(i))
        .filter(|&i| {
            let o = items[i].part.owner.as_ref();
            o.is_some_and(|o| ics.contains(&o.ic.as_str()))
        })
        .collect();
    group.extend(owned);
    group.sort_unstable();
    (group, ties)
}

/// How tall a band a power ground's block is laid out in, centred on its
/// first IC (`AET-WO-4415` h2, PROBE-h2e.md): every other part of the block
/// is kept inside it, so the block lies flat with the input's parts at one
/// end, and [`power_strip`] turns it upright with them toward the input's
/// connector. 22 mm is the narrowest band at which Sentinel-03's buck keeps
/// the copper its junction screen needs: at 18 and 20 mm its pour was 1,361
/// to 1,472 mm² against 1,500 (`BuckPourShort`). A pour limit, not a loop
/// rule; each part's loop rule still places it ([`place_anchored`]).
const POWER_BAND_NM: i64 = 22_000_000;

/// The keep-outs above and below a power ground's band ([`POWER_BAND_NM`])
/// about `y`.
fn power_band(y: i64) -> [(Rect, i64); 2] {
    let far = FAR_NM;
    let half = POWER_BAND_NM / 2;
    [
        (
            Rect {
                x0: -far,
                y0: -far,
                x1: far,
                y1: y - half,
            },
            0,
        ),
        (
            Rect {
                x0: -far,
                y0: y + half,
                x1: far,
                y1: far,
            },
            0,
        ),
    ]
}

/// A power ground's strip (`AET-WO-4415` h2, ruled 2026-12-08T05:15Z:
/// probe e's layout), the group placed after the rest in its band
/// and every other part and connector already placed:
/// - the group's parts but its connectors (the block) turned upright about
///   its centre on the grid, the end its parts on the battery's net lie at
///   (the input's bulk and a battery-fed regulator's input capacitors, ICs
///   aside) to the north, toward the input's connector; with none there, a
///   right angle when that narrows it;
/// - the input's connector above the block and the other connectors (ports)
///   below it, each opening on the west edge, [`IC_GAP_NM`] from the block;
/// - the group moved beyond every other part's west side, a gap apart wide
///   enough for the ties at [`GAP_NM`] each side ([`IC_GAP_NM`] each side
///   of the widest), level with the rest's centre, and each tie placed in
///   that gap.
///
/// The region is the strip, from the west edge to the middle of the gap. A
/// group always holds a part but a connector: a member regulator, or the
/// input's bulk capacitor or clamp, which `validate` requires
/// (`BatteryInputUndamped`).
fn power_strip(
    items: &[Item<'_>],
    placed: &mut [Option<Placed>],
    power: &[usize],
    ties: &[usize],
    first: Option<usize>,
    rank: Option<&[usize]>,
    radio: &[usize],
) -> Result<Strip, EmitError> {
    let conn = |i: usize| schematic::is_connector(items[i].part);
    let battery = |i: usize| aethelgard_ir::connectors::power_in(&items[i].part.value).is_some();
    let block: Vec<usize> = power.iter().copied().filter(|&i| !conn(i)).collect();
    let (input, ports): (Vec<usize>, Vec<usize>) = power
        .iter()
        .copied()
        .filter(|&i| conn(i))
        .partition(|&i| battery(i));
    let union = |placed: &[Option<Placed>], f: &dyn Fn(usize) -> bool| {
        (0..items.len())
            .filter(|&i| f(i))
            .filter_map(|i| placed[i].as_ref().map(|p| p.keep))
            .reduce(Rect::union)
    };
    let unplaced = || EmitError::Internal("a power ground's group part not placed".into());
    let in_set = |set: &[usize]| {
        let set = set.to_vec();
        move |i: usize| set.contains(&i)
    };
    let b = union(placed, &in_set(&block)).ok_or_else(unplaced)?;
    // the centre on the grid, so a turned origin stays on it: off it, a
    // turned via array leaves the drill grid (PROBE-h2e.md §1)
    let c = b.centre();
    let c = (c.0.div_euclid(SNAP) * SNAP, c.1.div_euclid(SNAP) * SNAP);
    let side: i64 = block
        .iter()
        .filter(|&&i| !is_ic(items[i].part))
        .filter(|&&i| {
            let on = |(_, n): &(_, String)| n == aethelgard_ir::power::BATTERY_NET;
            items[i].pads.values().any(on)
        })
        .filter_map(|&i| placed[i].as_ref())
        .map(|p| p.keep.centre().0 - c.0)
        .sum();
    // a turn of 270 degrees takes west to north, of 90 east
    let theta = match side.signum() {
        -1 => 270,
        1 => 90,
        _ if b.x1 - b.x0 > b.y1 - b.y0 => 90,
        _ => 0,
    };
    let turned = |i: usize, p: &Placed, c: (i64, i64), theta: u16| {
        let (rx, ry) = route::rotate(theta, (p.origin.0 - c.0, p.origin.1 - c.1));
        let origin = (c.0 + rx, c.1 + ry);
        let rotation = (p.rotation + theta) % 360;
        let g = geometry_at(&items[i].fp, &items[i].part.reference, rotation)?;
        Ok::<_, EmitError>(Placed {
            reference: p.reference.clone(),
            origin,
            rotation,
            courtyard: g.courtyard.shift(origin),
            keep: g.keep.shift(origin),
        })
    };
    for &i in block.iter().filter(|_| theta != 0) {
        let p = placed[i].as_ref().ok_or_else(unplaced)?;
        placed[i] = Some(turned(i, p, c, theta)?);
    }
    // each other IC the turn left at 180 or 270 degrees, with the parts it
    // owns, a further half turn about its origin: KiCad draws a reference
    // there upright, and SOT-23-5's then meets its pin-1 mark (`silk_overlap`,
    // measured on s024l's U12). The first IC's turn is the block's.
    for &k in block
        .iter()
        .filter(|&&k| is_ic(items[k].part) && Some(k) != first)
    {
        let ic = placed[k].clone().ok_or_else(unplaced)?;
        for &j in block.iter().filter(|_| ic.rotation >= 180) {
            let o = items[j].part.owner.as_ref();
            if j == k || o.is_some_and(|o| o.ic == ic.reference) {
                let p = placed[j].as_ref().ok_or_else(unplaced)?;
                placed[j] = Some(turned(j, p, ic.origin, 180)?);
            }
        }
    }
    let b = union(placed, &in_set(&block)).ok_or_else(unplaced)?;
    let mut west = (b.x0 - MARGIN_NM).div_euclid(SNAP) * SNAP;
    // the input's connector above the block, its opening on the west edge
    if !input.is_empty() {
        let core = Rect {
            x1: b.x0 + 1_000,
            y1: b.y0 + 1_000,
            ..b
        };
        let (mut sub, e, col) = alone(items, &input, EdgePlan::West, rank, core)?;
        let edge = e.left.ok_or_else(unplaced)?;
        let dy = (b.y0 - IC_GAP_NM - col.y1).div_euclid(SNAP) * SNAP;
        for &i in &input {
            let mut p = sub[i].take().ok_or_else(unplaced)?;
            shift(&mut p, (west - edge, dy));
            placed[i] = Some(p);
        }
    }
    // the group beyond the rest's west side, the ties' gap between
    let others = union(placed, &|i| {
        !power.contains(&i) && !ties.contains(&i) && !radio.contains(&i)
    })
    .ok_or_else(unplaced)?;
    let group = union(placed, &in_set(power)).ok_or_else(unplaced)?;
    let tie_w = ties
        .iter()
        .map(|&i| items[i].geometry.keep.x1 - items[i].geometry.keep.x0)
        .max()
        .unwrap_or(0);
    let gap = 2 * IC_GAP_NM + tie_w;
    let dx = (others.x0 - gap - group.x1).div_euclid(SNAP) * SNAP;
    let dy = (others.centre().1 - group.centre().1).div_euclid(SNAP) * SNAP;
    for &i in power.iter().filter(|i| !ports.contains(i)) {
        shift(placed[i].as_mut().ok_or_else(unplaced)?, (dx, dy));
    }
    west += dx;
    let east = (others.x0 - gap / 2).div_euclid(SNAP) * SNAP;
    // each tie in the gap, level with the group's centre
    let at = (others.x0 - gap / 2, group.centre().1 + dy);
    for &i in ties {
        let g = items[i].geometry;
        let taken: Vec<(Rect, i64)> = placed
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .filter_map(|(_, p)| p.as_ref().map(|p| (p.keep, GAP_NM)))
            .collect();
        let origin = spot(g, at, &taken)
            .ok_or_else(|| internal(&items[i].part.reference, "no free spot within a metre"))?;
        placed[i] = Some(Placed {
            reference: items[i].part.reference.clone(),
            origin,
            rotation: items[i].rotation,
            courtyard: g.courtyard.shift(origin),
            keep: g.keep.shift(origin),
        });
    }
    // the ports in one row on the bottom edge from the west edge, under the
    // core: the parts the lift may move first go above it, then the row sits
    // at the bottom the rest sets, lowered until it clears every part above
    // it by [`IC_GAP_NM`]
    let mut south = None;
    if !ports.is_empty() {
        let plan = EdgePlan::Bottom { gap: IC_GAP_NM };
        let core = Rect {
            x0: 0,
            y0: 0,
            x1: 1_000,
            y1: 1_000,
        };
        let order = port_rank(items, &ports, rank);
        let (mut sub, e, row) = alone(items, &ports, plan, Some(&order), core)?;
        let x = (west + MARGIN_NM - row.x0).div_euclid(SNAP) * SNAP;
        // over the row: east of the strip, on the board so far (the radio's
        // group is still apart above it), and up to the row's east end
        let over = Rect {
            x0: east,
            y0: others.y0,
            x1: row.x1 + x + IC_GAP_NM,
            y1: FAR_NM,
        };
        lift(items, placed, over)?;
        let rest =
            union(placed, &|i| !radio.contains(&i) && !ports.contains(&i)).ok_or_else(unplaced)?;
        let mut bottom = -((-(rest.y1 + MARGIN_NM)).div_euclid(SNAP) * SNAP);
        let d = (x, bottom - e.bottom.ok_or_else(unplaced)?);
        for &i in &ports {
            let mut p = sub[i].take().ok_or_else(unplaced)?;
            shift(&mut p, d);
            placed[i] = Some(p);
        }
        let above = |placed: &[Option<Placed>]| {
            ports
                .iter()
                .filter_map(|&i| placed[i].as_ref().map(|p| p.keep))
                .flat_map(|k| {
                    placed
                        .iter()
                        .enumerate()
                        .filter(|(j, _)| !ports.contains(j) && !radio.contains(j))
                        .filter_map(|(_, q)| q.as_ref())
                        .filter(move |q| q.keep.grow(IC_GAP_NM).overlaps(k))
                        .map(move |q| q.keep.y1 + IC_GAP_NM - k.y0)
                })
                .max()
        };
        while let Some(d) = above(placed).filter(|&d| d > 0) {
            let d = -((-d).div_euclid(SNAP) * SNAP);
            for &i in &ports {
                shift(placed[i].as_mut().ok_or_else(unplaced)?, (0, d));
            }
            bottom += d;
        }
        let row = union(placed, &in_set(&ports)).ok_or_else(unplaced)?;
        south = Some(Rect {
            x0: west,
            y0: (row.y0 - IC_GAP_NM / 2).div_euclid(SNAP) * SNAP,
            x1: (row.x1 + IC_GAP_NM / 2).div_euclid(SNAP) * SNAP,
            y1: bottom,
        });
    }
    Ok(Strip { west, east, south })
}

/// The port row's order (`AET-WO-4423` A0b, ruled 2026-12-15T04:55Z), as a
/// rank for [`alone`]: each port's place along the bottom edge, west to
/// east. A power ground's group is ranked apart by reference
/// ([`rank_apart`]), so the row was in reference order, and an order-only
/// renaming swapped ports of different widths (Sentinel-03's 4-pin J8 and a
/// 6-pin port). The row is by footprint first: the wider courtyard, then
/// the taller courtyard, then the more pads (the footprint's own, each
/// counted), each larger first. Only between footprints alike in all three
/// does `rank`, else the reference, decide, as before.
///
/// The residual limit: two geometrically identical footprints can still
/// swap under a renaming, as on the side edges today. The board is then the
/// same but for which name each of the two carries.
fn port_rank(items: &[Item<'_>], ports: &[usize], rank: Option<&[usize]>) -> Vec<usize> {
    let size = |i: usize| {
        let c = items[i].geometry.courtyard;
        (
            c.x1 - c.x0,
            c.y1 - c.y0,
            items[i].fp.children("pad").count(),
        )
    };
    let mut row = ports.to_vec();
    row.sort_by(|&a, &b| {
        size(b).cmp(&size(a)).then_with(|| match rank {
            Some(r) => r[a].cmp(&r[b]),
            None => items[a].part.reference.cmp(&items[b].part.reference),
        })
    });
    // every other part after the row (`alone` places the ports alone)
    let mut out = vec![usize::MAX; items.len()];
    for (k, i) in row.into_iter().enumerate() {
        out[i] = k;
    }
    out
}

/// `set`'s connectors placed by `plan` alone beside a stand-in `core`
/// (`AET-WO-4415` h2): the placements, the edges set and the set's union,
/// for [`power_strip`] to move into place.
fn alone(
    items: &[Item<'_>],
    set: &[usize],
    plan: EdgePlan,
    rank: Option<&[usize]>,
    core: Rect,
) -> Result<(Vec<Option<Placed>>, Edges, Rect), EmitError> {
    let unplaced = || EmitError::Internal("a power ground's connector not placed".into());
    let mut sub: Vec<Option<Placed>> = vec![None; items.len()];
    let anchor = (0..items.len())
        .find(|j| !set.contains(j))
        .ok_or_else(unplaced)?;
    sub[anchor] = Some(Placed {
        reference: String::new(),
        origin: (0, 0),
        rotation: 0,
        courtyard: core,
        keep: core,
    });
    let skip: Vec<usize> = (0..items.len()).filter(|i| !set.contains(i)).collect();
    let e = place_connectors(items, &mut sub, plan, rank, &skip, None)?;
    let union = set
        .iter()
        .filter_map(|&i| sub[i].as_ref().map(|p| p.keep))
        .reduce(Rect::union)
        .ok_or_else(unplaced)?;
    Ok((sub, e, union))
}

/// How far above the deepest part over the port row's span the lift reaches
/// ([`lift`]; ruled 2026-12-08T05:15Z): one [`IC_GAP_NM`], the parts the
/// row's depth rests on. Deeper, a lifted part needs room the layer above
/// it holds, and lifting that layer too cascades through the core. Only a
/// part no IC anchors is lifted (ruled 14:46Z), stricter than "no loop
/// rule": it keeps the MCU's support parts, which `check support` judges
/// from the MCU's row, in place too.
const LIFT_DEPTH_NM: i64 = IC_GAP_NM;

/// Ten metres: past any board, for a half-plane keep-out.
const FAR_NM: i64 = 10 * 1_000_000_000;

/// The lift (`AET-WO-4415` h2b, ruled 2026-12-08T03:36Z and 05:15Z: probe
/// f's method as a rule): each part over the port row, its keep wholly
/// inside `over` but for reaching past its east end (`over.x0` the strip's
/// edge, so no part of the group or tie; `over.y0` the board's top so far,
/// so none of a radio module's group, still apart above), that no IC
/// anchors (so no loop rule, nor the MCU's support rows, places it), no IC
/// and no connector, whose keep's bottom is within [`LIFT_DEPTH_NM`] of the
/// deepest such keep's, placed again at the free spot nearest its old place
/// wholly above its old top and east of the strip's edge, its rotation
/// kept. One pass: the parts a lifted part lands among are not moved. A
/// part with no free spot within a metre is refused by name.
fn lift(items: &[Item<'_>], placed: &mut [Option<Placed>], over: Rect) -> Result<(), EmitError> {
    let movable = |i: usize, p: &Placed| {
        let part = items[i].part;
        !is_ic(part)
            && !schematic::is_connector(part)
            && part.owner.as_ref().is_none_or(|o| o.anchor.is_none())
            && p.keep.x0 >= over.x0
            && p.keep.x0 < over.x1
            && p.keep.y0 >= over.y0
    };
    let candidates: Vec<(usize, i64)> = placed
        .iter()
        .enumerate()
        .filter_map(|(i, p)| p.as_ref().filter(|p| movable(i, p)).map(|p| (i, p.keep.y1)))
        .collect();
    let Some(deepest) = candidates.iter().map(|&(_, y)| y).max() else {
        return Ok(());
    };
    let west = Rect {
        x0: -FAR_NM,
        y0: -FAR_NM,
        x1: over.x0,
        y1: FAR_NM,
    };
    for (i, _) in candidates
        .into_iter()
        .filter(|&(_, y)| y >= deepest - LIFT_DEPTH_NM)
    {
        let old = placed[i]
            .take()
            .ok_or_else(|| EmitError::Internal("a lifted part not placed".into()))?;
        let below = Rect {
            x0: -FAR_NM,
            y0: old.keep.y0,
            x1: FAR_NM,
            y1: FAR_NM,
        };
        let taken: Vec<(Rect, i64)> = placed
            .iter()
            .flatten()
            .map(|p| (p.keep, GAP_NM))
            .chain([(below, 0), (west, 0)])
            .collect();
        let g = geometry_at(&items[i].fp, &old.reference, old.rotation)?;
        let origin = spot(g, old.keep.centre(), &taken)
            .ok_or_else(|| internal(&old.reference, "lifted, but no free spot within a metre"))?;
        placed[i] = Some(Placed {
            reference: old.reference,
            origin,
            rotation: old.rotation,
            courtyard: g.courtyard.shift(origin),
            keep: g.keep.shift(origin),
        });
    }
    Ok(())
}

/// The radio parts row whose footprint `footprint` is (`AET-WO-4411`).
fn radio_row(footprint: &str) -> Option<&'static aethelgard_ir::radio::RadioPart> {
    aethelgard_ir::radio::table()
        .ok()?
        .modules
        .iter()
        .find(|m| m.footprint == footprint)
}

/// Where a radio module is placed before it moves to the corner: far from
/// every other part (the spiral reaches a metre).
const RADIO_APART: (i64, i64) = (0, -800_000_000);

/// How far either side of a radio module the band beside its antenna edge
/// reaches.
const RADIO_BAND_NM: i64 = 20_000_000;

/// A row's antenna edge (the antenna area's inner side), about the
/// footprint's origin.
fn antenna_edge(row: &aethelgard_ir::radio::RadioPart) -> i64 {
    row.antenna.area_um.y1 * 1000
}

/// The bands beside a placed radio module, when part `i` is anchored to
/// it: above its antenna edge, and right of its courtyard,
/// which [`radio_corner`] sets [`MARGIN_NM`] from the board's right edge.
fn radio_band_at(
    items: &[Item<'_>],
    placed: &[Option<Placed>],
    anchor: usize,
    i: usize,
) -> Option<Vec<(Rect, i64)>> {
    if i == anchor {
        return None;
    }
    let row = radio_row(&items[anchor].part.footprint)?;
    let m = placed[anchor].as_ref()?;
    let c = items[anchor].geometry.courtyard;
    // `AET-WO-4411` (a): the regulator block the module owns stays within
    // the strip the module and its own parts take, below their lowest point
    // nothing, so the block never deepens the strip the corner sets across
    // the board; it spreads sideways instead.
    let module = &items[anchor].part.reference;
    let own = |j: usize| j == anchor || anchored_to(items[j].part, module);
    let below = (!own(i))
        .then(|| {
            (0..items.len())
                .filter(|&j| own(j))
                .filter_map(|j| placed[j].as_ref().map(|p| p.keep.y1))
                .max()
        })
        .flatten()
        .map(|low| Rect {
            x0: m.origin.0 + c.x0 - RADIO_APART.1.abs(),
            y0: low,
            x1: m.origin.0 + c.x1 + RADIO_BAND_NM,
            y1: low + RADIO_APART.1.abs(),
        });
    let right = Rect {
        x0: c.x1,
        y0: c.y0 - RADIO_BAND_NM,
        x1: c.x1 + RADIO_BAND_NM,
        y1: c.y1 + RADIO_BAND_NM,
    };
    // Above the antenna edge, its margin beyond, either side, and the whole
    // way to the left, where the module's regulator block can reach
    // (`AET-WO-4411` (a)); the module's own passives stay within the band.
    let above = Rect {
        x0: c.x0 - RADIO_APART.1.abs(),
        y0: c.y0 - RADIO_BAND_NM,
        x1: c.x1 + RADIO_BAND_NM,
        y1: antenna_edge(row) + MARGIN_NM,
    };
    let mut bands = vec![(above.shift(m.origin), 0), (right.shift(m.origin), 0)];
    bands.extend(below.map(|r| (r, 0)));
    Some(bands)
}

/// The radio module's index and every part anchored to it; empty for a
/// board with none, refused for more than one (one top-right corner).
fn radio_group(items: &[Item<'_>]) -> Result<Vec<usize>, EmitError> {
    let modules: Vec<usize> = (0..items.len())
        .filter(|&i| radio_row(&items[i].part.footprint).is_some())
        .collect();
    let m = match modules.as_slice() {
        [] => return Ok(Vec::new()),
        [m] => *m,
        // belt-and-suspenders: `validate` refuses a second module first
        // (`RadioModuleTwice`); a library caller that emits without it is
        // refused here, since one top-right corner holds one.
        [_, second, ..] => {
            return Err(internal(
                &items[*second].part.reference,
                "a second radio module: one top-right corner holds one",
            ));
        }
    };
    let reference = &items[m].part.reference;
    let owned_by = |ic: &str, i: usize| items[i].part.owner.as_ref().is_some_and(|o| o.ic == ic);
    let mut out = vec![m];
    out.extend((0..items.len()).filter(|&i| anchored_to(items[i].part, reference)));
    // `AET-WO-4411` (a): the regulator the module owns (its supply's), then
    // the parts that regulator owns, anchored ones first, so the block is
    // placed beside the module and moves with it. A board whose module
    // owns no IC gains nothing here.
    for r in (0..items.len()).filter(|&i| owned_by(reference, i) && is_ic(items[i].part)) {
        out.push(r);
        let ic = items[r].part.reference.as_str();
        let (anchored, loose): (Vec<usize>, Vec<usize>) = (0..items.len())
            .filter(|&i| owned_by(ic, i))
            .partition(|&i| anchored_to(items[i].part, ic));
        out.extend(anchored);
        out.extend(loose);
    }
    Ok(out)
}

/// Where a board's radio module stands once placed: its index and the
/// antenna edge's y, which is the board's top edge.
struct Antenna {
    module: Option<(String, i64)>,
}

impl Antenna {
    /// What of `p` must lie inside the outline: the module's courtyard below
    /// its antenna edge (the antenna area overhangs the edge, ruled D2);
    /// every other part's keep box.
    fn on_board(&self, p: &Placed) -> Rect {
        match &self.module {
            Some((reference, edge)) if *reference == p.reference => Rect {
                y0: *edge,
                ..p.courtyard
            },
            _ => p.keep,
        }
    }
}

/// Sets a board's radio module, with the parts anchored to it, at the
/// outline's top-right corner (`AET-WO-4411` D2, HDG-C3 Figure 19 position
/// 3): moved together, so each passive keeps its place by its pin; the
/// module's courtyard [`MARGIN_NM`] inside the right edge (the margin holds
/// beside the module, only the antenna region overhangs); the group
/// [`IC_GAP_NM`] above every other part; and the outline's top edge on the
/// antenna edge, so the antenna area lies wholly outside the board.
fn radio_corner(
    items: &[Item<'_>],
    placed: &mut [Placed],
    group: &[usize],
    outline: &mut Rect,
) -> Result<Antenna, EmitError> {
    let Some(&m) = group.first() else {
        return Ok(Antenna { module: None });
    };
    let row = radio_row(&items[m].part.footprint)
        .ok_or_else(|| internal(&items[m].part.reference, "no radio row"))?;
    let others = placed
        .iter()
        .enumerate()
        .filter(|(i, _)| !group.contains(i))
        .map(|(_, p)| p.keep)
        .reduce(Rect::union)
        .ok_or_else(|| internal(&items[m].part.reference, "a radio module alone"))?;
    let bottom = group
        .iter()
        .map(|&i| placed[i].keep.y1)
        .max()
        .unwrap_or(placed[m].keep.y1);
    let (dx, dy) = (
        outline.x1 - MARGIN_NM - placed[m].courtyard.x1,
        others.y0 - IC_GAP_NM - bottom,
    );
    // `AET-WO-4411` (c), ruled 2026-11-25T21:17Z: the module's ground pad's
    // centre on the supply gate's grid, so its thermal array, at a pitch of
    // whole cells, is read; a module-scoped finer snap, toward the board.
    let module = &items[m].part.reference;
    let (px, py) = items[m]
        .pads
        .get(&row.thermal_vias.pad)
        .map(|(at, _)| *at)
        .ok_or_else(|| internal(module, "no ground pad on a net"))?;
    let snap = |raw: i64, at: i64| {
        radio_snap(raw, at).ok_or_else(|| {
            internal(
                module,
                "no 10 um step puts its ground pad on the gate's grid",
            )
        })
    };
    let (dx, dy) = (
        snap(dx, placed[m].origin.0 + px)?,
        snap(dy, placed[m].origin.1 + py)?,
    );
    for &i in group {
        let p = &mut placed[i];
        p.origin = (p.origin.0 + dx, p.origin.1 + dy);
        p.courtyard = p.courtyard.shift((dx, dy));
        p.keep = p.keep.shift((dx, dy));
    }
    let edge = placed[m].origin.1 + antenna_edge(row);
    for &i in &group[1..] {
        if placed[i].keep.y0 < edge + MARGIN_NM {
            return Err(internal(
                &placed[i].reference,
                format!(
                    "within the margin of the radio module's antenna edge (keep {:?}, edge {edge}, module {:?})",
                    placed[i].keep, placed[m].courtyard
                ),
            ));
        }
    }
    let left = group[1..]
        .iter()
        .map(|&i| placed[i].keep.x0)
        .chain([placed[m].courtyard.x0])
        .min()
        .unwrap_or(placed[m].courtyard.x0);
    outline.x0 = outline.x0.min((left - MARGIN_NM).div_euclid(SNAP) * SNAP);
    outline.y0 = edge;
    Ok(Antenna {
        module: Some((placed[m].reference.clone(), edge)),
    })
}

/// A radio module's group moves in steps of this (`AET-WO-4411` (c),
/// ruled 2026-11-25T21:17Z: a module-scoped finer snap than [`SNAP`]), so
/// its ground pad's centre can land on the supply gate's grid.
const RADIO_SNAP: i64 = 10_000;

/// The largest shift at most `raw`, a whole number of [`RADIO_SNAP`]s, that
/// puts `at` on the supply gate's grid ([`crate::supply::PITCH_NM`]); `None`
/// when no step within one period does (`at` off the steps' lattice).
fn radio_snap(raw: i64, at: i64) -> Option<i64> {
    let grid = crate::supply::PITCH_NM;
    let first = raw.div_euclid(RADIO_SNAP) * RADIO_SNAP;
    (0..grid / 2_500)
        .map(|k| first - k * RADIO_SNAP)
        .find(|d| (at + d).rem_euclid(grid) == 0)
}

/// One placement of [`layout_of`], with the canonical rank seeded by `seed`.
fn attempt(
    items: &[Item<'_>],
    moves: &[Move],
    pairs: &[[String; 2]],
    bound: Option<OutlineBound>,
    seed: u64,
    power: Option<&str>,
    frame: Option<&Frame>,
) -> Result<Layout, EmitError> {
    let (mut placed, edges) = place(items, pairs, bound.is_some(), seed, power, frame)?;
    let edge = edges.bottom;
    for (reference, origin, rotation) in moves {
        if !matches!(rotation, 0 | 90 | 180 | 270) {
            return Err(internal(reference, format!("a rotation of {rotation}")));
        }
        let i = items
            .iter()
            .position(|it| &it.part.reference == reference)
            .ok_or_else(|| internal(reference, "moved, but not a part of the design"))?;
        let g = geometry_at(&items[i].fp, reference, *rotation)?;
        placed[i] = Placed {
            reference: reference.clone(),
            origin: *origin,
            rotation: *rotation,
            courtyard: g.courtyard.shift(*origin),
            keep: g.keep.shift(*origin),
        };
    }
    // `AET-WO-4411` D2: a radio module and the parts anchored to it are
    // left out of the outline here and set at its top-right corner below.
    let group = radio_group(items)?;
    let first = placed
        .iter()
        .enumerate()
        .find(|(i, _)| !group.contains(i))
        .ok_or_else(|| EmitError::Internal("no parts".into()))?
        .1
        .keep;
    let all = placed
        .iter()
        .enumerate()
        .filter(|(i, _)| !group.contains(i))
        .fold(first, |r, (_, p)| r.union(p.keep))
        .grow(MARGIN_NM);
    let mut outline = Rect {
        x0: all.x0.div_euclid(SNAP) * SNAP,
        y0: all.y0.div_euclid(SNAP) * SNAP,
        x1: -((-all.x1).div_euclid(SNAP) * SNAP),
        // With connectors, their courtyards' bottoms are the bottom edge, but
        // a moved part below them still bounds it (`AET-WO-1310`, O1).
        y1: match edge {
            Some(e) => {
                // Only a moved part reaching below the connectors' edge moves it.
                let moved = placed
                    .iter()
                    .filter(|p| moves.iter().any(|(r, _, _)| *r == p.reference))
                    .filter(|p| p.keep.y1 > e)
                    .map(|p| p.keep.y1 + MARGIN_NM)
                    .max()
                    .unwrap_or(e);
                e.max(-((-moved).div_euclid(SNAP) * SNAP))
            }
            None => -((-all.y1).div_euclid(SNAP) * SNAP),
        },
    };
    // Connectors on a side edge set that edge (`AET-WO-1313`).
    if let Some(e) = edges.left {
        outline.x0 = e;
    }
    if let Some(e) = edges.right {
        outline.x1 = e;
    }
    // `AET-WO-4415` h2: a power ground's strip sets the west edge, and its
    // port row the bottom one
    if let Some(s) = edges.strip {
        outline.x0 = s.west;
    }
    let antenna = radio_corner(items, &mut placed, &group, &mut outline)?;
    let mut region = Vec::new();
    if let Some(s) = edges.strip {
        if let Some(row) = s.south {
            outline.y1 = row.y1;
        }
        region.push(Rect {
            x1: s.east,
            ..outline
        });
        region.extend(s.south);
    }
    // `AET-WO-1325`: an envelope's outline is exact, and holds every part
    if let Some(f) = frame {
        outline = f.board;
        judge_frame(f, &placed)?;
    }
    // Inside an envelope the outline is exact and judged above (`validate`
    // holds it inside `max_outline_um`).
    if let Some(b) = bound.filter(|_| frame.is_none()) {
        let boxes: Vec<(&str, Rect)> = placed
            .iter()
            .map(|p| (p.reference.as_str(), antenna.on_board(p)))
            .collect();
        judge_bound(outline, &boxes, b)?;
    }
    let pad_nets = items
        .iter()
        .flat_map(|i| {
            i.pads
                .iter()
                .map(|(n, (_, net))| ((i.part.reference.clone(), n.clone()), net.clone()))
        })
        .collect();
    Ok(Layout {
        placed,
        outline,
        pad_nets,
        region,
    })
}

/// The placement and pad nets `write` uses.
#[cfg(test)]
fn layout(parts: &[Part]) -> Result<Layout, EmitError> {
    layout_of(&items(parts)?, &[], &[], None, None, None)
}

/// A pad's or a text's `(at x y [a])` with the footprint's rotation added to
/// its own angle, which KiCad's file holds absolute (measured, `AET-WO-1308`
/// P5), so the footprint turns whole: text kept upright would land on the
/// footprint's own turned silkscreen (measured, KiCad's `silk_overlap`).
/// Only right angles are written; the library's are right angles.
fn turn(item: &mut Sx, rotation: u16, reference: &str) -> Result<(), EmitError> {
    let items = item
        .items_mut()
        .ok_or_else(|| internal(reference, "a pad or text that is not a list"))?;
    let at = items
        .iter_mut()
        .find(|i| i.head() == Some("at"))
        .ok_or_else(|| internal(reference, "a pad or text without `at`"))?;
    let (x, y) = xy(at, reference)?;
    let own = route::angle(at.arg(3))
        .ok_or_else(|| internal(reference, format!("an item at angle {:?}", at.arg(3))))?;
    let turned = (own + rotation) % 360;
    *at = match turned {
        0 => at_sx("at", (x, y)),
        a => Sx::node("at", &[&mm(x), &mm(y), &a.to_string()]),
    };
    Ok(())
}

/// The `.kicad_pcb` text for `parts`, on the board `stack` declares.
#[cfg(test)]
pub(crate) fn write(
    project: &str,
    parts: &[Part],
    stack: &crate::stack::Stack,
) -> Result<String, EmitError> {
    write_moved(project, parts, stack, &[], None)
}

/// [`write`], with each of `moves` placed where it says instead, inside
/// `bound` when one is declared (`AET-WO-1313`), routed as today: the
/// tests' path; `emit` places through `schematic::place` (`AET-WO-1314`).
#[cfg(test)]
pub(crate) fn write_moved(
    project: &str,
    parts: &[Part],
    stack: &crate::stack::Stack,
    moves: &[Move],
    bound: Option<OutlineBound>,
) -> Result<String, EmitError> {
    let laid = placed(project, parts, stack, moves, bound, None, None)?;
    write_placed_at(
        project,
        laid.footprints,
        laid.outline,
        stack,
        Some(route::Rung::TODAY),
    )
}

/// One layout of [`placed`]: the placed, netted footprints, the outline, a
/// declared power ground's region, and the seed of the canonical rank it
/// was placed at.
pub(crate) struct Laid {
    pub footprints: Vec<Sx>,
    pub outline: Rect,
    pub region: Vec<Rect>,
    pub seed: u64,
}

/// How many seeds a layout of the placement search spends at most
/// (`AET-WO-4431`, ruled 2026-12-29T02:45Z): the first and [`RESEEDS`]
/// more, the placer's own search for one layout. A budget of `b` layouts
/// places seeds below `b` times this.
pub(crate) const SEEDS_PER_LAYOUT: u64 = RESEEDS + 1;

/// The placed, netted footprints of [`write_moved`], the outline and a
/// declared power ground's region, before routing: shared by every rung of the capacitance ladder (`AET-WO-1314`).
/// With `seed` `None`, the placer's own search ([`layout_of`]); with
/// `Some`, the one attempt at that seed (`AET-WO-4431`'s further layouts).
pub(crate) fn placed(
    project: &str,
    parts: &[Part],
    stack: &crate::stack::Stack,
    moves: &[Move],
    bound: Option<OutlineBound>,
    envelope: Option<&aethelgard_ir::envelope::Envelope>,
    seed: Option<u64>,
) -> Result<Laid, EmitError> {
    let items = items(parts)?;
    let pairs: Vec<[String; 2]> = stack.pairs.iter().map(|p| p.nets.clone()).collect();
    let power = stack.power_ground.as_deref();
    let frame = envelope.map(|e| frame(&items, e)).transpose()?;
    let (layout, seed) = match seed {
        None => layout_seeded(&items, moves, &pairs, bound, power, frame.as_ref())?,
        Some(s) => (
            attempt(&items, moves, &pairs, bound, s, power, frame.as_ref())?,
            s,
        ),
    };
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|&a, &b| items[a].part.reference.cmp(&items[b].part.reference));
    // `place` returns each item's placement at the item's index.
    let mut footprints = Vec::new();
    for i in order {
        let p = &layout.placed[i];
        footprints.push(footprint(project, &items[i], p.origin, p.rotation)?);
    }
    Ok(Laid {
        footprints,
        outline: layout.outline,
        region: layout.region,
        seed,
    })
}

/// The board of `footprints`, each already placed and netted, inside
/// `outline`, routed: the second half of [`write`], for a board whose parts
/// the specification cannot yet declare (`AET-WO-1309` FEEDBACK D1).
pub fn write_placed(
    project: &str,
    footprints: Vec<Sx>,
    outline: Rect,
    stack: &crate::stack::Stack,
) -> Result<String, EmitError> {
    write_placed_at(
        project,
        footprints,
        outline,
        stack,
        Some(route::Rung::TODAY),
    )
}

/// [`write_placed`], routed at `rung` (`AET-WO-1314`); with `None`, the
/// placed board alone: the same header, footprints and outline, and no
/// track, via or zone (`schematic::placement`).
pub(crate) fn write_placed_at(
    project: &str,
    footprints: Vec<Sx>,
    outline: Rect,
    stack: &crate::stack::Stack,
    rung: Option<route::Rung>,
) -> Result<String, EmitError> {
    let mut layers = vec![Sx::atom("layers")];
    for (id, name, kind, user) in LAYERS {
        // Inner copper rows follow F.Cu and precede B.Cu, as KiCad saves them.
        if name == "B.Cu" {
            for inner in &stack.copper[1..stack.copper.len() - 1] {
                let id = crate::stack::kicad_id(inner).ok_or_else(|| {
                    EmitError::Internal(format!("no KiCad id for copper layer {inner}"))
                })?;
                layers.push(Sx::List(vec![
                    Sx::atom(id),
                    Sx::str(inner),
                    Sx::atom("signal"),
                ]));
            }
        }
        let mut l = vec![Sx::atom(id), Sx::str(name), Sx::atom(kind)];
        if let Some(u) = user {
            l.push(Sx::str(u));
        }
        layers.push(Sx::List(l));
    }
    let mut out = vec![
        Sx::atom("kicad_pcb"),
        Sx::node("version", &[VERSION]),
        Sx::List(vec![Sx::atom("generator"), Sx::str("aethelgard")]),
        Sx::List(vec![
            Sx::atom("generator_version"),
            Sx::str(env!("CARGO_PKG_VERSION")),
        ]),
        Sx::List(vec![
            Sx::atom("general"),
            Sx::node("thickness", &[&mm(stack.thickness.nominal_nm)]),
            Sx::node("legacy_teardrops", &["no"]),
        ]),
        Sx::List(vec![Sx::atom("paper"), Sx::str("A4")]),
        Sx::List(layers),
    ];
    let mut parts = Vec::new();
    for mut fp in footprints {
        join(&mut fp, stack);
        parts.push(route::part_of(&fp).map_err(EmitError::Internal)?);
        out.push(fp);
    }
    let o = outline;
    let board = route::Board {
        outline: o,
        parts,
        stack: stack.clone(),
    };
    let routed = rung
        .map(|rung| route::route_with(&board, rung).map_err(unroutable))
        .transpose()?;
    out.push(Sx::List(vec![
        Sx::atom("gr_rect"),
        at_sx("start", (o.x0, o.y0)),
        at_sx("end", (o.x1, o.y1)),
        Sx::List(vec![
            Sx::atom("stroke"),
            Sx::node("width", &["0.05"]),
            Sx::node("type", &["default"]),
        ]),
        Sx::node("fill", &["no"]),
        Sx::List(vec![Sx::atom("layer"), Sx::str("Edge.Cuts")]),
        uuid_sx(&format!("{project}/outline")),
    ]));
    for (i, a) in route::envelope_areas(o, stack).iter().enumerate() {
        out.push(envelope_zone(project, i, a));
    }
    let mut tail = Vec::new();
    if let Some(routed) = &routed {
        // `AET-WO-4423` A3: each sense branch's pour keep-out
        let areas = route::sense::areas(&board, routed).map_err(EmitError::BoardUnroutable)?;
        tail = copper(project, routed, o, stack, &areas)?;
        // `AET-WO-4427` (a), ruled 2026-12-26T15:10Z: a stitch via in each
        // ground piece the keep-out strands. They are found on the board as
        // `extract` reads it back, as the judge finds them, and each is
        // written only if the judges accept it there; the ladder's figures
        // and record are the router's. The finder runs once, on the board
        // read back (ruled 2026-12-28T16:20Z); the board is read back only
        // when it can carry a stitch at all, and with none found it is
        // written as it was.
        if crate::pour::may_stitch(stack) {
            let mut bare = out.clone();
            bare.extend(tail.iter().cloned());
            bare.push(Sx::node("embedded_fonts", &["no"]));
            let kept = stitched_on_read_back(&sexpr::write(&Sx::List(bare)), stack)?;
            if !kept.is_empty() {
                let mut stitched = routed.clone();
                stitched.vias.extend(kept);
                stitched.vias.sort();
                tail = copper(project, &stitched, o, stack, &areas)?;
            }
        }
    }
    out.extend(tail);
    out.push(Sx::node("embedded_fonts", &["no"]));
    let text = sexpr::write(&Sx::List(out));
    // `AET-WO-4432` (4), ruled 2026-12-29T06:45Z: a test's board the strict
    // reader refuses, so the read-back below is driven through its own call
    #[cfg(test)]
    let text = tests::unreadable(project, text);
    // `AET-WO-4415b`: a declared fan-out cap, judged on the board as
    // written, by the gate's own walk; a rung that misses it is refused.
    if routed.is_some() && !stack.fanout.covered.is_empty() {
        // `AET-WO-4430` (2): refused by the reader's own reason, never an
        // internal error a ladder rung would count as not routed
        let read = crate::extract::read(&text, stack).map_err(EmitError::ReadBack)?;
        if let Some(r) =
            crate::supply::fanout_unmet(&read.board, &read.routed, &stack.fanout.covered)
                .map_err(EmitError::Fanout)?
        {
            return Err(EmitError::Fanout(r));
        }
    }
    Ok(text)
}

/// The placed board as the router reads it, with no copper: the footprints
/// joined as [`write_placed_at`] joins them (`AET-WO-4415b`, for the fan-out
/// cap's covered pins and their laying order).
pub(crate) fn placed_board(
    footprints: &[Sx],
    outline: Rect,
    stack: &crate::stack::Stack,
) -> Result<route::Board, EmitError> {
    let mut parts = Vec::new();
    for fp in footprints {
        let mut fp = fp.clone();
        join(&mut fp, stack);
        parts.push(route::part_of(&fp).map_err(EmitError::Internal)?);
    }
    Ok(route::Board {
        outline,
        parts,
        stack: stack.clone(),
    })
}

/// The stitches the finder puts on the board `text` as `extract` reads it
/// back. Every stitch it puts, the judges accept with the ones before it:
/// it judges each itself (`pour::stitching`), since the judge derives the
/// stitches by the finder and refuses any other. A board that does not
/// read back is refused by the reader's own reason ([`EmitError::ReadBack`],
/// `AET-WO-4430` (2)).
fn stitched_on_read_back(
    text: &str,
    stack: &crate::stack::Stack,
) -> Result<Vec<route::Via>, EmitError> {
    let read = crate::extract::read(text, stack).map_err(EmitError::ReadBack)?;
    Ok(crate::pour::stitches(&read.board, &read.routed, &[]))
}

/// The declared join on each through-hole pad of a part that has one
/// (`AET-WO-1309`), as the pad's own `zone_connect` ([`Join::token`]). A
/// part with none declared is unchanged.
///
/// [`Join::token`]: crate::stack::Join::token
fn join(fp: &mut Sx, stack: &crate::stack::Stack) {
    // `AET-WO-4300k` (a), Q2 ruled 10:30Z step 1: on a board with thermal
    // pours, an SMD pad on `GND` joins them solid (a buck's thermal pad among
    // them), so the copper `extract` measures is the copper the heat reaches;
    // with a split ground, a pad on the power ground joins its own pours
    // (`AET-WO-4415` h1), and every pour is `GND`'s without one.
    // An 0402 or 0603 passive's is not joined to the pour at all (`0`): it
    // keeps its own via to the plane, as before the pours, so no relief can
    // starve (KiCad's DRC refused C2's and C38's one-spoke reliefs) and no
    // pour pulls heat from one end (tombstoning).
    let join = if fp.arg(1).is_some_and(small_passive) {
        "0"
    } else {
        "2"
    };
    if !stack.pours.is_empty() {
        for pad in fp.items_mut().into_iter().flatten() {
            let on_ground = pad.head() == Some("pad")
                && pad.arg(2) == Some("smd")
                && pad
                    .child("net")
                    .and_then(|n| n.arg(1))
                    .is_some_and(|net| stack.pours.iter().any(|(_, n)| n == net));
            if on_ground && let Some(items) = pad.items_mut() {
                items.push(Sx::node("zone_connect", &[join]));
            }
        }
    }
    // `AET-WO-1325`: a mounting hole's pad comes with KiCad's own
    // `zone_connect`, inert on a pad that is connected to nothing (its net
    // KiCad's `unconnected-(…)`, which no fill carries); it is dropped, so
    // every through-hole pad's join is the declared one
    // (`route::grid::join_of`).
    for pad in fp.items_mut().into_iter().flatten() {
        if pad.head() == Some("pad")
            && pad.arg(2) == Some("thru_hole")
            && pad
                .child("net")
                .and_then(|n| n.arg(n.items().len() - 1))
                .is_none_or(|net| net.starts_with(parity::UNCONNECTED))
            && let Some(items) = pad.items_mut()
        {
            items.retain(|c| c.head() != Some("zone_connect"));
        }
    }
    let declared = fp
        .property("Reference")
        .and_then(|r| stack.joins.iter().find(|(x, _)| x == r).map(|&(_, j)| j));
    let Some(value) = declared.map(crate::stack::Join::token) else {
        return;
    };
    for pad in fp.items_mut().into_iter().flatten() {
        if pad.head() == Some("pad")
            && pad.arg(2) == Some("thru_hole")
            && let Some(items) = pad.items_mut()
        {
            items.push(Sx::node("zone_connect", &[value]));
        }
    }
}

/// An 0402 or 0603 resistor or capacitor footprint (`AET-WO-4300k` Q2): a
/// small passive keeps its thermal relief on a pour.
pub(crate) fn small_passive(lib: &str) -> bool {
    (lib.starts_with("Resistor_SMD:") || lib.starts_with("Capacitor_SMD:"))
        && (lib.contains("_0402_") || lib.contains("_0603_"))
}

/// The router's tracks, vias and unfilled zones as board items, each
/// keyed by its content. A zone's polygon is its region's boundary
/// (`AET-WO-4415` g1); it carries no
/// `connect_pads` clearance, which the gate refuses (`AET-WO-1300` B2), and
/// no fill, which the gate's `--refill-zones` computes.
fn copper(
    project: &str,
    routed: &route::Routed,
    o: Rect,
    stack: &crate::stack::Stack,
    areas: &[route::sense::Area],
) -> Result<Vec<Sx>, EmitError> {
    let net = |n: &str| Sx::List(vec![Sx::atom("net"), Sx::str(n)]);
    let layer = |l: route::Layer| Sx::List(vec![Sx::atom("layer"), Sx::str(l.name())]);
    let mut out = Vec::new();
    for s in &routed.segments {
        out.push(Sx::List(vec![
            Sx::atom("segment"),
            at_sx("start", s.start),
            at_sx("end", s.end),
            Sx::node("width", &[&mm(s.width_nm)]),
            layer(s.layer),
            net(&s.net),
            uuid_sx(&format!(
                "{project}/segment/{}/{}/{} {} {} {}",
                s.net,
                s.layer.name(),
                s.start.0,
                s.start.1,
                s.end.0,
                s.end.1
            )),
        ]));
    }
    for v in &routed.vias {
        out.push(Sx::List(vec![
            Sx::atom("via"),
            at_sx("at", v.at),
            Sx::node("size", &[&mm(stack.rule(&v.net).via_nm)]),
            Sx::node("drill", &[&mm(stack.rule(&v.net).drill_nm)]),
            Sx::List(vec![Sx::atom("layers"), Sx::str("F.Cu"), Sx::str("B.Cu")]),
            net(&v.net),
            uuid_sx(&format!("{project}/via/{}/{} {}", v.net, v.at.0, v.at.1)),
        ]));
    }
    for a in &routed.arrays {
        for &at in &a.at {
            out.push(Sx::List(vec![
                Sx::atom("via"),
                at_sx("at", at),
                Sx::node("size", &[&mm(a.via_nm)]),
                Sx::node("drill", &[&mm(a.drill_nm)]),
                Sx::List(vec![Sx::atom("layers"), Sx::str("F.Cu"), Sx::str("B.Cu")]),
                net(&a.net),
                uuid_sx(&format!(
                    "{project}/thermal/{}/{}/{} {}",
                    a.reference, a.pad, at.0, at.1
                )),
            ]));
        }
    }
    // each zone's polygon is its region's one boundary (`AET-WO-4415` g1):
    // the outline's four corners for a whole-board zone, as before
    let mut zones: Vec<(String, String, Vec<Rect>)> = routed
        .zones
        .iter()
        .map(|z| (z.net.clone(), z.layer.clone(), z.region.clone()))
        .collect();
    zones.extend(stack.pour_zones().into_iter().map(|(n, l)| {
        let region = stack.region(&n, &l, o);
        (n, l, region)
    }));
    for (n, l, region) in &zones {
        let corners = route::region::boundary(region).ok_or_else(|| {
            EmitError::Internal(format!(
                "the {l} zone of {n}: its region {region:?} is not one polygon"
            ))
        })?;
        out.push(Sx::List(vec![
            Sx::atom("zone"),
            net(n),
            Sx::List(vec![Sx::atom("layer"), Sx::str(l)]),
            uuid_sx(&format!("{project}/zone/{n}/{l}")),
            Sx::node("hatch", &["edge", "0.5"]),
            Sx::node("min_thickness", &[&mm(route::MIN_THICKNESS_NM)]),
            Sx::node("filled_areas_thickness", &["no"]),
            Sx::List(vec![
                Sx::atom("fill"),
                Sx::node("thermal_gap", &[&mm(route::THERMAL_GAP_NM)]),
                Sx::node("thermal_bridge_width", &[&mm(route::THERMAL_BRIDGE_NM)]),
                Sx::node("island_removal_mode", &["0"]),
            ]),
            polygon(&corners),
        ]));
    }
    for a in areas {
        out.push(keep_out(project, a)?);
    }
    Ok(out)
}

/// A sense branch's pour keep-out (`AET-WO-4423` A3, [`route::sense`]): a
/// rule area on its layer that forbids copper pour and nothing else, with
/// no net, drawn as its region's one polygon.
fn keep_out(project: &str, a: &route::sense::Area) -> Result<Sx, EmitError> {
    let corners = route::region::boundary(&a.region).ok_or_else(|| {
        EmitError::Internal(format!(
            "the sense keep-out of {}.{} on {} is not one polygon",
            a.monitor,
            a.pin,
            a.layer.name()
        ))
    })?;
    Ok(Sx::List(vec![
        Sx::atom("zone"),
        Sx::List(vec![Sx::atom("layer"), Sx::str(a.layer.name())]),
        uuid_sx(&format!(
            "{project}/keepout/{}/{}/{}",
            a.monitor,
            a.pin,
            a.layer.name()
        )),
        Sx::List(vec![Sx::atom("name"), Sx::str(a.name())]),
        Sx::node("hatch", &["edge", "0.5"]),
        Sx::List(
            std::iter::once(Sx::atom("keepout"))
                .chain(route::sense::FORBIDS.iter().map(|&(kind, no)| {
                    Sx::node(kind, &[if no { "not_allowed" } else { "allowed" }])
                }))
                .collect(),
        ),
        polygon(&corners),
    ]))
}

/// A declared envelope's rule area (`AET-WO-1325`, [`route::envelope_areas`]):
/// on its one layer, with no net, drawn as its rectangle.
fn envelope_zone(project: &str, i: usize, a: &route::EnvelopeArea) -> Sx {
    let r = a.rect;
    Sx::List(vec![
        Sx::atom("zone"),
        Sx::List(vec![Sx::atom("layer"), Sx::str(&a.layer)]),
        uuid_sx(&format!("{project}/envelope/{i}")),
        Sx::List(vec![Sx::atom("name"), Sx::str(&a.name)]),
        Sx::node("hatch", &["edge", "0.5"]),
        Sx::List(
            std::iter::once(Sx::atom("keepout"))
                .chain(a.forbids().iter().map(|&(kind, no)| {
                    Sx::node(kind, &[if no { "not_allowed" } else { "allowed" }])
                }))
                .collect(),
        ),
        polygon(&[(r.x0, r.y0), (r.x1, r.y0), (r.x1, r.y1), (r.x0, r.y1)]),
    ])
}

/// `(polygon (pts (xy ..) ..))` through `corners`.
fn polygon(corners: &[(i64, i64)]) -> Sx {
    let pts = std::iter::once(Sx::atom("pts"))
        .chain(
            corners
                .iter()
                .map(|&(x, y)| Sx::node("xy", &[&mm(x), &mm(y)])),
        )
        .collect();
    Sx::List(vec![Sx::atom("polygon"), Sx::List(pts)])
}

/// The router's refusal as the emitter's: its work past the bound
/// (`AET-WO-1323` D1), a declared neck by its kind (`AET-WO-4415c` c2), a
/// run with no escape by its part and pads
/// (`AET-WO-1310` D1), else the net, else the board.
pub(crate) fn unroutable(e: route::Unroutable) -> EmitError {
    if e.work_bound.is_some() {
        return EmitError::RouterWorkExceeded {
            net: e.net,
            why: e.why,
            left: e.left,
        };
    }
    if let Some((kind, id)) = e.neck.map(|n| *n) {
        return EmitError::Neck {
            kind,
            id,
            message: e.why,
        };
    }
    match (e.exhausted.map(|b| *b), e.net.is_empty()) {
        (Some((reference, pads)), _) => EmitError::PadEscapeExhausted { reference, pads },
        (None, true) => EmitError::BoardUnroutable(e.why),
        (None, false) => EmitError::Unroutable {
            net: e.net,
            why: e.why,
            left: e.left,
        },
    }
}

#[cfg(test)]
pub(crate) mod tests {
    /// `AET-WO-4432` (4): the project name whose board [`unreadable`] plants
    /// an item the strict reader refuses. Test-only: no product path writes
    /// it.
    pub(crate) const UNREADABLE: &str = "aet-4432-unreadable";

    /// The item [`unreadable`] plants, a head no board carries.
    pub(crate) const PLANTED: &str = "aet_4432_planted";

    /// `text`, with [`PLANTED`] put in last when `project` is
    /// [`UNREADABLE`]; otherwise `text` as written.
    pub(crate) fn unreadable(project: &str, text: String) -> String {
        if project != UNREADABLE {
            return text;
        }
        let end = text.rfind(')').expect("a board ends its list");
        format!("{}({PLANTED}){}", &text[..end], &text[end..])
    }

    /// `AET-WO-4430` (2): a board the writer's read-back refuses is refused
    /// by the reader's own reason (`ReadBack`), which the ladder refuses by,
    /// never an internal error a ladder rung would count as not routed.
    #[test]
    fn a_board_that_does_not_read_back_is_refused_by_the_reader_s_reason() {
        let stack = crate::stack::reference();
        let text = "(kicad_pcb (version 20241229))";
        let Err(refused) = crate::extract::read(text, &stack) else {
            panic!("the planted board reads");
        };
        assert_eq!(
            super::stitched_on_read_back(text, &stack),
            Err(super::EmitError::ReadBack(refused))
        );
    }

    /// `AET-WO-4415` g1: a zone is written as its region's one boundary,
    /// the outline as its four corners as before; a region that is not one
    /// polygon is refused, never written.
    #[test]
    fn the_emitter_writes_a_zone_as_its_regions_one_polygon() {
        let o = Rect {
            x0: 0,
            y0: 0,
            x1: 10_000_000,
            y1: 10_000_000,
        };
        let stack = crate::stack::reference();
        let mut routed = route::Routed {
            zones: vec![route::Zone::outline("GND", "B.Cu", o)],
            ..route::Routed::default()
        };
        let pts = |routed: &route::Routed| {
            sexpr::write(&Sx::List(copper("p", routed, o, &stack, &[]).unwrap()))
                .split("(xy ")
                .skip(1)
                .map(|p| p.split(')').next().unwrap().to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(pts(&routed), ["0 0", "10 0", "10 10", "0 10"]);
        // an L: the outline less its top-right quarter
        routed.zones[0].region = vec![Rect { x1: 5_000_000, ..o }, Rect { y0: 5_000_000, ..o }];
        assert_eq!(pts(&routed), ["0 0", "5 0", "5 5", "10 5", "10 10", "0 10"]);
        // two pieces
        routed.zones[0].region = vec![Rect { x1: 4_000_000, ..o }, Rect { x0: 6_000_000, ..o }];
        let e = copper("p", &routed, o, &stack, &[]).unwrap_err();
        assert!(e.to_string().contains("is not one polygon"), "{e}");
    }

    /// `AET-WO-4400d`: the seat's turn on the ICM-42688-P's own footprint
    /// for each forward edge and top-side X, and each refusal a footprint
    /// can trip that the embedded parts table cannot: pin groups that are
    /// mirrored (left-handed with +Z out of the top), an axis that is not
    /// along a footprint axis or has no length, a pin with no pad.
    #[test]
    fn a_seat_turns_by_its_cited_pins_or_is_refused_by_name() {
        use aethelgard_ir::orientation::{Edge, Orientation, Toward};
        let fp = crate::library::footprint("Aethelgard_Sensor:TDK_LGA-14_3x2.5mm_P0.5mm").unwrap();
        let pins = |v: &[&str]| v.iter().map(|p| (*p).to_owned()).collect::<Vec<_>>();
        let seat = |forward, x, xp: &[&str], yp: &[&str]| crate::schematic::Seat {
            forward,
            orientation: Orientation { x, z: Toward::Up },
            x_toward_pins: pins(xp),
            y_toward_pins: pins(yp),
        };
        let (xp, yp) = (["8", "9", "10", "11"], ["12", "13", "14"]);
        for (forward, x, want) in [
            (Edge::Top, Toward::Right, 0),
            (Edge::Top, Toward::Forward, 90),
            (Edge::Top, Toward::Left, 180),
            (Edge::Top, Toward::Aft, 270),
            (Edge::Right, Toward::Forward, 0),
            (Edge::Bottom, Toward::Right, 180),
            (Edge::Left, Toward::Forward, 180),
        ] {
            assert_eq!(
                super::seat_rotation(&fp, &seat(forward, x, &xp, &yp), "U5").unwrap(),
                want,
                "{forward:?} {x:?}"
            );
        }
        for (xp, yp, why) in [
            (
                &["12", "13", "14"][..],
                &["8", "9", "10", "11"][..],
                "right-handed",
            ),
            (&["1", "8"][..], &yp[..], "along one footprint axis"),
            (&["8", "12"][..], &yp[..], "along one footprint axis"),
            (&["8", "99"][..], &yp[..], "no pad for"),
        ] {
            let e = super::seat_rotation(&fp, &seat(Edge::Top, Toward::Right, xp, yp), "U5")
                .unwrap_err();
            assert_eq!(
                (e.kind(), e.id()),
                ("ImuRotationUnplaceable", Some("U5")),
                "{e}"
            );
            assert!(e.to_string().contains(why), "{why}: {e}");
        }
    }

    #[test]
    fn an_arcs_circle_holds_its_three_points() {
        // A quarter of the unit circle, in nanometres, and the XT30PW-M's
        // first silkscreen arc (start, mid, end, mm).
        let ((x, y), r) =
            super::circle([(1_000_000, 0), (707_107, 707_107), (0, 1_000_000)]).expect("a circle");
        assert!(x.abs() <= 1 && y.abs() <= 1, "{x} {y}");
        assert!((1_000_000..=1_000_004).contains(&r), "{r}");
        let pts = [
            (-8_150_000, -8_890_000),
            (-9_260_000, -10_000_000),
            (-8_150_000, -11_110_000),
        ];
        let ((x, y), r) = super::circle(pts).expect("a circle");
        for (px, py) in pts {
            let d2 = i128::from(px - x).pow(2) + i128::from(py - y).pow(2);
            assert!(d2 <= i128::from(r).pow(2), "({px},{py}) outside r {r}");
        }
        assert_eq!(super::circle([(0, 0), (1, 1), (2, 2)]), None);
    }

    use super::*;

    /// `AET-WO-1325`: the final judge refuses whatever path broke the frame,
    /// each by name: a fixed part moved; another part off the outline, on a
    /// hole's keep-out, or on a keep-out rectangle.
    #[test]
    fn the_frame_judge_refuses_each_broken_frame() {
        let r = |x0, y0, x1, y1| Rect { x0, y0, x1, y1 };
        let at = |reference: &str, b: Rect| Placed {
            reference: reference.into(),
            origin: (b.x0, b.y0),
            rotation: 0,
            courtyard: b,
            keep: b,
        };
        let hole = at("H1", r(0, 0, 4, 4));
        let f = Frame {
            board: r(0, 0, 100, 100),
            fixed: vec![(0, hole.clone())],
            holes: vec![("H1".into(), r(0, 0, 8, 8))],
            keep_outs: vec![r(50, 50, 60, 60)],
        };
        let fine = at("C1", r(20, 20, 30, 30));
        assert!(judge_frame(&f, &[hole.clone(), fine.clone()]).is_ok());
        for (placed, why) in [
            (
                vec![at("H1", r(1, 0, 5, 4)), fine.clone()],
                "is fixed, and was moved",
            ),
            (
                vec![hole.clone(), at("C1", r(95, 20, 105, 30))],
                "off the outline",
            ),
            (
                vec![hole.clone(), at("C1", r(6, 6, 12, 12))],
                "mounting hole `H1`",
            ),
            (
                vec![hole.clone(), at("C1", r(55, 55, 58, 58))],
                "keep_outs[0]",
            ),
        ] {
            let e = judge_frame(&f, &placed).unwrap_err();
            assert!(
                matches!(&e, EmitError::EnvelopeUnreachable { why: w, .. } if w.contains(why)),
                "{why}: {e}"
            );
        }
    }

    /// How a placed part moves by `d`: [`shift`], or a test's broken one.
    type Mover = fn(&mut Placed, (i64, i64));

    thread_local! {
        /// The seam `compact` moves its members through in test builds
        /// (`AET-WO-1313d`): [`shift`] unless a test puts another in its own
        /// thread's place.
        pub(super) static MOVE: std::cell::Cell<Mover> = std::cell::Cell::new(shift);
    }

    /// `AET-WO-1313d`: the bound's arithmetic on two hand-built groups, from
    /// `move_bound`'s proof. STEP is 0.25 mm; SIDESTEP_STEPS is 40.
    /// - Group A starts 1.1 mm off in y (4 moves in y) and 0.6 mm in x (2
    ///   moves in x before its first move in y). In a 20 mm core (80 steps)
    ///   the sidestep caps the x-moves after each y-move at 40:
    ///   4 + 2 + 4 x 40 = 166. In a 5 mm core (20 steps) the width does:
    ///   4 + 2 + 4 x 20 = 86.
    /// - Group B starts 0.1 mm off in y, under a step (none in y), and 2.6 mm
    ///   in x (10): 0 + 10 + 0 = 10.
    #[test]
    fn the_move_bound_follows_the_termination_argument() {
        let mm = |v: f64| (v * 1_000_000.0).round() as i64;
        let a = (mm(1.1), mm(0.6));
        let b = (mm(0.1), mm(2.6));
        assert_eq!(move_bound([a].into_iter(), mm(20.0)), 166);
        assert_eq!(move_bound([a].into_iter(), mm(5.0)), 86);
        assert_eq!(move_bound([b].into_iter(), mm(20.0)), 10);
        assert_eq!(move_bound([a, b].into_iter(), mm(20.0)), 176);
        assert_eq!(move_bound(std::iter::empty(), mm(20.0)), 0);
    }

    /// `AET-WO-1313d`: compaction refuses by name, at once, when its
    /// termination argument fails, instead of running for good.
    /// - A move that leaves the keep-out box behind (`1313c`'s mutant of
    ///   `shift`) does not lower the potential: refused at that move.
    /// - A move of one nanometre lowers it, but far more slowly than the
    ///   argument allows: refused when the moves pass the bound.
    #[test]
    fn a_compaction_whose_termination_argument_fails_is_refused_by_name() {
        let gnd = || Conn::Rail("GND".into());
        let parts = vec![
            mcu(&[("57", net("SDA")), ("58", net("SCL"))]),
            part(
                "Sensor:BME280",
                "Package_LGA:Bosch_LGA-8_2.5x2.5mm_P0.65mm_ClockwisePinNumbering",
                "U2",
                &[("1", gnd()), ("3", net("SDA")), ("4", net("SCL"))],
            ),
        ];
        let items = items(&parts).unwrap();
        let ok = layout_of(&items, &[], &[], Some(bound(100, 100)), None, None);
        assert!(ok.is_ok(), "the design compacts with shift");
        let keep_left_behind: Mover = |p, d| {
            p.origin = (p.origin.0 + d.0, p.origin.1 + d.1);
            p.courtyard = p.courtyard.shift(d);
        };
        let one_nm: Mover = |p, d| shift(p, (d.0.signum(), d.1.signum()));
        for (mover, why) in [
            (keep_left_behind, "the move did not lower its potential"),
            (one_nm, "the moves passed the bound"),
        ] {
            MOVE.with(|m| m.set(mover));
            let t = std::time::Instant::now();
            let Err(e) = layout_of(&items, &[], &[], Some(bound(100, 100)), None, None) else {
                panic!("{why}: compaction was not refused");
            };
            let took = t.elapsed();
            MOVE.with(|m| m.set(shift));
            assert_eq!(
                (e.kind(), e.id()),
                ("CompactionUnbounded", Some("U2")),
                "{e}"
            );
            assert!(e.to_string().contains(why), "{why}: {e}");
            assert!(took < std::time::Duration::from_secs(1), "{why}: {took:?}");
        }
    }

    fn part(
        lib_id: &'static str,
        footprint: &str,
        reference: &str,
        conns: &[(&str, Conn)],
    ) -> Part {
        Part {
            lib_id,
            reference: reference.to_owned(),
            value: "v".to_owned(),
            footprint: footprint.to_owned(),
            conns: conns
                .iter()
                .map(|(n, c)| ((*n).to_owned(), c.clone()))
                .collect(),
            note: None,
            owner: None,
            offboard: BTreeMap::new(),
            seat: None,
            dnp: false,
            beside: None,
        }
    }

    const MCU: &str = "MCU_ST_STM32H7:STM32H753ZITx";
    const LQFP: &str = "Package_QFP:LQFP-144_20x20mm_P0.5mm";
    const R0402: &str = "Resistor_SMD:R_0402_1005Metric";

    fn net(n: &str) -> Conn {
        Conn::Net(n.to_owned())
    }

    /// `AET-WO-4400d`: a seated part's pads and geometry are carried at its
    /// turn, so the parts placed by its pins (its capacitors) target the
    /// turned pins, and its keep-out box is the turned one.
    #[test]
    fn a_seated_part_carries_its_pads_and_geometry_at_its_turn() {
        use aethelgard_ir::orientation::{Edge, Orientation, Toward};
        const FP: &str = "Aethelgard_Sensor:TDK_LGA-14_3x2.5mm_P0.5mm";
        let mut p = part(
            "Aethelgard_Sensor:ICM-42688-P",
            FP,
            "U5",
            &[("8", Conn::Rail("VDD_3V3".into())), ("12", net("IMU_CS"))],
        );
        let pins = |v: &[&str]| v.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
        p.seat = Some(crate::schematic::Seat {
            forward: Edge::Top,
            orientation: Orientation {
                x: Toward::Forward,
                z: Toward::Up,
            },
            x_toward_pins: pins(&["8", "9", "10", "11"]),
            y_toward_pins: pins(&["12", "13", "14"]),
        });
        let parts = [p];
        let items = items(&parts).unwrap();
        let fp = crate::library::footprint(FP).unwrap();
        assert_eq!(items[0].rotation, 90);
        let turned = geometry_at(&fp, "U5", 90).unwrap();
        assert_eq!(items[0].geometry.courtyard, turned.courtyard);
        assert_eq!(items[0].geometry.keep, turned.keep);
        assert_ne!(
            items[0].geometry.courtyard,
            geometry(&fp, "U5").unwrap().courtyard
        );
        // Pad 8, (1.1625, 0.75) mm in the library, turned a quarter.
        assert_eq!(items[0].pads["8"].0, (750_000, -1_162_500));
    }

    /// The MCU with its supply pins wired as the schematic emitter wires
    /// them, plus `extra`.
    fn mcu(extra: &[(&str, Conn)]) -> Part {
        let pins = schematic::pins(&library::symbol(MCU).unwrap()).unwrap();
        let mut conns: Vec<(String, Conn)> = Vec::new();
        for p in pins {
            let n = p.name.as_str();
            let c = if n.starts_with("VDD") || matches!(n, "VBAT" | "VREF+" | "PDR_ON") {
                Conn::Rail("VDD".into())
            } else if n.starts_with("VSS") || n == "BOOT0" {
                Conn::Rail("GND".into())
            } else if n == "VCAP" {
                net(&format!("VCAP{}", p.number))
            } else {
                continue;
            };
            conns.push((p.number, c));
        }
        let mut m = part(MCU, LQFP, "U1", &[]);
        m.conns = conns.into_iter().collect();
        m.conns
            .extend(extra.iter().map(|(n, c)| ((*n).to_owned(), c.clone())));
        m
    }

    #[test]
    fn net_names_are_kicads() {
        let tmp = part(
            "Sensor_Temperature:TMP117xxDRV",
            "Package_SON:WSON-6-1EP_2x2mm_P0.65mm_EP1x1.6mm",
            "U\"3",
            &[
                ("1", net("SCL")),
                ("2", Conn::Rail("GND".into())),
                ("5", Conn::Rail("VDD_3V3".into())),
            ],
        );
        let nets = pin_nets(&tmp).unwrap();
        assert_eq!(nets["1"], "/SCL");
        assert_eq!(nets["2"], "GND");
        assert_eq!(nets["5"], "VDD_3V3");
        assert_eq!(nets["3"], "unconnected-(U\"3-ALERT-Pad3)");
        assert_eq!(nets["6"], "unconnected-(U\"3-SDA-Pad6)");
        assert!(!nets.contains_key("7"), "the exposed pad has no pin");
        assert_eq!(escape("a/b\nc"), "a{slash}bc");
    }

    #[test]
    fn the_exposed_pad_carries_no_net() {
        let parts = [
            mcu(&[]),
            part(
                "Sensor_Temperature:TMP117xxDRV",
                "Package_SON:WSON-6-1EP_2x2mm_P0.65mm_EP1x1.6mm",
                "U3",
                &[("2", Conn::Rail("GND".into()))],
            ),
        ];
        let l = layout(&parts).unwrap();
        assert_eq!(l.pad_nets[&("U3".to_owned(), "2".to_owned())], "GND");
        assert!(!l.pad_nets.contains_key(&("U3".to_owned(), "7".to_owned())));
    }

    /// Many parts with long references around one MCU: no two keep-out
    /// boxes (so no two courtyards) meet, and every courtyard is inside the
    /// outline by at least the board-edge clearance (`AET-WO-1301` §5.3).
    #[test]
    fn many_parts_with_long_references_never_overlap_or_leave_the_board() {
        let mut parts = vec![mcu(&[])];
        let mut mcu_conns = Vec::new();
        for i in 0..60 {
            let n = format!("N{i}");
            mcu_conns.push((format!("{}", 34 + i), net(&n)));
            parts.push(part(
                "Device:R",
                R0402,
                &format!("R_A_VERY_LONG_REFERENCE_DESIGNATOR_{i:03}"),
                &[("1", net(&n)), ("2", Conn::Rail("GND".into()))],
            ));
        }
        parts[0].conns.extend(mcu_conns);
        let l = layout(&parts).unwrap();
        assert_eq!(l.placed.len(), 61);
        let inner = l.outline.grow(-FLOOR_NM);
        for (i, a) in l.placed.iter().enumerate() {
            assert!(
                inner.contains(a.courtyard),
                "{} leaves the board",
                a.reference
            );
            assert!(a.keep.contains(a.courtyard));
            for b in &l.placed[i + 1..] {
                assert!(
                    !a.keep.grow(GAP_NM).overlaps(b.keep),
                    "{} is within {GAP_NM} nm of {}",
                    a.reference,
                    b.reference
                );
                assert!(!a.courtyard.overlaps(b.courtyard));
            }
        }
    }

    /// The placement is a function of the parts, not of their order.
    #[test]
    fn the_board_does_not_depend_on_the_parts_order() {
        let parts = vec![
            mcu(&[("34", net("A")), ("35", net("B"))]),
            part("Device:R", R0402, "R2", &[("1", net("A")), ("2", net("B"))]),
            part(
                "Device:R",
                R0402,
                "R10",
                &[("1", net("B")), ("2", Conn::Rail("GND".into()))],
            ),
            part(
                "Device:C",
                "Capacitor_SMD:C_0402_1005Metric",
                "C1",
                &[("1", net("A"))],
            ),
        ];
        let forward = write("p", &parts, &crate::stack::reference()).unwrap();
        let mut reversed = parts.clone();
        reversed.reverse();
        assert_eq!(
            forward,
            write("p", &reversed, &crate::stack::reference()).unwrap()
        );
        assert!(forward.starts_with("(kicad_pcb\n\t(version 20260206)"));
    }

    /// Parts anchored to one IC, contending for the spots by the same pin:
    /// each takes its place in the IC's draw sequence ([`Anchor::seq`]),
    /// whatever the order of the parts list (`AET-WO-1313c` F1). The draw
    /// sequence here runs against reference order, so neither the list nor
    /// the references can stand in for it.
    ///
    /// [`Anchor::seq`]: schematic::Anchor
    fn anchored_design() -> Vec<Part> {
        let gnd = || Conn::Rail("GND".into());
        let two = |lib: &'static str, fp: &str, r: &str, n: &str| {
            part(lib, fp, r, &[("1", net(n)), ("2", gnd())])
        };
        let at = |p: Part, pin: &str, seq: usize| anchor_to(p, "U2", &[("1", pin)], None, seq);
        vec![
            mcu(&[("34", net("SDA")), ("35", net("SCL"))]),
            bme("U2"),
            at(two("Device:C", C0402, "C9", "SDA"), "3", 0),
            at(two("Device:C", C0402, "C5", "SDA"), "3", 1),
            at(two("Device:R", R0402, "R1", "SDA"), "3", 2),
            at(two("Device:R", R0402, "R7", "SCL"), "4", 3),
        ]
    }

    /// With anchored parts too, the board is a function of the parts, not of
    /// their order: every rotation of the list, and its reverse.
    #[test]
    fn with_anchored_parts_the_board_does_not_depend_on_the_parts_order() {
        let parts = anchored_design();
        let stack = crate::stack::reference();
        // The first in the draw sequence has first pick by U2's pin 3.
        let l = layout(&parts).unwrap();
        let at = |r: &str| l.placed.iter().find(|p| p.reference == r).unwrap().keep;
        let pin = {
            let u2 = l.placed.iter().find(|p| p.reference == "U2").unwrap();
            let items = items(&parts).unwrap();
            let (pad, _) = items[1].pads["3"];
            (u2.origin.0 + pad.0, u2.origin.1 + pad.1)
        };
        let d2 = |k: Rect| {
            let (x, y) = k.centre();
            (x - pin.0).pow(2) + (y - pin.1).pow(2)
        };
        assert!(
            d2(at("C9")) < d2(at("C5")),
            "C9 (seq 0) did not have first pick"
        );
        same_in_every_order(&parts, |p| write("p", p, &stack).unwrap());
    }

    /// `board` gives the same bytes for every rotation of `parts`, and for
    /// each reversed.
    fn same_in_every_order(parts: &[Part], board: impl Fn(&[Part]) -> String) {
        let forward = board(parts);
        for k in 0..parts.len() {
            let mut turned = parts.to_vec();
            turned.rotate_left(k);
            assert_eq!(forward, board(&turned), "rotated by {k}");
            turned.reverse();
            assert_eq!(forward, board(&turned), "rotated by {k}, reversed");
        }
    }

    /// A decoupling capacitor sits beside its own IC's power pin, not the
    /// MCU's, though both are on its rail.
    #[test]
    fn a_decoupling_capacitor_goes_beside_its_ics_power_pin() {
        let vdd = || Conn::Rail("VDD".into());
        let gnd = || Conn::Rail("GND".into());
        let mut cap = part(
            "Device:C",
            "Capacitor_SMD:C_0402_1005Metric",
            "C1",
            &[("1", vdd()), ("2", gnd())],
        );
        cap.owner = Some(schematic::Owner {
            ic: "U2".into(),
            anchor: None,
            decouples: true,
        });
        let parts = vec![
            mcu(&[("34", net("SCL"))]),
            part(
                "Sensor_Temperature:TMP117xxDRV",
                "Package_SON:WSON-6-1EP_2x2mm_P0.65mm_EP1x1.6mm",
                "U2",
                &[("1", net("SCL")), ("5", vdd()), ("2", gnd())],
            ),
            cap,
        ];
        let l = layout(&parts).unwrap();
        let at = |r: &str| l.placed.iter().find(|p| p.reference == r).unwrap().keep;
        let d2 = |a: Rect, b: Rect| {
            let ((ax, ay), (bx, by)) = (a.centre(), b.centre());
            (ax - bx).pow(2) + (ay - by).pow(2)
        };
        assert!(d2(at("C1"), at("U2")) < d2(at("C1"), at("U1")));
        assert!(
            d2(at("C1"), at("U2")) < 4_000_000i64.pow(2),
            "C1 is not beside U2"
        );
    }

    /// What the emitter cannot name or measure is refused, never guessed.
    #[test]
    fn what_the_board_cannot_model_is_refused() {
        let err = |r: Result<Layout, EmitError>| match r {
            Err(EmitError::Internal(m)) => m,
            other => panic!("{:?}", other.map(|l| l.placed.len())),
        };
        // An MCU with its supply pins open: KiCad names a stacked group of
        // unconnected pins after one of them, which is not modelled.
        let m = err(layout(&[part(MCU, LQFP, "U1", &[])]));
        assert!(m.contains("stacked unconnected pin"), "{m}");
        // A symbol pin with no pad in the footprint.
        let mut small = mcu(&[]);
        small.reference = "U9".into();
        small.footprint = R0402.into();
        let m = err(layout(&[mcu(&[]), small]));
        assert!(m.contains("has no pad in"), "{m}");
        let fp = |body: &str| sexpr::parse(&format!("(footprint \"x\" {body})")).unwrap();
        for (body, want) in [
            ("", "no courtyard"),
            (
                "(fp_rect (start -1 -1) (end 1 1) (layer \"F.CrtYd\")) (property \"Reference\" \"R\" (at 0 0 45) (layer \"F.SilkS\") (effects (font (size 1 1))))",
                "at angle 45",
            ),
        ] {
            match geometry(&fp(body), "R1") {
                Err(EmitError::Internal(m)) => assert!(m.contains(want), "{body}: {m}"),
                other => panic!("{body}: {other:?}"),
            }
        }
        // A circle is measured as its box (`AET-WO-1312`, the test pad).
        let g = geometry(
            &fp("(fp_circle (center 0 0) (end 0.6 0.8) (layer \"F.CrtYd\"))"),
            "R1",
        )
        .unwrap();
        assert_eq!(
            (g.courtyard.x0, g.courtyard.y1),
            (-1_000_000, 1_000_000),
            "{g:?}"
        );
        // A text turned 90 degrees is measured turned.
        let g = geometry(
            &fp("(fp_rect (start 0 0) (end 0.1 0.1) (layer \"F.CrtYd\")) (property \"Reference\" \"R\" (at 5 5 90) (layer \"F.SilkS\") (effects (font (size 1 1) (thickness 0.1))))"),
            "R1234567890",
        )
        .unwrap();
        assert!(g.keep.y1 - g.keep.y0 > g.keep.x1 - g.keep.x0, "{g:?}");
    }

    /// `AET-WO-4423` A1b (F17): on the 2 x 2 mm WSON-6 (the TMP117), a `Q` or
    /// `_` over the pin-1 triangle reaches it below the capitals' foot, and
    /// only a reference with such a glyph is judged. `U4` and `REF**` stop at
    /// the capitals' foot; `QU4` puts its `Q` past the triangle by the
    /// emitter's widths, which take every glyph as an `m`, so it is judged
    /// to reach too (KiCad draws it 0.051 mm clear: the rule errs wide).
    #[test]
    fn a_reference_that_descends_onto_its_own_silk_is_found() {
        let fp = library::footprint("Package_SON:WSON-6-1EP_2x2mm_P0.65mm_EP1x1.6mm").unwrap();
        for (reference, reaches) in [
            ("Q_U4", true),
            ("QxU4", true),
            ("A_U4", true),
            ("QU4", true),
            ("U4", false),
            ("REF**", false),
        ] {
            assert_eq!(
                descends_onto_own_silk(&fp, reference).unwrap(),
                reaches,
                "{reference}"
            );
        }
        // A footprint whose reference is not on the silkscreen is not judged.
        let mut fab = fp.clone();
        reference_on_fab(&mut fab);
        assert!(!descends_onto_own_silk(&fab, "Q_U4").unwrap());
    }

    /// The reference text is part of the keep-out box, so a long one moves
    /// the neighbours away.
    #[test]
    fn the_reference_text_widens_the_keep_out_box() {
        let fp = library::footprint(R0402).unwrap();
        let short = geometry(&fp, "R1").unwrap();
        let long = geometry(&fp, "R_A_VERY_LONG_REFERENCE").unwrap();
        assert!(
            short.keep.y0 < short.courtyard.y0,
            "the text sits above the courtyard"
        );
        assert!(long.keep.x1 - long.keep.x0 > 20_000_000, "{long:?}");
        assert_eq!(short.courtyard, long.courtyard);
    }

    /// Two parts with one footprint get distinct UUIDs throughout.
    /// `AET-WO-4300j` D7: a part drawn but not fitted carries KiCad's `dnp`
    /// flag among its footprint's attributes; a fitted one does not.
    #[test]
    fn a_dnp_part_carries_the_dnp_attribute_and_a_fitted_one_does_not() {
        let r = |reference: &str, dnp: bool| {
            let mut p = part(
                "Device:R",
                R0402,
                reference,
                &[("1", net("MOTOR1")), ("2", net("MOTOR1_PD"))],
            );
            p.dnp = dnp;
            p
        };
        let board = write(
            "p",
            &[
                mcu(&[("100", net("MOTOR1"))]),
                r("R1", true),
                r("R2", false),
            ],
            &crate::stack::reference(),
        )
        .unwrap();
        let tree = crate::strict::board(&board).unwrap();
        let attrs: BTreeMap<String, Vec<String>> = tree
            .root()
            .all("footprint")
            .map(|fp| {
                let reference = fp.field("Reference").unwrap().unwrap().to_owned();
                let attr = fp
                    .all("attr")
                    .flat_map(|a| a.texts().map(str::to_owned).collect::<Vec<_>>())
                    .collect();
                (reference, attr)
            })
            .collect();
        assert_eq!(attrs["R1"], ["smd", "dnp"], "{attrs:?}");
        assert_eq!(attrs["R2"], ["smd"], "{attrs:?}");
    }

    /// `AET-WO-4300j` D5: a part that shares no net with an IC, placed
    /// beside a net it does not carry (a motor pull's resistor behind its
    /// link), goes beside that net's IC pad, as a part on the net would.
    #[test]
    fn a_part_placed_beside_a_net_goes_by_that_nets_ic_pad() {
        let on = |beside: Option<&str>| {
            let mut p = part(
                "Device:R",
                R0402,
                "R1",
                &[("1", net("MOTOR1_PD")), ("2", Conn::Rail("GND".into()))],
            );
            p.beside = beside.map(str::to_owned);
            let parts = [mcu(&[("100", net("MOTOR1"))]), p];
            let l = layout(&parts).unwrap();
            let items = items(&parts).unwrap();
            let pad = items[0].pad_on("/MOTOR1").unwrap();
            let r = l.placed.iter().find(|p| p.reference == "R1").unwrap();
            let c = r.courtyard.centre();
            let (dx, dy) = (c.0 - (ORIGIN.0 + pad.0), c.1 - (ORIGIN.1 + pad.1));
            dx * dx + dy * dy
        };
        let (beside, alone) = (on(Some("MOTOR1")), on(None));
        assert!(
            beside < alone,
            "beside the pad {beside} nm^2, by the courtyard's centre {alone} nm^2"
        );
    }

    #[test]
    fn every_uuid_on_the_board_is_distinct() {
        let bme = |r: &str| {
            part(
                "Sensor:BME280",
                "Package_LGA:Bosch_LGA-8_2.5x2.5mm_P0.65mm_ClockwisePinNumbering",
                r,
                &[
                    ("1", Conn::Rail("GND".into())),
                    ("7", Conn::Rail("GND".into())),
                    ("2", Conn::Rail("VDD".into())),
                    ("6", Conn::Rail("VDD".into())),
                    ("8", Conn::Rail("VDD".into())),
                    ("3", net("SDA")),
                    ("4", net("SCL")),
                    ("5", net("SDO")),
                ],
            )
        };
        let board = write(
            "p",
            &[mcu(&[("34", net("SDA"))]), bme("U2"), bme("U3")],
            &crate::stack::reference(),
        )
        .unwrap();
        let uuids: Vec<&str> = board
            .match_indices("(uuid \"")
            .map(|(i, m)| &board[i + m.len()..i + m.len() + 36])
            .collect();
        assert!(uuids.len() > 60, "{}", uuids.len());
        let distinct: BTreeSet<&str> = uuids.iter().copied().collect();
        assert_eq!(distinct.len(), uuids.len());
    }

    #[test]
    fn every_vendored_footprint_has_a_courtyard_inside_its_keep_out_box() {
        for id in [
            LQFP,
            R0402,
            "Package_SON:WSON-6-1EP_2x2mm_P0.65mm_EP1x1.6mm",
            "Capacitor_SMD:C_0402_1005Metric",
            "Package_SO:SOIC-8_5.3x5.3mm_P1.27mm",
            "Package_LGA:Bosch_LGA-8_2.5x2.5mm_P0.65mm_ClockwisePinNumbering",
            "Package_SO:Texas_HSOP-8-1EP_3.9x4.9mm_P1.27mm",
            "Package_TO_SOT_SMD:SOT-23-5",
            "Package_SO:TSSOP-14_4.4x5mm_P0.65mm",
            "Inductor_SMD:L_Vishay_IHLP-5050",
            "Connector_AMASS:AMASS_XT30PW-M_1x02_P2.50mm_Horizontal",
            "Capacitor_SMD:C_0603_1608Metric",
            "Capacitor_SMD:C_1210_3225Metric",
            "Resistor_SMD:R_0603_1608Metric",
            "Sensor_Motion:InvenSense_QFN-24_3x3mm_P0.4mm",
        ] {
            let g = geometry(&library::footprint(id).unwrap(), "R1").unwrap();
            assert!(g.keep.contains(g.courtyard), "{id}");
            assert!(
                g.courtyard.x0 < g.courtyard.x1 && g.courtyard.y0 < g.courtyard.y1,
                "{id}"
            );
        }
    }

    /// A connector of `name` as `design` makes one: pins 1..N on `net`
    /// (the last on GND), the mounting pin on GND.
    fn connector(name: &str, reference: &str, net_name: Option<&str>) -> Part {
        let (sym, fp) = schematic::connector_library(name).unwrap();
        let n = aethelgard_ir::connectors::part(name).unwrap().pins;
        let mut conns: Vec<(String, Conn)> = (1..=n)
            .map(|i| {
                let c = match (net_name, i == n) {
                    (_, true) => Conn::Rail("GND".into()),
                    (Some(x), false) => net(x),
                    (None, false) => Conn::NoConnect,
                };
                (i.to_string(), c)
            })
            .collect();
        conns.push(("MP".into(), Conn::Rail("GND".into())));
        let mut p = part(sym, fp, reference, &[]);
        p.conns = conns.into_iter().collect();
        // The row's name is its value, as the emitter writes it: placement
        // reads the row's opening by it (`AET-WO-4300k` (4)).
        p.value = name.to_owned();
        p
    }

    fn passives() -> Vec<Part> {
        vec![
            mcu(&[("34", net("A")), ("35", net("B"))]),
            part("Device:R", R0402, "R2", &[("1", net("A")), ("2", net("B"))]),
            part(
                "Device:R",
                R0402,
                "R10",
                &[("1", net("B")), ("2", Conn::Rail("GND".into()))],
            ),
        ]
    }

    /// A bound of `width` x `height` whole millimetres.
    fn bound(width: u32, height: u32) -> OutlineBound {
        OutlineBound {
            width: width * 1000,
            height: height * 1000,
        }
    }

    /// `AET-WO-4415` h2: with no power ground declared the group and its ties
    /// are empty, so nothing the placer does changes (INV-08); with one, a
    /// part on it alone is the group's, with the parts its ICs own, and a
    /// part on both nets a tie, even one a member IC owns.
    #[test]
    fn a_power_grounds_group_is_empty_without_one() {
        let mut parts = passives();
        let mut tie = part(
            "Device:R",
            R0402,
            "R70",
            &[
                ("1", Conn::Rail("GND_PWR".into())),
                ("2", Conn::Rail("GND".into())),
            ],
        );
        tie.owner = Some(schematic::Owner {
            ic: "U9".into(),
            anchor: None,
            decouples: false,
        });
        parts.push(tie);
        let mut member = bme("U9");
        member
            .conns
            .insert("1".into(), Conn::Rail("GND_PWR".into()));
        parts.push(member);
        parts.push(part(
            "Device:R",
            R0402,
            "R9",
            &[("1", Conn::Rail("GND_PWR".into())), ("2", net("B"))],
        ));
        let items = items(&parts).unwrap();
        assert_eq!(power_group(&items, None), (Vec::new(), Vec::new()));
        let refs = |v: Vec<usize>| -> Vec<String> {
            v.into_iter()
                .map(|i| items[i].part.reference.clone())
                .collect()
        };
        let (group, ties) = power_group(&items, Some("GND_PWR"));
        assert_eq!(
            (refs(group), refs(ties)),
            (
                vec!["U9".to_owned(), "R9".to_owned()],
                vec!["R70".to_owned()]
            )
        );
    }

    /// `AET-WO-4423` A0b, the port row ([`port_rank`]): three ports of
    /// distinct footprints (4, 10 and 6 circuits) grounded on a power ground
    /// go in the row widest first, west to east. Under an order-only renaming
    /// each footprint is placed at the same coordinates: with a bound (the
    /// canonical rank), every reference class reversed (the ports' J5 and J7
    /// swap); with none (reference order), the ports' J5 and J7 swapped.
    #[test]
    fn the_port_row_is_by_footprint_so_a_renaming_places_it_the_same() {
        let pwr = || Conn::Rail("GND_PWR".into());
        let port = |name: &str, reference: &str| {
            let mut p = connector(name, reference, None);
            for c in p.conns.values_mut() {
                if *c == Conn::Rail("GND".into()) {
                    *c = pwr();
                }
            }
            p
        };
        let mut parts = passives();
        parts.push(part(
            "Device:C",
            C0402,
            "C40",
            &[("1", Conn::Rail("VIN".into())), ("2", pwr())],
        ));
        parts.push(part(
            "Device:R",
            R0402,
            "R70",
            &[("1", pwr()), ("2", Conn::Rail("GND".into()))],
        ));
        parts.push(port("SM04B-GHS-TB", "J5"));
        parts.push(port("SM10B-GHS-TB", "J6"));
        parts.push(port("SM06B-GHS-TB", "J7"));
        // with no bound, reference order still places the other parts
        // (`AET-WO-1313c`), so only the ports are renamed there
        let ports_swapped: Vec<Part> = parts
            .iter()
            .cloned()
            .map(|mut p| {
                p.reference = match p.reference.as_str() {
                    "J5" => "J7".into(),
                    "J7" => "J5".into(),
                    r => r.into(),
                };
                p
            })
            .collect();
        let fp = |p: &[Part], r: &str| {
            let x = p.iter().find(|x| x.reference == r).unwrap();
            x.footprint.clone()
        };
        for (b, renamed) in [
            (Some(bound(100, 100)), references_reversed(&parts)),
            (None, ports_swapped),
        ] {
            assert_ne!(fp(&parts, "J5"), fp(&renamed, "J5"));
            let place = |p: &[Part]| {
                layout_of(&items(p).unwrap(), &[], &[], b, Some("GND_PWR"), None).unwrap()
            };
            let l = place(&parts);
            let mut row: Vec<_> = l
                .placed
                .iter()
                .filter(|q| q.reference.starts_with('J'))
                .map(|q| (q.keep.x0, fp(&parts, &q.reference)))
                .collect();
            row.sort();
            let row: Vec<&str> = row.iter().map(|(_, f)| f.as_str()).collect();
            assert_eq!(
                row,
                [
                    "Connector_JST:JST_GH_SM10B-GHS-TB_1x10-1MP_P1.25mm_Horizontal",
                    "Connector_JST:JST_GH_SM06B-GHS-TB_1x06-1MP_P1.25mm_Horizontal",
                    "Connector_JST:JST_GH_SM04B-GHS-TB_1x04-1MP_P1.25mm_Horizontal",
                ],
                "{b:?}"
            );
            assert_eq!(
                name_free(&parts, &l),
                name_free(&renamed, &place(&renamed)),
                "{b:?}"
            );
        }
    }

    /// `AET-WO-4415` h2b, the lift ([`lift`]): over the row, the deepest
    /// free part and one within [`LIFT_DEPTH_NM`] of it go wholly above
    /// their old tops; a loop-ruled part as deep, an IC, a part west of the
    /// strip's edge, one beyond the window and one off the row stay put. R2,
    /// its straight-up spot under the MCU, lands east of the strip's edge,
    /// where the nearest spot is west of it. A free part above the board's
    /// top, alone over the row, stays put too.
    #[test]
    fn the_lift_moves_the_deepest_free_parts_above_and_leaves_the_rest() {
        let r = |name: &str| part("Device:R", R0402, name, &[("1", net("A")), ("2", net("B"))]);
        let mut ruled = r("R5");
        ruled.owner = Some(schematic::Owner {
            ic: "U9".into(),
            anchor: Some(schematic::Anchor {
                pads: vec![("1".into(), "3".into())],
                loop_rule: Some((2_000_000, "a planted rule")),
                seq: 0,
            }),
            decouples: false,
        });
        let parts = vec![
            r("R1"),
            r("R2"),
            r("R3"),
            r("R4"),
            ruled,
            bme("U9"),
            r("R6"),
            mcu(&[]),
            r("R7"),
        ];
        let items = items(&parts).unwrap();
        let mm = 1_000_000;
        let over = Rect {
            x0: 5 * mm,
            y0: 10 * mm,
            x1: 70 * mm,
            y1: FAR_NM,
        };
        let r2 = items[1].geometry.keep;
        let r2_at = (over.x0 + (r2.x1 - r2.x0) / 2, 19_500_000);
        let u1 = items[7].geometry.keep;
        // each keep's centre: R1 the deepest free part, R2 0.5 mm above it
        // against the strip's edge, R3 2 mm above, R4 deeper but past the
        // row's end, R5 loop-ruled, U9 an IC and R6 west of the edge, each
        // as deep as R1 or deeper; the MCU just above R2; R7 above the top
        let at = |reference: &str| match reference {
            "R1" => (40 * mm, 20 * mm),
            "R2" => r2_at,
            "R3" => (48 * mm, 18 * mm),
            "R4" => (80 * mm, 20_200_000),
            "R5" => (56 * mm, 20 * mm),
            "U9" => (64 * mm, 20_500_000),
            "R6" => (2 * mm, 21 * mm),
            "R7" => (66 * mm, 5 * mm),
            _ => (
                r2_at.0,
                r2_at.1 - (r2.y1 - r2.y0) / 2 - 600_000 - (u1.y1 - u1.y0) / 2,
            ),
        };
        let put = |keep: &[&str]| -> Vec<Option<Placed>> {
            items
                .iter()
                .map(|it| {
                    let g = it.geometry;
                    let (x, y) = at(&it.part.reference);
                    let c = g.keep.centre();
                    let origin = (x - c.0, y - c.1);
                    keep.contains(&it.part.reference.as_str()).then(|| Placed {
                        reference: it.part.reference.clone(),
                        origin,
                        rotation: it.rotation,
                        courtyard: g.courtyard.shift(origin),
                        keep: g.keep.shift(origin),
                    })
                })
                .collect()
        };
        let all = ["R1", "R2", "R3", "R4", "R5", "U9", "R6", "U1", "R7"];
        let mut placed = put(&all);
        let before = placed.clone();
        lift(&items, &mut placed, over).unwrap();
        for (old, new) in before.iter().flatten().zip(placed.iter().flatten()) {
            if ["R1", "R2"].contains(&old.reference.as_str()) {
                assert!(
                    new.keep.y1 <= old.keep.y0,
                    "{} not above: {new:?}",
                    old.reference
                );
                assert!(
                    new.keep.x0 >= over.x0,
                    "{} west of the edge: {new:?}",
                    old.reference
                );
                assert_eq!(new.rotation, old.rotation);
            } else {
                assert_eq!(
                    (new.origin, new.rotation),
                    (old.origin, old.rotation),
                    "{} moved",
                    old.reference
                );
            }
        }
        let mut above = put(&["R7"]);
        let before = above.clone();
        lift(&items, &mut above, over).unwrap();
        let (old, new) = (before[8].as_ref().unwrap(), above[8].as_ref().unwrap());
        assert_eq!(new.origin, old.origin, "R7 moved");
    }

    /// `AET-WO-1313` §2.1: a bound that cannot hold one part, or the parts'
    /// keep-out boxes together, is refused by name before any placement.
    #[test]
    fn a_bound_that_cannot_hold_the_parts_is_refused_before_placement() {
        let parts = passives();
        bound_holds(&parts, bound(100, 100)).unwrap();
        // The MCU's keep-out box is about 23.3 mm a side: 25 mm less two
        // 2 mm margins is 21 mm.
        match bound_holds(&parts, bound(25, 100)) {
            Err(EmitError::OutlineTooSmall {
                reference: Some(r), ..
            }) => assert_eq!(r, "U1"),
            other => panic!("{other:?}"),
        }
        // Every part fits alone at 30 x 30 mm, but not with the others.
        let mut many = passives();
        for i in 0..40 {
            many.push(connector("SM04B-GHS-TB", &format!("J{i}"), None));
        }
        let e = bound_holds(&many, bound(30, 30)).unwrap_err();
        assert_eq!(e.kind(), "OutlineTooSmall");
        assert_eq!(e.id(), None, "{e}");
        // Margins alone: nothing fits inside a 4 x 4 mm bound.
        assert_eq!(
            bound_holds(&parts, bound(4, 4)).unwrap_err().kind(),
            "OutlineTooSmall"
        );
    }

    /// Under a bound the connectors go on the left and right edges, cable
    /// side out (`BOUNDED_PLAN`); a bound the placer cannot reach is
    /// refused with the outline it reached, never a partial board.
    #[test]
    fn under_a_bound_connectors_go_on_the_side_edges_or_the_bound_is_refused() {
        let mut parts = passives();
        for (name, r) in [
            ("SM06B-GHS-TB", "J3"),
            ("SM04B-GHS-TB", "J1"),
            ("SM10B-GHS-TB", "J10"),
        ] {
            parts.push(connector(name, r, None));
        }
        let items = items(&parts).unwrap();
        let l = layout_of(&items, &[], &[], Some(bound(100, 100)), None, None).unwrap();
        let o = l.outline;
        let at = |r: &str| l.placed.iter().find(|p| p.reference == r).unwrap();
        // The canonical rank, by courtyard (none carries a net): J10, J3,
        // J1, each to the side with less length so far: left, right, right.
        for (r, rotation) in [("J10", 270), ("J3", 90), ("J1", 90)] {
            let c = at(r);
            assert_eq!(c.rotation, rotation, "{r}");
            let gap = if rotation == 270 {
                c.courtyard.x0 - o.x0
            } else {
                o.x1 - c.courtyard.x1
            };
            assert!(
                (0..SNAP).contains(&gap),
                "{r}'s cable side is {gap} nm from its edge"
            );
        }
        for (i, a) in l.placed.iter().enumerate() {
            assert!(o.contains(a.keep), "{} leaves the board", a.reference);
            for b in &l.placed[i + 1..] {
                assert!(
                    !a.keep.overlaps(b.keep),
                    "{} overlaps {}",
                    a.reference,
                    b.reference
                );
            }
        }
        // The same parts with no bound: today's bottom row.
        let today = layout(&parts).unwrap();
        assert!(today.placed.iter().all(|p| p.rotation == 0));
        // A bound the keep-out sum allows but the placer cannot reach.
        let (w, h) = (o.x1 - o.x0, o.y1 - o.y0);
        let tight = bound(
            u32::try_from((w - 1) / 1_000_000).unwrap(),
            u32::try_from(h / 1_000_000 + 1).unwrap(),
        );
        bound_holds(&parts, tight).unwrap();
        match layout_of(&items, &[], &[], Some(tight), None, None) {
            Err(EmitError::OutlineUnreachable {
                reached_um_w,
                over_um_w,
                ..
            }) => {
                assert_eq!(reached_um_w, w / 1000);
                assert!(over_um_w > 0);
            }
            other => panic!("{:?}", other.map(|l| l.outline)),
        }
    }

    fn bme(r: &str) -> Part {
        part(
            "Sensor:BME280",
            "Package_LGA:Bosch_LGA-8_2.5x2.5mm_P0.65mm_ClockwisePinNumbering",
            r,
            &[
                ("1", Conn::Rail("GND".into())),
                ("2", Conn::Rail("VDD".into())),
                ("3", net("SDA")),
                ("4", net("SCL")),
            ],
        )
    }

    /// (r): under a bound, an IC that owns an anchored part is placed before
    /// the other ICs, whatever its reference; with no bound, today's
    /// reference order.
    #[test]
    fn under_a_bound_an_ic_owning_anchored_parts_is_placed_first() {
        let mut owned = part("Device:R", R0402, "R1", &[("1", net("SDA"))]);
        owned.owner = Some(schematic::Owner {
            ic: "U9".into(),
            anchor: Some(schematic::Anchor {
                pads: vec![("1".into(), "3".into())],
                loop_rule: None,
                seq: 0,
            }),
            decouples: false,
        });
        let parts = vec![mcu(&[("34", net("SDA"))]), bme("U2"), bme("U9"), owned];
        let items = items(&parts).unwrap();
        let names = |order: Vec<usize>| -> Vec<&str> {
            order
                .into_iter()
                .map(|i| items[i].part.reference.as_str())
                .collect()
        };
        assert_eq!(names(placing_order(&items, None)), ["U1", "U2", "U9", "R1"]);
        let rank = canonical_rank(&items, 0);
        assert_eq!(
            names(placing_order(&items, Some(&rank))),
            ["U1", "U9", "U2", "R1"]
        );
    }

    /// Connectors go at the bottom edge, in reference order.
    #[test]
    fn connectors_go_at_the_bottom_edge_in_reference_order() {
        let mut parts = passives();
        parts.push(connector("SM06B-GHS-TB", "J3", None));
        parts.push(connector("SM04B-GHS-TB", "J1", None));
        parts.push(connector("SM10B-GHS-TB", "J10", None));
        let l = layout(&parts).unwrap();
        let items = items(&parts).unwrap();
        let at = |r: &str| l.placed.iter().find(|p| p.reference == r).unwrap();
        // String order: J1 < J10 < J3.
        let (j1, j10, j3) = (at("J1"), at("J10"), at("J3"));
        assert!(
            j1.keep.x1 < j10.keep.x0 && j10.keep.x1 < j3.keep.x0,
            "connectors are not in reference (string) order left to right"
        );
        assert_eq!(
            j1.origin.1, j3.origin.1,
            "the connectors are not in one row"
        );
        let o = l.outline;
        assert_eq!(o.y1 % SNAP, 0, "the outline's bottom is off the 50 um grid");
        assert_eq!(o.x0 % SNAP, 0, "the outline's left is off the 50 um grid");
        assert_eq!(o.y0 % SNAP, 0, "the outline's top is off the 50 um grid");
        assert_eq!(o.x1 % SNAP, 0, "the outline's right is off the 50 um grid");
        for c in [j1, j10, j3] {
            assert!(
                c.courtyard.y1 <= o.y1,
                "{} courtyard is past the bottom edge",
                c.reference
            );
            assert!(
                c.courtyard.y1 > o.y1 - SNAP,
                "{} courtyard bottom is more than one SNAP above the edge",
                c.reference
            );
            let i = items
                .iter()
                .position(|i| i.part.reference == c.reference)
                .unwrap();
            for pad in items[i].fp.children("pad") {
                let r = pad_box(pad, &c.reference).unwrap();
                assert!(
                    c.origin.1 + r.y1 + route::EDGE_NM <= o.y1,
                    "{} pad {} is nearer the edge than EDGE_NM",
                    c.reference,
                    pad.arg(1).unwrap_or("")
                );
            }
            for other in &l.placed {
                if other.reference == c.reference {
                    continue;
                }
                assert!(
                    !c.keep.grow(IC_GAP_NM).overlaps(other.keep),
                    "{} keep box is within IC_GAP_NM of {}",
                    c.reference,
                    other.reference
                );
            }
        }
        assert!(
            l.placed
                .iter()
                .all(|p| p.keep.y1 <= o.y1 - MARGIN_NM || p.reference.starts_with('J')),
            "a non-connector keep box is within MARGIN_NM of the bottom edge"
        );
    }

    /// A connector moves nothing else.
    #[test]
    fn a_connector_moves_no_other_part() {
        let without = layout(&passives()).unwrap();
        let mut parts = passives();
        parts.push(connector("SM04B-GHS-TB", "J1", Some("A")));
        let with = layout(&parts).unwrap();
        assert_eq!(with.placed.len(), without.placed.len() + 1);
        for p in &without.placed {
            let q = with.placed.iter().find(|q| q.reference == p.reference);
            assert_eq!(
                q.map(|q| q.origin),
                Some(p.origin),
                "adding a connector moved {}",
                p.reference
            );
        }
    }

    /// Every connector part of the IR table fits the edge rule, alone and
    /// together, and the board writes.
    #[test]
    fn every_connector_part_places_and_writes() {
        for row in aethelgard_ir::connectors::PARTS.iter() {
            let mut parts = passives();
            parts.push(connector(row.name, "J1", None));
            let l = layout(&parts).unwrap_or_else(|e| panic!("{} does not place: {e:?}", row.name));
            let j = l.placed.iter().find(|p| p.reference == "J1").unwrap();
            assert!(
                j.courtyard.y1 <= l.outline.y1 && j.courtyard.y1 > l.outline.y1 - SNAP,
                "{} courtyard is not at the edge",
                row.name
            );
            write("p", &parts, &crate::stack::reference())
                .unwrap_or_else(|e| panic!("{} does not write: {e:?}", row.name));
        }
        let all: Vec<Part> = passives()
            .into_iter()
            .chain(
                aethelgard_ir::connectors::PARTS
                    .iter()
                    .enumerate()
                    .map(|(i, r)| connector(r.name, &format!("J{i}"), None)),
            )
            .collect();
        layout(&all).expect("all four connector parts together do not place");
    }

    /// `part` anchored to `ic`'s pads, `seq` in its draw sequence.
    fn anchor_to(
        mut part: Part,
        ic: &str,
        pads: &[(&str, &str)],
        loop_rule: Option<(i64, &'static str)>,
        seq: usize,
    ) -> Part {
        part.owner = Some(schematic::Owner {
            ic: ic.into(),
            anchor: Some(schematic::Anchor {
                pads: pads
                    .iter()
                    .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
                    .collect(),
                loop_rule,
                seq,
            }),
            decouples: false,
        });
        part
    }

    const C0402: &str = "Capacitor_SMD:C_0402_1005Metric";

    /// `AET-WO-1313c`: a design for the order tests under a bound. The MCU
    /// with a part anchored to it; U2 and U3, which own anchored parts (U3's
    /// with a loop rule), their draw sequences against reference order; U4,
    /// which owns none; C20 and C21, which differ only in value, so only
    /// the last tie-break tells them apart; a test point on a signal and one
    /// on `GND`; two connectors on the side edges.
    fn bounded_design() -> Vec<Part> {
        let vdd = || Conn::Rail("VDD".into());
        let gnd = || Conn::Rail("GND".into());
        let two = |lib: &'static str, fp: &str, r: &str, one: Conn, two: Conn| {
            part(lib, fp, r, &[("1", one), ("2", two)])
        };
        let mut c20 = two("Device:C", C0402, "C20", vdd(), gnd());
        c20.value = "100n".into();
        let mut c21 = two("Device:C", C0402, "C21", vdd(), gnd());
        c21.value = "1u".into();
        let tp = |r: &str, c: Conn| {
            let mut p = part(
                schematic::TEST_POINT,
                "TestPoint:TestPoint_Pad_D1.0mm",
                r,
                &[("1", c)],
            );
            p.value = "TestPoint".into();
            p
        };
        vec![
            mcu(&[("34", net("SDA")), ("35", net("SCL")), ("36", net("INT"))]),
            anchor_to(
                two("Device:R", R0402, "R30", net("INT"), vdd()),
                "U1",
                &[("1", "36")],
                None,
                0,
            ),
            bme("U2"),
            anchor_to(
                two("Device:C", C0402, "C9", net("SDA"), gnd()),
                "U2",
                &[("1", "3")],
                None,
                0,
            ),
            anchor_to(
                two("Device:C", C0402, "C5", net("SDA"), gnd()),
                "U2",
                &[("1", "3")],
                None,
                1,
            ),
            anchor_to(
                two("Device:R", R0402, "R7", net("SCL"), vdd()),
                "U2",
                &[("1", "4")],
                None,
                2,
            ),
            bme("U3"),
            anchor_to(
                two("Device:C", C0402, "C12", vdd(), gnd()),
                "U3",
                &[("1", "2")],
                Some((2_000_000, "a test's rule")),
                0,
            ),
            anchor_to(
                two("Device:R", R0402, "R12", net("SDA"), vdd()),
                "U3",
                &[("1", "3")],
                None,
                1,
            ),
            bme("U4"),
            c20,
            c21,
            tp("TP1", net("SDA")),
            tp("TP2", gnd()),
            connector("SM04B-GHS-TB", "J1", Some("SCL")),
            connector("SM06B-GHS-TB", "J2", None),
        ]
    }

    /// Every reference renamed so that each class (its letters and its
    /// length) runs in reverse: the canonical rank's last tie-break, and
    /// every other order references could set, reversed. An owner follows
    /// its IC's new name.
    fn references_reversed(parts: &[Part]) -> Vec<Part> {
        let class = |r: &str| {
            (
                r.chars()
                    .take_while(char::is_ascii_alphabetic)
                    .collect::<String>(),
                r.len(),
            )
        };
        let mut by_class: BTreeMap<(String, usize), Vec<String>> = BTreeMap::new();
        for p in parts {
            by_class
                .entry(class(&p.reference))
                .or_default()
                .push(p.reference.clone());
        }
        let mut to: BTreeMap<String, String> = BTreeMap::new();
        for refs in by_class.values_mut() {
            refs.sort();
            for (a, b) in refs.iter().zip(refs.iter().rev()) {
                to.insert(a.clone(), b.clone());
            }
        }
        parts
            .iter()
            .cloned()
            .map(|mut p| {
                p.reference = to[&p.reference].clone();
                if let Some(o) = p.owner.as_mut() {
                    o.ic = to[&o.ic].clone();
                }
                p
            })
            .collect()
    }

    /// A placement with every name taken out: the outline, and each part's
    /// footprint, origin and rotation, sorted.
    type NameFree = (Rect, Vec<(String, (i64, i64), u16)>);

    fn name_free(parts: &[Part], l: &Layout) -> NameFree {
        let mut v: Vec<_> = l
            .placed
            .iter()
            .map(|p| {
                let part = parts.iter().find(|x| x.reference == p.reference).unwrap();
                (part.footprint.clone(), p.origin, p.rotation)
            })
            .collect();
        v.sort();
        (l.outline, v)
    }

    /// `AET-WO-1313c` §2: under a declared bound the board is a function of
    /// the parts, not of their order: every rotation of the list, and its
    /// reverse, places every part the same, and the reversed list writes the
    /// same bytes. (Writing this bounded board takes over a second in a test
    /// build, the writer's cost on its outline, so the bytes are compared
    /// once.)
    #[test]
    fn under_a_bound_the_board_does_not_depend_on_the_parts_order() {
        let parts = bounded_design();
        let b = Some(bound(100, 100));
        same_in_every_order(&parts, |p| {
            let l = layout_of(&items(p).unwrap(), &[], &[], b, None, None).unwrap();
            let mut placed: Vec<_> = l
                .placed
                .iter()
                .map(|q| (&q.reference, q.origin, q.rotation))
                .collect();
            placed.sort();
            format!("{:?} {placed:?}", l.outline)
        });
        let stack = crate::stack::reference();
        let mut reversed = parts.clone();
        reversed.reverse();
        assert_eq!(
            write_moved("p", &parts, &stack, &[], b).unwrap(),
            write_moved("p", &reversed, &stack, &[], b).unwrap()
        );
    }

    /// `AET-WO-1313c` §2: under a declared bound no reference decides where
    /// anything goes. With every reference class reversed, the reversed
    /// tie-break included, the placement is the same once names are taken
    /// out. With no bound, reference order still decides (today's placer,
    /// kept byte for byte), which this design shows, so the check is not
    /// empty.
    #[test]
    fn under_a_bound_no_reference_decides_a_placement() {
        let parts = bounded_design();
        let renamed = references_reversed(&parts);
        assert_ne!(
            parts.iter().map(|p| &p.reference).collect::<Vec<_>>(),
            renamed.iter().map(|p| &p.reference).collect::<Vec<_>>()
        );
        let place = |p: &[Part], b| {
            name_free(
                p,
                &layout_of(&items(p).unwrap(), &[], &[], b, None, None).unwrap(),
            )
        };
        let b = Some(bound(100, 100));
        assert_eq!(place(&parts, b), place(&renamed, b));
        assert_ne!(place(&parts, None), place(&renamed, None));
    }

    /// `AET-WO-1313c` §5: after compaction every keep-out box is inside the
    /// outline and keeps the placer's gaps ([`GAP_NM`], [`IC_GAP_NM`]
    /// between two ICs), and no part placed after the MCU enters a declared
    /// pair's approach strip. U2 shares only SDA and SCL with the MCU, on the
    /// pins beside the pair's, so its group, compacted toward the MCU's
    /// centre, would cross the strip in front of the pair's pins.
    #[test]
    fn compaction_keeps_the_placers_gaps_and_the_approach_strips() {
        let gnd = || Conn::Rail("GND".into());
        let sensor = |r: &str| {
            part(
                "Sensor:BME280",
                "Package_LGA:Bosch_LGA-8_2.5x2.5mm_P0.65mm_ClockwisePinNumbering",
                r,
                &[("1", gnd()), ("3", net("SDA")), ("4", net("SCL"))],
            )
        };
        let parts = vec![
            mcu(&[
                ("57", net("SDA")),
                ("58", net("SCL")),
                ("55", net("DP")),
                ("56", net("DN")),
            ]),
            sensor("U2"),
            anchor_to(
                part("Device:C", C0402, "C1", &[("1", net("SDA")), ("2", gnd())]),
                "U2",
                &[("1", "3")],
                Some((2_000_000, "a test's rule")),
                0,
            ),
            sensor("U3"),
        ];
        let pairs = [["DP".to_owned(), "DN".to_owned()]];
        let items = items(&parts).unwrap();
        let l = layout_of(&items, &[], &pairs, Some(bound(100, 100)), None, None).unwrap();
        let mcu = l.placed.iter().position(|p| p.reference == "U1").unwrap();
        let strips = approaches(&items[0], l.placed[mcu].courtyard, &pairs);
        assert!(!strips.is_empty());
        for (i, a) in l.placed.iter().enumerate() {
            assert!(
                l.outline.x0 <= a.keep.x0
                    && a.keep.x1 <= l.outline.x1
                    && l.outline.y0 <= a.keep.y0
                    && a.keep.y1 <= l.outline.y1,
                "{} leaves the outline",
                a.reference
            );
            if i != mcu {
                assert!(
                    strips.iter().all(|s| !s.overlaps(a.keep)),
                    "{} enters an approach strip",
                    a.reference
                );
            }
            for (j, b) in l.placed.iter().enumerate().skip(i + 1) {
                let both = is_ic(items[i].part) && is_ic(items[j].part);
                let gap = if both { IC_GAP_NM } else { GAP_NM };
                assert!(
                    !a.keep.grow(gap).overlaps(b.keep),
                    "{} and {} are closer than {gap} nm",
                    a.reference,
                    b.reference
                );
            }
        }
    }

    /// `AET-WO-1322` (7), `1310`: a run with no escape reaches the CLI's
    /// envelope as `{"kind": "PadEscapeExhausted", "id": <the part>,
    /// "message": …}`, the three fields `kind()`, `id()` and the message
    /// give; the router's net and reason do not replace it.
    #[test]
    fn a_run_with_no_escape_keeps_its_shape() {
        let e = unroutable(route::Unroutable {
            net: "N".into(),
            why: "w".into(),
            exhausted: Some(Box::new((
                "U1".into(),
                vec!["7".into(), "8".into(), "9".into()],
            ))),
            work_bound: None,
            neck: None,
            left: Vec::new(),
        });
        assert_eq!(e.kind(), "PadEscapeExhausted");
        assert_eq!(e.id(), Some("U1"));
        assert_eq!(
            e.to_string(),
            "`U1` pads 7, 8, 9 have no escape: no lane on which this run of adjacent connected pads reaches the grid at its width and clearance"
        );
        let e = unroutable(route::Unroutable {
            net: "N".into(),
            why: "w".into(),
            exhausted: None,
            work_bound: None,
            neck: None,
            left: Vec::new(),
        });
        assert_eq!((e.kind(), e.id()), ("Unroutable", Some("N")));
        let e = unroutable(route::Unroutable {
            net: String::new(),
            why: "w".into(),
            exhausted: None,
            work_bound: None,
            neck: None,
            left: Vec::new(),
        });
        assert_eq!((e.kind(), e.id()), ("Unroutable", None));
        // `AET-WO-1323` D1: the work bound, by its own kind and the net.
        let e = unroutable(route::Unroutable {
            net: "N".into(),
            why: "w".into(),
            exhausted: None,
            work_bound: Some(route::WORK),
            neck: None,
            left: Vec::new(),
        });
        assert_eq!((e.kind(), e.id()), ("RouterWorkExceeded", Some("N")));
        assert_eq!(e.to_string(), "the router gave up on net `N`: w");
    }

    /// `AET-WO-4423` A0c: a bounded attempt is judged on its true extent
    /// before the keep-out guard. Over the bound with a box outside its
    /// outline is refused by name at the extent that box needs; within the
    /// bound, a box outside stays an internal error; with every box inside,
    /// the figure is the outline's, as before.
    #[test]
    fn a_bounded_attempt_is_judged_on_its_true_extent_before_the_guard() {
        let mm = |a: i64, b: i64, c: i64, d: i64| Rect {
            x0: a * 1_000_000,
            y0: b * 1_000_000,
            x1: c * 1_000_000,
            y1: d * 1_000_000,
        };
        let bound = OutlineBound {
            width: 100_000,
            height: 100_000,
        };
        let outline = mm(0, 0, 98, 99);
        let inside = ("U1", mm(10, 10, 20, 20));
        let reached = |r: Result<(), EmitError>| match r {
            Err(EmitError::OutlineUnreachable {
                reached_um_w,
                reached_um_h,
                over_um_w,
                over_um_h,
                ..
            }) => (reached_um_w, reached_um_h, over_um_w, over_um_h),
            other => panic!("{other:?}"),
        };
        // over the bound only by the box past the outline's east edge
        assert_eq!(
            reached(judge_bound(
                outline,
                &[inside, ("TP22", mm(90, 50, 105, 53))],
                bound
            )),
            (105_000, 99_000, 5_000, 0)
        );
        // within the bound, a box outside is a construction defect
        let e = judge_bound(outline, &[inside, ("TP22", mm(90, 50, 99, 53))], bound).unwrap_err();
        assert_eq!(
            (
                e.kind(),
                e.to_string()
                    .contains("TP22: a keep-out box outside the outline")
            ),
            ("EmitterError", true),
            "{e}"
        );
        // every box inside: the outline's own figure, refused or not
        assert!(judge_bound(outline, &[inside], bound).is_ok());
        assert_eq!(
            reached(judge_bound(mm(0, 0, 101, 99), &[inside], bound)),
            (101_000, 99_000, 1_000, 0)
        );
    }
}
