//! Supply and ground resistance from a regulator's pad to a load's pins
//! (`AET-WO-1303b`, ruling D5 (b) on PR #222): one net's copper as
//! [`flow`]'s network, and the certified bound between two of its pads.
//!
//! **What is copper here (an inner approximation: Rayleigh lets any copper
//! be left out, which only raises `R`):**
//! - on F.Cu and B.Cu, a square cell of side `h` counts when it lies wholly
//!   inside one of the net's tracks (a stadium), via pads (discs) or pads
//!   (rounded rectangles), or when each of its four, or sixteen, sub-squares
//!   does; and when it is clear of every drilled hole of the net's own
//!   through-hole pads. Coordinates are integers throughout, so the test is
//!   exact;
//! - on an inner plane of the net, a cell counts when it lies inside the
//!   board's outline less [`Model::edge_nm`] and clear of every knockout
//!   (each other net's via and every drilled pad, at
//!   [`Model::knockout_raw`]'s radius) widened by the fill's min-thickness
//!   opening; a cell inside that opening ring counts only where a witness
//!   disc admits it (`witnessed`). A through-hole pad of the net that is
//!   relieved joins no plane: its spokes are not priced (a note);
//! - plane copper outside [`Model::crop_nm`] of the terminals' box is left
//!   out, and so is every plane island no via port reaches, as KiCad drops
//!   islands;
//! - every via of the net on the router's grid, and each through-hole pad
//!   of the net on it (priced as a via with the pad's drill), is
//!   [`flow::via`]: a junction region on each layer whose copper holds it,
//!   priced at the worst hole position within [`Model::hole_offset_nm`] per
//!   axis ([`flow::junction_table`]), and a barrel through the stack. An
//!   outer layer joins only through a port whose rays to the hole lie in
//!   copper and clear of every hole. A via whose pad cannot hold the band
//!   at every hole position, or off the grid, is left out with its hole
//!   kept clear (a note).
//!
//! **Stated conditions:** the verdict carries them, from `conditions`.

use std::collections::{BTreeMap, BTreeSet};

use crate::flow::{
    self, Bound, Cell, FlowError, Hole, Iv, Join, JunctionTable, Network, Region, Sheet,
};
use crate::route::{Board, Layer, Pad, Routed};

/// The physical model's inputs. Lengths in nm unless named otherwise.
#[derive(Clone, Debug)]
pub struct Model {
    /// The cell side, nm ([`PITCH_NM`] in the gate).
    pub h_nm: i64,
    /// Copper's resistivity bound, Ω·mm.
    pub rho: Iv,
    /// Outer and inner copper, minimum and maximum, nm.
    pub outer_nm: (i64, i64),
    pub plane_nm: (i64, i64),
    /// The hole plating's minimum, nm.
    pub plating_nm: i64,
    /// [`flow::junction_core`]'s band, nm.
    pub beta_nm: i64,
    /// The fabricator's hole position tolerance, per axis, nm: every hole
    /// is priced at every position within it.
    pub hole_offset_nm: i64,
    /// The fabricator's finished-hole tolerance, larger and smaller than
    /// drawn, nm: every hole is priced at every size within it.
    pub hole_plus_nm: i64,
    pub hole_minus_nm: i64,
    /// The fabricator's track width tolerance, per mille: a track is priced
    /// at `(1000 − this)/1000` of its drawn width.
    pub track_etch_permille: i64,
    /// A plane's inset from the outline.
    pub edge_nm: i64,
    /// Plane copper further than this from the terminals' box is left out.
    pub crop_nm: i64,
    /// The fill's measured clearance to foreign copper, nm, and the
    /// min-thickness opening added to it ([`Model::knockout_raw`]).
    pub fill_clearance_nm: i64,
    pub opening_nm: i64,
}

impl Model {
    /// The fill's own knockout around copper `d` nm across, before the
    /// min-thickness opening: `d/2` plus the fill clearance, rounded up to
    /// 10 µm, plus [`ARC_NM`].
    pub fn knockout_raw(&self, d: i64) -> i64 {
        let r = d / 2 + d % 2 + self.fill_clearance_nm;
        (r + 9_999) / 10_000 * 10_000 + ARC_NM
    }
}

/// KiCad's arc-approximation error, taken against us on both sides of the
/// opening: a knockout's polygon may reach this much past its circle, and
/// the opening's disc this much short of its radius (KiCad's
/// `ARC_HIGH_DEF`, 0.005 mm; a condition the refill check measures).
pub const ARC_NM: i64 = 5_000;

/// A cell near a fill knockout is copper when it lies within `cover` of a
/// witness point that is at least `clear` from every knockout
/// `(centre, raw radius)` in `near` and inside `inner` (the raw outline
/// shrunk by `clear`). KiCad's opening deflates the raw fill by the
/// min-thickness half-width and inflates it back: a point `clear` (the
/// half-width plus the arc error) inside the raw fill survives the
/// deflate, and the inflate covers every point within `cover` (the
/// half-width less the arc error) of it. Candidates: the cell's centre,
/// pushed by up to `cover` away from each knockout, away from all
/// together, and along the eight compass directions. Exact in integers for
/// the candidate tried; a sufficient test.
fn witnessed(
    cell: (i64, i64, i64),
    near: &[((i64, i64), i64)],
    inner: &dyn Fn((i64, i64)) -> bool,
    cover: i64,
    clear: i64,
) -> bool {
    let w = cover;
    let (x0, y0, h) = cell;
    let cc = (x0 as f64 + h as f64 / 2.0, y0 as f64 + h as f64 / 2.0);
    let mut dirs: Vec<(f64, f64)> = Vec::new();
    let (mut sx, mut sy) = (0.0, 0.0);
    for &((kx, ky), _) in near {
        let (dx, dy) = (cc.0 - kx as f64, cc.1 - ky as f64);
        let d = dx.hypot(dy).max(1.0);
        dirs.push((dx / d, dy / d));
        sx += dx / d;
        sy += dy / d;
    }
    let n = sx.hypot(sy);
    if n > 0.0 {
        dirs.push((sx / n, sy / n));
    }
    for k in 0..8 {
        let a = std::f64::consts::FRAC_PI_4 * k as f64;
        dirs.push((a.cos(), a.sin()));
    }
    let corners = [(x0, y0), (x0 + h, y0), (x0, y0 + h), (x0 + h, y0 + h)];
    let w2 = i128::from(w) * i128::from(w);
    std::iter::once((0.0, 0.0))
        .chain(dirs.iter().flat_map(|&(ux, uy)| {
            (1..=8).map(move |k| {
                let t = w as f64 * k as f64 / 8.0;
                (ux * t, uy * t)
            })
        }))
        .any(|(px, py)| {
            let c = ((cc.0 + px).round() as i64, (cc.1 + py).round() as i64);
            inner(c)
                && corners
                    .iter()
                    .all(|&(px, py)| sq(i128::from(px - c.0)) + sq(i128::from(py - c.1)) <= w2)
                && near.iter().all(|&((kx, ky), r)| {
                    let reach = i128::from(r) + i128::from(clear);
                    sq(i128::from(c.0 - kx)) + sq(i128::from(c.1 - ky)) >= reach * reach
                })
        })
}

/// A convex piece of copper, in nm × 4 (so a cell splits twice exactly).
#[derive(Clone, Copy, Debug)]
enum Shape {
    Disc {
        c: (i128, i128),
        r: i128,
    },
    Stadium {
        a: (i128, i128),
        b: (i128, i128),
        hw: i128,
    },
    /// A rounded rectangle: its inner rectangle and corner radius.
    Round {
        x0: i128,
        y0: i128,
        x1: i128,
        y1: i128,
        r: i128,
    },
}

const S: i128 = 4;

fn sq(v: i128) -> i128 {
    v * v
}

impl Shape {
    fn pad(p: &Pad) -> Shape {
        let r = &p.rect;
        let short = (r.x1 - r.x0).min(r.y1 - r.y0);
        let c = i128::from(p.corner_nm.clamp(0, short / 2));
        let (x0, y0, x1, y1) = (
            S * i128::from(r.x0),
            S * i128::from(r.y0),
            S * i128::from(r.x1),
            S * i128::from(r.y1),
        );
        Shape::Round {
            x0: x0 + S * c,
            y0: y0 + S * c,
            x1: x1 - S * c,
            y1: y1 - S * c,
            r: S * c,
        }
    }

    fn bbox(&self) -> (i128, i128, i128, i128) {
        match *self {
            Shape::Disc { c, r } => (c.0 - r, c.1 - r, c.0 + r, c.1 + r),
            Shape::Stadium { a, b, hw } => (
                a.0.min(b.0) - hw,
                a.1.min(b.1) - hw,
                a.0.max(b.0) + hw,
                a.1.max(b.1) + hw,
            ),
            Shape::Round { x0, y0, x1, y1, r } => (x0 - r, y0 - r, x1 + r, y1 + r),
        }
    }

    fn holds(&self, p: (i128, i128)) -> bool {
        match *self {
            Shape::Disc { c, r } => sq(p.0 - c.0) + sq(p.1 - c.1) <= sq(r),
            Shape::Stadium { a, b, hw } => {
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let (px, py) = (p.0 - a.0, p.1 - a.1);
                let dot = px * dx + py * dy;
                let l2 = dx * dx + dy * dy;
                if dot <= 0 || l2 == 0 {
                    sq(px) + sq(py) <= sq(hw)
                } else if dot >= l2 {
                    sq(p.0 - b.0) + sq(p.1 - b.1) <= sq(hw)
                } else {
                    let cross = px * dy - py * dx;
                    // cross² ≤ hw² l2, in i128: |cross| < 2⁶⁴ here
                    let (c2, h2) = (cross.unsigned_abs().pow(2), (hw * hw) as u128 * l2 as u128);
                    c2 <= h2
                }
            }
            Shape::Round { x0, y0, x1, y1, r } => {
                let dx = (x0 - p.0).max(0).max(p.0 - x1);
                let dy = (y0 - p.1).max(0).max(p.1 - y1);
                sq(dx) + sq(dy) <= sq(r)
            }
        }
    }

    /// The square `[x0, x1] × [y0, y1]` lies wholly inside (convex: its
    /// corners do).
    fn holds_square(&self, x0: i128, y0: i128, x1: i128, y1: i128) -> bool {
        [(x0, y0), (x1, y0), (x0, y1), (x1, y1)]
            .iter()
            .all(|&p| self.holds(p))
    }
}

/// The square is clear of the open disc: its nearest point is at least `r`
/// from `c`.
fn clear(x0: i128, y0: i128, x1: i128, y1: i128, c: (i128, i128), r: i128) -> bool {
    let dx = (x0 - c.0).max(0).max(c.0 - x1);
    let dy = (y0 - c.1).max(0).max(c.1 - y1);
    sq(dx) + sq(dy) >= sq(r)
}

fn in_union(
    shapes: &[Shape],
    cand: &[usize],
    x0: i128,
    y0: i128,
    x1: i128,
    y1: i128,
    depth: u32,
) -> bool {
    if cand.iter().any(|&k| shapes[k].holds_square(x0, y0, x1, y1)) {
        return true;
    }
    if depth == 0 {
        return false;
    }
    let (mx, my) = ((x0 + x1) / 2, (y0 + y1) / 2);
    [
        (x0, y0, mx, my),
        (mx, y0, x1, my),
        (x0, my, mx, y1),
        (mx, my, x1, y1),
    ]
    .iter()
    .all(|&(a, b, c, d)| in_union(shapes, cand, a, b, c, d, depth - 1))
}

/// A via of the net: its centre, pad and drill. A through-hole pad of the
/// net is one too (the §7.1 row: its barrel takes the pad's drill), its pad
/// the largest disc its copper holds.
#[derive(Clone, Debug)]
pub struct ViaAt {
    pub at: (i64, i64),
    pub via_nm: i64,
    pub drill_nm: i64,
    /// A through-hole pad whose plane join is a thermal relief: its spokes
    /// are not priced, so it joins no plane (`ReliefUnpriced`, noted).
    pub relief: bool,
}

/// One layer's copper cells (junction regions left out), its minimum
/// thickness, nm, and whether it is a plane.
pub struct LayerCopper {
    pub name: String,
    pub cells: Vec<Cell>,
    pub t_min_nm: i64,
    pub plane: bool,
}

/// A via geometry's junction region and its faces priced over every hole
/// position ([`flow::junction_table`]).
pub struct Junction {
    pub region: Region,
    pub table: JunctionTable,
}

/// The tolerance square is cut into this many boxes a side for
/// [`flow::junction_table`].
pub const OFFSET_BOXES: usize = 16;

/// A via the network uses: where it is, its junction (an index into
/// [`NetCopper::junctions`]), and each layer it joins with that layer's
/// port faces.
pub struct ViaUse {
    pub via: ViaAt,
    pub junction: usize,
    pub joins: Vec<(usize, Vec<usize>)>,
}

/// One net's copper, ready for any pair of terminals.
pub struct NetCopper {
    pub net: String,
    /// The grid's origin: every via centre is a cell corner.
    pub origin: (i64, i64),
    pub h_nm: i64,
    /// Each copper layer, top to bottom.
    pub layers: Vec<LayerCopper>,
    pub junctions: Vec<Junction>,
    pub vias: Vec<ViaUse>,
    /// The barrel's rows, top to bottom, each a height range in mm; layer
    /// `k`'s copper is row `2k`.
    pub rows: Vec<(Iv, Iv)>,
    /// What was left out, for the record.
    pub notes: Vec<String>,
    /// Each via geometry left out because its pad cannot hold the band
    /// (pad, drill), with the pad that would, nm.
    pub unfit: Vec<(i64, i64, i64)>,
}

/// Why no bound.
#[derive(Clone, Debug, PartialEq)]
pub enum Refusal {
    /// A named refusal: kind and message.
    Named(&'static str, String),
    Flow(FlowError),
}

/// The pad `reference`.`number`, on the net.
pub fn pad<'a>(
    board: &'a Board,
    net: &str,
    reference: &str,
    number: &str,
) -> Result<&'a Pad, Refusal> {
    board
        .parts
        .iter()
        .filter(|p| p.reference == reference)
        .flat_map(|p| p.pads.iter())
        .find(|p| p.number == number && p.net.as_deref() == Some(net))
        .ok_or_else(|| {
            Refusal::Named(
                "TerminalMissing",
                format!("{reference}.{number} is not a pad of `{net}`"),
            )
        })
}

/// The plating shell's outer radius, nm, at the smallest and the largest
/// finished hole: the drawn hole less or plus the fabricator's tolerance,
/// halved, plus the plating's minimum. Plating at least that thick lines
/// the finished wall, and the layer's copper meets it, so the shell at
/// either radius is copper; the actual radius is anywhere between.
fn shell_radii(drill_nm: i64, m: &Model) -> (i64, i64) {
    let lo = (drill_nm - m.hole_minus_nm) / 2 + m.plating_nm;
    let hi = (drill_nm + m.hole_plus_nm + 1) / 2 + m.plating_nm;
    (lo, hi)
}

/// The shell radii, mm, in [`HOLE_SIZE_SLICES`] closed intervals covering
/// `[lo, hi]` nm: each a junction table's own, so the worst over the hole's
/// size is a worst over boxes.
fn shell_slices(lo: i64, hi: i64) -> Vec<Iv> {
    let n = HOLE_SIZE_SLICES as i64;
    (0..n)
        .map(|k| {
            let a = lo + (hi - lo) * k / n;
            let b = lo + ((hi - lo) * (k + 1) + n - 1) / n;
            Iv {
                lo: Iv::ratio(a, 1_000_000).lo,
                hi: Iv::ratio(b, 1_000_000).hi,
            }
        })
        .collect()
}

/// The hole a via's barrel is priced at. The barrel's sheet coefficient
/// `ρ·r/A(r)`, `A = t(2r − t)/2`, falls as `r` grows
/// (`d/dr r/(2r − t) = −t/(2r − t)²`): its worst is at the smallest shell.
/// The columns' widths come from the junction table, over every radius.
fn barrel_hole(drill_nm: i64, m: &Model) -> Hole {
    Hole {
        r_d: Iv::ratio(shell_radii(drill_nm, m).0, 1_000_000),
        beta: Iv::ratio(m.beta_nm, 1_000_000),
        t_p: Iv::ratio(m.plating_nm, 1_000_000),
        rho: m.rho,
    }
}

/// A hole kept clear of the net's copper, nm: the largest finished hole at
/// every position the tolerances allow.
fn hole_clear(drill_nm: i64, m: &Model) -> i64 {
    hole_radius(drill_nm + m.hole_plus_nm, m.hole_offset_nm)
}

/// A via's junction reach, nm: the largest shell radius (the hole drilled
/// `drill_nm` at its largest finished size, plus the plating's minimum),
/// the band `beta_nm`, and the furthest the tolerance moves the hole's
/// centre, `⌈e·√2⌉`, plus 1. Its region is the cells meeting the open disc
/// of this radius ([`Region::new`]). The router keeps a judged net's vias
/// apart by the same regions (`AET-WO-1324`), so the two read one formula.
pub fn junction_reach(
    drill_nm: i64,
    hole_plus_nm: i64,
    plating_nm: i64,
    beta_nm: i64,
    hole_offset_nm: i64,
) -> i64 {
    (drill_nm + hole_plus_nm + 1) / 2 + plating_nm + beta_nm + hole_radius(0, hole_offset_nm) + 1
}

/// The via pad, nm, that holds the band at the largest shell and every
/// position: twice the junction reach, rounded up to 10 µm.
fn pad_needed(drill_nm: i64, m: &Model) -> i64 {
    let r = junction_reach(
        drill_nm,
        m.hole_plus_nm,
        m.plating_nm,
        m.beta_nm,
        m.hole_offset_nm,
    );
    (2 * r + 9_999) / 10_000 * 10_000
}

/// A hole's clearance radius in nm: its drill's radius plus the largest
/// distance the tolerance moves its centre, `e·√2` (per axis), rounded up.
fn hole_radius(drill_nm: i64, e_nm: i64) -> i64 {
    let r = drill_nm / 2 + drill_nm % 2;
    r + crate::stack::diagonal_nm(e_nm)
}

/// The convex hull `hull` (nm) lies inside the union of `shapes` (nm × 4):
/// each square of a cover of the hull's box that meets the hull lies wholly
/// inside one shape, splitting each square into four up to `depth` times.
/// The cover's side is rounded up to a multiple of `2^depth`, so every
/// square is integral and the test exact (at the shapes' own scale, where
/// the stadium test's products stay inside `u128`).
fn hull_in_copper(hull: &[(i64, i64)], shapes: &[Shape], depth: u32) -> bool {
    let x0 = S * i128::from(hull.iter().map(|p| p.0).min().unwrap());
    let y0 = S * i128::from(hull.iter().map(|p| p.1).min().unwrap());
    let w = S * i128::from(hull.iter().map(|p| p.0).max().unwrap()) - x0;
    let hgt = S * i128::from(hull.iter().map(|p| p.1).max().unwrap()) - y0;
    let unit = 1i128 << depth;
    let side = (w.max(hgt).max(1) + unit - 1) / unit * unit;
    let hq: Vec<(i128, i128)> = hull
        .iter()
        .map(|&(x, y)| (S * i128::from(x), S * i128::from(y)))
        .collect();
    fn go(
        hq: &[(i128, i128)],
        shapes: &[Shape],
        x0: i128,
        y0: i128,
        side: i128,
        depth: u32,
    ) -> bool {
        if !flow::overlaps(hq, (x0, y0, x0 + side, y0 + side)) {
            return true;
        }
        if shapes
            .iter()
            .any(|sh| sh.holds_square(x0, y0, x0 + side, y0 + side))
        {
            return true;
        }
        if depth == 0 {
            return false;
        }
        let h = side / 2;
        [(x0, y0), (x0 + h, y0), (x0, y0 + h), (x0 + h, y0 + h)]
            .iter()
            .all(|&(a, b)| go(hq, shapes, a, b, h, depth - 1))
    }
    go(&hq, shapes, x0, y0, side, depth)
}

/// The convex hull (counter-clockwise, nm) meets no open hole disc
/// `(centre, radius)`: each centre lies outside the hull, at least its
/// radius from every edge. Exact in integers.
fn hull_clear_of_holes(hull: &[(i64, i64)], holes: &[((i64, i64), i64)]) -> bool {
    holes.iter().all(|&(c, r)| {
        let r2 = i128::from(r) * i128::from(r);
        let n = hull.len();
        let mut inside = n >= 3;
        for k in 0..n {
            let (a, b) = (hull[k], hull[(k + 1) % n]);
            let (ex, ey) = (i128::from(b.0 - a.0), i128::from(b.1 - a.1));
            let (px, py) = (i128::from(c.0 - a.0), i128::from(c.1 - a.1));
            let cross = ex * py - ey * px;
            if cross < 0 {
                inside = false;
            }
            let dot = ex * px + ey * py;
            let l2 = ex * ex + ey * ey;
            let near = if dot <= 0 || l2 == 0 {
                px * px + py * py < r2
            } else if dot >= l2 {
                let (qx, qy) = (i128::from(c.0 - b.0), i128::from(c.1 - b.1));
                qx * qx + qy * qy < r2
            } else {
                // cross² < r² l2, in u128: |cross| < 2⁶³ here
                cross.unsigned_abs().pow(2) < (r2 as u128) * (l2 as u128)
            };
            if near {
                return false;
            }
        }
        !inside
    })
}

/// The net's copper on the grid, planes cropped to `crop_nm` around
/// `terminals`.
pub fn copper(
    board: &Board,
    routed: &Routed,
    net: &str,
    terminals: &[&Pad],
    m: &Model,
) -> Result<NetCopper, Refusal> {
    let stack = &board.stack;
    let h = m.h_nm;
    let e = m.hole_offset_nm;
    let rule = stack.rule(net);
    let mut vias: Vec<ViaAt> = routed
        .vias
        .iter()
        .filter(|v| v.net == net)
        .map(|v| ViaAt {
            at: v.at,
            via_nm: rule.via_nm,
            drill_nm: rule.drill_nm,
            relief: false,
        })
        .collect();
    for a in routed.arrays.iter().filter(|a| a.net == net) {
        vias.extend(a.at.iter().map(|&at| ViaAt {
            at,
            via_nm: a.via_nm,
            drill_nm: a.drill_nm,
            relief: false,
        }));
    }
    for p in board.parts.iter().flat_map(|p| p.pads.iter()) {
        if let (Some(drill), Some(n)) = (p.drill_nm, p.net.as_deref())
            && n == net
        {
            let r = &p.rect;
            vias.push(ViaAt {
                at: ((r.x0 + r.x1) / 2, (r.y0 + r.y1) / 2),
                via_nm: (r.x1 - r.x0).min(r.y1 - r.y0),
                drill_nm: drill,
                relief: p.join == Some(crate::stack::Join::Relief),
            });
        }
    }
    // the grid's origin: the routed vias' corner (the router's grid); a
    // via off it (a thermal array's) is left out, its hole kept clear
    let origin = routed
        .vias
        .iter()
        .find(|v| v.net == net)
        .or(routed.vias.first())
        .map_or((0, 0), |v| (v.at.0.rem_euclid(h), v.at.1.rem_euclid(h)));
    let on_grid = |v: &ViaAt| {
        (v.at.0 - origin.0).rem_euclid(h) == 0 && (v.at.1 - origin.1).rem_euclid(h) == 0
    };
    let (mut vias, mut off): (Vec<ViaAt>, Vec<ViaAt>) = vias.into_iter().partition(on_grid);
    let mut notes = Vec::new();
    if !off.is_empty() {
        notes.push(format!(
            "{} of the net's vias are off the {h} nm grid and left out (their holes kept clear): {:?}",
            off.len(),
            off.iter().map(|v| v.at).collect::<Vec<_>>()
        ));
    }
    // each via geometry's junction region, priced once; a geometry whose
    // region cannot hold the band at every hole position, or is not
    // star-shaped from each, is left out like an off-grid via
    let mut junctions: Vec<Junction> = Vec::new();
    let mut by_geometry: BTreeMap<(i64, i64), Option<usize>> = BTreeMap::new();
    let mut unfit: Vec<(i64, i64, i64)> = Vec::new();
    let beta = Iv::ratio(m.beta_nm, 1_000_000);
    let t_p = Iv::ratio(m.plating_nm, 1_000_000);
    let e_mm = Iv::ratio(e, 1_000_000).hi;
    let h_mm = h as f64 / 1e6;
    for v in &vias {
        let key = (v.via_nm, v.drill_nm);
        if by_geometry.contains_key(&key) {
            continue;
        }
        // the shell: the plating's minimum on the finished wall, whose
        // radius is anywhere from the smallest to the largest finished hole
        let (r_lo, r_hi) = shell_radii(v.drill_nm, m);
        // the band's outer circle about any centre the tolerance allows, at
        // the largest shell, r0 + e√2: the region (cells meeting that disc)
        // holds it, and the via pad must too, (R − r0)² ≥ 2e², R − r0 > 0
        let r0 = Iv::ratio(r_hi, 1_000_000).add(beta).hi;
        let reach = junction_reach(v.drill_nm, m.hole_plus_nm, m.plating_nm, m.beta_nm, e);
        let region = Region::new(h, reach);
        let room = (v.via_nm as f64 / 2e6) - r0;
        let fits = v.drill_nm > m.hole_minus_nm
            && room > 0.0
            && Iv::exact(room).sqr().lo >= Iv::exact(e_mm).sqr().scale(2.0).hi;
        let priced = if fits && region.rays_inside(h, e) {
            let faces: Vec<(f64, (i64, i64), f64)> = region
                .faces
                .iter()
                .map(|f| (f.d0 as f64 * h_mm, f.normal, f.u0 as f64 * h_mm))
                .collect();
            match shell_slices(r_lo, r_hi)
                .into_iter()
                .map(|r_d| flow::junction_table(&faces, h_mm, e_mm, OFFSET_BOXES, r_d, beta, t_p))
                .collect::<Result<Vec<_>, _>>()
                .map(flow::JunctionTable::merge)
            {
                Ok(table) => {
                    junctions.push(Junction { region, table });
                    Some(junctions.len() - 1)
                }
                Err(_) => None,
            }
        } else {
            None
        };
        if priced.is_none() {
            notes.push(format!(
                "a {}/{} nm via's junction cannot hold the band at every hole size and position the fabricator's tolerances allow: such vias are left out; a via pad of at least {} mm holds it",
                v.via_nm,
                v.drill_nm,
                pad_needed(v.drill_nm, m) as f64 / 1e6
            ));
            unfit.push((v.via_nm, v.drill_nm, pad_needed(v.drill_nm, m)));
        }
        by_geometry.insert(key, priced);
    }
    let (kept, unpriced): (Vec<ViaAt>, Vec<ViaAt>) = vias
        .into_iter()
        .partition(|v| by_geometry[&(v.via_nm, v.drill_nm)].is_some());
    vias = kept;
    off.extend(unpriced);
    // holes kept clear: an off-grid or unpriced via's, and the net's own
    // through-hole pads', each at its drill plus the tolerance
    let own_drilled: Vec<&Pad> = board
        .parts
        .iter()
        .flat_map(|p| p.pads.iter())
        .filter(|p| p.net.as_deref() == Some(net) && p.drill_nm.is_some())
        .collect();
    let mut holes: Vec<((i64, i64), i64)> = off
        .iter()
        .map(|v| (v.at, hole_clear(v.drill_nm, m)))
        .collect();
    for p in &own_drilled {
        let c = ((p.rect.x0 + p.rect.x1) / 2, (p.rect.y0 + p.rect.y1) / 2);
        // a priced pad's hole is inside its own junction region
        if !vias.iter().any(|v| v.at == c) {
            holes.push((c, hole_clear(p.drill_nm.unwrap_or(0), m)));
        }
    }
    // the crop: the terminals' box, grown
    let mut bx = (i64::MAX, i64::MAX, i64::MIN, i64::MIN);
    for p in terminals {
        bx = (
            bx.0.min(p.rect.x0),
            bx.1.min(p.rect.y0),
            bx.2.max(p.rect.x1),
            bx.3.max(p.rect.y1),
        );
    }
    let o = board.outline;
    let crop = (
        (bx.0 - m.crop_nm).max(o.x0),
        (bx.1 - m.crop_nm).max(o.y0),
        (bx.2 + m.crop_nm).min(o.x1),
        (bx.3 + m.crop_nm).min(o.y1),
    );
    let cell_of = |x: i64| (x - origin.0).div_euclid(h);
    let row_of = |y: i64| (y - origin.1).div_euclid(h);
    let (i0, j0, i1, j1) = (
        cell_of(crop.0),
        row_of(crop.1),
        cell_of(crop.2),
        row_of(crop.3),
    );
    let corner = |i: i64, j: i64| {
        (
            S * i128::from(origin.0 + i * h),
            S * i128::from(origin.1 + j * h),
        )
    };
    let hs = S * i128::from(h);
    let centre = |v: &ViaAt| ((v.at.0 - origin.0) / h, (v.at.1 - origin.1) / h);
    // every via's region cells, which no sheet holds; two regions meeting is
    // refused by name
    let mut in_region: BTreeSet<Cell> = BTreeSet::new();
    for v in &vias {
        let c = centre(v);
        let jn = &junctions[by_geometry[&(v.via_nm, v.drill_nm)].unwrap_or(0)];
        for &(i, j) in &jn.region.cells {
            if !in_region.insert((c.0 + i, c.1 + j)) {
                return Err(Refusal::Named(
                    "ViaRegionsOverlap",
                    format!("the via at {:?}'s junction region meets another's", v.at),
                ));
            }
        }
    }
    let mut layers = Vec::new();
    let mut eligible: Vec<BTreeSet<Cell>> = Vec::new();
    let mut outer_shapes: Vec<Vec<Shape>> = Vec::new();
    for name in &stack.copper {
        let outer = name == "F.Cu" || name == "B.Cu";
        // the plane's net as the stack spells it, which its zone carries
        let plane_net = stack
            .planes
            .iter()
            .find(|(l, n)| l == name && (crate::extract::board_net(n) == net || n == net))
            .map(|(_, n)| n.as_str());
        let mut cells = Vec::new();
        if outer {
            let layer = if name == "F.Cu" { Layer::F } else { Layer::B };
            let mut shapes = Vec::new();
            for s in routed
                .segments
                .iter()
                .filter(|s| s.net == net && s.layer == layer)
            {
                let a = (S * i128::from(s.start.0), S * i128::from(s.start.1));
                let b = (S * i128::from(s.end.0), S * i128::from(s.end.1));
                // the narrowest the etch tolerance allows, rounded down
                shapes.push(Shape::Stadium {
                    a,
                    b,
                    hw: S * i128::from(s.width_nm) * i128::from(1000 - m.track_etch_permille)
                        / 2000,
                });
            }
            for v in &vias {
                shapes.push(Shape::Disc {
                    c: (S * i128::from(v.at.0), S * i128::from(v.at.1)),
                    r: S * i128::from(v.via_nm) / 2,
                });
            }
            for p in board.parts.iter().flat_map(|p| p.pads.iter()) {
                if p.net.as_deref() == Some(net) && (p.drill_nm.is_some() || layer == Layer::F) {
                    shapes.push(Shape::pad(p));
                }
            }
            let holes4: Vec<((i128, i128), i128)> = holes
                .iter()
                .map(|&(c, r)| {
                    (
                        (S * i128::from(c.0), S * i128::from(c.1)),
                        S * i128::from(r),
                    )
                })
                .collect();
            // each shape's cells
            let mut cand: BTreeMap<(i64, i64), Vec<usize>> = BTreeMap::new();
            for (k, sh) in shapes.iter().enumerate() {
                let (x0, y0, x1, y1) = sh.bbox();
                let lo_i = ((x0 / S) as i64 - origin.0).div_euclid(h);
                let lo_j = ((y0 / S) as i64 - origin.1).div_euclid(h);
                let hi_i = ((x1 / S) as i64 - origin.0).div_euclid(h);
                let hi_j = ((y1 / S) as i64 - origin.1).div_euclid(h);
                // outer copper is not cropped: it is small
                for i in lo_i..=hi_i {
                    for j in lo_j..=hi_j {
                        cand.entry((i, j)).or_default().push(k);
                    }
                }
            }
            for (&(i, j), ks) in &cand {
                if in_region.contains(&(i, j)) {
                    continue;
                }
                let (x0, y0) = corner(i, j);
                let (x1, y1) = (x0 + hs, y0 + hs);
                if !holes4.iter().all(|&(c, r)| clear(x0, y0, x1, y1, c, r)) {
                    continue;
                }
                if in_union(&shapes, ks, x0, y0, x1, y1, 2) {
                    cells.push((i, j));
                }
            }
            layers.push(LayerCopper {
                name: name.clone(),
                cells,
                t_min_nm: m.outer_nm.0,
                plane: false,
            });
            eligible.push(BTreeSet::new());
            outer_shapes.push(shapes);
        } else if let Some(plane_net) = plane_net {
            // the plane's own region (`AET-WO-4415` f), the outline until a
            // region is drawn
            let region = routed.region_of(plane_net, name, o);
            let inside = |x0: i64, y0: i64, x1: i64, y1: i64, d: i64| {
                crate::route::covers(
                    &region,
                    crate::pcb::Rect {
                        x0: x0 - d,
                        y0: y0 - d,
                        x1: x1 + d,
                        y1: y1 + d,
                    },
                )
            };
            // every knockout: its centre, raw radius and whether the fill's
            // opening applies beside it (a hole of the net's own is not the
            // fill's: no opening, no witness)
            let mut knockouts: Vec<((i64, i64), i64, bool)> = Vec::new();
            for v in routed.vias.iter().filter(|v| v.net != net) {
                knockouts.push((v.at, m.knockout_raw(stack.rule(&v.net).via_nm), true));
            }
            for a in routed.arrays.iter().filter(|a| a.net != net) {
                for &at in &a.at {
                    knockouts.push((at, m.knockout_raw(a.via_nm), true));
                }
            }
            for p in board
                .parts
                .iter()
                .flat_map(|p| p.pads.iter())
                .filter(|p| p.drill_nm.is_some())
                .filter(|p| {
                    // a solidly joined pad of the net that is a priced via
                    // is plane copper, not a knockout
                    let c = ((p.rect.x0 + p.rect.x1) / 2, (p.rect.y0 + p.rect.y1) / 2);
                    !(p.net.as_deref() == Some(net)
                        && p.join != Some(crate::stack::Join::Relief)
                        && vias.iter().any(|v| v.at == c))
                })
            {
                let (w, hh) = (
                    (p.rect.x1 - p.rect.x0) as f64,
                    (p.rect.y1 - p.rect.y0) as f64,
                );
                let diag = w.hypot(hh).ceil() as i64 + 1;
                let c = ((p.rect.x0 + p.rect.x1) / 2, (p.rect.y0 + p.rect.y1) / 2);
                knockouts.push((c, m.knockout_raw(diag), true));
            }
            for &(c, r) in &holes {
                knockouts.push((c, r, false));
            }
            // a cell meeting a raw knockout is out; one meeting only the
            // opening's ring is copper if witnessed ([`witnessed`])
            let (cover, wit) = (m.opening_nm - ARC_NM, m.opening_nm + ARC_NM);
            let mut out: BTreeSet<(i64, i64)> = BTreeSet::new();
            let mut ring: BTreeMap<(i64, i64), Vec<usize>> = BTreeMap::new();
            for (k, &(c, r, opens)) in knockouts.iter().enumerate() {
                let reach = if opens { r + m.opening_nm } else { r };
                let cc = (S * i128::from(c.0), S * i128::from(c.1));
                for i in cell_of(c.0 - reach)..=cell_of(c.0 + reach) {
                    for j in row_of(c.1 - reach)..=row_of(c.1 + reach) {
                        let (x0, y0) = corner(i, j);
                        if !clear(x0, y0, x0 + hs, y0 + hs, cc, S * i128::from(r)) {
                            out.insert((i, j));
                        } else if !clear(x0, y0, x0 + hs, y0 + hs, cc, S * i128::from(reach)) {
                            ring.entry((i, j)).or_default().push(k);
                        }
                    }
                }
            }
            let raw_edge = m.edge_nm - m.opening_nm;
            let inner = |c: (i64, i64)| inside(c.0, c.1, c.0, c.1, raw_edge + wit);
            let mut admitted = 0usize;
            for &(i, j) in ring.keys() {
                if out.contains(&(i, j)) {
                    continue;
                }
                let (x0, y0) = (origin.0 + i * h, origin.1 + j * h);
                // every fill knockout whose opening could reach a witness
                let near: Vec<((i64, i64), i64)> = knockouts
                    .iter()
                    .filter(|(c, r, _)| {
                        let d = r + 2 * wit + 2 * h;
                        (c.0 - x0).abs() <= d && (c.1 - y0).abs() <= d
                    })
                    .map(|&(c, r, _)| (c, r))
                    .collect();
                let hard = ring[&(i, j)].iter().any(|&k| !knockouts[k].2);
                if hard || !witnessed((x0, y0, h), &near, &inner, cover, wit) {
                    out.insert((i, j));
                } else {
                    admitted += 1;
                }
            }
            if admitted > 0 {
                notes.push(format!(
                    "{name}: {admitted} cells inside a knockout's opening ring admitted by a witness disc"
                ));
            }
            let mut ok = BTreeSet::new();
            for i in i0..=i1 {
                for j in j0..=j1 {
                    let (x0, y0) = (origin.0 + i * h, origin.1 + j * h);
                    if inside(x0, y0, x0 + h, y0 + h, m.edge_nm) && !out.contains(&(i, j)) {
                        ok.insert((i, j));
                        if !in_region.contains(&(i, j)) {
                            cells.push((i, j));
                        }
                    }
                }
            }
            layers.push(LayerCopper {
                name: name.clone(),
                cells,
                t_min_nm: m.plane_nm.0,
                plane: true,
            });
            eligible.push(ok);
            outer_shapes.push(Vec::new());
        } else {
            layers.push(LayerCopper {
                name: name.clone(),
                cells: Vec::new(),
                t_min_nm: m.plane_nm.0,
                plane: false,
            });
            eligible.push(BTreeSet::new());
            outer_shapes.push(Vec::new());
        }
    }
    // each via's joins: on a plane, every region cell plane copper, and a
    // port at each face whose outside cell is plane copper; on F.Cu and
    // B.Cu, a port at each face whose outside cell is copper and whose rays,
    // for every hole position, run inside copper
    let mut uses = Vec::new();
    let mut relieved = 0usize;
    for v in vias {
        let ji = by_geometry[&(v.via_nm, v.drill_nm)].unwrap_or(0);
        let jn = &junctions[ji];
        let c = centre(&v);
        let abs = |q: Cell| (c.0 + q.0, c.1 + q.1);
        let mut joins = Vec::new();
        for (li, layer) in layers.iter().enumerate() {
            let have: BTreeSet<Cell> = layer.cells.iter().copied().collect();
            if layer.plane {
                if v.relief {
                    relieved += 1;
                    continue;
                }
            } else if layer.name != "F.Cu" && layer.name != "B.Cu" {
                continue;
            }
            let mut ports = Vec::new();
            for (k, f) in jn.region.faces.iter().enumerate() {
                if !have.contains(&abs(f.outside)) {
                    continue;
                }
                // a face's column (its rays, and its sector of the band)
                // lies in the hull of the face and the square of hole
                // centres: on a plane the face is a port only when every
                // cell that hull meets is plane copper
                if layer.plane
                    && !jn
                        .region
                        .hull_inside(f, h, e, &|q| eligible[li].contains(&abs(q)))
                {
                    continue;
                }
                if !layer.plane {
                    let (nx, ny) = f.normal;
                    let (tx, ty) = (-ny, nx);
                    let p = |s: i64| {
                        (
                            v.at.0 + (f.d0 * nx + s * tx) * h,
                            v.at.1 + (f.d0 * ny + s * ty) * h,
                        )
                    };
                    let pts = [
                        p(f.u0),
                        p(f.u0 + 1),
                        (v.at.0 - e, v.at.1 - e),
                        (v.at.0 + e, v.at.1 - e),
                        (v.at.0 + e, v.at.1 + e),
                        (v.at.0 - e, v.at.1 + e),
                    ];
                    let hull = flow::convex_hull(&pts);
                    // belt-and-suspenders: a port's outside cell is already
                    // clear of every hole, so a hole crossing its hull would
                    // lie inside the junction region, which DRC's hole-to-hole
                    // spacing forbids (a same-net pad hole 0.41 mm off is
                    // still not crossed: `a_port_whose_rays_cross_a_hole_…`);
                    // the hole test keeps the rays off it without relying on
                    // either, and `a_hole_inside_every_ports_hull_joins_no_face`
                    // reaches it with a hole no board would allow
                    if !hull_in_copper(&hull, &outer_shapes[li], 8)
                        || !hull_clear_of_holes(&hull, &holes)
                    {
                        continue;
                    }
                }
                ports.push(k);
            }
            joins.push((li, ports));
        }
        uses.push(ViaUse {
            via: v,
            junction: ji,
            joins,
        });
    }
    if relieved > 0 {
        notes.push(format!(
            "ReliefUnpriced: {relieved} plane joins of thermally relieved pads are left out, their spokes not priced"
        ));
    }
    // plane islands, as KiCad's fill drops them: a plane cell no port of a
    // via joined to that plane reaches is left out
    for (li, layer) in layers.iter_mut().enumerate() {
        if !layer.plane {
            continue;
        }
        let have: BTreeSet<Cell> = layer.cells.iter().copied().collect();
        let mut seen: BTreeSet<Cell> = BTreeSet::new();
        let mut queue: Vec<Cell> = Vec::new();
        for u in &uses {
            let c = centre(&u.via);
            for (l, ports) in &u.joins {
                if *l == li {
                    for &k in ports {
                        let f = &junctions[u.junction].region.faces[k];
                        let q = (c.0 + f.outside.0, c.1 + f.outside.1);
                        if seen.insert(q) {
                            queue.push(q);
                        }
                    }
                }
            }
        }
        while let Some((i, j)) = queue.pop() {
            for q in [(i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)] {
                if have.contains(&q) && seen.insert(q) {
                    queue.push(q);
                }
            }
        }
        let before = layer.cells.len();
        layer.cells.retain(|q| seen.contains(q));
        if layer.cells.len() < before {
            notes.push(format!(
                "{}: {} plane cells no via port reaches are left out (islands)",
                layer.name,
                before - layer.cells.len()
            ));
        }
    }
    // the barrel's rows
    let mut rows = Vec::new();
    let mm = |nm: i64| Iv::ratio(nm, 1_000_000);
    let n = stack.copper.len();
    let copper_min: i64 = stack
        .copper
        .iter()
        .map(|l| {
            if l == "F.Cu" || l == "B.Cu" {
                m.outer_nm.0
            } else {
                m.plane_nm.0
            }
        })
        .sum();
    let diel_min = |a: &str, b: &str| -> i64 {
        stack
            .dielectrics
            .iter()
            .find(|d| d.0 == a && d.1 == b)
            .map_or(0, |d| d.2)
    };
    let mins: Vec<i64> = (0..n - 1)
        .map(|k| diel_min(&stack.copper[k], &stack.copper[k + 1]))
        .collect();
    for (k, name) in stack.copper.iter().enumerate() {
        let lo = if name == "F.Cu" || name == "B.Cu" {
            m.outer_nm.0
        } else {
            m.plane_nm.0
        };
        rows.push((mm(lo), mm(stack.copper_max_nm)));
        if k + 1 < n {
            let others: i64 = mins
                .iter()
                .enumerate()
                .filter(|&(i, _)| i != k)
                .map(|(_, v)| *v)
                .sum();
            // the declared maximum where there is one (and below the
            // derived one), else the finished maximum less every other
            // row's minimum
            let derived = stack.thickness.max_nm - copper_min - others;
            let i = stack
                .dielectrics
                .iter()
                .position(|d| d.0 == *name && d.1 == stack.copper[k + 1]);
            let declared = i.and_then(|i| stack.dielectric_max_nm.get(i).copied().flatten());
            let hi = declared.map_or(derived, |d| d.min(derived));
            let lo = mins[k].max(0);
            if lo == 0 {
                notes.push(format!(
                    "the dielectric under {name} declares no minimum: taken at 0"
                ));
            }
            rows.push((mm(lo.max(1)), mm(hi)));
        }
    }
    Ok(NetCopper {
        net: net.to_owned(),
        origin,
        h_nm: h,
        layers,
        junctions,
        vias: uses,
        rows,
        notes,
        unfit,
    })
}

/// The bound between two pads of the net, and for each via the current
/// its barrel carries between layers (quanta of the unit current; the
/// largest net transfer from any one layer).
pub struct PinBound {
    pub bound: Bound,
    /// The bound's share in sheet cells, via junctions and barrels, ohms
    /// (upper ends).
    pub shares: [f64; 3],
    pub via_transfer: Vec<((i64, i64), i64)>,
}

/// The certified bound from `source` to `sink`, both pads of the net on
/// F.Cu, each an equipotential.
pub fn bound(
    nc: &NetCopper,
    m: &Model,
    source: &Pad,
    sink: &Pad,
    max_iter: usize,
) -> Result<PinBound, Refusal> {
    for p in [source, sink] {
        if p.drill_nm.is_some() {
            return Err(Refusal::Named(
                "TerminalDrilled",
                format!(
                    "pad {} is through-hole: its terminal is not modelled",
                    p.number
                ),
            ));
        }
    }
    let h = nc.h_nm;
    let mut net = Network::default();
    let src = net.node();
    let snk = net.node();
    let hs = S * i128::from(h);
    let mut sheets: Vec<Option<Sheet>> = Vec::new();
    for LayerCopper {
        name,
        cells,
        t_min_nm: t_min,
        ..
    } in &nc.layers
    {
        if cells.is_empty() {
            sheets.push(None);
            continue;
        }
        let mut terminals = BTreeMap::new();
        if name == "F.Cu" {
            for (pad, node) in [(source, src), (sink, snk)] {
                let shape = Shape::pad(pad);
                for &(i, j) in cells {
                    let (x0, y0) = (
                        S * i128::from(nc.origin.0 + i * h),
                        S * i128::from(nc.origin.1 + j * h),
                    );
                    if shape.holds_square(x0, y0, x0 + hs, y0 + hs) {
                        terminals.insert((i, j), node);
                    }
                }
            }
        }
        let rho_over_t = m.rho.div(Iv::ratio(*t_min, 1_000_000));
        sheets.push(Some(Sheet::new(&mut net, cells, &terminals, rho_over_t)));
    }
    // each via's centre and, per joined layer, its port edges
    let mut ports: Vec<(Cell, Vec<Vec<usize>>)> = Vec::new();
    for u in &nc.vias {
        let v = &u.via;
        let jn = &nc.junctions[u.junction];
        let hole = barrel_hole(v.drill_nm, m);
        let centre = ((v.at.0 - nc.origin.0) / h, (v.at.1 - nc.origin.1) / h);
        let mut joins = Vec::new();
        for (li, s) in sheets.iter_mut().enumerate() {
            if let Some(sheet) = s
                && let Some((_, p)) = u.joins.iter().find(|(l, _)| *l == li)
            {
                joins.push((
                    Join {
                        sheet,
                        row: 2 * li,
                        t_min: Iv::ratio(nc.layers[li].t_min_nm, 1_000_000),
                    },
                    p.clone(),
                ));
            }
        }
        let (_, edges) = flow::via(
            &mut net, centre, &jn.region, &jn.table, &hole, joins, &nc.rows, None, None,
        );
        ports.push((v.at, edges));
    }
    for s in sheets.into_iter().flatten() {
        s.finish(&mut net);
    }
    let b = net
        .bound(src, snk, max_iter, 1e-10)
        .map_err(Refusal::Flow)?;
    let via_transfer = ports
        .into_iter()
        .map(|(at, per_layer)| {
            let t = per_layer
                .iter()
                .map(|edges| edges.iter().map(|&e| b.flux[e]).sum::<i64>().abs())
                .max()
                .unwrap_or(0);
            (at, t)
        })
        .collect();
    let k = b.kinds;
    Ok(PinBound {
        shares: [k[0].hi, k[1].hi, k[2].hi],
        bound: b,
        via_transfer,
    })
}

// ---------------------------------------------------------------------------
// The gate (`AET-WO-1303b`, ruled on PR #222): each domain a specification
// gives a drop limit is judged from the routed board.

/// The cell side, nm: an engine constant (ruling S4), exact in binary in mm,
/// a divisor of the router's 125 µm grid so every via centre is a cell
/// corner. A finer pitch is the known remedy when a bound sets the margin
/// ([`Gate::note`]).
pub const PITCH_NM: i64 = 62_500;
/// Plane copper further than this from the terminals' box is left out
/// (ruling S4): less copper only raises the bound.
pub const CROP_NM: i64 = 5_000_000;
/// [`flow::junction_core`]'s band, nm: thin bands cost little (measured: 30 µm to
/// 1 µm raises a coefficient by 1–2 %), and 10 µm lets the worst-case hole's
/// band fit a 0.6 mm via pad.
pub const BETA_NM: i64 = 10_000;
/// The shell radius's range, from the smallest finished hole to the
/// largest, cut into this many slices: each slice's junction table prices
/// every hole position over that slice's radii, so the via's worst box is a
/// worst over size and position together (ruling 6974760231, (1)).
pub const HOLE_SIZE_SLICES: usize = 4;
/// The plane's fill clearance to foreign copper, measured on the
/// gate-prepared board in KiCad 10.0.7: 0.2025 mm (`AET-WO-1303` P4.7).
pub const FILL_CLEARANCE_NM: i64 = 202_500;
/// The zone's min-thickness opening: half of `min_thickness` 0.25 mm
/// (`AET-WO-1303` F9).
pub const OPENING_NM: i64 = 125_000;
/// A plane's inset from the board's edge: the router's 0.5 mm edge
/// clearance plus the opening.
pub const EDGE_NM: i64 = 625_000;

/// Copper's resistivity at `t_c` °C, at most, Ω·mm, as an interval:
/// IACS annealed copper 1.7241 µΩ·cm at 20 °C (NBS Handbook 100), its
/// temperature coefficient 0.00393 /°C (NBS Handbook 100; IPC-TM-650
/// 2.5.14A), times k = 1.181, IPC-MF-150F §3.8.1.2's largest rated foil
/// resistivity over IACS (0.181/0.15328 ohm·g/m², rounded up). k is cited
/// for deposited foil; applying it to plated copper (barrels, outer
/// plating) is a stated condition (ruling D6).
pub fn rho_max(t_c: u32) -> Iv {
    let rise = i64::from(t_c) - 20;
    Iv::ratio(17_241, 1_000_000_000)
        .mul(Iv::exact(1.0).add(Iv::ratio(393, 100_000).mul(Iv::exact(rise as f64))))
        .mul(Iv::ratio(1181, 1000))
}

/// One pin's result: its bound, µΩ (rounded up), or why it has none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PinResult {
    Bounded {
        pin: String,
        r_bound_microohms: u64,
    },
    Refused {
        pin: String,
        kind: &'static str,
        message: String,
    },
}

/// One domain's verdict.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gate {
    pub domain: String,
    pub limit_millivolts: u32,
    pub limit_source: String,
    /// Where the regulator's current enters the net, and its own return pin.
    pub source: (String, String),
    pub ret: (String, String),
    pub load_milliamps: u64,
    /// The load's pins on the domain and on `GND`, by pad.
    pub mcu: String,
    pub pins: Vec<PinResult>,
    pub returns: Vec<PinResult>,
    /// (the largest supply bound + the largest return bound) × the load, µV,
    /// rounded up; `None` when any pin is refused. With a radio module on the
    /// domain, its current is charged by [`Shared`] instead.
    pub drop_bound_microvolts: Option<u64>,
    /// A radio module's current, charged only on the copper it shares with
    /// the load's path (`AET-WO-4411`, ruled 1 (a')); `None` without one.
    pub shared: Option<Shared>,
    /// Every other current on the ground copper the load returns through,
    /// each charged by [`Other`] (`AET-WO-4310` (3), ruled D5); its charges
    /// are in [`Gate::drop_bound_microvolts`].
    pub others: Vec<Other>,
    /// The power ground as read (`AET-WO-4415` §2): its net, and the parts
    /// that join it to `GND`; `None` without one.
    pub split: Option<Split>,
    /// Set when the bound comes within 1.5× of the limit: the pitch set the
    /// margin (ruling S4).
    pub note: Option<String>,
    pub conditions: Vec<String>,
    /// What the copper model left out or admitted, per net, for the record.
    pub notes: Vec<String>,
    /// Each bound monitor on the domain, its window at its own pins
    /// (`AET-WO-4423` A8); empty with none.
    pub windows: Vec<Window>,
}

/// A bound monitor's window at its own pins (`AET-WO-4423` A8, ruled
/// 2026-12-20; `AET-WO-4416` F4, F6): the rail's solved minimum, less the
/// most the rail can fall from the regulator's source to the monitor's `VDD`
/// pin, less the most `GND` can rise from the regulator's return to its
/// `GND` pin, stays above its release.
///
/// Both halves are bounded by the maximum principle, as the gate bounds its
/// load: a current entering the copper at `k` raises (or drops) `x` by at
/// most its current times the lesser of the bounds from the terminal to `k`
/// and to `x`. On the rail, the load's own current is drawn at its pins
/// (bounded at most `a`) and every other current on the domain is charged at
/// the monitor's own bound. On `GND`, every domain's return is an injection:
/// the load's, every other current on the domain's, and each other domain's
/// and battery-fed regulator's, charged as [`Other`] up to the bound at the
/// part's pad P where A5 credits the tap. That credit says U32's ground
/// branch reaches `GND` only at P, so it carries only the monitor's own
/// current, which adds its current times the bound from P to the monitor's
/// `GND` pin. Where the tap is not credited, the copper bounds nothing at the
/// monitor's `GND` pin, and that half is refused by name: never zero.
///
/// The monitor's own current is its declared load (`power.loads`), which
/// names what it covers (for U32: IDD at most 500 nA, SBVS193D p. 7, and the
/// inputs its output drives, U30's EN held at 25 °C only, rounded up to
/// 1 mA). The release is VIT− maximum plus the typical hysteresis, the IR's
/// own figure (`supervisor_hysteresis_typical`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Window {
    pub device: String,
    pub monitor: String,
    /// The rail's solved minimum at the regulator, µV.
    pub minimum_microvolts: u64,
    /// VIT− maximum plus the typical hysteresis, mV.
    pub release_millivolts: u64,
    /// The monitor's declared load, mA.
    pub monitor_milliamps: u64,
    /// The most the rail falls to the monitor's `VDD` pin, µV (rounded up),
    /// or why the copper bounds none.
    pub rail: Result<u64, String>,
    /// The most `GND` rises to the monitor's `GND` pin, µV (rounded up), or
    /// why the copper bounds none.
    pub ground: Result<u64, String>,
    /// The bounds the halves rest on, µΩ: `rail`, the source to the
    /// monitor's `VDD` pin; `tap`, the regulator's return to P; `branch`, P
    /// to the monitor's `GND` pin.
    pub bounds: Vec<(&'static str, u64)>,
    /// What the ground half's charges rest on, each once: a power ground's
    /// credit (`Other::condition`), stated as the gate states it.
    pub conditions: Vec<String>,
    /// A tied monitor's leg (`AET-WO-4424`), `None` for an untied one.
    pub leg: Option<Leg>,
}

/// A tied monitor's leg (`AET-WO-4424`, ruled 2026-12-24T09:53Z R2, R3):
/// from its tie's pad on the rail to the device's supply pad. Every current
/// on the domain is charged over the leg's bound, wherever it is drawn: by
/// reciprocity, a current between two nodes moves the leg's ends apart by at
/// most that current times the leg's effective resistance, so the domain's
/// whole load over the bound bounds the drop, a load on the leg included.
/// Drop-bounded, not Kelvin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leg {
    pub tie: String,
    /// The device's supply pad, `U30.1`.
    pub at: String,
    /// The tie's rail pad to `at`, centre to centre, µm.
    pub distance_um: u64,
    /// The domain's whole load, mA.
    pub load_milliamps: u64,
    /// The monitor's falling minimum less the device's held minimum, µV.
    pub margin_microvolts: i64,
    /// The leg's bound, µΩ, and the drop it bounds, µV (rounded up), or why
    /// the copper bounds none.
    pub drop: Result<(u64, u64), String>,
    /// A device off its tied monitor's anchor (`AET-WO-4424` A7): its ground
    /// leg, whose drop adds to the rail leg's. `None` at the anchor, whose
    /// ground the monitor taps.
    pub ground: Option<GroundLeg>,
}

/// The ground leg of a device credited off its tied monitor's anchor
/// (`AET-WO-4424` A7): from the anchor's tapped ground pad to the device's
/// ground pad, charged by reciprocity with the ground net's whole current,
/// as the rail leg is with the domain's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroundLeg {
    /// The monitor's anchor, whose tap credits the device (`U30`).
    pub anchor: String,
    /// The anchor's tapped ground pad, `U30.9`, and the device's, `U31.7`.
    pub from: String,
    pub at: String,
    /// The ground net's whole current, mA: the domain's load and every other
    /// current the gate charges on that net ([`Other`]).
    pub current_milliamps: u64,
    /// The bound, µΩ (the largest over the device's ground pads), and the
    /// drop, µV (rounded up), or why the copper bounds none.
    pub drop: Result<(u64, u64), String>,
}

impl Leg {
    /// Both legs' drops, µV (saturating), or why one has no bound.
    pub fn total(&self) -> Result<u64, &str> {
        let (_, rail) = self.drop.as_ref().map_err(String::as_str)?;
        match &self.ground {
            None => Ok(*rail),
            Some(g) => {
                let (_, ground) = g.drop.as_ref().map_err(String::as_str)?;
                Ok(rail.saturating_add(*ground))
            }
        }
    }
    /// Whether the bounded drop is strictly under the margin.
    pub fn holds(&self) -> Option<bool> {
        self.total()
            .ok()
            .map(|uv| i128::from(uv) < i128::from(self.margin_microvolts))
    }
    /// The credit as R2 states it, the drop (already rounded up to the µV)
    /// and the margin exact, in mV to the µV: nothing rounds toward a pass.
    pub fn credit(&self) -> Option<String> {
        let (_, uv) = self.drop.as_ref().ok()?;
        let mv = |v: i128| {
            let sign = if v < 0 { "-" } else { "" };
            format!("{sign}{}.{:03}", v.abs() / 1000, v.abs() % 1000)
        };
        let margin = mv(i128::from(self.margin_microvolts));
        let head = format!(
            "drop-bounded, not Kelvin: the tie {} joins the rail about {:.1} mm from {}; the leg's bounded drop is {} mV",
            self.tie,
            self.distance_um as f64 / 1000.0,
            self.at,
            mv(i128::from(*uv))
        );
        Some(match &self.ground {
            None => format!(
                "{head} against {margin} mV of margin, the tie's rail pad taken as an equipotential"
            ),
            Some(g) => {
                let (_, guv) = g.drop.as_ref().ok()?;
                format!(
                    "{head}, and the ground leg's from {} to {} {} mV, together {} mV against {margin} mV of margin, off the tap at its anchor {}, each terminal pad taken as an equipotential",
                    g.from,
                    g.at,
                    mv(i128::from(*guv)),
                    mv(i128::from(self.total().ok()?)),
                    g.anchor
                )
            }
        })
    }
}

impl Window {
    /// The least the monitor's pins can see, µV, with both halves bounded.
    pub fn bottom_microvolts(&self) -> Option<i128> {
        Some(
            i128::from(self.minimum_microvolts)
                - i128::from(*self.rail.as_ref().ok()?)
                - i128::from(*self.ground.as_ref().ok()?),
        )
    }
    /// Whether the window holds: its bottom strictly above the release.
    pub fn holds(&self) -> Option<bool> {
        self.bottom_microvolts()
            .map(|v| v > i128::from(self.release_millivolts) * 1000)
    }
}

/// A radio module's current on the domain and the bounds that charge it
/// (`AET-WO-4411`, ruled 1 (a')): its pads' own bounds from the source and to
/// the return, the largest over its pads on each net, `None` on a side where
/// any of its pads has none (that side is then charged at the load's own
/// largest bound, as without the module).
///
/// The maximum principle: with the source held as reference, a current
/// drawn at a node raises no node's voltage above that node's own, so the
/// voltage it causes at a load pin `k` is at most `I × min(r_kk, r_mm)`, the
/// lesser of the two driving-point resistances. Each is bounded from above
/// here (Thomson's principle, on copper the gate reads), so the module's
/// share of the load's drop is at most its current times the lesser bound,
/// on each side: the copper it shares with the load's path carries it, and
/// the load's own branch does not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shared {
    pub reference: String,
    pub milliamps: u64,
    pub supply_bound_microohms: Option<u64>,
    pub return_bound_microohms: Option<u64>,
}

/// Another current in the ground copper the gate's load returns through
/// (`AET-WO-4310` (3), ruled D5): another regulated domain's load, entering
/// at its consumers' ground pads, or a battery-fed regulator's input
/// current, entering at its own ground pin, on its way to the battery.
///
/// The maximum principle, with the gate's return pin `b` as reference: a
/// current `I` entering at `c` raises a load pin `a` by at most
/// `I × min(R(a,b), R(c,b))`, and where it leaves (its regulator, the
/// battery) it can only lower `a`. So it raises the load's return by at most
/// `I × min(the load's largest return bound, the largest bound from its
/// entry pads to b)`, each bounded from above (Thomson), as [`Shared`] does
/// for a module. A pad the gate cannot read leaves the entry bound unknown:
/// it is then charged at the load's own largest return bound, which the
/// principle still bounds, and named.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Other {
    /// What the current is, and where it enters.
    pub what: String,
    pub milliamps: u64,
    /// The largest bound from its entry pads to the return pin that was
    /// needed, µΩ: past the load's own largest, no more are solved. `None`:
    /// a pad the gate cannot read, named in `unread`.
    pub entry_bound_microohms: Option<u64>,
    pub unread: Vec<String>,
    /// `milliamps × min(the load's largest return bound, entry bound)`, µV,
    /// rounded up; `None` when the load's own return is unbounded.
    pub charge_microvolts: Option<u64>,
    /// What a credit from the power ground's joins rests on
    /// (`AET-WO-4415` §2.4); `None` on every other charge.
    pub condition: Option<String>,
}

/// A power ground as the gate reads it from the board (`AET-WO-4415` §2.1),
/// never from its declaration (`INV-07`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Split {
    pub net: String,
    /// The bridges J: each part with pads on both nets counts the lesser
    /// of its pads on each, since a path crosses it once per pair.
    pub joins: usize,
    /// The parts that join, capacitors among them (ruled Q-d2).
    pub parts: Vec<String>,
}

/// The kind every terminal the gate cannot find is refused by, here and by
/// the CLI's `validate` (`AET-WO-4428`: the one spelling).
pub const SUPPLY_TERMINAL_MISSING: &str = "SupplyTerminalMissing";

/// Why a limit on `d` judges nothing: its load has no pin on `side`. The
/// gate's words, which the CLI's `validate` gives too (`AET-WO-4428`).
pub fn no_pin_message(load: &str, side: &str, d: &str) -> String {
    format!("the load {load} has no pin on `{side}`, so the drop limit on `{d}` judges nothing")
}

/// No declared regulator outputs `d`.
fn no_regulator(d: &str) -> crate::extract::Refused {
    refusal(
        SUPPLY_TERMINAL_MISSING,
        format!("no regulator sources `{d}`"),
    )
}

fn refusal(kind: &'static str, message: String) -> crate::extract::Refused {
    crate::extract::Refused {
        kind,
        id: None,
        message,
    }
}

/// `reference`'s pads.
fn pads_of<'a>(board: &'a Board, reference: &str) -> Vec<&'a Pad> {
    board
        .parts
        .iter()
        .filter(|p| p.reference == reference)
        .flat_map(|p| p.pads.iter())
        .collect()
}
// `reference`'s pads on `net`.
fn pads_on<'a>(board: &'a Board, reference: &str, net: &str) -> Vec<&'a Pad> {
    pads_of(board, reference)
        .into_iter()
        .filter(|p| p.net.as_deref() == Some(net))
        .collect()
}

/// The load the supply gate judges on `d`: the MCU on its own supply; on a
/// radio module's own rail, the module (`AET-WO-4411`, ruled
/// 2026-11-25T20:10Z). Any other domain keeps the MCU. The CLI's
/// `validate` names the same load from the drawing (`AET-WO-4428`).
pub fn load_of(spec: &aethelgard_ir::Specification, d: &str, the_mcu: &str) -> String {
    spec.declared_radio_modules()
        .iter()
        .find(|m| m.supply == d && aethelgard_ir::radio::own_rail(spec, m))
        .map_or_else(|| the_mcu.to_owned(), |m| m.reference.clone())
}

/// The radio module whose current the gate charges on the load's own copper
/// (`AET-WO-4411`, ruled 1 (a')): the one module on `d`, where the load is
/// the MCU and `GND` has a plane.
fn shared_module<'s>(
    spec: &'s aethelgard_ir::Specification,
    d: &str,
    gnd_plane: bool,
    load: &str,
    the_mcu: &str,
) -> Option<&'s str> {
    match spec
        .declared_radio_modules()
        .iter()
        .filter(|m| m.supply == d)
        .collect::<Vec<_>>()[..]
    {
        [m] if gnd_plane && load == the_mcu => Some(m.reference.as_str()),
        _ => None,
    }
}

/// The load's pads on `net`, in pad-number order.
fn load_pads<'a>(board: &'a Board, load: &str, net: &str) -> Vec<&'a Pad> {
    let mut v: Vec<&Pad> = pads_on(board, load, net);
    v.sort_by_key(|p| {
        (
            p.number.parse::<u32>().unwrap_or(u32::MAX),
            p.number.clone(),
        )
    });
    v
}

/// One pin a fan-out cap covers (`AET-WO-4415b`): the domain that declares
/// it, the cap, and the pad and the net it exits to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Covered {
    pub domain: String,
    pub cap_um: u32,
    pub reference: String,
    pub pad: String,
    pub net: String,
}

/// Every pin the supply gate reads for each domain that declares
/// `fanout_max_um`, in the gate's order: the load's on the domain and on
/// `GND`, the regulator's source and return, and the pads of a radio module
/// whose current the gate shares with the load's. One list for the gate's
/// cap ([`supplies`]) and the router's held fan-outs (`AET-WO-4415b`);
/// empty, with nothing looked up, where no domain declares a cap.
pub fn fanout(
    spec: &aethelgard_ir::Specification,
    board: &Board,
    the_mcu: &str,
) -> Result<Vec<Covered>, crate::extract::Refused> {
    let caps: Vec<(&str, u32)> = spec
        .voltage_domains
        .iter()
        .filter_map(|v| v.fanout_max_um.map(|c| (v.id.as_str(), c)))
        .collect();
    let Some(power) = spec.power.as_ref().filter(|_| !caps.is_empty()) else {
        return Ok(Vec::new());
    };
    let pp = aethelgard_ir::power_parts::table().map_err(|e| refusal(e.kind(), e.to_string()))?;
    let gnd = "GND";
    let gnd_plane = board.stack.planes.iter().any(|(_, n)| n == gnd);
    let mut out = Vec::new();
    for (d, cap_um) in caps {
        let load = load_of(spec, d, the_mcu);
        let reg = power
            .regulators
            .iter()
            .find(|r| r.output == d)
            .ok_or_else(|| no_regulator(d))?;
        let (source, ret) = terminals(pp, board, reg, d)?;
        let mut pins: Vec<(String, String, &str)> = Vec::new();
        for net in [d, gnd] {
            pins.extend(
                load_pads(board, &load, net)
                    .iter()
                    .map(|p| (load.clone(), p.number.clone(), net)),
            );
        }
        pins.push((source.0, source.1, d));
        pins.push((ret.0, ret.1, gnd));
        // the radio module's pads the gate reads with the load's
        if let Some(m) = shared_module(spec, d, gnd_plane, &load, the_mcu) {
            let (vdd_m, gnd_m) = (pads_on(board, m, d), pads_on(board, m, gnd));
            if !vdd_m.is_empty() && !gnd_m.is_empty() {
                for (side, net) in [(vdd_m, d), (gnd_m, gnd)] {
                    pins.extend(side.iter().map(|p| (m.to_owned(), p.number.clone(), net)));
                }
            }
        }
        out.extend(pins.into_iter().map(|(reference, pad, net)| Covered {
            domain: d.to_owned(),
            cap_um,
            reference,
            pad,
            net: net.to_owned(),
        }));
    }
    Ok(out)
}

/// The first domain in `covered` with a pin over its cap on the drawn
/// copper ([`Exits`]): its `FanoutUnmet` refusal, naming each such pin with
/// its length and the cap; `None` where every pin meets its cap. The gate
/// and the emit judge by it alike (`AET-WO-4415b`).
pub fn fanout_unmet(
    board: &Board,
    routed: &Routed,
    covered: &[Covered],
) -> Result<Option<crate::extract::Refused>, crate::extract::Refused> {
    let mut domains: Vec<(&str, u32)> = Vec::new();
    for c in covered {
        if !domains.iter().any(|(d, _)| *d == c.domain) {
            domains.push((&c.domain, c.cap_um));
        }
    }
    for (d, cap_um) in domains {
        let mut pins: Vec<(&str, &Pad, &str)> = Vec::new();
        for c in covered.iter().filter(|c| c.domain == d) {
            let p = pad(board, &c.net, &c.reference, &c.pad).map_err(to_refused)?;
            pins.push((&c.reference, p, &c.net));
        }
        let exits: BTreeMap<&str, Exits> = [d, "GND"]
            .into_iter()
            .map(|net| (net, Exits::of(board, routed, net)))
            .collect();
        let unmet = unmet(&pins, &exits, i64::from(cap_um) * 1000);
        if !unmet.is_empty() {
            return Ok(Some(crate::extract::Refused {
                kind: "FanoutUnmet",
                id: Some(d.to_owned()),
                message: format!(
                    "`{d}` declares fanout_max_um {cap_um} ({} mm): {}",
                    f64::from(cap_um) / 1e3,
                    unmet.join("; ")
                ),
            }));
        }
    }
    Ok(None)
}

/// A pad by name: (reference, number).
type PadName = (String, String);

/// The regulator `reg`'s terminals on `d`, each (reference, pad): the source,
/// where its current enters the domain, and the return. Shared by the gate
/// and the fan-out cap's covered pins ([`fanout`], `AET-WO-4415b`).
fn terminals(
    pp: &aethelgard_ir::power_parts::PowerPartsTable,
    board: &Board,
    reg: &aethelgard_ir::power::Regulator,
    d: &str,
) -> Result<(PadName, PadName), crate::extract::Refused> {
    let row = pp.get(&reg.part).ok_or_else(|| {
        refusal(
            SUPPLY_TERMINAL_MISSING,
            format!("{} is not in the power parts table", reg.part),
        )
    })?;
    let pin = |name: &str| {
        row.pins.get(name).cloned().ok_or_else(|| {
            refusal(
                SUPPLY_TERMINAL_MISSING,
                format!("{} has no pin named {name}", reg.part),
            )
        })
    };
    // the source: a buck's current enters the domain at its inductor's
    // pad on it (the inductor is the part between the SW pin's net and
    // the domain); an LDO's at its OUT pin
    let (source, ret_pin) = match &row.kind {
        aethelgard_ir::power_parts::Kind::Buck(_) => {
            let sw = pin("SW")?;
            let sw_net = pads_of(board, &reg.reference)
                .into_iter()
                .find(|p| p.number == sw)
                .and_then(|p| p.net.clone())
                .ok_or_else(|| {
                    refusal(
                        SUPPLY_TERMINAL_MISSING,
                        format!("{}'s SW pad has no net", reg.reference),
                    )
                })?;
            let inductor = board
                .parts
                .iter()
                .filter(|p| p.reference != reg.reference)
                .find(|p| {
                    p.pads
                        .iter()
                        .any(|q| q.net.as_deref() == Some(sw_net.as_str()))
                        && p.pads.iter().any(|q| q.net.as_deref() == Some(d))
                })
                .ok_or_else(|| {
                    refusal(
                        SUPPLY_TERMINAL_MISSING,
                        format!("no inductor joins {}'s SW to `{d}`", reg.reference),
                    )
                })?;
            let pad = inductor
                .pads
                .iter()
                .find(|q| q.net.as_deref() == Some(d))
                .expect("found above");
            // the return: PGND, never the exposed pad, which SNVSAN3F
            // Table 6-1 (p. 5) names AGND and p. 6 rates apart from PGND
            (
                (inductor.reference.clone(), pad.number.clone()),
                pin("PGND")?,
            )
        }
        aethelgard_ir::power_parts::Kind::Ldo(_) => {
            ((reg.reference.clone(), pin("OUT")?), pin("GND")?)
        }
        _ => {
            return Err(refusal(
                SUPPLY_TERMINAL_MISSING,
                format!("{} is not a regulator the gate models", reg.part),
            ));
        }
    };
    let ret = (reg.reference.clone(), ret_pin);
    Ok((source, ret))
}

/// Each domain the specification limits, judged on the read board. A
/// specification with no `power.drop_limits` gives none, and nothing about
/// its verdict changes.
pub fn supplies(
    spec: &aethelgard_ir::Specification,
    solved: &aethelgard_ir::SolvedTopology,
    table: &aethelgard_ir::PinTable,
    read: &crate::extract::ReadBoard,
) -> Result<Vec<Gate>, crate::extract::Refused> {
    let Some(power) = &spec.power else {
        return Ok(Vec::new());
    };
    let limits = &power.drop_limits;
    if limits.is_empty() {
        return Ok(Vec::new());
    }
    let st = &spec.board.stackup;
    fn need<'a>(
        v: &'a Option<aethelgard_ir::board::Sourced>,
        path: &str,
    ) -> Result<&'a aethelgard_ir::board::Sourced, crate::extract::Refused> {
        v.as_ref().ok_or_else(|| {
            refusal(
                "SupplyInputUndeclared",
                format!("the supply gate reads `board.stackup.{path}`, and the specification does not declare it: it is never defaulted (RUL-14)"),
            )
        })
    }
    let outer = need(&st.outer_copper_min_um, "outer_copper_min_um")?.value;
    let plane = need(&st.plane_copper_min_um, "plane_copper_min_um")?.value;
    let plating = need(&st.plating_min_um, "plating_min_um")?.value;
    let t_c = need(&st.copper_temperature_max_c, "copper_temperature_max_c")?.value;
    let none = aethelgard_ir::board::FabTolerances {
        hole_position_um: None,
        hole_size_plus_um: None,
        hole_size_minus_um: None,
        track_width_permille: None,
        via_ring_um: None,
    };
    let fab = st.fab_tolerances.as_ref().unwrap_or(&none);
    let position = need(&fab.hole_position_um, "fab_tolerances.hole_position_um")?;
    let plus = need(&fab.hole_size_plus_um, "fab_tolerances.hole_size_plus_um")?;
    let minus = need(&fab.hole_size_minus_um, "fab_tolerances.hole_size_minus_um")?;
    let etch = need(
        &fab.track_width_permille,
        "fab_tolerances.track_width_permille",
    )?;
    let conditions = conditions(
        position,
        plus,
        minus,
        etch,
        !read.board.stack.regions.is_empty(),
    );
    let checked = aethelgard_ir::power::check(spec)
        .map_err(|e| refusal(e.kind(), e.to_string()))?
        .ok_or_else(|| {
            refusal(
                "SupplyInputUndeclared",
                "the specification declares no power tree".into(),
            )
        })?;
    let (parts, _) = crate::schematic::design(spec, solved, table)
        .map_err(|e| refusal(e.kind(), e.to_string()))?;
    let mcu = parts
        .iter()
        .find(|p| p.lib_id.starts_with("MCU_"))
        .map(|p| p.reference.clone())
        .ok_or_else(|| refusal(SUPPLY_TERMINAL_MISSING, "the design has no MCU".into()))?;
    let board = &read.board;
    let model = Model {
        h_nm: PITCH_NM,
        rho: rho_max(t_c),
        outer_nm: (i64::from(outer) * 1000, board.stack.copper_max_nm),
        plane_nm: (i64::from(plane) * 1000, board.stack.copper_max_nm),
        plating_nm: i64::from(plating) * 1000,
        beta_nm: BETA_NM,
        hole_offset_nm: i64::from(position.value) * 1000,
        hole_plus_nm: i64::from(plus.value) * 1000,
        hole_minus_nm: i64::from(minus.value) * 1000,
        track_etch_permille: i64::from(etch.value),
        edge_nm: EDGE_NM,
        crop_nm: CROP_NM,
        fill_clearance_nm: FILL_CLEARANCE_NM,
        opening_nm: OPENING_NM,
    };
    let pp = aethelgard_ir::power_parts::table().map_err(|e| refusal(e.kind(), e.to_string()))?;
    let mut out = Vec::new();
    let the_mcu = mcu;
    let covered = fanout(spec, board, &the_mcu)?;
    // `AET-WO-1920` O3 (ruled 2026-12-01T04:29Z): every limit's checks (its load's terminals, every part
    // drawing on it counted, the regulator sourcing it and that regulator's terminal pads) run before any limit's
    // copper model, so a refusal they name never waits behind another limit's model (on Sentinel-03, about
    // 20 minutes on CI). A specification with one defect is refused as before. With two, a check's refusal on a
    // later limit is now named before a model's refusal on an earlier one.
    let gnd = "GND";
    let check = |d: &String| -> Result<_, crate::extract::Refused> {
        // The load: the MCU on its own supply; on a radio module's own rail,
        // the module (`AET-WO-4411`, ruled 2026-11-25T20:10Z), whose pins
        // the gate then judges. Any other domain keeps the MCU, and is
        // refused below when it has no pin there.
        let mcu = load_of(spec, d, &the_mcu);
        // a limited domain the load has no pin on is refused by name: an
        // empty side would leave no drop and no finding
        for side in [d.as_str(), "GND"] {
            if !pads_of(board, &mcu)
                .iter()
                .any(|p| p.net.as_deref() == Some(side))
            {
                return Err(refusal(
                    SUPPLY_TERMINAL_MISSING,
                    no_pin_message(&mcu, side, d),
                ));
            }
        }
        // every part on the domain that can draw current is a declared
        // load naming it (the load ruling): cited, derived or declared,
        // never zeroed; the MCU, child regulators and radio modules come
        // from their rows,
        // and capacitors, inductors and test pads draw none
        let children: BTreeSet<&str> = power
            .regulators
            .iter()
            .filter(|r| &r.input == d)
            .map(|r| r.reference.as_str())
            .collect();
        let rail = crate::schematic::Conn::Rail(d.clone());
        for p in &parts {
            let draws = p.conns.values().any(|c| *c == rail)
                && !p.lib_id.starts_with("MCU_")
                && !p.lib_id.starts_with("Device:C")
                && p.lib_id != "Device:L"
                && p.lib_id != crate::schematic::TEST_POINT
                && !power
                    .regulators
                    .iter()
                    .any(|r| &r.output == d && r.reference == p.reference)
                && !children.contains(p.reference.as_str())
                // a rail monitor's declared tie (`AET-WO-4424`) carries only
                // its monitor's current, which the monitor's own row counts
                && !power.rail_monitors.iter().any(|m| {
                    &m.rail == d && m.tie.as_ref().is_some_and(|t| t.reference == p.reference)
                });
            // A radio module on the domain is counted from its row
            // (`aethelgard_ir::radio::load_ma`, in `checked`'s load); a load
            // naming it is refused (`LoadNamesCountedPart`, `AET-WO-4411` D5).
            let named =
                power.loads.iter().any(|l| {
                    &l.domain == d && l.reference.as_deref() == Some(p.reference.as_str())
                }) || spec
                    .declared_radio_modules()
                    .iter()
                    .any(|m| &m.supply == d && m.reference == p.reference);
            if draws && !named {
                return Err(refusal(
                    "SupplySinkUncounted",
                    format!(
                        "{} ({}) is on `{d}`, and no `power.loads` entry names it: its current is cited from its datasheet, derived, or declared, and never zeroed",
                        p.reference, p.lib_id
                    ),
                ));
            }
        }
        let load = checked
            .domains
            .get(d)
            .map(|c| c.load_milliamps)
            .ok_or_else(|| no_regulator(d))?;
        let reg = power
            .regulators
            .iter()
            .find(|r| &r.output == d)
            .ok_or_else(|| no_regulator(d))?;
        let (source, ret) = terminals(pp, board, reg, d)?;
        let source_pad = pad(board, d, &source.0, &source.1).map_err(to_refused)?;
        let ret_pad = pad(board, gnd, &ret.0, &ret.1).map_err(to_refused)?;
        Ok((mcu, load, reg, source, ret, source_pad, ret_pad))
    };
    for limit in limits {
        check(&limit.domain)?;
    }
    // `AET-WO-4423` A8: each bound monitor's window, on its rail's gate
    let bindings =
        aethelgard_ir::supervisor::bindings(spec).map_err(|e| refusal(e.kind(), e.to_string()))?;
    let radio_rows = aethelgard_ir::radio::table().map_err(|e| refusal(e.kind(), e.to_string()))?;
    for limit in limits {
        let d = &limit.domain;
        let (mcu, load, reg, source, ret, source_pad, ret_pad) = check(d)?;
        let run = |net: &str,
                   from: &Pad,
                   sinks: &[&Pad]|
         -> Result<(Vec<PinResult>, Vec<String>), crate::extract::Refused> {
            let mut terminals = vec![from];
            terminals.extend(sinks.iter().copied());
            let nc = copper(board, &read.routed, net, &terminals, &model).map_err(to_refused)?;
            let notes = nc.notes.iter().map(|n| format!("`{net}`: {n}")).collect();
            let results = sinks
                .iter()
                .map(|p| match bound(&nc, &model, from, p, 400) {
                    Ok(b) => bounded_pin(p, &b),
                    Err(r) => {
                        let (kind, message) = match r {
                            Refusal::Named(k, m) => (k, m),
                            Refusal::Flow(FlowError::Disconnected) if !nc.unfit.is_empty() => (
                                "SupplyViaPadTooSmall",
                                format!(
                                    "no copper the gate reads joins {}.{} to {}.{}: {}",
                                    from_ref(board, p),
                                    p.number,
                                    from_ref(board, from),
                                    from.number,
                                    nc.unfit
                                        .iter()
                                        .map(|(pad, drill, need)| format!(
                                            "the gate left out the net's {} / {} mm vias, whose pad cannot keep the band at the fabricator's worst hole: via pad >= {} mm",
                                            *pad as f64 / 1e6,
                                            *drill as f64 / 1e6,
                                            *need as f64 / 1e6
                                        ))
                                        .collect::<Vec<_>>()
                                        .join("; ")
                                ),
                            ),
                            Refusal::Flow(FlowError::Disconnected) => (
                                "SupplyPinUnbounded",
                                format!(
                                    "no copper the gate reads joins {}.{} to {}.{}",
                                    from_ref(board, p),
                                    p.number,
                                    from_ref(board, from),
                                    from.number
                                ),
                            ),
                            Refusal::Flow(FlowError::Malformed(m)) => ("SupplyPinUnbounded", m),
                        };
                        PinResult::Refused {
                            pin: p.number.clone(),
                            kind,
                            message,
                        }
                    }
                })
                .collect();
            Ok((results, notes))
        };
        let vdd = load_pads(board, &mcu, d);
        let vss = load_pads(board, &mcu, gnd);

        let gnd_plane = board.stack.planes.iter().any(|(_, n)| n == gnd);
        // `AET-WO-4415a` (L-V1, ruled 2026-11-29T05:42Z): under a declared
        // cap, every pin the gate reads for the domain reaches its plane
        // within it on the drawn copper, or the domain is refused by name.
        let capped: Vec<Covered> = covered.iter().filter(|c| &c.domain == d).cloned().collect();
        if let Some(r) = fanout_unmet(board, &read.routed, &capped)? {
            return Err(r);
        }
        let (pins, mut notes) = run(d, source_pad, &vdd)?;
        // the 2-layer return runs through a zone the emitted file leaves
        // unfilled: refused by name (ruling (iii))
        let returns = if gnd_plane {
            let (r, n) = run(gnd, ret_pad, &vss)?;
            notes.extend(n);
            r
        } else {
            vss.iter()
                .map(|p| PinResult::Refused {
                    pin: p.number.clone(),
                    kind: "GroundReturnUnread",
                    message: format!("{mcu}.{}'s return runs through a GND zone the emitted board leaves unfilled: the gate reads no plane for GND", p.number),
                })
                .collect()
        };
        // `AET-WO-4411` (ruled 1 (a')): a radio module's current on the
        // domain, charged on the copper it shares with the load's path; any
        // of its pads unbounded leaves that side charged as before.
        let mut shared = None;
        if let Some(reference) = shared_module(spec, d, gnd_plane, &mcu, &the_mcu) {
            let ma = aethelgard_ir::radio::load_ma(spec, d)
                .map_err(|e| refusal(e.kind(), e.to_string()))?;
            let (vdd_m, gnd_m) = (pads_on(board, reference, d), pads_on(board, reference, gnd));
            if !vdd_m.is_empty() && !gnd_m.is_empty() {
                let (a, n1) = run(d, source_pad, &vdd_m)?;
                let (b, n2) = run(gnd, ret_pad, &gnd_m)?;
                notes.extend(n1);
                notes.extend(n2);
                shared = Some(Shared {
                    reference: reference.to_owned(),
                    milliamps: ma,
                    supply_bound_microohms: largest_bound(&a),
                    return_bound_microohms: largest_bound(&b),
                });
            }
        }
        let own = drop_bound(&pins, &returns, load, shared.as_ref());
        // the power ground as the board spells it, a rail
        // (`stack::board_net`)
        let n1 = aethelgard_ir::ground_split::net(spec).map(|n| crate::stack::board_net(spec, n));
        let split = split_of(
            n1.as_deref(),
            board,
            &mcu,
            shared_module(spec, d, gnd_plane, &mcu, &the_mcu),
        )?;
        let n1 = split.as_ref().map(|(s, _)| s.net.as_str());
        let solve = |ps: &[&Pad]| entry_bounds(board, &read.routed, gnd, ret_pad, ps, &model);
        // `AET-WO-4310` (3), ruled D5: every other current on this load's
        // ground copper, charged by the maximum principle ([`Other`]).
        let r11 = largest_bound(&returns);
        // charged up to a ground pin bounded at `r11`: the load's return
        // pins here, a monitor's tap pad for `AET-WO-4423` A8 below
        let others_at = |r11: Option<u64>| -> Result<Vec<Other>, crate::extract::Refused> {
            let mut others = Vec::new();
            if gnd_plane {
                // Each other regulated domain's load, at its consumers' pads.
                for r in power.regulators.iter().filter(|r| &r.output != d) {
                    let k = &r.output;
                    let ma = checked.domains.get(k).map_or(0, |c| c.load_milliamps);
                    let rail_k = crate::schematic::Conn::Rail(k.clone());
                    let mut names = Vec::new();
                    let mut entry: Vec<&Pad> = Vec::new();
                    for part in &parts {
                        let on = part.conns.values().any(|c| *c == rail_k)
                            && !part.lib_id.starts_with("Device:C")
                            && part.lib_id != "Device:L"
                            && part.lib_id != crate::schematic::TEST_POINT
                            && part.reference != r.reference
                            && !power
                                .regulators
                                .iter()
                                .any(|q| &q.input == k && q.reference == part.reference);
                        if !on {
                            continue;
                        }
                        let g = grounds(board, &part.reference, n1);
                        if !g.is_empty() {
                            names.push(part.reference.clone());
                            entry.extend(g);
                        }
                    }
                    let mut exit = Vec::new();
                    if let Some(n1) = n1 {
                        let (children, pads, out) =
                            split_ends(&power.regulators, pp, board, n1, &reg.reference, r)?;
                        names.extend(children);
                        entry.extend(pads);
                        exit = out;
                    }
                    let what = if names.is_empty() {
                        format!(
                            "`{k}`'s load ({}), which enters the ground copper off the board",
                            r.reference
                        )
                    } else {
                        format!(
                            "`{k}`'s load ({}), entering at {}'s ground pads",
                            r.reference,
                            names.join(", ")
                        )
                    };
                    others.push(charge_either(
                        what, ma, &entry, &exit, ret_pad, r11, &split, &solve,
                    )?);
                }
                // Each other battery-fed regulator's input current, at its own
                // ground pin, on its way to the battery.
                if let Some(side) = aethelgard_ir::power::battery_side(spec)
                    .map_err(|e| refusal(e.kind(), e.to_string()))?
                {
                    for sink in &side.sinks {
                        if sink.reference == reg.reference {
                            continue;
                        }
                        let Some(q) = power
                            .regulators
                            .iter()
                            .find(|q| q.reference == sink.reference)
                        else {
                            continue;
                        };
                        let Some((gname, gpin)) = ground_pin(pp, &q.part) else {
                            continue;
                        };
                        let (entry, exit) =
                            battery_ends(board, n1, &q.reference, gpin, &power.input.reference);
                        let (v_mv, ma) = side.input_milliamps(sink, checked.input_drop_millivolts);
                        let what = format!(
                            "{}'s input current at the pack's minimum less the input path's drop ({v_mv} mV), entering at its {gname} pin",
                            q.reference
                        );
                        others.push(charge_either(
                            what, ma, &entry, &exit, ret_pad, r11, &split, &solve,
                        )?);
                    }
                }
            }
            Ok(others)
        };
        let others = others_at(r11)?;
        // The own bound plus every charge; `None` when any is.
        let drop = own.and_then(|own| {
            others
                .iter()
                .try_fold(own, |acc, o| Some(acc + o.charge_microvolts?))
        });
        let note = pitch_note(drop, limit.max_millivolts);
        // `AET-WO-4423` A8: each bound monitor on the domain ([`Window`]).
        // The load's own current is drawn at its pins, bounded `a` and `b`;
        // every other current on the domain is charged at the monitor's own
        // bound.
        let own: u64 = power
            .loads
            .iter()
            .filter(|l| &l.domain == d && l.reference.as_deref() == Some(mcu.as_str()))
            .map(|l| u64::from(l.milliamps))
            .sum::<u64>()
            + spec
                .declared_radio_modules()
                .iter()
                .filter(|m| &m.supply == d && m.reference == mcu)
                .filter_map(|m| radio_rows.get(&m.part))
                .map(|row| u64::from(row.supply_current_min_ma.value))
                .sum::<u64>();
        let own = own.min(load);
        let rest = load - own;
        let (a, b) = (largest_bound(&pins), largest_bound(&returns));
        let pad_on = |part: &str, number: &str, net: &str| {
            board
                .parts
                .iter()
                .filter(|q| q.reference == part)
                .flat_map(|q| &q.pads)
                .find(|q| q.number == number && q.net.as_deref() == Some(net))
        };
        // one bound, `from` to `to` on `net`, or why none
        let one = |net: &str,
                   from: &Pad,
                   to: &Pad|
         -> Result<Result<u64, String>, crate::extract::Refused> {
            Ok(match run(net, from, &[to])?.0.pop() {
                Some(PinResult::Bounded {
                    r_bound_microohms, ..
                }) => Ok(r_bound_microohms),
                Some(PinResult::Refused { kind, message, .. }) => Err(format!("{kind}: {message}")),
                None => Err("no bound".to_owned()),
            })
        };
        let mut windows = Vec::new();
        for bd in bindings.iter().filter(|bd| &bd.rail == d) {
            let monitor_ma: u64 = power
                .loads
                .iter()
                .filter(|l| &l.domain == d && l.reference.as_deref() == Some(bd.monitor.as_str()))
                .map(|l| u64::from(l.milliamps))
                .sum();
            let release = power
                .rail_monitors
                .iter()
                .find(|m| m.reference == bd.monitor)
                .and_then(|m| pp.get(&m.part))
                .and_then(|row| match &row.kind {
                    aethelgard_ir::power_parts::Kind::Supervisor(v) => {
                        Some(v.falling_millivolts.range.max + v.hysteresis_typ_millivolts.value)
                    }
                    _ => None,
                })
                .and_then(|mv| u64::try_from(mv).ok())
                .ok_or_else(|| {
                    refusal(
                        "PowerPartUnknown",
                        format!("{} is no supervisor row's rail monitor", bd.monitor),
                    )
                })?;
            let unpadded = |r: &str, n: &str, net: &str| format!("{r}.{n} is no pad on `{net}`");
            let off_rail = |t: &str| format!("{t}, {}'s tie, has no pad on `{d}`", bd.monitor);
            let mut bounds = Vec::new();
            let mut window_conditions = Vec::new();
            // `AET-WO-4424`: a tied monitor's tie, its pads on the rail and
            // on the sense net, and its row's most resistance, µΩ.
            let tied = match &bd.tie {
                None => None,
                Some(t) => {
                    let sense = aethelgard_ir::supervisor::sense_net(&bd.monitor);
                    let tie_on = |net: &str| crate::tap::pads_on(board, t, net).first().copied();
                    let max_uohm = power
                        .rail_monitors
                        .iter()
                        .find(|m| m.reference == bd.monitor)
                        .and_then(|m| m.tie.as_ref())
                        .and_then(|t| pp.get(&t.part))
                        .and_then(|row| match &row.kind {
                            aethelgard_ir::power_parts::Kind::Jumper(j) => {
                                u64::try_from(j.max_milliohms.value).ok().map(|m| m * 1000)
                            }
                            _ => None,
                        })
                        // belt-and-suspenders: `validate` refuses a tie that is no
                        // held jumper row (`RailMonitorTieInvalid`); this keeps
                        // the gate from charging a tie it cannot bound
                        .ok_or_else(|| {
                            refusal("PowerPartUnknown", format!("{t} is no jumper row's tie"))
                        })?;
                    Some((t, tie_on(d), tie_on(&sense), sense, max_uohm))
                }
            };
            let rail = match &tied {
                None => match pad_on(&bd.monitor, &bd.monitor_vdd, d) {
                    None => Err(unpadded(&bd.monitor, &bd.monitor_vdd, d)),
                    Some(m) => one(d, source_pad, m)?.map(|r| {
                        bounds.push(("rail", r));
                        half_microvolts(own, rest, a, r, 0, 0)
                    }),
                },
                // the rail falls to the tie's rail pad; the monitor's own
                // current then crosses the tie (its row's most) and the sense
                // copper to its `VDD` pin
                Some((t, jr, js, sense, max_uohm)) => {
                    match (jr, js, pad_on(&bd.monitor, &bd.monitor_vdd, sense)) {
                        (None, _, _) => Err(off_rail(t)),
                        (_, None, _) => Err(format!(
                            "{t}, {}'s tie, has no pad on `{sense}`",
                            bd.monitor
                        )),
                        (_, _, None) => Err(unpadded(&bd.monitor, &bd.monitor_vdd, sense)),
                        (Some(jr), Some(js), Some(m)) => {
                            match (one(d, source_pad, jr)?, one(sense, js, m)?) {
                                (Err(e), _) | (_, Err(e)) => Err(e),
                                (Ok(r), Ok(r_s)) => {
                                    bounds.extend([
                                        ("rail", r),
                                        ("sense", r_s),
                                        ("tie", *max_uohm),
                                    ]);
                                    Ok(half_microvolts(
                                        own,
                                        rest,
                                        a,
                                        r,
                                        u128::from(monitor_ma) * u128::from(max_uohm + r_s),
                                        0,
                                    ))
                                }
                            }
                        }
                    }
                }
            };
            // `AET-WO-4424` R2, R3: the leg, charged with the domain's whole
            // load, against the monitor's falling minimum less the device's
            // held minimum.
            let mut leg = match &tied {
                None => None,
                Some((t, jr, _, _, _)) => {
                    let p = pad_on(&bd.part, &bd.part_supply, d);
                    let centre = |q: &Pad| (q.rect.x0 + q.rect.x1, q.rect.y0 + q.rect.y1);
                    let distance_um = match (jr, p) {
                        (Some(jr), Some(p)) => {
                            let ((x0, y0), (x1, y1)) = (centre(jr), centre(p));
                            let (dx, dy) = ((x1 - x0) as f64 / 2.0, (y1 - y0) as f64 / 2.0);
                            (dx.hypot(dy) / 1000.0).round() as u64
                        }
                        _ => 0,
                    };
                    let drop = match (jr, p, bd.margin_mv) {
                        (_, _, None) => Err(format!("{} holds no supply minimum", bd.device)),
                        (None, _, _) => Err(off_rail(t)),
                        (_, None, _) => Err(unpadded(&bd.part, &bd.part_supply, d)),
                        (Some(jr), Some(p), Some(_)) => one(d, jr, p)?.map(|r| {
                            let nv = u128::from(load) * u128::from(r);
                            (r, u64::try_from(nv.div_ceil(1000)).unwrap_or(u64::MAX))
                        }),
                    };
                    window_conditions.push(format!(
                        "supply: {t}'s pad on `{d}` an equipotential, as each terminal pad is: the leg's bound to {}.{} takes the current through the whole pad (AET-WO-4424 R2)",
                        bd.part, bd.part_supply
                    ));
                    Some(Leg {
                        tie: t.to_string(),
                        at: format!("{}.{}", bd.part, bd.part_supply),
                        distance_um,
                        load_milliamps: load,
                        margin_microvolts: bd.margin_mv.map_or(0, |m| m * 1000),
                        drop,
                        ground: None,
                    })
                }
            };
            let tap = crate::tap::judge(board, &read.routed, bd);
            // the ground net's whole current, once the ground half counts it
            let mut ground_ma: Option<u64> = None;
            let ground = match (&tap.ground.at, pad_on(&bd.monitor, &bd.monitor_gnd, gnd)) {
                _ if !gnd_plane => Err(format!("the gate reads no plane for `{gnd}`")),
                (_, None) => Err(unpadded(&bd.monitor, &bd.monitor_gnd, gnd)),
                (None, _) => Err(format!(
                    "{} is not tapped at {}'s ground: {}",
                    bd.monitor,
                    bd.tap_part,
                    tap.ground.why.as_deref().unwrap_or("no reason given")
                )),
                (Some(at), Some(m)) => match pad_on(&bd.tap_part, at, gnd) {
                    None => Err(unpadded(&bd.tap_part, at, gnd)),
                    Some(tp) => match (one(gnd, ret_pad, tp)?, one(gnd, tp, m)?) {
                        (Err(e), _) | (_, Err(e)) => Err(e),
                        (Ok(r_p), Ok(r_m)) => {
                            bounds.extend([("tap", r_p), ("branch", r_m)]);
                            let others = others_at(Some(r_p))?;
                            ground_ma = Some(
                                others
                                    .iter()
                                    .fold(load, |s, o| s.saturating_add(o.milliamps)),
                            );
                            window_conditions
                                .extend(others.iter().filter_map(|o| o.condition.clone()));
                            window_conditions.sort();
                            window_conditions.dedup();
                            // saturating: too large to hold fails, never wraps
                            let charged = others.iter().try_fold(0_u64, |s, o| {
                                o.charge_microvolts.map(|c| s.saturating_add(c))
                            });
                            match charged {
                                None => Err(format!(
                                    "another current on `{gnd}` is unbounded at {}.{at}",
                                    bd.part
                                )),
                                Some(c) => Ok(half_microvolts(
                                    own,
                                    rest,
                                    b,
                                    r_p,
                                    u128::from(monitor_ma) * u128::from(r_m),
                                    c,
                                )),
                            }
                        }
                    },
                },
            };
            // `AET-WO-4424` A7: a device credited off its tied monitor's
            // anchor adds the ground leg, from the anchor's tapped ground pad
            // to its own, charged with the ground net's whole current.
            if let Some(l) = leg.as_mut()
                && !bd.is_anchor()
            {
                let from = tap.ground.at.as_deref();
                let device: Vec<&Pad> = bd
                    .part_ground
                    .iter()
                    .filter_map(|n| pad_on(&bd.part, n, gnd))
                    .collect();
                let drop = match (from.and_then(|a| pad_on(&bd.tap_part, a, gnd)), ground_ma) {
                    (None, _) => Err(format!(
                        "{} is not tapped at {}'s ground",
                        bd.monitor, bd.tap_part
                    )),
                    (_, None) => Err(format!(
                        "`{gnd}`'s whole current is not counted, since the window's ground half has no bound"
                    )),
                    _ if device.is_empty() => Err(format!(
                        "{} has no ground pin ({}) on `{gnd}`",
                        bd.part,
                        bd.part_ground.join(", ")
                    )),
                    (Some(f), Some(ma)) => {
                        // the largest bound over the device's ground pads
                        let mut worst = Ok(0_u64);
                        for q in &device {
                            match one(gnd, f, q)? {
                                Ok(r) => worst = worst.map(|w: u64| w.max(r)),
                                Err(e) => {
                                    worst = Err(e);
                                    break;
                                }
                            }
                        }
                        worst.map(|r| {
                            let nv = u128::from(ma) * u128::from(r);
                            (r, u64::try_from(nv.div_ceil(1000)).unwrap_or(u64::MAX))
                        })
                    }
                };
                window_conditions.push(format!(
                    "supply: {}'s and {}'s ground pads on `{gnd}` equipotentials, as each terminal pad is: the ground leg's bound takes the current through each whole pad (AET-WO-4424 A7)",
                    bd.tap_part, bd.part
                ));
                l.ground = Some(GroundLeg {
                    anchor: bd.tap_part.clone(),
                    from: format!("{}.{}", bd.tap_part, from.unwrap_or("?")),
                    at: format!("{}.{}", bd.part, bd.part_ground.join("/")),
                    current_milliamps: ground_ma.unwrap_or(0),
                    drop,
                });
            }
            windows.push(Window {
                device: bd.device.clone(),
                monitor: bd.monitor.clone(),
                minimum_microvolts: checked.domains.get(d).map_or(0, |c| c.vout_min_microvolts),
                release_millivolts: release,
                monitor_milliamps: monitor_ma,
                rail,
                ground,
                bounds,
                conditions: window_conditions,
                leg,
            });
        }
        out.push(Gate {
            domain: d.clone(),
            limit_millivolts: limit.max_millivolts,
            limit_source: limit.source.clone(),
            source,
            ret,
            load_milliamps: load,
            mcu: mcu.clone(),
            pins,
            returns,
            drop_bound_microvolts: drop,
            shared,
            others,
            split: split.map(|(s, _)| s),
            note,
            conditions: conditions.clone(),
            notes,
            windows,
        });
    }
    Ok(out)
}

/// `AET-WO-4423` A8, one half of a window, µV: the maximum principle at a
/// monitor's pin bounded `r`. `own` mA drawn at pins bounded at most `at`
/// moves it by at most `own × min(at, r)`, and `rest` mA drawn anywhere else
/// by `rest × r` (mA × µΩ = nV; with `at` unknown, `own` at `r`); `extra_nv`
/// on top, rounded up, then `charged_uv`, already in µV.
fn half_microvolts(
    own: u64,
    rest: u64,
    at: Option<u64>,
    r: u64,
    extra_nv: u128,
    charged_uv: u64,
) -> u64 {
    let nv = (u128::from(own) * u128::from(at.map_or(r, |a| a.min(r))))
        .saturating_add(u128::from(rest) * u128::from(r))
        .saturating_add(extra_nv);
    // Saturating: a half too large for u64 is the largest, so the window
    // fails rather than wraps (the change review's hardening).
    u64::try_from(nv.div_ceil(1000))
        .unwrap_or(u64::MAX)
        .saturating_add(charged_uv)
}

/// (the largest supply bound + the largest return bound) × the load, µV,
/// rounded up (µΩ × mA = nV); `None` when any pin is refused or a side has
/// no pin. With `shared`, its current is charged by [`Shared`]: the rest of
/// the load at the largest bounds, its own at the lesser of each side's
/// largest bound and its own.
pub fn drop_bound(
    pins: &[PinResult],
    returns: &[PinResult],
    load_milliamps: u64,
    shared: Option<&Shared>,
) -> Option<u64> {
    let (a, b) = (largest_bound(pins)?, largest_bound(returns)?);
    let (rest, own) = match shared {
        None => (load_milliamps, 0),
        Some(m) => (
            load_milliamps.checked_sub(m.milliamps)?,
            u128::from(
                a.min(m.supply_bound_microohms.unwrap_or(a))
                    + b.min(m.return_bound_microohms.unwrap_or(b)),
            ) * u128::from(m.milliamps),
        ),
    };
    let nv = (u128::from(a) + u128::from(b)) * u128::from(rest) + own;
    u64::try_from(nv.div_ceil(1000)).ok()
}

/// The largest bounded pin, µΩ; `None` when any pin is refused or none is.
fn largest_bound(v: &[PinResult]) -> Option<u64> {
    v.iter()
        .map(|r| match r {
            PinResult::Bounded {
                r_bound_microohms, ..
            } => Some(*r_bound_microohms),
            PinResult::Refused { .. } => None,
        })
        .collect::<Option<Vec<u64>>>()
        .and_then(|v| v.into_iter().max())
}

/// Bounds from `ret` to each pad of `pads` on `net`'s copper, in parallel.
fn entry_bounds(
    board: &Board,
    routed: &crate::route::Routed,
    net: &str,
    ret: &Pad,
    pads: &[&Pad],
    model: &Model,
) -> EntryBounds {
    let mut terminals = vec![ret];
    terminals.extend(pads.iter().copied());
    let nc = copper(board, routed, net, &terminals, model).map_err(to_refused)?;
    let out = std::thread::scope(|s| {
        let handles: Vec<_> = pads
            .iter()
            .map(|p| {
                let nc = &nc;
                s.spawn(move || match bound(nc, model, ret, p, 400) {
                    Ok(b) => match bounded_pin(p, &b) {
                        PinResult::Bounded {
                            r_bound_microohms, ..
                        } => Ok(r_bound_microohms),
                        PinResult::Refused { message, .. } => {
                            Err(format!("{}: {message}", p.number))
                        }
                    },
                    Err(e) => Err(format!("{}: {}", p.number, to_refused(e).message)),
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| {
                h.join()
                    .unwrap_or_else(|_| Err("a bound panicked".to_owned()))
            })
            .collect()
    });
    Ok(out)
}

/// Each entry pad's bound, µΩ, or why the gate cannot read it.
type EntryBounds = Result<Vec<Result<u64, String>>, crate::extract::Refused>;

/// The threads [`charge`] solves at once.
const ENTRY_THREADS: usize = 6;

/// One [`Other`]: its entry pads solved farthest from `ret` first, a chunk
/// of [`ENTRY_THREADS`] at a time, stopping once one reaches the load's own
/// largest return bound `r11` (the charge is then `ma × r11`, whatever the
/// rest). No pads, or a pad the gate cannot read: charged at `r11`.
fn charge(
    what: String,
    ma: u64,
    entry: &[&Pad],
    ret: &Pad,
    r11: Option<u64>,
    solve: &dyn Fn(&[&Pad]) -> EntryBounds,
) -> Result<Other, crate::extract::Refused> {
    let centre = |p: &Pad| {
        (
            i128::from(p.rect.x0 + p.rect.x1) / 2,
            i128::from(p.rect.y0 + p.rect.y1) / 2,
        )
    };
    let (rx, ry) = centre(ret);
    let mut order: Vec<&Pad> = entry.to_vec();
    order.sort_by_key(|p| {
        let (x, y) = centre(p);
        std::cmp::Reverse((x - rx) * (x - rx) + (y - ry) * (y - ry))
    });
    let mut worst: Option<u64> = None;
    let mut unread = Vec::new();
    if order.is_empty() {
        unread.push("no ground pad on the board".to_owned());
    }
    for chunk in order.chunks(ENTRY_THREADS) {
        if r11.is_some_and(|r| worst.is_some_and(|w| w >= r)) {
            break;
        }
        for r in solve(chunk)? {
            match r {
                Ok(v) => worst = Some(worst.map_or(v, |w| w.max(v))),
                Err(e) => unread.push(e),
            }
        }
    }
    let entry_bound = if unread.is_empty() { worst } else { None };
    Ok(Other {
        charge_microvolts: at_most(ma, entry_bound, r11),
        what,
        milliamps: ma,
        entry_bound_microohms: entry_bound,
        unread,
        condition: None,
    })
}

/// `ma × min(r11, entry)`, µV, rounded up (mA × µΩ = nV); `r11` alone
/// when the entry is unknown, `None` when `r11` is.
fn at_most(ma: u64, entry: Option<u64>, r11: Option<u64>) -> Option<u64> {
    r11.map(|r| {
        let ohms = entry.map_or(r, |e| e.min(r));
        (u128::from(ma) * u128::from(ohms)).div_ceil(1000) as u64
    })
}

/// The power ground `n1`'s joins for a gate, `None` with no power ground
/// (`AET-WO-4415` §2.1). The load and a shared module are guarded: a ground
/// pad of theirs on the power ground is `GroundSplitLoadPin`.
fn split_of<'b>(
    n1: Option<&str>,
    board: &'b Board,
    load: &str,
    module: Option<&str>,
) -> Result<Option<(Split, Vec<&'b Pad>)>, crate::extract::Refused> {
    let Some(n1) = n1 else {
        return Ok(None);
    };
    let guarded: Vec<&str> = std::iter::once(load).chain(module).collect();
    joins(board, n1, &guarded).map(Some)
}

/// The children a split's entry names, their ground pads, and the exit.
type SplitEnds<'b> = (Vec<String>, Vec<&'b Pad>, Vec<&'b Pad>);

/// Under a split, the load of `r`'s domain enters at each child regulator's
/// ground pin too, the judged regulator `judged` aside (its pin is the
/// return itself), and leaves at `r`'s (`AET-WO-4415` §2.1): the children,
/// their pads, and the exit. A child whose row holds no ground pin, or whose
/// pin is on neither ground on the board as read, is refused, never dropped
/// from the entry unnamed (F21, ruled 2026-12-03T19:53Z).
fn split_ends<'b>(
    regulators: &[aethelgard_ir::power::Regulator],
    pp: &aethelgard_ir::power_parts::PowerPartsTable,
    board: &'b Board,
    n1: &str,
    judged: &str,
    r: &aethelgard_ir::power::Regulator,
) -> Result<SplitEnds<'b>, crate::extract::Refused> {
    let k = &r.output;
    let (mut names, mut entry) = (Vec::new(), Vec::new());
    for q in regulators
        .iter()
        .filter(|q| &q.input == k && q.reference != judged)
    {
        let why = match ground_pin(pp, &q.part) {
            None => format!("`{}`'s row holds no ground pin", q.part),
            Some((name, pin)) => {
                let pads = ends(board, n1, &[(&q.reference, Some(pin))]);
                if !pads.is_empty() {
                    names.push(q.reference.clone());
                    entry.extend(pads);
                    continue;
                }
                format!(
                    "its {name} pin, pad {pin}, is on neither `GND` nor `{n1}` on the board as read"
                )
            }
        };
        return Err(refusal(
            "GroundSplitChildUnread",
            format!(
                "{} draws on `{k}`, and {why}: where its current enters the ground copper is unread",
                q.reference
            ),
        ));
    }
    // where `k`'s current leaves: refused at the source, as a child's entry
    // is, rather than read as no exit (#475's review)
    let Some((_, pin)) = ground_pin(pp, &r.part) else {
        return Err(refusal(
            "GroundSplitExitUnread",
            format!(
                "{} sources `{k}`, and `{}`'s row holds no ground pin: where its current leaves the ground copper is unread",
                r.reference, r.part
            ),
        ));
    };
    Ok((names, entry, ends(board, n1, &[(&r.reference, Some(pin))])))
}

/// A battery-fed regulator `q`'s input current enters at its ground pin
/// `pin`: under a split on either ground, leaving at `power.input`'s
/// connector `input`'s ground pads (`AET-WO-4415` §2.1); with none, on `GND`,
/// with no exit read.
fn battery_ends<'b>(
    board: &'b Board,
    n1: Option<&str>,
    q: &str,
    pin: &str,
    input: &str,
) -> (Vec<&'b Pad>, Vec<&'b Pad>) {
    match n1 {
        Some(n1) => (
            ends(board, n1, &[(q, Some(pin))]),
            ends(board, n1, &[(input, None)]),
        ),
        None => (pad(board, "GND", q, pin).into_iter().collect(), Vec::new()),
    }
}

/// [`split_charge`] under a split, [`charge`] with none.
#[allow(clippy::too_many_arguments)]
fn charge_either(
    what: String,
    ma: u64,
    entry: &[&Pad],
    exit: &[&Pad],
    ret: &Pad,
    r11: Option<u64>,
    split: &Option<(Split, Vec<&Pad>)>,
    solve: &dyn Fn(&[&Pad]) -> EntryBounds,
) -> Result<Other, crate::extract::Refused> {
    match split {
        Some((s, j)) => split_charge(what, ma, entry, exit, ret, r11, (s, j), solve),
        None => charge(what, ma, entry, ret, r11, solve),
    }
}

/// A regulator part's ground pin, by name and pad: PGND on a buck, GND on
/// anything else.
fn ground_pin<'p>(
    pp: &'p aethelgard_ir::power_parts::PowerPartsTable,
    part: &str,
) -> Option<(&'static str, &'p str)> {
    let row = pp.get(part)?;
    let name = match &row.kind {
        aethelgard_ir::power_parts::Kind::Buck(_) => "PGND",
        _ => "GND",
    };
    Some((name, row.pins.get(name)?.as_str()))
}

/// `reference`'s pads on `GND`, or on `n1` when there is one.
fn grounds<'a>(board: &'a Board, reference: &str, n1: Option<&str>) -> Vec<&'a Pad> {
    pads_of(board, reference)
        .into_iter()
        .filter(|p| p.net.as_deref() == Some("GND") || (n1.is_some() && p.net.as_deref() == n1))
        .collect()
}

/// Each part's ground pads on `GND` or `n1`: all of them, or the one pad
/// named (`AET-WO-4415` §2.1, a current's entry or exit).
fn ends<'a>(board: &'a Board, n1: &str, at: &[(&str, Option<&str>)]) -> Vec<&'a Pad> {
    at.iter()
        .flat_map(|(r, pin)| {
            grounds(board, r, Some(n1))
                .into_iter()
                .filter(move |p| pin.is_none_or(|n| p.number == n))
        })
        .collect()
}

/// The power ground `n1` as read (`AET-WO-4415` §2.1), with its joins' pads
/// on `GND`. Refused: a pad of `guarded` (the load, a shared module) on
/// `n1`, which the gate would read on fewer return pins
/// (`GroundSplitLoadPin`), and no join (`GroundSplitUnjoined`).
///
/// The count is complete because `extract::read` runs `route::check`, which
/// refuses copper of one net within clearance of another's: only a part can
/// join the two nets.
fn joins<'a>(
    board: &'a Board,
    n1: &str,
    guarded: &[&str],
) -> Result<(Split, Vec<&'a Pad>), crate::extract::Refused> {
    for r in guarded {
        if let Some(p) = pads_on(board, r, n1).first() {
            return Err(refusal(
                "GroundSplitLoadPin",
                format!(
                    "{r}.{} is on the power ground `{n1}`: the gate reads the load's return on `GND` alone",
                    p.number
                ),
            ));
        }
    }
    let (mut split, mut pads) = (
        Split {
            net: n1.to_owned(),
            joins: 0,
            parts: Vec::new(),
        },
        Vec::new(),
    );
    for part in &board.parts {
        let zero: Vec<&Pad> = part
            .pads
            .iter()
            .filter(|p| p.net.as_deref() == Some("GND"))
            .collect();
        let one = part
            .pads
            .iter()
            .filter(|p| p.net.as_deref() == Some(n1))
            .count();
        if !zero.is_empty() && one > 0 {
            split.joins += zero.len().min(one);
            split.parts.push(part.reference.clone());
            pads.extend(zero);
        }
    }
    if split.joins == 0 {
        return Err(refusal(
            "GroundSplitUnjoined",
            format!("no part on the board joins the power ground `{n1}` to `GND`"),
        ));
    }
    Ok((split, pads))
}

/// One [`Other`] on a board with a power ground (`AET-WO-4415` §2.2–2.3):
/// a current entering on `GND` keeps [`charge`]'s bound at any join count
/// (adding copper only lowers a driving-point resistance, Rayleigh). One
/// entering on the power ground reaches `GND` only at the join pads, at
/// most ⌊J/2⌋ times on a path that leaves on it and ⌈J/2⌉ on one that
/// leaves on `GND`, so it is charged that many times the largest join
/// pad's bound. Every charge is at most `r11`'s, and no entry pad, or an
/// entry on the power ground with no exit pad, is charged at `r11`.
#[allow(clippy::too_many_arguments)]
fn split_charge(
    what: String,
    ma: u64,
    entry: &[&Pad],
    exit: &[&Pad],
    ret: &Pad,
    r11: Option<u64>,
    (split, join_pads): (&Split, &[&Pad]),
    solve: &dyn Fn(&[&Pad]) -> EntryBounds,
) -> Result<Other, crate::extract::Refused> {
    let n1 = Some(split.net.as_str());
    let (beyond, near): (Vec<&Pad>, Vec<&Pad>) = entry.iter().partition(|p| p.net.as_deref() == n1);
    let mut unread = Vec::new();
    if entry.is_empty() {
        unread.push("no ground pad on the board".to_owned());
    } else if !beyond.is_empty() && exit.is_empty() {
        unread.push(format!(
            "it enters on `{}` and leaves at no pad on the board",
            split.net
        ));
    }
    let mut bound = 0u64;
    let crossings = if exit.iter().all(|p| p.net.as_deref() == n1) {
        split.joins / 2
    } else {
        split.joins.div_ceil(2)
    };
    if unread.is_empty() && !beyond.is_empty() && crossings > 0 {
        let j = charge(String::new(), ma, join_pads, ret, r11, solve)?;
        match j.entry_bound_microohms {
            Some(m) => bound = u64::try_from(crossings as u128 * u128::from(m)).unwrap_or(u64::MAX),
            None => unread.extend(j.unread.into_iter().map(|u| format!("join pad {u}"))),
        }
    }
    if unread.is_empty() && !near.is_empty() {
        let o = charge(String::new(), ma, &near, ret, r11, solve)?;
        match o.entry_bound_microohms {
            Some(e) => bound = bound.max(e),
            None => unread.extend(o.unread),
        }
    }
    let entry_bound = unread.is_empty().then_some(bound);
    let condition = (!beyond.is_empty() && entry_bound.is_some_and(|e| r11.is_some_and(|r| e < r)))
        .then(|| format!(
            "supply: {what}: it enters on `{}`, which joins GND at {} alone on the board as read; no off-board path joins `{}` to GND (a port whose peer is grounded elsewhere, such as an ESC on the battery, is such a path), and no chain of parts through another net does",
            split.net,
            split.parts.join(", "),
            split.net
        ));
    Ok(Other {
        charge_microvolts: at_most(ma, entry_bound, r11),
        what,
        milliamps: ma,
        entry_bound_microohms: entry_bound,
        unread,
        condition,
    })
}

/// The note a drop within 1.5× of its limit carries (ruling S4).
pub fn pitch_note(drop_microvolts: Option<u64>, limit_millivolts: u32) -> Option<String> {
    let limit_uv = u64::from(limit_millivolts) * 1000;
    drop_microvolts.filter(|&v| u128::from(v) * 3 > u128::from(limit_uv) * 2).map(|_| {
        format!(
            "the bound is within 1.5x of the limit: the gate's {} um pitch sets part of this margin, and a finer pitch is the known remedy",
            PITCH_NM as f64 / 1000.0
        )
    })
}

fn bounded_pin(p: &Pad, b: &PinBound) -> PinResult {
    // µΩ, rounded up past the product's own rounding
    let micro = (b.bound.energy.hi * 1e6).next_up().ceil();
    if !(micro.is_finite() && (0.0..1e15).contains(&micro)) {
        return PinResult::Refused {
            pin: p.number.clone(),
            kind: "SupplyPinUnbounded",
            message: format!(
                "the bound is not a finite resistance: {}",
                b.bound.energy.hi
            ),
        };
    }
    PinResult::Bounded {
        pin: p.number.clone(),
        r_bound_microohms: micro as u64,
    }
}

fn from_ref(board: &Board, pad: &Pad) -> String {
    board
        .parts
        .iter()
        .find(|p| p.pads.iter().any(|q| std::ptr::eq(q, pad)))
        .map_or_else(String::new, |p| p.reference.clone())
}

/// A net's own F.Cu copper as a graph, for the fan-out cap
/// (`AET-WO-4415a`): its tracks, joined where they share an endpoint, and
/// through any pad of the net an endpoint lies in. A via of the net, a
/// thermal array's via and a through-hole pad of the net are its plane.
/// Nothing on B.Cu is read: a walk from a surface pad meets B.Cu only
/// through one of those, where it ends. The emitter splits a track where
/// another branches from it (no T on either routed Sentinel-03 board,
/// `spike/4415/4415a/`); an unsplit T reads as apart, which can only refuse.
/// Pours are not read, as [`copper`] reads none on an outer layer.
struct Exits<'a> {
    /// Each F.Cu endpoint; node `i`. Node `pts.len() + k` is `pads[k]`.
    pts: Vec<(i64, i64)>,
    adj: Vec<Vec<(usize, f64)>>,
    pads: Vec<&'a Pad>,
    vias: BTreeSet<(i64, i64)>,
}

/// Each covered pin, `(reference, pad, net)`, whose exit is over `cap_nm` or
/// reaches no plane, named with its length: an exit at the cap meets it.
fn unmet(
    covered: &[(&str, &Pad, &str)],
    exits: &BTreeMap<&str, Exits>,
    cap_nm: i64,
) -> Vec<String> {
    covered
        .iter()
        .filter_map(|&(r, p, net)| match exits[net].exit_nm(p) {
            Some(nm) if nm <= cap_nm => None,
            Some(nm) => Some(format!(
                "{r}.{} exits to its `{net}` plane over {} mm",
                p.number,
                nm as f64 / 1e6
            )),
            None => Some(format!(
                "{r}.{} reaches no `{net}` via on the net's own copper",
                p.number
            )),
        })
        .collect()
}

/// A pad's box with 10 µm of slack, as the probes read it
/// (`spike/4415/data/perpin.py`).
fn in_pad(p: &Pad, (x, y): (i64, i64)) -> bool {
    const SLACK: i64 = 10_000;
    p.rect.x0 - SLACK <= x
        && x <= p.rect.x1 + SLACK
        && p.rect.y0 - SLACK <= y
        && y <= p.rect.y1 + SLACK
}

impl<'a> Exits<'a> {
    fn of(board: &'a Board, routed: &Routed, net: &str) -> Exits<'a> {
        let vias: BTreeSet<(i64, i64)> = routed
            .vias
            .iter()
            .filter(|v| v.net == net)
            .map(|v| v.at)
            .chain(
                routed
                    .arrays
                    .iter()
                    .filter(|a| a.net == net)
                    .flat_map(|a| a.at.iter().copied()),
            )
            .collect();
        let pads: Vec<&Pad> = board
            .parts
            .iter()
            .flat_map(|p| p.pads.iter())
            .filter(|p| p.net.as_deref() == Some(net))
            .collect();
        let mut ids: BTreeMap<(i64, i64), usize> = BTreeMap::new();
        let mut pts = Vec::new();
        let mut adj: Vec<Vec<(usize, f64)>> = Vec::new();
        for s in routed
            .segments
            .iter()
            .filter(|s| s.net == net && s.layer == Layer::F)
        {
            let [i, j] = [s.start, s.end].map(|at| {
                *ids.entry(at).or_insert_with(|| {
                    pts.push(at);
                    adj.push(Vec::new());
                    pts.len() - 1
                })
            });
            let len = ((s.start.0 - s.end.0) as f64).hypot((s.start.1 - s.end.1) as f64);
            adj[i].push((j, len));
            adj[j].push((i, len));
        }
        let n = pts.len();
        adj.resize(n + pads.len(), Vec::new());
        for (k, p) in pads.iter().enumerate() {
            for (i, &at) in pts.iter().enumerate() {
                if in_pad(p, at) {
                    adj[n + k].push((i, 0.0));
                    adj[i].push((n + k, 0.0));
                }
            }
        }
        Exits {
            pts,
            adj,
            pads,
            vias,
        }
    }

    /// The shortest walk, nm, rounded up, from `from` to the plane; 0 for a
    /// through-hole pad or one that holds a via; `None` when the copper
    /// reaches none.
    fn exit_nm(&self, from: &Pad) -> Option<i64> {
        if from.drill_nm.is_some() || self.vias.iter().any(|&v| in_pad(from, v)) {
            return Some(0);
        }
        let n = self.pts.len();
        let plane = |i: usize| {
            if i >= n {
                self.pads[i - n].drill_nm.is_some()
            } else {
                self.vias.contains(&self.pts[i])
            }
        };
        let mut dist = vec![f64::INFINITY; self.adj.len()];
        let mut queue: BTreeSet<(u64, usize)> = BTreeSet::new();
        for (i, &at) in self.pts.iter().enumerate() {
            if in_pad(from, at) {
                dist[i] = 0.0;
                queue.insert((0, i));
            }
        }
        while let Some((_, u)) = queue.pop_first() {
            if plane(u) {
                return Some(dist[u].ceil() as i64);
            }
            for &(v, len) in &self.adj[u] {
                let nd = dist[u] + len;
                if nd < dist[v] {
                    if dist[v].is_finite() {
                        queue.remove(&(dist[v].to_bits(), v));
                    }
                    dist[v] = nd;
                    queue.insert((nd.to_bits(), v));
                }
            }
        }
        None
    }
}

fn to_refused(r: Refusal) -> crate::extract::Refused {
    match r {
        Refusal::Named(kind, message) => refusal(kind, message),
        Refusal::Flow(f) => refusal("SupplyPinUnbounded", format!("{f:?}")),
    }
}

/// The conditions every supply bound rests on, stated in the verdict. On a
/// board whose ground is `split` (`AET-WO-4415` h1), a plane's fill is
/// bounded by its zone's region, as read, not the outline; any other board's
/// text is unchanged, byte for byte.
fn conditions(
    position: &aethelgard_ir::board::Sourced,
    plus: &aethelgard_ir::board::Sourced,
    minus: &aethelgard_ir::board::Sourced,
    etch: &aethelgard_ir::board::Sourced,
    split: bool,
) -> Vec<String> {
    let fill = if split {
        "each plane's zone's region as read (the outline, or a split ground's region)"
    } else {
        "the outline"
    };
    vec![
        "supply: R is a certified upper bound (Thomson's principle) on a subset of the net's copper: every flux-carrying cell lies wholly inside copper the gate reads; copper left out only raises it".into(),
        format!("supply: every hole anywhere within +-{} mm per axis of its pad ({})", f64::from(position.value) / 1e3, position.source),
        format!("supply: every finished hole from {} mm under to {} mm over its drawn size ({} / {}), lined by at least the declared plating minimum", f64::from(minus.value) / 1e3, f64::from(plus.value) / 1e3, minus.source, plus.source),
        format!("supply: every track at {} of its drawn width ({})", f64::from(1000 - etch.value.min(1000)) / 1e3, etch.source),
        "supply: pads and via pads at their drawn size: no pad etch tolerance is cited".into(),
        "supply: each terminal pad an equipotential: the current enters and leaves through the whole pad".into(),
        "supply: the source is where the regulator's current enters the domain (a buck's inductor pad); at DC it is the net's highest potential, so the bound covers the regulator's sense point too".into(),
        "supply: the return is the regulator's own ground pin; every other current in the ground copper (each other regulated domain's load at its consumers' ground pads, each other battery-fed regulator's input current at its own ground pin) is charged at most its current times the lesser of the load's largest return bound and the largest bound from its entry pads to that pin (the maximum principle, AET-WO-4310 (3)); where it leaves the copper only lowers the load's return".into(),
        "supply: the load's VDD and VSS pins are tied inside it, so the worst supply pin and the worst return pin bound its drop [inferred]".into(),
        "supply: copper resistivity IACS x (1 + 0.00393 x (T - 20)) x 1.181 (IPC-MF-150F 3.8.1.2's foil maximum, applied to plated copper as a stated condition), at the declared copper temperature maximum".into(),
        format!("supply: plane fill at least {fill} less {} mm and each knockout's measured {} mm clearance and {} mm min-thickness opening (KiCad 10.0.7, measured)", EDGE_NM as f64 / 1e6, FILL_CLEARANCE_NM as f64 / 1e6, OPENING_NM as f64 / 1e6),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pcb::Rect;
    use crate::route::{Part, Segment, Via};

    /// `AET-WO-4423` A8: the load's own current at the lesser of its pins'
    /// bound and the monitor's, every other at the monitor's. The planted
    /// board's U32 as `extract` reports it: the rail half, 500 mA at
    /// 91.882 mΩ and 6 mA at 131.853 mΩ; the ground half, 500 mA at
    /// 26.505 mΩ, 6 mA at P's 27.374 mΩ, 1 mA over the 521.704 mΩ branch,
    /// and the other domains' 30,167 µV charged at P.
    #[test]
    fn a8_charges_the_load_at_the_lesser_bound_and_the_rest_at_the_monitor_s() {
        assert_eq!(half_microvolts(500, 6, Some(91_882), 131_853, 0, 0), 46_733);
        assert_eq!(
            half_microvolts(500, 6, Some(26_505), 27_374, 521_704, 30_167),
            44_106
        );
        let all = (506 * 131_853_u64).div_ceil(1000);
        assert_eq!(half_microvolts(500, 6, Some(200_000), 131_853, 0, 0), all);
        assert_eq!(half_microvolts(500, 6, None, 131_853, 0, 0), all);
        // too large to hold: the largest, never wrapped
        assert_eq!(
            half_microvolts(u64::MAX, u64::MAX, None, u64::MAX, 0, 0),
            u64::MAX
        );
        assert_eq!(half_microvolts(0, 0, None, 0, 1_000, u64::MAX), u64::MAX);
    }

    /// `AET-WO-4423` A8: a window holds only strictly above its release, and
    /// not at all with a half refused.
    #[test]
    fn a8_a_window_holds_strictly_above_its_release_with_both_halves_bounded() {
        let w = |rail: Result<u64, String>, ground: Result<u64, String>| Window {
            device: "U30".into(),
            monitor: "U32".into(),
            minimum_microvolts: 3_303_185,
            release_millivolts: 3157,
            monitor_milliamps: 1,
            rail,
            ground,
            bounds: Vec::new(),
            conditions: Vec::new(),
            leg: None,
        };
        let at = w(Ok(100_000), Ok(46_185));
        assert_eq!(at.bottom_microvolts(), Some(3_157_000));
        assert_eq!(at.holds(), Some(false));
        assert_eq!(w(Ok(100_000), Ok(46_184)).holds(), Some(true));
        assert_eq!(w(Ok(0), Err("no tap".into())).holds(), None);
        assert_eq!(w(Err("no pad".into()), Ok(0)).bottom_microvolts(), None);
    }

    fn pad(number: &str, net: &str, x0: i64, y0: i64, x1: i64, y1: i64) -> Pad {
        Pad {
            number: number.into(),
            net: Some(net.into()),
            rect: Rect { x0, y0, x1, y1 },
            corner_nm: 0,
            drill_nm: None,
            join: None,
        }
    }

    // ---- `AET-WO-4310` (3): another current's charge ([`charge`]) ----

    fn charged(
        entry: &[&Pad],
        r11: Option<u64>,
        answers: &dyn Fn(&str) -> Result<u64, String>,
        calls: &std::cell::Cell<usize>,
    ) -> Other {
        let ret = pad("R", "GND", 0, 0, 1, 1);
        charge("x".into(), 2000, entry, &ret, r11, &|ps| {
            calls.set(calls.get() + 1);
            Ok(ps.iter().map(|p| answers(&p.number)).collect())
        })
        .unwrap()
    }

    #[test]
    fn another_current_is_charged_at_the_lesser_of_its_entry_bound_and_the_loads() {
        let calls = std::cell::Cell::new(0);
        let near = pad("1", "GND", 10, 0, 11, 1);
        let far = pad("2", "GND", 9000, 0, 9001, 1);
        // Entry bounds 30 and 40 mOhm, the load's 65: the lesser, 40, at 2 A.
        let o = charged(
            &[&near, &far],
            Some(65_000),
            &|n| Ok(if n == "2" { 40_000 } else { 30_000 }),
            &calls,
        );
        assert_eq!(o.entry_bound_microohms, Some(40_000));
        assert_eq!(o.charge_microvolts, Some(80_000));
        // An entry bound past the load's: charged at the load's.
        let o = charged(&[&near], Some(25_000), &|_| Ok(30_000), &calls);
        assert_eq!(o.charge_microvolts, Some(50_000));
        // The load's own return unbounded: no charge, so no drop bound.
        assert_eq!(
            charged(&[&near], None, &|_| Ok(1), &calls).charge_microvolts,
            None
        );
    }

    #[test]
    fn a_pad_the_gate_cannot_read_or_no_pad_is_charged_at_the_loads_bound_and_named() {
        let calls = std::cell::Cell::new(0);
        let p = pad("7", "GND", 10, 0, 11, 1);
        let o = charged(
            &[&p],
            Some(65_000),
            &|_| Err("7: TerminalDrilled".into()),
            &calls,
        );
        assert_eq!(o.entry_bound_microohms, None);
        assert_eq!(o.charge_microvolts, Some(130_000));
        assert_eq!(o.unread, ["7: TerminalDrilled"]);
        let o = charged(&[], Some(65_000), &|_| Ok(1), &calls);
        assert_eq!(o.charge_microvolts, Some(130_000));
        assert_eq!(o.unread, ["no ground pad on the board"]);
        // One pad read at 10 mOhm and one not: the unread one may be worse,
        // so the charge stays at the load's bound.
        let q = pad("8", "GND", 20, 0, 21, 1);
        let o = charged(
            &[&p, &q],
            Some(65_000),
            &|n| {
                if n == "7" {
                    Err("7: TerminalDrilled".into())
                } else {
                    Ok(10_000)
                }
            },
            &calls,
        );
        assert_eq!(o.entry_bound_microohms, None);
        assert_eq!(o.charge_microvolts, Some(130_000));
    }

    #[test]
    fn entry_pads_are_solved_farthest_first_and_stop_once_one_reaches_the_loads_bound() {
        // Seven pads: the farthest, alone in no chunk of its own, reaches
        // the load's bound, so the second chunk is never solved.
        let pads: Vec<Pad> = (0..7)
            .map(|i| {
                pad(
                    &i.to_string(),
                    "GND",
                    100 * (i + 1),
                    0,
                    100 * (i + 1) + 1,
                    1,
                )
            })
            .collect();
        let refs: Vec<&Pad> = pads.iter().collect();
        let calls = std::cell::Cell::new(0);
        let o = charged(
            &refs,
            Some(50_000),
            &|n| Ok(if n == "6" { 60_000 } else { 10_000 }),
            &calls,
        );
        assert_eq!(calls.get(), 1, "one chunk of {ENTRY_THREADS}");
        assert_eq!(o.charge_microvolts, Some(100_000));
        // Nothing reaches it: every chunk is solved.
        let calls = std::cell::Cell::new(0);
        let o = charged(&refs, Some(50_000), &|_| Ok(10_000), &calls);
        assert_eq!(calls.get(), 2);
        assert_eq!(o.charge_microvolts, Some(20_000));
    }

    // ---- `AET-WO-4415` §2: the power ground's charge, from the copper ----

    const PWR: &str = "GND_PWR";

    /// A planted pad whose place the stub ignores.
    fn gp(number: &str, net: &str) -> Pad {
        pad(number, net, 0, 0, 1, 1)
    }

    /// The planted board (`PREDICTIONS-d.md` D2), as pads: the load U1, the
    /// return pin's regulator U20, the tie R70, the buck U10 with PGND on
    /// the power ground, J4's and J6's grounds on it, a logic part U5 on
    /// `GND`, and a part U6 whose ground is on the power ground. Every pad
    /// number is unique, so the stub below answers by number.
    fn split_board(extra: Vec<Part>) -> Board {
        let mut parts = vec![
            part("U1", vec![gp("u1v", "GND")]),
            part("U20", vec![gp("b", "GND")]),
            part("R70", vec![gp("t0", "GND"), gp("t1", PWR)]),
            part("U10", vec![gp("pg", PWR), gp("sw", "SW")]),
            part("J4", vec![gp("j4g", PWR), gp("j4v", "VBAT")]),
            part("J6", vec![gp("j6g", PWR), gp("j6v", "VDD_5V")]),
            part("U5", vec![gp("u5g", "GND")]),
            part("U6", vec![gp("u6g", PWR)]),
        ];
        parts.extend(extra);
        board(parts)
    }

    /// The bound each `GND` pad answers with, µΩ: the join pads 30 (R70),
    /// 45 (C99), 20 (C98); a logic ground 12; J6's pad 6, 18.
    fn split_bound(n: &str) -> Result<u64, String> {
        match n {
            "t0" => Ok(30_000),
            "c0" => Ok(45_000),
            "d0" => Ok(20_000),
            "u5g" => Ok(12_000),
            "j66" => Ok(18_000),
            "x0" | "x1" => Ok(25_000),
            _ => Err(format!("{n}: not on GND")),
        }
    }

    /// [`split_charge`] at 2 A, the load's return bound `r11`, on `b`'s
    /// board: the entry and exit read by [`ends`] from the named pins.
    fn split_charged(
        b: &Board,
        entry: &[(&str, Option<&str>)],
        exit: &[(&str, Option<&str>)],
        r11: Option<u64>,
    ) -> Other {
        let (s, j) = joins(b, PWR, &["U1"]).unwrap();
        let ret = &b.parts[1].pads[0];
        split_charge(
            "x".into(),
            2000,
            &ends(b, PWR, entry),
            &ends(b, PWR, exit),
            ret,
            r11,
            (&s, &j),
            &|ps| Ok(ps.iter().map(|p| split_bound(&p.number)).collect()),
        )
        .unwrap()
    }

    /// Cases 1 and 2: one tie, the current entering and leaving on the power
    /// ground: no current crosses a lone join, so the charge is 0, under the
    /// named condition; the bridge count is 1.
    #[test]
    fn a_current_on_the_power_ground_beyond_one_join_charges_nothing_and_names_why() {
        let b = split_board(vec![]);
        let (s, j) = joins(&b, PWR, &["U1"]).unwrap();
        assert_eq!((s.joins, s.parts.clone()), (1, vec!["R70".to_owned()]));
        assert_eq!(
            j.iter().map(|p| p.number.as_str()).collect::<Vec<_>>(),
            ["t0"]
        );
        for (entry, exit) in [("J6", "U10"), ("U10", "J4")] {
            let o = split_charged(&b, &[(entry, None)], &[(exit, None)], Some(65_000));
            assert_eq!(o.charge_microvolts, Some(0), "{entry} -> {exit}");
            let c = o.condition.unwrap();
            assert!(
                c.contains("joins GND at R70 alone") && c.contains("no off-board path"),
                "{c}"
            );
            assert!(o.unread.is_empty());
        }
    }

    /// Cases 3, 4, 5 and 9c: an entry on `GND` keeps today's bound whatever
    /// the exit; one on the power ground leaving on `GND` crosses at R70.1;
    /// a mixed entry takes the larger.
    #[test]
    fn an_entry_on_gnd_keeps_its_bound_and_one_crossing_to_gnd_is_charged_at_the_join() {
        let b = split_board(vec![]);
        // 3: a logic part's ground on GND, leaving at U10's PGND: 12 mOhm.
        let o = split_charged(&b, &[("U5", None)], &[("U10", Some("pg"))], Some(65_000));
        assert_eq!(
            (o.entry_bound_microohms, o.charge_microvolts),
            (Some(12_000), Some(24_000))
        );
        assert_eq!(o.condition, None);
        // 4: U6's ground on the power ground, its regulator's on GND: R70.1.
        let o = split_charged(&b, &[("U6", None)], &[("U20", None)], Some(65_000));
        assert_eq!(o.charge_microvolts, Some(60_000));
        assert!(o.condition.is_some());
        // 5: J6.6 left on GND makes J6 a join itself (J = 2, counted as a
        // capacitor is): no zero, and its own bound is under R70.1's.
        let mut b6 = b.clone();
        b6.parts[5].pads.push(gp("j66", "GND"));
        assert_eq!(joins(&b6, PWR, &["U1"]).unwrap().0.parts, ["R70", "J6"]);
        let o = split_charged(&b6, &[("J6", None)], &[("U10", None)], Some(65_000));
        assert_eq!(o.entry_bound_microohms, Some(30_000));
        // 9c: a logic domain's consumer on GND and a child regulator's
        // ground pin on the power ground, leaving on GND: the larger, never 0.
        let o = split_charged(
            &b,
            &[("U5", None), ("U10", Some("pg"))],
            &[("U20", Some("b"))],
            Some(65_000),
        );
        assert_eq!(o.entry_bound_microohms, Some(30_000));
        // A mixed entry whose GND pad is the worse: that pad's bound, and
        // the condition, since the rest rests on the lone join.
        let o = split_charged(
            &b,
            &[("U5", None), ("J6", None)],
            &[("U10", None)],
            Some(65_000),
        );
        assert_eq!(o.entry_bound_microohms, Some(12_000));
        assert!(o.condition.is_some());
        // An entry on GND alone, leaving on GND or at no pad: today's bound.
        for exit in ["U20", "J9"] {
            let o = split_charged(&b, &[("U5", None)], &[(exit, None)], Some(65_000));
            assert_eq!(
                (o.entry_bound_microohms, o.unread.len()),
                (Some(12_000), 0),
                "{exit}"
            );
        }
        // A crossing at the load's own bound takes no credit: no condition.
        let o = split_charged(&b, &[("U6", None)], &[("U20", None)], Some(30_000));
        assert_eq!((o.charge_microvolts, o.condition), (Some(60_000), None));
        // An exit on both nets meets GND: one crossing, as in 4.
        let o = split_charged(
            &b,
            &[("J6", None)],
            &[("U10", None), ("U20", None)],
            Some(65_000),
        );
        assert_eq!(o.entry_bound_microohms, Some(30_000));
    }

    /// Cases 7, 8 and 11: J joins, the largest join pad's bound times
    /// ⌊J/2⌋ beyond to beyond and ⌈J/2⌉ beyond to `GND`, never past the
    /// load's own bound.
    #[test]
    fn two_or_more_joins_are_charged_per_crossing_at_the_largest_join_pad() {
        let cap = |r: &str, n: &str| {
            part(
                r,
                vec![gp(&format!("{n}0"), "GND"), gp(&format!("{n}1"), PWR)],
            )
        };
        // 7: a capacitor beside the tie: J = 2, both named; 1 x 45 mOhm.
        let b = split_board(vec![cap("C99", "c")]);
        let (s, _) = joins(&b, PWR, &["U1"]).unwrap();
        assert_eq!(
            (s.joins, s.parts),
            (2, vec!["R70".to_owned(), "C99".to_owned()])
        );
        let o = split_charged(&b, &[("J6", Some("j6g"))], &[("U10", None)], Some(65_000));
        assert_eq!(
            (o.entry_bound_microohms, o.charge_microvolts),
            (Some(45_000), Some(90_000))
        );
        assert!(o.condition.unwrap().contains("R70, C99"));
        // 8: J = 3: beyond to beyond 1 x 45; beyond to GND 2 x 45 = 90,
        // past the load's 65, so charged at 65 (case 11), with no condition.
        let b = split_board(vec![cap("C99", "c"), cap("C98", "d")]);
        let o = split_charged(&b, &[("J6", Some("j6g"))], &[("U10", None)], Some(65_000));
        assert_eq!(o.charge_microvolts, Some(90_000));
        let o = split_charged(&b, &[("J6", Some("j6g"))], &[("U20", None)], Some(65_000));
        assert_eq!(
            (o.entry_bound_microohms, o.charge_microvolts),
            (Some(90_000), Some(130_000))
        );
        assert_eq!(o.condition, None);
        let o = split_charged(&b, &[("J6", Some("j6g"))], &[("U20", None)], Some(100_000));
        assert_eq!(o.charge_microvolts, Some(180_000));
        // 9a: one 4-pad part, two pads on each net, as the only join: J = 2.
        let mut b = split_board(vec![part(
            "RN1",
            vec![
                gp("x0", "GND"),
                gp("x1", "GND"),
                gp("x2", PWR),
                gp("x3", PWR),
            ],
        )]);
        b.parts.retain(|p| p.reference != "R70");
        let (s, _) = joins(&b, PWR, &["U1"]).unwrap();
        assert_eq!(s.joins, 2);
        // A part with two pads on GND and one beyond is one bridge.
        b.parts.push(part(
            "U7",
            vec![gp("y0", "GND"), gp("y1", "GND"), gp("y2", PWR)],
        ));
        assert_eq!(joins(&b, PWR, &["U1"]).unwrap().0.joins, 3);
        b.parts.pop();
        let o = split_charged(&b, &[("J6", Some("j6g"))], &[("U10", None)], Some(65_000));
        assert_eq!(o.charge_microvolts, Some(50_000));
    }

    /// Case 9b and the rest of 11: no exit pad, no entry pad, a join pad
    /// the gate cannot read, or no return bound of the load's own.
    #[test]
    fn an_unread_end_or_join_is_charged_at_the_loads_bound_and_named() {
        let b = split_board(vec![]);
        // 9b: J4 with no ground pad: U10's input leaves at no pad.
        let o = split_charged(&b, &[("U10", Some("pg"))], &[("J9", None)], Some(65_000));
        assert_eq!(o.charge_microvolts, Some(130_000));
        assert_eq!(
            o.unread,
            ["it enters on `GND_PWR` and leaves at no pad on the board"]
        );
        assert_eq!(o.condition, None);
        let o = split_charged(&b, &[("J9", None)], &[("U10", None)], Some(65_000));
        assert_eq!(
            (o.charge_microvolts, o.unread.clone()),
            (Some(130_000), vec!["no ground pad on the board".to_owned()])
        );
        // A join pad the gate cannot read: its bound may be the worst.
        let b = split_board(vec![part("C97", vec![gp("q0", "GND"), gp("q1", PWR)])]);
        let o = split_charged(&b, &[("J6", Some("j6g"))], &[("U10", None)], Some(65_000));
        assert_eq!(o.charge_microvolts, Some(130_000));
        assert_eq!(o.unread, ["join pad q0: not on GND"]);
        // ... unless no crossing is possible: one join, beyond to beyond.
        let mut b = b;
        b.parts.retain(|p| p.reference != "R70");
        let o = split_charged(&b, &[("J6", Some("j6g"))], &[("U10", None)], Some(65_000));
        assert_eq!((o.charge_microvolts, o.unread.len()), (Some(0), 0));
        // No return bound of the load's own: no charge, so no drop bound.
        let o = split_charged(
            &split_board(vec![]),
            &[("J6", None)],
            &[("U10", None)],
            None,
        );
        assert_eq!((o.charge_microvolts, o.condition), (None, None));
    }

    /// Cases 6 and 9: no join refuses the split by name, and so does the
    /// load's (or a shared module's) ground pad on it. `ends` reads only
    /// ground pads, on either net.
    #[test]
    fn no_join_or_a_load_pad_on_the_power_ground_is_refused_by_name() {
        let mut b = split_board(vec![]);
        assert_eq!(
            ends(&b, PWR, &[("J6", None), ("J4", None)])
                .iter()
                .map(|p| p.number.as_str())
                .collect::<Vec<_>>(),
            ["j6g", "j4g"]
        );
        assert_eq!(ends(&b, PWR, &[("R70", Some("t1"))])[0].number, "t1");
        assert_eq!(ends(&b, PWR, &[("R70", Some("t1"))]).len(), 1);
        // With no power ground, a pad with no net is no ground pad.
        let mut nc = gp("nc", "GND");
        nc.net = None;
        b.parts.push(part("U8", vec![gp("u8g", "GND"), nc]));
        assert_eq!(grounds(&b, "U8", None).len(), 1);
        b.parts.push(part("M1", vec![gp("m1g", PWR)]));
        let e = joins(&b, PWR, &["U1", "M1"]).unwrap_err();
        assert_eq!(e.kind, "GroundSplitLoadPin");
        assert!(e.message.contains("M1.m1g"), "{}", e.message);
        b.parts.retain(|p| p.reference != "R70");
        let e = joins(&b, PWR, &["U1"]).unwrap_err();
        assert_eq!(e.kind, "GroundSplitUnjoined");
        assert!(e.message.contains("`GND_PWR`"), "{}", e.message);
    }

    fn reg(
        reference: &str,
        part: &str,
        input: &str,
        output: &str,
    ) -> aethelgard_ir::power::Regulator {
        aethelgard_ir::power::Regulator {
            reference: reference.into(),
            part: part.into(),
            input: input.into(),
            output: output.into(),
            feedback: None,
            external: Vec::new(),
            junction: None,
            controls: Vec::new(),
        }
    }

    fn numbers(pads: &[&Pad]) -> Vec<String> {
        pads.iter().map(|p| p.number.clone()).collect()
    }

    /// F18 (`AET-WO-4415` e): the joins are read for the declared net with
    /// the load and a shared module guarded, and not at all with none.
    #[test]
    fn a_split_reads_the_joins_with_the_load_and_a_shared_module_guarded() {
        let mut b = split_board(vec![part("M1", vec![gp("m1g", PWR)])]);
        assert!(split_of(None, &b, "U1", Some("M1")).unwrap().is_none());
        let (s, _) = split_of(Some(PWR), &b, "U1", None).unwrap().unwrap();
        assert_eq!((s.net.as_str(), s.joins), (PWR, 1));
        let e = split_of(Some(PWR), &b, "U1", Some("M1")).unwrap_err();
        assert!(
            e.kind == "GroundSplitLoadPin" && e.message.contains("M1.m1g"),
            "{}",
            e.message
        );
        b.parts[0].pads.push(gp("u1p", PWR));
        let e = split_of(Some(PWR), &b, "U1", None).unwrap_err();
        assert!(
            e.kind == "GroundSplitLoadPin" && e.message.contains("U1.u1p"),
            "{}",
            e.message
        );
    }

    /// F18 and F21: under a split, U10's load enters at its child U13's PGND
    /// as well (the judged U11 aside, its pin the return itself) and leaves
    /// at U10's PGND; a child whose ground pin is unread is refused by name,
    /// and so is a source whose row holds none (g2).
    #[test]
    fn a_childs_ground_pin_enters_its_parents_load_or_is_refused_by_name() {
        let regs = [
            reg("U10", "LMR33630ADDA", "battery", "VDD_5V"),
            reg("U11", "LMR33630ADDA", "VDD_5V", "VDD_3V3"),
            reg("U13", "LMR33620ADDA", "VDD_5V", "VDD_3V3_RF"),
        ];
        let pp = aethelgard_ir::power_parts::table().unwrap();
        let child = |net: &str| {
            board(vec![
                part("U10", vec![gp("1", PWR)]),
                part("U11", vec![gp("1", "GND")]),
                part("U13", vec![gp("1", net), gp("9", "GND")]),
            ])
        };
        for net in ["GND", PWR] {
            let b = child(net);
            let (names, entry, exit) = split_ends(&regs, pp, &b, PWR, "U11", &regs[0]).unwrap();
            assert_eq!(names, ["U13"], "{net}");
            assert_eq!(
                (numbers(&entry), entry[0].net.as_deref()),
                (vec!["1".to_owned()], Some(net))
            );
            assert_eq!(numbers(&exit), ["1"]);
        }
        let b = child("SW");
        let e = split_ends(&regs, pp, &b, PWR, "U11", &regs[0]).unwrap_err();
        assert_eq!(e.kind, "GroundSplitChildUnread");
        assert!(
            e.message.contains("U13 draws on `VDD_5V`")
                && e.message.contains("PGND pin, pad 1, is on neither"),
            "{}",
            e.message
        );
        let mut unheld = regs.clone();
        unheld[2].part = "NO_SUCH_PART".into();
        let e = split_ends(&unheld, pp, &child("GND"), PWR, "U11", &regs[0]).unwrap_err();
        assert_eq!(e.kind, "GroundSplitChildUnread");
        assert!(
            e.message
                .contains("`NO_SUCH_PART`'s row holds no ground pin"),
            "{}",
            e.message
        );
        let mut source = regs.clone();
        source[0].part = "NO_SUCH_PART".into();
        let e = split_ends(&source, pp, &child("GND"), PWR, "U11", &source[0]).unwrap_err();
        assert_eq!(e.kind, "GroundSplitExitUnread");
        assert!(
            e.message
                .contains("U10 sources `VDD_5V`, and `NO_SUCH_PART`'s row holds no ground pin"),
            "{}",
            e.message
        );
    }

    /// F18: a battery-fed regulator's input enters at its ground pin on
    /// either net under a split and leaves at the input connector's ground
    /// pads; with none, on `GND` alone, with no exit read.
    #[test]
    fn a_battery_input_enters_at_its_ground_pin_on_either_net_and_leaves_at_the_input() {
        let b = split_board(vec![
            part("U12", vec![gp("1", PWR)]),
            part("U14", vec![gp("1", "GND")]),
        ]);
        let (entry, exit) = battery_ends(&b, Some(PWR), "U12", "1", "J4");
        assert_eq!(
            (numbers(&entry), numbers(&exit)),
            (vec!["1".to_owned()], vec!["j4g".to_owned()])
        );
        let (entry, exit) = battery_ends(&b, None, "U12", "1", "J4");
        assert!(entry.is_empty() && exit.is_empty());
        let (entry, exit) = battery_ends(&b, None, "U14", "1", "J4");
        assert_eq!((numbers(&entry), exit.len()), (vec!["1".to_owned()], 0));
    }

    /// F18: the dispatch. Under a split a current beyond the lone join is
    /// charged 0, named; with none, the same pads are charged at the load's
    /// own bound, as before.
    #[test]
    fn a_split_charges_through_split_charge_and_none_through_charge() {
        let b = split_board(vec![]);
        let split = Some(joins(&b, PWR, &["U1"]).unwrap());
        let (entry, exit) = (
            ends(&b, PWR, &[("J6", None)]),
            ends(&b, PWR, &[("U10", None)]),
        );
        let solve = |ps: &[&Pad]| -> EntryBounds {
            Ok(ps.iter().map(|p| split_bound(&p.number)).collect())
        };
        let ret = &b.parts[1].pads[0];
        let o = super::charge_either(
            "x".into(),
            2000,
            &entry,
            &exit,
            ret,
            Some(65_000),
            &split,
            &solve,
        )
        .unwrap();
        assert_eq!(o.charge_microvolts, Some(0));
        assert!(o.condition.is_some());
        let o = super::charge_either(
            "x".into(),
            2000,
            &entry,
            &exit,
            ret,
            Some(65_000),
            &None,
            &solve,
        )
        .unwrap();
        assert_eq!((o.charge_microvolts, o.condition), (Some(130_000), None));
    }

    /// Case 4 on copper the gate reads: U6 enters on the power ground and
    /// leaves on `GND`, so it is charged at R70.1's bound to the return pin
    /// along a `GND` track, exactly as that pad alone is bounded. Case 10:
    /// a `GND` track crossing the power ground's copper never reaches the
    /// count, since `route::check` refuses it.
    #[test]
    fn a_crossing_is_charged_at_the_join_pads_bound_on_read_copper() {
        let mm = 1_000_000;
        let b = board(vec![
            part("U20", vec![pad("1", "GND", mm, 2 * mm, 2 * mm, 3 * mm)]),
            part(
                "R70",
                vec![
                    pad("1", "GND", 12 * mm, 2 * mm, 13 * mm, 3 * mm),
                    pad("2", PWR, 14 * mm, 2 * mm, 15 * mm, 3 * mm),
                ],
            ),
            part("U6", vec![pad("3", PWR, 17 * mm, 2 * mm, 18 * mm, 3 * mm)]),
        ]);
        let gnd = |a, z| Segment {
            net: "GND".into(),
            ..seg(Layer::F, a, z)
        };
        let routed = Routed {
            segments: vec![gnd((1_500_000, 2_500_000), (12_500_000, 2_500_000))],
            ..Routed::default()
        };
        let m = model();
        let ret = &b.parts[0].pads[0];
        let (s, j) = joins(&b, PWR, &[]).unwrap();
        let solve = |ps: &[&Pad]| entry_bounds(&b, &routed, "GND", ret, ps, &m);
        let alone = solve(&[&b.parts[1].pads[0]]).unwrap()[0].clone().unwrap();
        let o = split_charge(
            "U6".into(),
            1000,
            &ends(&b, PWR, &[("U6", None)]),
            &ends(&b, PWR, &[("U20", None)]),
            ret,
            Some(u64::MAX),
            (&s, &j),
            &solve,
        )
        .unwrap();
        assert_eq!(o.entry_bound_microohms, Some(alone));
        assert!(alone > 0);
        let mut crossing = routed.clone();
        crossing.segments.push(Segment {
            net: PWR.into(),
            ..seg(Layer::F, (7 * mm, mm), (7 * mm, 5 * mm))
        });
        assert!(crate::route::check(&b, &crossing).is_err());
        assert!(crate::route::check(&b, &routed).is_ok());
    }

    fn part(reference: &str, pads: Vec<Pad>) -> Part {
        Part {
            reference: reference.into(),
            rotation: 0,
            pads,
            courtyard: vec![],
            keepouts: vec![],
            inner_keepouts: Vec::new(),
        }
    }

    /// A 2-layer board 20 × 6 mm, 0.25 mm tracks.
    fn board(parts: Vec<Part>) -> Board {
        let mut stack = crate::stack::reference();
        stack.width_nm = 250_000;
        Board {
            outline: Rect {
                x0: 0,
                y0: 0,
                x1: 20_000_000,
                y1: 6_000_000,
            },
            parts,
            stack,
        }
    }

    fn model() -> Model {
        Model {
            h_nm: PITCH_NM,
            rho: rho_max(125),
            outer_nm: (30_000, 70_000),
            plane_nm: (15_000, 70_000),
            plating_nm: 18_000,
            beta_nm: BETA_NM,
            // JLCPCB's position tolerance; hole size and etch at 0, so the
            // exact cases stay exact (each has its own test)
            hole_offset_nm: 75_000,
            hole_plus_nm: 0,
            hole_minus_nm: 0,
            track_etch_permille: 0,
            edge_nm: EDGE_NM,
            crop_nm: CROP_NM,
            fill_clearance_nm: FILL_CLEARANCE_NM,
            opening_nm: OPENING_NM,
        }
    }

    /// A `VDD` track at [`board`]'s 0.25 mm.
    fn seg(layer: Layer, a: (i64, i64), b: (i64, i64)) -> Segment {
        Segment {
            net: "VDD".into(),
            layer,
            start: a,
            end: b,
            width_nm: 250_000,
        }
    }

    /// A straight 0.25 mm track between two pads 10 mm apart: its cells
    /// fill the track exactly, so the bound is the bar's exact
    /// `ρL/(Wt)` at the minimum thickness and the resistivity bound.
    #[test]
    fn a_straight_track_is_bounded_at_its_exact_resistance() {
        let b = board(vec![
            part(
                "J1",
                vec![pad("1", "VDD", 1_000_000, 2_000_000, 2_000_000, 3_000_000)],
            ),
            part(
                "J2",
                vec![pad(
                    "1", "VDD", 12_000_000, 2_000_000, 13_000_000, 3_000_000,
                )],
            ),
        ]);
        let routed = Routed {
            segments: vec![seg(
                Layer::F,
                (1_500_000, 2_500_000),
                (12_500_000, 2_500_000),
            )],
            ..Routed::default()
        };
        let (src, snk) = (&b.parts[0].pads[0], &b.parts[1].pads[0]);
        let m = model();
        let nc = copper(&b, &routed, "VDD", &[src, snk], &m).unwrap();
        let r = bound(&nc, &m, src, snk, 400).unwrap().bound.energy.hi;
        let exact = m.rho.hi * 10.0 / (0.25 * 0.03);
        eprintln!("track: bound {r:.6} exact {exact:.6}");
        assert!(r >= exact, "{r} under the exact {exact}");
        assert!(r <= exact * (1.0 + 1e-6), "{r} over the exact {exact}");
        // the etch: at JLCPCB's 20 %, the track is priced no wider than
        // 0.2 mm, so at least that width's exact resistance
        let etched = Model {
            track_etch_permille: 200,
            ..model()
        };
        let nc = copper(&b, &routed, "VDD", &[src, snk], &etched).unwrap();
        let r = bound(&nc, &etched, src, snk, 400).unwrap().bound.energy.hi;
        let narrow = exact * 0.25 / 0.2;
        assert!(r >= narrow, "{r} under the etched track's exact {narrow}");
    }

    /// Two vias carry the current down to B.Cu and back: the bound holds
    /// above the tracks' bars and both barrels at their shortest, and not
    /// far above.
    #[test]
    fn a_path_through_two_vias_is_bounded_above_its_floor() {
        let b = board(vec![
            part(
                "J1",
                vec![pad("1", "VDD", 1_000_000, 2_000_000, 2_000_000, 3_000_000)],
            ),
            part(
                "J2",
                vec![pad(
                    "1", "VDD", 15_000_000, 2_000_000, 16_000_000, 3_000_000,
                )],
            ),
        ]);
        let (v1, v2) = ((6_000_000, 2_500_000), (11_000_000, 2_500_000));
        let routed = Routed {
            segments: vec![
                seg(Layer::F, (1_500_000, 2_500_000), v1),
                seg(Layer::B, v1, v2),
                seg(Layer::F, v2, (15_500_000, 2_500_000)),
            ],
            vias: vec![
                Via {
                    net: "VDD".into(),
                    at: v1,
                },
                Via {
                    net: "VDD".into(),
                    at: v2,
                },
            ],
            ..Routed::default()
        };
        let (src, snk) = (&b.parts[0].pads[0], &b.parts[1].pads[0]);
        let m = model();
        let nc = copper(&b, &routed, "VDD", &[src, snk], &m).unwrap();
        let pb = bound(&nc, &m, src, snk, 400).unwrap();
        let r = pb.bound.energy.hi;
        let rho = m.rho.hi;
        // tracks between pad edges and via pads' edges (0.3 mm radius)
        let bars = rho * ((6.0 - 0.3 - 2.0) + (11.0 - 0.3 - 6.3) + (15.0 - 11.3)) / (0.25 * 0.03);
        // each barrel at its shortest, the dielectric's minimum 0.2 mm, its
        // shell the plating's minimum on the finished wall: area
        // π t (2 r + t) for a finished radius r
        let shell = |r: f64| std::f64::consts::PI * 0.018 * (2.0 * r + 0.018);
        let barrel = rho * 0.2 / shell(0.15);
        let floor = bars + 2.0 * barrel;
        eprintln!(
            "two vias: bound {r:.5} floor {floor:.5} (shares {:?})",
            pb.shares
        );
        assert!(r >= floor, "{r} under the floor {floor}");
        assert!(r <= floor * 1.6, "{r} far over the floor {floor}");
        assert!(pb.via_transfer.iter().all(|(_, q)| *q == flow::QUANTA));
        // a hole that may finish 0.08 mm small: each barrel at least the
        // smallest shell's
        let small = Model {
            hole_minus_nm: 80_000,
            ..model()
        };
        let nc = copper(&b, &routed, "VDD", &[src, snk], &small).unwrap();
        let r_small = bound(&nc, &small, src, snk, 400).unwrap().bound.energy.hi;
        let floor_small = bars + 2.0 * rho * 0.2 / shell(0.11);
        assert!(r_small >= floor_small, "{r_small} under {floor_small}");
        assert!(r_small > r, "{r_small} not above {r}");
        // a hole that may finish 0.13 mm large: a 0.6 mm pad cannot keep the
        // band at the largest shell and every position; the via is left out
        // and the pad that would is named, 0.7 mm
        let large = Model {
            hole_plus_nm: 130_000,
            ..model()
        };
        let nc = copper(&b, &routed, "VDD", &[src, snk], &large).unwrap();
        assert!(nc.vias.is_empty());
        assert_eq!(nc.unfit, [(600_000, 300_000, 700_000)]);
    }

    /// A through-hole pad of the net is a via (the §7.1 row): its barrel,
    /// at the pad's drill, carries the current from F.Cu to B.Cu when no
    /// via does.
    #[test]
    fn a_through_hole_pad_carries_the_current_as_a_barrel() {
        let mut th = pad("1", "VDD", 5_500_000, 1_750_000, 7_000_000, 3_250_000);
        th.drill_nm = Some(800_000);
        th.corner_nm = 750_000;
        let b = board(vec![
            part(
                "J1",
                vec![pad("1", "VDD", 1_000_000, 2_000_000, 2_000_000, 3_000_000)],
            ),
            part(
                "J2",
                vec![pad(
                    "1", "VDD", 15_000_000, 2_000_000, 16_000_000, 3_000_000,
                )],
            ),
            part("J3", vec![th]),
        ]);
        let (c, v2) = ((6_250_000, 2_500_000), (11_000_000, 2_500_000));
        let routed = Routed {
            segments: vec![
                seg(Layer::F, (1_500_000, 2_500_000), c),
                seg(Layer::B, c, v2),
                seg(Layer::F, v2, (15_500_000, 2_500_000)),
            ],
            vias: vec![Via {
                net: "VDD".into(),
                at: v2,
            }],
            ..Routed::default()
        };
        let (src, snk) = (&b.parts[0].pads[0], &b.parts[1].pads[0]);
        let m = model();
        let nc = copper(&b, &routed, "VDD", &[src, snk], &m).unwrap();
        let pb = bound(&nc, &m, src, snk, 400).unwrap();
        let through = pb.via_transfer.iter().find(|(at, _)| *at == c).unwrap();
        assert_eq!(through.1, flow::QUANTA, "{:?}", pb.via_transfer);
    }

    /// A dielectric's declared maximum, below the finished maximum less the
    /// other rows' minima, bounds the barrel's row: the same copper costs
    /// less with it, and never more.
    #[test]
    fn a_declared_dielectric_maximum_bounds_the_barrel_row() {
        let b = board(vec![
            part(
                "J1",
                vec![pad("1", "VDD", 1_000_000, 2_000_000, 2_000_000, 3_000_000)],
            ),
            part(
                "J2",
                vec![pad(
                    "1", "VDD", 15_000_000, 2_000_000, 16_000_000, 3_000_000,
                )],
            ),
        ]);
        let (v1, v2) = ((6_000_000, 2_500_000), (11_000_000, 2_500_000));
        let routed = Routed {
            segments: vec![
                seg(Layer::F, (1_500_000, 2_500_000), v1),
                seg(Layer::B, v1, v2),
                seg(Layer::F, v2, (15_500_000, 2_500_000)),
            ],
            vias: [v1, v2]
                .iter()
                .map(|&at| Via {
                    net: "VDD".into(),
                    at,
                })
                .collect(),
            ..Routed::default()
        };
        let m = model();
        let r = |b: &Board| {
            let (src, snk) = (&b.parts[0].pads[0], &b.parts[1].pads[0]);
            let nc = copper(b, &routed, "VDD", &[src, snk], &m).unwrap();
            bound(&nc, &m, src, snk, 400).unwrap().bound.energy.hi
        };
        let open = r(&b);
        let mut tight = b.clone();
        let min = tight.stack.dielectrics[0].2;
        tight.stack.dielectric_max_nm = vec![Some(min)];
        let declared = r(&tight);
        assert!(declared < open, "{declared} against {open}");
    }

    /// A hole that may finish at no size at all has no shell to price: the
    /// via is left out by name, not priced.
    #[test]
    fn a_hole_that_may_finish_closed_leaves_the_via_out() {
        let b = board(vec![
            part(
                "J1",
                vec![pad("1", "VDD", 1_000_000, 2_000_000, 2_000_000, 3_000_000)],
            ),
            part(
                "J2",
                vec![pad("1", "VDD", 9_000_000, 2_000_000, 10_000_000, 3_000_000)],
            ),
        ]);
        let routed = Routed {
            segments: vec![seg(
                Layer::F,
                (1_500_000, 2_500_000),
                (9_500_000, 2_500_000),
            )],
            vias: vec![Via {
                net: "VDD".into(),
                at: (6_000_000, 2_500_000),
            }],
            ..Routed::default()
        };
        let (src, snk) = (&b.parts[0].pads[0], &b.parts[1].pads[0]);
        let mut m = model();
        let drill = b.stack.rule("VDD").drill_nm;
        // a tolerance larger than the hole itself
        m.hole_minus_nm = drill + 100_000;
        let nc = copper(&b, &routed, "VDD", &[src, snk], &m).unwrap();
        assert!(nc.vias.is_empty());
        assert!(
            nc.notes.iter().any(|n| n.contains("cannot hold the band")),
            "{:?}",
            nc.notes
        );
    }

    /// A bound that is not a finite resistance refuses its pin by name.
    #[test]
    fn a_bound_that_is_not_finite_refuses_its_pin() {
        let pb = PinBound {
            bound: Bound {
                energy: Iv {
                    lo: 0.0,
                    hi: f64::INFINITY,
                },
                kinds: [Iv::exact(0.0); 3],
                flux: vec![],
            },
            shares: [0.0; 3],
            via_transfer: vec![],
        };
        let p = pad("1", "VDD", 0, 0, 1, 1);
        assert!(matches!(
            bounded_pin(&p, &pb),
            PinResult::Refused {
                kind: "SupplyPinUnbounded",
                ..
            }
        ));
    }

    /// A hole's clearance is its drill's radius plus the tolerance's
    /// diagonal reach, rounded up.
    #[test]
    fn a_hole_is_cleared_at_every_position_its_tolerance_allows() {
        // 150 000 + ⌈75 000 √2⌉ = 150 000 + 106 067
        assert_eq!(hole_radius(300_000, 75_000), 256_067);
        assert_eq!(hole_radius(300_001, 0), 150_001);
        // and at the largest finished size: 0.43 mm across
        let m = Model {
            hole_plus_nm: 130_000,
            ..model()
        };
        assert_eq!(hole_clear(300_000, &m), 215_000 + 106_067);
        // the shell between the smallest and the largest finished hole,
        // lined by the plating's minimum, and the pad that holds its band
        let m = Model {
            hole_minus_nm: 80_000,
            ..m
        };
        assert_eq!(
            shell_radii(300_000, &m),
            (110_000 + 18_000, 215_000 + 18_000)
        );
        assert_eq!(pad_needed(300_000, &m), 700_000);
        // the barrel at the smallest shell, where its coefficient is worst
        let hole = barrel_hole(300_000, &m);
        assert_eq!(hole.r_d.hi, Iv::ratio(128_000, 1_000_000).hi);
        let coefficient = |r: f64| r / (0.018 * (2.0 * r - 0.018));
        assert!(coefficient(0.128) > coefficient(0.233));
    }

    /// The witness disc: a cell in a knockout's opening ring is copper only
    /// when one disc of the opening's radius, clear of every raw knockout,
    /// covers it. A cell at the raw edge is not; one well outside is.
    #[test]
    fn a_ring_cell_is_copper_only_when_a_witness_disc_covers_it() {
        let (w, clear) = (OPENING_NM - ARC_NM, OPENING_NM + ARC_NM);
        let k = ((0, 0), 500_000);
        let inner = |c: (i64, i64)| c.0.abs() <= 10_000_000 && c.1.abs() <= 10_000_000;
        let h = PITCH_NM;
        // just outside the raw knockout: no disc of radius w both covers it
        // and clears the knockout
        assert!(!witnessed((500_000, 0, h), &[k], &inner, w, clear));
        // farther out, within the conservative ring
        assert!(witnessed((560_000, 0, h), &[k], &inner, w, clear));
        // the same cell pinched between two knockouts is not
        let k2 = ((1_180_000, 31_250), 500_000);
        assert!(!witnessed((560_000, 0, h), &[k, k2], &inner, w, clear));
        // nor next to the board's raw edge
        assert!(!witnessed(
            (560_000, 0, h),
            &[k],
            &|c: (i64, i64)| (0..=600_000).contains(&c.0) && c.1.abs() <= 10_000_000,
            w,
            clear
        ));
    }

    /// The copper-hull test: a hull inside a disc and a track's stadium
    /// passes; one reaching past both fails.
    #[test]
    fn a_ray_hull_must_lie_inside_copper() {
        let shapes = [
            Shape::Disc {
                c: (0, 0),
                r: S * 350_000,
            },
            Shape::Stadium {
                a: (0, 0),
                b: (S * 2_000_000, 0),
                hw: S * 125_000,
            },
        ];
        let inside = [
            (300_000, -60_000),
            (420_000, -60_000),
            (420_000, 60_000),
            (300_000, 60_000),
            (-75_000, -75_000),
            (-75_000, 75_000),
        ];
        assert!(hull_in_copper(&flow::convex_hull(&inside), &shapes, 8));
        let outside = [
            (300_000, -200_000),
            (420_000, -200_000),
            (420_000, 60_000),
            (-75_000, 75_000),
        ];
        assert!(!hull_in_copper(&flow::convex_hull(&outside), &shapes, 8));
        // and clear of every hole: one inside it, or reaching an edge, fails
        let hull = flow::convex_hull(&inside);
        assert!(hull_clear_of_holes(&hull, &[((300_000, 300_000), 100_000)]));
        assert!(!hull_clear_of_holes(&hull, &[((200_000, 0), 10_000)]));
        assert!(!hull_clear_of_holes(&hull, &[((350_000, 100_000), 50_000)]));
    }

    /// A via whose pad cannot hold the band at every hole position is left
    /// out, named in the notes, its hole kept clear.
    #[test]
    fn a_via_too_small_for_the_worst_hole_is_left_out() {
        let b = board(vec![
            part(
                "J1",
                vec![pad("1", "VDD", 1_000_000, 2_000_000, 2_000_000, 3_000_000)],
            ),
            part(
                "J2",
                vec![pad(
                    "1", "VDD", 12_000_000, 2_000_000, 13_000_000, 3_000_000,
                )],
            ),
        ]);
        let mut stack = b.stack.clone();
        stack.classes.push(crate::stack::Class {
            neck: None,
            name: "SMALL".into(),
            rule: crate::stack::Rule {
                width_nm: 250_000,
                via_nm: 450_000,
                drill_nm: 300_000,
            },
            via_declared: true,
            nets: vec!["VDD".into()],
        });
        let b = Board { stack, ..b };
        let routed = Routed {
            segments: vec![seg(
                Layer::F,
                (1_500_000, 2_500_000),
                (12_500_000, 2_500_000),
            )],
            vias: vec![Via {
                net: "VDD".into(),
                at: (6_000_000, 2_500_000),
            }],
            ..Routed::default()
        };
        let (src, snk) = (&b.parts[0].pads[0], &b.parts[1].pads[0]);
        let nc = copper(&b, &routed, "VDD", &[src, snk], &model()).unwrap();
        assert!(nc.vias.is_empty());
        assert!(
            nc.notes.iter().any(|n| n.contains("cannot hold the band")),
            "{:?}",
            nc.notes
        );
    }

    /// A 4-layer board, VDD's plane on In1, 0.25 mm tracks.
    fn board4(parts: Vec<Part>) -> Board {
        let mut b = board(parts);
        b.stack.copper = vec![
            "F.Cu".into(),
            "In1.Cu".into(),
            "In2.Cu".into(),
            "B.Cu".into(),
        ];
        b.stack.planes = vec![
            ("In1.Cu".into(), "VDD".into()),
            ("In2.Cu".into(), "GND".into()),
        ];
        b.stack.thickness.min_nm = 1_250_000;
        b.stack.thickness.max_nm = 1_851_000;
        b.stack.dielectric_max_nm = vec![None; 3];
        b.stack.dielectrics = vec![
            ("F.Cu".into(), "In1.Cu".into(), 179_000, "s".into()),
            ("In1.Cu".into(), "In2.Cu".into(), 891_000, "s".into()),
            ("In2.Cu".into(), "B.Cu".into(), 179_000, "s".into()),
        ];
        b
    }

    /// `AET-WO-4415` f: a plane is read inside its zone's region. VDD's
    /// In1.Cu plane over the board's left half holds fewer cells than over
    /// the whole board, every one of them inside the half.
    #[test]
    fn a_plane_is_read_inside_its_zones_region() {
        let b = board4(vec![
            part(
                "J1",
                vec![pad("1", "VDD", 1_000_000, 2_000_000, 2_000_000, 3_000_000)],
            ),
            part(
                "J2",
                vec![pad(
                    "1", "VDD", 12_000_000, 2_000_000, 13_000_000, 3_000_000,
                )],
            ),
        ]);
        let (src, snk) = (&b.parts[0].pads[0], &b.parts[1].pads[0]);
        let in1 = |routed: &Routed| {
            let nc = copper(&b, routed, "VDD", &[src, snk], &model()).unwrap();
            let l = nc.layers.iter().find(|l| l.name == "In1.Cu").unwrap();
            assert!(l.plane);
            (nc.origin, nc.h_nm, l.cells.clone())
        };
        // a via beside each pad, joined to it on F.Cu, reaches the plane
        let base = Routed {
            segments: vec![
                seg(Layer::F, (1_500_000, 2_500_000), (4_000_000, 2_500_000)),
                seg(Layer::F, (12_500_000, 2_500_000), (16_000_000, 2_500_000)),
            ],
            vias: vec![
                Via {
                    net: "VDD".into(),
                    at: (4_000_000, 2_500_000),
                },
                Via {
                    net: "VDD".into(),
                    at: (16_000_000, 2_500_000),
                },
            ],
            ..Routed::default()
        };
        let (_, _, whole) = in1(&base);
        let o = b.outline;
        let half = crate::pcb::Rect {
            x1: (o.x0 + o.x1) / 2,
            ..o
        };
        let routed = Routed {
            zones: vec![crate::route::Zone {
                net: "VDD".into(),
                layer: "In1.Cu".into(),
                region: vec![half],
            }],
            ..base.clone()
        };
        let (origin, h, cells) = in1(&routed);
        let cells_len = cells.len();
        assert!(
            !cells.is_empty() && cells.len() < whole.len(),
            "{} of {}",
            cells.len(),
            whole.len()
        );
        for (i, j) in cells {
            let x1 = origin.0 + (i + 1) * h;
            assert!(x1 <= half.x1, "cell {i},{j} past the region");
        }
        // A foreign via 1 mm inside the region's edge: its knockout's ring
        // is witnessed only by discs inside the region. Measured: 10,322
        // cells, where witnesses taken from the outline would admit 10,324.
        let mut ringed = routed.clone();
        ringed.vias.push(Via {
            net: "GND".into(),
            at: (half.x1 - 1_000_000, 4_000_000),
        });
        let (_, _, ring) = in1(&ringed);
        assert_eq!((ring.len(), cells_len), (10_322, 10_552));
    }

    fn joins_of(nc: &NetCopper, at: (i64, i64)) -> Vec<String> {
        nc.vias
            .iter()
            .find(|u| u.via.at == at)
            .map(|u| {
                u.joins
                    .iter()
                    .map(|(l, _)| nc.layers[*l].name.clone())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// A through-hole pad whose plane join is a thermal relief joins no
    /// plane (`ReliefUnpriced`): its spokes are not priced. Solidly joined,
    /// it joins its plane.
    #[test]
    fn a_relieved_pad_joins_no_plane() {
        for (join, plane) in [
            (crate::stack::Join::Relief, false),
            (crate::stack::Join::Solid, true),
        ] {
            let mut th = pad("1", "VDD", 5_500_000, 1_750_000, 7_000_000, 3_250_000);
            th.drill_nm = Some(800_000);
            th.corner_nm = 750_000;
            th.join = Some(join);
            let b = board4(vec![
                part(
                    "J1",
                    vec![pad("1", "VDD", 1_000_000, 2_000_000, 2_000_000, 3_000_000)],
                ),
                part("J3", vec![th]),
            ]);
            let routed = Routed {
                segments: vec![seg(
                    Layer::F,
                    (1_500_000, 2_500_000),
                    (6_250_000, 2_500_000),
                )],
                ..Routed::default()
            };
            let src = &b.parts[0].pads[0];
            let nc = copper(&b, &routed, "VDD", &[src, &b.parts[1].pads[0]], &model()).unwrap();
            let joins = joins_of(&nc, (6_250_000, 2_500_000));
            assert_eq!(
                joins.contains(&"In1.Cu".to_string()),
                plane,
                "{join:?}: {joins:?}"
            );
            assert_eq!(
                nc.notes.iter().any(|n| n.starts_with("ReliefUnpriced")),
                !plane,
                "{:?}",
                nc.notes
            );
        }
    }

    /// A pocket of plane between four foreign knockouts, which a witness
    /// disc admits, is an island KiCad's fill drops: no via port reaches it,
    /// so it is left out too.
    #[test]
    fn a_plane_island_is_left_out() {
        let b = board4(vec![part(
            "J1",
            vec![pad("1", "VDD", 1_000_000, 2_000_000, 2_000_000, 3_000_000)],
        )]);
        // four GND vias 1 mm apart about (6, 3) mm, inside the crop: their raw knockouts
        // (0.515 mm) overlap and close a pocket a witness disc admits; and
        // one VDD via
        let c = (6_000_000, 3_000_000);
        let routed = Routed {
            vias: vec![
                Via {
                    net: "GND".into(),
                    at: (c.0 - 500_000, c.1 - 500_000),
                },
                Via {
                    net: "GND".into(),
                    at: (c.0 + 500_000, c.1 - 500_000),
                },
                Via {
                    net: "GND".into(),
                    at: (c.0 - 500_000, c.1 + 500_000),
                },
                Via {
                    net: "GND".into(),
                    at: (c.0 + 500_000, c.1 + 500_000),
                },
                Via {
                    net: "VDD".into(),
                    at: (4_000_000, 3_000_000),
                },
            ],
            segments: vec![
                seg(Layer::F, (1_500_000, 2_500_000), (4_000_000, 2_500_000)),
                seg(Layer::F, (4_000_000, 2_500_000), (4_000_000, 3_000_000)),
            ],
            ..Routed::default()
        };
        let src = &b.parts[0].pads[0];
        let nc = copper(&b, &routed, "VDD", &[src], &model()).unwrap();
        let plane = nc.layers.iter().find(|l| l.name == "In1.Cu").unwrap();
        let h = PITCH_NM;
        let pocket = ((c.0 - nc.origin.0) / h, (c.1 - nc.origin.1) / h);
        assert!(
            !plane
                .cells
                .iter()
                .any(|&q| (q.0 - pocket.0).abs() <= 1 && (q.1 - pocket.1).abs() <= 1),
            "the pocket stayed"
        );
        assert!(
            nc.notes.iter().any(|n| n.contains("islands")),
            "{:?}",
            nc.notes
        );
        // and the plane around the VDD via is there
        assert!(plane.cells.len() > 1000);
    }

    /// A foreign via's knockout reaching into one side of a via's junction
    /// region costs the plane only that side's faces: each face is a port
    /// when the hull of its column lies in plane copper, not only when the
    /// whole region does.
    #[test]
    fn a_knockout_beside_a_via_costs_the_plane_only_its_own_side() {
        let b = board4(vec![part(
            "J1",
            vec![pad("1", "VDD", 1_000_000, 2_000_000, 2_000_000, 3_000_000)],
        )]);
        let v = (4_000_000, 3_000_000);
        let routed = Routed {
            vias: vec![
                Via {
                    net: "VDD".into(),
                    at: v,
                },
                // its raw knockout, 0.515 mm, reaches to 0.185 mm of the VDD
                // via: into the junction region's own cells
                Via {
                    net: "GND".into(),
                    at: (v.0, v.1 + 700_000),
                },
            ],
            segments: vec![
                seg(Layer::F, (1_500_000, 2_500_000), (4_000_000, 2_500_000)),
                seg(Layer::F, (4_000_000, 2_500_000), v),
            ],
            ..Routed::default()
        };
        let src = &b.parts[0].pads[0];
        let nc = copper(&b, &routed, "VDD", &[src], &model()).unwrap();
        let plane = nc.layers.iter().position(|l| l.name == "In1.Cu").unwrap();
        let u = nc.vias.iter().find(|u| u.via.at == v).unwrap();
        let ports = &u.joins.iter().find(|(l, _)| *l == plane).unwrap().1;
        let jn = &nc.junctions[u.junction];
        let have: BTreeSet<Cell> = nc.layers[plane].cells.iter().copied().collect();
        let centre = (
            (v.0 - nc.origin.0) / PITCH_NM,
            (v.1 - nc.origin.1) / PITCH_NM,
        );
        let beside = jn
            .region
            .faces
            .iter()
            .filter(|f| have.contains(&(centre.0 + f.outside.0, centre.1 + f.outside.1)))
            .count();
        assert!(!ports.is_empty(), "the plane joins the via");
        assert!(ports.len() < beside, "{} of {beside}", ports.len());
        // no port faces the knockout
        assert!(ports.iter().all(|&k| jn.region.faces[k].normal != (0, 1)));
    }

    /// A hole of the net under a via's junction (an off-grid via of the
    /// net 0.21 mm away, closer than any board allows) lies in every port's
    /// hull: no outer face is joined, though the track's cells beyond it are
    /// copper and clear of the hole.
    #[test]
    fn a_hole_inside_every_ports_hull_joins_no_face() {
        let b = board(vec![part(
            "J1",
            vec![pad("1", "VDD", 1_000_000, 2_500_000, 2_000_000, 3_500_000)],
        )]);
        let v = (6_000_000, 3_000_000);
        let routed = Routed {
            segments: vec![seg(Layer::F, (1_500_000, 3_000_000), v)],
            vias: vec![
                Via {
                    net: "VDD".into(),
                    at: v,
                },
                Via {
                    net: "VDD".into(),
                    at: (v.0 + 210_000, v.1),
                },
            ],
            ..Routed::default()
        };
        let src = &b.parts[0].pads[0];
        let nc = copper(&b, &routed, "VDD", &[src], &model()).unwrap();
        let u = nc.vias.iter().find(|u| u.via.at == v).unwrap();
        let f_cu = nc.layers.iter().position(|l| l.name == "F.Cu").unwrap();
        let ports = &u.joins.iter().find(|(l, _)| *l == f_cu).unwrap().1;
        assert!(
            ports.is_empty(),
            "{} faces joined across the hole",
            ports.len()
        );
    }

    /// No port's rays cross a hole of the net. Copper of one net may
    /// overlap, so an off-grid through-hole pad of the net can sit beside
    /// the net's via, closer than DRC's hole-to-hole spacing allows, its pad
    /// copper all round: every port's hull still clears the hole, at its
    /// largest and anywhere the tolerance puts it.
    #[test]
    fn a_port_whose_rays_cross_a_hole_of_the_net_is_not_joined() {
        let v = (6_000_000, 3_000_000);
        // off the 62.5 um grid, so a hole kept clear, not a via
        let c = (v.0 + 410_000, v.1);
        let mut th = pad(
            "1",
            "VDD",
            c.0 - 500_000,
            c.1 - 500_000,
            c.0 + 500_000,
            c.1 + 500_000,
        );
        th.drill_nm = Some(300_000);
        th.corner_nm = 500_000;
        let b = board(vec![part("J1", vec![th])]);
        let routed = Routed {
            segments: vec![seg(Layer::F, (v.0 - 1_000_000, v.1), v)],
            vias: vec![Via {
                net: "VDD".into(),
                at: v,
            }],
            ..Routed::default()
        };
        let src = &b.parts[0].pads[0];
        let m = model();
        let nc = copper(&b, &routed, "VDD", &[src], &m).unwrap();
        let u = &nc.vias[0];
        let jn = &nc.junctions[u.junction];
        let f_cu = nc.layers.iter().position(|l| l.name == "F.Cu").unwrap();
        let ports = &u.joins.iter().find(|(l, _)| *l == f_cu).unwrap().1;
        assert!(!ports.is_empty(), "the track side joins");
        // every port's hull clears the pad's hole, at its largest and
        // anywhere the tolerance puts it
        let e = m.hole_offset_nm;
        for &k in ports {
            let f = &jn.region.faces[k];
            let (nx, ny) = f.normal;
            let (tx, ty) = (-ny, nx);
            let p = |s: i64| {
                (
                    v.0 + (f.d0 * nx + s * tx) * PITCH_NM,
                    v.1 + (f.d0 * ny + s * ty) * PITCH_NM,
                )
            };
            let pts = [
                p(f.u0),
                p(f.u0 + 1),
                (v.0 - e, v.1 - e),
                (v.0 + e, v.1 - e),
                (v.0 + e, v.1 + e),
                (v.0 - e, v.1 + e),
            ];
            let hull = flow::convex_hull(&pts);
            assert!(
                hull_clear_of_holes(&hull, &[(c, hole_clear(300_000, &m))]),
                "face {k}"
            );
        }
    }

    /// A port whose rays would leave copper is no port: a pad of the net
    /// starting 12.5 µm beyond the via's 0.6 mm pad borders the junction
    /// region, but every ray from its cells to the hole crosses the gap.
    #[test]
    fn a_port_whose_rays_leave_copper_is_not_joined() {
        let v = (6_000_000, 3_000_000);
        let b = board(vec![part(
            "J1",
            vec![pad(
                "1",
                "VDD",
                v.0 + 312_500,
                v.1 - 500_000,
                v.0 + 1_312_500,
                v.1 + 500_000,
            )],
        )]);
        let routed = Routed {
            vias: vec![Via {
                net: "VDD".into(),
                at: v,
            }],
            ..Routed::default()
        };
        let src = &b.parts[0].pads[0];
        let nc = copper(&b, &routed, "VDD", &[src], &model()).unwrap();
        let u = &nc.vias[0];
        let jn = &nc.junctions[u.junction];
        let f_cu = nc.layers.iter().position(|l| l.name == "F.Cu").unwrap();
        let cells: BTreeSet<Cell> = nc.layers[f_cu].cells.iter().copied().collect();
        let centre = (
            (v.0 - nc.origin.0) / PITCH_NM,
            (v.1 - nc.origin.1) / PITCH_NM,
        );
        let candidates = jn
            .region
            .faces
            .iter()
            .filter(|f| cells.contains(&(centre.0 + f.outside.0, centre.1 + f.outside.1)))
            .count();
        let ports = u
            .joins
            .iter()
            .find(|(l, _)| *l == f_cu)
            .map_or(0, |(_, p)| p.len());
        assert!(candidates > 0);
        assert_eq!(
            ports, 0,
            "{ports} of {candidates} faces beside copper joined"
        );
    }

    /// The drop is the worst supply pin plus the worst return pin, times the
    /// load, rounded up; a refused pin leaves none.
    #[test]
    fn the_drop_is_the_worst_pair_times_the_load() {
        let b = |pin: &str, r| PinResult::Bounded {
            pin: pin.into(),
            r_bound_microohms: r,
        };
        let pins = [b("1", 30_000), b("2", 52_055)];
        let rets = [b("3", 47_181), b("4", 33_000)];
        // (52 055 + 47 181) µΩ × 659 mA = 65 396 524 nV: 65 397 µV
        assert_eq!(drop_bound(&pins, &rets, 659, None), Some(65_397));
        let refused = [PinResult::Refused {
            pin: "5".into(),
            kind: "GroundReturnUnread",
            message: String::new(),
        }];
        assert_eq!(drop_bound(&pins, &refused, 659, None), None);
        assert_eq!(drop_bound(&pins, &[], 659, None), None);
        // `AET-WO-4411` (ruled 1 (a')): a module's 500 mA of the 659 at the
        // lesser bound each side; a side with no bound of its own at the
        // load's: (52055 + 47181) x 159 + (40000 + 47181) x 500 nV,
        // 59,369,024, rounded up to 59,370 uV.
        let m = |supply, ret| Shared {
            reference: "U30".into(),
            milliamps: 500,
            supply_bound_microohms: supply,
            return_bound_microohms: ret,
        };
        assert_eq!(
            drop_bound(&pins, &rets, 659, Some(&m(Some(40_000), None))),
            Some(59_370)
        );
        // an own bound above the load's charges the load's, never more
        assert_eq!(
            drop_bound(&pins, &rets, 659, Some(&m(Some(90_000), Some(90_000)))),
            drop_bound(&pins, &rets, 659, None)
        );
        assert_eq!(drop_bound(&pins, &rets, 499, Some(&m(None, None))), None);
        assert_eq!(drop_bound(&pins, &refused, 659, Some(&m(None, None))), None);
        // the note at more than two thirds of the limit, not at it
        assert!(pitch_note(Some(110_001), 165).is_some());
        assert!(pitch_note(Some(110_000), 165).is_none());
        assert!(pitch_note(None, 165).is_none());
    }

    // ---- `AET-WO-4415a`: the fan-out cap's walk ([`Exits`], [`unmet`]) ----

    const MM: i64 = 1_000_000;

    fn track(net: &str, layer: Layer, a: (i64, i64), b: (i64, i64)) -> Segment {
        Segment {
            net: net.into(),
            layer,
            start: a,
            end: b,
            width_nm: 250_000,
        }
    }

    fn via_of(net: &str, at: (i64, i64)) -> Via {
        Via {
            net: net.into(),
            at,
        }
    }

    /// U1's pad 1 on `N` at (1, 1) mm, 0.3 x 1.4 mm; C1's pad 1 on `N` at
    /// (4, 1) mm, 1 x 1 mm; a through-hole pad J1.1 on `N` at (9, 5) mm.
    fn fan_board() -> Board {
        let th = Pad {
            drill_nm: Some(800_000),
            ..pad("1", "N", 8_500_000, 4_500_000, 9_500_000, 5_500_000)
        };
        board(vec![
            part(
                "U1",
                vec![pad("1", "N", 850_000, 300_000, 1_150_000, 1_700_000)],
            ),
            part(
                "C1",
                vec![pad("1", "N", 3_500_000, 500_000, 4_500_000, 1_500_000)],
            ),
            part("J1", vec![th]),
        ])
    }

    fn exit(routed: &Routed, reference: &str) -> Option<i64> {
        let b = fan_board();
        let e = Exits::of(&b, routed, "N");
        let p = b.parts.iter().find(|p| p.reference == reference).unwrap();
        e.exit_nm(&p.pads[0])
    }

    #[test]
    fn a_pad_s_exit_is_its_track_to_the_nearest_via_of_its_net() {
        // 2 mm then 1.5 mm diagonal-free to a via; a farther via 5 mm on
        let routed = Routed {
            segments: vec![
                track("N", Layer::F, (MM, MM), (MM, 3 * MM)),
                track("N", Layer::F, (MM, 3 * MM), (2_500_000, 3 * MM)),
                track("N", Layer::F, (2_500_000, 3 * MM), (7_500_000, 3 * MM)),
                // another net's via at the first corner is not this net's
                track("M", Layer::F, (MM, 3 * MM), (MM, 4 * MM)),
            ],
            vias: vec![
                via_of("N", (2_500_000, 3 * MM)),
                via_of("N", (7_500_000, 3 * MM)),
                via_of("M", (MM, 3 * MM)),
            ],
            ..Routed::default()
        };
        assert_eq!(exit(&routed, "U1"), Some(3_500_000));
        // no via of the net: none
        let none = Routed {
            vias: vec![via_of("M", (2_500_000, 3 * MM))],
            ..routed.clone()
        };
        assert_eq!(exit(&none, "U1"), None);
        // a via of the net on a stub the pad's copper never joins: none
        let stub = Routed {
            segments: [
                none.segments.clone(),
                vec![track("N", Layer::F, (5 * MM, 5 * MM), (6 * MM, 5 * MM))],
            ]
            .concat(),
            vias: vec![via_of("N", (6 * MM, 5 * MM))],
            ..Routed::default()
        };
        assert_eq!(exit(&stub, "U1"), None);
        // a thermal array's via of the net is a via; another net's is not
        let array = |net: &str| crate::route::Array {
            reference: "U9".into(),
            pad: "EP".into(),
            net: net.into(),
            via_nm: 600_000,
            drill_nm: 300_000,
            at: vec![(2_500_000, 3 * MM)],
        };
        let arrayed = |net: &str| Routed {
            arrays: vec![array(net)],
            ..none.clone()
        };
        assert_eq!(exit(&arrayed("N"), "U1"), Some(3_500_000));
        assert_eq!(exit(&arrayed("M"), "U1"), None);
    }

    #[test]
    fn a_diagonal_counts_its_length_and_b_cu_is_not_walked() {
        // 2 mm, then a 3-4-5 diagonal to the via; a shorter B.Cu run from
        // the corner to another via is not this pad's (no via at the corner)
        let routed = Routed {
            segments: vec![
                track("N", Layer::F, (MM, MM), (MM, 3 * MM)),
                track("N", Layer::F, (MM, 3 * MM), (4 * MM, 7 * MM)),
                track("N", Layer::B, (MM, 3 * MM), (MM, 4 * MM)),
            ],
            vias: vec![via_of("N", (4 * MM, 7 * MM)), via_of("N", (MM, 4 * MM))],
            ..Routed::default()
        };
        assert_eq!(exit(&routed, "U1"), Some(7_000_000));
    }

    #[test]
    fn another_pad_of_the_net_carries_the_walk_and_a_through_hole_pad_is_the_plane() {
        // U1 to C1's pad edge, C1's far edge onward to J1, the through-hole pad
        let routed = Routed {
            segments: vec![
                track("N", Layer::F, (MM, MM), (3_600_000, MM)),
                track("N", Layer::F, (4_400_000, MM), (9 * MM, 5 * MM)),
            ],
            ..Routed::default()
        };
        let diag = (4_600_000f64).hypot(4_000_000.0);
        assert_eq!(
            exit(&routed, "U1"),
            Some((2_600_000.0 + diag).ceil() as i64)
        );
        // a through-hole pad and a pad holding a via are their own plane
        assert_eq!(exit(&routed, "J1"), Some(0));
        let in_pad = Routed {
            vias: vec![via_of("N", (MM, MM))],
            ..Routed::default()
        };
        assert_eq!(exit(&in_pad, "U1"), Some(0));
    }

    #[test]
    fn an_exit_at_the_cap_meets_it_and_one_nanometre_over_is_named() {
        let routed = Routed {
            segments: vec![track("N", Layer::F, (MM, MM), (MM, 3 * MM))],
            vias: vec![via_of("N", (MM, 3 * MM))],
            ..Routed::default()
        };
        let b = fan_board();
        let exits: BTreeMap<&str, Exits> = [("N", Exits::of(&b, &routed, "N"))].into();
        let covered = [
            ("U1", &b.parts[0].pads[0], "N"),
            ("C1", &b.parts[1].pads[0], "N"),
        ];
        // U1 exits over 2 mm; C1 reaches no via
        assert_eq!(
            unmet(&covered, &exits, 2_000_000),
            vec!["C1.1 reaches no `N` via on the net's own copper".to_owned()]
        );
        assert_eq!(
            unmet(&covered, &exits, 1_999_999),
            vec![
                "U1.1 exits to its `N` plane over 2 mm".to_owned(),
                "C1.1 reaches no `N` via on the net's own copper".to_owned()
            ]
        );
    }
}
