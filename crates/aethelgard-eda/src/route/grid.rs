//! The router's geometry and grid: shapes, the occupancy grid and its claims, through-hole joins and thermal arrays, and the grid helpers the search uses (split from `route.rs`, roadmap §6; `AET-WO-1325`).

use super::*;

// ---- geometry ----

pub(super) fn span(a: (i64, i64), b: (i64, i64)) -> Rect {
    Rect {
        x0: a.0.min(b.0),
        y0: a.1.min(b.1),
        x1: a.0.max(b.0),
        y1: a.1.max(b.1),
    }
}

/// The squared distance between two closed boxes.
pub(crate) fn gap2(a: Rect, b: Rect) -> i64 {
    let dx = (a.x0 - b.x1).max(b.x0 - a.x1).max(0);
    let dy = (a.y0 - b.y1).max(b.y0 - a.y1).max(0);
    dx * dx + dy * dy
}

/// The points within `r` of `rect`: a pad (`r` 0), a track (a segment and
/// half its width) or a via (a point and its radius).
#[derive(Clone, Copy, Debug)]
pub(super) struct Shape {
    pub(super) rect: Rect,
    pub(super) r: i64,
}

impl Shape {
    /// True when the two shapes are at least `gap` apart.
    pub(super) fn clear(self, o: Shape, gap: i64) -> bool {
        let need = self.r + o.r + gap;
        gap2(self.rect, o.rect) >= need * need
    }
    /// True when the shape's inside meets `area`'s: copper that only touches
    /// its edge does not. A sharp-cornered pad has no rounding (`r` 0), so
    /// its box must overlap the area's; `!clear(…, 0)` held such a pad
    /// inside a keepout to be outside it (`AET-WO-1311` adversarial pass).
    pub(super) fn enters(self, area: Rect) -> bool {
        if self.r > 0 {
            return gap2(self.rect, area) < self.r * self.r;
        }
        let (a, b) = (self.rect, area);
        a.x0 < b.x1 && b.x0 < a.x1 && a.y0 < b.y1 && b.y0 < a.y1
    }
    /// True when `p` is in the shape, edge included.
    pub(super) fn holds(self, p: (i64, i64)) -> bool {
        gap2(self.rect, Rect::point(p.0, p.1)) <= self.r * self.r
    }
}

impl Pad {
    /// The box in which every point is inside the pad's copper, whatever its
    /// rounding: a track that ends here is joined to the pad.
    pub(crate) fn inner(&self) -> Rect {
        self.rect.grow(-self.corner_nm)
    }

    /// The box a track may end in, joined to the pad. It is [`Pad::inner`]
    /// but for a pad that is all rounding, a circle or an oval, whose inner box
    /// is a point or a line (the XT30PW-M's pad 2 is a 3.5 mm circle round a
    /// 1.9 mm hole, `AET-WO-4300d2`; no pad drawn before it is one). There it is
    /// the box inscribed in the rounding: shrunk by `corner × (1 − 1/√2)`,
    /// rounded so the box stays inside the copper.
    pub(crate) fn reach(&self) -> Rect {
        let short = (self.rect.x1 - self.rect.x0).min(self.rect.y1 - self.rect.y0);
        if 2 * self.corner_nm < short {
            return self.inner();
        }
        let c = i128::from(self.corner_nm);
        // ⌊c / √2⌋ ≤ c × 707_106 / 1_000_000 < c / √2.
        let kept = c * 707_106 / 1_000_000;
        let shrink = i64::try_from(c - kept).unwrap_or(self.corner_nm);
        self.rect.grow(-shrink)
    }
}

// ---- the grid ----

pub(super) const FREE: u32 = 0;
/// A tile of the maps' rebuild is `1 << TILE` nodes square
/// ([`Router::refresh`]).
const TILE: usize = 4;
/// A search state with no predecessor.
pub(super) const SOURCE: u8 = u8::MAX;
pub(super) const BLOCKED: u32 = u32::MAX;

#[derive(Clone, Copy)]
pub(super) struct Grid {
    pub(super) x0: i64,
    pub(super) y0: i64,
    pub(super) nx: usize,
    pub(super) ny: usize,
}

fn ceil_to(v: i64) -> i64 {
    -((-v).div_euclid(PITCH_NM)) * PITCH_NM
}

impl Grid {
    pub(super) fn new(outline: Rect) -> Option<Grid> {
        let (x0, y0) = (ceil_to(outline.x0), ceil_to(outline.y0));
        if outline.x1 < x0 || outline.y1 < y0 {
            return None;
        }
        let nx = usize::try_from((outline.x1 - x0) / PITCH_NM + 1).ok()?;
        let ny = usize::try_from((outline.y1 - y0) / PITCH_NM + 1).ok()?;
        (nx.checked_mul(ny)? <= MAX_NODES).then_some(Grid { x0, y0, nx, ny })
    }
    pub(super) fn len(&self) -> usize {
        self.nx * self.ny
    }
    pub(super) fn at(&self, n: usize) -> (i64, i64) {
        (
            self.x0 + (n % self.nx) as i64 * PITCH_NM,
            self.y0 + (n / self.nx) as i64 * PITCH_NM,
        )
    }
    /// The node indices whose coordinate along an axis lies in `[lo, hi]`.
    fn range(origin: i64, count: usize, lo: i64, hi: i64) -> std::ops::Range<usize> {
        let first = (ceil_to(lo) - origin).max(0) / PITCH_NM;
        let last = (hi - origin).div_euclid(PITCH_NM);
        let first = usize::try_from(first).unwrap_or(count).min(count);
        let end = usize::try_from(last + 1).unwrap_or(0).min(count);
        first..end.max(first)
    }
    /// Every node in the closed box.
    pub(super) fn nodes(&self, r: Rect) -> impl Iterator<Item = usize> + '_ {
        let xs = Grid::range(self.x0, self.nx, r.x0, r.x1);
        Grid::range(self.y0, self.ny, r.y0, r.y1)
            .flat_map(move |iy| xs.clone().map(move |ix| iy * self.nx + ix))
    }
    /// How many tiles of `1 << TILE` nodes square cover the grid.
    pub(super) fn tiles(&self) -> usize {
        ((self.nx >> TILE) + 1) * ((self.ny >> TILE) + 1)
    }
    /// The tile node `n` is in.
    pub(super) fn tile(&self, n: usize) -> usize {
        ((n / self.nx) >> TILE) * ((self.nx >> TILE) + 1) + ((n % self.nx) >> TILE)
    }
    /// The tiles holding a node of the closed box.
    pub(super) fn box_tiles(&self, r: Rect) -> impl Iterator<Item = usize> + '_ {
        let xs = Grid::range(self.x0, self.nx, r.x0, r.x1);
        let ys = Grid::range(self.y0, self.ny, r.y0, r.y1);
        let row = (self.nx >> TILE) + 1;
        let txs = if xs.is_empty() {
            0..0
        } else {
            xs.start >> TILE..((xs.end - 1) >> TILE) + 1
        };
        let tys = if ys.is_empty() {
            0..0
        } else {
            ys.start >> TILE..((ys.end - 1) >> TILE) + 1
        };
        tys.flat_map(move |ty| txs.clone().map(move |tx| ty * row + tx))
    }
    /// The columns and rows `nodes` span: (first column, last, first row,
    /// last).
    pub(super) fn span(&self, nodes: &[usize]) -> Option<(usize, usize, usize, usize)> {
        let xs = nodes.iter().map(|&e| e % self.nx);
        let ys = nodes.iter().map(|&e| e / self.nx);
        Some((xs.clone().min()?, xs.max()?, ys.clone().min()?, ys.max()?))
    }

    /// The neighbour of `n` in direction `d`: +x, -x, +y, -y.
    pub(super) fn step(&self, n: usize, d: usize) -> Option<usize> {
        let (ix, iy) = (n % self.nx, n / self.nx);
        match d {
            0 if ix + 1 < self.nx => Some(n + 1),
            1 if ix > 0 => Some(n - 1),
            2 if iy + 1 < self.ny => Some(n + self.nx),
            3 if iy > 0 => Some(n - self.nx),
            _ => None,
        }
    }
}

/// Which nets may put copper at each node: free, one net, or none.
pub(super) fn claim(map: &mut [u32], grid: &Grid, shape: Shape, reach: i64, owner: u32) {
    claim_within(map, grid, shape, reach, owner, None);
}

/// [`claim`], with `within` only at the nodes it holds.
pub(super) fn claim_within(
    map: &mut [u32],
    grid: &Grid,
    shape: Shape,
    reach: i64,
    owner: u32,
    within: Option<&[bool]>,
) {
    let r = shape.r + reach;
    for n in grid.nodes(shape.rect.grow(r)) {
        if within.is_some_and(|w| !w[n]) {
            continue;
        }
        let (x, y) = grid.at(n);
        if gap2(shape.rect, Rect::point(x, y)) < r * r {
            map[n] = match map[n] {
                FREE => owner,
                cur if cur == owner => cur,
                _ => BLOCKED,
            };
        }
    }
}

/// Hole to hole, centre to centre, for holes drilled `a` and `b` nm.
pub(super) fn hole_pitch(a: i64, b: i64) -> i64 {
    a / 2 + b / 2 + HOLE_GAP_NM
}
/// The same with the grid's margin.
pub(super) fn hole_reach(a: Rule, b: Rule) -> i64 {
    hole_pitch(a.drill_nm, b.drill_nm) + EPS_NM
}

/// A pad of a net, by part and pad index.
pub(super) type PadRef = (usize, usize);
/// A grid state: (layer, node).
pub(super) type Node = (Layer, usize);

/// A fixed piece of a filled net's copper that the fill must reach
/// (`AET-WO-1309`): a through-hole pad, by its declared join, or a thermal
/// array's via.
#[derive(Clone, Copy, Debug)]
pub(super) enum Anchor {
    Pad(PadRef, crate::stack::Join),
    Via((i64, i64)),
}

/// Why a net stopped: nets whose copper is in the way, or nothing to do.
pub(super) enum Stuck {
    By(BTreeSet<usize>),
    Unroutable(String),
    /// The routing's work passed its bound ([`WORK`]).
    Work,
}

/// A judged net's junction regions, as the router keeps them apart
/// (`AET-WO-1324`, ruled 2026-11-24; [`crate::stack::JunctionRule`]).
/// `extract` prices each via of the net, each of its through-hole pads and
/// each of its array vias on the cell grid with a junction region: the
/// cells of side [`crate::supply::PITCH_NM`] meeting the open disc of the
/// junction reach about the hole's centre ([`crate::flow::Region::new`]).
/// It refuses two regions that share a cell (`ViaRegionsOverlap`), since
/// its certified bound carries one flow per piece of copper and a region's
/// field is written for one hole. KiCad's DRC passes two such vias, so this
/// is a limit of the supply model, not a fabrication fault: the router
/// keeps the certified model unchanged by routing around it, judging in the
/// same cells from the same reach, never by a disc (two regions 0.707 mm
/// apart meet where twice the reach is 0.698 mm).
pub(super) struct Junction {
    /// The grid offsets, in pitches, at which two of the net's vias'
    /// regions meet (the offset `(0, 0)`, one via, left out).
    pub(super) meet: BTreeSet<(i64, i64)>,
    /// The nodes where a via of the net would meet the region of one of its
    /// through-hole pads or array vias.
    pub(super) fixed: Vec<bool>,
    /// The same with the net's laid vias too: where it may not stand.
    pub(super) near: Vec<bool>,
}

/// The cell offsets `d` at which a region `b` centred `d` cells from a
/// region `a`'s centre shares a cell with it: every `ca − cb`. Taken row by
/// row: two runs of cells, `a`'s in row `ja` and `b`'s in row `jb`, give
/// exactly the offsets `(lo_a − hi_b ..= hi_a − lo_b, ja − jb)`; their union
/// per row offset is the set, at a cost of runs squared plus its size, not
/// cells squared (`AET-WO-1324` adversarial A2: a 3 mm plating minimum,
/// which `validate` admits, took 6.6 s cell by cell).
pub(super) fn meeting(a: &crate::flow::Region, b: &crate::flow::Region) -> BTreeSet<(i64, i64)> {
    // each region's runs: (row, first cell, last cell)
    let runs = |r: &crate::flow::Region| {
        let mut cells: Vec<(i64, i64)> = r.cells.iter().map(|&(i, j)| (j, i)).collect();
        cells.sort_unstable();
        let mut out: Vec<(i64, i64, i64)> = Vec::new();
        for (j, i) in cells {
            match out.last_mut() {
                Some((rj, _, hi)) if *rj == j && *hi + 1 == i => *hi = i,
                _ => out.push((j, i, i)),
            }
        }
        out
    };
    let (ra, rb) = (runs(a), runs(b));
    let mut spans: BTreeMap<i64, Vec<(i64, i64)>> = BTreeMap::new();
    for &(ja, lo_a, hi_a) in &ra {
        for &(jb, lo_b, hi_b) in &rb {
            spans
                .entry(ja - jb)
                .or_default()
                .push((lo_a - hi_b, hi_a - lo_b));
        }
    }
    let mut out = BTreeSet::new();
    for (dj, mut s) in spans {
        s.sort_unstable();
        let mut done = i64::MIN;
        for (lo, hi) in s {
            for di in lo.max(done.saturating_add(1))..=hi {
                out.insert((di, dj));
            }
            done = done.max(hi);
        }
    }
    out
}

// A router node is a cell corner of the supply gate's grid.
const _: () = assert!(PITCH_NM % crate::supply::PITCH_NM == 0);

impl Junction {
    /// `net`'s regions, its vias drilled `drill_nm`, under `rule`.
    pub(super) fn new(
        board: &Board,
        grid: &Grid,
        arrays: &[Array],
        rule: &crate::stack::JunctionRule,
        net: &str,
        drill_nm: i64,
    ) -> Junction {
        use crate::flow::Region;
        let h = crate::supply::PITCH_NM;
        let k = PITCH_NM / h;
        let region = |drill: i64| Region::new(h, rule.reach(drill));
        let own = region(drill_nm);
        let meet = meeting(&own, &own)
            .into_iter()
            .filter(|&(i, j)| i % k == 0 && j % k == 0 && (i, j) != (0, 0))
            .map(|(i, j)| (i / k, j / k))
            .collect();
        let drilled = board
            .parts
            .iter()
            .flat_map(|p| &p.pads)
            .filter(|p| p.net.as_deref() == Some(net))
            .filter_map(|p| {
                let r = p.rect;
                Some((((r.x0 + r.x1) / 2, (r.y0 + r.y1) / 2), p.drill_nm?))
            });
        let arrayed = arrays
            .iter()
            .filter(|a| a.net == net)
            .flat_map(|a| a.at.iter().map(|&at| (at, a.drill_nm)));
        let mut fixed = vec![false; grid.len()];
        let mut by_drill: BTreeMap<i64, BTreeSet<(i64, i64)>> = BTreeMap::new();
        // One off the cell grid `extract` leaves out (its hole kept clear):
        // every point a cell step from it is off the grid too, so it marks
        // no node.
        for (at, drill) in drilled.chain(arrayed) {
            let d = by_drill
                .entry(drill)
                .or_insert_with(|| meeting(&region(drill), &own));
            for &(i, j) in d.iter() {
                let (x, y) = (at.0 + i * h, at.1 + j * h);
                if let Some(node) = grid_node(grid, x, y) {
                    fixed[node] = true;
                }
            }
        }
        Junction {
            meet,
            near: fixed.clone(),
            fixed,
        }
    }
}

/// The node at `(x, y)`, if one stands there.
pub(super) fn grid_node(grid: &Grid, x: i64, y: i64) -> Option<usize> {
    let (dx, dy) = (x - grid.x0, y - grid.y0);
    if dx % PITCH_NM != 0 || dy % PITCH_NM != 0 {
        return None;
    }
    node_at(grid, dx / PITCH_NM, dy / PITCH_NM)
}

/// Each remaining pad's nearest node of a growing tree, kept as the tree
/// grows (`AET-WO-1324` (2), ruled (i)): the least `(distance, node)` over
/// the tree's nodes, the distance from the pad's centre in x plus y. The
/// tree only grows inside `route_net`, and the least of a pair is the
/// least of its parts, so this is exactly what scanning every remaining
/// pad against the whole tree at every step chose, ties included; at a
/// cost of each new node against each remaining pad instead of every node.
pub(super) struct Nearest {
    centres: Vec<(i64, i64)>,
    best: Vec<(i64, usize)>,
}

impl Nearest {
    pub(super) fn new(centres: Vec<(i64, i64)>) -> Nearest {
        let best = vec![(i64::MAX, 0); centres.len()];
        Nearest { centres, best }
    }

    /// Takes `nodes` into the tree; the work, one unit per (pad, node).
    pub(super) fn add(&mut self, grid: &Grid, nodes: &[usize]) -> u64 {
        for &n in nodes {
            let (x, y) = grid.at(n);
            for (&(cx, cy), b) in self.centres.iter().zip(&mut self.best) {
                let d = ((x - cx).abs() + (y - cy).abs(), n);
                if d < *b {
                    *b = d;
                }
            }
        }
        (nodes.len() * self.centres.len()) as u64
    }

    /// The pad nearest the tree, the first in order on a tie, as its index
    /// and its nearest node; and the work, one unit per pad.
    pub(super) fn pick(&self) -> (Option<(usize, usize)>, u64) {
        let k = self
            .best
            .iter()
            .enumerate()
            .min_by_key(|&(k, &(d, _))| (d, k))
            .map(|(k, &(_, n))| (k, n));
        (k, self.centres.len() as u64)
    }

    pub(super) fn remove(&mut self, k: usize) {
        self.centres.remove(k);
        self.best.remove(k);
    }
}

/// `AET-WO-4415b` (L-V1 in the router, ruled 2026-11-29T13:56Z): the pads
/// whose fan-outs are laid and held before any net is routed, and the order
/// they are laid in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fanout {
    /// Every pin a declared `fanout_max_um` covers ([`crate::supply::fanout`]).
    /// Empty: no cap, and the router is today's.
    pub covered: Vec<crate::supply::Covered>,
    /// The laying order, (reference, pad, deep), as [`assign`] chose it once
    /// for the board: every rung lays the same. Empty before it is chosen.
    pub order: Vec<(String, String, bool)>,
}

/// A bound monitor's tap side, as the router lays it (`AET-WO-4423` A4,
/// `spike/4423/STOP.md` row (c)): a branch from the monitor's pin, by its
/// bypass's pad on the same net, to the first of the part's pads it can end
/// in, which the rest of the net then joins only there. [`crate::tap`]
/// judges what is laid; a side laid as any pad is refused there by name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sense {
    pub monitor: String,
    pub pin: String,
    pub bypass: String,
    pub part: String,
    pub at: Vec<String>,
}

/// A tap side on the board ([`Sense`]): the monitor's pin, its bypass's pad
/// on the net, and the part's pad the branch ends in.
#[derive(Clone, Copy, Debug)]
pub(super) struct Branch {
    pub(super) pin: PadRef,
    pub(super) with: Option<PadRef>,
    pub(super) at: PadRef,
}

/// The nodes one net may not use while it routes (`AET-WO-4423` A4): no
/// track of it centred at a `track` node, no via of it at a `via` node.
pub(super) struct Fence {
    pub(super) net: usize,
    pub(super) track: [Vec<bool>; 2],
    pub(super) via: Vec<bool>,
}

/// A held fan-out's second via row: the via stands at least this far from
/// its pad's centre, leaving the pad's first-row site to its neighbour.
/// Probe P measured it on Sentinel-03's U1 (0.5 mm pitch, 1.475 mm pads):
/// first-row vias stand 1.17-1.29 mm from the pad's centre, blocked ones
/// 1.50-1.51, and second-row ones 1.66 (`spike/4415/PROBE-P.md`,
/// `spike/4415/4415b/`). A package it does not fit loses nothing: every
/// run's search holds the all-first-row choice too.
pub(super) const SECOND_ROW_NM: i64 = 1_600_000;

/// The longest run of neighbouring covered pads the search assigns
/// together; a longer run is searched in pieces this long. The bound on the
/// search: each run tries at most 4! orders x 2^4 rows, 384 layings.
const RUN_MAX: usize = 4;

/// `covered`'s runs: pads of one part, consecutive in the footprint, whose
/// centres stand no farther apart than twice the pad's narrow side (one
/// pitch of a fine-pitch row, never a package's corner), at most
/// [`RUN_MAX`] long. By reference, then in the footprint's order.
pub(super) fn runs(board: &Board, covered: &[(usize, PadRef)]) -> Vec<Vec<(usize, PadRef)>> {
    let mut sorted = covered.to_vec();
    sorted.sort_by_key(|&(_, (part, i))| (board.parts[part].reference.clone(), i));
    let centre = |(part, i): PadRef| {
        let r = &board.parts[part].pads[i].rect;
        (
            (r.x0 + r.x1) / 2,
            (r.y0 + r.y1) / 2,
            (r.x1 - r.x0).min(r.y1 - r.y0),
        )
    };
    let next = |a: PadRef, b: PadRef| {
        let ((ax, ay, aw), (bx, by, _)) = (centre(a), centre(b));
        a.0 == b.0
            && b.1 == a.1 + 1
            && ((ax - bx) as f64).hypot((ay - by) as f64) <= 2.0 * aw as f64
    };
    let mut out: Vec<Vec<(usize, PadRef)>> = Vec::new();
    for c in sorted {
        match out.last_mut() {
            Some(run) if run.len() < RUN_MAX && next(run[run.len() - 1].1, c.1) => run.push(c),
            _ => out.push(vec![c]),
        }
    }
    out
}

/// Every order of `0..n`.
pub(super) fn orders(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![Vec::new()];
    }
    let mut out = Vec::new();
    for p in orders(n - 1) {
        for i in 0..=p.len() {
            let mut q = p.clone();
            q.insert(i, n - 1);
            out.push(q);
        }
    }
    out
}

// ---- through-hole joins and thermal arrays (`AET-WO-1309`) ----

/// Whether `net` is filled: ground's B.Cu zone at 2 layers, a plane at 4.
pub(super) fn filled(stack: &crate::stack::Stack, net: &str) -> bool {
    if stack.has_planes() {
        stack.plane_of(net).is_some()
    } else {
        net == GROUND
    }
}

/// How `part`'s through-hole pads join a fill of their own net, as the
/// specification declares; a pad of a filled net with none is refused.
/// Each through-hole pad of a part with a declared join carries it as its
/// own `zone_connect`, and no other pad carries one; a pad of a filled net
/// with none declared is refused (`INV-06`).
pub(super) fn join_of(
    board: &Board,
    part: &Part,
    pad: &Pad,
) -> Result<Option<crate::stack::Join>, String> {
    if pad.drill_nm.is_none() {
        return Ok(None);
    }
    let what = format!("{} pad {}", part.reference, pad.number);
    let declared = board
        .stack
        .joins
        .iter()
        .find(|(r, _)| *r == part.reference)
        .map(|&(_, j)| j);
    if pad.join != declared {
        return Err(format!(
            "{what} joins a fill {:?} by its own `zone_connect`; the specification declares {declared:?}",
            pad.join
        ));
    }
    let Some(net) = pad.net.as_deref().filter(|n| filled(&board.stack, n)) else {
        return Ok(None);
    };
    declared.map(Some).ok_or_else(|| {
        format!(
            "{what} is a through-hole pad on {net}, which is filled, and the specification declares no join for {}",
            part.reference
        )
    })
}

/// True when a disc of radius `r` at `c` lies inside `pad`'s copper.
fn fits(pad: &Pad, c: (i64, i64), r: i64) -> bool {
    let (corner, at) = (pad.corner_nm, Rect::point(c.0, c.1));
    if corner >= r {
        gap2(pad.inner(), at) <= (corner - r) * (corner - r)
    } else {
        pad.inner().grow(corner - r).contains(at)
    }
}

/// Every declared thermal array at its sites on this board: `columns` x
/// `rows` vias `pitch` apart, centred on the pad, turned with the footprint.
/// Refused by name: a declared pad that is not exactly one SMD pad of one
/// part, a footprint that carries vias of its own under it (KiCad's
/// `_ThermalVias` footprints do, as through-hole pads of the same number),
/// a pad with no net, a rule layer that is not a fill of the pad's net, a
/// site whose via would leave the pad's copper, and a site off the 1 µm grid
/// an Excellon drill file writes (`AET-WO-4411`, the review's 10:40Z
/// finding: three decimals in mm, so a half-micron hole is drilled where it
/// is not).
pub fn arrays(board: &Board) -> Result<Vec<Array>, String> {
    let mut out: Vec<Array> = Vec::new();
    for t in &board.stack.thermal {
        let what = format!("{} pad {}", t.reference, t.pad);
        let parts: Vec<&Part> = board
            .parts
            .iter()
            .filter(|p| p.reference == t.reference)
            .collect();
        let [part] = parts.as_slice() else {
            return Err(format!(
                "the specification declares a thermal array under {what}, and the board has {} parts {}",
                parts.len(),
                t.reference
            ));
        };
        let numbered: Vec<&Pad> = part.pads.iter().filter(|p| p.number == t.pad).collect();
        let own: Vec<i64> = numbered.iter().filter_map(|p| p.drill_nm).collect();
        if !own.is_empty() {
            return Err(format!(
                "{what}: the footprint carries {} vias of its own (drills {own:?} nm), which contradict the declared array of {} x {} drilled {} nm",
                own.len(),
                t.columns,
                t.rows,
                t.drill_nm
            ));
        }
        let [pad] = numbered.as_slice() else {
            return Err(format!(
                "{what}: {} SMD pads of that number",
                numbered.len()
            ));
        };
        let net = pad
            .net
            .clone()
            .ok_or_else(|| format!("{what} has no net"))?;
        for l in &t.layers {
            let fill = board.stack.plane_of_layer(l).contains(&net.as_str())
                || (!board.stack.has_planes() && l == "B.Cu" && net == GROUND);
            if !fill {
                return Err(format!(
                    "{what}: the rule's layer {l} is not a fill of {net}"
                ));
            }
        }
        if out
            .iter()
            .any(|a| a.reference == t.reference && a.pad == t.pad)
        {
            return Err(format!("{what}: two arrays are declared under it"));
        }
        let (cx, cy) = pad.rect.centre();
        let offset = |i: usize, n: usize| (2 * i as i64 - (n as i64 - 1)) * t.pitch_nm / 2;
        let mut at = Vec::new();
        for j in 0..t.rows {
            for i in 0..t.columns {
                let (dx, dy) = rotate(part.rotation, (offset(i, t.columns), offset(j, t.rows)));
                let c = (cx + dx, cy + dy);
                if c.0.rem_euclid(1000) != 0 || c.1.rem_euclid(1000) != 0 {
                    return Err(format!(
                        "{what}: the array's via at {c:?} nm is off the 1 um grid an Excellon drill file writes (three decimals in mm), so its hole would be drilled where it is not; the pitch's half must be a whole number of um about a centre on that grid"
                    ));
                }
                if !fits(pad, c, t.via_nm / 2) {
                    return Err(format!(
                        "{what}: the array's via at {c:?} leaves the pad's copper; the rule cannot be met on this footprint"
                    ));
                }
                at.push(c);
            }
        }
        at.sort();
        out.push(Array {
            reference: t.reference.clone(),
            pad: t.pad.clone(),
            net,
            via_nm: t.via_nm,
            drill_nm: t.drill_nm,
            at,
        });
    }
    out.sort();
    Ok(out)
}

/// Where a pad of a filled net meets the fill's sure copper `core`: solid,
/// at a node of its own copper ring outside the hole; relieved, at the ring
/// past its relief gap, every node of which must be sure fill so that a
/// spoke at any angle lands in it (FEEDBACK F5).
pub(super) fn meets(
    grid: &Grid,
    core: &[bool],
    pad: &Pad,
    join: crate::stack::Join,
) -> Option<usize> {
    let (cx, cy) = pad.rect.centre();
    match join {
        crate::stack::Join::Solid => {
            let hole = pad.drill_nm.unwrap_or(0) / 2 + EPS_NM;
            grid.nodes(pad.rect).find(|&n| {
                let (x, y) = grid.at(n);
                core[n]
                    && fits(pad, (x, y), 0)
                    && (x - cx) * (x - cx) + (y - cy) * (y - cy) > hole * hole
            })
        }
        crate::stack::Join::Relief => {
            let lo = THERMAL_GAP_NM + MIN_THICKNESS_NM / 2 + EPS_NM;
            let hi = lo + 2 * PITCH_NM;
            let ring: Vec<usize> = grid
                .nodes(pad.rect.grow(hi))
                .filter(|&n| {
                    let (x, y) = grid.at(n);
                    let d2 = gap2(pad.rect, Rect::point(x, y));
                    d2 >= lo * lo && d2 <= hi * hi
                })
                .collect();
            ring.iter()
                .all(|&n| core[n])
                .then(|| ring.first().copied())?
        }
    }
}

/// The node nearest a point that need not lie on the grid.
pub(super) fn nearest(grid: &Grid, (x, y): (i64, i64)) -> Option<usize> {
    grid.nodes(Rect::point(x, y).grow(PITCH_NM / 2)).next()
}

/// The dense part's ring interior (`AET-WO-1307` K1, the build's rule): the
/// box bounded by the inner edges of the pads nearest the field's centre lines
/// on each of the four sides. A part qualifies only with pads on all four
/// sides, an interior at least [`DENSE_INTERIOR_NM`] across both ways, and no
/// pad inside it, so a QFN's exposed pad excludes it. Why: at a 0.5 mm pitch
/// a pad ring's adjacent plane pads cannot all drop their vias outward in the
/// one strip their neighbours' escapes must also cross (the spike's S1); the
/// interior under the part's own body is empty copper the escape can use
/// instead.
pub fn ring_interior(part: &Part) -> Option<Rect> {
    let field = field(part)?;
    let (cx, cy) = ((field.x0 + field.x1) / 2, (field.y0 + field.y1) / 2);
    let (qw, qh) = ((field.x1 - field.x0) / 4, (field.y1 - field.y0) / 4);
    let mid = |p: &&Pad| p.rect.centre();
    let pads = || part.pads.iter();
    let rows = |y: i64| (y - cy).abs() < qh;
    let cols = |x: i64| (x - cx).abs() < qw;
    let x0 = pads()
        .filter(|p| mid(p).0 < cx && rows(mid(p).1))
        .map(|p| p.rect.x1)
        .max()?;
    let x1 = pads()
        .filter(|p| mid(p).0 > cx && rows(mid(p).1))
        .map(|p| p.rect.x0)
        .min()?;
    let y0 = pads()
        .filter(|p| mid(p).1 < cy && cols(mid(p).0))
        .map(|p| p.rect.y1)
        .max()?;
    let y1 = pads()
        .filter(|p| mid(p).1 > cy && cols(mid(p).0))
        .map(|p| p.rect.y0)
        .min()?;
    let r = Rect { x0, y0, x1, y1 };
    let inside =
        |p: &Pad| p.rect.x0 < r.x1 && p.rect.x1 > r.x0 && p.rect.y0 < r.y1 && p.rect.y1 > r.y0;
    (x1 - x0 >= DENSE_INTERIOR_NM && y1 - y0 >= DENSE_INTERIOR_NM && !pads().any(inside))
        .then_some(r)
}

/// The least free interior, each way, of a dense part (K1).
pub const DENSE_INTERIOR_NM: i64 = 4_000_000;

/// True when `p` is inside the closed outline `edges` or on it, exactly
/// (crossings of a ray to +x, half-open in y).
pub(super) fn under(edges: &[Edge], p: (i64, i64)) -> bool {
    let mut inside = false;
    for &(a, b) in edges {
        let (dx, dy) = (i128::from(b.0 - a.0), i128::from(b.1 - a.1));
        let (px, py) = (i128::from(p.0 - a.0), i128::from(p.1 - a.1));
        if dx * py == dy * px && span(a, b).contains(Rect::point(p.0, p.1)) {
            return true;
        }
        if (a.1 > p.1) != (b.1 > p.1) && (dy > 0) == (px * dy < py * dx) {
            inside = !inside;
        }
    }
    inside
}

/// True when some edge of `edges` passes nearer than `r` to `p`, exactly.
pub(super) fn near(edges: &[Edge], p: (i64, i64), r: i64) -> bool {
    let r2 = i128::from(r) * i128::from(r);
    edges.iter().any(|&(a, b)| {
        let (dx, dy) = (i128::from(b.0 - a.0), i128::from(b.1 - a.1));
        let (px, py) = (i128::from(p.0 - a.0), i128::from(p.1 - a.1));
        let (l2, dot) = (dx * dx + dy * dy, px * dx + py * dy);
        if l2 == 0 || dot <= 0 {
            px * px + py * py < r2
        } else if dot >= l2 {
            let (qx, qy) = (px - dx, py - dy);
            qx * qx + qy * qy < r2
        } else {
            let cross = px * dy - py * dx;
            cross * cross < r2 * l2
        }
    })
}

/// True when the segments `a`–`b` and `c`–`d` cross or touch, exactly.
fn crosses((a, b): Edge, (c, d): Edge) -> bool {
    let side = |p: (i64, i64), q: (i64, i64), r: (i64, i64)| {
        let v = i128::from(q.0 - p.0) * i128::from(r.1 - p.1)
            - i128::from(q.1 - p.1) * i128::from(r.0 - p.0);
        v.signum()
    };
    let (d1, d2, d3, d4) = (side(c, d, a), side(c, d, b), side(a, b, c), side(a, b, d));
    d1 * d2 < 0 && d3 * d4 < 0
}

/// True when a track from `a` to `b`, of half-width `r`, puts copper in the
/// closed outline `edges`, exactly: as KiCad's `intersectsCourtyard` judges a
/// track, at its own width (`AET-WO-4415c`, `spike/4415/4415c/MEASURE-Q2.md`).
pub(crate) fn track_meets(edges: &[Edge], a: (i64, i64), b: (i64, i64), r: i64) -> bool {
    under(edges, a)
        || under(edges, b)
        || near(edges, a, r)
        || near(edges, b, r)
        || edges.iter().any(|&(p, q)| {
            near(&[(a, b)], p, r) || near(&[(a, b)], q, r) || crosses((a, b), (p, q))
        })
}

/// True when a track from `a` to `b` of half-width `half` comes within half
/// a pitch of putting copper in the closed outline `yard` (`AET-WO-4415c`
/// c2). Every point of a grid edge lies within half a pitch of one of its
/// nodes, so an edge between two nodes clear of it (`a == b`) keeps the
/// track's copper out of the courtyard.
pub(super) fn in_yard(yard: &[Edge], a: (i64, i64), b: (i64, i64), half: i64) -> bool {
    track_meets(yard, a, b, half + PITCH_NM / 2)
}

/// The neck `net` takes at `part`, by its width and the part's courtyard:
/// where its class lists the part (`AET-WO-4415c` c2).
pub(super) fn neck_at<'b>(
    board: &'b Board,
    part: &'b Part,
    net: &str,
) -> Option<(i64, &'b [Edge])> {
    neck_of(&board.stack, net)
        .filter(|n| n.parts.contains(&part.reference))
        .map(|n| (n.width_nm, part.courtyard.as_slice()))
}

/// The side a necked pad leaves by (`AET-WO-4415c` c2): the one whose
/// straight leg from its centre leaves `yard` soonest for a track of
/// half-width `half`, so the neck is the shortest; the first such side.
pub(super) fn neck_side(pad: &Pad, yard: &[Edge], half: i64) -> Option<usize> {
    (0..4)
        .filter_map(|side| {
            (1..=2 * ESCAPE_STEPS)
                .find(|&k| {
                    let p = outward(side, pad.rect.centre(), k * PITCH_NM);
                    !in_yard(yard, p, p, half)
                })
                .map(|k| (k, side))
        })
        .min()
        .map(|(_, side)| side)
}

/// The class neck that covers `net`, if any (`AET-WO-4415c`).
pub(crate) fn neck_of<'s>(
    stack: &'s crate::stack::Stack,
    net: &str,
) -> Option<&'s crate::stack::Neck> {
    stack
        .classes
        .iter()
        .find(|c| c.nets.iter().any(|n| n == net))
        .and_then(|c| c.neck.as_ref())
}

/// A declared neck judged on a routed board (`AET-WO-4415c`): each listed
/// part has a pad on one of its class's nets (`NeckPartOffClass`) and a
/// courtyard, where the neck is drawn and judged (`NeckPartNoCourtyard`), and the
/// class's tracks that meet the part's courtyard run at most the neck's
/// `max_length_nm` in all (`NeckTooLong`). The first refusal's kind, class
/// and message, in the classes' and the lists' order.
pub fn necks(board: &Board, routed: &Routed) -> Result<(), (&'static str, String, String)> {
    for c in &board.stack.classes {
        let Some(n) = &c.neck else { continue };
        for r in &n.parts {
            let part = board
                .parts
                .iter()
                .find(|p| {
                    &p.reference == r
                        && p.pads
                            .iter()
                            .any(|q| q.net.as_ref().is_some_and(|x| c.nets.contains(x)))
                })
                .ok_or_else(|| {
                    (
                        "NeckPartOffClass",
                        c.name.clone(),
                        format!(
                            "net class `{}` necks at `{r}`, which has no pad on the class's nets",
                            c.name
                        ),
                    )
                })?;
            if part.courtyard.is_empty() {
                return Err((
                    "NeckPartNoCourtyard",
                    c.name.clone(),
                    format!(
                        "net class `{}` necks at `{r}`, which has no courtyard to neck at",
                        c.name
                    ),
                ));
            }
            let length: f64 = routed
                .segments
                .iter()
                .filter(|s| {
                    c.nets.contains(&s.net)
                        && track_meets(&part.courtyard, s.start, s.end, s.width_nm / 2)
                })
                .map(|s| ((s.end.0 - s.start.0) as f64).hypot((s.end.1 - s.start.1) as f64))
                .sum();
            if length > n.max_length_nm as f64 {
                return Err((
                    "NeckTooLong",
                    c.name.clone(),
                    format!(
                        "net class `{}` necks {} mm at `{r}`'s courtyard, over its max_length_um {}",
                        c.name,
                        length / 1e6,
                        n.max_length_nm / 1000
                    ),
                ));
            }
        }
    }
    Ok(())
}

/// True when a via of radius `r` centred at `p` touches `pad`'s copper (its
/// box), exactly.
pub(super) fn touches(pad: &Pad, p: (i64, i64), r: i64) -> bool {
    gap2(pad.rect, Rect::point(p.0, p.1)) <= r * r
}

/// True when a via of radius `r` centred at `p` puts copper in `part`'s
/// courtyard, outside the part's own ring interior `hole` (K1).
pub(super) fn in_courtyard(part: &Part, hole: Option<Rect>, p: (i64, i64), r: i64) -> bool {
    !hole.is_some_and(|h| h.contains(Rect::point(p.0, p.1)))
        && (under(&part.courtyard, p) || near(&part.courtyard, p, r))
}

pub(super) fn owner(net: usize) -> u32 {
    u32::try_from(net + 1).unwrap_or(BLOCKED)
}

pub(super) fn opens(o: u32, who: u32) -> bool {
    o == FREE || o == who
}

/// A pad's pending escape corridor: when the pad meets exactly one side of
/// its footprint's pad field, the F.Cu nodes straight out from that side,
/// within [`CORRIDOR_HALF_NM`] of the pad's axis, each costing more the
/// nearer it is. A net that must cross a corridor then crosses it far out,
/// leaving the pad's own net room to escape and turn inside it.
pub(super) fn corridor(
    grid: &Grid,
    field: Rect,
    pad: &Pad,
    half: i64,
    beyond: i64,
) -> Vec<(usize, u32)> {
    let r = pad.rect;
    let sides = [
        r.x0 == field.x0,
        r.x1 == field.x1,
        r.y0 == field.y0,
        r.y1 == field.y1,
    ];
    if sides.iter().filter(|s| **s).count() != 1 {
        return Vec::new();
    }
    let (cx, cy) = r.centre();
    let reach = CORRIDOR_DEPTH * PITCH_NM + beyond;
    let h = half - 1;
    let (area, from) = match sides {
        [true, ..] => (
            Rect {
                x0: field.x0 - reach,
                y0: cy - h,
                x1: field.x0 - 1,
                y1: cy + h,
            },
            0,
        ),
        [_, true, ..] => (
            Rect {
                x0: field.x1 + 1,
                y0: cy - h,
                x1: field.x1 + reach,
                y1: cy + h,
            },
            1,
        ),
        [_, _, true, _] => (
            Rect {
                x0: cx - h,
                y0: field.y0 - reach,
                x1: cx + h,
                y1: field.y0 - 1,
            },
            2,
        ),
        _ => (
            Rect {
                x0: cx - h,
                y0: field.y1 + 1,
                x1: cx + h,
                y1: field.y1 + reach,
            },
            3,
        ),
    };
    grid.nodes(area)
        .map(|n| {
            let (x, y) = grid.at(n);
            let depth = match from {
                0 => field.x0 - x,
                1 => x - field.x1,
                2 => field.y0 - y,
                _ => y - field.y1,
            };
            let left = (reach - depth).clamp(0, CORRIDOR_DEPTH * PITCH_NM) / PITCH_NM;
            (n, u32::try_from(left).unwrap_or(0) * CORRIDOR_COST)
        })
        .collect()
}

/// How far a point inside `o` is from its nearest side.
pub(super) fn to_edge(o: Rect, (x, y): (i64, i64)) -> i64 {
    (x - o.x0).min(o.x1 - x).min(y - o.y0).min(o.y1 - y)
}

/// See [`Router::zone_core`]. `clearance` is the declared one.
pub(super) fn zone_core(
    grid: &Grid,
    region: &[Rect],
    clearance: i64,
    tracks: impl Iterator<Item = Shape>,
    vias: impl Iterator<Item = Shape>,
) -> Vec<bool> {
    let reach = clearance + MIN_THICKNESS_NM / 2 + EPS_NM;
    let mut core = vec![true; grid.len()];
    for (n, c) in core.iter_mut().enumerate() {
        let (x, y) = grid.at(n);
        let t = EDGE_NM + MIN_THICKNESS_NM / 2 + EPS_NM;
        if !covers(
            region,
            Rect {
                x0: x - t,
                y0: y - t,
                x1: x + t,
                y1: y + t,
            },
        ) {
            *c = false;
        }
    }
    for shape in tracks.chain(vias) {
        let r = shape.r + reach;
        for n in grid.nodes(shape.rect.grow(r)) {
            let (x, y) = grid.at(n);
            if gap2(shape.rect, Rect::point(x, y)) < r * r {
                core[n] = false;
            }
        }
    }
    core
}

/// The label most often given, the lowest on a tie.
pub(super) fn main_label(labels: &[Option<usize>]) -> Option<usize> {
    let mut count: BTreeMap<usize, usize> = BTreeMap::new();
    for l in labels.iter().flatten() {
        *count.entry(*l).or_default() += 1;
    }
    count
        .iter()
        .max_by_key(|&(l, c)| (*c, Reverse(*l)))
        .map(|(l, _)| *l)
}

/// The connected parts of `core` holding each of `seeds`: a label per seed,
/// `None` where the seed is not in the core.
pub(super) fn components(
    grid: &Grid,
    core: &[bool],
    seeds: &[usize],
    work: &mut u64,
) -> Vec<Option<usize>> {
    let mut label = vec![usize::MAX; grid.len()];
    let mut out = Vec::new();
    let mut next = 0;
    for &s in seeds {
        if !core[s] {
            out.push(None);
            continue;
        }
        if label[s] == usize::MAX {
            let mut stack = vec![s];
            label[s] = next;
            while let Some(n) = stack.pop() {
                *work += 1;
                for d in 0..4 {
                    if let Some(m) = grid.step(n, d)
                        && core[m]
                        && label[m] == usize::MAX
                    {
                        label[m] = next;
                        stack.push(m);
                    }
                }
            }
            next += 1;
        }
        out.push(Some(label[s]));
    }
    out
}

/// What a stitched net's fill is called in a refusal: `B.Cu zone`, or
/// `In1.Cu plane`.
pub(super) fn zone_name(stack: &crate::stack::Stack, net: &str) -> String {
    match stack.plane_of(net) {
        Some(layer) => format!("{layer} plane"),
        None => "B.Cu zone".to_owned(),
    }
}

/// A pad's centre as (y, x): the key of every geometric order (order B).
pub(super) fn yx(pad: &Pad) -> (i64, i64) {
    let (x, y) = pad.rect.centre();
    (y, x)
}

/// Each routed net's pads, in order: by centre, y then x (order B). Two pads
/// of one net with one centre keep the order of `board.parts`; [`check`]
/// refuses two such pads of different nets.
pub(super) fn net_pads(board: &Board) -> BTreeMap<String, Vec<PadRef>> {
    let mut out: BTreeMap<String, Vec<PadRef>> = BTreeMap::new();
    for (part, p) in board.parts.iter().enumerate() {
        for (i, pad) in p.pads.iter().enumerate() {
            if let Some(net) = &pad.net {
                out.entry(net.clone()).or_default().push((part, i));
            }
        }
    }
    for list in out.values_mut() {
        list.sort_by_key(|&(p, i)| yx(&board.parts[p].pads[i]));
    }
    out
}
