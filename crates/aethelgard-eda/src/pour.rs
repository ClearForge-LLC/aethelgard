//! The copper a buck's thermal pad joins, measured on the drawn board
//! (`AET-WO-4300k` (a), ruled (ii-a)): a **lower bound** per layer, computed
//! from the board as read, never from the emitter's choices or a declared
//! number.
//!
//! On each layer the pad's heat can reach (the outer layers' thermal pours
//! and every `GND` plane), the board is cut into [`CELL_NM`] cells. A cell
//! counts only when it is wholly clear of:
//! - every other net's copper on that layer (a pad's box, a track's
//!   capsule, a via's disk; on an inner plane, every through hole of another
//!   net) grown by the board's clearance;
//! - every `GND` pad the fill meets by a thermal relief (all but the bucks'
//!   own, joined solid), grown by the relief's gap: its spokes are not
//!   counted;
//! - the board's edge, by [`crate::route::EDGE_NM`];
//! - each sense branch's pour keep-out (`AET-WO-4423` A3,
//!   [`crate::route::sense`]), which no fill enters;
//!
//! each grown further by half the fill's minimum width
//! ([`crate::route::MIN_THICKNESS_NM`]), so a neck the fill would drop is
//! never crossed. Only the cells connected to the pad count: on `F.Cu` from
//! the pad itself, elsewhere from its thermal vias. A pour two pads share is
//! split by the nearer pad's centre, and a cell as near to both counts for
//! neither, so no copper counts twice (ruled (a)). Every choice errs low.

use std::collections::BTreeMap;

use crate::pcb::Rect;
use crate::route::{self, Board, Routed};

/// The raster's cell, nm.
pub const CELL_NM: i64 = 50_000;

/// One buck's measured copper: each joined layer's area, mm², and the
/// least, which the junction screen reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Joined {
    pub reference: String,
    pub layers: Vec<(String, u64)>,
    pub min_mm2: u64,
}

/// A grown obstacle: a rectangle, a capsule, or a disk.
enum Shape {
    Rect(Rect),
    Capsule((i64, i64), (i64, i64), i64),
    Disk((i64, i64), i64),
}

/// The distance from `p` to segment `ab`, nm, in floating point: board
/// coordinates are under 2^31 nm, so it is good to far under 1 nm, and a
/// capsule grown by 1 nm more ([`Shape::covers`]) errs only toward blocking.
fn segment_distance(p: (i64, i64), a: (i64, i64), b: (i64, i64)) -> f64 {
    let f = f64_of;
    let (dx, dy) = (f(b.0 - a.0), f(b.1 - a.1));
    let len = dx * dx + dy * dy;
    let t = if len == 0.0 {
        0.0
    } else {
        ((f(p.0 - a.0) * dx + f(p.1 - a.1) * dy) / len).clamp(0.0, 1.0)
    };
    let (ex, ey) = (f(p.0 - a.0) - t * dx, f(p.1 - a.1) - t * dy);
    (ex * ex + ey * ey).sqrt()
}

impl Shape {
    fn bounds(&self) -> Rect {
        match *self {
            Shape::Rect(r) => r,
            Shape::Capsule(a, b, r) => Rect {
                x0: a.0.min(b.0) - r,
                y0: a.1.min(b.1) - r,
                x1: a.0.max(b.0) + r,
                y1: a.1.max(b.1) + r,
            },
            Shape::Disk(c, r) => Rect {
                x0: c.0 - r,
                y0: c.1 - r,
                x1: c.0 + r,
                y1: c.1 + r,
            },
        }
    }

    fn covers(&self, p: (i64, i64)) -> bool {
        match *self {
            Shape::Rect(r) => p.0 >= r.x0 && p.0 <= r.x1 && p.1 >= r.y0 && p.1 <= r.y1,
            #[allow(clippy::cast_precision_loss)]
            Shape::Capsule(a, b, r) => segment_distance(p, a, b) <= r as f64 + 1.0,
            Shape::Disk(c, r) => {
                let (dx, dy) = (i128::from(p.0 - c.0), i128::from(p.1 - c.1));
                dx * dx + dy * dy <= i128::from(r) * i128::from(r)
            }
        }
    }
}

/// The free cells of one layer, as a grid over the outline.
struct Grid {
    x0: i64,
    y0: i64,
    w: usize,
    h: usize,
    free: Vec<bool>,
}

impl Grid {
    fn centre(&self, i: usize, j: usize) -> (i64, i64) {
        (
            self.x0 + CELL_NM * i64::try_from(i).unwrap_or(0) + CELL_NM / 2,
            self.y0 + CELL_NM * i64::try_from(j).unwrap_or(0) + CELL_NM / 2,
        )
    }

    fn cell(&self, p: (i64, i64)) -> Option<(usize, usize)> {
        let i = usize::try_from((p.0 - self.x0).div_euclid(CELL_NM)).ok()?;
        let j = usize::try_from((p.1 - self.y0).div_euclid(CELL_NM)).ok()?;
        (i < self.w && j < self.h).then_some((i, j))
    }

    fn block(&mut self, s: &Shape) {
        for c in self.covered(s) {
            self.free[c] = false;
        }
    }

    /// The cells whose centre `s` covers.
    fn covered(&self, s: &Shape) -> Vec<usize> {
        let mut out = Vec::new();
        let b = s.bounds();
        let (Some((i0, j0)), Some((i1, j1))) = (
            self.cell((b.x0.max(self.x0), b.y0.max(self.y0))),
            self.cell((
                b.x1.min(self.x0 + CELL_NM * i64::try_from(self.w).unwrap_or(0) - 1),
                b.y1.min(self.y0 + CELL_NM * i64::try_from(self.h).unwrap_or(0) - 1),
            )),
        ) else {
            return out;
        };
        for j in j0..=j1 {
            for i in i0..=i1 {
                if s.covers(self.centre(i, j)) {
                    out.push(j * self.w + i);
                }
            }
        }
        out
    }
}

/// Whether `p` is nearer `mine` than every one of `others`, strictly: a
/// cell equally near two pads counts for neither (the nearer-pad split).
fn nearest(p: (i64, i64), mine: (i64, i64), others: &[(i64, i64)]) -> bool {
    let d = |q: (i64, i64)| {
        let (dx, dy) = (i128::from(p.0 - q.0), i128::from(p.1 - q.1));
        dx * dx + dy * dy
    };
    others.iter().all(|&q| d(q) > d(mine))
}

/// The cells of `layer` a fill of `fill_net` may hold, each clear of every
/// obstacle the module's doc names grown by `extra` more (half the fill's
/// minimum width for the flood's `core`, none for `full`).
///
/// Another `F.Cu` pour's zone is not drawn here as foreign copper, though
/// the finder runs on every `F.Cu` pour (`AET-WO-4433` (3)). That holds
/// because a stack pours only `GND` (`Stack::of`'s outer-layer pour) and,
/// on a split ground, `GND` and the power ground (`stack::beside_gnd`),
/// whose zones `route::read` holds to the split's regions exactly, and
/// those lie apart by the clearance on every layer. A stack that pours two
/// nets over one area would need that zone drawn here first (`#579`'s
/// review, N1).
fn raster(
    board: &Board,
    routed: &Routed,
    keep_outs: &[(route::sense::Branch, route::Layer, Vec<Rect>)],
    layer: &str,
    fill_net: &str,
    extra: i64,
) -> Grid {
    let stack = &board.stack;
    let half_diagonal = CELL_NM * 3 / 4;
    let o = board.outline;
    let w = usize::try_from((o.x1 - o.x0) / CELL_NM).unwrap_or(0);
    let h = usize::try_from((o.y1 - o.y0) / CELL_NM).unwrap_or(0);
    let outer = layer == "F.Cu" || layer == "B.Cu";
    // the fill's own region (`AET-WO-4415` f), the outline until a
    // region is drawn; a pour the emitter adds at write is the outline
    let region = routed.region_of(fill_net, layer, o);

    // KiCad's fill keeps 0.2025 mm at a 0.2 mm clearance (measured,
    // `supply::FILL_CLEARANCE_NM`): the larger, so no counted cell's
    // corner sits nearer foreign copper than the fill's (the power
    // review's F9).
    let margin = stack.clearance_nm.max(crate::supply::FILL_CLEARANCE_NM) + extra + half_diagonal;
    let edge = route::EDGE_NM + extra + half_diagonal;
    let mut g = Grid {
        x0: o.x0,
        y0: o.y0,
        w,
        h,
        free: vec![true; w * h],
    };
    for j in 0..h {
        for i in 0..w {
            let c = g.centre(i, j);
            let square = Rect {
                x0: c.0 - edge,
                y0: c.1 - edge,
                x1: c.0 + edge,
                y1: c.1 + edge,
            };
            if !route::covers(&region, square) {
                g.free[j * w + i] = false;
            }
        }
    }
    for (_, l, boxes) in keep_outs {
        if l.name() == layer {
            for &r in boxes {
                g.block(&Shape::Rect(r.grow(extra + half_diagonal)));
            }
        }
    }
    for part in &board.parts {
        for k in &part.keepouts {
            if k.layer.name() == layer {
                g.block(&Shape::Rect(k.rect.grow(extra + half_diagonal)));
            }
        }
        for p in &part.pads {
            let on_layer = p.drill_nm.is_some() || layer == "F.Cu";
            if !on_layer {
                continue;
            }
            let own = p.net.as_deref() == Some(fill_net);
            // Read from the board: a pad the file joins solid.
            let solid = p.join == Some(crate::stack::Join::Solid);
            if own && solid {
                continue;
            }
            if own {
                // A relief: its gap and spokes are not counted.
                g.block(&Shape::Rect(
                    p.rect.grow(route::THERMAL_GAP_NM + extra + half_diagonal),
                ));
            } else if outer || p.drill_nm.is_some() {
                g.block(&Shape::Rect(p.rect.grow(margin)));
            }
        }
    }
    if outer {
        for s in &routed.segments {
            if s.layer.name() == layer && s.net != fill_net {
                let r = s.width_nm / 2 + margin;
                g.block(&Shape::Capsule(s.start, s.end, r));
            }
        }
    }
    for v in &routed.vias {
        if v.net != fill_net {
            g.block(&Shape::Disk(v.at, stack.rule(&v.net).via_nm / 2 + margin));
        }
    }
    for a in &routed.arrays {
        if a.net != fill_net {
            for &at in &a.at {
                g.block(&Shape::Disk(at, a.via_nm / 2 + margin));
            }
        }
    }
    g
}

/// A thermal pad as found on the board: its centre, its net, its rectangle.
type Found = ((i64, i64), String, Rect);

/// Each declared buck's joined copper on `board` as `routed` read it.
/// `pads` are the bucks' thermal pads, `(reference, pad number)`; a layer
/// joins when it is an outer layer the stack pours or a plane of the pad's
/// net. Returns one entry per pad, in `pads`' order.
pub fn joined(board: &Board, routed: &Routed, pads: &[(String, String)]) -> Vec<Joined> {
    let stack = &board.stack;
    let neck = route::MIN_THICKNESS_NM / 2;
    // Each pad: its centre, its net and its rectangle.
    let found: Vec<Option<Found>> = pads
        .iter()
        .map(|(reference, number)| {
            board
                .parts
                .iter()
                .filter(|p| &p.reference == reference)
                .flat_map(|p| p.pads.iter())
                .find(|p| &p.number == number)
                .and_then(|p| {
                    let net = p.net.clone()?;
                    Some((p.rect.centre(), net, p.rect))
                })
        })
        .collect();
    let mut layers: Vec<(String, String)> = stack.pours.clone();
    layers.extend(stack.planes.iter().cloned());
    let o = board.outline;
    let w = usize::try_from((o.x1 - o.x0) / CELL_NM).unwrap_or(0);
    let h = usize::try_from((o.y1 - o.y0) / CELL_NM).unwrap_or(0);
    // The fill's minimum width as an opening: the flood runs on the cells
    // clear by half of it more (`core`), and the component it reaches is
    // grown back by `DILATE` cells, under that half, inside the cells clear
    // of every obstacle (`full`). A neck narrower than the width is never
    // crossed, and no band the fill keeps is counted twice.
    const DILATE: usize = 2;
    let mut areas: BTreeMap<usize, Vec<(String, u64)>> = BTreeMap::new();
    // `AET-WO-4423` A3: each sense branch's pour keep-out, no fill's copper
    let keep_outs = route::sense::rects(board, routed);
    for (layer, fill_net) in &layers {
        let raster = |extra: i64| raster(board, routed, &keep_outs, layer, fill_net, extra);
        let core = raster(neck);
        let full = raster(0);
        // Each pad's component, seeded at the pad (F.Cu) or its thermal vias.
        for (k, f) in found.iter().enumerate() {
            let Some((centre, net, rect)) = f else {
                continue;
            };
            if net != fill_net {
                continue;
            }
            let mut seeds: Vec<(i64, i64)> = Vec::new();
            if layer == "F.Cu" {
                seeds.push(*centre);
                seeds.extend([(rect.x0, rect.y0), (rect.x1, rect.y1)]);
            }
            for a in routed
                .arrays
                .iter()
                .filter(|a| a.reference == pads[k].0 && a.pad == pads[k].1)
            {
                seeds.extend(a.at.iter().copied());
            }
            let mut seen = vec![false; w * h];
            let mut todo: Vec<usize> = seeds
                .iter()
                .filter_map(|&s| core.cell(s))
                .map(|(i, j)| j * w + i)
                .filter(|&c| core.free[c])
                .collect();
            for &c in &todo {
                seen[c] = true;
            }
            while let Some(c) = todo.pop() {
                let (i, j) = (c % w, c / w);
                let mut push = |n: usize| {
                    if core.free[n] && !seen[n] {
                        seen[n] = true;
                        todo.push(n);
                    }
                };
                if i > 0 {
                    push(c - 1);
                }
                if i + 1 < w {
                    push(c + 1);
                }
                if j > 0 {
                    push(c - w);
                }
                if j + 1 < h {
                    push(c + w);
                }
            }
            // Grown back inside `full`, each cell once.
            let mut counted = vec![false; w * h];
            let reach = i64::try_from(DILATE).unwrap_or(0);
            for c in (0..w * h).filter(|&c| seen[c]) {
                let (i, j) = (c % w, c / w);
                for dj in -reach..=reach {
                    for di in -reach..=reach {
                        if di * di + dj * dj > reach * reach {
                            continue;
                        }
                        let (Ok(ni), Ok(nj)) = (
                            usize::try_from(i64::try_from(i).unwrap_or(0) + di),
                            usize::try_from(i64::try_from(j).unwrap_or(0) + dj),
                        ) else {
                            continue;
                        };
                        if ni < w && nj < h && full.free[nj * w + ni] {
                            counted[nj * w + ni] = true;
                        }
                    }
                }
            }
            let mut count: u64 = 0;
            let others: Vec<(i64, i64)> = found
                .iter()
                .enumerate()
                .filter(|(m, _)| *m != k)
                .filter_map(|(_, o)| o.as_ref().map(|x| x.0))
                .collect();
            for c in (0..w * h).filter(|&c| counted[c]) {
                if nearest(full.centre(c % w, c / w), *centre, &others) {
                    count += 1;
                }
            }
            // cells × (0.05 mm)² = mm² / 400, rounded down.
            areas
                .entry(k)
                .or_default()
                .push((layer.clone(), count / 400));
        }
    }
    pads.iter()
        .enumerate()
        .map(|(k, (reference, _))| {
            let layers = areas.remove(&k).unwrap_or_default();
            let min_mm2 = layers.iter().map(|(_, a)| *a).min().unwrap_or(0);
            Joined {
                reference: reference.clone(),
                layers,
                min_mm2,
            }
        })
        .collect()
}

/// `AET-WO-4427` (a), ruled 2026-12-26T15:10Z: the stitch vias that join the
/// pieces of each `F.Cu` pour that a sense branch's pour keep-out strands to
/// that pour net's plane, one through via in each, found on the board as
/// read (every `F.Cu` pour since `AET-WO-4433` (3)).
///
/// A piece is a component of the pour's `core` cells (clear by half the
/// fill's minimum width more, as [`joined`] floods) that lies in a joined
/// component of the same pour drawn without the keep-outs (the keep-out
/// strands it) and that no copper of the pour's net on `F.Cu` reaches: no pad of that net, no track, no via, no
/// thermal array. Only a drilled pad or an SMD pad joined solid reaches it
/// (`AET-WO-4432` (a)); an SMD pad the fill meets by relief, written `1` or
/// with none written (the zone's own connection), reaches none, though
/// KiCad's fill joins the pad: a relief joins along its spokes only, and a
/// pad that joins nothing else of its net keeps no piece (measured,
/// `AET-WO-4433` P2, ruled (a) 2026-12-29T15:55Z). That errs toward
/// stranded: a needless stitch or note, never a missing one. Every other
/// choice errs toward joined, so a piece the engine cannot see as stranded
/// gets no via: fewer stitches, never a wrong one. Every `F.Cu` pour is
/// stitched so, each to its own net's plane (`AET-WO-4433` (3)).
/// In each stranded piece, the via is put at the first of the router's grid
/// points ([`route::PITCH_NM`]), in (y, x) order, that lies at least the
/// via's radius inside it (depth is counted out to the radius only, so every
/// point deep enough ties), clear of every other net's copper and every hole
/// on every layer, of every courtyard and every inner keep-out, of every
/// sense keep-out as the judge tests it ([`route::sense::stands_in`]), and
/// inside the plane's region; and that the judges themselves accept with
/// the stitches before it ([`route::check`], [`route::connectivity`]). A
/// point they refuse gives way to the next; a piece with no point left gets
/// none. `vias` are the board's vias not counted as joined (the stitches
/// themselves, when the board as read is judged): they join nothing here.
///
/// The via's `F.Cu` join is not credited here: only KiCad's fill, as
/// measured, does that. A board with no sense keep-out on `F.Cu`, no `F.Cu`
/// pour, or no plane of its net gets none, so every such board is as
/// before.
pub fn stitches(board: &Board, routed: &Routed, vias: &[(i64, i64)]) -> Vec<route::Via> {
    stitching(board, routed, vias).vias
}

/// The judges' calls the finder may make on one `F.Cu` pour of a board (the
/// bound, like `MAX_ITEMS` placements, is each pour's, `AET-WO-4433`): each is a whole-board
/// [`route::check`] and [`route::connectivity`], so they are counted apart
/// from the placements tried.
pub const MAX_JUDGED: usize = 64;

/// What [`stitches`] made of a board: the stitches and each stranded piece
/// left without one (a work bound reached is one's reason). `emit`
/// reports each piece left (`AET-WO-4427` (a), the independent review's B1;
/// `AET-WO-4430` (1): every one, whatever stopped it).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stitching {
    pub vias: Vec<route::Via>,
    pub left: Vec<Left>,
}

/// A stranded piece the finder left without a stitch: where it starts (nm),
/// its area (µm²), and why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Left {
    pub at: (i64, i64),
    pub um2: u64,
    pub why: Why,
}

/// Why a stranded piece has no stitch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// No point in it is deep enough for the via, inside the plane, and
    /// clear of other vias, tracks, plated holes, courtyards and keep-outs
    /// (what `fits` tests; `AET-WO-4432` (5)).
    NoFit,
    /// The judges refused every point in it that fits.
    Refused,
    /// A work bound stopped the finder in it; `refused`, after the judges
    /// had refused a point in it.
    Capped { refused: bool },
    /// The pour's net has no plane, so no via can join it to one
    /// (`AET-WO-4432` (3)).
    NoPlane,
}

/// [`stitches`], with what it left undone.
pub fn stitching(board: &Board, routed: &Routed, vias: &[(i64, i64)]) -> Stitching {
    stitching_within(board, routed, vias, route::MAX_ITEMS, MAX_JUDGED)
}

/// Whether a board on `stack` can carry a stitch at all: it has sense
/// branches, whose keep-outs are what strand a piece, and an `F.Cu` pour
/// (the finder puts none otherwise). The writer reads its board back to
/// find the stitches only then, and `emit` takes its notes only then
/// (AET-WO-4427, ruled 2026-12-28T16:20Z: the finder runs once per board).
/// A board it admits whose pour's net has no plane is not passed over: the
/// finder reports each piece the keep-outs strand there ([`Why::NoPlane`],
/// `AET-WO-4432` (3)), so the two agree.
pub fn may_stitch(stack: &crate::stack::Stack) -> bool {
    !stack.senses.is_empty() && f_cu_pours(stack).next().is_some()
}

/// `emit`'s notes on the stitching of the board it wrote, `text` (the
/// independent review's B1 and `MAX_ITEMS`, ruled 2026-12-27T13:00Z;
/// `AET-WO-4430` (1)): each stranded piece left without a stitch, by where
/// it starts, its area and why. A board with no sense branch, or none
/// left, has none. The board's stitches are read as the
/// judge reads them, so the finder runs on the board as it did when writing.
/// A board that does not read back is refused by the reader's own reason,
/// never passed with no notes (`AET-WO-4432` (3), as `AET-WO-4430` (2) for
/// the fan-out); `emit` refuses it as `EmitError::ReadBack`.
pub fn stitch_notes(
    text: &str,
    stack: &crate::stack::Stack,
) -> Result<Vec<String>, crate::extract::Refused> {
    if !may_stitch(stack) {
        return Ok(Vec::new());
    }
    let read = crate::extract::read(text, stack)?;
    let at: Vec<(i64, i64)> = read.stitches.iter().map(|v| v.at).collect();
    Ok(notes_of(&stitching(&read.board, &read.routed, &at)))
}

/// [`stitch_notes`]' text, one line per piece left.
fn notes_of(s: &Stitching) -> Vec<String> {
    let mm = |v: i64| format!("{}.{:03}", v / 1_000_000, (v % 1_000_000).abs() / 1000);
    s.left
        .iter()
        .map(|l| {
            let (kind, why) = match l.why {
                Why::NoFit => (
                    "StitchUnfit",
                    "no point in it is deep enough for the via, inside the plane, and clear of other vias, tracks, plated holes, courtyards and keep-outs".to_string(),
                ),
                Why::Refused => (
                    "StitchRefused",
                    "the judges refuse every point in it that fits".to_string(),
                ),
                Why::NoPlane => (
                    "StitchNoPlane",
                    "the pour's net has no plane for a via to join it to".to_string(),
                ),
                Why::Capped { refused } => (
                    "StitchCapped",
                    format!(
                        "the stitch finder reached its work bound ({} placements, {MAX_JUDGED} calls of the judges) in it{}",
                        route::MAX_ITEMS,
                        if refused {
                            ", after the judges refused a point in it"
                        } else {
                            ""
                        }
                    ),
                ),
            };
            format!(
                "{kind}: the F.Cu pour's piece from ({}, {}) mm, {}.{:06} mm2, gets no stitch: {why}",
                mm(l.at.0),
                mm(l.at.1),
                l.um2 / 1_000_000,
                l.um2 % 1_000_000
            )
        })
        .collect()
}

/// [`stitching`] within `trials` placements and `judged` calls of the judges.
#[allow(clippy::too_many_lines)]
fn stitching_within(
    board: &Board,
    routed: &Routed,
    vias: &[(i64, i64)],
    trials: usize,
    judged: usize,
) -> Stitching {
    let stack = &board.stack;
    // the board without the vias judged apart: they join nothing here, and
    // the keep-outs are the ones the board derives without them
    let mut kept = routed.clone();
    kept.vias.retain(|v| !vias.contains(&v.at));
    let routed = &kept;
    let keep_outs = route::sense::rects(board, routed);
    if !keep_outs.iter().any(|(_, l, _)| *l == route::Layer::F) {
        return Stitching::default();
    }
    // every `F.Cu` pour, in the stack's order, each on its own net's plane
    // (`AET-WO-4433` (3)): each sees the stitches put before it as the
    // board's vias, which the judges are given with its own
    let mut all = Stitching::default();
    for net in f_cu_pours(stack) {
        let mut seen = routed.clone();
        seen.vias.extend(all.vias.iter().cloned());
        seen.vias.sort();
        let one = stitching_of(board, &seen, &keep_outs, net, &all.vias, trials, judged);
        all.vias.extend(one.vias);
        all.left.extend(one.left);
    }
    all.vias.sort_unstable_by_key(|v| (v.at.1, v.at.0));
    all
}

/// The nets of the stack's `F.Cu` pours, in its order: the pours the finder
/// stitches, and the nets a stitch may be on (`AET-WO-4433` (3)).
pub fn f_cu_pours(stack: &crate::stack::Stack) -> impl Iterator<Item = &str> {
    stack
        .pours
        .iter()
        .filter(|(l, _)| l == "F.Cu")
        .map(|(_, n)| n.as_str())
}

/// [`stitching_within`] on one `F.Cu` pour, `net`: `routed` holds the
/// stitches of the pours before it, `earlier`, and the judges are given
/// those with this pour's.
fn stitching_of(
    board: &Board,
    routed: &Routed,
    keep_outs: &[(route::sense::Branch, route::Layer, Vec<Rect>)],
    net: &str,
    earlier: &[route::Via],
    trials: usize,
    judged: usize,
) -> Stitching {
    let stack = &board.stack;
    let net = net.to_string();
    // with no plane of the pour's net, no via can join a piece to one: each
    // stranded piece is reported as such (`AET-WO-4432` (3))
    let plane = stack
        .planes
        .iter()
        .find(|(_, n)| *n == net)
        .map(|(l, _)| l.clone());
    let o = board.outline;
    let core = raster(
        board,
        routed,
        keep_outs,
        "F.Cu",
        &net,
        route::MIN_THICKNESS_NM / 2,
    );
    let full = raster(board, routed, keep_outs, "F.Cu", &net, 0);
    let (w, h) = (core.w, core.h);
    let (label, pieces) = components(&core);
    // the copper of `net` on F.Cu, each grown by a cell more: erring joined.
    // A pad counts only if KiCad's fill joins it to the piece (`AET-WO-4432`
    // (a)): a drilled pad, or an SMD pad joined solid. An SMD pad written
    // `zone_connect 0` is a small passive's, which the emitter writes so
    // (`pcb::join`, `AET-WO-4300k`) and the fill never touches (measured on
    // Sentinel-03: every such pad is `touch no`). An SMD relief (`1`, or none
    // written) counts for none either (`AET-WO-4433`, ruled (a)): KiCad's
    // fill joins the pad, but along its spokes only, and a pad that joins
    // nothing else of its net keeps no piece (P2 on Sentinel-03: C95.2 and
    // C2.2 both `touch yes`, and both their islands stay).
    let reach = CELL_NM + CELL_NM * 3 / 4 + route::MIN_THICKNESS_NM / 2;
    let mut joins: Vec<Shape> = Vec::new();
    for p in board.parts.iter().flat_map(|p| &p.pads) {
        let fill_joins = p.drill_nm.is_some() || p.join == Some(crate::stack::Join::Solid);
        if fill_joins && p.net.as_deref() == Some(net.as_str()) {
            joins.push(Shape::Rect(p.rect.grow(route::THERMAL_GAP_NM + reach)));
        }
    }
    for s in routed
        .segments
        .iter()
        .filter(|s| s.net == net && s.layer == route::Layer::F)
    {
        joins.push(Shape::Capsule(s.start, s.end, s.width_nm / 2 + reach));
    }
    for v in routed.vias.iter().filter(|v| v.net == net) {
        joins.push(Shape::Disk(v.at, stack.rule(&v.net).via_nm / 2 + reach));
    }
    for a in routed.arrays.iter().filter(|a| a.net == net) {
        joins.extend(a.at.iter().map(|&at| Shape::Disk(at, a.via_nm / 2 + reach)));
    }
    let joined_of = |g: &Grid, label: &[usize], count: usize| {
        let mut joined = vec![false; count];
        for shape in &joins {
            for c in g.covered(shape) {
                if label[c] != usize::MAX {
                    joined[label[c]] = true;
                }
            }
        }
        joined
    };
    let joined = joined_of(&core, &label, pieces.len());
    // the same pour drawn without the keep-outs: a piece is the keep-out's
    // to stitch only if a joined component of that pour holds it
    let open = raster(
        board,
        routed,
        &[],
        "F.Cu",
        &net,
        route::MIN_THICKNESS_NM / 2,
    );
    let (open_label, open_pieces) = components(&open);
    let open_joined = joined_of(&open, &open_label, open_pieces.len());
    let rule = stack.rule(&net);
    let r = rule.via_nm / 2;
    let c = stack.clearance_nm;
    let plane_region = plane.as_ref().map(|p| routed.region_of(&net, p, o));
    let via = |at: (i64, i64)| route::Via {
        net: net.clone(),
        at,
    };
    // the judges on the board with `out`: every point the finder puts must
    // be one they accept, since the judge derives the stitches by this very
    // finder and refuses any other. `fits` measures round, on `F.Cu`'s
    // raster; the judges see what it doesn't (a part's keep-out on an outer
    // layer, another net's pad on `B.Cu`, a plane the via's hole cuts, such as
    // `In2.Cu`'s `VDD_3V3` around a ground stitch).
    let accepted = |out: &[(i64, i64)]| {
        let mine: Vec<route::Via> = out.iter().map(|&q| via(q)).collect();
        let mut one = routed.clone();
        one.vias.extend(mine.iter().cloned());
        one.vias.sort();
        let given: Vec<route::Via> = earlier.iter().cloned().chain(mine).collect();
        route::check(board, &one).is_ok()
            && route::connectivity_given(board, &one, Some(&given)).is_ok()
    };
    // Two passes. The first puts each piece's first fitting point; when the
    // judges accept that set whole, it stands, since judging each in turn
    // would put the same: a judge that accepts a set of stitches accepts
    // every subset of it that is not empty, and each set the second pass
    // judges holds the point it tries, so each stitch would be accepted
    // with those before it. (Empty, a plane with no other via would be
    // refused as reaching none.) Why removing a stitch from a set that
    // keeps one cannot make either judge refuse:
    // - `route::check` judges each item alone (its keep-outs, the edge) and
    //   each pair of items (clearance): a subset has fewer of both;
    // - `connectivity`: a stitch is a hole only in other nets' planes, so
    //   removing it only adds fill there, and a flood that reached every
    //   via and pad still does; on its own plane it is a seed, not a cut,
    //   so the fill is the same and has one fewer via to reach; a stitch
    //   joins no track, so no other item's join runs through it; and the
    //   stitch rules are each stitch's own (its net, its keep-out square,
    //   being given).
    // Otherwise the second pass judges each point with those before it and
    // gives a refused one way to the next.
    let mut mine = vec![false; w * h];
    let mut set: Vec<usize> = Vec::new();
    let mut done = Stitching::default();
    for judging in [false, true] {
        let mut out: Vec<(i64, i64)> = Vec::new();
        let mut left: Vec<Left> = Vec::new();
        // The finder's work is held to `check`'s own order: at most
        // `MAX_ITEMS` placements tried, each against every item, on one
        // board, and `MAX_JUDGED` calls of the judges. A piece a bound cuts
        // short gets no stitch: fewer stitches, never a wrong one (and the
        // judge, deriving fewer, refuses the board's extra); its note says so.
        let mut trials = trials;
        let mut judged = judged;
        // a piece left, by its first cell and its raster's area
        let left_of = |cells: &[usize], why| Left {
            at: core.centre(cells[0] % w, cells[0] / w),
            um2: u64::try_from(CELL_NM / 1000 * (CELL_NM / 1000)).unwrap_or(0)
                * u64::try_from(cells.len()).unwrap_or(0),
            why,
        };
        for (k, cells) in pieces.iter().enumerate() {
            let stranded_by_keep_out = cells
                .iter()
                .any(|&c| open_label[c] != usize::MAX && open_joined[open_label[c]]);
            if joined[k] || !stranded_by_keep_out {
                continue;
            }
            let Some(plane_region) = &plane_region else {
                left.push(left_of(cells, Why::NoPlane));
                continue;
            };
            // the piece grown back inside `full`, as `joined` counts it
            for &c in &set {
                mine[c] = false;
            }
            set.clear();
            for &cell in cells {
                let (i, j) = (cell % w, cell / w);
                for (di, dj) in [(0i64, 0i64), (-1, 0), (1, 0), (0, -1), (0, 1)] {
                    let (Ok(ni), Ok(nj)) = (
                        usize::try_from(i64::try_from(i).unwrap_or(0) + di),
                        usize::try_from(i64::try_from(j).unwrap_or(0) + dj),
                    ) else {
                        continue;
                    };
                    if ni < w && nj < h && full.free[nj * w + ni] && !mine[nj * w + ni] {
                        mine[nj * w + ni] = true;
                        set.push(nj * w + ni);
                    }
                }
            }
            // each grid point inside the piece, by its clear radius (the
            // distance to the nearest cell outside it, counted out to the
            // via's radius only), then (y, x): the via must fit inside (the
            // piece already keeps the clearance to every other net's copper,
            // `full`'s margin)
            let (lo, hi) = (cells[0], cells[cells.len() - 1]);
            let (i0, i1) = cells
                .iter()
                .map(|c| c % w)
                .fold((usize::MAX, 0), |(a, b), i| (a.min(i), b.max(i)));
            let bbox = Rect {
                x0: core.centre(i0, lo / w).0,
                y0: core.centre(i0, lo / w).1,
                x1: core.centre(i1, hi / w).0,
                y1: core.centre(i1, hi / w).1,
            };
            let pitch = route::PITCH_NM;
            let first = |v: i64| -((-v).div_euclid(pitch)) * pitch;
            // the grid points in the piece's cells (a cell is narrower than the
            // pitch, so at most one per axis), within its box
            let mut points: Vec<(i64, (i64, i64))> = Vec::new();
            for &cell in &set {
                let (i, j) = (cell % w, cell / w);
                let (cx, cy) = core.centre(i, j);
                let (x, y) = (first(cx - CELL_NM / 2), first(cy - CELL_NM / 2));
                if (bbox.x0..=bbox.x1).contains(&x)
                    && (bbox.y0..=bbox.y1).contains(&y)
                    && core.cell((x, y)) == Some((i, j))
                {
                    points.push((-depth(&mine, w, h, &full, (x, y), r), (x, y)));
                }
            }
            points.sort_unstable_by_key(|&(d, (x, y))| (d, y, x));
            let fits = |p: (i64, i64)| {
                let clear = |q: (i64, i64), qr: i64| {
                    let (dx, dy) = (i128::from(p.0 - q.0), i128::from(p.1 - q.1));
                    let d = i128::from(r + qr + c);
                    dx * dx + dy * dy >= d * d
                };
                route::covers(
                    plane_region,
                    Rect::point(p.0, p.1).grow(r + c),
                ) && route::sense::stands_in(keep_outs, p, r).is_none()
                    && routed.vias.iter().all(|v| clear(v.at, stack.rule(&v.net).via_nm / 2))
                    && routed.arrays.iter().all(|a| a.at.iter().all(|&q| clear(q, a.via_nm / 2)))
                    && out.iter().all(|&q| clear(q, r))
                    // every track, its own net's too: a stitch touches no
                    // track, so it can join no sense branch
                    && routed.segments.iter().all(|s| {
                        segment_distance(p, s.start, s.end) >= f64_of(r + s.width_nm / 2 + c)
                    })
                    && board.parts.iter().all(|part| {
                        !route::in_courtyard(part, route::ring_interior(part), p, r)
                            && part.pads.iter().all(|q| {
                                q.drill_nm.is_none()
                                    || route::gap2(q.rect, Rect::point(p.0, p.1)) >= (r + c) * (r + c)
                            })
                            && part.inner_keepouts.iter().all(|k| !k.vias || !k.rect.overlaps(Rect::point(p.0, p.1).grow(r)))
                    })
            };
            // first in (y, x) order among the points deep enough; the first
            // too shallow ends the piece
            let mut turned_away = false;
            let mut cut = false;
            let mut placed = false;
            for &(d, p) in &points {
                if -d < r {
                    break;
                }
                if trials == 0 {
                    cut = true;
                    break;
                }
                trials -= 1;
                if !fits(p) {
                    continue;
                }
                if judging {
                    if judged == 0 {
                        cut = true;
                        break;
                    }
                    judged -= 1;
                    let mut with = out.clone();
                    with.push(p);
                    if !accepted(&with) {
                        turned_away = true;
                        continue;
                    }
                }
                out.push(p);
                placed = true;
                break;
            }
            if !placed {
                left.push(left_of(
                    cells,
                    if cut {
                        Why::Capped {
                            refused: turned_away,
                        }
                    } else if turned_away {
                        Why::Refused
                    } else {
                        Why::NoFit
                    },
                ));
            }
        }
        out.sort_unstable_by_key(|&(x, y)| (y, x));
        done = Stitching {
            vias: out.iter().map(|&at| via(at)).collect(),
            left,
        };
        if !judging && (out.is_empty() || accepted(&out)) {
            break;
        }
    }
    done
}

/// The free cells' components, 4-connected, in scan order: each cell's
/// component (`usize::MAX` for a blocked cell) and each component's cells.
fn components(g: &Grid) -> (Vec<usize>, Vec<Vec<usize>>) {
    let (w, h) = (g.w, g.h);
    let mut label = vec![usize::MAX; w * h];
    let mut pieces: Vec<Vec<usize>> = Vec::new();
    for s in 0..w * h {
        if !g.free[s] || label[s] != usize::MAX {
            continue;
        }
        let k = pieces.len();
        let (mut cells, mut todo) = (Vec::new(), vec![s]);
        label[s] = k;
        while let Some(c) = todo.pop() {
            cells.push(c);
            let (i, j) = (c % w, c / w);
            for (ok, n) in [
                (i > 0, c.wrapping_sub(1)),
                (i + 1 < w, c + 1),
                (j > 0, c.wrapping_sub(w)),
                (j + 1 < h, c + w),
            ] {
                if ok && g.free[n] && label[n] == usize::MAX {
                    label[n] = k;
                    todo.push(n);
                }
            }
        }
        cells.sort_unstable();
        pieces.push(cells);
    }
    (label, pieces)
}

#[allow(clippy::cast_precision_loss)]
fn f64_of(v: i64) -> f64 {
    v as f64
}

/// How far `p` lies inside the piece `mine`, nm, searched out to `cap` and
/// no further: the distance to the nearest cell centre outside it (a cell
/// of no piece, or off the grid), less half a cell's diagonal.
fn depth(mine: &[bool], w: usize, h: usize, g: &Grid, p: (i64, i64), cap: i64) -> i64 {
    let half = CELL_NM * 3 / 4;
    let span = (cap + half) / CELL_NM + 1;
    let Some((i, j)) = g.cell(p) else {
        return 0;
    };
    let mut best = cap + half;
    for dj in -span..=span {
        for di in -span..=span {
            let (ni, nj) = (
                i64::try_from(i).unwrap_or(0) + di,
                i64::try_from(j).unwrap_or(0) + dj,
            );
            let inside = usize::try_from(ni)
                .ok()
                .zip(usize::try_from(nj).ok())
                .is_some_and(|(a, b)| a < w && b < h && mine[b * w + a]);
            if inside {
                continue;
            }
            let q = (
                g.x0 + CELL_NM * ni + CELL_NM / 2,
                g.y0 + CELL_NM * nj + CELL_NM / 2,
            );
            let (dx, dy) = (q.0 - p.0, q.1 - p.1);
            #[allow(clippy::cast_possible_truncation)]
            let d = f64_of(dx).hypot(f64_of(dy)) as i64;
            best = best.min(d);
        }
    }
    best - half
}

#[cfg(test)]
mod tests {
    use super::{joined, nearest};
    use crate::pcb::Rect;
    use crate::route::{Array, Board, Layer, Pad, Part, Routed, Segment, Sense, Zone};

    /// `AET-WO-4415` f: a plane's joined copper is counted inside its zone's
    /// region. A solid through-hole `GND` pad on a 4-layer board joins less
    /// of its In2.Cu plane when the region is the pad's half of the board.
    #[test]
    fn a_planes_joined_copper_is_counted_inside_its_region() {
        const MM: i64 = 1_000_000;
        let o = Rect {
            x0: 0,
            y0: 0,
            x1: 20 * MM,
            y1: 20 * MM,
        };
        let mut stack = crate::stack::reference();
        stack.copper = vec![
            "F.Cu".into(),
            "In1.Cu".into(),
            "In2.Cu".into(),
            "B.Cu".into(),
        ];
        stack.planes = vec![("In2.Cu".into(), "GND".into())];
        let board = Board {
            outline: o,
            parts: vec![Part {
                rotation: 0,
                reference: "U1".into(),
                pads: vec![Pad {
                    number: "1".into(),
                    net: Some("GND".into()),
                    rect: Rect {
                        x0: 4 * MM,
                        y0: 9 * MM,
                        x1: 6 * MM,
                        y1: 11 * MM,
                    },
                    corner_nm: 0,
                    drill_nm: Some(800_000),
                    join: Some(crate::stack::Join::Solid),
                }],
                courtyard: Vec::new(),
                keepouts: Vec::new(),
                inner_keepouts: Vec::new(),
            }],
            stack,
        };
        let area = |routed: &Routed| {
            let j = joined(&board, routed, &[("U1".into(), "1".into())]);
            j[0].layers
                .iter()
                .find(|(l, _)| l == "In2.Cu")
                .map_or(0, |(_, a)| *a)
        };
        // the pad's thermal array seeds its plane
        let base = Routed {
            arrays: vec![Array {
                reference: "U1".into(),
                pad: "1".into(),
                net: "GND".into(),
                via_nm: 600_000,
                drill_nm: 300_000,
                at: vec![(5 * MM, 10 * MM)],
            }],
            ..Routed::default()
        };
        let whole = area(&base);
        let half = Routed {
            zones: vec![Zone {
                net: "GND".into(),
                layer: "In2.Cu".into(),
                region: vec![Rect { x1: 10 * MM, ..o }],
            }],
            ..base.clone()
        };
        let part = area(&half);
        assert!(part > 0 && part < whole, "{part} of {whole}");
    }

    /// `AET-WO-4423` A3: a sense branch's pour keep-out is no fill's copper.
    /// A `GND` branch from U32.1 to U30.9 across a board poured with `GND` on
    /// F.Cu joins less to U1.1's pad once the branch is a sense, and none of
    /// the strip it keeps out.
    #[test]
    fn a_sense_branch_s_keep_out_is_not_counted_as_joined_copper() {
        const MM: i64 = 1_000_000;
        let o = Rect {
            x0: 0,
            y0: 0,
            x1: 20 * MM,
            y1: 20 * MM,
        };
        let pad = |n: &str, x: i64, y: i64, join| Pad {
            number: n.into(),
            net: Some("GND".into()),
            rect: Rect {
                x0: x - 400_000,
                y0: y - 300_000,
                x1: x + 400_000,
                y1: y + 300_000,
            },
            corner_nm: 0,
            drill_nm: None,
            join,
        };
        let part = |r: &str, pads| Part {
            rotation: 0,
            reference: r.into(),
            pads,
            courtyard: Vec::new(),
            keepouts: Vec::new(),
            inner_keepouts: Vec::new(),
        };
        let mut stack = crate::stack::reference();
        stack.copper = vec!["F.Cu".into(), "B.Cu".into()];
        stack.planes = Vec::new();
        stack.pours = vec![("F.Cu".into(), "GND".into())];
        let mut board = Board {
            outline: o,
            parts: vec![
                part(
                    "U1",
                    vec![pad("1", 5 * MM, 10 * MM, Some(crate::stack::Join::Solid))],
                ),
                part("U32", vec![pad("1", 12 * MM, 2 * MM, None)]),
                part("C95", vec![pad("2", 12 * MM, 3 * MM, None)]),
                part("U30", vec![pad("9", 12 * MM, 18 * MM, None)]),
            ],
            stack,
        };
        let w = board.stack.rule("GND").width_nm;
        let routed = Routed {
            segments: vec![Segment {
                net: "GND".into(),
                layer: Layer::F,
                start: (12 * MM, 2 * MM),
                end: (12 * MM, 18 * MM),
                width_nm: w,
            }],
            ..Routed::default()
        };
        let area =
            |board: &Board| joined(board, &routed, &[("U1".into(), "1".into())])[0].layers[0].1;
        let plain = area(&board);
        board.stack.senses = vec![Sense {
            monitor: "U32".into(),
            pin: "1".into(),
            bypass: "C95".into(),
            part: "U30".into(),
            at: vec!["9".into()],
        }];
        // 16 mm of the branch, its width and the clearance either side, mm²
        let strip = u64::try_from(16 * (w + 2 * board.stack.clearance_nm) / 1_000_000).unwrap();
        let sensed = area(&board);
        assert!(sensed + strip <= plain, "{sensed} + {strip} of {plain}");
    }

    /// `AET-WO-4427` (a), the independent review's B1 (2026-12-27T13:00Z):
    /// a 20 mm board at 4 layers, `GND` poured on F.Cu and planed on In1.Cu,
    /// with U32.1's sense branch on F.Cu from (7, 6) to U30.9 at (18, 6) and
    /// stubs from (10, 6) and (16, 6) up to vias at y = 1: the pour between
    /// them is stranded, and the finder stitches it. A leg of the branch on
    /// B.Cu, from a via at (16, 9), bends at the stitch plus 0.8 of its
    /// clearance on each axis: round, the stitch keeps it; as the judge
    /// tests it, its square meets the leg's keep-out box.
    fn walled(leg: bool) -> (Board, Routed) {
        const MM: i64 = 1_000_000;
        let o = Rect {
            x0: 0,
            y0: 0,
            x1: 20 * MM,
            y1: 20 * MM,
        };
        let pad = |n: &str, x: i64, y: i64| Pad {
            number: n.into(),
            net: Some("GND".into()),
            rect: Rect {
                x0: x - 400_000,
                y0: y - 300_000,
                x1: x + 400_000,
                y1: y + 300_000,
            },
            corner_nm: 0,
            drill_nm: None,
            // a pad the pour joins solid, as the emitter writes one that is
            // not a small passive's (`AET-WO-4432` (a))
            join: Some(crate::stack::Join::Solid),
        };
        let part = |r: &str, pads| Part {
            rotation: 0,
            reference: r.into(),
            pads,
            courtyard: Vec::new(),
            keepouts: Vec::new(),
            inner_keepouts: Vec::new(),
        };
        let mut stack = crate::stack::reference();
        stack.copper = ["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"]
            .map(String::from)
            .to_vec();
        stack.planes = vec![("In1.Cu".into(), "GND".into())];
        stack.pours = vec![("F.Cu".into(), "GND".into())];
        stack.senses = vec![Sense {
            monitor: "U32".into(),
            pin: "1".into(),
            bypass: "C95".into(),
            part: "U30".into(),
            at: vec!["9".into()],
        }];
        let board = Board {
            outline: o,
            parts: vec![
                part("U32", vec![pad("1", 7 * MM, 6 * MM)]),
                part("C95", vec![pad("2", 7 * MM, 8 * MM)]),
                part("U30", vec![pad("9", 18 * MM, 6 * MM)]),
            ],
            stack,
        };
        let w = board.stack.rule("GND").width_nm;
        let seg = |layer, a: (i64, i64), b: (i64, i64)| Segment {
            net: "GND".into(),
            layer,
            start: a,
            end: b,
            width_nm: w,
        };
        let via = |at| crate::route::Via {
            net: "GND".into(),
            at,
        };
        let mut routed = Routed {
            segments: vec![
                seg(Layer::F, (7 * MM, 6 * MM), (10 * MM, 6 * MM)),
                seg(Layer::F, (10 * MM, 6 * MM), (16 * MM, 6 * MM)),
                seg(Layer::F, (16 * MM, 6 * MM), (18 * MM, 6 * MM)),
                seg(Layer::F, (7 * MM, 6 * MM), (7 * MM, 8 * MM)),
                seg(Layer::F, (10 * MM, 6 * MM), (10 * MM, MM)),
                seg(Layer::F, (16 * MM, 6 * MM), (16 * MM, MM)),
            ],
            vias: vec![via((10 * MM, MM)), via((16 * MM, MM))],
            zones: vec![Zone {
                net: "GND".into(),
                layer: "In1.Cu".into(),
                region: vec![o],
            }],
            ..Routed::default()
        };
        if leg {
            let s = (11 * MM, MM);
            let c = board.stack.clearance_nm;
            let d = (board.stack.rule("GND").via_nm / 2 + w / 2 + c) * 8 / 10;
            let q = (s.0 + d, s.1 + d);
            routed.segments.extend([
                seg(Layer::F, (16 * MM, 6 * MM), (16 * MM, 9 * MM)),
                seg(Layer::B, (16 * MM, 9 * MM), (q.0, 9 * MM)),
                seg(Layer::B, (q.0, 9 * MM), q),
                seg(Layer::B, q, (15 * MM, q.1)),
                seg(Layer::B, (15 * MM, q.1), (15 * MM, 2 * MM)),
            ]);
            routed
                .vias
                .extend([via((16 * MM, 9 * MM)), via((15 * MM, 2 * MM))]);
        }
        routed.vias.sort();
        (board, routed)
    }

    /// The judges on `routed` with `stitches` put in.
    fn judged(board: &Board, routed: &Routed, stitches: &[crate::route::Via]) -> bool {
        let mut one = routed.clone();
        one.vias.extend(stitches.iter().cloned());
        one.vias.sort();
        crate::route::connectivity(board, &one).is_ok() && crate::route::check(board, &one).is_ok()
    }

    /// A part with a `B.Cu` via keep-out over `rect` and nothing else:
    /// `fits` does not test it; `route::check` refuses a via inside it.
    fn kept_out(board: &mut Board, rect: Rect) {
        board.parts.push(Part {
            rotation: 0,
            reference: "PLANT".into(),
            pads: Vec::new(),
            courtyard: Vec::new(),
            keepouts: vec![crate::route::Keepout {
                layer: Layer::B,
                rect,
                tracks: false,
                vias: true,
                pads: false,
                fill: false,
            }],
            inner_keepouts: Vec::new(),
        });
    }

    const AT: (i64, i64) = (11_000_000, 1_000_000);

    /// B1: the leg's box meets the first point's square, so the finder puts
    /// the stitch elsewhere in the piece, where the judges accept it; before
    /// the fix it put (11, 1), which the judge refuses and the writer dropped
    /// without a word.
    #[test]
    fn a_keep_out_the_stitch_s_square_meets_on_b_cu_moves_it_and_drops_nothing() {
        let (board, routed) = walled(false);
        let s = super::stitching(&board, &routed, &[]);
        assert_eq!(s.vias.iter().map(|v| v.at).collect::<Vec<_>>(), vec![AT]);
        assert!(judged(&board, &routed, &s.vias));
        let (board, routed) = walled(true);
        let s = super::stitching(&board, &routed, &[]);
        assert_eq!(s.vias.len(), 1, "{s:?}");
        assert_ne!(s.vias[0].at, AT);
        assert!(s.left.is_empty(), "{s:?}");
        assert!(judged(&board, &routed, &s.vias), "{s:?}");
        let mut one = routed.clone();
        one.vias.push(crate::route::Via {
            net: "GND".into(),
            at: AT,
        });
        one.vias.sort();
        let e = crate::route::connectivity(&board, &one).unwrap_err();
        assert!(
            e.contains("stands in the pour keep-out `sense U32.1`"),
            "{e}"
        );
    }

    /// A point `fits` passes and the judges refuse gives way to the next:
    /// a `B.Cu` via keep-out on (11, 1) alone.
    #[test]
    fn a_point_the_judges_refuse_gives_way_to_the_next() {
        let (mut board, routed) = walled(false);
        kept_out(&mut board, Rect::point(AT.0, AT.1).grow(100_000));
        let s = super::stitching(&board, &routed, &[]);
        assert_eq!(s.vias.len(), 1, "{s:?}");
        assert_ne!(s.vias[0].at, AT);
        assert!(s.left.is_empty(), "{s:?}");
        assert!(judged(&board, &routed, &s.vias), "{s:?}");
    }

    /// A piece the judges refuse at every point that fits gets no stitch
    /// and is named, by where it starts and its area, in `emit`'s notes.
    #[test]
    fn a_piece_the_judges_refuse_whole_is_reported() {
        let (mut board, routed) = walled(false);
        kept_out(
            &mut board,
            Rect {
                x0: 10_500_000,
                y0: 600_000,
                x1: 15_500_000,
                y1: 5_500_000,
            },
        );
        let s = super::stitching_within(&board, &routed, &[], crate::route::MAX_ITEMS, 100_000);
        assert!(s.vias.is_empty(), "{s:?}");
        assert_eq!(s.left.len(), 1, "{s:?}");
        let super::Left {
            at: (x, y),
            um2,
            why,
        } = s.left[0];
        assert_eq!(why, super::Why::Refused, "{s:?}");
        assert!(
            x > 10_000_000 && x < 16_000_000 && y < 6_000_000 && um2 > 10_000_000,
            "{s:?}"
        );
        let notes = super::notes_of(&s);
        assert_eq!(notes.len(), 1);
        assert!(
            notes[0].starts_with("StitchRefused: the F.Cu pour's piece from ("),
            "{notes:?}"
        );
    }

    /// `AET-WO-4432` (a): a pad of the pour's net in a stranded piece joins
    /// it only if KiCad's fill joins the pad: a solid one or a through-hole
    /// one does, so the piece
    /// is neither stitched nor reported; one with no solid join (a small
    /// passive's, `zone_connect 0`) does not, so the piece is still the
    /// finder's (here reported, since the judges refuse a board whose planted
    /// pad joins nothing). Nor does an SMD relief, though the fill joins the
    /// pad: along its spokes only, and the pad keeps no piece alone
    /// (`AET-WO-4433`, ruled (a)).
    #[test]
    fn a_pad_joins_a_piece_only_if_the_fill_joins_the_pad() {
        let (board, routed) = walled(false);
        let with = super::stitching(&board, &routed, &[]);
        let [v] = with.vias.as_slice() else {
            panic!("{with:?}");
        };
        let planted = |join, drill_nm| {
            let (mut board, routed) = walled(false);
            let at = (v.at.0 + 1_500_000, v.at.1);
            board.parts.push(Part {
                rotation: 0,
                reference: "C1".into(),
                pads: vec![Pad {
                    number: "2".into(),
                    net: Some("GND".into()),
                    rect: Rect::point(at.0, at.1).grow(250_000),
                    corner_nm: 0,
                    drill_nm,
                    join,
                }],
                courtyard: Vec::new(),
                keepouts: Vec::new(),
                inner_keepouts: Vec::new(),
            });
            super::stitching(&board, &routed, &[])
        };
        let solid = planted(Some(crate::stack::Join::Solid), None);
        assert!(solid.vias.is_empty() && solid.left.is_empty(), "{solid:?}");
        // a through-hole pad the fill meets by relief joins it too
        let relief = planted(Some(crate::stack::Join::Relief), Some(200_000));
        assert!(
            relief.vias.is_empty() && relief.left.is_empty(),
            "{relief:?}"
        );
        // an SMD pad the fill meets by relief (`zone_connect 1`, or none
        // written: the zone's own) does not: a relief joins along its spokes
        // only, and this pad joins nothing else of `GND` (`AET-WO-4433`,
        // ruled (a), measured by P2), so the piece is still the finder's
        let smd_relief = planted(Some(crate::stack::Join::Relief), None);
        assert!(
            smd_relief.vias.is_empty() && smd_relief.left.len() == 1,
            "{smd_relief:?}"
        );
        let unjoined = planted(None, None);
        assert!(
            unjoined.vias.is_empty() && unjoined.left.len() == 1,
            "{unjoined:?}"
        );
    }

    /// `AET-WO-4433` (1), lean P1 (ruled 2026-12-29T13:42Z): a pad's absent
    /// `zone_connect` is the zone's own connection, and a zone or footprint
    /// that sets one is refused by the real reader, by name, rather than
    /// guessed: so the zone's is KiCad's default on every board read.
    #[test]
    fn a_zone_s_own_connection_is_refused_by_the_reader() {
        let stack = crate::stack::reference();
        for (text, named) in [
            (
                "(kicad_pcb (version 20260206) (zone (net \"GND\") (layer \"F.Cu\") (connect_pads yes (clearance 0.5))))",
                "zone has `connect_pads`, which the bound does not read",
            ),
            (
                "(kicad_pcb (version 20260206) (zone (net \"GND\") (layer \"F.Cu\") (connect_pads (clearance 0.5))))",
                "zone has `connect_pads`, which the bound does not read",
            ),
            (
                "(kicad_pcb (version 20260206) (footprint \"x\" (property \"Reference\" \"C1\") (zone_connect 2)))",
                "footprint C1 has `zone_connect`, which the bound does not read",
            ),
        ] {
            let Err(r) = crate::extract::read(text, &stack) else {
                panic!("{text} reads");
            };
            assert_eq!(
                (r.kind, r.message.as_str()),
                ("UnmodelledCopper", named),
                "{text}"
            );
        }
    }

    /// `walled`, its ground renamed `GND_PWR`, behind a `GND` `F.Cu` pour
    /// first in the stack's order whose corner no keep-out reaches: a split
    /// ground (`stack::beside_gnd`) whose stranded piece is the second pour's.
    fn split(leg: bool) -> (Board, Routed) {
        const MM: i64 = 1_000_000;
        let (mut board, mut routed) = walled(leg);
        let pwr = |n: &mut String| {
            if n == "GND" {
                *n = "GND_PWR".into();
            }
        };
        board
            .parts
            .iter_mut()
            .flat_map(|p| p.pads.iter_mut())
            .filter_map(|p| p.net.as_mut())
            .for_each(pwr);
        let stack = &mut board.stack;
        stack
            .planes
            .iter_mut()
            .chain(stack.pours.iter_mut())
            .for_each(|(_, n)| pwr(n));
        stack.pours.insert(0, ("F.Cu".into(), "GND".into()));
        routed.segments.iter_mut().for_each(|s| pwr(&mut s.net));
        routed.vias.iter_mut().for_each(|v| pwr(&mut v.net));
        routed.zones.iter_mut().for_each(|z| pwr(&mut z.net));
        routed.zones.push(Zone {
            net: "GND".into(),
            layer: "F.Cu".into(),
            region: vec![Rect {
                x0: 18 * MM,
                y0: 17 * MM,
                x1: 19 * MM,
                y1: 19 * MM,
            }],
        });
        (board, routed)
    }

    /// `walled(false)` beside its own copy 20 mm to the right on `GND_PWR`
    /// (its parts renamed, its sense branch the copy's), each pour on its
    /// own half of `F.Cu` and each net's plane on its own layer: two pours
    /// that each strand a piece.
    fn twin() -> (Board, Routed) {
        const MM: i64 = 1_000_000;
        let (mut board, mut routed) = walled(false);
        let (right, right_routed) = split(false);
        let dx = 20 * MM;
        let half = |x0| Rect {
            x0,
            y0: 0,
            x1: x0 + dx,
            y1: 20 * MM,
        };
        let shift = |p: (i64, i64)| (p.0 + dx, p.1);
        for mut part in right.parts {
            part.reference = format!("{}0", part.reference);
            for pad in &mut part.pads {
                pad.rect = Rect {
                    x0: pad.rect.x0 + dx,
                    x1: pad.rect.x1 + dx,
                    ..pad.rect
                };
            }
            board.parts.push(part);
        }
        let mut sense = board.stack.senses[0].clone();
        for r in [&mut sense.monitor, &mut sense.bypass, &mut sense.part] {
            r.push('0');
        }
        board.stack.senses.push(sense);
        board.stack.planes.push(("In2.Cu".into(), "GND_PWR".into()));
        board.stack.pours.push(("F.Cu".into(), "GND_PWR".into()));
        board.outline = Rect {
            x1: 2 * dx,
            ..board.outline
        };
        routed
            .segments
            .extend(right_routed.segments.into_iter().map(|s| Segment {
                start: shift(s.start),
                end: shift(s.end),
                ..s
            }));
        routed
            .vias
            .extend(right_routed.vias.into_iter().map(|v| crate::route::Via {
                at: shift(v.at),
                ..v
            }));
        routed.zones = vec![
            Zone {
                net: "GND".into(),
                layer: "In1.Cu".into(),
                region: vec![half(0)],
            },
            Zone {
                net: "GND".into(),
                layer: "F.Cu".into(),
                region: vec![half(0)],
            },
            Zone {
                net: "GND_PWR".into(),
                layer: "In2.Cu".into(),
                region: vec![half(dx)],
            },
            Zone {
                net: "GND_PWR".into(),
                layer: "F.Cu".into(),
                region: vec![half(dx)],
            },
        ];
        (board, routed)
    }

    /// `AET-WO-4433` (3): with two pours that each strand a piece, each is
    /// stitched as alone; the second's finder is judged with the first's
    /// stitch on the board and given, so the judges take both.
    #[test]
    fn two_f_cu_pours_each_stitch_their_own_piece() {
        const MM: i64 = 1_000_000;
        let (board, routed) = walled(false);
        let one = super::stitching(&board, &routed, &[]);
        let [v] = one.vias.as_slice() else {
            panic!("{one:?}");
        };
        let (board, routed) = twin();
        let two = super::stitching(&board, &routed, &[]);
        let want = vec![
            v.clone(),
            crate::route::Via {
                net: "GND_PWR".into(),
                at: (v.at.0 + 20 * MM, v.at.1),
            },
        ];
        assert_eq!(two.vias, want, "{two:?}");
        assert!(two.left.is_empty(), "{two:?}");
        let mut with = routed.clone();
        with.vias.extend(two.vias.iter().cloned());
        with.vias.sort();
        assert_eq!(crate::route::connectivity(&board, &with).err(), None);
    }

    /// `AET-WO-4433` (3): on a board with two `F.Cu` pours, a one-layer via
    /// of neither pour's net is refused naming both, and one of a pour's net
    /// the finder did not derive is refused naming its own plane.
    #[test]
    fn a_two_pour_board_refuses_a_via_no_pour_derives() {
        const MM: i64 = 1_000_000;
        let (board, routed) = twin();
        let stitched = super::stitching(&board, &routed, &[]);
        let at = (32 * MM, 12 * MM);
        for (net, want) in [
            (
                "SDA",
                format!(
                    "via {at:?} on `SDA` is joined on one layer: only a stitch of `GND` or `GND_PWR`, an F.Cu pour's net, may be"
                ),
            ),
            (
                "GND_PWR",
                format!(
                    "via {at:?} is joined on the `GND_PWR` plane alone and is not one of the board's stitches"
                ),
            ),
        ] {
            let mut one = routed.clone();
            one.vias.extend(stitched.vias.iter().cloned());
            one.vias.push(crate::route::Via {
                net: net.into(),
                at,
            });
            one.vias.sort();
            assert_eq!(
                crate::route::connectivity(&board, &one).err(),
                Some(want),
                "{net}"
            );
        }
    }

    /// `AET-WO-4433` (3): every `F.Cu` pour is stitched, each to its own
    /// net's plane: a split ground's `GND_PWR` piece the keep-out strands is
    /// stitched (and the judges take a `GND_PWR` stitch) or reported just as
    /// the same piece of `GND` is, though `GND` is the first pour.
    #[test]
    fn a_second_f_cu_pour_s_stranded_piece_is_stitched_or_reported() {
        for leg in [false, true] {
            let (board, routed) = walled(leg);
            let one = super::stitching(&board, &routed, &[]);
            assert!(!one.vias.is_empty() || !one.left.is_empty(), "{one:?}");
            let (board, routed) = split(leg);
            assert!(super::may_stitch(&board.stack));
            let two = super::stitching(&board, &routed, &[]);
            let at = |s: &super::Stitching| s.vias.iter().map(|v| v.at).collect::<Vec<_>>();
            assert_eq!(at(&two), at(&one), "{two:?}");
            assert!(two.vias.iter().all(|v| v.net == "GND_PWR"), "{two:?}");
            assert_eq!(two.left, one.left, "{two:?}");
        }
    }

    /// `AET-WO-4432` (3): a board whose read-back the reader refuses has
    /// its notes refused by the reader's own reason, never passed with none.
    #[test]
    fn a_board_that_does_not_read_back_has_its_notes_refused() {
        let (board, _) = walled(false);
        assert!(super::may_stitch(&board.stack));
        let text = "(kicad_pcb (version 20241229))";
        let Err(refused) = crate::extract::read(text, &board.stack) else {
            panic!("the planted board reads");
        };
        assert_eq!(super::stitch_notes(text, &board.stack), Err(refused));
    }

    /// `AET-WO-4432` (3): a board `may_stitch` admits whose pour's net has
    /// no plane reports each piece its keep-outs strand (`StitchNoPlane`):
    /// the same pieces the finder stitches or reports with the plane.
    #[test]
    fn a_pour_whose_net_has_no_plane_reports_each_stranded_piece() {
        let (board, routed) = walled(false);
        let with = super::stitching(&board, &routed, &[]);
        assert!(!with.vias.is_empty(), "{with:?}");
        let (mut board, mut routed) = walled(false);
        board.stack.planes.clear();
        routed.zones.clear();
        assert!(super::may_stitch(&board.stack));
        let s = super::stitching(&board, &routed, &[]);
        assert!(s.vias.is_empty(), "{s:?}");
        assert_eq!(s.left.len(), with.vias.len() + with.left.len(), "{s:?}");
        assert!(s.left.iter().all(|l| l.why == super::Why::NoPlane), "{s:?}");
        let notes = super::notes_of(&s);
        assert!(
            notes.iter().all(|n| n.starts_with("StitchNoPlane: ")
                && n.ends_with("no plane for a via to join it to")),
            "{notes:?}"
        );
    }

    /// `AET-WO-4430` (1), the second independent review's input: the walled
    /// board with a leg of the sense branch snaking on B.Cu over the
    /// stranded piece. The leg's keep-out covers every point of the piece,
    /// so none fits: the piece gets no stitch, and the finder says so, as
    /// unfit. (With `fits` blind to the keep-out, the judges would refuse
    /// each point instead: another reason, so that mutant is caught too.)
    #[test]
    fn a_piece_no_point_fits_is_reported_as_unfit() {
        const UM: i64 = 1_000;
        let (board, mut routed) = walled(false);
        let w = board.stack.rule("GND").width_nm;
        let seg = |layer, a: (i64, i64), b: (i64, i64)| Segment {
            net: "GND".into(),
            layer,
            start: a,
            end: b,
            width_nm: w,
        };
        routed.segments.push(seg(
            Layer::F,
            (16_000 * UM, 6_000 * UM),
            (16_000 * UM, 9_000 * UM),
        ));
        routed.vias.push(crate::route::Via {
            net: "GND".into(),
            at: (16_000 * UM, 9_000 * UM),
        });
        routed.vias.sort();
        // down at x = 15.5, then up and down every 0.5 mm to x = 11, the
        // far end turning onto a via on the stub at (10, 5.5)
        let mut path = vec![
            (16_000 * UM, 9_000 * UM),
            (15_500 * UM, 9_000 * UM),
            (15_500 * UM, 1_500 * UM),
        ];
        for k in 1..=9 {
            let x = (15_500 - 500 * k) * UM;
            let (a, b) = if k % 2 == 1 {
                (1_500, 5_500)
            } else {
                (5_500, 1_500)
            };
            path.extend([(x, a * UM), (x, b * UM)]);
        }
        path.push((10_000 * UM, 5_500 * UM));
        routed.vias.push(crate::route::Via {
            net: "GND".into(),
            at: (10_000 * UM, 5_500 * UM),
        });
        routed.vias.sort();
        path.dedup();
        for pair in path.windows(2) {
            routed.segments.push(seg(Layer::B, pair[0], pair[1]));
        }
        assert!(
            judged(&board, &routed, &[]),
            "the board itself is accepted: {:?} {:?}",
            crate::route::check(&board, &routed).err(),
            crate::route::connectivity(&board, &routed).err()
        );
        let s = super::stitching(&board, &routed, &[]);
        assert!(s.vias.is_empty(), "{s:?}");
        assert_eq!(
            s.left.iter().map(|l| l.why).collect::<Vec<_>>(),
            [super::Why::NoFit],
            "{s:?}"
        );
        let notes = super::notes_of(&s);
        assert!(
            notes.len() == 1 && notes[0].starts_with("StitchUnfit: the F.Cu pour's piece from ("),
            "{notes:?}"
        );
    }

    /// `AET-WO-4430` (1): `fits` tests the keep-out as the judge does, so the
    /// reviewer's point at (11, 1), whose square meets the leg's keep-out
    /// box, never reaches the judges: with none of their calls to spend, the
    /// finder still puts the next point, and leaves nothing. (With `fits`
    /// blind to the keep-out, the judges refuse the first set and the next
    /// point waits on a call there is none of: the piece is left, capped.)
    #[test]
    fn the_keep_out_test_in_fits_spends_no_call_of_the_judges() {
        let (board, routed) = walled(true);
        let s = super::stitching_within(&board, &routed, &[], crate::route::MAX_ITEMS, 0);
        assert!(s.vias.len() == 1 && s.vias[0].at != AT, "{s:?}");
        assert!(s.left.is_empty(), "{s:?}");
    }

    /// The work bound stops the finder, and it says so: no placement left
    /// puts no stitch; none of the judges' calls left puts none the judges
    /// were to rule on.
    #[test]
    fn the_work_bounds_cut_the_finder_short_and_say_so() {
        let (board, routed) = walled(false);
        let s = super::stitching_within(&board, &routed, &[], 0, super::MAX_JUDGED);
        assert!(s.vias.is_empty(), "{s:?}");
        assert_eq!(
            s.left.iter().map(|l| l.why).collect::<Vec<_>>(),
            [super::Why::Capped { refused: false }],
            "{s:?}"
        );
        let s = super::stitching_within(&board, &routed, &[], 1, super::MAX_JUDGED);
        assert!(s.vias.len() == 1 && s.left.is_empty(), "{s:?}");
        let (mut board, routed) = walled(false);
        kept_out(&mut board, Rect::point(AT.0, AT.1).grow(100_000));
        let s = super::stitching_within(&board, &routed, &[], crate::route::MAX_ITEMS, 0);
        assert!(s.vias.is_empty(), "{s:?}");
        let notes = super::notes_of(&s);
        assert!(
            notes.len() == 1
                && notes[0].starts_with("StitchCapped: ")
                && !notes[0].contains("refused"),
            "{notes:?}"
        );
        // `AET-WO-4430` (4): a refusal and then the bound in one piece is one
        // note, the bound's, which says a point was refused first
        let s = super::stitching_within(&board, &routed, &[], crate::route::MAX_ITEMS, 1);
        assert!(s.vias.is_empty(), "{s:?}");
        assert_eq!(
            s.left.iter().map(|l| l.why).collect::<Vec<_>>(),
            [super::Why::Capped { refused: true }],
            "{s:?}"
        );
        let notes = super::notes_of(&s);
        assert!(
            notes.len() == 1
                && notes[0].starts_with("StitchCapped: ")
                && notes[0].ends_with(", after the judges refused a point in it"),
            "{notes:?}"
        );
    }

    /// The reviewer's board with `VDD_3V3` planed on In2.Cu, and that plane's
    /// via at (13, 2.5) reached only along a neck through (11, 1): a ground
    /// stitch there would cut the via off, which only `connectivity` judges.
    fn necked() -> (Board, Routed) {
        const MM: i64 = 1_000_000;
        let (mut board, mut routed) = walled(false);
        board.stack.planes.push(("In2.Cu".into(), "VDD_3V3".into()));
        let vdd = |n: &str, x: i64, y: i64| Pad {
            number: n.into(),
            net: Some("VDD_3V3".into()),
            rect: Rect {
                x0: x - 400_000,
                y0: y - 300_000,
                x1: x + 400_000,
                y1: y + 300_000,
            },
            corner_nm: 0,
            drill_nm: None,
            join: None,
        };
        board.parts.push(Part {
            rotation: 0,
            reference: "R9".into(),
            pads: vec![vdd("1", 3 * MM, 17 * MM), vdd("2", 17 * MM, 17 * MM)],
            courtyard: Vec::new(),
            keepouts: Vec::new(),
            inner_keepouts: Vec::new(),
        });
        let w = board.stack.rule("VDD_3V3").width_nm;
        let seg = |layer, a: (i64, i64), b: (i64, i64)| Segment {
            net: "VDD_3V3".into(),
            layer,
            start: a,
            end: b,
            width_nm: w,
        };
        let via = |at| crate::route::Via {
            net: "VDD_3V3".into(),
            at,
        };
        routed.segments.extend([
            seg(Layer::F, (3 * MM, 17 * MM), (3 * MM, 15 * MM)),
            seg(Layer::F, (17 * MM, 17 * MM), (17 * MM, 15 * MM)),
            seg(Layer::B, (13 * MM, 2_500_000), (13 * MM, 15 * MM)),
        ]);
        routed.vias.extend([
            via((3 * MM, 15 * MM)),
            via((17 * MM, 15 * MM)),
            via((13 * MM, 2_500_000)),
            via((13 * MM, 15 * MM)),
        ]);
        routed.vias.sort();
        let r = |x0, y0, x1, y1| Rect { x0, y0, x1, y1 };
        routed.zones.push(Zone {
            net: "VDD_3V3".into(),
            layer: "In2.Cu".into(),
            region: vec![
                // the block the pads' vias stand in
                r(MM, 12 * MM, 19 * MM, 19 * MM),
                // down from the neck to the block, at x = 11: 1.5 mm, so the
                // judge's core (0.63 mm in from each side) is a strip
                r(10_250_000, 250_000, 11_750_000, 12_500_000),
                // the neck along y = 1, to the via's box
                r(10_250_000, 250_000, 13_750_000, 1_750_000),
                // the via's box, joined to the neck alone
                r(12_250_000, 250_000, 13_750_000, 3_250_000),
            ],
        });
        (board, routed)
    }

    /// A point that would cut a plane of another net off one of its vias
    /// gives way to the next, by `connectivity` alone (`route::check`
    /// accepts it): the independent review's In2 cut.
    #[test]
    fn a_point_whose_hole_cuts_another_net_s_plane_gives_way_to_the_next() {
        let (board, routed) = necked();
        assert!(judged(&board, &routed, &[]));
        let at = crate::route::Via {
            net: "GND".into(),
            at: AT,
        };
        let mut one = routed.clone();
        one.vias.push(at.clone());
        one.vias.sort();
        assert!(crate::route::check(&board, &one).is_ok());
        let e = crate::route::connectivity(&board, &one).unwrap_err();
        assert_eq!(
            e,
            "the In2.Cu plane of VDD_3V3 does not reach via (13000000, 2500000)"
        );
        let s = super::stitching(&board, &routed, &[]);
        assert_eq!(s.vias.len(), 1, "{s:?}");
        assert_ne!(s.vias[0], at);
        assert!(s.left.is_empty(), "{s:?}");
        assert!(judged(&board, &routed, &s.vias), "{s:?}");
    }

    /// The split is strict: a cell nearer one pad counts for it, a tie for
    /// neither, and a cell with no other pad counts.
    #[test]
    fn a_cell_equally_near_two_pads_counts_for_neither() {
        assert!(nearest((1, 0), (0, 0), &[(4, 0)]));
        assert!(!nearest((2, 0), (0, 0), &[(4, 0)]));
        assert!(!nearest((3, 0), (0, 0), &[(4, 0)]));
        assert!(nearest((3, 0), (0, 0), &[]));
    }
}
