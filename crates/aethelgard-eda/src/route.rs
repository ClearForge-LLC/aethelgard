//! The router (`AET-WO-1302`): tracks on F.Cu and B.Cu and vias from a
//! deterministic, integer-only grid search. At 2 copper layers ground is an
//! unfilled zone on B.Cu that the gate's `--refill-zones` fills (`AET-WO-1300`
//! S4.3). At 4 (`AET-WO-4100`, S-P-P-S) each inner layer is an unfilled plane
//! of one declared net, ground and one domain: each pad of a plane net is
//! joined by F.Cu to a through via in the plane, as ground's pads are to the
//! zone, and B.Cu carries tracks only. Track width and clearance are the
//! specification's (`board.rules`), carried by [`Board::stack`].
//!
//! - **The grid** is [`PITCH_NM`], which divides the LQFP's 0.5 mm pitch, so
//!   every LQFP pad centre is a node. Moves are axis-aligned, so every track
//!   is a horizontal or vertical segment and every clearance below is an
//!   exact integer distance between boxes.
//! - **Spacing.** A node is open to a net only if a track centred there keeps
//!   [`CLEARANCE_NM`] from all foreign copper (pads with no net included) and
//!   [`EDGE_NM`] from the board edge, plus a margin `EPS_NM` that covers the
//!   chord between two open nodes (asserted below). A via site keeps the same
//!   from both layers' copper, and [`HOLE_GAP_NM`] between holes.
//! - **Escape.** On F.Cu no track crosses a footprint's pad field (the box
//!   around its pads) except inside its own pad, so every pad is left
//!   straight out across the field's edge. At the LQFP, where the 0.2 mm gap
//!   between pads admits no track, that is the only way out, except inward:
//!   a dense part's ring interior ([`ring_interior`], `AET-WO-1307` K1) is
//!   open to every net's F.Cu tracks and through vias.
//! - **Courtyards.** No via's copper enters a part's courtyard, except a via
//!   inside that part's own ring interior (K1); [`check`] refuses one.
//! - **Order** (`AET-WO-1307` order B): a fact about the board, not its
//!   names. Nets with two or more pads, `unconnected-…` aside, stitched nets
//!   first, then by pad count ascending, then by their pads' centres; a name
//!   decides only between two nets whose pads coincide, which [`check`]
//!   refuses. The nets are indexed in that order, so every index-ordered
//!   choice (the queue, the blockers taken up, ties) follows it. A net's pads
//!   are ordered by centre (y, then x), and a multi-pad net grows as a tree
//!   from its first, joining the nearest pad next. Ground is not tracked
//!   between pads: each ground pad is joined by F.Cu to a via, or to ground
//!   copper that already has one, and the B.Cu zone joins the vias.
//! - **Rip-up and retry.** When a connection finds no free path, a soft
//!   search that may cross other nets' copper, at a price, names the nets in
//!   the way. They and the stuck net are taken up; the stuck net is routed
//!   again first, then they are. The nodes contested cost every later search
//!   more. At most [`RIPUPS`] nets are taken up in all; past that, or when
//!   even the soft search finds nothing, the net is named and routing fails
//!   closed.
//! - **Ties** go to the lower state index: never to a hash or an address.
//! - **Classes** (`AET-WO-1308`): each net is laid by its rule
//!   ([`crate::stack::Rule`]): its class's width and via, its pair's width,
//!   or the board's. Each distinct rule has its own occupancy maps, every
//!   reach computed at that rule's width and via against each piece of
//!   copper's own, so a board that declares no class has one rule and is
//!   routed exactly as before. Clearance is the declared one for every class
//!   (FEEDBACK F2).
//! - **Pairs** (`AET-WO-1308` §1.3): each declared pair is laid first and
//!   whole by [`Router::route_pair`], on F.Cu with no via, and its copper is
//!   fixed; [`pairs`] judges it from the copper alone.
//! - **Rotation** (`AET-WO-1308` §1.5): a part at a right angle is read by
//!   [`part`] through [`rotate`], as KiCad places it (measured).
//!
//! Before the copper is returned, [`check`] and [`connectivity`] judge it
//! exactly, without the grid's margins.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, VecDeque};

use crate::pcb::Rect;
use crate::rules::FLOOR_NM;
use crate::stack::Rule;

/// The grid's pitch.
pub const PITCH_NM: i64 = 125_000;
/// The gate's Default net class via: 0.6 mm, drilled 0.3 mm.
pub const VIA_NM: i64 = 600_000;
pub const DRILL_NM: i64 = 300_000;
/// Copper to the board edge (one source: the envelope's hole rule reads it).
pub const EDGE_NM: i64 = aethelgard_ir::envelope::EDGE_CLEARANCE_UM as i64 * 1000;
/// Hole to hole: KiCad's default minimum.
pub const HOLE_GAP_NM: i64 = aethelgard_ir::thermal::HOLE_GAP_UM as i64 * 1000;
/// The zone's minimum width, as the zone states it.
pub const MIN_THICKNESS_NM: i64 = 250_000;
/// A relieved pad's gap to the fill and its spokes' width, as the zone
/// states them (`thermal_gap`, `thermal_bridge_width`).
pub const THERMAL_GAP_NM: i64 = aethelgard_ir::thermal::THERMAL_GAP_UM as i64 * 1000;
pub const THERMAL_BRIDGE_NM: i64 = 500_000;
/// The net the B.Cu zone carries at 2 layers, and one plane at 4.
pub const GROUND: &str = crate::schematic::GND;
/// How many nets may be taken up, in all, to make way for others.
pub const RIPUPS: usize = 500;
/// The most work one routing may do before it is refused by name
/// (`RouterWorkExceeded`, `AET-WO-1323` D1): each state a search expands, and
/// each node a fill flood visits, counts one. So do each source a search
/// seeds, each (pad, tree node) pair the nearest-pad index takes and each
/// pad it picks from, and each pair the final check judges (`AET-WO-1324`):
/// every part of a routing that grows faster than its states. A count, never
/// a clock, so a board's answer cannot depend on the machine. Sized at
/// `1323` §1.1; measured with `1324`'s charges: the heaviest routing any test
/// makes did 177.1 M (d3 shifted, under U1), the heaviest committed
/// specification 136.2 M (`sentinel-02-power`, 38.9 %); `1307` A4's
/// adversary reaches it in under a minute, where it took 203 s to [`RIPUPS`].
pub const WORK: u64 = 350_000_000;

/// Added to every reach on the grid. Two open nodes a pitch apart are each
/// at least `R + EPS` from an obstacle, so the chord between them stays at
/// least `sqrt((R + EPS)² - (PITCH/2)²)` from it, which is `R` or more when
/// `2·R·EPS ≥ PITCH²/4`. The smallest reach is a track's to a pad.
const EPS_NM: i64 = 10_000;
// At the floor; a declared width or clearance is never below it (`validate`).
const _: () = assert!(8 * (FLOOR_NM + FLOOR_NM / 2) * EPS_NM >= PITCH_NM * PITCH_NM);
const _: () = assert!(500_000 % PITCH_NM == 0);
const _: () = assert!(PITCH_NM < MIN_THICKNESS_NM);
const _: () = assert!(EDGE_NM >= FLOOR_NM);

/// The largest grid routed, per layer: 250 mm square at this pitch.
const MAX_NODES: usize = 4_000_000;
/// A search's window around its ends, in pitches; then the whole board.
const WINDOWS: [usize; 2] = [16, 64];

/// A pending escape corridor's depth in pitches (2 mm), and its cost per
/// node per pitch nearer the pad.
const CORRIDOR_DEPTH: i64 = 16;
const CORRIDOR_COST: u32 = 2;

/// The half side of the square about a buck's thermal pad where a passing
/// track is priced on F.Cu (`AET-WO-4411` (b)): its area is `ratio_permille`
/// of the copper the buck's screen needs, so the pour can reach it with the
/// block's own pads cut out.
fn pour_half_nm(need_mm2: i64, ratio_permille: i64) -> i64 {
    let side_um = (need_mm2 * ratio_permille * 1_000).isqrt();
    side_um * 1000 / 2
}

/// The pour ladder's steps after step 0, in the order tried: each the
/// square's area about a buck's thermal pad, per mille of the copper its
/// screen needs. Engine constants, as the capacitance ladder's rungs are.
pub const POUR_STEPS: [i64; 4] = [1_000, 1_250, 1_500, 1_750];

/// The square a pour ladder's step prices about each buck's thermal pad, in
/// permille ([`Rung::pour_step`]): none at step 0, today's routing; step k at
/// [`POUR_STEPS`]`[k - 1]`; none past the last step. The one statement of it,
/// for `emit`'s report and `extract`'s (`AET-WO-4432`: `extract` read
/// `POUR_STEPS[k]`, a step too far).
pub fn pour_square_permille(step: usize) -> Option<i64> {
    step.checked_sub(1).and_then(|k| POUR_STEPS.get(k).copied())
}

/// A track's cost per F.Cu node about a buck's thermal pad, against
/// [`STEP_F`]'s 2 and [`STEP_B`]'s 6: through it is the dearest way across.
const EXIT_COST: u32 = 40;
/// A net is a buck's own when every pad of it lies this near the buck's
/// courtyard: its loop parts' bounds reach 5 mm.
const LOCAL_NM: i64 = 6_000_000;

const STEP_F: u32 = 2;
const STEP_B: u32 = 6;
const BEND: u32 = 1;
const VIA_COST: u32 = 24;

/// One routing of a board, as the capacitance ladder tries it
/// (`AET-WO-1314`, ruling 6982875594 D3): the price of a via on a net with a
/// declared capacitance bound, and whether those nets are routed right
/// after the stitched ones. [`Rung::TODAY`] is the router as it was; a board
/// without `fab_tolerances` is only ever routed at it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rung {
    pub bounded_via_cost: u32,
    pub bounded_first: bool,
    /// The pour ladder's step (`AET-WO-4411` (b), ruled 2026-11-26T00:22Z):
    /// 0 prices nothing, today's routing; step k prices a passing track
    /// about each buck's thermal pad at [`POUR_STEPS`]`[k - 1]`.
    pub pour_step: usize,
}

impl Rung {
    pub const TODAY: Rung = Rung {
        bounded_via_cost: VIA_COST,
        bounded_first: false,
        pour_step: 0,
    };
}

/// The ladder's rungs, in the order tried: today's routing, a bounded net's
/// via at 48, 96 and 320 (2, 4 and 13 times [`VIA_COST`]), then each of
/// those with the bounded nets routed first. Engine constants, like the
/// step costs: measured at `AET-WO-1314`'s stop, where no single rung held
/// Sentinel-03's bounds at every ring and some rung held them at each.
pub const RUNGS: [Rung; 8] = {
    const fn r(bounded_via_cost: u32, bounded_first: bool) -> Rung {
        Rung {
            bounded_via_cost,
            bounded_first,
            pour_step: 0,
        }
    }
    [
        r(VIA_COST, false),
        r(48, false),
        r(96, false),
        r(320, false),
        r(VIA_COST, true),
        r(48, true),
        r(96, true),
        r(320, true),
    ]
};
/// How many via nodes one connection may ban before it gives up a window.
const BANS: usize = 16;
/// A soft search's price for crossing another net's copper.
const SOFT_COST: u32 = 400;
/// What a contested node costs every later search, each time contested.
const HISTORY_COST: u32 = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Layer {
    F,
    B,
}

impl Layer {
    pub fn name(self) -> &'static str {
        match self {
            Layer::F => "F.Cu",
            Layer::B => "B.Cu",
        }
    }
    fn index(self) -> usize {
        self as usize
    }
    fn other(self) -> Layer {
        match self {
            Layer::F => Layer::B,
            Layer::B => Layer::F,
        }
    }
}

/// A pad's copper: its box (a superset of a rounded rectangle) and the
/// rounding radius. A front SMD pad has no drill; a through-hole pad
/// (`AET-WO-1309`) has the same copper on every copper layer, around a round
/// plated hole at its centre.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pad {
    pub number: String,
    pub net: Option<String>,
    pub rect: Rect,
    pub corner_nm: i64,
    pub drill_nm: Option<i64>,
    /// A through-hole pad's own `zone_connect`: how KiCad's fill meets it.
    /// The engine writes the declared join there, because KiCad 10.0.7's
    /// refill takes it from the pad and not from a custom rule (measured,
    /// FEEDBACK B2); `check` requires exactly the declared one. An SMD pad
    /// on a pour carries `Solid` (`zone_connect 2`), `Relief` (`1`, or none
    /// written: the zone's own connection, KiCad's default relief, which
    /// joins the pad, measured, `AET-WO-4433` (1)) or `None` (`0`, a small
    /// passive's, which the fill never joins). `pour`'s join test credits
    /// only `Solid` (`AET-WO-4432` (a)): a relief joins along its spokes
    /// only, and keeps no piece through a pad that joins nothing else
    /// (`AET-WO-4433`, ruled (a)).
    pub join: Option<crate::stack::Join>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub reference: String,
    /// The footprint's rotation: 0, 90, 180 or 270 ([`rotate`]).
    pub rotation: u16,
    pub pads: Vec<Pad>,
    /// The front courtyard's outline, as straight edges in board
    /// coordinates; empty for a footprint with none.
    pub courtyard: Vec<Edge>,
    /// Its keepout zones (`AET-WO-4300d2` D2 (a), `RUL-03`): areas where no
    /// copper of the kinds each forbids may be, routed around and judged.
    pub keepouts: Vec<Keepout>,
    /// Its keepout zones on inner copper layers (`AET-WO-4411`: a radio
    /// module's, one per copper layer as ruled D4), each a rectangle with
    /// what it forbids there: vias, and fills. No track runs on an inner
    /// layer here; those layers are planes.
    pub inner_keepouts: Vec<InnerKeepout>,
}

/// A footprint's keepout on an inner copper layer, in board coordinates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InnerKeepout {
    pub layer: String,
    pub rect: Rect,
    pub vias: bool,
    pub fill: bool,
}

/// A footprint's keepout zone, in board coordinates: a rectangle on one
/// copper layer, with what it forbids there. A vendored footprint's (the
/// ICM-20948's no-copper area under its die) is the only kind modelled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Keepout {
    pub layer: Layer,
    pub rect: Rect,
    pub tracks: bool,
    pub vias: bool,
    pub pads: bool,
    pub fill: bool,
}

/// A straight edge of an outline, end to end.
pub type Edge = ((i64, i64), (i64, i64));

/// What the router routes: the outline, every footprint's copper pads, and
/// the board the specification declares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    pub outline: Rect,
    pub parts: Vec<Part>,
    pub stack: crate::stack::Stack,
}

impl Board {
    fn w(&self) -> i64 {
        self.stack.width_nm
    }
    fn s(&self) -> i64 {
        self.stack.clearance_nm
    }
    /// How far the centre of a track laid by `rule` must stay from foreign
    /// copper on the grid.
    fn track_reach(&self, rule: Rule) -> i64 {
        self.s() + rule.width_nm / 2 + EPS_NM
    }
    fn via_reach(&self, rule: Rule) -> i64 {
        self.s() + rule.via_nm / 2 + EPS_NM
    }
    /// Half a corridor's width: a foreign track centred nearer than this to
    /// the pad's axis blocks the pad's straight escape.
    fn corridor_half(&self, rule: Rule) -> i64 {
        self.s() + rule.width_nm
    }
    /// The rule `net`'s copper is laid and judged by (`AET-WO-1308`).
    fn rule(&self, net: &str) -> Rule {
        self.stack.rule(net)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Segment {
    pub net: String,
    pub layer: Layer,
    pub start: (i64, i64),
    pub end: (i64, i64),
    /// The track's own width, nm (`AET-WO-4415c`): every judge reads it here,
    /// never from the net's class.
    pub width_nm: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Via {
    pub net: String,
    pub at: (i64, i64),
}

/// One zone, as drawn or read (`AET-WO-4415` f, DESIGN §3): its net, its
/// KiCad layer and its region, a union of axis-aligned rectangles. The
/// board's outline is one rectangle, and the only region drawn but a split
/// ground's (g1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Zone {
    pub net: String,
    pub layer: String,
    pub region: Vec<Rect>,
}

impl Zone {
    /// `net`'s zone on `layer` over the whole board.
    pub fn outline(net: &str, layer: &str, outline: Rect) -> Self {
        Zone {
            net: net.to_owned(),
            layer: layer.to_owned(),
            region: vec![outline],
        }
    }
}

/// Whether the closed box `b` lies inside the union of `region`'s closed
/// rectangles: every sub-box between the rectangles' edges inside `b` lies
/// in one of them. For one rectangle it is the comparison every reader of a
/// zone made against the outline: a point's distance to the edge at least
/// t is the box of half-side t around it covered.
pub fn covers(region: &[Rect], b: Rect) -> bool {
    // one rectangle, as every zone but a split ground's: no allocation
    if let [r] = region {
        return r.x0 <= b.x0
            && b.x0 <= b.x1
            && b.x1 <= r.x1
            && r.y0 <= b.y0
            && b.y0 <= b.y1
            && b.y1 <= r.y1;
    }
    let cuts = |lo: i64, hi: i64, edges: &mut dyn Iterator<Item = i64>| {
        let mut v: Vec<i64> = std::iter::once(lo)
            .chain(edges.filter(|&e| lo < e && e < hi))
            .chain(std::iter::once(hi))
            .collect();
        v.sort_unstable();
        v.dedup();
        // each piece by its midpoint (doubled); a degenerate side by itself
        if v.len() == 1 {
            vec![2 * v[0]]
        } else {
            v.windows(2).map(|w| w[0] + w[1]).collect::<Vec<i64>>()
        }
    };
    let xs = cuts(b.x0, b.x1, &mut region.iter().flat_map(|r| [r.x0, r.x1]));
    let ys = cuts(b.y0, b.y1, &mut region.iter().flat_map(|r| [r.y0, r.y1]));
    b.x0 <= b.x1
        && b.y0 <= b.y1
        && xs.iter().all(|&x2| {
            ys.iter().all(|&y2| {
                region
                    .iter()
                    .any(|r| 2 * r.x0 <= x2 && x2 <= 2 * r.x1 && 2 * r.y0 <= y2 && y2 <= 2 * r.y1)
            })
        })
}

/// The copper the router adds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Routed {
    pub segments: Vec<Segment>,
    pub vias: Vec<Via>,
    /// Each zone: its net, KiCad layer name and region (`AET-WO-4415` f).
    pub zones: Vec<Zone>,
    /// The thermal-via arrays under declared pads (`AET-WO-1309` §1.2).
    pub arrays: Vec<Array>,
    /// How many nets were taken up and routed again (not read back from a
    /// board).
    pub ripups: usize,
}

impl Routed {
    /// The region of `net`'s zone on `layer` (`AET-WO-4415` f), `net` as the
    /// stack spells it; the whole board when none is held. A read board holds
    /// a zone for every plane (`read.rs` refuses one that does not), so that
    /// is a thermal pour, which the emitter adds at write, or a unit test's
    /// planted `Routed`.
    pub fn region_of(&self, net: &str, layer: &str, outline: Rect) -> Vec<Rect> {
        self.zones
            .iter()
            .find(|z| z.net == net && z.layer == layer)
            .map_or_else(|| vec![outline], |z| z.region.clone())
    }
}

impl Routed {
    pub fn length_nm(&self) -> i64 {
        self.segments
            .iter()
            .map(|s| (s.end.0 - s.start.0).abs() + (s.end.1 - s.start.1).abs())
            .sum()
    }
}

/// A thermal-via array: the pad it is under, its net and its vias' centres,
/// sorted. Each via is drilled and sized as the pad's declared rule says.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Array {
    pub reference: String,
    pub pad: String,
    pub net: String,
    pub via_nm: i64,
    pub drill_nm: i64,
    pub at: Vec<(i64, i64)>,
}

/// A net the router could not complete, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unroutable {
    pub net: String,
    pub why: String,
    /// Set when the board is refused because a run of a part's pads has no
    /// escape (`AET-WO-1310` D1): the part's reference and the pads.
    /// Boxed (`AET-WO-4431`) so the refusal stays small beside `left`.
    pub exhausted: Option<Box<(String, Vec<String>)>>,
    /// Set when the routing is refused for its work (`AET-WO-1323` D1): the
    /// bound it passed.
    pub work_bound: Option<u64>,
    /// Set when the board is refused for a declared neck (`AET-WO-4415c`
    /// c2): the refusal's kind and the class.
    pub neck: Option<Box<(&'static str, String)>>,
    /// `AET-WO-4431`: where the router gave up on a net in its rip-up loop
    /// (its rip-up bound, its work bound, or a net it cannot lay), the nets
    /// not yet laid, in queue order: that net, then those still queued.
    /// Report-only: filled as the router returns, never read by it. Empty
    /// for every other refusal, the fill stage's give-ups included.
    pub left: Vec<String>,
}

/// Routes `board`: every net with two or more pads, `unconnected-…` aside.
pub fn route(board: &Board) -> Result<Routed, Unroutable> {
    route_with(board, Rung::TODAY)
}

/// [`route`] at one rung of the capacitance ladder.
pub fn route_with(board: &Board, rung: Rung) -> Result<Routed, Unroutable> {
    route_measured(board, rung, WORK).map(|(routed, _)| routed)
}

/// [`route_with`] under `limit` units of work in place of [`WORK`], and the
/// work it did: how a test sizes the bound and plants a board one unit over.
pub fn route_measured(board: &Board, rung: Rung, limit: u64) -> Result<(Routed, u64), Unroutable> {
    match route_run(board, rung, limit, false)? {
        Outcome::Routed(routed, work) => Ok((routed, work)),
        Outcome::Assigned(_) => unreachable!("a route call routes"),
    }
}

/// `AET-WO-4415b` (ruled 2026-11-29T13:56Z): the laying order of `board`'s
/// held fan-outs ([`Fanout::covered`]), searched once, on the router as
/// [`Rung::TODAY`] sets it up, under [`WORK`]: each rung then lays it
/// ([`Fanout::order`]) rather than searching again, the bound on the emit's
/// cost. Empty for a board that covers no pad.
pub fn assign(board: &Board) -> Result<Vec<(String, String, bool)>, Unroutable> {
    if board.stack.fanout.covered.is_empty() {
        return Ok(Vec::new());
    }
    match route_run(board, Rung::TODAY, WORK, true)? {
        Outcome::Assigned(order) => Ok(order),
        Outcome::Routed(..) => Ok(Vec::new()),
    }
}

/// What [`route_run`] returns: the routed board and its work, or (asked
/// for) the fan-outs' laying order alone.
enum Outcome {
    Routed(Routed, u64),
    Assigned(Vec<(String, String, bool)>),
}

fn route_run(
    board: &Board,
    rung: Rung,
    limit: u64,
    assign_only: bool,
) -> Result<Outcome, Unroutable> {
    let fail = |net: &str, why: String| Unroutable {
        net: net.to_owned(),
        why,
        exhausted: None,
        work_bound: None,
        neck: None,
        left: Vec::new(),
    };
    let over = |net: &str, work: u64| Unroutable {
        net: net.to_owned(),
        why: format!(
            "the router's work passed its bound, {limit} search steps and fill nodes, while routing {net} ({work} done)"
        ),
        exhausted: None,
        work_bound: Some(limit),
        neck: None,
        left: Vec::new(),
    };
    let grid = Grid::new(board.outline).ok_or_else(|| {
        fail(
            "",
            format!(
                "the board, {} x {} mm, is larger than the router's {MAX_NODES}-node grid",
                (board.outline.x1 - board.outline.x0) / 1_000_000,
                (board.outline.y1 - board.outline.y0) / 1_000_000
            ),
        )
    })?;
    let pads = net_pads(board);
    // The stitched nets, the filled ones: ground at 2 layers (the B.Cu zone);
    // at 4, each plane's net. Their stitching is laid before any net is
    // tracked.
    let is_stitched = |n: &str| filled(&board.stack, n);
    // Order B: each net's index is its rank by (stitched first, pad count,
    // its pads' centres), the name last; so is every choice made by index.
    let mut nets: Vec<String> = pads.keys().cloned().collect();
    nets.sort_by_cached_key(|name| {
        let list = &pads[name];
        let at: Vec<(i64, i64)> = list
            .iter()
            .map(|&(p, i)| yx(&board.parts[p].pads[i]))
            .collect();
        // the rung's: a bounded net right after the stitched ones
        let first = rung.bounded_first && board.stack.bounded.iter().any(|b| b == name);
        // An oscillator net beside a crystal (`AET-WO-4240c` §1.6) right
        // after the stitched ones; on a board with none, every net ties here.
        let oscillator = board.stack.oscillator.iter().any(|o| o == name);
        (
            !is_stitched(name),
            !oscillator,
            !first,
            list.len(),
            at,
            name.clone(),
        )
    });
    let pads: Vec<Vec<PadRef>> = nets.iter().map(|n| pads[n].clone()).collect();
    let order: Vec<usize> = (0..nets.len())
        // belt-and-suspenders: an `unconnected-` net is one pin's alone
        // (`pcb::pin_nets`, and parity refuses two), so the pad count already
        // skips it; this keeps a track from ever joining one.
        .filter(|&i| pads[i].len() > 1 && !nets[i].starts_with(crate::parity::UNCONNECTED))
        .collect();
    let stitched: Vec<usize> = (0..nets.len()).filter(|&i| is_stitched(&nets[i])).collect();
    let arrays = arrays(board).map_err(|why| fail("", why))?;
    let index = |name: &str| nets.iter().position(|n| n == name);
    let mut r = Router::new(board, grid, nets.clone(), &arrays, rung.pour_step);
    r.limit = limit;
    for (cost, net) in r.via_cost.iter_mut().zip(&nets) {
        if board.stack.bounded.iter().any(|b| b == net) {
            *cost = rung.bounded_via_cost;
        }
    }
    // An oscillator net is laid on F.Cu with no via, however often it is
    // routed again (`AET-WO-4240c` §1.6).
    for (free, net) in r.via_free.iter_mut().zip(&nets) {
        *free = board.stack.oscillator.iter().any(|o| o == net);
    }
    if let Some(o) = board.stack.oscillator.iter().find(|o| index(o).is_none()) {
        return Err(fail(o, "an oscillator net has no pad on the board".into()));
    }
    if let Some((reference, pads)) = r.exhausted.clone() {
        return Err(Unroutable {
            net: String::new(),
            why: format!(
                "{reference} pads {} have no escape: no lane on which this run of adjacent connected pads reaches the grid at its width and clearance",
                pads.join(", ")
            ),
            exhausted: Some(Box::new((reference, pads))),
            work_bound: None,
            neck: None,
            left: Vec::new(),
        });
    }
    // `AET-WO-4415c` c2, (A) as a check (ruled 2026-11-29T20:31Z): a pad of a
    // necked class's net that no track of the class's width can end at, on a
    // part its neck does not list, is refused by name and never necked.
    for &net in &order {
        let Some(class) = board
            .stack
            .classes
            .iter()
            .find(|c| c.nets.contains(&nets[net]))
        else {
            continue;
        };
        let Some(neck) = &class.neck else { continue };
        for &(p, i) in &pads[net] {
            let (part, pad) = (&board.parts[p], &board.parts[p].pads[i]);
            if !neck.parts.contains(&part.reference) && r.ends(pad, net).is_empty() {
                return Err(Unroutable {
                    net: nets[net].clone(),
                    why: format!(
                        "net class `{}` ends no track of its {} µm width at `{}` pad {}, and its neck does not list `{}`",
                        class.name,
                        r.rule(net).width_nm / 1000,
                        part.reference,
                        pad.number,
                        part.reference
                    ),
                    exhausted: None,
                    work_bound: None,
                    neck: Some(Box::new(("NeckUndeclared", class.name.clone()))),
                    left: Vec::new(),
                });
            }
        }
    }
    // Each declared pair first, whole, on the bare board (`AET-WO-1308`):
    // its copper is fixed, and its nets leave the queue. A board with no
    // pair is routed as before.
    let mut paired = BTreeSet::new();
    for pair in &board.stack.pairs {
        let (Some(p), Some(n)) = (index(&pair.nets[0]), index(&pair.nets[1])) else {
            return Err(fail(
                &pair.nets[0],
                format!("pair `{}`: a conductor has no pad on the board", pair.name),
            ));
        };
        r.release(p, true);
        r.release(n, true);
        if let Err(why) = r.route_pair(pair, (p, n), [&pads[p], &pads[n]]) {
            return Err(if r.over() {
                over(&pair.nets[0], r.work)
            } else {
                fail(&pair.nets[0], why)
            });
        }
        r.fixed[p] = true;
        r.fixed[n] = true;
        paired.extend([p, n]);
    }
    // The pairs' own copper judged now, before any other net is laid
    // (`AET-WO-1323` D4): a pair the judge refuses is refused by its name,
    // never by what a later net or `connectivity` meets first.
    if !board.stack.pairs.is_empty() {
        let laid = Routed {
            segments: r
                .segments()
                .into_iter()
                .filter(|s| board.stack.pairs.iter().any(|p| p.nets.contains(&s.net)))
                .collect(),
            ..Routed::default()
        };
        pairs(board, &laid).map_err(|why| fail("", why))?;
    }
    let mut queue: VecDeque<usize> = order
        .iter()
        .copied()
        .filter(|i| !paired.contains(i))
        .collect();
    // `AET-WO-4415b`: each covered pad's fan-out, laid and held before any
    // net is queued, in the order [`assign`] chose; searched here where none
    // was chosen. With no pad covered, nothing is held: today's router.
    let fan = &board.stack.fanout;
    // a part's pad by number, with its routed net
    let pad = |reference: &str, number: &str| {
        board
            .parts
            .iter()
            .enumerate()
            .filter(|(_, p)| p.reference == reference)
            .find_map(|(k, p)| {
                let i = p.pads.iter().position(|q| q.number == number)?;
                let net = index(p.pads[i].net.as_deref()?)?;
                Some((net, (k, i)))
            })
    };
    if !fan.covered.is_empty() {
        let at = |reference: &str, number: &str| {
            pad(reference, number).ok_or_else(|| {
                fail(
                    "",
                    format!("{reference}.{number}, a covered pin, is no pad of a routed net"),
                )
            })
        };
        let order = if fan.order.is_empty() {
            let mut covered = Vec::new();
            for c in &fan.covered {
                let pad = at(&c.reference, &c.pad)?;
                if !covered.contains(&pad) {
                    covered.push(pad);
                }
            }
            r.assign(&covered)
        } else {
            let order = fan
                .order
                .iter()
                .map(|(reference, number, deep)| at(reference, number).map(|(n, p)| (n, p, *deep)))
                .collect::<Result<Vec<_>, _>>()?;
            r.lay(&order);
            order
        };
        if r.over() {
            return Err(over("a held fan-out", r.work));
        }
        if assign_only {
            return Ok(Outcome::Assigned(
                order
                    .iter()
                    .map(|&(_, p, deep)| {
                        let (part, i) = p;
                        (
                            board.parts[part].reference.clone(),
                            board.parts[part].pads[i].number.clone(),
                            deep,
                        )
                    })
                    .collect(),
            ));
        }
    }
    // `AET-WO-4423` A4: each tap side, by its net, ending in the first of
    // the part's pads on that net. A side with no such pad is laid as any
    // pad, and `tap` refuses it by name.
    for s in &board.stack.senses {
        let Some((net, pin)) = pad(&s.monitor, &s.pin) else {
            continue;
        };
        let with = board
            .parts
            .iter()
            .enumerate()
            .filter(|(_, p)| p.reference == s.bypass)
            .find_map(|(k, p)| {
                let i = p
                    .pads
                    .iter()
                    .position(|q| q.net.as_ref() == Some(&nets[net]))?;
                Some((k, i))
            });
        let at =
            s.at.iter()
                .filter_map(|n| pad(&s.part, n))
                .find(|&(n, _)| n == net);
        if let Some((_, at)) = at {
            r.senses[net].push(Branch { pin, with, at });
        }
    }
    let mut ripups = 0;
    let zones = loop {
        while let Some(net) = queue.pop_front() {
            r.release(net, true);
            loop {
                let p = &pads[net];
                // `AET-WO-4423` A4: the rest of it, then its tap branches
                let stitch = stitched.contains(&net);
                let rest = r.fence_off(net, p);
                let result = if stitch {
                    r.route_ground(net, &rest)
                } else {
                    r.route_net(net, &rest)
                }
                .and_then(|()| r.branches(net, !stitch));
                r.fence = None;
                // `AET-WO-4431`: at a give-up, the nets not laid (report-only)
                let left = || {
                    std::iter::once(net)
                        .chain(queue.iter().copied())
                        .map(|n| nets[n].clone())
                        .collect::<Vec<_>>()
                };
                let by = match result {
                    Ok(()) => break,
                    Err(Stuck::Unroutable(why)) => {
                        return Err(Unroutable {
                            left: left(),
                            ..fail(&nets[net], why)
                        });
                    }
                    Err(Stuck::Work) => {
                        return Err(Unroutable {
                            left: left(),
                            ..over(&nets[net], r.work)
                        });
                    }
                    Err(Stuck::By(by)) => by,
                };
                ripups += by.len();
                if ripups > RIPUPS {
                    let names: Vec<&str> = by.iter().map(|&b| nets[b].as_str()).collect();
                    return Err(Unroutable {
                        left: left(),
                        ..fail(
                            &nets[net],
                            format!("still blocked by {names:?} after {RIPUPS} rip-ups"),
                        )
                    });
                }
                // Take the net and its blockers up; route the net again now,
                // then the blockers, in their order. The maps are rebuilt
                // once, after the last (`AET-WO-4414`): nothing between
                // reads them.
                r.unlay(net);
                r.release(net, true);
                queue.retain(|q| !by.contains(q));
                for &b in by.iter().rev() {
                    r.unlay(b);
                    queue.push_front(b);
                }
                r.refresh();
            }
        }
        // Each stitched net's fill must be one piece holding its vias.
        let mut split = None;
        for &g in &stitched {
            if r.vias.values().any(|v| *v == g) || !r.anchors[g].is_empty() {
                let by = r.zone_blockers(g).map_err(|why| fail(&nets[g], why))?;
                if r.over() {
                    return Err(over(&nets[g], r.work));
                }
                if let Some(by) = by {
                    split = Some((g, by));
                    break;
                }
            }
        }
        let Some((g, by)) = split else {
            // each plane over its region: the whole board, or a split
            // ground's (`AET-WO-4415` g1)
            break if board.stack.has_planes() {
                board
                    .stack
                    .planes
                    .iter()
                    .map(|(l, n)| Zone {
                        net: n.clone(),
                        layer: l.clone(),
                        region: board.stack.region(n, l, board.outline),
                    })
                    .collect()
            } else if stitched
                .iter()
                .any(|&g| r.vias.values().any(|&v| v == g) || !r.anchors[g].is_empty())
            {
                vec![Zone::outline(GROUND, "B.Cu", board.outline)]
            } else {
                Vec::new()
            };
        };
        let fill = zone_name(&board.stack, &nets[g]);
        if by.is_empty() {
            return Err(fail(
                &nets[g],
                format!("the board edge alone cuts the {fill} apart"),
            ));
        }
        // The fill is split: the nets whose copper fences an island are taken
        // up, and routed again with the fence's nodes dearer.
        ripups += by.len();
        if ripups > RIPUPS {
            return Err(fail(
                &nets[g],
                format!(
                    "the {fill} does not join every {} via after {RIPUPS} rip-ups",
                    nets[g]
                ),
            ));
        }
        // The net is stitched again after them, into the fill they leave.
        for &b in by.iter().chain(&[g]) {
            r.rip(b);
            queue.push_back(b);
        }
    };
    let routed = Routed {
        segments: r.segments(),
        vias: r
            .vias
            .iter()
            .map(|(&n, &net)| Via {
                net: nets[net].clone(),
                at: grid.at(n),
            })
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect(),
        zones,
        arrays,
        ripups,
    };
    // The final check's pairs are work too (`AET-WO-1324` Q4): it judges
    // every two items, and every two holes, so its cost is charged before
    // it runs and a board too large for it is refused by name.
    r.work += judge_work(board, &routed);
    if r.over() {
        return Err(Unroutable {
            net: String::new(),
            why: format!(
                "the router's work passed its bound, {limit} search steps and fill nodes, at the final check of the routed board ({} done)",
                r.work
            ),
            exhausted: None,
            work_bound: Some(limit),
            neck: None,
            left: Vec::new(),
        });
    }
    // belt-and-suspenders: the grid's margins already keep the copper clear
    // and joined (no tested board reaches these); the exact judges stand
    // behind them, so a router defect fails closed rather than ships.
    check(board, &routed).map_err(|why| fail("", why))?;
    // `AET-WO-4415c` c2: a declared neck as drawn, judged as `extract`
    // judges it: one longer than its `max_length_um` is refused by name.
    necks(board, &routed).map_err(|(kind, class, why)| Unroutable {
        net: String::new(),
        why,
        exhausted: None,
        work_bound: None,
        neck: Some(Box::new((kind, class))),
        left: Vec::new(),
    })?;
    connectivity(board, &routed).map_err(|why| fail("", why))?;
    pairs(board, &routed).map_err(|why| fail("", why))?;
    Ok(Outcome::Routed(routed, r.work))
}

/// One rule area of a declared envelope (`AET-WO-1325`), as the board
/// file carries it: a hole's keep-out (the square its disc fits in) on every
/// copper layer, or a keep-out rectangle on each layer it names, in board
/// coordinates from the outline's top-left corner. A hole's area admits its
/// own pad and footprint (KiCad judges a board-level area against every
/// footprint); a rectangle admits nothing. The placer keeps every other
/// part off both, and the judge holds every other part's pads off a hole's.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct EnvelopeArea {
    pub name: String,
    pub layer: String,
    pub rect: Rect,
    /// Whether pads are forbidden: a rectangle's, not a hole's.
    pub pads: bool,
}

impl EnvelopeArea {
    /// What the area forbids, KiCad's five kinds in its order: tracks, vias,
    /// pads, copper pour, footprints. A hole's admits pads and footprints
    /// (its own); a rectangle's admits nothing.
    /// Its layer, when the router routes on it (F.Cu or B.Cu).
    pub fn routed_layer(&self) -> Option<Layer> {
        [Layer::F, Layer::B]
            .into_iter()
            .find(|l| l.name() == self.layer)
    }

    pub fn forbids(&self) -> [(&'static str, bool); 5] {
        [
            ("tracks", true),
            ("vias", true),
            ("pads", self.pads),
            ("copperpour", true),
            ("footprints", self.pads),
        ]
    }
}

/// Micrometres as nanometres.
pub(crate) fn nm_of(um: u32) -> i64 {
    i64::from(um) * 1000
}

/// `e`'s geometry on a board whose top-left corner is `top_left`: each
/// hole's keep-out square, by reference, and each keep-out rectangle.
pub(crate) fn envelope_rects(
    top_left: (i64, i64),
    e: &aethelgard_ir::envelope::Envelope,
) -> (Vec<(String, Rect)>, Vec<Rect>) {
    let at = |x: u32, y: u32| (top_left.0 + nm_of(x), top_left.1 + nm_of(y));
    let holes = e
        .holes()
        .iter()
        .map(|h| {
            let ((x, y), r) = (at(h.x_um, h.y_um), nm_of(h.keep_out_um));
            let rect = Rect {
                x0: x - r,
                y0: y - r,
                x1: x + r,
                y1: y + r,
            };
            (h.reference.clone(), rect)
        })
        .collect();
    let keep_outs = e
        .keep_outs()
        .iter()
        .map(|k| {
            let (a, b) = (at(k.x0_um, k.y0_um), at(k.x1_um, k.y1_um));
            Rect {
                x0: a.0,
                y0: a.1,
                x1: b.0,
                y1: b.1,
            }
        })
        .collect();
    (holes, keep_outs)
}

/// Every rule area of `stack`'s envelope on a board with `outline`, sorted;
/// empty with none declared.
pub fn envelope_areas(outline: Rect, stack: &crate::stack::Stack) -> Vec<EnvelopeArea> {
    let Some(e) = &stack.envelope else {
        return Vec::new();
    };
    let (holes, keep_outs) = envelope_rects((outline.x0, outline.y0), e);
    let mut out = Vec::new();
    for (reference, rect) in holes {
        for layer in &stack.copper {
            out.push(EnvelopeArea {
                name: format!("envelope {reference}"),
                layer: layer.clone(),
                rect,
                pads: false,
            });
        }
    }
    for ((i, rect), k) in keep_outs.into_iter().enumerate().zip(e.keep_outs()) {
        for layer in &k.layers {
            out.push(EnvelopeArea {
                name: format!("envelope keep_outs[{i}]"),
                layer: layer.clone(),
                rect,
                pads: true,
            });
        }
    }
    out.sort();
    out
}

mod read;
pub use read::*;
mod grid;
pub use grid::*;
mod judge;
pub use judge::*;
mod search;
pub use search::*;
pub mod region;
pub mod sense;

#[cfg(test)]
mod tests {
    /// Pad 19's array (`AET-WO-4411`, the review's 10:40Z finding): a
    /// 1.125 mm pitch about a centre on the grid puts each via a half micron
    /// off the 1 µm grid the drill file writes (129.4375 mm drilled at
    /// 129.438), refused by name; a 1.0 mm pitch keeps every via on it.
    #[test]
    fn an_array_via_off_the_drill_files_micron_grid_is_refused() {
        let c = 10 * MM;
        let part = Part {
            reference: "U30".into(),
            rotation: 0,
            pads: vec![pad(
                "19",
                Some("GND"),
                rect(c - 1_650_000, c - 1_650_000, c + 1_650_000, c + 1_650_000),
            )],
            courtyard: Vec::new(),
            keepouts: Vec::new(),
            inner_keepouts: Vec::new(),
        };
        let at = |pitch_nm: i64| {
            let mut board = judged(Some(jlc()), vec![part.clone()]);
            board.stack.thermal = vec![crate::stack::ThermalPad {
                reference: "U30".into(),
                pad: "19".into(),
                columns: 2,
                rows: 2,
                pitch_nm,
                drill_nm: 300_000,
                via_nm: 600_000,
                layers: Vec::new(),
            }];
            super::arrays(&board)
        };
        let e = at(1_125_000).unwrap_err();
        assert!(e.contains("off the 1 um grid"), "{e}");
        let a = at(1_000_000).unwrap();
        assert!(
            a[0].at.iter().all(|(x, y)| x % 1000 == 0 && y % 1000 == 0),
            "{a:?}"
        );
    }

    use super::*;
    use crate::strict::{self, Tree};

    fn rect(x0: i64, y0: i64, x1: i64, y1: i64) -> Rect {
        Rect { x0, y0, x1, y1 }
    }

    fn pad(number: &str, net: Option<&str>, r: Rect) -> Pad {
        Pad {
            drill_nm: None,
            join: None,
            number: number.into(),
            net: net.map(str::to_owned),
            rect: r,
            corner_nm: 0,
        }
    }

    const MM: i64 = 1_000_000;

    fn read_ref(tree: &Tree) -> Result<(Board, Routed), String> {
        read(tree, &crate::stack::reference())
    }

    /// An 0402-sized part at (x, 10 mm), pad 1 on `a` and pad 2 on `b`.
    fn resistor(reference: &str, x: i64, a: &str, b: &str) -> Part {
        let y = 10 * MM;
        Part {
            rotation: 0,
            reference: reference.into(),
            pads: vec![
                pad(
                    "1",
                    Some(a),
                    rect(x - 760_000, y - 320_000, x - 260_000, y + 320_000),
                ),
                pad(
                    "2",
                    Some(b),
                    rect(x + 260_000, y - 320_000, x + 760_000, y + 320_000),
                ),
            ],
            courtyard: Vec::new(),
            keepouts: Vec::new(),
            inner_keepouts: Vec::new(),
        }
    }

    /// A quad pad ring: `per` pads a side at 0.5 mm, 1.5 mm long, around a
    /// free square `inner` across; `sides` of the four are populated, and
    /// `centre` adds a pad in the middle (an exposed pad).
    fn ring(per: i64, inner: i64, sides: usize, centre: bool) -> Part {
        let mut pads = Vec::new();
        let half = inner / 2;
        let span = (per - 1) * MM / 2;
        for side in 0..sides {
            for k in 0..per {
                let along = -span / 2 + k * MM / 2;
                let (cx, cy) = match side {
                    0 => (-half - 750_000, along),
                    1 => (half + 750_000, along),
                    2 => (along, -half - 750_000),
                    _ => (along, half + 750_000),
                };
                let (w, h) = if side < 2 {
                    (750_000, 150_000)
                } else {
                    (150_000, 750_000)
                };
                pads.push(pad(
                    &format!("{}", pads.len() + 1),
                    None,
                    rect(
                        50 * MM + cx - w,
                        50 * MM + cy - h,
                        50 * MM + cx + w,
                        50 * MM + cy + h,
                    ),
                ));
            }
        }
        if centre {
            pads.push(pad("EP", None, rect(49 * MM, 49 * MM, 51 * MM, 51 * MM)));
        }
        Part {
            rotation: 0,
            reference: "U".into(),
            pads,
            courtyard: Vec::new(),
            keepouts: Vec::new(),
            inner_keepouts: Vec::new(),
        }
    }

    /// K1's rule: a part with pads on all four sides and a free interior of
    /// at least 4 mm is the dense part; two sides, an exposed pad or a
    /// smaller interior is not.
    #[test]
    fn the_dense_part_is_chosen_by_rule() {
        let r = ring_interior(&ring(9, 5 * MM, 4, false)).unwrap();
        assert_eq!(r, rect(47_500_000, 47_500_000, 52_500_000, 52_500_000));
        // The threshold is 4 mm, as a literal: an interior of 4 mm qualifies,
        // one of 3.999998 mm does not.
        assert_eq!(
            ring_interior(&ring(9, 4 * MM, 4, false)).map(|r| r.x1 - r.x0),
            Some(4 * MM)
        );
        assert_eq!(ring_interior(&ring(9, 4 * MM - 2, 4, false)), None);
        assert_eq!(ring_interior(&ring(9, 5 * MM, 2, false)), None);
        assert_eq!(ring_interior(&ring(9, 5 * MM, 3, false)), None);
        assert_eq!(ring_interior(&ring(9, 5 * MM, 4, true)), None);
    }

    /// K1, adversarial A1: in a dense part's ring a via touches no pad, its
    /// own net's included (no via in pad); exactly, at the pad's box.
    #[test]
    fn a_via_in_the_ring_may_not_touch_even_its_own_nets_pad() {
        let mut part = ring(9, 5 * MM, 4, false);
        for p in &mut part.pads {
            p.net = Some("/P".into());
        }
        let board = Board {
            outline: rect(0, 0, 100 * MM, 100 * MM),
            parts: vec![part],
            stack: crate::stack::reference(),
        };
        let hole = ring_interior(&board.parts[0]).unwrap();
        let via = |x: i64| Routed {
            vias: vec![Via {
                net: "/P".into(),
                at: (x, 50 * MM),
            }],
            ..Routed::default()
        };
        check(&board, &via(hole.x0 + VIA_NM / 2 + 1)).unwrap();
        let e = check(&board, &via(hole.x0 + VIA_NM / 2)).unwrap_err();
        assert!(e.contains("touches U pad"), "{e}");
        // The router never sites one there: the node 0.25 mm in from the pad
        // is closed to vias, while one clear of every pad is open.
        let r = Router::new(
            &board,
            Grid::new(board.outline).unwrap(),
            vec!["/P".into()],
            &[],
            0,
        );
        let node = |x: i64| r.grid.nodes(Rect::point(x, 50 * MM)).next().unwrap();
        assert_eq!(r.via[0][node(hole.x0 + 250_000)], BLOCKED);
        assert_eq!(r.via[0][node(50 * MM)], FREE);
    }

    /// The courtyard predicates are exact: on the outline is under it; a via
    /// tangent to it is clear, 1 nm nearer is not.
    #[test]
    fn the_courtyard_test_is_exact() {
        let sq = |a: i64, b: i64| -> Vec<Edge> {
            let c = [(a, a), (b, a), (b, b), (a, b)];
            (0..4).map(|i| (c[i], c[(i + 1) % 4])).collect()
        };
        let e = sq(0, 10 * MM);
        assert!(under(&e, (5 * MM, 5 * MM)));
        assert!(under(&e, (0, 5 * MM)) && under(&e, (10 * MM, 10 * MM)));
        assert!(!under(&e, (-1, 5 * MM)) && !under(&e, (10 * MM + 1, 0)));
        assert!(!near(&e, (10 * MM + 300_000, 5 * MM), 300_000));
        assert!(near(&e, (10 * MM + 299_999, 5 * MM), 300_000));
        // A corner: the distance is to the point, not the box.
        assert!(!near(&e, (10 * MM + 212_133, 10 * MM + 212_133), 300_000));
        assert!(near(&e, (10 * MM + 212_131, 10 * MM + 212_131), 300_000));
    }

    /// Two resistors whose nets cross (`AET-WO-1300` S4's case): both nets
    /// routed, clear, and joined, one by a via pair.
    #[test]
    fn crossing_nets_are_routed_clear_and_joined() {
        let board = Board {
            outline: rect(0, 0, 20 * MM, 20 * MM),
            parts: vec![
                resistor("R1", 5 * MM, "/A", "/B"),
                resistor("R2", 15 * MM, "/B", "/A"),
            ],
            stack: crate::stack::reference(),
        };
        let routed = route(&board).unwrap();
        assert!(!routed.segments.is_empty());
        check(&board, &routed).unwrap();
        connectivity(&board, &routed).unwrap();
        assert_eq!(routed, route(&board).unwrap(), "deterministic");
    }

    /// The clearance check is exact: a track 1 nm too close to a foreign pad
    /// fails, and at exactly the clearance passes.
    #[test]
    fn the_clearance_check_is_exact() {
        let board = Board {
            outline: rect(0, 0, 10 * MM, 10 * MM),
            parts: vec![Part {
                rotation: 0,
                reference: "R1".into(),
                pads: vec![pad("1", Some("/A"), rect(4 * MM, 4 * MM, 5 * MM, 5 * MM))],
                courtyard: Vec::new(),
                keepouts: Vec::new(),
                inner_keepouts: Vec::new(),
            }],
            stack: crate::stack::reference(),
        };
        let at = |y: i64| Routed {
            segments: vec![Segment {
                net: "/B".into(),
                layer: Layer::F,
                start: (2 * MM, y),
                end: (8 * MM, y),
                width_nm: 200_000,
            }],
            ..Routed::default()
        };
        let y = 5 * MM + crate::rules::FLOOR_NM + crate::rules::FLOOR_NM / 2;
        assert!(check(&board, &at(y)).is_ok());
        assert!(check(&board, &at(y - 1)).is_err());
        // A pad with no net is foreign to every net, its own kind included.
        let mut b2 = board.clone();
        b2.parts[0].pads[0].net = None;
        let mut r = at(y - 1);
        r.segments[0].net = "/A".into();
        assert!(check(&b2, &r).is_err());
    }

    /// A track at the reference stack's 0.2 mm.
    fn seg(net: &str, layer: Layer, a: (i64, i64), b: (i64, i64)) -> Segment {
        Segment {
            net: net.into(),
            layer,
            start: a,
            end: b,
            width_nm: 200_000,
        }
    }

    /// The edge, the hole gap and the axis are judged too.
    #[test]
    fn the_check_judges_the_edge_holes_and_axis() {
        let board = Board {
            outline: rect(0, 0, 10 * MM, 10 * MM),
            parts: vec![],
            stack: crate::stack::reference(),
        };
        let ok = |r: &Routed| check(&board, r);
        let near_edge = EDGE_NM + crate::rules::FLOOR_NM / 2;
        let one = |y| Routed {
            segments: vec![seg("/A", Layer::B, (2 * MM, y), (8 * MM, y))],
            ..Routed::default()
        };
        assert!(ok(&one(near_edge)).is_ok());
        assert!(ok(&one(near_edge - 1)).is_err());
        let vias = |gap: i64| Routed {
            vias: vec![
                Via {
                    net: "/A".into(),
                    at: (5 * MM, 5 * MM),
                },
                Via {
                    net: "/A".into(),
                    at: (5 * MM + gap, 5 * MM),
                },
            ],
            ..Routed::default()
        };
        assert!(ok(&vias(HOLE_GAP_NM + DRILL_NM)).is_ok());
        assert!(ok(&vias(HOLE_GAP_NM + DRILL_NM - 1)).is_err());
        let slanted = Routed {
            segments: vec![seg("/A", Layer::F, (2 * MM, 2 * MM), (3 * MM, 3 * MM))],
            ..Routed::default()
        };
        assert!(ok(&slanted).is_err());
    }

    /// A pair `/P`, `/N` (gap 0.3 mm, width 0.2 mm: 0.5 mm apart) between two
    /// parts at x = 2 mm and 12 mm, on a stack declaring it, with each part's
    /// two pads `/P` at y = 5 mm and `/N` at 5.5 mm (`AET-WO-1308`).
    fn paired(n_far: i64) -> Board {
        let mut stack = crate::stack::reference();
        stack.pairs.push(crate::stack::Pair {
            name: "X".into(),
            nets: ["/P".into(), "/N".into()],
            gap_nm: 300_000,
            width_nm: 200_000,
        });
        let at = |x: i64, y: i64| rect(x - 150_000, y - 150_000, x + 150_000, y + 150_000);
        let part = |reference: &str, x: i64, xn: i64| Part {
            rotation: 0,
            reference: reference.into(),
            pads: vec![
                pad("1", Some("/P"), at(x, 5 * MM)),
                pad("2", Some("/N"), at(xn, 5 * MM + MM / 2)),
            ],
            courtyard: Vec::new(),
            keepouts: Vec::new(),
            inner_keepouts: Vec::new(),
        };
        Board {
            outline: rect(0, 0, 20 * MM, 10 * MM),
            parts: vec![part("A", 2 * MM, 2 * MM), part("B", 12 * MM, n_far)],
            stack,
        }
    }

    /// The pair laid straight and coupled, `/P` with `tail` (points after its
    /// first pad) before its coupled run from x = `from`.
    fn pair_copper(tail: &[(i64, i64)], from: i64) -> Routed {
        let mut segments = Vec::new();
        let mut at = (2 * MM, 5 * MM);
        for &q in tail
            .iter()
            .chain([(from, 5 * MM), (12 * MM, 5 * MM)].iter())
        {
            if q != at {
                segments.push(seg("/P", Layer::F, at, q));
            }
            at = q;
        }
        segments.push(seg(
            "/N",
            Layer::F,
            (2 * MM, 5 * MM + MM / 2),
            (12 * MM, 5 * MM + MM / 2),
        ));
        segments.sort();
        Routed {
            segments,
            ..Routed::default()
        }
    }

    /// `1308` A4 (`AET-WO-1311` §1.6): a net whose only way is across a
    /// fixed pair's copper fails closed naming the pair. `/S` must cross the
    /// pair `X` on F.Cu, and a keepout over the whole board forbids every
    /// via and every B.Cu track.
    #[test]
    fn a_net_blocked_only_by_a_fixed_pair_names_the_pair() {
        let mut board = paired(12 * MM);
        let at = |x: i64, y: i64| rect(x - 150_000, y - 150_000, x + 150_000, y + 150_000);
        board.parts.push(Part {
            rotation: 0,
            reference: "S".into(),
            pads: vec![
                pad("1", Some("/S"), at(9 * MM, 2 * MM)),
                pad("2", Some("/S"), at(9 * MM, 8 * MM)),
            ],
            courtyard: Vec::new(),
            keepouts: vec![Keepout {
                layer: Layer::B,
                rect: rect(0, 0, 20 * MM, 10 * MM),
                tracks: true,
                vias: true,
                pads: false,
                fill: false,
            }],
            inner_keepouts: Vec::new(),
        });
        let e = route(&board).unwrap_err();
        assert_eq!(e.net, "/S", "{e:?}");
        assert!(
            e.why
                .contains("only the fixed copper of the pair `X` (/P, /N) stands in the way"),
            "{e:?}"
        );
    }

    /// The judge's two bounds, each alone (`AET-WO-1308` §1.3, F6): a loop
    /// on `/P`'s tail 1.2 mm out leaves 3.4 mm uncoupled (under 4 mm) and a
    /// 2.4 mm difference (over 2 mm); a loop 2 mm out leaves 5 mm uncoupled.
    #[test]
    fn the_pair_judge_holds_its_skew_and_breakout_bounds() {
        let board = paired(12 * MM);
        let ok = pairs(&board, &pair_copper(&[], 2 * MM)).unwrap();
        assert_eq!(ok[0].length_difference_nm(), 0);
        assert_eq!(ok[0].uncoupled_nm, [[0, 0], [0, 0]]);
        let (x, y) = (2 * MM, 5 * MM);
        let skew = pair_copper(
            &[(x, y - 1_200_000), (x + MM, y - 1_200_000), (x + MM, y)],
            x + MM,
        );
        let e = pairs(&board, &skew).unwrap_err();
        assert!(e.contains("12400000 and 10000000 nm long"), "{e}");
        let tail = pair_copper(
            &[(x, y - 2 * MM), (x + MM, y - 2 * MM), (x + MM, y)],
            x + MM,
        );
        let e = pairs(&board, &tail).unwrap_err();
        assert!(e.contains("5000000 nm uncoupled"), "{e}");
    }

    /// The pair walk takes a track end anywhere in a pad's `reach()`, as the
    /// router and `connectivity` do (`AET-WO-1310` D5; roadmap §7.1, from
    /// `4300d2` reduction 8): on round pads, whose `inner()` is their centre
    /// alone, a coupled pair ending 75 µm off centre is judged, not refused.
    #[test]
    fn the_pair_walk_ends_a_track_anywhere_a_pad_reaches() {
        let mut board = paired(12 * MM);
        for p in board.parts.iter_mut().flat_map(|p| p.pads.iter_mut()) {
            p.corner_nm = 150_000;
        }
        let off = 75_000;
        let routed = Routed {
            segments: vec![
                seg(
                    "/N",
                    Layer::F,
                    (2 * MM + off, 5 * MM + MM / 2),
                    (12 * MM - off, 5 * MM + MM / 2),
                ),
                seg(
                    "/P",
                    Layer::F,
                    (2 * MM + off, 5 * MM),
                    (12 * MM - off, 5 * MM),
                ),
            ],
            ..Routed::default()
        };
        let r = pairs(&board, &routed).unwrap();
        assert_eq!(r[0].length_difference_nm(), 0);
    }

    /// A pair whose conductors end on different parts is refused by name
    /// before any search (`AET-WO-1308` §1.3).
    #[test]
    fn a_pair_between_different_parts_is_refused() {
        let mut board = paired(12 * MM);
        board.parts.push(Part {
            rotation: 0,
            reference: "C".into(),
            pads: vec![pad(
                "1",
                Some("/N"),
                rect(15 * MM, 5 * MM, 15 * MM + 300_000, 5 * MM + 300_000),
            )],
            courtyard: Vec::new(),
            keepouts: Vec::new(),
            inner_keepouts: Vec::new(),
        });
        board.parts[1].pads.pop();
        let e = route(&board).unwrap_err();
        assert!(
            e.why.contains("pair `X`") && e.why.contains("same two parts"),
            "{e:?}"
        );
    }

    /// Holes keep the gap at each via's own drill (`AET-WO-1308`): a class
    /// via drilled 0.4 mm beside a board via drilled 0.3 mm needs 0.6 mm
    /// centre to centre, not the board's 0.55.
    #[test]
    fn the_check_judges_holes_at_each_vias_own_drill() {
        let mut stack = crate::stack::reference();
        stack.classes.push(crate::stack::Class {
            neck: None,
            name: "big".into(),
            rule: Rule {
                width_nm: 200_000,
                via_nm: 800_000,
                drill_nm: 400_000,
            },
            via_declared: true,
            nets: vec!["/P".into()],
        });
        let board = Board {
            outline: rect(0, 0, 10 * MM, 10 * MM),
            parts: vec![],
            stack,
        };
        let vias = |gap: i64| Routed {
            vias: vec![
                Via {
                    net: "/P".into(),
                    at: (5 * MM, 5 * MM),
                },
                Via {
                    net: "/P".into(),
                    at: (5 * MM + gap, 5 * MM),
                },
            ],
            ..Routed::default()
        };
        assert!(check(&board, &vias(400_000 + HOLE_GAP_NM)).is_ok());
        let e = check(&board, &vias(400_000 + HOLE_GAP_NM - 1)).unwrap_err();
        assert!(e.contains("too close"), "{e}");
    }

    /// `AET-WO-4415` f: `covers` is the outline's comparison for one
    /// rectangle, and on a union covers a box across a seam but not one in
    /// a notch.
    #[test]
    fn a_region_covers_a_box_across_its_seam_and_not_in_its_notch() {
        let o = rect(0, 0, 10, 10);
        for b in [
            rect(0, 0, 10, 10),
            rect(1, 1, 9, 9),
            rect(-1, 0, 5, 5),
            rect(5, 5, 11, 6),
            rect(3, 3, 3, 3),
        ] {
            // the general path (two rectangles) agrees with the outline's
            assert_eq!(covers(&[o, o], b), covers(&[o], b), "{b:?}");
        }
        assert!(covers(&[o], rect(0, 0, 10, 10)) && !covers(&[o], rect(0, 0, 10, 11)));
        // an L: the bottom bar and the left column above it
        let l = [rect(0, 0, 10, 5), rect(0, 5, 4, 10)];
        assert!(covers(&l, rect(1, 3, 3, 7)), "across the seam");
        assert!(covers(&l, rect(0, 0, 10, 5)) && covers(&l, rect(0, 0, 4, 10)));
        assert!(!covers(&l, rect(6, 6, 8, 8)), "in the notch");
        // a box of no width is its own line: outside the region, not covered
        assert!(!covers(&l, rect(11, 11, 11, 11)) && !covers(&[o, o], rect(11, 11, 11, 11)));
        // a line on the region's own edge is covered (closed)
        assert!(covers(&l, rect(10, 1, 10, 3)));
        assert!(covers(&l, rect(2, 7, 2, 7)));
        assert!(!covers(&l, rect(3, 4, 5, 6)), "across the notch's corner");
    }

    /// `AET-WO-4415` f: a fill meets a keepout only inside its region. A
    /// B.Cu fill keepout in a corner is met by a ground zone over the board,
    /// and not by one whose region stops short of the corner.
    #[test]
    fn a_fill_meets_a_keepout_only_inside_its_region() {
        let board = Board {
            outline: rect(0, 0, 20 * MM, 20 * MM),
            parts: vec![Part {
                rotation: 0,
                reference: "K".into(),
                pads: Vec::new(),
                courtyard: Vec::new(),
                keepouts: vec![Keepout {
                    layer: Layer::B,
                    rect: rect(17 * MM, 17 * MM, 19 * MM, 19 * MM),
                    tracks: false,
                    vias: false,
                    pads: false,
                    fill: true,
                }],
                inner_keepouts: vec![InnerKeepout {
                    layer: "In1.Cu".into(),
                    rect: rect(MM, 17 * MM, 3 * MM, 19 * MM),
                    vias: false,
                    fill: true,
                }],
            }],
            stack: crate::stack::reference(),
        };
        let mut routed = Routed {
            zones: vec![Zone::outline(GROUND, "B.Cu", board.outline)],
            ..Routed::default()
        };
        let e = keepouts(&board, &routed, &[]).unwrap_err();
        assert!(e.contains("would meet K's keepout"), "{e}");
        routed.zones[0].region = vec![rect(0, 0, 20 * MM, 15 * MM)];
        keepouts(&board, &routed, &[]).unwrap();
        // an inner layer's fill keepout, the same way
        routed
            .zones
            .push(Zone::outline("VDD", "In1.Cu", board.outline));
        let e = keepouts(&board, &routed, &[]).unwrap_err();
        assert!(e.contains("a fill on In1.Cu would meet K's keepout"), "{e}");
        routed.zones[1].region = vec![rect(0, 0, 20 * MM, 15 * MM)];
        keepouts(&board, &routed, &[]).unwrap();
    }

    /// `AET-WO-4415` f: the judge floods each zone inside its own region. A
    /// ground zone notched round the first ground via reaches it nowhere, so
    /// the board is refused; the same zone over the whole board joins it.
    #[test]
    fn a_zone_notched_round_a_via_does_not_reach_it() {
        let board = Board {
            outline: rect(0, 0, 20 * MM, 20 * MM),
            parts: vec![
                resistor("R1", 5 * MM, GROUND, "/A"),
                resistor("R2", 15 * MM, GROUND, "/A"),
            ],
            stack: crate::stack::reference(),
        };
        let routed = route(&board).unwrap();
        let v = routed.vias.iter().find(|v| v.net == GROUND).unwrap().at;
        let (x0, y0, x1, y1) = (v.0 - MM, v.1 - MM, v.0 + MM, v.1 + MM);
        let mut notched = routed.clone();
        notched.zones[0].region = vec![
            rect(0, 0, x0, 20 * MM),
            rect(x1, 0, 20 * MM, 20 * MM),
            rect(x0, 0, x1, y0),
            rect(x0, y1, x1, 20 * MM),
        ];
        let e = connectivity(&board, &notched).unwrap_err();
        assert!(
            e.contains("does not reach") || e.contains("reaches no via"),
            "{e}"
        );
        connectivity(&board, &routed).unwrap();
        assert_eq!(
            notched.region_of(GROUND, "B.Cu", board.outline),
            notched.zones[0].region
        );
        assert_eq!(
            notched.region_of("/A", "B.Cu", board.outline),
            vec![board.outline]
        );
        // a second zone of the same net on the same layer is refused
        let mut twice = routed.clone();
        twice.zones.push(twice.zones[0].clone());
        let e = connectivity(&board, &twice).unwrap_err();
        assert!(e.starts_with("zones "), "{e}");
    }

    /// A ground via the zone cannot reach, a zone taken away, and a via with
    /// copper on one layer only, each leave the copper unjoined.
    #[test]
    fn connectivity_needs_the_zone_and_both_layers_of_a_via() {
        let board = Board {
            outline: rect(0, 0, 20 * MM, 20 * MM),
            parts: vec![
                resistor("R1", 5 * MM, GROUND, "/A"),
                resistor("R2", 15 * MM, GROUND, "/A"),
            ],
            stack: crate::stack::reference(),
        };
        let routed = route(&board).unwrap();
        assert_eq!(
            routed.zones,
            vec![Zone::outline(GROUND, "B.Cu", board.outline)]
        );
        connectivity(&board, &routed).unwrap();
        let mut no_zone = routed.clone();
        no_zone.zones.clear();
        assert!(connectivity(&board, &no_zone).is_err());
        // A B.Cu box of another net round the first ground via.
        let v = routed.vias.iter().find(|v| v.net == GROUND).unwrap().at;
        let d = MM;
        let mut fenced = routed.clone();
        let (x0, y0, x1, y1) = (v.0 - d, v.1 - d, v.0 + d, v.1 + d);
        for (a, b) in [
            ((x0, y0), (x1, y0)),
            ((x1, y0), (x1, y1)),
            ((x0, y1), (x1, y1)),
            ((x0, y0), (x0, y1)),
        ] {
            fenced.segments.push(seg("/Z", Layer::B, a, b));
        }
        let e = connectivity(&board, &fenced).unwrap_err();
        assert!(e.contains("the zone does not reach"), "{e}");
        // A signal via with copper on F.Cu only.
        let mut dangling = routed.clone();
        dangling.vias.push(Via {
            net: "/A".into(),
            at: (10 * MM, 3 * MM),
        });
        dangling
            .segments
            .push(seg("/A", Layer::F, (10 * MM, 3 * MM), (10 * MM, 4 * MM)));
        assert!(connectivity(&board, &dangling).is_err());
    }

    /// Adversarial A3: at 2 layers ground's zone is B.Cu copper, so a ground
    /// via met only by a B.Cu stub and the zone is joined on one layer, and
    /// refused, as before planes.
    #[test]
    fn a_ground_via_met_only_on_b_cu_is_not_joined_on_two_layers() {
        let board = Board {
            outline: rect(0, 0, 20 * MM, 20 * MM),
            parts: vec![
                resistor("R1", 5 * MM, GROUND, "/A"),
                resistor("R2", 15 * MM, GROUND, "/A"),
            ],
            stack: crate::stack::reference(),
        };
        let mut routed = route(&board).unwrap();
        connectivity(&board, &routed).unwrap();
        let at = (10 * MM, 16 * MM);
        routed.vias.push(Via {
            net: GROUND.into(),
            at,
        });
        routed
            .segments
            .push(seg(GROUND, Layer::B, at, (10 * MM, 17 * MM)));
        let e = connectivity(&board, &routed).unwrap_err();
        assert!(e.contains("not joined on two"), "{e}");
    }

    /// `AET-WO-4427` (a): a board with an `F.Cu` pour but no `F.Cu` sense
    /// keep-out has no stitch, so a one-layer via keeps its own refusal; it
    /// is not judged as a stitch (it is met on B.Cu, not on a plane).
    #[test]
    fn a_one_layer_via_on_a_poured_board_with_no_keep_out_is_refused_as_before() {
        let mut stack = crate::stack::reference();
        stack.pours = vec![("F.Cu".into(), GROUND.into())];
        let board = Board {
            outline: rect(0, 0, 20 * MM, 20 * MM),
            parts: vec![
                resistor("R1", 5 * MM, GROUND, "/A"),
                resistor("R2", 15 * MM, GROUND, "/A"),
            ],
            stack,
        };
        let mut routed = route(&board).unwrap();
        let at = (10 * MM, 16 * MM);
        routed.vias.push(Via {
            net: GROUND.into(),
            at,
        });
        routed
            .segments
            .push(seg(GROUND, Layer::B, at, (10 * MM, 17 * MM)));
        let e = connectivity(&board, &routed).unwrap_err();
        assert!(
            e.starts_with("via (10000000, 16000000) is not joined on two of the layers it crosses"),
            "{e}"
        );
    }

    /// Adversarial A4: a declared plane whose net no pad draws from has no
    /// via; KiCad would report its copper isolated. It is refused here, by
    /// the router's own judge, before any tool runs.
    #[test]
    fn a_plane_no_via_reaches_is_refused() {
        let mut stack = crate::stack::reference();
        stack.copper = vec![
            "F.Cu".into(),
            "In1.Cu".into(),
            "In2.Cu".into(),
            "B.Cu".into(),
        ];
        stack.planes = vec![
            ("In1.Cu".into(), GROUND.into()),
            ("In2.Cu".into(), "VDD_UNUSED".into()),
        ];
        let board = Board {
            outline: rect(0, 0, 20 * MM, 20 * MM),
            parts: vec![
                resistor("R1", 5 * MM, GROUND, "/A"),
                resistor("R2", 15 * MM, GROUND, "/A"),
            ],
            stack,
        };
        let e = route(&board).unwrap_err();
        assert!(e.why.contains("reaches no via"), "{e:?}");
    }

    /// Review 2, A16: a circle whose size is not square is refused, since
    /// KiCad draws a disk of its x size (the stadium would under-size it);
    /// a square circle reads.
    #[test]
    fn a_circle_pad_that_is_not_square_is_refused() {
        let fp = |size: &str| {
            crate::sexpr::parse(&format!(
                "(footprint \"x\" (at 1 2) (property \"Reference\" \"R1\") (pad \"1\" smd circle (at 0 0) (size {size}) (layers \"F.Cu\")) (fp_rect (start -1 -1) (end 1 1) (layer \"F.CrtYd\")))"
            ))
            .unwrap()
        };
        assert!(part_of(&fp("1 1")).is_ok());
        for size in ["1 0.6", "0.6 1"] {
            let e = part_of(&fp(size)).unwrap_err();
            assert!(e.contains("not square"), "{size}: {e}");
        }
    }

    /// Review 2, A16: a part named `via1`, `track_x` or `thermal1` is held to
    /// the clearance rules of a pad, not to the edge rule of a track or via.
    #[test]
    fn a_part_named_like_copper_is_judged_as_a_pad() {
        for reference in ["via1", "track_x", "thermal1"] {
            let mut part = resistor(reference, 0, "/A", "/B");
            // Its pads 0.1 mm inside the left edge: clear of nothing a pad
            // must keep, inside the edge margin a track must keep.
            for p in &mut part.pads {
                p.rect.x0 += 860_000;
                p.rect.x1 += 860_000;
            }
            let board = Board {
                outline: rect(0, 0, 10 * MM, 20 * MM),
                parts: vec![part],
                stack: crate::stack::reference(),
            };
            let e = check(&board, &Routed::default());
            assert!(
                !e.as_ref().is_err_and(|m| m.contains("of the edge")),
                "{reference}: {e:?}"
            );
        }
    }

    /// Review 2, A16, in `keepouts` (`AET-WO-1311` §1.7): a pad of a part
    /// named `via1`, `track_x` or `thermal1` is a pad there too. A keepout
    /// forbidding pads (and nothing else) refuses it; one forbidding tracks
    /// and vias (and not pads) lets it be.
    #[test]
    fn a_keepout_judges_a_part_named_like_copper_as_a_pad() {
        let keepout = |pads: bool| Keepout {
            layer: Layer::F,
            rect: rect(3 * MM, 9 * MM, 5 * MM, 11 * MM),
            tracks: !pads,
            vias: !pads,
            pads,
            fill: false,
        };
        for reference in ["via1", "track_x", "thermal1", "R9"] {
            for pads in [true, false] {
                let mut host = resistor("H1", 15 * MM, "/C", "/D");
                host.keepouts = vec![keepout(pads)];
                // Rounded pads: inside the keepout whatever the judge's
                // reading of a sharp corner (the next test's).
                let mut guest = resistor(reference, 4 * MM, "/A", "/B");
                for p in &mut guest.pads {
                    p.corner_nm = 100_000;
                }
                let board = Board {
                    outline: rect(0, 0, 20 * MM, 20 * MM),
                    parts: vec![guest, host],
                    stack: crate::stack::reference(),
                };
                let e = check(&board, &Routed::default());
                assert_eq!(
                    e.as_ref().is_err_and(|m| m.contains("keepout")),
                    pads,
                    "{reference}, a keepout forbidding pads: {pads}: {e:?}"
                );
            }
        }
    }

    /// A sharp-cornered pad (`r` 0) inside another part's keepout is inside
    /// it (`AET-WO-1311` adversarial pass); one that only touches its edge,
    /// or lies beside it, is not.
    #[test]
    fn a_sharp_pad_inside_a_keepout_is_refused() {
        for (left, inside) in [(3 * MM, true), (4_760_000, false), (6 * MM, false)] {
            let mut host = resistor("H1", 15 * MM, "/C", "/D");
            host.keepouts = vec![Keepout {
                layer: Layer::F,
                rect: rect(left, 9 * MM, left + 2 * MM, 11 * MM),
                tracks: false,
                vias: false,
                pads: true,
                fill: false,
            }];
            let board = Board {
                outline: rect(0, 0, 20 * MM, 20 * MM),
                parts: vec![resistor("R1", 4 * MM, "/A", "/B"), host],
                stack: crate::stack::reference(),
            };
            let e = check(&board, &Routed::default());
            assert_eq!(
                e.as_ref().is_err_and(|m| m.contains("inside H1's keepout")),
                inside,
                "a keepout from {left} nm: {e:?}"
            );
        }
    }

    /// What the router does not model is refused when read, never guessed.
    #[test]
    fn reading_refuses_what_the_router_does_not_model() {
        let yard = "(fp_rect (start -1 -1) (end 1 1) (layer \"F.CrtYd\"))";
        let fp = |at: &str, pad: &str| {
            crate::sexpr::parse(&format!(
                "(footprint \"x\" (at {at}) (property \"Reference\" \"R1\") {pad} {yard})"
            ))
            .unwrap()
        };
        let smd = "(pad \"1\" smd rect (at 0 0) (size 1 1) (layers \"F.Cu\"))";
        assert!(part_of(&fp("1 2", smd)).is_ok());
        // A right angle is modelled (`AET-WO-1308` §1.5); any other is not.
        assert!(part_of(&fp("1 2 90", smd)).is_ok());
        // A plated through-hole pad on every copper layer is modelled
        // (`AET-WO-1309`), with its drill; one that picks its own join,
        // relief, padstack or layers is not.
        let th = |extra: &str| {
            format!(
                "(pad \"1\" thru_hole circle (at 0 0) (size 1 1) (drill 0.5) (layers \"*.Cu\") {extra})"
            )
        };
        let read = part_of(&fp("1 2", &th("(remove_unused_layers no)"))).unwrap();
        assert_eq!(read.pads[0].drill_nm, Some(500_000));
        // KiCad 10.0.7's tokens, measured (FEEDBACK B2): 2 solid, 1 relief.
        use crate::stack::Join;
        for (token, join) in [("2", Join::Solid), ("1", Join::Relief)] {
            let read = part_of(&fp("1 2", &th(&format!("(zone_connect {token})")))).unwrap();
            assert_eq!(read.pads[0].join, Some(join));
        }
        // An SMD pad: `0` joins nothing; none written is the zone's own
        // connection, KiCad's default relief (`AET-WO-4433` (1)).
        let pad = |extra: &str| {
            format!("(pad \"1\" smd rect (at 0 0) (size 1 1) (layers \"F.Cu\") {extra})")
        };
        for (extra, join) in [
            ("", Some(Join::Relief)),
            ("(zone_connect 0)", None),
            ("(zone_connect 1)", Some(Join::Relief)),
            ("(zone_connect 2)", Some(Join::Solid)),
        ] {
            let read = part_of(&fp("1 2", &pad(extra))).unwrap();
            assert_eq!(read.pads[0].join, join, "{extra}");
        }
        for (pad, want) in [
            (th("(padstack (mode front_inner_back))"), "own `padstack`"),
            (
                "(pad \"1\" thru_hole circle (at 0 0) (size 1 1) (layers \"*.Cu\"))".to_owned(),
                "has no drill",
            ),
            (th("(zone_connect 0)"), "has `zone_connect` (Some(\"0\"), None)"),
            (th("(thermal_bridge_angle 45)"), "own `thermal_bridge_angle`"),
            (th("(remove_unused_layers yes)"), "removes its unused layers"),
            (
                "(pad \"1\" thru_hole oval (at 0 0) (size 1 2) (drill oval 0.5 1) (layers \"*.Cu\"))".to_owned(),
                "only a round drill",
            ),
            (
                "(pad \"1\" thru_hole circle (at 0 0) (size 1 1) (drill 0.5 (offset 0.1 0)) (layers \"*.Cu\"))".to_owned(),
                "only a round drill",
            ),
            (
                "(pad \"1\" thru_hole circle (at 0 0) (size 1 1) (drill 1) (layers \"*.Cu\"))".to_owned(),
                "no copper ring",
            ),
            (
                "(pad \"1\" thru_hole circle (at 0 0) (size 1 1) (drill 0.5) (layers \"F.Cu\" \"B.Cu\"))".to_owned(),
                "plated through-hole pad on *.Cu",
            ),
            (
                "(pad \"\" np_thru_hole circle (at 0 0) (size 1 1) (drill 1) (layers \"*.Cu\"))".to_owned(),
                "plated through-hole pad on *.Cu",
            ),
        ] {
            let e = part_of(&fp("1 2", &pad)).unwrap_err();
            assert!(e.contains(want), "{pad}: {e}");
        }
        for (at, pad, want) in [
            ("1 2 45", smd, "rotated by Some(\"45\")"),
            ("1 2 90.0", smd, "rotated by Some(\"90.0\")"),
            (
                "1 2",
                "(pad \"1\" smd rect (at 0 0 45) (size 1 1) (layers \"F.Cu\"))",
                "angle 45",
            ),
            (
                "1 2",
                "(pad \"1\" smd custom (at 0 0) (size 1 1) (layers \"F.Cu\"))",
                "shape",
            ),
            (
                "1 2",
                "(pad \"1\" smd rect (at 0 0) (size 1 1) (layers \"B.Cu\"))",
                "front SMD",
            ),
            // A drill on an SMD pad: its offset would move the copper.
            (
                "1 2",
                "(pad \"1\" smd rect (at 0 0) (size 1 1) (drill 0 (offset 0 2.5)) (layers \"F.Cu\"))",
                "front SMD",
            ),
        ] {
            let e = part_of(&fp(at, pad)).unwrap_err();
            assert!(e.contains(want), "{pad}: {e}");
        }
        // K1's courtyard is read exactly or refused (adversarial A2).
        let with = |yard: &str| {
            crate::sexpr::parse(&format!(
                "(footprint \"x\" (at 1 2) (property \"Reference\" \"R1\") {smd} {yard})"
            ))
            .unwrap()
        };
        let line =
            |a: &str, b: &str| format!("(fp_line (start {a}) (end {b}) (layer \"F.CrtYd\"))");
        let square = [
            line("-1 -1", "1 -1"),
            line("1 -1", "1 1"),
            line("1 1", "-1 1"),
            line("-1 1", "-1 -1"),
        ];
        assert_eq!(part_of(&with(&square.concat())).unwrap().courtyard.len(), 4);
        for (yard, want) in [
            (String::new(), "no courtyard"),
            (square[..3].concat(), "not a closed outline"),
            (format!("{}{}", square.concat(), square[0]), "an edge twice"),
            (
                format!("{}{}", square.concat(), line("1 -1", "-1 -1")),
                "an edge twice",
            ),
            (
                "(fp_poly (pts (xy -1 -1) (arc (start 1 -1) (mid 1.4 0) (end 1 1)) (xy -1 1)) (layer \"F.CrtYd\"))".into(),
                "`arc` in its points",
            ),
            (
                "(fp_arc (start -1 0) (mid 0 -1) (end 1 0) (layer \"F.CrtYd\"))".into(),
                "not modelled",
            ),
            (
                "(fp_circle (center 0 0) (end 0 0) (layer \"F.CrtYd\"))".into(),
                "no radius",
            ),
            // Adversarial F5: far coordinates are refused, never overflowed.
            (
                "(fp_circle (center -9000000 0) (end 9000000 0) (layer \"F.CrtYd\"))".into(),
                "too large",
            ),
        ] {
            let e = part_of(&with(&yard)).unwrap_err();
            assert!(e.contains(want), "{yard}: {e}");
        }
        // A whole circle is the square that holds it (`AET-WO-1312`): a via
        // kept out of the square is out of the circle.
        let circle = part_of(&with(
            "(fp_circle (center 0 0) (end 0.6 0.8) (layer \"F.CrtYd\"))",
        ))
        .unwrap();
        let corners: std::collections::BTreeSet<(i64, i64)> =
            circle.courtyard.iter().map(|e| e.0).collect();
        let xs: std::collections::BTreeSet<i64> = corners.iter().map(|c| c.0).collect();
        let ys: std::collections::BTreeSet<i64> = corners.iter().map(|c| c.1).collect();
        // Radius 1 mm about the part's origin: a 2 mm square.
        assert_eq!(corners.len(), 4, "{corners:?}");
        assert_eq!(
            (
                xs.last().unwrap() - xs.first().unwrap(),
                ys.last().unwrap() - ys.first().unwrap()
            ),
            (2_000_000, 2_000_000),
            "{corners:?}"
        );
        let board = |copper: &str| {
            strict::board(&format!(
                "(kicad_pcb (layers (0 \"F.Cu\" signal) (4 \"In1.Cu\" signal) (2 \"B.Cu\" signal) (25 \"Edge.Cuts\" user)) (gr_rect (start 0 0) (end 10 10) (layer \"Edge.Cuts\")) {copper})"
            ))
            .unwrap()
        };
        assert!(
            read_ref(&board(
                "(segment (start 1 1) (end 2 1) (width 0.2) (layer \"F.Cu\") (net \"/A\"))"
            ))
            .is_ok()
        );
        // A second outline is refused, not resolved to the first.
        assert!(
            read_ref(&board(
                "(gr_rect (start 0 0) (end 50 50) (layer \"Edge.Cuts\"))"
            ))
            .unwrap_err()
            .contains("2 outlines")
        );
        for copper in [
            "(segment (start 1 1) (end 2 1) (width 0.25) (layer \"F.Cu\") (net \"/A\"))",
            "(segment (start 1 1) (end 2 1) (width 0.2) (layer \"In1.Cu\") (net \"/A\"))",
            "(via (at 1 1) (size 0.5) (drill 0.3) (layers \"F.Cu\" \"B.Cu\") (net \"/A\"))",
            "(via (at 1 1) (size 0.6) (drill 0.3) (layers \"F.Cu\") (net \"/A\"))",
            "(segment (start 1 1) (end 2 1) (width 0.2) (layer \"F.Cu\"))",
        ] {
            assert!(read_ref(&board(copper)).is_err(), "{copper}");
        }
    }

    /// `AET-WO-1311` §1.2: `read` takes at most [`MAX_ITEMS`] items, pads
    /// included; one more is refused. Since `AET-WO-1322` the footprint's
    /// four courtyard edges and a keepout count too.
    #[test]
    fn a_board_past_the_item_cap_is_refused() {
        let keepout = "(zone (layer \"F.Cu\") (keepout (tracks not_allowed) (vias not_allowed) (pads not_allowed) (copperpour not_allowed) (footprints allowed)) (polygon (pts (xy 4 4) (xy 6 4) (xy 6 6) (xy 4 6))))";
        let with = |pads: usize, segments: usize, zone: &str| {
            let pad = "(pad \"1\" smd rect (at 0 0) (size 0.5 0.5) (layers \"F.Cu\") (net \"/A\"))";
            let segment =
                "(segment (start 1 1) (end 2 1) (width 0.2) (layer \"F.Cu\") (net \"/A\"))";
            strict::board(&format!(
                "(kicad_pcb (layers (0 \"F.Cu\" signal) (2 \"B.Cu\" signal) (31 \"F.CrtYd\" user) (25 \"Edge.Cuts\" user)) (gr_rect (start 0 0) (end 10 10) (layer \"Edge.Cuts\")) (footprint \"x\" (at 5 5) (property \"Reference\" \"R1\") {} (fp_rect (start -1 -1) (end 1 1) (layer \"F.CrtYd\")) {zone}) {})",
                pad.repeat(pads),
                segment.repeat(segments)
            ))
            .unwrap()
        };
        let board = |pads, segments| with(pads, segments, "");
        assert!(read_ref(&board(2, MAX_ITEMS - 6)).is_ok());
        for (pads, segments) in [(2, MAX_ITEMS - 1), (MAX_ITEMS + 1, 0)] {
            let e = read_ref(&board(pads, segments)).unwrap_err();
            assert!(
                e.contains(&format!("{} copper items", MAX_ITEMS + 1)),
                "{e}"
            );
        }
        let e = read_ref(&board(2, MAX_ITEMS - 5)).unwrap_err();
        assert!(
            e.contains(&format!(
                "{} copper items (pads, tracks and vias) and 4 courtyard edges and keepouts, which `check` also scans: {} items",
                MAX_ITEMS - 3,
                MAX_ITEMS + 1
            )),
            "{e}"
        );
        // A footprint's keepout counts as one.
        assert!(read_ref(&with(2, MAX_ITEMS - 7, keepout)).is_ok());
        let e = read_ref(&with(2, MAX_ITEMS - 6, keepout)).unwrap_err();
        assert!(e.contains("5 courtyard edges and keepouts"), "{e}");
    }

    /// A board past the grid's cap is refused before anything is allocated.
    #[test]
    fn a_board_too_large_is_refused() {
        let board = Board {
            outline: rect(0, 0, 300 * MM, 300 * MM),
            parts: vec![],
            stack: crate::stack::reference(),
        };
        let e = route(&board).unwrap_err();
        assert!(e.why.contains("larger than"), "{e:?}");
    }

    /// A zone of any net but ground, or on F.Cu, is refused.
    #[test]
    fn only_a_ground_zone_on_b_cu_is_judged_joined() {
        let board = Board {
            outline: rect(0, 0, 10 * MM, 10 * MM),
            parts: vec![],
            stack: crate::stack::reference(),
        };
        for zone in [
            Zone::outline("VDD", "B.Cu", board.outline),
            Zone::outline(GROUND, "F.Cu", board.outline),
        ] {
            let r = Routed {
                zones: vec![zone.clone()],
                ..Routed::default()
            };
            assert!(connectivity(&board, &r).is_err(), "{zone:?}");
        }
    }

    fn two_layer_stack() -> crate::stack::Stack {
        crate::stack::Stack {
            fanout: crate::route::Fanout::default(),
            senses: vec![],
            via_nm: crate::route::VIA_NM,
            drill_nm: crate::route::DRILL_NM,
            bounded: vec![],
            notes: vec![],
            copper: vec!["F.Cu".into(), "B.Cu".into()],
            planes: vec![],
            thickness: crate::stack::Thickness {
                nominal_nm: 1_600_000,
                min_nm: 1_500_000,
                max_nm: 1_700_000,
                source: "t".into(),
            },
            dielectrics: vec![],
            dielectric_max_nm: vec![],
            copper_max_nm: 0,
            copper_source: String::new(),
            permittivity_permille: 0,
            permittivity_source: String::new(),
            clearance_nm: 0,
            width_nm: 0,
            classes: vec![],
            pairs: vec![],
            oscillator: vec![],
            joins: vec![],
            thermal: vec![],
            imus: vec![],
            pours: vec![],
            exits: vec![],
            junction: None,
            regions: Vec::new(),
            power_ground: None,
            envelope: None,
        }
    }

    #[test]
    fn a_layer_row_with_a_user_name_or_a_non_canonical_copper_name_is_refused() {
        let stack = two_layer_stack();
        let judged = |layers: &str| {
            declared(
                &strict::board(&format!("(kicad_pcb (layers {layers}))")).unwrap(),
                &stack,
            )
        };
        let canonical = "(0 \"F.Cu\" signal) (2 \"B.Cu\" signal)";
        // Control: the canonical table passes the layer check (a later one
        // refuses this board, which has no zone).
        let e = judged(canonical).unwrap_err();
        assert_ne!(e.kind, "LayersDisagree", "{}", e.message);
        // KiCad's user name for a layer: items on "TOP" would sit on F.Cu.
        let e = judged("(0 \"F.Cu\" signal \"TOP\") (2 \"B.Cu\" signal)").unwrap_err();
        assert_eq!(e.kind, "LayersDisagree");
        assert!(e.message.contains("layer row `0`"), "{}", e.message);
        // KiCad's own user name on a non-copper row stays (`F.Adhesive`) ...
        let e = judged(&format!("{canonical} (9 \"F.Adhes\" user \"F.Adhesive\")")).unwrap_err();
        assert_ne!(e.kind, "LayersDisagree", "{}", e.message);
        // ... unless it is a copper layer's name, or the row has five values.
        for row in [
            "(9 \"F.Adhes\" user \"F.Cu\")",
            "(9 \"F.Adhes\" user \"*.Cu\")",
            "(9 \"F.Adhes\" user \"a\" \"b\")",
        ] {
            let e = judged(&format!("{canonical} {row}")).unwrap_err();
            assert_eq!(e.kind, "LayersDisagree", "{row}");
        }
        // A copper layer is its canonical name, not `ends_with(".Cu")`.
        let e = judged(&format!("{canonical} (1 \"X.Cu\" user)")).unwrap_err();
        assert_ne!(e.kind, "LayersDisagree", "{}", e.message);
        let e = judged("(0 \"F.Cu\" signal) (1 \"B.Cu\" signal)").unwrap_err();
        assert_eq!(e.kind, "LayersDisagree");
        // `AET-WO-1311` adversarial B: a row of a copper type is copper
        // whatever its id and name; KiCad plotted `(37 "Top" signal)` and
        // `(39 "Mid" signal)` as In1.Cu and In2.Cu (measured).
        for rows in [
            "(37 \"Top\" signal) (39 \"Mid\" signal)",
            "(3 \"Top\" power) (5 \"Mid\" mixed)",
            "(4.0 \"Top\" jumper)",
        ] {
            let e = judged(&format!("{canonical} {rows}")).unwrap_err();
            assert_eq!(e.kind, "LayersDisagree", "{rows}: {}", e.message);
        }
    }

    /// `AET-WO-1311` adversarial D and E: `read` refuses a board with no
    /// layer table (the strict reader judges item layers only against one,
    /// and `check support` reads without `declared`), a pad with no
    /// `layers` (KiCad flashed one on F.Cu and B.Cu) and a pad with a
    /// padstack of its own (KiCad flashed its size, not the pad's).
    #[test]
    fn read_refuses_what_kicad_places_otherwise() {
        let e = read_ref(
            &strict::board("(kicad_pcb (gr_rect (start 0 0) (end 10 10) (layer \"Edge.Cuts\")))")
                .unwrap(),
        )
        .unwrap_err();
        assert!(e.contains("no layer table"), "{e}");
        let fp = |pad: &str| {
            crate::sexpr::parse(&format!(
                "(footprint \"x\" (at 1 2) (property \"Reference\" \"R1\") {pad} (fp_rect (start -1 -1) (end 1 1) (layer \"F.CrtYd\")))"
            ))
            .unwrap()
        };
        assert!(
            part_of(&fp(
                "(pad \"1\" smd rect (at 0 0) (size 0.5 0.5) (layers \"F.Cu\"))"
            ))
            .is_ok()
        );
        let e = part_of(&fp("(pad \"1\" smd rect (at 0 0) (size 0.5 0.5))")).unwrap_err();
        assert!(e.contains("names no layers"), "{e}");
        let e = part_of(&fp(
            "(pad \"1\" smd rect (at 0 0) (size 0.5 0.5) (layers \"F.Cu\") (padstack (mode custom) (layer \"F.Cu\" (size 3 3))))",
        ))
        .unwrap_err();
        assert!(e.contains("padstack"), "{e}");
    }

    // ---- `AET-WO-1323` ----

    /// D1: a routing that does `w` units of work routes under a bound of `w`
    /// and is refused by name, with the bound, at `w - 1`. One board routes
    /// signals only; the other stitches ground, so a fill flood counts too.
    /// The final check is charged last (`AET-WO-1324` Q4), so `w - 1` is
    /// refused there, and one unit under the routing's own work is refused
    /// while a net is routed, by that net.
    #[test]
    fn a_routing_one_unit_over_its_bound_is_refused_by_name() {
        let board = |b: &str| Board {
            outline: rect(0, 0, 20 * MM, 20 * MM),
            parts: vec![
                resistor("R1", 5 * MM, "/A", b),
                resistor("R2", 15 * MM, b, "/A"),
            ],
            stack: crate::stack::reference(),
        };
        for b in ["/B", GROUND] {
            let board = board(b);
            let (routed, w) = route_measured(&board, Rung::TODAY, WORK).unwrap();
            assert!(w > 0, "{b}");
            let (again, at_w) = route_measured(&board, Rung::TODAY, w).unwrap();
            assert_eq!((&again, at_w), (&routed, w), "{b}");
            let e = route_measured(&board, Rung::TODAY, w - 1).unwrap_err();
            assert_eq!(e.work_bound, Some(w - 1), "{b}: {e:?}");
            assert!(e.why.contains("at the final check"), "{b}: {e:?}");
            let under = w - judge_work(&board, &again) - 1;
            let e = route_measured(&board, Rung::TODAY, under).unwrap_err();
            assert_eq!(e.work_bound, Some(under), "{b}: {e:?}");
            assert!(!e.net.is_empty(), "{b}: {e:?}");
            assert!(
                e.why.contains(&format!("its bound, {under} search steps")),
                "{b}: {e:?}"
            );
        }
    }

    /// `1307` A4's adversary, reconstructed (`spike/1323/adv1307.rs`): a
    /// 249 mm board, four LQFP-144 (the vendored footprint's pads, its
    /// courtyard as the ±11.65 mm square) and 288 two-pad nets, a random
    /// matching of the 576 pads from a fixed seed. It took 203 s to
    /// `RIPUPS`; under [`WORK`] it is refused by name.
    fn adversary(seed: u64) -> Board {
        let mut order: Vec<usize> = (0..576).collect();
        let mut s = seed;
        let mut next = || {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            s >> 33
        };
        for i in (1..order.len()).rev() {
            let j = (next() % (i as u64 + 1)) as usize;
            order.swap(i, j);
        }
        let mut nets: Vec<Option<String>> = vec![None; 576];
        for (k, w) in order.chunks(2).enumerate() {
            for &p in w {
                nets[p] = Some(format!("/N{k:03}"));
            }
        }
        let lqfp = |i: usize, cx: i64, cy: i64| {
            let (far, step, first) = (10_662_500, 500_000, -8_750_000);
            let pads = (0..144usize)
                .map(|k| {
                    let along = first + (k % 36) as i64 * step;
                    let (x, y, w, h) = match k / 36 {
                        0 => (-far, along, 1_475_000, 300_000),
                        1 => (along, far, 300_000, 1_475_000),
                        2 => (far, -along, 1_475_000, 300_000),
                        _ => (-along, -far, 300_000, 1_475_000),
                    };
                    let (x, y) = (cx + x, cy + y);
                    Pad {
                        corner_nm: 75_000,
                        ..pad(
                            &(k + 1).to_string(),
                            nets[i * 144 + k].as_deref(),
                            rect(x - w / 2, y - h / 2, x + w / 2, y + h / 2),
                        )
                    }
                })
                .collect();
            let c = 11_650_000;
            let q = [
                (cx - c, cy - c),
                (cx + c, cy - c),
                (cx + c, cy + c),
                (cx - c, cy + c),
            ];
            Part {
                reference: format!("U{}", i + 1),
                rotation: 0,
                pads,
                courtyard: (0..4).map(|k| (q[k], q[(k + 1) % 4])).collect(),
                keepouts: Vec::new(),
                inner_keepouts: Vec::new(),
            }
        };
        let parts = [(62, 62), (187, 62), (62, 187), (187, 187)]
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| lqfp(i, x * MM, y * MM))
            .collect();
        Board {
            outline: rect(0, 0, 249 * MM, 249 * MM),
            parts,
            stack: crate::stack::reference(),
        }
    }

    /// D1, the acceptance: the adversary is refused by the work bound, by
    /// name and with the net it was routing, long before `RIPUPS`.
    #[test]
    fn the_1307_adversary_is_refused_by_the_work_bound() {
        let e = route(&adversary(1307)).unwrap_err();
        assert_eq!(e.work_bound, Some(WORK), "{e:?}");
        assert!(e.net.starts_with("/N"), "{e:?}");
        assert!(
            e.why
                .contains("the router's work passed its bound, 350000000"),
            "{e:?}"
        );
    }

    /// D3 (`1310` A7): a footprint keepout must lie inside the footprint's
    /// courtyard outline or its pad field, edges included, at any turn; one
    /// outside both is refused at read, by the part's name.
    #[test]
    fn a_keepout_outside_its_own_footprint_is_refused_at_read() {
        let zone = |(x0, y0, x1, y1): (f64, f64, f64, f64)| {
            format!(
                "(zone (layer \"F.Cu\") (keepout (tracks not_allowed) (vias not_allowed) (pads not_allowed) (copperpour not_allowed) (footprints allowed)) (polygon (pts (xy {x0} {y0}) (xy {x1} {y0}) (xy {x1} {y1}) (xy {x0} {y1}))))"
            )
        };
        let fp = |at: &str, yard: &str, pad: &str, z: &str| {
            part_of(
                &crate::sexpr::parse(&format!(
                    "(footprint \"x\" (at {at}) (property \"Reference\" \"K1\") {pad} {yard} {z})"
                ))
                .unwrap(),
            )
        };
        let small = "(pad \"1\" smd rect (at 0 0) (size 0.2 0.2) (layers \"F.Cu\"))";
        let wide = "(fp_rect (start -2 -1) (end 2 1) (layer \"F.CrtYd\"))";
        let refused = "K1's keepout on F.Cu lies outside its own courtyard and pad field";
        // On the courtyard's edge, whole: read. Moved off the part: refused.
        assert!(fp("5 5", wide, small, &zone((3.0, 4.0, 7.0, 6.0))).is_ok());
        assert_eq!(
            fp("5 5", wide, small, &zone((13.0, 4.0, 17.0, 6.0))).unwrap_err(),
            refused
        );
        assert_eq!(
            fp("5 5", wide, small, &zone((3.0, 4.0, 7.1, 6.0))).unwrap_err(),
            refused
        );
        // Turned 90°: the courtyard stands 2 wide and 4 tall on the board.
        assert!(fp("5 5 90", wide, small, &zone((4.0, 3.0, 6.0, 7.0))).is_ok());
        assert_eq!(
            fp("5 5 90", wide, small, &zone((3.0, 4.0, 7.0, 6.0))).unwrap_err(),
            refused
        );
        // An L-shaped courtyard: a keepout in either leg is read; one across
        // the notch, inside the L's box, is not.
        let ell = "(fp_poly (pts (xy -2 -2) (xy 2 -2) (xy 2 0) (xy 0 0) (xy 0 2) (xy -2 2)) (layer \"F.CrtYd\"))";
        assert!(fp("5 5", ell, small, &zone((3.0, 3.0, 7.0, 5.0))).is_ok());
        assert!(fp("5 5", ell, small, &zone((3.0, 3.0, 5.0, 7.0))).is_ok());
        assert_eq!(
            fp("5 5", ell, small, &zone((4.0, 4.0, 6.0, 6.0))).unwrap_err(),
            refused
        );
        // Beyond a small courtyard but inside the pad field: read.
        let tiny = "(fp_rect (start -0.2 -0.2) (end 0.2 0.2) (layer \"F.CrtYd\"))";
        let big = "(pad \"1\" smd rect (at 0 0) (size 2 2) (layers \"F.Cu\"))";
        assert!(fp("5 5", tiny, big, &zone((4.2, 4.2, 5.8, 5.8))).is_ok());
        assert_eq!(
            fp("5 5", tiny, small, &zone((4.2, 4.2, 5.8, 5.8))).unwrap_err(),
            refused
        );
    }

    /// `paired(12 mm)` with a part `S` whose two `/S` pads stand at
    /// (x, y1) and (x, y2), in µm (`1311` F2).
    fn with_s(x: i64, y1: i64, y2: i64) -> Board {
        let at = |x: i64, y: i64| rect(x - 150_000, y - 150_000, x + 150_000, y + 150_000);
        let mut board = paired(12 * MM);
        board.parts.push(Part {
            rotation: 0,
            reference: "S".into(),
            pads: vec![
                pad("1", Some("/S"), at(x * 1000, y1 * 1000)),
                pad("2", Some("/S"), at(x * 1000, y2 * 1000)),
            ],
            courtyard: Vec::new(),
            keepouts: Vec::new(),
            inner_keepouts: Vec::new(),
        });
        board
    }

    /// D4 (`1311` F2): the breakout that met its own run three pitches in
    /// and walked back along it left the run's head a stub, which
    /// `connectivity` refused ("joined to nothing"). Pruned, the board routes.
    #[test]
    fn a_pairs_breakout_leaves_no_stub() {
        let board = with_s(7000, 3000, 8000);
        let routed = route(&board).unwrap();
        connectivity(&board, &routed).unwrap();
        let report = pairs(&board, &routed).unwrap();
        assert_eq!(report.len(), 1);
    }

    /// D4, swept as `1307` B6 swept placements: `S` at every x from 0.5 to
    /// 19.5 mm by 0.5 mm and each (y1, y2) of {1, 2, 3, 4} × {6.5, 7, 8, 9}
    /// mm. None reaches `connectivity`'s "joined to nothing"; each routes or
    /// is refused by a name before it.
    #[test]
    fn no_placement_of_a_crossing_part_leaves_a_pair_stub() {
        let mut routed = 0;
        for xi in 0..39 {
            for y1 in [1000, 2000, 3000, 4000] {
                for y2 in [6500, 7000, 8000, 9000] {
                    let x = 500 + 500 * xi;
                    match route(&with_s(x, y1, y2)) {
                        Ok(_) => routed += 1,
                        Err(e) => assert!(
                            !e.why.contains("joined to nothing"),
                            "{x}, {y1}, {y2}: {e:?}"
                        ),
                    }
                }
            }
        }
        assert!(routed > 0);
    }

    /// D4, the adversarial pass's A1: a pair whose pads the grid cannot
    /// reach is joined at each escape's far end, outside the pad; `prune`
    /// keeps that end, as it keeps an end in a pad. Two SOIC-like parts,
    /// 8 pads a side at 0.4 mm, 0.15 mm wide, `/P` and `/N` two pads apart.
    #[test]
    fn a_pair_on_escaped_pads_keeps_its_breakouts() {
        let side = |k: usize| match k {
            2 => Some("/P"),
            4 => Some("/N"),
            _ => None,
        };
        let soic = |reference: &str, cx: i64, nets: [fn(usize) -> Option<&'static str>; 2]| {
            let mut pads = Vec::new();
            for (col, net) in [-1, 1].into_iter().zip(nets) {
                for k in 0..8 {
                    let (x, y) = (cx + col * 2 * MM, 6 * MM + k as i64 * 400_000 - 1_400_000);
                    let number = (pads.len() + 1).to_string();
                    pads.push(pad(
                        &number,
                        net(k),
                        rect(x - MM / 2, y - 75_000, x + MM / 2, y + 75_000),
                    ));
                }
            }
            Part {
                rotation: 0,
                reference: reference.into(),
                pads,
                courtyard: Vec::new(),
                keepouts: Vec::new(),
                inner_keepouts: Vec::new(),
            }
        };
        let none: fn(usize) -> Option<&'static str> = |_| None;
        let mut stack = crate::stack::reference();
        stack.pairs.push(crate::stack::Pair {
            name: "X".into(),
            nets: ["/P".into(), "/N".into()],
            gap_nm: 300_000,
            width_nm: 200_000,
        });
        let board = Board {
            outline: rect(0, 0, 24 * MM, 12 * MM),
            parts: vec![
                soic("A", 5 * MM, [none, side]),
                soic("B", 19 * MM, [side, none]),
            ],
            stack,
        };
        let routed = route(&board).unwrap();
        connectivity(&board, &routed).unwrap();
    }

    /// D4: the pairs' copper is judged right after the pair loop. Here the
    /// pruned run's gap breaks, which the pair judge names; without the
    /// early judge, `/S` is refused first, for the pair's copper in its way.
    #[test]
    fn a_pair_the_judge_refuses_is_refused_by_its_own_name_first() {
        let e = route(&with_s(10_750, 1000, 6500)).unwrap_err();
        assert_eq!(e.net, "", "{e:?}");
        assert!(
            e.why
                .starts_with("pair `X`: `/P`: the coupled run breaks at"),
            "{e:?}"
        );
    }

    // ---- `AET-WO-1324` ----

    /// Sentinel-02-power's gate inputs: JLCPCB's +0.13 mm hole and
    /// ±0.075 mm position, 18 µm plating; `/S` and ground judged.
    fn jlc() -> crate::stack::JunctionRule {
        crate::stack::JunctionRule {
            nets: vec!["/S".into(), GROUND.into()],
            hole_plus_nm: 130_000,
            hole_offset_nm: 75_000,
            plating_nm: 18_000,
        }
    }

    /// A 20 mm board with two pads of `/S` and two of `/T` at its corners,
    /// plus `extra` parts, judged by `rule`.
    fn judged(rule: Option<crate::stack::JunctionRule>, extra: Vec<Part>) -> Board {
        let mut stack = crate::stack::reference();
        stack.junction = rule;
        let mut parts = vec![
            resistor("R1", 2 * MM, "/S", "/T"),
            resistor("R2", 18 * MM, "/T", "/S"),
        ];
        parts.extend(extra);
        Board {
            outline: rect(0, 0, 20 * MM, 20 * MM),
            parts,
            stack,
        }
    }

    fn router<'a>(board: &'a Board, arrays: &[Array]) -> Router<'a> {
        let grid = Grid::new(board.outline).unwrap();
        Router::new(board, grid, vec!["/S".into(), "/T".into()], arrays, 0)
    }

    fn node_at(r: &Router<'_>, x: i64, y: i64) -> usize {
        grid_node(&r.grid, x, y).unwrap()
    }

    /// The regions of two 0.3 mm vias meet where their cells do: at 108
    /// offsets of the router's grid, out to (5, 3), and at (4, 4), 0.707 mm
    /// apart, where twice the reach is only 0.698 mm, so a disc would pass
    /// the very pair `extract` refused on Sentinel-02-power (PC0).
    #[test]
    fn two_junction_regions_meet_where_their_cells_do_not_where_a_disc_does() {
        let rule = jlc();
        assert_eq!(rule.reach(300_000), 349_068);
        let board = judged(Some(rule.clone()), Vec::new());
        let r = router(&board, &[]);
        let meet = &r.junction[0].as_ref().unwrap().meet;
        assert_eq!(meet.len(), 108);
        for at in [(4, 4), (5, 3), (-5, -3), (0, 5), (-5, 0)] {
            assert!(meet.contains(&at), "{at:?}");
        }
        for at in [(0, 0), (4, 5), (5, 5), (6, 0), (0, -6)] {
            assert!(!meet.contains(&at), "{at:?}");
        }
        let d2 = 2 * (4 * PITCH_NM) * (4 * PITCH_NM);
        assert!(4 * rule.reach(300_000).pow(2) < d2);
        // `/T` is not judged, and no net is on a board the gate does not run on
        assert!(r.junction[1].is_none());
        let off = judged(None, Vec::new());
        assert!(router(&off, &[]).junction.iter().all(Option::is_none));
    }

    /// `AET-WO-4423` A4b, A3 (F33): a fence's edge, where a tap branch would
    /// join the rest of its net outside the part's pad. A track or via of the
    /// net centred at a node is fenced when it would come within the board's
    /// clearance of the fenced copper: at exactly that much clear it is open,
    /// one nanometre nearer it is fenced. A track is fenced on the shape's
    /// layer alone; a via on both.
    #[test]
    fn a_fence_holds_a_branch_the_board_s_clearance_clear_of_the_copper_it_fences() {
        let board = judged(None, Vec::new());
        let r = router(&board, &[]);
        let (x, y) = (10 * MM, 8 * MM);
        let far = node_at(&r, x + 4 * PITCH_NM, y);
        let near = node_at(&r, x + 3 * PITCH_NM, y);
        let fence = |r_nm: i64| {
            let s = Shape {
                rect: Rect::point(x, y),
                r: r_nm,
            };
            r.fence_of(0, &[(s, Some(Layer::F))])
        };
        let c = board.stack.clearance_nm;
        let track = r.rule(0).width_nm / 2 + c;
        let f = fence(4 * PITCH_NM - track);
        assert!(!f.track[0][far] && f.track[0][near]);
        assert!(!f.track[1][near]);
        assert!(fence(4 * PITCH_NM - track + 1).track[0][far]);
        let via = r.rule(0).via_nm / 2 + c;
        let f = fence(4 * PITCH_NM - via);
        assert!(!f.via[far] && f.via[near]);
        assert!(fence(4 * PITCH_NM - via + 1).via[far]);
    }

    /// `AET-WO-4423` A4b: a fence closes its nodes to its own net's tracks
    /// (on its shape's layer) and vias, by every test the router asks, and
    /// to no other net.
    #[test]
    fn a_fence_closes_its_nodes_to_its_own_net_alone() {
        let board = judged(None, Vec::new());
        let mut r = router(&board, &[]);
        let n = node_at(&r, 10 * MM, 8 * MM);
        let open = |r: &Router<'_>, net: usize| {
            [
                r.hard_open(Layer::F, n, net),
                r.via_open(n, net),
                r.hard_via_open(n, net),
                r.hard_open(Layer::B, n, net),
            ]
        };
        assert_eq!([open(&r, 0), open(&r, 1)], [[true; 4]; 2]);
        let s = Shape {
            rect: Rect::point(10 * MM, 8 * MM),
            r: 0,
        };
        r.fence = Some(r.fence_of(0, &[(s, Some(Layer::F))]));
        assert_eq!(open(&r, 0), [false, false, false, true]);
        assert_eq!(open(&r, 1), [true; 4]);
    }

    /// `AET-WO-4423` A4b: the rest of a net routes without its tap branch's
    /// own pads, fenced off them; with no branch, as it always has.
    #[test]
    fn the_rest_of_a_net_routes_fenced_off_its_branch_s_own_pads() {
        let board = judged(None, Vec::new());
        let mut r = router(&board, &[]);
        // R1.1 and R2.2, both on `/S`
        let pads = [(0, 0), (1, 1)];
        assert_eq!(r.fence_off(0, &pads), pads);
        assert!(r.fence.is_none());
        r.senses[0] = vec![Branch {
            pin: (0, 0),
            with: None,
            at: (1, 1),
        }];
        assert_eq!(r.fence_off(0, &pads), [(1, 1)]);
        let inside = |part: usize, pad: usize| {
            r.grid
                .nodes(board.parts[part].pads[pad].rect)
                .collect::<Vec<_>>()
        };
        let own = inside(0, 0);
        assert!(!own.is_empty());
        assert!(
            own.iter()
                .all(|&n| !r.hard_open(Layer::F, n, 0) && !r.via_open(n, 0))
        );
        assert!(inside(1, 1).iter().any(|&n| r.hard_open(Layer::F, n, 0)));
    }

    /// `AET-WO-4423` A4b: a branch of a filled net lays no via (one would
    /// meet its plane). Across a wall of `/T` on F.Cu, R1.1 reaches R2.2 only
    /// through B.Cu: refused with no via, laid with them.
    #[test]
    fn a_branch_with_no_via_does_not_cross_to_b_cu() {
        let board = judged(None, Vec::new());
        let laid = |vias: bool| {
            let mut r = router(&board, &[]);
            let wall: Vec<Node> = (0..=160)
                .filter_map(|k| grid_node(&r.grid, 10 * MM, k * PITCH_NM))
                .map(|n| (Layer::F, n))
                .collect();
            r.commit(1, &wall);
            r.senses[0] = vec![Branch {
                pin: (0, 0),
                with: None,
                at: (1, 1),
            }];
            r.branches(0, vias).is_ok()
        };
        assert!(!laid(false));
        assert!(laid(true));
    }

    /// A judged net's via keeps its laid vias' regions: at (4, 4) pitches
    /// from one, where the hole gap alone allows it, it may not stand; at
    /// (6, 0) it may; once the net is taken up, it may again.
    #[test]
    fn a_judged_nets_via_stays_out_of_its_laid_vias_regions() {
        let (x, y) = (10 * MM, 8 * MM);
        let near = (x + 4 * PITCH_NM, y + 4 * PITCH_NM);
        let apart = (x + 6 * PITCH_NM, y);
        let board = judged(Some(jlc()), Vec::new());
        let mut r = router(&board, &[]);
        let a = node_at(&r, x, y);
        r.commit(0, &[(Layer::F, a), (Layer::B, a)]);
        assert!(r.via_open(a, 0));
        assert!(!r.via_open(node_at(&r, near.0, near.1), 0));
        assert!(r.via_open(node_at(&r, apart.0, apart.1), 0));
        r.rip(0);
        assert!(r.via_open(node_at(&r, near.0, near.1), 0));
        // with no rule, the hole gap (0.56 mm) alone admits (4, 4)
        let free = judged(None, Vec::new());
        let mut r = router(&free, &[]);
        let a = node_at(&r, x, y);
        r.commit(0, &[(Layer::F, a), (Layer::B, a)]);
        assert!(r.via_open(node_at(&r, near.0, near.1), 0));
    }

    /// Within one path: two new vias whose regions meet are a close pair,
    /// as two within the hole gap are; with no rule they are not.
    #[test]
    fn a_paths_own_vias_whose_regions_meet_are_a_close_pair() {
        let path = |r: &Router<'_>| {
            let (x, y) = (10 * MM, 8 * MM);
            let mut p = vec![(Layer::F, node_at(r, x, y))];
            for k in 0..=4 {
                p.push((Layer::B, node_at(r, x + k * PITCH_NM, y)));
            }
            for k in 1..=4 {
                p.push((Layer::B, node_at(r, x + 4 * PITCH_NM, y + k * PITCH_NM)));
            }
            p.push((Layer::F, node_at(r, x + 4 * PITCH_NM, y + 4 * PITCH_NM)));
            p
        };
        let board = judged(Some(jlc()), Vec::new());
        let r = router(&board, &[]);
        assert_eq!(r.close_vias(0, &path(&r)), Some((0, 10)));
        assert_eq!(r.close_vias(1, &path(&r)), None);
        let free = judged(None, Vec::new());
        let r = router(&free, &[]);
        assert_eq!(r.close_vias(0, &path(&r)), None);
    }

    /// A through-hole pad and an array via of a judged net hold their own
    /// regions (`extract` prices both as vias): a 1 mm hole's region meets a
    /// via's 1 mm off and not 1.25 mm off; an array via on the grid keeps a
    /// routed via (4, 4) pitches off it, where the hole gap would not.
    #[test]
    fn a_judged_nets_through_hole_pad_and_array_via_hold_their_regions() {
        let (x, y) = (10 * MM, 10 * MM);
        let tht = Part {
            reference: "J1".into(),
            rotation: 0,
            pads: vec![Pad {
                drill_nm: Some(1_000_000),
                ..pad(
                    "1",
                    Some("/S"),
                    rect(x - 850_000, y - 850_000, x + 850_000, y + 850_000),
                )
            }],
            courtyard: Vec::new(),
            keepouts: Vec::new(),
            inner_keepouts: Vec::new(),
        };
        let board = judged(Some(jlc()), vec![tht]);
        let r = router(&board, &[]);
        let j = r.junction[0].as_ref().unwrap();
        assert!(j.fixed[node_at(&r, x + MM, y)]);
        assert!(!j.fixed[node_at(&r, x + MM + MM / 4, y)]);
        assert!(
            !r.junction[1]
                .as_ref()
                .is_some_and(|j| j.fixed.contains(&true))
        );
        let (ax, ay) = (6 * MM, 14 * MM);
        let array = Array {
            reference: "U9".into(),
            pad: "9".into(),
            net: "/S".into(),
            via_nm: 600_000,
            drill_nm: 300_000,
            at: vec![(ax, ay)],
        };
        let board = judged(Some(jlc()), Vec::new());
        let r = router(&board, std::slice::from_ref(&array));
        assert!(!r.via_open(node_at(&r, ax + 4 * PITCH_NM, ay + 4 * PITCH_NM), 0));
        assert!(r.via_open(node_at(&r, ax + 6 * PITCH_NM, ay), 0));
        let free = judged(None, Vec::new());
        let r = router(&free, std::slice::from_ref(&array));
        assert!(r.via_open(node_at(&r, ax + 4 * PITCH_NM, ay + 4 * PITCH_NM), 0));
    }

    /// The index picks what scanning every remaining pad against the whole
    /// tree picked, step by step: the least (distance, node), then the
    /// first pad in order; on a lattice where distances tie, with nodes
    /// added out of order and twice, and the picked pad removed each step.
    #[test]
    fn the_nearest_index_picks_what_the_whole_scan_picked_ties_included() {
        let grid = Grid::new(rect(0, 0, 10 * MM, 10 * MM)).unwrap();
        let mut s = 1324_u64;
        let mut next = |m: u64| {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (s >> 33) % m
        };
        let mut centres: Vec<(i64, i64)> = (0..40)
            .map(|_| ((next(9) as i64 + 1) * MM, (next(9) as i64 + 1) * MM))
            .collect();
        let mut index = Nearest::new(centres.clone());
        let mut tree: Vec<usize> = Vec::new();
        let mut picks = 0;
        while !centres.is_empty() {
            let batch: Vec<usize> = (0..1 + next(12))
                .map(|_| {
                    // whole millimetres and half: many equal distances
                    let (i, j) = (next(21) as usize * 4, next(21) as usize * 4);
                    j * grid.nx + i
                })
                .collect();
            let work = index.add(&grid, &batch);
            assert_eq!(work, (batch.len() * centres.len()) as u64);
            tree.extend(&batch);
            let scan = centres
                .iter()
                .enumerate()
                .map(|(k, &(cx, cy))| {
                    let near = tree
                        .iter()
                        .map(|&n| {
                            let (x, y) = grid.at(n);
                            ((x - cx).abs() + (y - cy).abs(), n)
                        })
                        .min()
                        .unwrap();
                    (k, near)
                })
                .min_by_key(|&(k, (d, _))| (d, k))
                .map(|(k, (_, n))| (k, n));
            let (got, work) = index.pick();
            assert_eq!(got, scan, "step {picks}");
            assert_eq!(work, centres.len() as u64);
            let k = got.unwrap().0;
            index.remove(k);
            centres.remove(k);
            picks += 1;
        }
        assert_eq!(picks, 40);
    }

    /// A search charges each source it seeds: ten sources and a goal met at
    /// the first state expanded cost eleven units.
    #[test]
    fn a_search_charges_every_source_it_seeds() {
        let board = judged(None, Vec::new());
        let mut r = router(&board, &[]);
        let sources: Vec<Node> = (0..10)
            .map(|k| (Layer::B, node_at(&r, 5 * MM + k * PITCH_NM, 10 * MM)))
            .collect();
        let all = r.window(&[], None);
        let found = r.search(0, &sources, &|_, _| true, &|_| 0, true, all, false);
        assert!(found.is_some());
        assert_eq!(r.work, 11);
    }

    /// The final check is charged its pairs before it runs: ten one-pad
    /// nets lay no copper, and their routing's work is the check's 45 pairs;
    /// one unit less is refused by name at the final check.
    #[test]
    fn the_final_check_is_charged_its_pairs() {
        let parts = (0..10)
            .map(|k| Part {
                reference: format!("P{k}"),
                rotation: 0,
                pads: vec![pad(
                    "1",
                    Some(&format!("/N{k}")),
                    rect(
                        (2 + k) * MM,
                        10 * MM,
                        (2 + k) * MM + 300_000,
                        10 * MM + 300_000,
                    ),
                )],
                courtyard: Vec::new(),
                keepouts: Vec::new(),
                inner_keepouts: Vec::new(),
            })
            .collect();
        let board = Board {
            outline: rect(0, 0, 20 * MM, 20 * MM),
            parts,
            stack: crate::stack::reference(),
        };
        let (routed, w) = route_measured(&board, Rung::TODAY, WORK).unwrap();
        assert_eq!((w, judge_work(&board, &routed)), (45, 45));
        let e = route_measured(&board, Rung::TODAY, 44).unwrap_err();
        assert_eq!(e.work_bound, Some(44), "{e:?}");
        assert!(e.net.is_empty(), "{e:?}");
        assert!(e.why.contains("at the final check"), "{e:?}");
    }

    /// N one-pad parts on a square lattice at 2 mm, every pad on one net
    /// that is not stitched (`AET-WO-1324` (2), `1323` D6's board,
    /// reconstructed).
    fn lattice(n: usize) -> Board {
        let side = (n as f64).sqrt().ceil() as i64;
        let (margin, pitch) = (3 * MM, 2 * MM);
        let parts = (0..n as i64)
            .map(|k| {
                let (x, y) = (margin + (k % side) * pitch, margin + (k / side) * pitch);
                Part {
                    reference: format!("P{k}"),
                    rotation: 0,
                    pads: vec![pad(
                        "1",
                        Some("/BIG"),
                        rect(x - 250_000, y - 250_000, x + 250_000, y + 250_000),
                    )],
                    courtyard: Vec::new(),
                    keepouts: Vec::new(),
                    inner_keepouts: Vec::new(),
                }
            })
            .collect();
        let w = 2 * margin + (side - 1) * pitch;
        Board {
            outline: rect(0, 0, w, w),
            parts,
            stack: crate::stack::reference(),
        }
    }

    /// (2), the acceptance: one net of 400, 900 and 1,600 pads routes, and
    /// the work charged for it is its pairs of (pad, tree node) the index
    /// takes, the sources each search seeds, the states expanded and the
    /// final check's pairs: as measured, growing as N² (the scan it
    /// replaced grew as N³: 24.6 G pairs at 1,600, 130 s in `1323`). The
    /// bound: 1,600 pads charge under a third of [`WORK`], and between 8
    /// and 24 times 400 pads' (N² gives 16; an uncharged scan or seed 4).
    /// Counts only, never a clock.
    #[test]
    fn one_net_of_1600_pads_is_charged_its_quadratic_work() {
        let work: Vec<u64> = [400, 900, 1600]
            .iter()
            .map(|&n| route_measured(&lattice(n), Rung::TODAY, WORK).unwrap().1)
            .collect();
        assert_eq!(work, [6_163_182, 31_193_212, 98_575_542]);
        assert!(3 * work[2] < WORK, "{work:?}");
        assert!(
            work[2] >= 8 * work[0] && work[2] <= 24 * work[0],
            "{work:?}"
        );
    }

    /// A2: the regions' meeting offsets, taken run by run, are exactly every
    /// `ca − cb`, for equal and unequal regions, small and large.
    #[test]
    fn the_meeting_offsets_by_runs_are_every_cell_difference() {
        use crate::flow::Region;
        let h = crate::supply::PITCH_NM;
        let every = |a: &Region, b: &Region| {
            let mut out = BTreeSet::new();
            for &(ai, aj) in &a.cells {
                for &(bi, bj) in &b.cells {
                    out.insert((ai - bi, aj - bj));
                }
            }
            out
        };
        for (ra, rb) in [
            (349_068, 349_068),
            (699_068, 349_068),
            (349_068, 699_068),
            (1_000_000, 250_001),
            (62_500, 62_499),
        ] {
            let (a, b) = (Region::new(h, ra), Region::new(h, rb));
            assert_eq!(meeting(&a, &b), every(&a, &b), "{ra} {rb}");
        }
        // any cell set, not only a disc's: rows with gaps, of unequal reach,
        // whose spans neither nest nor touch
        let ragged = |cells: &[(i64, i64)]| Region {
            cells: cells.iter().copied().collect(),
            faces: Vec::new(),
        };
        let a = ragged(&[(0, 0), (1, 0), (5, 0), (9, 0), (-3, 1), (2, 1), (3, 1)]);
        let b = ragged(&[(0, 0), (7, 0), (8, 0), (-6, 2), (4, 2)]);
        assert_eq!(meeting(&a, &b), every(&a, &b));
        assert_eq!(meeting(&b, &a), every(&b, &a));
    }

    /// A1: a path whose first and third vias' regions meet, with a second via
    /// between, cannot be laid flat (the run between ends on the far layer);
    /// the third via's node is banned, never laid unchecked. Under the hole
    /// gap alone, the same.
    #[test]
    fn a_close_pair_with_a_via_between_is_banned_not_flattened() {
        for (rule, far) in [(Some(jlc()), 5), (None, 4)] {
            let board = judged(rule, Vec::new());
            let mut r = router(&board, &[]);
            let (x, y) = (10 * MM, 8 * MM);
            let n = |r: &Router<'_>, i: i64, j: i64| node_at(r, x + i * PITCH_NM, y + j * PITCH_NM);
            let mut p = vec![(Layer::F, n(&r, 0, 0)), (Layer::B, n(&r, 0, 0))];
            for k in 1..=6 {
                p.push((Layer::B, n(&r, 0, k)));
            }
            p.push((Layer::F, n(&r, 0, 6)));
            for k in 1..=far {
                p.push((Layer::F, n(&r, k, 6)));
            }
            for k in (0..=5).rev() {
                p.push((Layer::F, n(&r, far, k)));
            }
            p.push((Layer::B, n(&r, far, 0)));
            p.push((Layer::B, n(&r, far + 1, 0)));
            let before = p.clone();
            assert_eq!(r.unhop(0, &mut p, false), None, "{far}");
            assert!(r.banned.contains(&n(&r, far, 0)), "{far}");
            assert_eq!(p, before, "{far}");
        }
    }

    // ---- `AET-WO-4415b`: the held fan-outs ([`runs`], [`assign`]) ----

    #[test]
    fn a_run_is_neighbouring_pads_of_one_row_at_most_four_long() {
        // side 0's six pads (0..6) and side 1's (6..12), 0.5 mm apart along
        // each side; 5 and 6 are consecutive in the footprint, a side apart
        let u = ring(6, 4 * MM, 2, false);
        let board = Board {
            outline: rect(40 * MM, 40 * MM, 60 * MM, 60 * MM),
            parts: vec![u],
            stack: crate::stack::reference(),
        };
        let covered: Vec<(usize, PadRef)> = [0, 1, 2, 3, 4, 5, 6, 8]
            .into_iter()
            .map(|i| (0, (0, i)))
            .collect();
        let got: Vec<Vec<usize>> = runs(&board, &covered)
            .iter()
            .map(|r| r.iter().map(|&(_, (_, i))| i).collect())
            .collect();
        assert_eq!(got, vec![vec![0, 1, 2, 3], vec![4, 5], vec![6], vec![8]]);
        assert_eq!(orders(3).len(), 6);
        assert_eq!(
            orders(3).into_iter().collect::<BTreeSet<_>>().len(),
            6,
            "every order once"
        );
    }

    /// A four-layer board: `U`, a two-sided ring of six pads a side, its
    /// first `wired` pads alternating `GND` and `VDD`, each a plane's net,
    /// the rest unconnected; `covered`, by pad index, held.
    fn fanned(wired: usize, covered: &[usize]) -> Board {
        let mut stack = crate::stack::reference();
        stack.copper = vec![
            "F.Cu".into(),
            "In1.Cu".into(),
            "In2.Cu".into(),
            "B.Cu".into(),
        ];
        stack.planes = vec![
            ("In1.Cu".into(), GROUND.into()),
            ("In2.Cu".into(), "VDD".into()),
        ];
        let mut u = ring(6, 4 * MM, 2, false);
        for (k, p) in u.pads.iter_mut().enumerate().take(wired) {
            p.net = Some(if k % 2 == 0 { GROUND } else { "VDD" }.to_owned());
        }
        stack.fanout.covered = covered
            .iter()
            .map(|&k| crate::supply::Covered {
                domain: "VDD".into(),
                cap_um: 1500,
                reference: "U".into(),
                pad: u.pads[k].number.clone(),
                net: u.pads[k].net.clone().unwrap(),
            })
            .collect();
        Board {
            outline: rect(42 * MM, 44 * MM, 58 * MM, 56 * MM),
            parts: vec![u],
            stack,
        }
    }

    /// The worst exit of `board`'s covered pins on `routed`, to 0.1 mm, by
    /// the gate's own walk.
    fn worst_exit(board: &Board, routed: &Routed) -> u32 {
        (1..=40)
            .map(|um| um * 100)
            .find(|&cap_um| {
                let capped: Vec<crate::supply::Covered> = board
                    .stack
                    .fanout
                    .covered
                    .iter()
                    .map(|c| crate::supply::Covered {
                        cap_um,
                        ..c.clone()
                    })
                    .collect();
                crate::supply::fanout_unmet(board, routed, &capped)
                    .unwrap()
                    .is_none()
            })
            .expect("every exit within 4 mm")
    }

    #[test]
    fn the_order_searched_once_is_laid_by_every_route_and_holding_never_lengthens_the_worst_exit() {
        // one run, side 0's first four pads, beside pads that need no route
        let covered: Vec<usize> = (0..4).collect();
        let board = fanned(4, &covered);
        let order = assign(&board).unwrap();
        assert_eq!(order.len(), 4, "{order:?}");
        // laid from the order, the board is the one searched in the route
        let mut laid = board.clone();
        laid.stack.fanout.order = order;
        let (searched, w_search) = route_measured(&board, Rung::TODAY, WORK).unwrap();
        let (at, w_laid) = route_measured(&laid, Rung::TODAY, WORK).unwrap();
        assert_eq!(searched, at);
        // laying the order is cheaper than searching it again
        assert!(w_laid < w_search, "laid {w_laid} searched {w_search}");
        // the same board with nothing held
        let mut bare = board.clone();
        bare.stack.fanout = Fanout::default();
        let free = route(&bare).unwrap();
        assert_ne!(free, at, "the hold moved the copper");
        assert!(
            worst_exit(&board, &at) <= worst_exit(&board, &free),
            "held {} free {}",
            worst_exit(&board, &at),
            worst_exit(&board, &free)
        );
        // with no pad covered the search is empty and nothing is held
        assert_eq!(assign(&bare).unwrap(), Vec::new());
    }

    #[test]
    fn a_pad_only_held_fan_outs_block_is_refused_naming_them() {
        // every pad of both sides held: a pad whose own fan-out found no
        // site is pinned by its neighbours' held copper, never ripping it
        let e = route(&fanned(12, &(0..12).collect::<Vec<_>>())).unwrap_err();
        assert!(e.why.contains("only held fan-outs of"), "{e:?}");
        assert!(!e.why.contains("pair"), "{e:?}");
    }

    #[test]
    fn held_copper_pins_and_neither_unlay_nor_a_trial_takes_it_up() {
        let board = judged(None, vec![]);
        let (s, t) = (0, 1);
        let here = Rect::point(10 * MM, 10 * MM);
        let named = |r: &Router<'_>, fixed: bool| {
            r.near(here, 300_000, [true, true], t, None, fixed)
                .contains(&s)
        };
        // a held track of /S alone: it pins, and is never named to rip
        let mut r = router(&board, &[]);
        let (a, b, c) = (
            node_at(&r, 9 * MM, 10 * MM),
            node_at(&r, 11 * MM, 10 * MM),
            node_at(&r, 13 * MM, 10 * MM),
        );
        let track: Vec<Node> = vec![(Layer::F, a), (Layer::F, b)];
        r.commit(s, &track);
        assert!(
            named(&r, false) && !named(&r, true),
            "free copper is rippable"
        );
        r.hold(&track);
        assert!(!named(&r, false) && named(&r, true), "a held track pins");
        // a trial over it, taken up, leaves it; so does unlay
        let trial: Vec<Node> = vec![(Layer::F, a), (Layer::F, b), (Layer::F, c)];
        r.commit(s, &trial);
        r.take_up(s, &trial);
        assert!(
            r.edges[s][0].contains(&(a.min(b), a.max(b))),
            "take_up kept the held edge"
        );
        assert!(
            !r.edges[s][0].contains(&(b.min(c), b.max(c))),
            "and took the trial's own"
        );
        r.unlay(s);
        assert!(
            r.edges[s][0].contains(&(a.min(b), a.max(b))),
            "unlay kept the held edge"
        );
        // a held via of /S alone
        let mut r = router(&board, &[]);
        let v = node_at(&r, 10 * MM, 10 * MM);
        let via: Vec<Node> = vec![(Layer::F, v), (Layer::B, v)];
        r.commit(s, &via);
        r.hold(&via);
        assert!(!named(&r, false) && named(&r, true), "a held via pins");
        r.unlay(s);
        assert_eq!(r.vias.get(&v), Some(&s), "unlay kept the held via");
    }

    #[test]
    fn the_search_chooses_the_laying_that_scores_best_from_where_it_began() {
        // one run of four beside connected pads, where blocked trials raise
        // the history: every order and choice of rows, each scored as a
        // trial lays it (committed, not held) on a router fresh from the
        // board; the search's choice is the best of them (a trial biased by
        // the ones before it chose a 1.5 mm worst against 1.375)
        let board = fanned(12, &(0..4).collect::<Vec<_>>());
        let fresh = || {
            Router::new(
                &board,
                Grid::new(board.outline).unwrap(),
                vec![GROUND.into(), "VDD".into()],
                &[],
                0,
            )
        };
        let covered: Vec<(usize, PadRef)> = (0..4).map(|i| (i % 2, (0, i))).collect();
        let score = |order: &[(usize, PadRef, bool)]| {
            let mut r = fresh();
            let zones = [r.main_zone(0), r.main_zone(1)];
            let lens: Vec<i64> = order
                .iter()
                .map(|&(n, p, deep)| match r.fan_one(n, p, deep, &zones[n]) {
                    Some((path, len)) => {
                        r.commit(n, &path);
                        len
                    }
                    None => i64::MAX / 4,
                })
                .collect();
            (
                lens.iter().copied().max().unwrap(),
                lens.iter().sum::<i64>(),
            )
        };
        let cov = &covered;
        let best = orders(4)
            .into_iter()
            .flat_map(|perm| {
                (0..16u32).map(move |mask| {
                    perm.iter()
                        .enumerate()
                        .map(|(j, &ix)| (cov[ix].0, cov[ix].1, mask >> j & 1 == 1))
                        .collect::<Vec<_>>()
                })
            })
            .map(|o| score(&o))
            .min()
            .unwrap();
        let chosen = fresh().assign(&covered);
        assert_eq!(score(&chosen), best, "{chosen:?}");
    }

    // ---- `AET-WO-4415c` (c1): a declared neck, as KiCad judges it ----

    /// `/A` in class `RF`, 0.5 mm, necked to 0.2 mm at `U1`: U1 at (5, 5)
    /// with a 2 mm courtyard and its pad 1 on `/A`; `copper` added.
    fn necked_board(copper: &str, max_length_nm: i64) -> (Tree, crate::stack::Stack) {
        let mut stack = crate::stack::reference();
        stack.classes.push(crate::stack::Class {
            name: "RF".into(),
            rule: crate::stack::Rule {
                width_nm: 500_000,
                via_nm: VIA_NM,
                drill_nm: DRILL_NM,
            },
            via_declared: false,
            nets: vec!["/A".into()],
            neck: Some(crate::stack::Neck {
                width_nm: 200_000,
                max_length_nm,
                parts: vec!["U1".into()],
            }),
        });
        let tree = strict::board(&format!(
            "(kicad_pcb (layers (0 \"F.Cu\" signal) (2 \"B.Cu\" signal) (25 \"Edge.Cuts\" user) (31 \"F.CrtYd\" user)) (gr_rect (start 0 0) (end 10 10) (layer \"Edge.Cuts\")) (footprint \"x\" (at 5 5) (property \"Reference\" \"U1\") (pad \"1\" smd rect (at 0 0) (size 0.4 0.4) (layers \"F.Cu\") (net \"/A\")) (fp_rect (start -1 -1) (end 1 1) (layer \"F.CrtYd\"))) {copper})"
        ))
        .unwrap();
        (tree, stack)
    }

    fn track_at(x0: &str, x1: &str, w: &str) -> String {
        format!("(segment (start {x0} 5) (end {x1} 5) (width {w}) (layer \"F.Cu\") (net \"/A\"))")
    }

    #[test]
    fn a_track_meets_a_courtyard_by_its_copper_at_its_own_width() {
        let yard = [
            ((4 * MM, 4 * MM), (6 * MM, 4 * MM)),
            ((6 * MM, 4 * MM), (6 * MM, 6 * MM)),
            ((6 * MM, 6 * MM), (4 * MM, 6 * MM)),
            ((4 * MM, 6 * MM), (4 * MM, 4 * MM)),
        ];
        let y = 5 * MM;
        assert!(
            track_meets(&yard, (5 * MM, y), (8 * MM, y), 100_000),
            "from inside"
        );
        assert!(
            track_meets(&yard, (6_200_000, y), (9 * MM, y), 250_000),
            "its half-width reaches in"
        );
        assert!(
            !track_meets(&yard, (6_200_000, y), (9 * MM, y), 100_000),
            "narrower, it does not"
        );
        assert!(
            track_meets(&yard, (5 * MM, 2 * MM), (5 * MM, 8 * MM), 0),
            "crossing"
        );
        assert!(
            !track_meets(&yard, (7 * MM, 2 * MM), (7 * MM, 8 * MM), 250_000),
            "clear"
        );
    }

    #[test]
    fn a_neck_is_read_where_kicad_judges_it_and_nowhere_else() {
        let read_at = |copper: &str| {
            let (t, st) = necked_board(copper, 5 * MM);
            read(&t, &st)
        };
        // from the pad out of the courtyard, at the neck: read at its width
        let (_, r) = read_at(&track_at("5", "8", "0.2")).unwrap();
        assert_eq!(r.segments[0].width_nm, 200_000);
        // the same track at the class's width meets the courtyard: refused
        let e = read_at(&track_at("5", "8", "0.5")).unwrap_err();
        assert!(
            e.contains("`U1`'s courtyard") && e.contains("200000"),
            "{e}"
        );
        // clear of the courtyard at the class's width: read; necked there: refused
        assert!(read_at(&track_at("6.3", "9", "0.5")).is_ok());
        assert!(read_at(&track_at("6.3", "9", "0.2")).is_err());
        // where its class width reaches in and its neck does not, no width is right
        assert!(read_at(&track_at("6.2", "9", "0.5")).is_err());
        assert!(read_at(&track_at("6.2", "9", "0.2")).is_err());
    }

    #[test]
    fn extract_reads_a_too_long_neck_as_its_own_refusal() {
        let (_, mut st) = necked_board("", MM);
        st.classes[0].neck.as_mut().unwrap().max_length_nm = MM;
        let text = format!(
            "(kicad_pcb (version 20260206) (general (thickness 1.6)) (layers (0 \"F.Cu\" signal) (2 \"B.Cu\" signal) (25 \"Edge.Cuts\" user) (31 \"F.CrtYd\" user)) (gr_rect (start 0 0) (end 10 10) (layer \"Edge.Cuts\")) (footprint \"x\" (at 5 5) (property \"Reference\" \"U1\") (pad \"1\" smd rect (at 0 0) (size 0.4 0.4) (layers \"F.Cu\") (net \"/A\")) (pad \"2\" smd rect (at 3 0) (size 0.4 0.4) (layers \"F.Cu\") (net \"/A\")) (fp_rect (start -1 -1) (end 1 1) (layer \"F.CrtYd\"))) {})",
            track_at("5", "8", "0.2")
        );
        let Err(e) = crate::extract::read(&text, &st) else {
            panic!("a 3 mm neck against 1 mm read");
        };
        assert_eq!(
            (e.kind, e.id.as_deref()),
            ("NeckTooLong", Some("RF")),
            "{}",
            e.message
        );
    }

    #[test]
    fn a_neck_longer_than_declared_or_at_a_part_off_its_class_is_refused_by_name() {
        let judged = |max: i64, part: &str| {
            let (t, mut st) = necked_board(&track_at("5", "8", "0.2"), max);
            st.classes[0].neck.as_mut().unwrap().parts = vec![part.into()];
            let (b, r) = read(&t, &st).unwrap_or_else(|_| {
                // a part off the list reads its track at the class's width
                read(&necked_board(&track_at("5", "8", "0.5"), max).0, &st).unwrap()
            });
            necks(&b, &r)
        };
        assert!(judged(3 * MM, "U1").is_ok(), "3 mm necked, 3 mm allowed");
        let (kind, class, e) = judged(3 * MM - 1, "U1").unwrap_err();
        assert_eq!((kind, class.as_str()), ("NeckTooLong", "RF"), "{e}");
        let (kind, _, e) = judged(3 * MM, "U9").unwrap_err();
        assert_eq!(kind, "NeckPartOffClass", "{e}");
    }

    // ---- `AET-WO-4415c` c2: the router draws a declared neck ----

    /// A rectangle's outline as edges.
    fn outline_of(r: Rect) -> Vec<Edge> {
        let c = [(r.x0, r.y0), (r.x1, r.y0), (r.x1, r.y1), (r.x0, r.y1)];
        (0..4).map(|i| (c[i], c[(i + 1) % 4])).collect()
    }

    /// `/A` in class `RF` at 1 mm, necked to 0.2 mm at `listed`: U1's middle
    /// pad of three, 1.475 x 0.4 mm at 0.65 mm as a TSSOP's, where no 1 mm
    /// track ends, and J1's 1.5 mm pad 6 mm off.
    fn neck_board(listed: &[&str], max_length_nm: i64) -> Board {
        let (c, y) = (10 * MM, 10 * MM);
        let row = |n: &str, net: &str, dy: i64| {
            pad(
                n,
                Some(net),
                rect(c - 737_500, y + dy - 200_000, c + 737_500, y + dy + 200_000),
            )
        };
        let part = |reference: &str, pads: Vec<Pad>, courtyard: Vec<Edge>| Part {
            reference: reference.into(),
            rotation: 0,
            pads,
            courtyard,
            keepouts: Vec::new(),
            inner_keepouts: Vec::new(),
        };
        let mut stack = crate::stack::reference();
        stack.classes.push(crate::stack::Class {
            name: "RF".into(),
            rule: crate::stack::Rule {
                width_nm: MM,
                via_nm: VIA_NM,
                drill_nm: DRILL_NM,
            },
            via_declared: false,
            nets: vec!["/A".into()],
            neck: Some(crate::stack::Neck {
                width_nm: 200_000,
                max_length_nm,
                parts: listed.iter().map(|&p| p.to_owned()).collect(),
            }),
        });
        Board {
            outline: rect(0, 0, 20 * MM, 20 * MM),
            parts: vec![
                part(
                    "U1",
                    vec![
                        row("1", "/B", -650_000),
                        row("2", "/A", 0),
                        row("3", "/C", 650_000),
                    ],
                    outline_of(rect(c - 987_500, y - 1_100_000, c + 987_500, y + 1_100_000)),
                ),
                part(
                    "J1",
                    vec![pad(
                        "1",
                        Some("/A"),
                        rect(
                            16 * MM - 750_000,
                            y - 750_000,
                            16 * MM + 750_000,
                            y + 750_000,
                        ),
                    )],
                    Vec::new(),
                ),
            ],
            stack,
        }
    }

    #[test]
    fn the_router_necks_at_a_listed_courtyard_and_lays_the_class_clear_of_it() {
        let board = neck_board(&["U1"], 2 * MM);
        let routed = route(&board).unwrap();
        let yard = &board.parts[0].courtyard;
        let a: Vec<&Segment> = routed.segments.iter().filter(|s| s.net == "/A").collect();
        // one neck: straight out of U1 pad 2's centre, at its width
        let necked: Vec<&&Segment> = a.iter().filter(|s| s.width_nm == 200_000).collect();
        assert_eq!(necked.len(), 1, "{a:?}");
        assert_eq!(necked[0].start, (10 * MM, 10 * MM), "{a:?}");
        // every track at the width KiCad's rule and the reader judge it by
        for s in &a {
            assert!(s.width_nm == 200_000 || s.width_nm == MM, "{s:?}");
            assert_eq!(
                s.width_nm == 200_000,
                track_meets(yard, s.start, s.end, s.width_nm / 2),
                "{s:?}"
            );
        }
        necks(&board, &routed).unwrap();
        // J1 listed too, with a courtyard: its wide pad, which the class's
        // width could end at, necks as well
        let mut both = neck_board(&["U1", "J1"], 3 * MM);
        both.parts[1].courtyard = outline_of(both.parts[1].pads[0].rect.grow(250_000));
        let routed = route(&both).unwrap();
        let a: Vec<&Segment> = routed.segments.iter().filter(|s| s.net == "/A").collect();
        let centres: Vec<(i64, i64)> = both
            .parts
            .iter()
            .map(|p| p.pads[p.pads.len() / 2].rect.centre())
            .collect();
        let mut starts: Vec<(i64, i64)> = a
            .iter()
            .filter(|s| s.width_nm == 200_000)
            .map(|s| s.start)
            .collect();
        starts.sort();
        assert_eq!(starts, centres, "{a:?}");
        for s in &a {
            let meets = both
                .parts
                .iter()
                .any(|p| track_meets(&p.courtyard, s.start, s.end, s.width_nm / 2));
            assert_eq!(s.width_nm == 200_000, meets, "{s:?}");
        }
        necks(&both, &routed).unwrap();
        // with no neck the class ends no track at the pad
        let mut bare = board.clone();
        bare.stack.classes[0].neck = None;
        let e = route(&bare).unwrap_err();
        assert!(e.why.contains("no node clear"), "{e:?}");
    }

    #[test]
    fn a_neck_the_board_needs_and_does_not_declare_or_longer_than_declared_is_refused_by_name() {
        let e = route(&neck_board(&["J1"], 2 * MM)).unwrap_err();
        assert_eq!(
            e.neck.as_deref(),
            Some(&("NeckUndeclared", "RF".into())),
            "{e:?}"
        );
        assert!(e.why.contains("`U1` pad 2"), "{}", e.why);
        let e = route(&neck_board(&["U1"], MM)).unwrap_err();
        assert_eq!(
            e.neck.as_deref(),
            Some(&("NeckTooLong", "RF".into())),
            "{e:?}"
        );
        // a pad 0.1 mm off U1's courtyard, where a track of the class's width
        // ending in it would meet the courtyard: refused by its own name
        let mut near = neck_board(&["U1"], 2 * MM);
        near.parts.push(Part {
            reference: "C1".into(),
            rotation: 0,
            pads: vec![pad(
                "1",
                Some("/A"),
                rect(9_750_000, 11_200_000, 10_250_000, 11_600_000),
            )],
            courtyard: Vec::new(),
            keepouts: Vec::new(),
            inner_keepouts: Vec::new(),
        });
        let e = route(&near).unwrap_err();
        assert_eq!(
            e.neck.as_deref(),
            Some(&("NeckUndeclared", "RF".into())),
            "{e:?}"
        );
        assert!(e.why.contains("`C1` pad 1"), "{}", e.why);
        // a listed part with no courtyard cannot neck: refused before routing
        let mut board = neck_board(&["U1"], 2 * MM);
        board.parts[0].courtyard.clear();
        let (kind, class, e) = necks(&board, &Routed::default()).unwrap_err();
        assert_eq!((kind, class.as_str()), ("NeckPartNoCourtyard", "RF"), "{e}");
    }

    /// A grid edge between two nodes neither of which is in the yard keeps a
    /// track of the class's width clear of the courtyard, exactly: about a
    /// diamond whose corner sits between two nodes, 1 um nearer than the
    /// half-width to their edge's middle.
    #[test]
    fn a_track_between_two_nodes_clear_of_the_yard_never_meets_the_courtyard() {
        let half = 500_000;
        let (vx, vy) = (10 * MM - half + 1_000, 10 * MM + PITCH_NM / 2);
        let d = 2 * MM;
        let yard: Vec<Edge> = {
            let c = [
                (vx, vy),
                (vx - d, vy - d),
                (vx - 2 * d, vy),
                (vx - d, vy + d),
            ];
            (0..4).map(|i| (c[i], c[(i + 1) % 4])).collect()
        };
        let mut judged = 0;
        for i in 0..80 {
            for j in 0..80 {
                let a = (4 * MM + i * PITCH_NM, 5 * MM + j * PITCH_NM);
                for b in [(a.0 + PITCH_NM, a.1), (a.0, a.1 + PITCH_NM)] {
                    if !in_yard(&yard, a, a, half) && !in_yard(&yard, b, b, half) {
                        judged += 1;
                        assert!(!track_meets(&yard, a, b, half), "{a:?} {b:?}");
                    }
                }
            }
        }
        assert!(judged > 1000, "{judged}");
    }
}
