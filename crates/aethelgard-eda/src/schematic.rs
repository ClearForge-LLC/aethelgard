//! `Specification` + `SolvedTopology` → `.kicad_sch` and bill of materials.
//!
//! How each pin is connected follows ERC's pin-type rules, as `AET-WO-1300`
//! S2 measured them on KiCad 10.0.7:
//! - every unused pin gets a no-connect;
//! - every rail gets a `PWR_FLAG`;
//! - each `power_out` pin (the MCU's VCAPs) gets its own net and capacitor;
//! - an input, a passive or a power-in pin may sit on a flagged rail;
//! - a bidirectional pin that must be strapped to a rail goes through a
//!   resistor (`pin_to_pin` warns otherwise).
//!
//! Every symbol sits at rotation 0. A connected pin gets a 2.54 mm wire stub,
//! outward from the body, ending in a local label or a power symbol; stacked
//! pins (one point, several numbers) are connected once. Every UUID is a
//! sha256 of a content path. Every collection is walked in key order, so the
//! text is a function of the two inputs and the vendored library alone
//! (`INV-01`).

use std::collections::{BTreeMap, BTreeSet};

use aethelgard_ir::{PinTable, SolvedTopology, Specification};
use sha2::{Digest, Sha256};

use crate::library::{self, LibraryError};
use crate::sexpr::{self, Sx, mm};

// The power tree's drawing, a child of this module beside it in `src/`
// (`strict_fence` gives every file of `src/` a role).
#[path = "schematic_hse.rs"]
mod hse;
// The device arms, one table and one interpreter (`AET-WO-1319`).
#[path = "schematic_arms.rs"]
mod arms;
#[path = "schematic_power.rs"]
mod power;
#[path = "schematic_radio.rs"]
mod radio;
#[path = "schematic_support.rs"]
mod support;
use aethelgard_ir::power::BATTERY_NET;

/// KiCad 10's own schematic format version (ruled D7 on PR #40).
pub const VERSION: &str = "20260306";

const GRID: i64 = 1_270_000;
const STUB: i64 = 2 * GRID;
pub(crate) use aethelgard_ir::GND;
const RAIL_SYMBOL: &str = "power:+3V3";
const GND_SYMBOL: &str = "power:GND";
const FLAG_SYMBOL: &str = "power:PWR_FLAG";
pub(crate) const R: &str = "Device:R";
pub(crate) const C: &str = "Device:C";
const R_FOOTPRINT: &str = "Resistor_SMD:R_0402_1005Metric";
const C_FOOTPRINT: &str = "Capacitor_SMD:C_0402_1005Metric";
/// A test point (`AET-WO-1312`): KiCad's own symbol and a 1.0 mm pad, both
/// vendored. The pad is bare copper, so nothing is bought or placed for it.
pub(crate) const TEST_POINT: &str = "Connector:TestPoint";
const TEST_POINT_FOOTPRINT: &str = "TestPoint:TestPoint_Pad_D1.0mm";
/// The reset push-button (`AET-WO-1312`): KiCad's `SW_Push` symbol on C&K's
/// PTS810 footprint, both vendored. The part is C&K PTS810 SJM 250 SMTR LFS
/// (the footprint's own datasheet link, ckswitches.com pts810.pdf; listed
/// "Active" by digikey.sg, read by `AET-WO-3400`, FEEDBACK T8).
pub(crate) const SWITCH: &str = "Switch:SW_Push";
/// `AET-WO-1325`: a declared mounting hole's symbol, KiCad's plated hole
/// with its one pin, which carries no net (a no-connect).
pub(crate) const MOUNTING_HOLE: &str = "Mechanical:MountingHole_Pad";
const SWITCH_FOOTPRINT: &str = "Button_Switch_SMD:SW_SPST_PTS810";
const SWITCH_VALUE: &str = "PTS810 SJM 250 SMTR LFS";

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EmitError {
    #[error(transparent)]
    Library(#[from] LibraryError),
    /// The specification fails [`Specification::validate`] (`AET-WO-1208`
    /// F3): the emitter draws only what `validate` passes, whoever calls it.
    #[error(transparent)]
    InvalidSpecification(aethelgard_ir::IrValidationError),
    /// `AET-WO-5105`: an MCU part the emitter does not model.
    #[error(transparent)]
    PartNotModelled(aethelgard_ir::family::NotModelled),
    #[error("`{reference}` is a `{part}`, which has no vendored model; known: {known}")]
    UnknownPart {
        reference: String,
        part: String,
        known: &'static str,
    },
    #[error("`{reference}` ({part}) cannot answer at address {address}; it can at {allowed}")]
    UnsupportedAddress {
        reference: String,
        part: String,
        address: u8,
        allowed: String,
    },
    #[error("the solved topology has no pin for net `{0}`")]
    UnsolvedNet(String),
    #[error("net `{net}` is solved to pin `{pin}`, which the MCU's symbol does not have")]
    UnknownPin { net: String, pin: String },
    #[error("`{0}` names a net, rail or reference the emitter uses for itself; rename it")]
    ReservedName(String),
    #[error("`{0}` is used twice as a reference")]
    DuplicateReference(String),
    #[error("`{reference}` of the power tree cannot be drawn: {why}")]
    PowerNotDrawable { reference: String, why: String },
    /// `left`: the nets the router had not laid when it gave up
    /// (`AET-WO-4431`, report-only), the placement search's nearest miss.
    #[error("the router cannot complete net `{net}`: {why}")]
    Unroutable {
        net: String,
        why: String,
        left: Vec<String>,
    },
    #[error("the router cannot complete the board: {0}")]
    BoardUnroutable(String),
    /// `AET-WO-1323` D1: a routing that did more work than
    /// [`crate::route::WORK`] allows, refused by name, never left to run.
    #[error("the router gave up on net `{net}`: {why}")]
    RouterWorkExceeded {
        net: String,
        why: String,
        left: Vec<String>,
    },
    /// `AET-WO-1310` D1: a run of adjacent connected pads with no lane to the
    /// grid. Never left to chance.
    #[error("`{reference}` pads {} have no escape: no lane on which this run of adjacent connected pads reaches the grid at its width and clearance", pads.join(", "))]
    PadEscapeExhausted {
        reference: String,
        pads: Vec<String>,
    },
    /// `AET-WO-1313`: the declared outline bound cannot hold the parts at
    /// all, judged before any placement: one part's keep-out box, or the sum
    /// of every keep-out box, against the bound less its margins.
    #[error("board.max_outline_um is {} x {} mm; {why}", um(i64::from(*width_um)), um(i64::from(*height_um)))]
    OutlineTooSmall {
        width_um: u32,
        height_um: u32,
        /// The part that does not fit, or `None` when the sum does not.
        reference: Option<String>,
        why: String,
    },
    /// `AET-WO-1313`: the placer packed the parts but its outline exceeds
    /// the declared bound; nothing is written. The outline reached and the
    /// shortfall are in micrometres.
    #[error("board.max_outline_um is {} x {} mm; the placer's best outline is {} x {} mm, over by {} x {} mm", um(i64::from(*width_um)), um(i64::from(*height_um)), um(*reached_um_w), um(*reached_um_h), um(*over_um_w), um(*over_um_h))]
    OutlineUnreachable {
        width_um: u32,
        height_um: u32,
        reached_um_w: i64,
        reached_um_h: i64,
        over_um_w: i64,
        over_um_h: i64,
    },
    /// `AET-WO-1313d`: compaction under a bound stopped because its
    /// termination argument failed at run time: a move did not lower the
    /// moving group's potential, or the moves passed the bound the argument
    /// gives. `reference` is the group's IC; the potential is in nanometres.
    /// Nothing is written.
    #[error("compaction refused at `{reference}`, move {moves} of a bound of {bound}: {why}; its potential is |dy| {} mm, |dx| {} mm", um(*dy_nm / 1000), um(*dx_nm / 1000))]
    CompactionUnbounded {
        reference: String,
        dy_nm: i64,
        dx_nm: i64,
        moves: u64,
        bound: u64,
        why: &'static str,
    },
    /// `AET-WO-4400d`: no right-angle turn of the footprint on F.Cu puts the
    /// part's cited axes where the specification declares them.
    #[error("`{reference}` declares X toward {x} and Z toward {z}; {why}")]
    ImuRotationUnplaceable {
        reference: String,
        x: &'static str,
        z: &'static str,
        why: String,
    },
    /// `AET-WO-1314`: the specification declares the fabricator's
    /// tolerances, and lacks one the via ring rule needs (`RUL-14`).
    #[error(
        "`{0}` is undeclared, and the via ring rule needs it wherever `board.stackup.fab_tolerances` is declared; it is never defaulted"
    )]
    FabToleranceUndeclared(&'static str),
    /// `AET-WO-1314` D2: a class declares a via smaller than the pad that
    /// keeps the declared ring at the worst declared hole size and position.
    #[error("class `{class}` declares a {} mm via pad; the declared ring needs {} mm at the worst declared hole size and position", crate::sexpr::mm(*via_nm), crate::sexpr::mm(*pad_nm))]
    ViaRingUnheld {
        class: String,
        via_nm: i64,
        pad_nm: i64,
    },
    /// `AET-WO-1314` D3: no rung of the ladder routes the board with every
    /// capacitance-bounded net within its bound. Each net over its bound, at
    /// the rung that came nearest, with its figure and bound in fF.
    #[error("no rung of the capacitance ladder routes every bounded net within its bound; nearest: {}", over.iter().map(|(n, c, m)| format!("`{n}` {c} fF over {m} fF")).collect::<Vec<_>>().join(", "))]
    CapacitanceOverBound { over: Vec<(String, u64, u64)> },
    /// `AET-WO-4411` (b), ruled 2026-11-26T00:22Z: no step of the pour
    /// ladder routes a rung that holds every capacitance bound with each
    /// buck's joined copper at its screen's need on every joined layer. The
    /// nearest rung's shortfalls: (buck, layer, area, need), mm².
    #[error("no step of the pour ladder keeps every buck's copper at its junction screen's need; nearest: {}", short.iter().map(|(b, l, a, n)| format!("{b} on {l} {a} mm2 under {n} mm2")).collect::<Vec<_>>().join(", "))]
    BuckPourShort { short: Vec<BuckCopper> },
    /// `AET-WO-1314`: `extract`'s own reader or bound, which the ladder
    /// consults, refused the ladder's own board by name; its kind and path
    /// are `extract`'s.
    #[error("the capacitance ladder cannot judge the board: {}", .0.message)]
    LadderRefused(crate::extract::Refused),
    /// `AET-WO-4430` (2): the writer's own read-back of the board it wrote
    /// (to find its stitches, or to judge its fan-out cap) refused it by
    /// name; its kind and path are `extract`'s. The ladder refuses by it,
    /// never counting the rung as one that did not route.
    #[error("the emitted board does not read back: {}", .0.message)]
    ReadBack(crate::extract::Refused),
    /// `AET-WO-4415b`: a declared `fanout_max_um` the routed board does not
    /// meet (`FanoutUnmet`, judged as `extract`'s gate judges it), or whose
    /// covered pins the gate's own terminals refuse; its kind and id are the
    /// gate's.
    #[error("{}", .0.message)]
    Fanout(crate::extract::Refused),
    /// `AET-WO-4415c`: a declared neck the emit cannot draw, by its kind
    /// ([`crate::route::necks`]; `NeckUndeclared` from the router).
    #[error("{message}")]
    Neck {
        kind: &'static str,
        id: String,
        message: String,
    },
    /// `AET-WO-4240c` Q4 (a): an external clock's net has no declared other
    /// end until a connector pin or test point can carry it.
    #[error(
        "mcu.hse is an external clock: no declared connector pin or test point can carry it to PH0 (OSC_IN), so its net would end nowhere; emit refuses it until one can (AET-WO-4240c Q4)"
    )]
    HseSourceNotDrawn,
    /// `AET-WO-4240c` A2: no C0G 0402 row with a stated tolerance is rated
    /// a declared load capacitor's value.
    #[error(
        "mcu.hse.crystal.load_caps_femtofarads names {femtofarads} fF, and no C0G 0402 capacitor row of the power parts table with a stated tolerance is rated that value"
    )]
    LoadCapacitorNoPart { femtofarads: u64 },
    /// `AET-WO-1211a`: a pin device whose part has no arm here
    /// (`AET-WO-1211d` draws the DRV8876PWPR and the DRV8833PWPR).
    #[error(
        "`{reference}` ({part}) is a pin device; the emitter draws nothing for it (AET-WO-1211a)"
    )]
    PinDeviceNotDrawn { reference: String, part: String },
    /// `AET-WO-4415` h1 (F34): the input's hot-plug bulk, whose minus is on
    /// the input's ground, anchored to a battery-fed regulator's ground pin
    /// on the other ground would straddle the tie; refused when no
    /// battery-fed regulator returns on the input's ground.
    #[error(
        "power.input `{input}`'s hot-plug bulk returns on `{ground}`, and no regulator fed from the battery returns on it: anchored to {regulator}'s ground pin, on the other ground, its loop would cross the tie (AET-WO-4415 h1)"
    )]
    GroundSplitHotPlugAcross {
        input: String,
        ground: String,
        regulator: String,
    },
    /// `AET-WO-4415` h1 (F34): a power ground's region the split refuses
    /// ([`crate::stack::Stack::split_ground`]), why named. Its other causes
    /// (the net already a plane, a second split, no `GND` plane) are
    /// `validate`'s first (`GroundSplitPlaneNet`, `GroundSplitTwoLayers`).
    #[error("power.ground_split `{net}`: {why}")]
    GroundSplitRegionRefused { net: String, why: String },
    /// `AET-WO-1211d`: a pin device whose declaration leaves a pin the arm
    /// cannot draw without inventing a connection.
    #[error("`{reference}` ({part}) cannot be drawn: {why}")]
    PinDeviceNotDrawable {
        reference: String,
        part: String,
        why: String,
    },
    /// `AET-WO-1211d` (ruled S1): a passive the datasheet requires and
    /// gives no value for. Nothing invents one.
    #[error(
        "`{reference}` ({part}) needs {passive}, whose value no held datasheet states ({cite}); nothing invents one"
    )]
    PassiveValueUnstated {
        reference: String,
        part: String,
        passive: String,
        cite: String,
    },
    /// `AET-WO-1211d`: a bridge output whose net no declared connector pin
    /// carries, so the motor it drives has nowhere to connect.
    #[error(
        "`{reference}`'s bridge output `{pin}` is on net `{net}`, which no declared connector pin carries"
    )]
    BridgeOutputNotOnConnector {
        reference: String,
        pin: String,
        net: String,
    },
    /// `AET-WO-1325`: a fixed part (a mounting hole included) that does not
    /// hold as declared, before anything is placed: its courtyard off the
    /// outline (`FixedPartOffBoard`), on a mounting hole's keep-out
    /// (`FixedPartOnHole`) or a keep-out rectangle (`FixedPartOnKeepOut`),
    /// or its keep-out box on another fixed part's (`FixedPartsOverlap`).
    #[error("`{reference}`, fixed, {why}")]
    FixedPartRefused {
        kind: &'static str,
        reference: String,
        why: String,
    },
    /// `AET-WO-1325`: the placer found no place inside the declared
    /// envelope for a part, or the connectors' row does not fit an edge.
    #[error("the envelope cannot be laid out: {why}")]
    EnvelopeUnreachable {
        reference: Option<String>,
        why: String,
    },
    /// `AET-WO-1325`: an envelope with a layout this engine does not draw
    /// inside one (a radio module, a power ground's strip).
    #[error("an envelope with {what} is not laid out by this engine")]
    EnvelopeUnsupported { what: String },
    #[error("{0}")]
    Internal(String),
    /// `AET-WO-4431` (`RUL-24` (2)): no layout the placement search tried
    /// routes, or a refusal ended the search after one ([`End`]). That
    /// refusal, else the nearest miss's, by its kind and path, with what was
    /// searched: the layouts tried, the budget, and the nearest.
    #[error("{}; {search}", .search.refusal())]
    Searched { search: Search },
}

/// `AET-WO-4431`, ruled 2026-12-29T02:45Z: the default placement budget,
/// in distinct layouts routed, where `board.placement_budget` is absent.
pub const PLACEMENT_BUDGET: u32 = 4;

/// What the placement search did (`AET-WO-4431`): each distinct layout it
/// routed that did not route, in order, against its budget.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Search {
    /// The budget, in distinct layouts routed.
    pub budget: u32,
    /// Whether the board declares an outline bound: without one the placer
    /// has one layout (the seed reaches no rank), and the search tries no
    /// other.
    pub bounded: bool,
    /// Every seed below this was placed (the first layout's own reseeds
    /// included): a seed that missed the outline, or laid out a layout
    /// already routed, was not routed.
    pub seeds: u64,
    pub layouts: Vec<Tried>,
    /// What ended the search before its budget and its ceiling, if
    /// anything did.
    pub end: Option<End>,
}

/// What ended a placement search after a layout that did not route
/// (`AET-WO-4431`, ruled 2026-12-29T06:4xZ).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    /// A later layout was refused by a kind the search does not answer
    /// with another layout (a board routed and judged, refused before
    /// routing by its design, or refused emitting after it routed): that
    /// refusal is the search's.
    Refused { seed: u64, refusal: Box<EmitError> },
    /// A later seed's placement was refused other than by missing the
    /// outline: it is named, and the nearest miss stays the refusal.
    Unplaced { seed: u64, refusal: Box<EmitError> },
}

/// One layout the search tried, which did not route: its routing, or its
/// board before routing, was refused by a kind [`unrouted`] names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tried {
    /// The seed of the canonical rank it was placed at.
    pub seed: u64,
    /// The nets left unrouted where the router gave up, at its rung that
    /// left fewest (over every rung and pour step of a laddered board);
    /// empty when its refusal names none.
    pub left: Vec<String>,
    /// Its refusal: the ladder's, of the first rung that did not route, for
    /// a laddered board, which need not be the rung `left` is from.
    pub refusal: Box<EmitError>,
}

impl Search {
    /// The layout nearest to routing: the one that left fewest nets
    /// unrouted, the earlier on a tie; with none naming any, the first.
    fn nearest(&self) -> usize {
        (0..self.layouts.len())
            .filter(|&i| !self.layouts[i].left.is_empty())
            .min_by_key(|&i| (self.layouts[i].left.len(), i))
            .unwrap_or(0)
    }

    /// The search's refusal, by kind and path: a later layout's that ended
    /// it ([`End::Refused`]), else the nearest miss's own. A search refuses
    /// only after a layout, so there is one.
    pub fn refusal(&self) -> &EmitError {
        match &self.end {
            Some(End::Refused { refusal, .. }) => refusal,
            _ => &self.layouts[self.nearest()].refusal,
        }
    }
}

impl std::fmt::Display for Search {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let n = self.layouts.len();
        if !self.bounded {
            return write!(
                f,
                "the placement search tried {n} layout, which did not route or was refused before routing: without a declared outline bound the placer has one layout"
            );
        }
        write!(
            f,
            "the placement search tried {n} distinct layout(s), which did not route or were refused before routing, of a budget of {}, and placed seeds 0 to {}",
            self.budget,
            self.seeds.saturating_sub(1)
        )?;
        for (i, l) in self.layouts.iter().enumerate() {
            write!(f, "; layout {} (seed {}): ", i + 1, l.seed)?;
            if l.left.is_empty() {
                write!(f, "{}", l.refusal.kind())?;
            } else {
                write!(f, "{} net(s) left unrouted", l.left.len())?;
            }
        }
        match &self.end {
            Some(End::Refused { seed, refusal }) => write!(
                f,
                "; layout {} (seed {seed}) was refused ({}), which ends the search",
                n + 1,
                refusal.kind()
            )?,
            Some(End::Unplaced { seed, refusal }) => write!(
                f,
                "; seed {seed} was refused while placing ({}: {refusal}), which ends the search",
                refusal.kind()
            )?,
            None if self.layouts.len() < self.budget as usize => write!(
                f,
                "; no other distinct layout was left below seed {}",
                u64::from(self.budget) * crate::pcb::SEEDS_PER_LAYOUT
            )?,
            None => {}
        }
        // a nearest miss is named only by the nets a layout left
        let k = self.nearest();
        if let Some(l) = self.layouts.get(k).filter(|l| !l.left.is_empty()) {
            let among = if matches!(self.end, Some(End::Refused { .. })) {
                " among the layouts that did not route"
            } else {
                ""
            };
            write!(
                f,
                "; the nearest miss{among} is layout {} (seed {}), with {:?} left unrouted",
                k + 1,
                l.seed,
                l.left
            )?;
        }
        Ok(())
    }
}

/// Micrometres as millimetres with three decimals, for a message.
fn um(v: i64) -> String {
    format!("{}.{:03}", v.div_euclid(1000), v.rem_euclid(1000))
}

impl EmitError {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Library(_) => "LibraryCorrupt",
            Self::InvalidSpecification(e) => e.kind(),
            Self::PartNotModelled(_) => aethelgard_ir::family::NotModelled::KIND,
            Self::UnknownPart { .. } => "UnknownPart",
            Self::UnsupportedAddress { .. } => "UnsupportedAddress",
            Self::PowerNotDrawable { .. } => "PowerNotDrawable",
            Self::UnsolvedNet(_) => "UnsolvedNet",
            Self::UnknownPin { .. } => "UnknownPin",
            Self::ReservedName(_) => "ReservedName",
            Self::DuplicateReference(_) => "DuplicateReference",
            Self::Searched { search } => search.refusal().kind(),
            Self::Unroutable { .. } | Self::BoardUnroutable(_) => "Unroutable",
            Self::PadEscapeExhausted { .. } => "PadEscapeExhausted",
            Self::RouterWorkExceeded { .. } => "RouterWorkExceeded",
            Self::OutlineTooSmall { .. } => "OutlineTooSmall",
            Self::OutlineUnreachable { .. } => "OutlineUnreachable",
            Self::CompactionUnbounded { .. } => "CompactionUnbounded",
            Self::ImuRotationUnplaceable { .. } => "ImuRotationUnplaceable",
            Self::FabToleranceUndeclared(_) => "FabToleranceUndeclared",
            Self::ViaRingUnheld { .. } => "ViaRingUnheld",
            Self::CapacitanceOverBound { .. } => "CapacitanceOverBound",
            Self::BuckPourShort { .. } => "BuckPourShort",
            Self::LadderRefused(r) | Self::ReadBack(r) | Self::Fanout(r) => r.kind,
            Self::Neck { kind, .. } => kind,
            Self::HseSourceNotDrawn => "HseSourceNotDrawn",
            Self::LoadCapacitorNoPart { .. } => "LoadCapacitorNoPart",
            Self::PinDeviceNotDrawn { .. } => "PinDeviceNotDrawn",
            Self::GroundSplitHotPlugAcross { .. } => "GroundSplitHotPlugAcross",
            Self::GroundSplitRegionRefused { .. } => "GroundSplitRegionRefused",
            Self::PinDeviceNotDrawable { .. } => "PinDeviceNotDrawable",
            Self::PassiveValueUnstated { .. } => "PassiveValueUnstated",
            Self::BridgeOutputNotOnConnector { .. } => "BridgeOutputNotOnConnector",
            Self::FixedPartRefused { kind, .. } => kind,
            Self::EnvelopeUnreachable { .. } => "EnvelopeUnreachable",
            Self::EnvelopeUnsupported { .. } => "EnvelopeUnsupported",
            Self::Internal(_) => "EmitterError",
        }
    }

    pub fn id(&self) -> Option<&str> {
        match self {
            Self::InvalidSpecification(e) => e.id(),
            Self::PartNotModelled(e) => Some(&e.part),
            Self::UnknownPart { reference, .. }
            | Self::UnsupportedAddress { reference, .. }
            | Self::PowerNotDrawable { reference, .. }
            | Self::PadEscapeExhausted { reference, .. }
            | Self::CompactionUnbounded { reference, .. }
            | Self::ImuRotationUnplaceable { reference, .. }
            | Self::PinDeviceNotDrawn { reference, .. }
            | Self::PinDeviceNotDrawable { reference, .. }
            | Self::PassiveValueUnstated { reference, .. }
            | Self::BridgeOutputNotOnConnector { reference, .. } => Some(reference),
            Self::UnsolvedNet(id) | Self::ReservedName(id) | Self::DuplicateReference(id) => {
                Some(id)
            }
            Self::UnknownPin { net, .. }
            | Self::Unroutable { net, .. }
            | Self::RouterWorkExceeded { net, .. } => Some(net),
            Self::FabToleranceUndeclared(path) => Some(path),
            Self::ViaRingUnheld { class, .. } => Some(class),
            Self::CapacitanceOverBound { over } => over.first().map(|(n, _, _)| n.as_str()),
            Self::BuckPourShort { short } => short.first().map(|(b, _, _, _)| b.as_str()),
            Self::LadderRefused(r) | Self::ReadBack(r) | Self::Fanout(r) => r.id.as_deref(),
            Self::Neck { id, .. } => Some(id),
            Self::OutlineTooSmall { reference, .. } => reference.as_deref(),
            Self::HseSourceNotDrawn => Some("mcu.hse"),
            Self::GroundSplitHotPlugAcross { .. } | Self::GroundSplitRegionRefused { .. } => {
                Some("power.ground_split")
            }
            Self::LoadCapacitorNoPart { .. } => Some("mcu.hse.crystal.load_caps_femtofarads"),
            Self::FixedPartRefused { reference, .. } => Some(reference),
            Self::EnvelopeUnreachable { reference, .. } => reference.as_deref(),
            Self::EnvelopeUnsupported { .. } => Some("board.envelope"),
            Self::Searched { search } => search.refusal().id(),
            Self::Library(_)
            | Self::BoardUnroutable(_)
            | Self::OutlineUnreachable { .. }
            | Self::Internal(_) => None,
        }
    }
}

/// The connection `d`'s address strap takes (`AET-WO-1311` §1.5, `4200`
/// F12). The addresses are the parts table's (`parts.json`
/// `bus.i2c.addresses`, cited), in the order the row lists them; `targets`
/// are the strap's connections in that same order, the one layout fact the
/// emitter keeps. A row whose count of addresses is not the emitter's count
/// of straps is refused, never matched in part (`INV-06`).
fn strapped(d: &aethelgard_ir::I2cDevice, targets: &[Conn]) -> Result<Conn, EmitError> {
    let table = aethelgard_ir::parts::table().map_err(|e| EmitError::Internal(e.to_string()))?;
    let addresses = match table.get(&d.part).map(|p| &p.bus) {
        Some(aethelgard_ir::parts::Bus::I2c { addresses }) => addresses,
        _ => {
            return Err(EmitError::Internal(format!(
                "{} ({}): the parts table has no I2C row for it",
                d.reference, d.part
            )));
        }
    };
    if addresses.len() != targets.len() {
        return Err(EmitError::Internal(format!(
            "{}: the parts table lists {} addresses, and the emitter draws {} straps",
            d.part,
            addresses.len(),
            targets.len()
        )));
    }
    match addresses.iter().position(|a| *a == d.address) {
        Some(i) => Ok(targets[i].clone()),
        // belt-and-suspenders: `validate` refuses an address the row does
        // not list (`I2cAddressNotOffered`, step 14) before `emit` draws;
        // `Drawing::of` and `decoupling_picofarads` draw without it
        // (`AET-WO-1322`, `1208` F3). Reached directly by
        // `tests::a_strap_follows_the_parts_tables_addresses`.
        None => Err(EmitError::UnsupportedAddress {
            reference: d.reference.clone(),
            part: d.part.clone(),
            address: d.address,
            allowed: addresses
                .iter()
                .map(|a| format!("{a} ({a:#04X})"))
                .collect::<Vec<_>>()
                .join(", "),
        }),
    }
}

/// What `emit` produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Emission {
    pub schematic: String,
    pub bom: String,
    pub board: String,
    /// The capacitance ladder's choice, on a board that declares the
    /// fabricator's tolerances (`AET-WO-1314`); `None` on any other.
    pub ladder: Option<Ladder>,
    /// What the via ring rule changed that the specification did not
    /// declare (a thermal array's via raised).
    pub notes: Vec<String>,
}

/// The rung the capacitance ladder emitted, by its index in
/// [`crate::route::RUNGS`], and the bounded net nearest its bound there:
/// its figure and its bound, fF. It chose; it does not judge: `verify` runs
/// `extract` on the emitted board on its own (`RUL-20`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ladder {
    pub rung: usize,
    /// The bounded net nearest its bound at that rung: (net, figure, bound),
    /// fF; `None` on a board with no bounded line.
    pub smallest: Option<(String, u64, u64)>,
    /// The rungs that did not route, by index: named, not hidden behind
    /// the one that did.
    pub unrouted: Vec<usize>,
    /// `extract`'s own refusal of the board's lines, by kind and message,
    /// when it could not be judged: the board is then today's routing, and
    /// `extract` refuses it by the same name (`RUL-20`: the judge names it,
    /// the ladder only records why it did not choose).
    pub unjudged: Option<(&'static str, String)>,
    /// `AET-WO-4411` (b): on a board with a buck, the pour ladder's step it
    /// settled on and each buck's joined copper there, (buck, layer, area,
    /// need), mm²; `None` on a board with none, whose routing is today's.
    pub pour: Option<(usize, Vec<BuckCopper>)>,
}

/// The comment that records a laddered board's rung and pour step
/// (`AET-WO-4310` (4), ruled D6), in its title block, comment 1:
/// `aethelgard capacitance_ladder rung <r> pour_step <s>`, the step `none`
/// on a board with no buck.
pub const LADDER_RECORD: &str = "aethelgard capacitance_ladder";

/// [`LADDER_RECORD`]'s text for `l`.
pub fn ladder_record(l: &Ladder) -> String {
    let step = l
        .pour
        .as_ref()
        .map_or_else(|| "none".to_owned(), |(s, _)| s.to_string());
    format!("{LADDER_RECORD} rung {} pour_step {step}", l.rung)
}

/// The rung and the pour step a record states, `None` for a step of
/// `none`; `Err` names what is malformed.
pub fn parse_ladder_record(text: &str) -> Result<(usize, Option<usize>), String> {
    let bad = || format!("`{text}` is not `{LADDER_RECORD} rung <n> pour_step <n|none>`");
    let rest = text.strip_prefix(LADDER_RECORD).ok_or_else(bad)?;
    let words: Vec<&str> = rest.split(' ').collect();
    let ["", "rung", r, "pour_step", s] = words[..] else {
        return Err(bad());
    };
    let num = |w: &str| {
        (!w.is_empty()
            && w.bytes().all(|b| b.is_ascii_digit())
            && (w == "0" || !w.starts_with('0')))
        .then(|| w.parse::<usize>().ok())
        .flatten()
    };
    let rung = num(r)
        .filter(|r| *r < crate::route::RUNGS.len())
        .ok_or_else(bad)?;
    // the ladder's steps are 0 (today's routing) to `POUR_STEPS.len()`, step
    // k pricing at `POUR_STEPS[k - 1]` (`route::Rung::pour_step`): each is a
    // step a board may be recorded at (`AET-WO-4432`, the last was refused)
    let step = match s {
        "none" => None,
        n => Some(
            num(n)
                .filter(|n| *n <= crate::route::POUR_STEPS.len())
                .ok_or_else(bad)?,
        ),
    };
    Ok((rung, step))
}

/// `board` with its ladder's record in a title block after `(paper ...)`;
/// a board with no `(paper ...)` line is an engine error, never written
/// without its record.
fn with_ladder_record(board: &str, l: &Ladder) -> Result<String, EmitError> {
    let anchor = "\t(paper \"A4\")\n";
    let i = board.find(anchor).ok_or_else(|| {
        EmitError::Internal(
            "the board has no `(paper \"A4\")` line to record its ladder after".to_owned(),
        )
    })?;
    let at = i + anchor.len();
    Ok(format!(
        "{}\t(title_block\n\t\t(comment 1 \"{}\")\n\t)\n{}",
        &board[..at],
        ladder_record(l),
        &board[at..]
    ))
}

/// A symbol pin: library coordinates in nanometres, Y up.
#[derive(Clone, Debug)]
pub struct Pin {
    pub number: String,
    pub name: String,
    pub etype: String,
    pub at: (i64, i64),
    pub angle: i64,
}

/// The pins of unit 1 (and the common unit 0), body style 1.
pub fn pins(sym: &Sx) -> Result<Vec<Pin>, String> {
    let mut out = Vec::new();
    for sub in sym.children("symbol") {
        let sub_name = sub.arg(1).unwrap_or("");
        let mut parts = sub_name.rsplitn(3, '_');
        let body = parts.next().and_then(|b| b.parse::<u32>().ok());
        let unit = parts.next().and_then(|u| u.parse::<u32>().ok());
        let (Some(unit), Some(body)) = (unit, body) else {
            return Err(format!(
                "sub-symbol `{sub_name}` has no unit and body style"
            ));
        };
        if unit > 1 || body > 1 {
            continue;
        }
        for pin in sub.children("pin") {
            let at = pin.child("at").ok_or("a pin without `at`")?;
            let coord = |i| {
                at.arg(i)
                    .and_then(sexpr::nm)
                    .ok_or_else(|| format!("pin `at` {i} unreadable"))
            };
            let angle = at.arg(3).unwrap_or("0");
            out.push(Pin {
                number: pin
                    .child("number")
                    .and_then(|n| n.arg(1))
                    .ok_or("a pin without a number")?
                    .to_owned(),
                name: pin
                    .child("name")
                    .and_then(|n| n.arg(1))
                    .ok_or("a pin without a name")?
                    .to_owned(),
                etype: pin.arg(1).ok_or("a pin without a type")?.to_owned(),
                at: (coord(1)?, coord(2)?),
                angle: angle
                    .parse::<i64>()
                    .map_err(|_| format!("pin angle `{angle}`"))?,
            });
        }
    }
    Ok(out)
}

/// What one pin is connected to.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Conn {
    Net(String),
    /// A rail, by domain id, or `GND`.
    Rail(String),
    NoConnect,
}

/// One symbol on the sheet and footprint on the board: the board emitter
/// reads the same connections the sheet is drawn from.
#[derive(Clone, Debug)]
pub(crate) struct Part {
    pub(crate) lib_id: &'static str,
    pub(crate) reference: String,
    pub(crate) value: String,
    pub(crate) footprint: String,
    /// By pin number; pins absent here get a no-connect.
    pub(crate) conns: BTreeMap<String, Conn>,
    /// The BOM's note: a stand-in's, or a declared bulk's source.
    pub(crate) note: Option<String>,
    /// The IC this part belongs to, if any: one relation for a decoupling
    /// capacitor and for a part a datasheet asks to sit by an IC's pins.
    pub(crate) owner: Option<Owner>,
    /// A connector's declared off-board capacitance by pin number, with its
    /// source: what extraction adds to a line it carries (`AET-WO-4300f` D8).
    pub(crate) offboard: BTreeMap<String, (u64, String)>,
    /// An IMU's declared orientation with its part's cited axes
    /// (`AET-WO-4400d`): the placer turns its footprint so the two agree.
    pub(crate) seat: Option<Seat>,
    /// Drawn but not fitted (`AET-WO-4300j` D7: an `open` motor pull's
    /// link): the symbol carries `(dnp yes)`, the footprint KiCad's `dnp`
    /// attribute, the BOM's note `DNP`, and JLCPCB's files omit it.
    pub(crate) dnp: bool,
    /// The net whose IC pad the placer targets for a part that shares no
    /// net with an IC: a motor pull's resistor, which reaches its motor net
    /// only through its link (`AET-WO-4300j` D5). `None` for every other.
    pub(crate) beside: Option<String>,
}

/// What the placer turns an IMU's footprint by, and the DRC gate holds it
/// to: the board's forward edge, the declared orientation, and the part's
/// axes by its pins (`parts.json` `axes`, cited).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seat {
    pub forward: aethelgard_ir::orientation::Edge,
    pub orientation: aethelgard_ir::orientation::Orientation,
    pub x_toward_pins: Vec<String>,
    pub y_toward_pins: Vec<String>,
}

/// Each SPI device that declares an orientation, by reference, with its
/// seat (`AET-WO-4400d`). `validate` holds the forward edge declared and the
/// part's axes cited; their absence here is refused, never assumed.
pub fn seats(spec: &Specification) -> Result<Vec<(String, Seat)>, EmitError> {
    let mut out = Vec::new();
    for d in spec.declared_spi_devices() {
        let Some(orientation) = d.orientation else {
            continue;
        };
        let missing = |what: &str| {
            EmitError::Internal(format!("{}: {what}, which validate requires", d.reference))
        };
        let forward = spec
            .board
            .forward
            .ok_or_else(|| missing("no board.forward"))?;
        let table = aethelgard_ir::parts::table().map_err(EmitError::InvalidSpecification)?;
        let axes = table
            .get(&d.part)
            .and_then(|p| p.axes.as_ref())
            .ok_or_else(|| missing("no cited axes"))?;
        out.push((
            d.reference.clone(),
            Seat {
                forward,
                orientation,
                x_toward_pins: axes.x_toward_pins.clone(),
                y_toward_pins: axes.y_toward_pins.clone(),
            },
        ));
    }
    Ok(out)
}

/// The IC a part belongs to (`AET-WO-4300d2` reduction finding 9: one
/// relation, where there were two fields): the placer puts the part beside
/// it, by its pins when the part is anchored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Owner {
    pub(crate) ic: String,
    /// Where by the IC's pins it must sit (`AET-WO-4300d2` §1.3), which the
    /// placer targets and the DRC gate judges; `None` beside the IC by its
    /// shared net alone.
    pub(crate) anchor: Option<Anchor>,
    /// Whether it counts in its rail's decoupling, as a capacitor between the
    /// rail and `GND` drawn for this IC ([`decoupling_picofarads`]).
    pub(crate) decouples: bool,
}

/// Where an owned part must sit: each of its own pads with the IC pad it
/// must lie beside, and, for a power-tree part, the largest copper-edge gap
/// allowed with the rule that asks for it, which the loop gate judges
/// (`crate::loops`). The MCU's support parts carry none: the support gate
/// judges them from the MCU's row, not from here (`AET-WO-4300g`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Anchor {
    pub(crate) pads: Vec<(String, String)>,
    pub(crate) loop_rule: Option<(i64, &'static str)>,
    /// This part's place in its IC's draw sequence: the emitter's priority
    /// among the parts anchored to that IC, which the placer follows
    /// whatever the order of the parts list (`AET-WO-1313c` F1).
    pub(crate) seq: usize,
}

/// Each connector part's symbol and footprint, both vendored (`AET-WO-4300f`
/// D3, D4). The symbol carries a mounting pin, `MP`, which both of the
/// footprint's `MP` pads take.
pub(crate) fn connector_library(part: &str) -> Option<(&'static str, &'static str)> {
    Some(match part {
        "SM04B-GHS-TB" => (
            "Connector_Generic_MountingPin:Conn_01x04_MountingPin",
            "Connector_JST:JST_GH_SM04B-GHS-TB_1x04-1MP_P1.25mm_Horizontal",
        ),
        "SM06B-GHS-TB" => (
            "Connector_Generic_MountingPin:Conn_01x06_MountingPin",
            "Connector_JST:JST_GH_SM06B-GHS-TB_1x06-1MP_P1.25mm_Horizontal",
        ),
        "SM10B-GHS-TB" => (
            "Connector_Generic_MountingPin:Conn_01x10_MountingPin",
            "Connector_JST:JST_GH_SM10B-GHS-TB_1x10-1MP_P1.25mm_Horizontal",
        ),
        "SM06B-SRSS-TB" => (
            "Connector_Generic_MountingPin:Conn_01x06_MountingPin",
            "Connector_JST:JST_SH_SM06B-SRSS-TB_1x06-1MP_P1.00mm_Horizontal",
        ),
        _ => return None,
    })
}

/// Whether `spec`'s connectors declare any off-board capacitance, which the
/// extraction bound then adds ([`crate::extract::OFFBOARD`]). Here, so that
/// `eda`'s one reader of declared intent stays this module (`RUL-16`).
pub fn declares_offboard(spec: &Specification) -> bool {
    spec.declared_connectors()
        .iter()
        .any(|c| c.pins.iter().any(|p| p.offboard.is_some()))
}

/// Each device's declared pin capacitance (`AET-WO-4220b`, the `AET-WO-4220`
/// D10 ruling), by reference: I2C devices, then SPI devices, as the
/// specification declares them. Here for the reason [`declares_offboard`] is.
pub fn declared_pin_capacitance(
    spec: &Specification,
) -> Vec<(String, (String, aethelgard_ir::DeclaredPinCapacitance))> {
    spec.declared_i2c_devices()
        .iter()
        .map(|d| (&d.reference, &d.part, &d.pin_capacitance))
        .chain(
            spec.declared_spi_devices()
                .iter()
                .map(|d| (&d.reference, &d.part, &d.pin_capacitance)),
        )
        .filter_map(|(reference, part, c)| {
            c.as_ref()
                .map(|c| (reference.clone(), (part.clone(), c.declared.clone())))
        })
        .collect()
}

/// Whether `part` is an off-board connector: placed last, at the board edge,
/// and on a line counted as copper plus its declared budget, never at `Ci`.
pub(crate) fn is_connector(part: &Part) -> bool {
    part.lib_id.starts_with("Connector_")
}

/// Whether `part` is a power tree's level translator (`AET-WO-4300d2`).
pub(crate) fn is_translator(part: &Part) -> bool {
    part.lib_id.starts_with("Logic_LevelTranslator:")
}

/// A UUID derived from content: sha256 of a domain-separated key, the first
/// 16 bytes, with RFC 9562's version 8 and variant bits set.
pub fn uuid(key: &str) -> String {
    let h = Sha256::digest(format!("aethelgard/eda\0{key}").as_bytes());
    let mut b = [0u8; 16];
    b.copy_from_slice(&h[..16]);
    b[6] = (b[6] & 0x0f) | 0x80;
    b[8] = (b[8] & 0x3f) | 0x80;
    let hex: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

/// The UUID of a symbol instance, which a board's footprint `path` names.
pub fn symbol_uuid(project: &str, reference: &str) -> String {
    uuid(&format!("{project}/symbol/{reference}"))
}

/// Resistances the way schematics write them: `2k2`, `10k`, `330`, `1M`.
fn ohms(v: u32) -> String {
    let (div, unit) = match v {
        1_000_000.. => (1_000_000, 'M'),
        1_000.. => (1_000, 'k'),
        _ => return v.to_string(),
    };
    let (whole, frac) = (v / div, v % div);
    if frac == 0 {
        return format!("{whole}{unit}");
    }
    let mut digits = format!("{frac:0width$}", width = div.ilog10() as usize);
    while digits.ends_with('0') {
        digits.pop();
    }
    format!("{whole}{unit}{digits}")
}

/// The MCU's symbol, the one part every design has.
pub(crate) const MCU: &str = "MCU_ST_STM32H7:STM32H753ZITx";

/// The device parts the emitter has an arm for, as its `UnknownPart`
/// refusal lists them, in the order the arms were added. Each has a row in
/// the parts table; a row with no arm
/// (ICP-10111) passes `validate` and is refused here. `AET-WO-1316`'s
/// agreement test (`parts_arms_tier1.rs`) holds this list, the arms and the
/// table to one another.
pub const KNOWN_PARTS: &str =
    "BME280, TMP117, BMP581, W25Q64JVxIQ, ICM20948, ICM42688P, DRV8876PWPR, DRV8833PWPR";
const STRAP: u32 = 10_000;

struct Builder<'a> {
    spec: &'a Specification,
    parts: Vec<Part>,
    used: Taken,
    next: BTreeMap<char, u32>,
    rails: BTreeSet<String>,
    names: Taken,
    /// `aethelgard_ir::names::own_nets` for the specification.
    own: Vec<String>,
}

/// Names claimed so far, keyed by their ASCII-folded spelling, each holding
/// the spelling that claimed it. KiCad's ERC refuses labels and references
/// that differ only in case (`AET-WO-1204`), so two spellings of one folded
/// name collide; the names themselves are emitted as written.
#[derive(Default)]
struct Taken(BTreeMap<String, String>);

impl Taken {
    fn of(names: impl IntoIterator<Item = String>) -> Self {
        Self(
            names
                .into_iter()
                .map(|n| (n.to_ascii_lowercase(), n))
                .collect(),
        )
    }

    /// The spelling that already holds `name`'s folded form, if any.
    fn holder(&self, name: &str) -> Option<&str> {
        self.0.get(&name.to_ascii_lowercase()).map(String::as_str)
    }

    /// Claims `name`; `Err(holder)` when its folded form is taken, by
    /// the same spelling or another.
    fn claim(&mut self, name: &str) -> Result<(), String> {
        match self.0.entry(name.to_ascii_lowercase()) {
            std::collections::btree_map::Entry::Occupied(e) => Err(e.get().clone()),
            std::collections::btree_map::Entry::Vacant(e) => {
                e.insert(name.to_owned());
                Ok(())
            }
        }
    }
}

/// The refusal for a claim that failed. Another spelling of the name names
/// both, as `pcb`'s pair check does (`a and b`): KiCad's ERC refuses the pair.
fn collision(name: &str, holder: String, refuse: fn(String) -> EmitError) -> EmitError {
    if holder == name {
        refuse(holder)
    } else {
        refuse(format!("{name} and {holder}"))
    }
}

impl Builder<'_> {
    /// The next free `U<n>`, `R<n>` or `C<n>`, skipping every reference the
    /// specification spells that way. A specification reference that differs
    /// from it only in case is refused (`DuplicateReference`), never skipped.
    fn reference(&mut self, prefix: char) -> Result<String, EmitError> {
        let n = self.next.entry(prefix).or_insert(0);
        loop {
            *n += 1;
            let r = format!("{prefix}{n}");
            match self.used.holder(&r) {
                Some(holder) if holder == r => {}
                Some(holder) => {
                    return Err(collision(
                        &r,
                        holder.to_owned(),
                        EmitError::DuplicateReference,
                    ));
                }
                None => {
                    self.used.claim(&r).expect("holder was None");
                    return Ok(r);
                }
            }
        }
    }

    /// An emitter-chosen net, refused if the specification already uses the
    /// name, in any case, for something else. Every such name is one
    /// `aethelgard_ir::names::own_nets` lists, the list `validate` refuses by
    /// (`AET-WO-1206`): a name it lacks is this emitter's fault, never drawn.
    fn own_net(&mut self, name: String) -> Result<String, EmitError> {
        if !self.own.contains(&name) {
            return Err(EmitError::Internal(format!(
                "the emitter names net `{name}`, which aethelgard_ir::names::own_nets does not list"
            )));
        }
        self.names
            .claim(&name)
            .map_err(|holder| collision(&name, holder, EmitError::ReservedName))?;
        Ok(name)
    }

    fn passive(
        &mut self,
        kind: char,
        value: String,
        one: Conn,
        two: Conn,
    ) -> Result<(), EmitError> {
        let reference = self.reference(kind)?;
        let (lib_id, footprint) = if kind == 'R' {
            (R, R_FOOTPRINT)
        } else {
            (C, C_FOOTPRINT)
        };
        self.parts.push(Part {
            lib_id,
            reference,
            value,
            footprint: footprint.to_owned(),
            conns: BTreeMap::from([("1".into(), one), ("2".into(), two)]),
            note: None,
            owner: None,
            offboard: BTreeMap::new(),
            seat: None,
            dnp: false,
            beside: None,
        });
        Ok(())
    }

    fn rail(&mut self, domain: &str) -> Conn {
        self.rails.insert(domain.to_owned());
        Conn::Rail(domain.to_owned())
    }

    fn ground(&mut self) -> Conn {
        self.rails.insert(GND.to_owned());
        Conn::Rail(GND.to_owned())
    }

    /// The ground `reference`'s ground pins go to: the power ground's rail
    /// for a member of a declared split (`AET-WO-4415` g2), `GND` otherwise.
    fn ground_of(&mut self, reference: &str) -> Conn {
        match aethelgard_ir::ground_split::member(self.spec, reference) {
            Some(net) => self.rail(net),
            None => self.ground(),
        }
    }

    /// A net the specification declares, as a connector pin or test point
    /// names it: a rail ([`crate::stack::drawn_rail`]) or a label.
    fn declared(&mut self, net: &str) -> Conn {
        if crate::stack::drawn_rail(self.spec, net) {
            self.rail(net)
        } else {
            Conn::Net(net.to_owned())
        }
    }

    /// A bidirectional pin strapped to a rail, through a resistor.
    fn strap(&mut self, reference: &str, pin: &str, rail: Conn) -> Result<Conn, EmitError> {
        let net = self.own_net(format!("{reference}_{pin}"))?;
        self.passive('R', ohms(STRAP), Conn::Net(net.clone()), rail)?;
        Ok(Conn::Net(net))
    }

    /// Anchors the part just drawn to `ic`'s pads, next in `ic`'s draw
    /// sequence ([`Anchor::seq`]).
    fn anchor_last(
        &mut self,
        ic: &str,
        pads: Vec<(String, String)>,
        loop_rule: Option<(i64, &'static str)>,
        decouples: bool,
    ) {
        let seq = self
            .parts
            .iter()
            .filter(|p| {
                p.owner
                    .as_ref()
                    .is_some_and(|o| o.ic == ic && o.anchor.is_some())
            })
            .count();
        if let Some(p) = self.parts.last_mut() {
            p.owner = Some(Owner {
                ic: ic.to_owned(),
                anchor: Some(Anchor {
                    pads,
                    loop_rule,
                    seq,
                }),
                decouples,
            });
        }
    }

    fn decouple(&mut self, ic: &str, rail: &str, value: &str) -> Result<(), EmitError> {
        let r = self.rail(rail);
        let g = self.ground();
        self.passive('C', value.to_owned(), r, g)?;
        if let Some(cap) = self.parts.last_mut() {
            cap.owner = Some(Owner {
                ic: ic.to_owned(),
                anchor: None,
                decouples: true,
            });
        }
        Ok(())
    }
}

/// Emits the schematic, the bill of materials and the placed board
/// ([`crate::pcb`]), all from one set of parts. `table` is the MCU's pin table
/// the topology was solved against: each solved pin is drawn on the symbol
/// pin whose number is the table's package position, so ST's data, not a
/// name match, decides it (KiCad names pins 28 and 29 `PC2_C` and `PC3_C`
/// where ST's table says `PC2` and `PC3`).
pub fn emit(
    spec: &Specification,
    solved: &SolvedTopology,
    table: &PinTable,
) -> Result<Emission, EmitError> {
    emit_moved(spec, solved, table, &[])
}

/// [`emit`], with each of `moves` placed at its own origin and rotation
/// instead of by the placer (`AET-WO-1308` §1.5: a part on any board edge).
pub fn emit_moved(
    spec: &Specification,
    solved: &SolvedTopology,
    table: &PinTable,
    moves: &[crate::pcb::Move],
) -> Result<Emission, EmitError> {
    let prepared = prepare(spec, solved, table)?;
    // `AET-WO-4431` (`RUL-24` (2)), ruled 2026-12-29T02:45Z: when no rung of
    // a layout routes, the next distinct layout is routed, within the
    // budget; the first is the placer's own, so a budget of 1 is today's
    let budget = spec.board.placement_budget.unwrap_or(PLACEMENT_BUDGET);
    let mut search = Search {
        budget,
        bounded: prepared.bound.is_some(),
        seeds: 0,
        layouts: Vec::new(),
        end: None,
    };
    let mut routed_layouts: Vec<(Vec<crate::sexpr::Sx>, crate::pcb::Rect)> = Vec::new();
    let mut placed = lay(spec, &prepared, moves, None)?;
    search.seeds = placed.seed + 1;
    let (placed, stack, board, ladder) = loop {
        let mut left = None;
        // the board before routing, then routed; on every layout only a
        // refusal of the kinds no rung's routing answers is a layout tried
        // (ruled 2026-12-29T06:4xZ, B1 and S1)
        let routed = necked(&placed.stack, &placed.footprints, placed.outline)
            .and_then(|()| {
                fanned(
                    spec,
                    &prepared.parts,
                    placed.stack.clone(),
                    &placed.footprints,
                    placed.outline,
                )
            })
            .and_then(|stack| {
                if prepared.ruled {
                    laddered(
                        spec,
                        solved,
                        table,
                        &stack,
                        placed.footprints.clone(),
                        placed.outline,
                        &mut left,
                    )
                    .map(|(board, ladder)| (board, Some(ladder)))
                } else {
                    crate::pcb::write_placed_at(
                        &spec.project_name,
                        placed.footprints.clone(),
                        placed.outline,
                        &stack,
                        Some(crate::route::Rung::TODAY),
                    )
                    .map(|board| (board, None))
                }
                .map(|(board, ladder)| (stack, board, ladder))
            });
        let refusal = match routed {
            Ok((stack, board, ladder)) => break (placed, stack, board, ladder),
            Err(e) if unrouted(&e) => e,
            Err(e) => return Err(ended(search, placed.seed, e)),
        };
        search.layouts.push(Tried {
            seed: placed.seed,
            left: left.unwrap_or_else(|| left_of(&refusal).to_vec()),
            refusal: Box::new(refusal),
        });
        routed_layouts.push((std::mem::take(&mut placed.footprints), placed.outline));
        let next = if search.bounded && search.layouts.len() < budget as usize {
            next_layout(spec, &prepared, moves, &mut search, &routed_layouts)
        } else {
            None
        };
        let Some(next) = next else {
            return Err(EmitError::Searched { search });
        };
        placed = next;
    };
    // a board the search routed at a later layout says so
    let searched = (!search.layouts.is_empty()).then(|| {
        format!(
            "PlacementSearched: layout {} (seed {}) routed, after {} distinct layout(s) that did not route or were refused before routing (seeds {}), of a budget of {budget}",
            search.layouts.len() + 1,
            placed.seed,
            search.layouts.len(),
            search
                .layouts
                .iter()
                .map(|l| l.seed.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        )
    });
    // belt-and-suspenders: a refusal after a later layout routed says what
    // was searched, as one in the search does (ruled 2026-12-29T12:55Z); no
    // shipped or planted input makes the emission of a routed board fail,
    // so its mutant survives (FEEDBACK F5, `After`)
    let seed = placed.seed;
    emitted(spec, prepared, stack, board, ladder, searched).map_err(|e| ended(search, seed, e))
}

/// A refusal that ends the search ([`emit_moved`]): bare when no layout
/// was tried before it, as at a budget of 1 and on layout 1 at any budget,
/// so it is today's; else the search's, with what was tried.
fn ended(mut search: Search, seed: u64, refusal: EmitError) -> EmitError {
    if search.layouts.is_empty() {
        return refusal;
    }
    search.end = Some(End::Refused {
        seed,
        refusal: Box::new(refusal),
    });
    EmitError::Searched { search }
}

/// [`emit_moved`]'s emission of its routed `board`: the ladder's record
/// in it, the schematic, the BOM, and the notes with `searched`, the
/// search's.
fn emitted(
    spec: &Specification,
    prepared: Prepared,
    stack: crate::stack::Stack,
    board: String,
    ladder: Option<Ladder>,
    searched: Option<String>,
) -> Result<Emission, EmitError> {
    // `AET-WO-4310` (4), ruled D6: the rung and the pour step the board was
    // built at, recorded in the board, where `extract` reads them.
    let board = match &ladder {
        Some(ladder) => with_ladder_record(&board, ladder)?,
        None => board,
    };
    let Prepared { parts, rails, .. } = prepared;
    Ok(Emission {
        schematic: write_sheet(
            &spec.project_name,
            &parts,
            &rails,
            aethelgard_ir::ground_split::net(spec),
        )?,
        // A test point is a bare pad: its symbol is out of the BOM, as its
        // footprint is (`AET-WO-1312`); so is a mounting hole (`AET-WO-1325`).
        bom: crate::bom::write(
            &parts
                .iter()
                .filter(|p| p.lib_id != TEST_POINT && p.lib_id != MOUNTING_HOLE)
                .map(BomRow::from)
                .collect::<Vec<_>>(),
        ),
        notes: stack
            .notes
            .iter()
            .cloned()
            .chain(searched)
            .chain(crate::pour::stitch_notes(&board, &stack).map_err(EmitError::ReadBack)?)
            .collect(),
        board,
        ladder,
    })
}

/// `AET-WO-4415c`: a declared neck's parts are judged before routing: a
/// listed part with no pad on the class's nets (`NeckPartOffClass`) or no
/// courtyard (`NeckPartNoCourtyard`, c2) is refused. With no neck declared,
/// nothing is read.
fn necked(
    stack: &crate::stack::Stack,
    footprints: &[crate::sexpr::Sx],
    outline: crate::pcb::Rect,
) -> Result<(), EmitError> {
    if stack.classes.iter().all(|c| c.neck.is_none()) {
        return Ok(());
    }
    let board = crate::pcb::placed_board(footprints, outline, stack)?;
    crate::route::necks(&board, &crate::route::Routed::default())
        .map_err(|(kind, id, message)| EmitError::Neck { kind, id, message })
}

/// `AET-WO-4415b`: where a domain declares `fanout_max_um`, `stack` with
/// its covered pins ([`crate::supply::fanout`]) and their laying order
/// ([`crate::route::assign`]); unchanged where none is declared.
fn fanned(
    spec: &Specification,
    parts: &[Part],
    stack: crate::stack::Stack,
    footprints: &[crate::sexpr::Sx],
    outline: crate::pcb::Rect,
) -> Result<crate::stack::Stack, EmitError> {
    if spec
        .voltage_domains
        .iter()
        .all(|v| v.fanout_max_um.is_none())
    {
        return Ok(stack);
    }
    let mut board = crate::pcb::placed_board(footprints, outline, &stack)?;
    let mcu = parts
        .iter()
        .find(|p| p.lib_id.starts_with("MCU_"))
        .ok_or_else(|| EmitError::Internal("the design has no MCU".into()))?;
    board.stack.fanout.covered =
        crate::supply::fanout(spec, &board, &mcu.reference).map_err(EmitError::Fanout)?;
    let order = crate::route::assign(&board).map_err(crate::pcb::unroutable)?;
    let mut stack = board.stack;
    stack.fanout.order = order;
    Ok(stack)
}

/// The design placed, before any routing: the one path [`emit`] takes up to
/// the router, and [`placement`] stops at (`AET-WO-1314`, ruling
/// 6987450886).
struct Placed {
    stack: crate::stack::Stack,
    footprints: Vec<crate::sexpr::Sx>,
    outline: crate::pcb::Rect,
    /// The seed of the canonical rank it was placed at (`AET-WO-4431`).
    seed: u64,
}

/// The design before any placement: what every layout of the placement
/// search shares (`AET-WO-4431`).
struct Prepared {
    parts: Vec<Part>,
    rails: BTreeSet<String>,
    stack: crate::stack::Stack,
    /// Whether the via ring rule applies (the fabricator's tolerances are
    /// declared): the board is then routed by the capacitance ladder.
    ruled: bool,
    bound: Option<aethelgard_ir::board::OutlineBound>,
}

/// Whether `e` is a layout's refusal because no rung of it routes: the
/// kinds [`crate::pcb::unroutable`] maps the router's refusals to, which
/// the placement search answers with another layout (`AET-WO-4431`). They
/// include the router's own final judges of what it laid (`check`,
/// `connectivity`, `pairs`, a neck's length: `BoardUnroutable`, `Neck`),
/// which a layout decides. A board that routed and was judged by the ladder
/// (`CapacitanceOverBound`, `BuckPourShort`) is not one (ruled
/// 2026-12-29T02:45Z).
fn unrouted(e: &EmitError) -> bool {
    matches!(
        e,
        EmitError::Unroutable { .. }
            | EmitError::BoardUnroutable(_)
            | EmitError::PadEscapeExhausted { .. }
            | EmitError::RouterWorkExceeded { .. }
            | EmitError::Neck { .. }
    )
}

/// The nets a refusal says the router left unrouted (`AET-WO-4431`).
fn left_of(e: &EmitError) -> &[String] {
    match e {
        EmitError::Unroutable { left, .. } | EmitError::RouterWorkExceeded { left, .. } => left,
        _ => &[],
    }
}

/// The next layout of the placement search (`AET-WO-4431`): the next seed,
/// below the budget's ceiling, whose attempt places and whose footprints
/// and outline differ from every layout already routed. Each seed placed is counted in
/// `search.seeds`; `None` when the ceiling is reached. A seed that misses
/// the outline is passed over, as the placer's own reseeding passes it
/// over; any other refusal ends the search, named in it ([`End::Unplaced`],
/// ruled 2026-12-29T06:4xZ, S2).
fn next_layout(
    spec: &Specification,
    prepared: &Prepared,
    moves: &[crate::pcb::Move],
    search: &mut Search,
    routed: &[(Vec<crate::sexpr::Sx>, crate::pcb::Rect)],
) -> Option<Placed> {
    let ceiling = u64::from(search.budget) * crate::pcb::SEEDS_PER_LAYOUT;
    while search.seeds < ceiling {
        let seed = search.seeds;
        search.seeds += 1;
        match lay(spec, prepared, moves, Some(seed)) {
            Ok(placed)
                if !routed
                    .iter()
                    .any(|(f, o)| *f == placed.footprints && *o == placed.outline) =>
            {
                return Some(placed);
            }
            Ok(_)
            | Err(EmitError::OutlineUnreachable { .. } | EmitError::EnvelopeUnreachable { .. }) => {
            }
            // belt-and-suspenders: no shipped or planted input reaches this
            // (12:55Z review): a later seed's placement is refused only by
            // `GroundSplitRegionRefused`, which no case reaches since h2
            // (see `lay`), `CompactionUnbounded`, compaction's check of its
            // own termination argument, or an `Internal` no seed decides; a
            // hand-built `Search` tests the report
            Err(e) => {
                search.end = Some(End::Unplaced {
                    seed,
                    refusal: Box::new(e),
                });
                return None;
            }
        }
    }
    None
}

/// Whether [`emit`] routes `spec` by the capacitance ladder (`AET-WO-1314b`):
/// read from the specification alone, as [`prepare`] decides it (`ruled` is
/// [`crate::stack::RingRule::of`]`(spec)` being `Some`), never from a board.
/// Refused with the field a declared `fab_tolerances` block lacks, as
/// [`prepare`] refuses it.
pub fn ladder_runs(spec: &Specification) -> Result<bool, &'static str> {
    Ok(crate::stack::RingRule::of(spec)?.is_some())
}

/// The bound the placer holds the outline to: an envelope's exact outline
/// (`AET-WO-1325`; `validate` holds it inside `max_outline_um`), else
/// `max_outline_um`, else none.
fn outline_bound(spec: &Specification) -> Option<aethelgard_ir::board::OutlineBound> {
    spec.board
        .envelope
        .as_ref()
        .map(|e| e.outline_um)
        .or(spec.board.max_outline_um)
}

/// `AET-WO-1325`: each declared mounting hole as a part, in document order:
/// KiCad's plated hole of its drill, its one pad on no net.
fn holes(spec: &Specification) -> Vec<Part> {
    let Some(e) = &spec.board.envelope else {
        return Vec::new();
    };
    e.holes()
        .iter()
        .filter_map(|h| {
            let row = aethelgard_ir::envelope::mounting_hole_row(h.drill_um)?;
            Some(Part {
                lib_id: MOUNTING_HOLE,
                reference: h.reference.clone(),
                value: "MountingHole_Pad".to_owned(),
                footprint: row.footprint.to_owned(),
                conns: BTreeMap::new(),
                note: None,
                owner: None,
                offboard: BTreeMap::new(),
                seat: None,
                dnp: false,
                beside: None,
            })
        })
        .collect()
}

/// Validates and designs, before the placer, refusing by name as [`emit`]
/// does: the specification, the via ring rule's inputs and classes
/// (`FabToleranceUndeclared`, `ViaRingUnheld`), and a declared outline the
/// parts cannot fit (`OutlineTooSmall`). [`lay`] refuses the rest: the
/// outline (`OutlineUnreachable`, `CompactionUnbounded`), and a declared
/// power ground's region the placer lays out and the split refuses
/// (`GroundSplitRegionRefused`).
fn prepare(
    spec: &Specification,
    solved: &SolvedTopology,
    table: &PinTable,
) -> Result<Prepared, EmitError> {
    // `AET-WO-5105`: a part the emitter does not model computes nothing,
    // `validate` included.
    modelled(spec)?;
    spec.validate().map_err(EmitError::InvalidSpecification)?;
    let (mut parts, rails) = design(spec, solved, table)?;
    // `AET-WO-1325` (Q1 (a), ruled): each declared mounting hole is a part,
    // drawn after every part `design` draws
    parts.extend(holes(spec));
    // the via ring rule (`AET-WO-1314`): every input it needs declared, and
    // no class declaring a via it cannot hold
    let stack = crate::stack::Stack::of(spec).map_err(EmitError::FabToleranceUndeclared)?;
    let rule = crate::stack::RingRule::of(spec).map_err(EmitError::FabToleranceUndeclared)?;
    if let Some(rule) = rule
        && let Some((class, via_nm, pad_nm)) = rule.unheld(&stack).into_iter().next()
    {
        return Err(EmitError::ViaRingUnheld {
            class,
            via_nm,
            pad_nm,
        });
    }
    let bound = outline_bound(spec);
    if let Some(b) = bound {
        crate::pcb::bound_holds(&parts, b)?;
    }
    Ok(Prepared {
        parts,
        rails,
        stack,
        ruled: rule.is_some(),
        bound,
    })
}

/// One layout of `prepared`: the placer's own (`seed` `None`, `emit`'s first) or
/// the one attempt at `seed` (the placement search's further layouts), and
/// a declared power ground's split on it.
fn lay(
    spec: &Specification,
    prepared: &Prepared,
    moves: &[crate::pcb::Move],
    seed: Option<u64>,
) -> Result<Placed, EmitError> {
    // `AET-WO-4415` h2: a declared power ground's region is the placer's
    let crate::pcb::Laid {
        footprints,
        outline,
        region,
        seed,
    } = crate::pcb::placed(
        &spec.project_name,
        &prepared.parts,
        &prepared.stack,
        moves,
        prepared.bound,
        spec.board.envelope.as_ref(),
        seed,
    )?;
    let mut stack = prepared.stack.clone();
    if let Some(net) = stack.power_ground.clone() {
        // belt-and-suspenders: the placer lays out only a region the split
        // admits (a strip on the west edge, the board's height and wider
        // than a fill, around a block `validate` requires), so no case
        // reaches this refusal since h2 and its mutant survives; a later
        // layout might not
        stack
            .split_ground(&net, &region, outline)
            .map_err(|why| EmitError::GroundSplitRegionRefused { net, why })?;
    }
    Ok(Placed {
        stack,
        footprints,
        outline,
        seed,
    })
}

/// The placed board, NOT a routed one (`AET-WO-1314`, ruling 6987450886):
/// [`emit`]'s own placement ([`lay`]) written as a `.kicad_pcb` with its
/// footprints and outline and no track, via or zone. It refuses by name as
/// [`emit`] does before routing. For a check of placement alone, which need
/// not pay for routing (the capacitance ladder routes a board with the
/// fabricator's tolerances eight times); the CLI does not expose it.
pub fn placement(
    spec: &Specification,
    solved: &SolvedTopology,
    table: &PinTable,
) -> Result<String, EmitError> {
    let p = lay(spec, &prepare(spec, solved, table)?, &[], None)?;
    crate::pcb::write_placed_at(&spec.project_name, p.footprints, p.outline, &p.stack, None)
}

/// A rung's board, or `None` where the rung did not route (its error kept
/// in `first_error`, the ladder's refusal when no rung routes). A board its
/// writer's read-back refused refuses the ladder by that reason
/// ([`EmitError::ReadBack`]), never counted as a rung that did not route.
fn rung_board(
    result: Result<String, EmitError>,
    first_error: &mut Option<EmitError>,
) -> Result<Option<String>, EmitError> {
    match result {
        Ok(text) => Ok(Some(text)),
        Err(e @ EmitError::ReadBack(_)) => Err(e),
        Err(e) => {
            first_error.get_or_insert(e);
            Ok(None)
        }
    }
}

/// The capacitance ladder (`AET-WO-1314`, ruling 6982875594 D3): the board
/// routed at each of [`crate::route::RUNGS`], each judged by `extract`'s
/// own arithmetic on the emitted text ([`crate::extract::read`],
/// [`crate::extract::lines`], [`crate::extract::bound`]): every
/// capacitance-bounded net's figure against its declared bound. The rung
/// with the largest smallest margin (`(max − c)/max`, the earlier on a tie)
/// among those that hold every bound is emitted. None holding, the board is
/// refused, naming each net over its bound at the rung that came nearest.
///
/// This chooses; it is not the witness. `verify` judges the emitted board
/// by running `extract` on it separately, as for any other board
/// (`RUL-20`): the router consults the judge's arithmetic, never its
/// verdict.
fn laddered(
    spec: &Specification,
    solved: &SolvedTopology,
    table: &PinTable,
    stack: &crate::stack::Stack,
    footprints: Vec<crate::sexpr::Sx>,
    outline: crate::pcb::Rect,
    nearest_left: &mut Option<Vec<String>>,
) -> Result<(String, Ladder), EmitError> {
    let lines = match crate::extract::lines(spec, solved, table) {
        Ok(lines) => lines,
        Err(r) => {
            let board = crate::pcb::write_placed_at(
                &spec.project_name,
                footprints,
                outline,
                stack,
                Some(crate::route::Rung::TODAY),
            )?;
            return Ok((
                board,
                Ladder {
                    rung: 0,
                    smallest: None,
                    unrouted: Vec::new(),
                    unjudged: Some((r.kind, r.message)),
                    pour: None,
                },
            ));
        }
    };
    let max_of = |net: &str| {
        spec.net_constraints
            .iter()
            .find(|c| c.net_name == net)
            .map(|c| c.max_capacitance_femtofarads)
    };
    // `AET-WO-4411` (b), ruled 2026-11-26T00:22Z: each buck's thermal pad
    // and the copper its junction screen needs, which a rung must leave on
    // every joined layer to fit; with none, step 0 alone, today's ladder.
    let pads: Vec<(String, String)> = stack
        .exits
        .iter()
        .map(|(r, p, _)| (r.clone(), p.clone()))
        .collect();
    let need = |r: &str| {
        stack
            .exits
            .iter()
            .find(|(b, _, _)| b == r)
            .map_or(0, |(_, _, n)| u64::try_from(*n).unwrap_or(0))
    };
    let steps = if pads.is_empty() {
        0
    } else {
        crate::route::POUR_STEPS.len()
    };
    let mut first_error = None;
    // the step whose rungs came nearest: (its shortfall's worst margin, the
    // shortfalls), among rungs holding every capacitance bound
    let mut nearest: Option<((i128, i128), Vec<BuckCopper>)> = None;
    let mut today: Option<Choice> = None;
    for step in 0..=steps {
        // placed once ([`lay`]); each rung routed on its own thread, its
        // result kept at its index, so the choice is the rungs' order whatever
        // the timing
        let routed: Vec<Result<String, EmitError>> = std::thread::scope(|scope| {
            let handles: Vec<_> = crate::route::RUNGS
                .iter()
                .map(|&rung| {
                    let footprints = footprints.clone();
                    scope.spawn(move || {
                        crate::pcb::write_placed_at(
                            &spec.project_name,
                            footprints,
                            outline,
                            stack,
                            Some(crate::route::Rung {
                                pour_step: step,
                                ..rung
                            }),
                        )
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|h| {
                    h.join().unwrap_or_else(|_| {
                        Err(EmitError::Internal("a ladder rung panicked".into()))
                    })
                })
                .collect()
        });
        // each rung's text, figures and buck copper, at its index; `None`
        // where it did not route
        let mut judged: Vec<Option<Judged>> = Vec::new();
        for result in routed {
            // `AET-WO-4431`: the rung that left fewest nets unrouted, the
            // layout's own nearest miss (report-only)
            if let Err(e) = &result {
                let left = left_of(e);
                if !left.is_empty() && nearest_left.as_ref().is_none_or(|n| left.len() < n.len()) {
                    *nearest_left = Some(left.to_vec());
                }
            }
            let Some(text) = rung_board(result, &mut first_error)? else {
                judged.push(None);
                continue;
            };
            let read = crate::extract::read(&text, stack).map_err(EmitError::LadderRefused)?;
            let figures: Vec<Figure> = crate::extract::bound(&read, &lines)
                .map_err(EmitError::LadderRefused)?
                .into_iter()
                .filter_map(|b| Some((b.net.clone(), b.c_bound_femtofarads, max_of(&b.net)?)))
                .collect();
            let mut areas: Vec<BuckCopper> = crate::pour::joined(&read.board, &read.routed, &pads)
                .into_iter()
                .flat_map(|j| {
                    let n = need(&j.reference);
                    j.layers
                        .into_iter()
                        .map(move |(l, a)| (j.reference.clone(), l, a, n))
                        .collect::<Vec<_>>()
                })
                .collect();
            // a buck with no joined layer measured is short of all its
            // copper, never passed (adversarial F6)
            for (b, _) in &pads {
                if !areas.iter().any(|(r, _, _, _)| r == b) {
                    areas.push((b.clone(), "no joined layer".to_owned(), 0, need(b)));
                }
            }
            judged.push(Some((text, figures, areas)));
        }
        let short = |a: &[BuckCopper]| -> Vec<BuckCopper> {
            a.iter()
                .filter(|(_, _, area, n)| area < n)
                .cloned()
                .collect()
        };
        // a rung fits the pour when no buck is short on any layer
        let figures: Vec<Option<&[Figure]>> = judged
            .iter()
            .map(|j| {
                j.as_ref()
                    .filter(|(_, _, a)| short(a).is_empty())
                    .map(|(_, f, _)| f.as_slice())
            })
            .collect();
        let unrouted: Vec<usize> = (0..judged.len()).filter(|&k| judged[k].is_none()).collect();
        if step == 0 {
            let all: Vec<Option<&[Figure]>> = judged
                .iter()
                .map(|j| j.as_ref().map(|(_, f, _)| f.as_slice()))
                .collect();
            today = Some(choose(&all));
        }
        if let Choice::Fits { rung, smallest } = choose(&figures) {
            let (text, _, areas) = judged[rung].take().unwrap_or_default();
            return Ok((
                text,
                Ladder {
                    rung,
                    smallest,
                    unrouted,
                    unjudged: None,
                    pour: (!pads.is_empty()).then_some((step, areas)),
                },
            ));
        }
        // the nearest: among rungs holding every capacitance bound, the
        // one whose worst shortfall is the smallest share of its need
        for (_, f, a) in judged.iter().flatten() {
            let holds = f.iter().all(|(_, c, m)| c <= m);
            let s = short(a);
            let Some(w) = s
                .iter()
                .map(|(_, _, area, n)| (i128::from(*area), i128::from(*n)))
                .reduce(|x, y| if less(x, y) { x } else { y })
            else {
                continue;
            };
            if holds && nearest.as_ref().is_none_or(|(o, _)| less(*o, w)) {
                nearest = Some((w, s));
            }
        }
    }
    // a rung held every bound at some step, short of copper: the pour is
    // what refuses; otherwise today's capacitance refusal, as before
    match (nearest, today) {
        (Some((_, short)), _) => Err(EmitError::BuckPourShort { short }),
        (None, Some(Choice::Over(over))) => Err(EmitError::CapacitanceOverBound { over }),
        _ => {
            Err(first_error.unwrap_or_else(|| EmitError::Internal("the ladder has no rung".into())))
        }
    }
}

/// A buck's joined copper on one layer, `AET-WO-4411` (b): (buck, layer,
/// area, the need its junction screen holds it to), mm².
pub type BuckCopper = (String, String, u64, u64);

/// One rung's board text, its bounded nets' figures and its bucks' copper.
type Judged = (String, Vec<Figure>, Vec<BuckCopper>);

/// A bounded net's figure on one rung: (net, its bound by `extract`'s
/// arithmetic, its declared bound), fF.
type Figure = (String, u64, u64);

/// What the ladder emits, from each rung's figures (`None` for a rung that
/// did not route).
#[derive(Debug, PartialEq, Eq)]
enum Choice {
    /// The rung whose smallest margin is largest among those holding every
    /// bound, the earlier on a tie, and its net nearest its bound.
    Fits {
        rung: usize,
        smallest: Option<Figure>,
    },
    /// No rung holds every bound: each net over its bound at the rung whose
    /// smallest margin is largest (the nearest), the earlier on a tie.
    Over(Vec<Figure>),
    /// No rung routed.
    Unrouted,
}

/// A figure's margin `(max − c)/max` as an exact fraction (numerator,
/// denominator), compared by cross-multiplying.
fn margin(f: &Figure) -> (i128, i128) {
    (i128::from(f.2) - i128::from(f.1), i128::from(f.2))
}

fn less(a: (i128, i128), b: (i128, i128)) -> bool {
    a.0 * b.1 < b.0 * a.1
}

/// The ladder's choice (`AET-WO-1314` D3): see [`Choice`]. A rung with no
/// bounded net holds every bound with nothing nearest it.
fn choose(rungs: &[Option<&[Figure]>]) -> Choice {
    // each rung's figure nearest its bound
    let nearest = |f: &[Figure]| -> Option<Figure> {
        f.iter()
            .fold(None::<&Figure>, |m, x| match m {
                Some(y) if !less(margin(x), margin(y)) => Some(y),
                _ => Some(x),
            })
            .cloned()
    };
    let mut fits: Option<(usize, Option<Figure>)> = None;
    let mut over: Option<(Option<Figure>, &[Figure])> = None;
    for (k, f) in rungs.iter().enumerate() {
        let Some(f) = f else { continue };
        let worst = nearest(f);
        let w = worst.as_ref().map_or((1, 1), margin);
        let beats = |other: &Option<Figure>| less(other.as_ref().map_or((1, 1), margin), w);
        if w.0 >= 0 {
            if fits.as_ref().is_none_or(|(_, o)| beats(o)) {
                fits = Some((k, worst));
            }
        } else if over.as_ref().is_none_or(|(o, _)| beats(o)) {
            over = Some((worst, f));
        }
    }
    match (fits, over) {
        (Some((rung, smallest)), _) => Choice::Fits { rung, smallest },
        (None, Some((_, f))) => Choice::Over(f.iter().filter(|(_, c, m)| c > m).cloned().collect()),
        (None, None) => Choice::Unrouted,
    }
}

/// The decoupling capacitance the emitter places on each rail, in pF, keyed
/// by domain: every part `design` marks as decoupling an IC, summed by the
/// rail it connects (`AET-WO-2301`, ruled D7: a droop's rail is computed with
/// the decoupling the board will carry, not a restated value), and every
/// regulator output capacitor it draws, at the capacitance IR's static
/// checks credit it, never parsed from its value string (`AET-WO-2304b` F3,
/// `aethelgard_ir::power::output_capacitance`). A value the emitter writes
/// that this cannot read is an error, never a guess; so is a declared output
/// capacitor the board does not carry on its domain.
pub fn decoupling_picofarads(
    spec: &Specification,
    solved: &SolvedTopology,
    table: &PinTable,
) -> Result<BTreeMap<String, u64>, EmitError> {
    let (parts, _) = design(spec, solved, table)?;
    let mut out: BTreeMap<String, u64> = BTreeMap::new();
    let outputs =
        aethelgard_ir::power::output_capacitance(spec).map_err(EmitError::InvalidSpecification)?;
    for (reference, c) in &outputs {
        let drawn = parts.iter().any(|p| {
            p.reference == *reference
                && p.conns
                    .values()
                    .any(|n| matches!(n, Conn::Rail(r) if *r == c.domain))
        });
        if !drawn {
            return Err(EmitError::Internal(format!(
                "{reference}, an output capacitor of `{}`, is not drawn on that rail",
                c.domain
            )));
        }
        let sum = out.entry(c.domain.clone()).or_default();
        *sum = sum.checked_add(c.picofarads).ok_or_else(|| {
            EmitError::Internal(format!("rail `{}`'s decoupling overflows", c.domain))
        })?;
    }
    for p in parts.iter().filter(|p| {
        p.owner.as_ref().is_some_and(|o| o.decouples) && !outputs.contains_key(&p.reference)
    }) {
        let pf = picofarads(&p.value).ok_or_else(|| {
            EmitError::Internal(format!(
                "{}'s value `{}` is not a capacitance this reads",
                p.reference, p.value
            ))
        })?;
        for c in p.conns.values() {
            if let Conn::Rail(r) = c
                && r != GND
            {
                let sum = out.entry(r.clone()).or_default();
                *sum = sum.checked_add(pf).ok_or_else(|| {
                    EmitError::Internal(format!("rail `{r}`'s decoupling overflows"))
                })?;
            }
        }
    }
    Ok(out)
}

/// A capacitor value as the emitter writes it, `100n` or `2u2`, in pF.
fn picofarads(value: &str) -> Option<u64> {
    let i = value.find(['p', 'n', 'u'])?;
    let (whole, rest) = value.split_at(i);
    let unit: u64 = match &rest[..1] {
        "p" => 1,
        "n" => 1_000,
        _ => 1_000_000,
    };
    let frac = &rest[1..];
    let digits = |d: &str| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole) || !(frac.is_empty() || digits(frac)) || frac.len() > 3 {
        return None;
    }
    let scale = 10u64.pow(u32::try_from(frac.len()).ok()?);
    let n: u64 = format!("{whole}{frac}").parse().ok()?;
    let total = n.checked_mul(unit)?;
    total.is_multiple_of(scale).then_some(total / scale)
}

/// The drawn design of one specification, read-only: what [`design`]
/// returns, computed once (`AET-WO-1316`) and read by [`Drawing::anchored`],
/// [`Drawing::drawn`], [`Drawing::drawn_nets`] and [`Drawing::bound_holds`].
/// It borrows the three inputs it was drawn from, so none of them can change
/// while it is read.
/// One drawn part, read by [`Drawing::pins`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawnPart {
    pub value: String,
    pub footprint: String,
    pub symbol: String,
    /// Each pin number, with its net or rail; `None` for a no-connect.
    pub pins: BTreeMap<String, Option<String>>,
}

pub struct Drawing<'a> {
    spec: &'a Specification,
    parts: Vec<Part>,
}

impl<'a> Drawing<'a> {
    /// One call of [`design`], refused as it refuses.
    pub fn of(
        spec: &'a Specification,
        solved: &'a SolvedTopology,
        table: &'a PinTable,
    ) -> Result<Self, EmitError> {
        let (parts, _) = design(spec, solved, table)?;
        Ok(Self { spec, parts })
    }

    /// Each anchored part's reference, with the IC it is anchored to
    /// (`AET-WO-4300d2` §1.3), read from the design's ownership, never from a
    /// board's layers: what a test needs to judge which references a board
    /// prints (`AET-WO-1310` D2).
    pub fn anchored(&self) -> BTreeMap<String, String> {
        self.parts
            .iter()
            .filter_map(|p| {
                let o = p.owner.as_ref().filter(|o| o.anchor.is_some())?;
                Some((p.reference.clone(), o.ic.clone()))
            })
            .collect()
    }

    /// Each drawn part's reference with its value: what a test needs to see
    /// a part drawn where no board can be, a tree `validate` refuses
    /// (`AET-WO-1315` §1.3, the bulk capacitor with no battery-fed regulator
    /// to anchor to).
    pub fn drawn(&self) -> BTreeMap<String, String> {
        self.parts
            .iter()
            .map(|p| (p.reference.clone(), p.value.clone()))
            .collect()
    }

    /// Each drawn part's reference with every net and rail (a domain by its
    /// id, or `GND`) its pins are drawn on, no-connects left out: what
    /// `validate` needs to hold a `power.loads` entry's part to the entry's
    /// rail (`AET-WO-1209b`).
    pub fn drawn_nets(&self) -> BTreeMap<String, BTreeSet<String>> {
        self.parts
            .iter()
            .map(|p| {
                let on = p.conns.values().filter_map(|c| match c {
                    Conn::Net(n) | Conn::Rail(n) => Some(n.clone()),
                    Conn::NoConnect => None,
                });
                (p.reference.clone(), on.collect())
            })
            .collect()
    }

    /// Part `reference`'s pins, each with the net or rail it is drawn on
    /// (`None` for a no-connect), and its value and footprint: what a test
    /// needs to judge a pin device pin by pin (`AET-WO-1211d`).
    pub fn pins(&self, reference: &str) -> Option<DrawnPart> {
        let p = self.parts.iter().find(|p| p.reference == reference)?;
        let pins = p
            .conns
            .iter()
            .map(|(n, c)| {
                let on = match c {
                    Conn::Net(x) | Conn::Rail(x) => Some(x.clone()),
                    Conn::NoConnect => None,
                };
                (n.clone(), on)
            })
            .collect();
        Some(DrawnPart {
            value: p.value.clone(),
            footprint: p.footprint.clone(),
            symbol: p.lib_id.to_owned(),
            pins,
        })
    }

    /// `AET-WO-1313`: whether the declared outline bound can hold these
    /// parts at all, before any placement ([`crate::pcb::bound_holds`]). A
    /// specification that declares no bound passes.
    pub fn bound_holds(&self) -> Result<(), EmitError> {
        let mut parts = self.parts.clone();
        parts.extend(holes(self.spec));
        match outline_bound(self.spec) {
            Some(b) => crate::pcb::bound_holds(&parts, b),
            None => Ok(()),
        }
    }
}

/// `spec.mcu.part`, if the emitter models it (`AET-WO-5105`).
fn modelled(spec: &Specification) -> Result<aethelgard_ir::family::Family, EmitError> {
    aethelgard_ir::family::modelled(&spec.mcu.part, aethelgard_ir::family::Gate::Emit)
        .map_err(EmitError::PartNotModelled)
}

/// Every part and what each of its pins connects to, and every rail.
pub(crate) fn design(
    spec: &Specification,
    solved: &SolvedTopology,
    table: &PinTable,
) -> Result<(Vec<Part>, BTreeSet<String>), EmitError> {
    // `AET-WO-5105`: `lines`, `oscillator_lines` and `loops::rules` design
    // without `place`, so the design asks too.
    modelled(spec)?;
    if table.part != spec.mcu.part {
        return Err(EmitError::UnknownPart {
            reference: "mcu".into(),
            part: spec.mcu.part.clone(),
            known: "STM32H753ZITx",
        });
    }
    // A pin device is drawn by its part's arm (`AET-WO-1211d`); a part with
    // none is refused, so every gpio entry is a chip select or a drawn pin
    // device's signal.
    if let Some((reference, d)) = solved
        .pin_devices
        .iter()
        .find(|(_, d)| !arms::draws(&d.part))
    {
        return Err(EmitError::PinDeviceNotDrawn {
            reference: reference.clone(),
            part: d.part.clone(),
        });
    }
    // belt-and-suspenders: the name re-checks below (`#`, a reference twice,
    // `GND` or the battery's net spelled by the specification) are
    // `validate`'s `names::check` again, for `Drawing::of` and the other
    // callers of `design` that draw without it (`AET-WO-1322`, `1208` F3).
    // `cli/tests/hot_plug_tier1.rs` reaches the first two through
    // `Drawing::of`; no test reaches the `GND` and battery claims.
    let mut used = Taken::default();
    for r in aethelgard_ir::names::references(spec) {
        // KiCad treats a reference starting with `#` as a virtual symbol (power,
        // flag) and drops it from the netlist and BOM, and the emitter names its
        // own power symbols and flags there.
        if r.starts_with('#') {
            return Err(EmitError::ReservedName(r.to_owned()));
        }
        used.claim(r)
            .map_err(|holder| collision(r, holder, EmitError::DuplicateReference))?;
    }
    // Every name the specification gives a net or a rail, serial and motor
    // nets included (`AET-WO-1207` §1.4, `1206` F1): an emitter net may not
    // take one. The one list `validate`'s step 20 reads.
    let spelled = aethelgard_ir::names::spelled_nets(spec);
    let mut names = Taken::of(spelled.into_iter().map(str::to_owned));
    names
        .claim(GND)
        .map_err(|holder| collision(GND, holder, EmitError::ReservedName))?;
    if spec.power.is_some() {
        names
            .claim(BATTERY_NET)
            .map_err(|holder| collision(BATTERY_NET, holder, EmitError::ReservedName))?;
    }
    let own =
        aethelgard_ir::names::own_nets(spec).map_err(|e| EmitError::Internal(e.to_string()))?;
    let mut b = Builder {
        spec,
        parts: Vec::new(),
        used,
        next: BTreeMap::new(),
        rails: BTreeSet::new(),
        names,
        own,
    };

    // The MCU.
    let mcu_ref = b.reference('U')?;
    let mcu_sym = library::symbol(MCU)?;
    let mcu_pins = pins(&mcu_sym).map_err(EmitError::Internal)?;
    // Its support pins and network, from its row (`AET-WO-4300g`); signal
    // pins are set below.
    let mut conns = support::draw(&mut b, &mcu_ref)?;
    // A pin device's ADC inputs (`AET-WO-1211d`); a battery sense, also in
    // `adc_inputs`, is connected by the power tree.
    let analog: BTreeSet<&String> = spec
        .declared_pin_devices()
        .iter()
        .flat_map(|d| d.analog.iter().map(|a| &a.net))
        .collect();
    // The oscillator pins beside a crystal (`AET-WO-4240c`); nothing for a
    // specification that declares no HSE.
    let hse = hse::tie(&mut b, table, &mut conns)?;
    let solved_pins = solved
        .assignments
        .iter()
        .map(|(net, a)| (net, &a.pin))
        .chain(solved.gpio.iter().map(|(net, g)| (net, &g.pin)))
        .chain(
            solved
                .adc_inputs
                .iter()
                .filter(|(net, _)| analog.contains(net))
                .map(|(net, a)| (net, &a.pin)),
        );
    for (net, pin) in solved_pins {
        let unknown = || EmitError::UnknownPin {
            net: net.clone(),
            pin: pin.clone(),
        };
        let position = table
            .pins
            .get(pin)
            .ok_or_else(unknown)?
            .position
            .to_string();
        let p = mcu_pins
            .iter()
            .find(|p| p.number == position)
            .ok_or_else(unknown)?;
        // belt-and-suspenders: `solve` never assigns a reserved pin, and the
        // row's pins are power, reset, boot and debug pins.
        if conns.contains_key(&p.number) {
            return Err(EmitError::Internal(format!(
                "{net}: the MCU's pin {position} is already a support pin"
            )));
        }
        conns.insert(p.number.clone(), Conn::Net(net.clone()));
    }
    // belt-and-suspenders: `the_mcu_rows_support_pins_are_the_symbols` proves
    // the one MCU row's pins against the symbol; a row added later is refused
    // here at emit, not drawn on a pin the symbol lacks.
    if let Some((pin, _)) = conns
        .iter()
        .find(|(pin, _)| !mcu_pins.iter().any(|p| &p.number == *pin))
    {
        return Err(EmitError::Internal(format!(
            "the MCU's row names pin {pin}, which the symbol lacks"
        )));
    }
    b.parts.push(Part {
        lib_id: MCU,
        reference: mcu_ref.clone(),
        value: spec.mcu.part.clone(),
        footprint: mcu_sym.property("Footprint").unwrap_or("").to_owned(),
        conns,
        note: None,
        owner: None,
        offboard: BTreeMap::new(),
        seat: None,
        dnp: false,
        beside: None,
    });
    if let Some(group) = hse {
        group.draw(&mut b, &mcu_ref)?;
    }

    // The I2C buses' pull-ups, then their devices.
    for bus in &spec.i2c_buses {
        for net in [&bus.sda.net, &bus.scl.net] {
            if !solved.assignments.contains_key(net) {
                return Err(EmitError::UnsolvedNet(net.clone()));
            }
            let r = b.rail(&bus.domain);
            b.passive('R', ohms(bus.pull_up_ohms), r, Conn::Net(net.clone()))?;
        }
    }
    for d in spec.declared_i2c_devices() {
        let bus = spec
            .i2c_buses
            .iter()
            .find(|x| x.id == d.bus)
            .ok_or_else(|| EmitError::Internal(format!("{}: no bus {}", d.reference, d.bus)))?;
        let (sda, scl) = (
            Conn::Net(bus.sda.net.clone()),
            Conn::Net(bus.scl.net.clone()),
        );
        let line = |r: arms::Role| match r {
            arms::Role::Sda => Some(sda.clone()),
            arms::Role::Scl => Some(scl.clone()),
            _ => None,
        };
        let row = arms::on_bus(arms::Bus::I2c, &d.reference, &d.part)?;
        let declared = arms::Declared::Bus {
            reference: &d.reference,
            supply: &d.supply,
            i2c: Some(d),
            line: &line,
        };
        arms::arm(&mut b, row, declared)?;
    }
    // Each crossing's device is drawn on the translator's B side.
    let behind = match &spec.power {
        Some(p) => power::behind(&mut b, p, spec.declared_spi_devices())?,
        None => BTreeMap::new(),
    };
    for d in spec.declared_spi_devices() {
        let bus = spec
            .spi_buses
            .iter()
            .find(|x| x.id == d.bus)
            .ok_or_else(|| EmitError::Internal(format!("{}: no bus {}", d.reference, d.bus)))?;
        for net in [&bus.sck.net, &bus.mosi.net, &bus.miso.net] {
            if !solved.assignments.contains_key(net) {
                return Err(EmitError::UnsolvedNet(net.clone()));
            }
        }
        if !solved.gpio.contains_key(&d.cs.net) {
            return Err(EmitError::UnsolvedNet(d.cs.net.clone()));
        }
        let net = |line: power::Line, own: &String| {
            Conn::Net(
                behind
                    .get(&d.reference)
                    .and_then(|m| m.get(&line))
                    .unwrap_or(own)
                    .clone(),
            )
        };
        let line = |r: arms::Role| match r {
            arms::Role::Cs => Some(net(power::Line::Cs, &d.cs.net)),
            arms::Role::Sck => Some(net(power::Line::Sck, &bus.sck.net)),
            arms::Role::Mosi => Some(net(power::Line::Mosi, &bus.mosi.net)),
            arms::Role::Miso => Some(net(power::Line::Miso, &bus.miso.net)),
            _ => None,
        };
        let row = arms::on_bus(arms::Bus::Spi, &d.reference, &d.part)?;
        let declared = arms::Declared::Bus {
            reference: &d.reference,
            supply: &d.supply,
            i2c: None,
            line: &line,
        };
        arms::arm(&mut b, row, declared)?;
    }
    // `AET-WO-4400d`: each IMU's declared orientation and its part's cited
    // axes, for the placer.
    for (reference, seat) in seats(spec)? {
        let part = b
            .parts
            .iter_mut()
            .find(|p| p.reference == reference)
            .ok_or_else(|| EmitError::Internal(format!("{reference}: an IMU not drawn")))?;
        part.seat = Some(seat);
    }
    if let Some(p) = &spec.power {
        // Every net a declared connector pin or test point ends: the nets a
        // control wire may be drawn to (`AET-WO-1315` §1.4).
        let ended = spec
            .declared_connectors()
            .iter()
            .flat_map(|c| c.pins.iter().filter_map(|p| p.net.clone()))
            .chain(spec.declared_test_points().iter().map(|t| t.net.clone()))
            .collect();
        power::draw(
            &mut b,
            p,
            spec.declared_spi_devices(),
            &behind,
            &mcu_ref,
            solved,
            &ended,
        )?;
    }
    // Every net a declared connector pin carries: where a bridge output must
    // end (`AET-WO-1211d`).
    let on_connectors: BTreeSet<String> = spec
        .declared_connectors()
        .iter()
        .flat_map(|c| c.pins.iter().filter_map(|p| p.net.clone()))
        .collect();
    arms::pin_devices(
        &mut b,
        spec.declared_pin_devices(),
        &on_connectors,
        solved,
        table,
        &mcu_ref,
    )?;
    connectors(&mut b)?;
    bench(&mut b, &mcu_ref)?;
    motor_pulls(&mut b)?;
    // `AET-WO-4411`: last, so no other part's reference or place moves.
    radio::draw(&mut b)?;
    // `AET-WO-4415` g2: after it, for the same reason.
    ground_tie(&mut b)?;
    Ok((b.parts, b.rails))
}

/// Each motor output's declared pull-down (`AET-WO-4300i`, ruled D0
/// `external`) behind its series link (`AET-WO-4300j` D5): `<label>` → the
/// link → `<label>_PD` ([`aethelgard_ir::names::motor_pull_net`]) → the
/// resistor → `to` (`GND`, held there by `validate`'s `MotorPullNotDown`).
/// The resistors are drawn in document order, valued `<ohms> <part>` as a
/// pin device's signal pull is, then the links, each valued `0 <part>` with its
/// jumper row's symbol and footprint (`AET-WO-4300j` R8, taken by `4300k`). A link is drawn in both fitments; an
/// `open` one is not fitted (`dnp`, D7), and its resistor is. Drawn after
/// every other part, so no other part's reference or schematic position
/// moves. Each is placed unanchored: the link beside the one IC on its net,
/// the MCU, its target the motor pin's pad; the resistor, which shares no
/// net with an IC, beside the same pad ([`Part::beside`]).
fn motor_pulls(b: &mut Builder<'_>) -> Result<(), EmitError> {
    let spec = b.spec;
    for m in &spec.motor_outputs {
        let r = &m.pull.resistor;
        let to = b.declared(&r.to);
        power::resistor(
            b,
            &aethelgard_ir::power::Resistor {
                reference: r.reference.clone(),
                part: r.part.clone(),
                ohms: r.ohms,
            },
            Conn::Net(aethelgard_ir::names::motor_pull_net(&m.label)),
            to,
        )?;
        // belt-and-suspenders: `power::resistor` has just pushed this part, so
        // the list is never empty here; refused by name rather than unwrapped.
        let part = b
            .parts
            .last_mut()
            .ok_or_else(|| EmitError::Internal(format!("{}: not drawn", r.reference)))?;
        part.beside = Some(m.label.clone());
    }
    for m in &spec.motor_outputs {
        let link = &m.pull.link;
        power::two_pin(
            b,
            &link.reference,
            &link.part,
            format!("0 {}", link.part),
            Conn::Net(m.label.clone()),
            Conn::Net(aethelgard_ir::names::motor_pull_net(&m.label)),
            None,
        )?;
        if m.pull.fitment == aethelgard_ir::motor::PullFitment::Open {
            // belt-and-suspenders: `power::two_pin` has just pushed the link,
            // so the list is never empty here; refused by name, not unwrapped.
            let part = b
                .parts
                .last_mut()
                .ok_or_else(|| EmitError::Internal(format!("{}: not drawn", link.reference)))?;
            part.dnp = true;
        }
    }
    Ok(())
}

/// `AET-WO-4415` g2: a declared power ground's tie, the one part designed to
/// join it to `GND`, a held jumper (`validate` refuses any other,
/// `GroundSplitTieUnheld`), drawn as `motor_pulls`' link is.
fn ground_tie(b: &mut Builder<'_>) -> Result<(), EmitError> {
    let spec = b.spec;
    let Some(g) = spec.power.as_ref().and_then(|p| p.ground_split.as_ref()) else {
        return Ok(());
    };
    let (n1, gnd) = (b.rail(&g.net), b.ground());
    let value = format!("0 {}", g.tie.part);
    power::two_pin(b, &g.tie.reference, &g.tie.part, value, n1, gnd, None)
}

/// Whether pin `number` of symbol `lib_id` is a `power_in` pin.
fn power_in(lib_id: &str, number: &str) -> Result<bool, EmitError> {
    let sym = library::symbol(lib_id)?;
    Ok(pins(&sym)
        .map_err(EmitError::Internal)?
        .iter()
        .any(|p| p.number == number && p.etype == "power_in"))
}

/// Bench access (`AET-WO-1312`), after every other part so that no other
/// part's reference moves: BOOT0's pull-down when a connector pin or test
/// point carries `BOOT0` (anchored by the boot pin), the reset switch from
/// `NRST` to `GND`, then each test point in document order, on its net as a
/// connector pin would be.
fn bench(b: &mut Builder<'_>, mcu: &str) -> Result<(), EmitError> {
    let spec = b.spec;
    if aethelgard_ir::bench::carries_boot0(spec) {
        let pin = support::row(&spec.mcu.part)?
            .group("BOOT0")
            .first()
            .cloned()
            .ok_or_else(|| EmitError::Internal("the MCU's row has no BOOT0 pin".into()))?;
        let gnd = b.ground();
        b.passive(
            'R',
            ohms(aethelgard_ir::bench::BOOT0_PULL_DOWN_OHMS),
            Conn::Net(aethelgard_ir::BOOT0.to_owned()),
            gnd,
        )?;
        b.anchor_last(mcu, vec![("1".into(), pin)], None, false);
    }
    if let Some(reference) = aethelgard_ir::bench::switch_reference(spec) {
        b.used
            .claim(&reference)
            .map_err(|holder| collision(&reference, holder, EmitError::DuplicateReference))?;
        let gnd = b.ground();
        b.parts.push(Part {
            lib_id: SWITCH,
            reference,
            value: SWITCH_VALUE.to_owned(),
            footprint: SWITCH_FOOTPRINT.to_owned(),
            conns: BTreeMap::from([
                ("1".into(), Conn::Net(aethelgard_ir::NRST.to_owned())),
                ("2".into(), gnd),
            ]),
            note: None,
            owner: None,
            offboard: BTreeMap::new(),
            seat: None,
            dnp: false,
            beside: None,
        });
    }
    // `AET-WO-4300k` (9), Path B: the supervisor on `NRST`, its open-drain
    // output pulled up to the MCU's supply, its supply bypassed.
    // Its references are claimed with every declared one (`names::references`).
    if let Some(s) = &spec.mcu.reset_supervisor {
        power::supervisor(b, s, &spec.mcu.supply)?;
    }
    for t in spec.declared_test_points() {
        let conn = b.declared(&t.net);
        b.parts.push(Part {
            lib_id: TEST_POINT,
            reference: t.reference.clone(),
            value: "TestPoint".to_owned(),
            footprint: TEST_POINT_FOOTPRINT.to_owned(),
            conns: BTreeMap::from([("1".into(), conn)]),
            note: None,
            owner: None,
            offboard: BTreeMap::new(),
            seat: None,
            dnp: false,
            beside: None,
        });
    }
    Ok(())
}

/// Each declared connector, after every other part: a pin's net is drawn as
/// the rail it names (`GND` or a domain), or a label, or a no-connect when it
/// is `null`; the mounting pin goes to `GND` (`AET-WO-4300f` D3), or to a
/// declared power ground when the connector's pins name it and not `GND`
/// (`AET-WO-4415` g2, F24: the port's ground is then the power ground alone).
fn connectors(b: &mut Builder<'_>) -> Result<(), EmitError> {
    let spec = b.spec;
    for c in spec.declared_connectors() {
        // belt-and-suspenders: `validate` refuses a part not in the IR's
        // table (`UnknownConnectorPart`), and a tier-1 test maps every row.
        let (lib_id, footprint) = connector_library(&c.part).ok_or_else(|| {
            EmitError::Internal(format!("{}: no library entry for {}", c.reference, c.part))
        })?;
        let names = |net: &str| c.pins.iter().any(|p| p.net.as_deref() == Some(net));
        let mount = match aethelgard_ir::ground_split::net(spec) {
            Some(n1) if names(n1) && !names(GND) => b.rail(n1),
            _ => b.ground(),
        };
        let mut conns = BTreeMap::from([("MP".to_owned(), mount)]);
        let mut offboard = BTreeMap::new();
        for p in &c.pins {
            let conn = match p.net.as_deref() {
                None => Conn::NoConnect,
                Some(n) => b.declared(n),
            };
            conns.insert(p.pin.clone(), conn);
            if let Some(o) = &p.offboard {
                offboard.insert(p.pin.clone(), (o.capacitance_femtofarads, o.source.clone()));
            }
        }
        b.parts.push(Part {
            lib_id,
            reference: c.reference.clone(),
            value: c.part.clone(),
            footprint: footprint.to_owned(),
            conns,
            note: None,
            owner: None,
            offboard,
            seat: None,
            dnp: false,
            beside: None,
        });
    }
    Ok(())
}

/// A bus device's value: its symbol's `Value`.
fn symbol_value(lib_id: &str) -> Result<String, EmitError> {
    let sym = library::symbol(lib_id)?;
    Ok(sym.property("Value").unwrap_or("").to_owned())
}

/// The BOM's note on a part drawn but not fitted (`AET-WO-4300j` D7), its
/// whole note: no part the emitter marks `dnp` carries another.
pub const DNP: &str = "DNP";

pub struct BomRow {
    pub reference: String,
    pub value: String,
    pub footprint: String,
    pub symbol: String,
    pub note: String,
}

impl From<&Part> for BomRow {
    fn from(p: &Part) -> Self {
        BomRow {
            reference: p.reference.clone(),
            value: p.value.clone(),
            footprint: p.footprint.clone(),
            symbol: p.lib_id.to_owned(),
            note: if p.dnp {
                DNP.to_owned()
            } else {
                p.note.clone().unwrap_or_default()
            },
        }
    }
}

// ---- the sheet ----

fn at(x: i64, y: i64, angle: i64) -> Sx {
    Sx::List(vec![
        Sx::atom("at"),
        Sx::atom(mm(x)),
        Sx::atom(mm(y)),
        Sx::atom(angle.to_string()),
    ])
}

fn uuid_sx(key: &str) -> Sx {
    Sx::List(vec![Sx::atom("uuid"), Sx::str(uuid(key))])
}

fn effects(justify: Option<&str>) -> Sx {
    let mut v = vec![
        Sx::atom("effects"),
        Sx::List(vec![Sx::atom("font"), Sx::node("size", &["1.27", "1.27"])]),
    ];
    if let Some(j) = justify {
        let mut jv = vec![Sx::atom("justify")];
        jv.extend(j.split(' ').map(Sx::atom));
        v.push(Sx::List(jv));
    }
    Sx::List(v)
}

/// Outward from the body, schematic coordinates (Y down), from the pin's
/// library angle (from its point into the body, Y up).
fn outward(angle: i64) -> Result<(i64, i64), EmitError> {
    match angle.rem_euclid(360) {
        0 => Ok((-1, 0)),
        90 => Ok((0, 1)),
        180 => Ok((1, 0)),
        270 => Ok((0, -1)),
        a => Err(EmitError::Internal(format!(
            "pin angle {a} is not a multiple of 90"
        ))),
    }
}

struct Sheet<'a> {
    project: &'a str,
    /// A declared power ground, drawn with `GND`'s symbol (`AET-WO-4415` g2).
    power_ground: Option<&'a str>,
    root: String,
    syms: BTreeMap<&'static str, Sx>,
    items: Vec<Sx>,
    power: usize,
}

impl Sheet<'_> {
    fn instance(
        &mut self,
        lib_id: &'static str,
        reference: &str,
        value: &str,
        footprint: Option<&str>,
        pos: (i64, i64),
        key: &str,
    ) -> Result<(), EmitError> {
        let sym = self.syms[lib_id].clone();
        let mut v = vec![
            Sx::atom("symbol"),
            Sx::List(vec![Sx::atom("lib_id"), Sx::str(lib_id)]),
            at(pos.0, pos.1, 0),
            Sx::node("unit", &["1"]),
        ];
        for flag in ["exclude_from_sim", "in_bom", "on_board"] {
            let val = sym.child(flag).and_then(|f| f.arg(1)).unwrap_or("yes");
            // KiCad's test point symbol is in the BOM and its pad footprint is
            // not; parity refuses the pair, and a bare pad is bought by no one
            // (`AET-WO-1312`).
            let val = if lib_id == TEST_POINT && flag == "in_bom" {
                "no"
            } else {
                val
            };
            v.push(Sx::node(flag, &[val]));
        }
        v.push(Sx::node("dnp", &["no"]));
        v.push(uuid_sx(key));
        for prop in sym.children("property").filter(|p| !library::private(p)) {
            let name = prop.arg(1).unwrap_or("");
            let text = match name {
                "Reference" => reference.to_owned(),
                "Value" => value.to_owned(),
                "Footprint" => footprint
                    .map(str::to_owned)
                    .unwrap_or_else(|| prop.arg(2).unwrap_or("").to_owned()),
                _ => prop.arg(2).unwrap_or("").to_owned(),
            };
            let (px, py, pa) = match prop.child("at") {
                Some(a) => (
                    a.arg(1).and_then(sexpr::nm).unwrap_or(0),
                    a.arg(2).and_then(sexpr::nm).unwrap_or(0),
                    a.arg(3).and_then(|s| s.parse().ok()).unwrap_or(0),
                ),
                None => (0, 0, 0),
            };
            let mut p = vec![
                Sx::atom("property"),
                Sx::str(name),
                Sx::str(text),
                at(pos.0 + px, pos.1 - py, pa),
            ];
            p.extend(
                prop.items()
                    .iter()
                    .filter(|c| matches!(c.head(), Some("effects" | "hide")))
                    .cloned(),
            );
            v.push(Sx::List(p));
        }
        let mut numbers: Vec<String> = pins(&sym)
            .map_err(EmitError::Internal)?
            .into_iter()
            .map(|p| p.number)
            .collect();
        numbers.sort();
        numbers.dedup();
        for n in numbers {
            v.push(Sx::List(vec![
                Sx::atom("pin"),
                Sx::str(n.clone()),
                uuid_sx(&format!("{key}/pin/{n}")),
            ]));
        }
        v.push(Sx::List(vec![
            Sx::atom("instances"),
            Sx::List(vec![
                Sx::atom("project"),
                Sx::str(self.project),
                Sx::List(vec![
                    Sx::atom("path"),
                    Sx::str(format!("/{}", self.root)),
                    Sx::List(vec![Sx::atom("reference"), Sx::str(reference)]),
                    Sx::node("unit", &["1"]),
                ]),
            ]),
        ]));
        self.items.push(Sx::List(v));
        Ok(())
    }

    fn power_symbol(&mut self, rail: &str, pos: (i64, i64)) -> Result<(), EmitError> {
        self.power += 1;
        let r = format!("#PWR{:03}", self.power);
        let lib = if rail == GND || self.power_ground == Some(rail) {
            GND_SYMBOL
        } else {
            RAIL_SYMBOL
        };
        let key = format!("{}/power/{r}", self.project);
        self.instance(lib, &r, rail, None, pos, &key)
    }

    fn wire(&mut self, a: (i64, i64), b: (i64, i64), key: &str) {
        self.items.push(Sx::List(vec![
            Sx::atom("wire"),
            Sx::List(vec![
                Sx::atom("pts"),
                Sx::node("xy", &[&mm(a.0), &mm(a.1)]),
                Sx::node("xy", &[&mm(b.0), &mm(b.1)]),
            ]),
            Sx::List(vec![
                Sx::atom("stroke"),
                Sx::node("width", &["0"]),
                Sx::node("type", &["default"]),
            ]),
            uuid_sx(key),
        ]));
    }

    fn label(&mut self, text: &str, pos: (i64, i64), dir: (i64, i64), key: &str) {
        let (angle, justify) = match dir {
            (1, 0) => (0, "left bottom"),
            (-1, 0) => (180, "right bottom"),
            (0, -1) => (90, "left bottom"),
            _ => (270, "right bottom"),
        };
        self.items.push(Sx::List(vec![
            Sx::atom("label"),
            Sx::str(text),
            at(pos.0, pos.1, angle),
            Sx::node("fields_autoplaced", &["yes"]),
            effects(Some(justify)),
            uuid_sx(key),
        ]));
    }

    fn part(&mut self, part: &Part, pos: (i64, i64)) -> Result<(), EmitError> {
        let key = format!("{}/symbol/{}", self.project, part.reference);
        self.instance(
            part.lib_id,
            &part.reference,
            &part.value,
            Some(&part.footprint),
            pos,
            &key,
        )?;
        if part.dnp {
            // The instance writes `(dnp no)`; a part drawn but not fitted
            // says `yes` there (`AET-WO-4300j` D7). belt-and-suspenders: the
            // `ok_or_else` is unreachable, `instance` always writes it.
            let dnp = self
                .items
                .last_mut()
                .and_then(Sx::items_mut)
                .and_then(|v| v.iter_mut().find(|c| c.head() == Some("dnp")))
                .ok_or_else(|| {
                    EmitError::Internal(format!("{}: no `dnp` written", part.reference))
                })?;
            *dnp = Sx::node("dnp", &["yes"]);
        }
        let pins = pins(&self.syms[part.lib_id]).map_err(EmitError::Internal)?;
        for n in part.conns.keys() {
            if !pins.iter().any(|p| &p.number == n) {
                return Err(EmitError::Internal(format!(
                    "{}: `{}` has no pin {n}",
                    part.reference, part.lib_id
                )));
            }
        }
        let mut groups: BTreeMap<(i64, i64), Vec<&Pin>> = BTreeMap::new();
        for p in &pins {
            groups.entry(p.at).or_default().push(p);
        }
        for (pt, mut group) in groups {
            group.sort_by(|a, b| a.number.cmp(&b.number));
            let conns: Vec<(&str, &Conn)> = group
                .iter()
                .filter_map(|p| part.conns.get(&p.number).map(|c| (p.number.as_str(), c)))
                .collect();
            let first = group[0].number.as_str();
            let conn = match conns.first() {
                None => &Conn::NoConnect,
                Some((_, c)) => c,
            };
            if conns.iter().any(|(_, c)| c != &conn)
                || (!conns.is_empty() && conns.len() != group.len())
            {
                return Err(EmitError::Internal(format!(
                    "{}: stacked pins at one point disagree",
                    part.reference
                )));
            }
            let p = (pos.0 + pt.0, pos.1 - pt.1);
            let pkey = format!("{key}/pin/{first}");
            let dir = outward(group[0].angle)?;
            let end = (p.0 + dir.0 * STUB, p.1 + dir.1 * STUB);
            match conn {
                Conn::NoConnect => self.items.push(Sx::List(vec![
                    Sx::atom("no_connect"),
                    Sx::node("at", &[&mm(p.0), &mm(p.1)]),
                    uuid_sx(&format!("{pkey}/nc")),
                ])),
                Conn::Net(net) => {
                    self.wire(p, end, &format!("{pkey}/wire"));
                    self.label(net, end, dir, &format!("{pkey}/label"));
                }
                Conn::Rail(rail) => {
                    self.wire(p, end, &format!("{pkey}/wire"));
                    self.power_symbol(rail, end)?;
                }
            }
        }
        Ok(())
    }
}

/// A part's extent in sheet units around its origin: (min x, min y, max x,
/// max y), schematic Y down, stubs included.
fn extent(sym: &Sx) -> Result<(i64, i64, i64, i64), EmitError> {
    let pins = pins(sym).map_err(EmitError::Internal)?;
    let mut e = (0, 0, 0, 0);
    for p in pins {
        let (x, y) = (p.at.0, -p.at.1);
        e.0 = e.0.min(x - STUB);
        e.1 = e.1.min(y - STUB);
        e.2 = e.2.max(x + STUB);
        e.3 = e.3.max(y + STUB);
    }
    Ok(e)
}

fn snap(v: i64) -> i64 {
    v.div_euclid(GRID) * GRID
}

fn write_sheet(
    project: &str,
    parts: &[Part],
    rails: &BTreeSet<String>,
    power_ground: Option<&str>,
) -> Result<String, EmitError> {
    let root = uuid(&format!("{project}/root"));
    let mut ids: BTreeSet<&'static str> = parts.iter().map(|p| p.lib_id).collect();
    ids.extend([RAIL_SYMBOL, GND_SYMBOL, FLAG_SYMBOL]);
    let mut syms = BTreeMap::new();
    for id in ids {
        syms.insert(id, library::symbol(id)?);
    }
    let mut sheet = Sheet {
        project,
        power_ground,
        root: root.clone(),
        syms,
        items: Vec::new(),
        power: 0,
    };
    // A rail a `power_out` pin drives (an LDO's output) is driven already:
    // a `PWR_FLAG` there would be a second driver, which ERC refuses, so its
    // flag and the power symbol the flag sits on are left out (`AET-WO-4300d2`
    // D12; the parts' own power symbols still draw the rail).
    let mut driven = BTreeSet::new();
    for part in parts {
        for p in pins(&sheet.syms[part.lib_id]).map_err(EmitError::Internal)? {
            if p.etype == "power_out"
                && let Some(Conn::Rail(r)) = part.conns.get(&p.number)
            {
                driven.insert(r.clone());
            }
        }
    }
    // Flags: one row at the top, a power symbol and a PWR_FLAG on one point.
    let mut flags = 0;
    for rail in rails.iter().filter(|r| !driven.contains(*r)) {
        flags += 1;
        let pos = (GRID * 20 * flags, GRID * 10);
        sheet.power_symbol(rail, pos)?;
        let r = format!("#FLG{flags:03}");
        let key = format!("{project}/flag/{r}");
        sheet.instance(FLAG_SYMBOL, &r, "PWR_FLAG", None, pos, &key)?;
    }
    // Parts in reference order, in rows of cells sized to the largest part
    // but the MCU, which has a cell of its own on the left. A cell's margin
    // keeps every pin, stub and label point apart from every other part's.
    let mut sorted: Vec<&Part> = parts.iter().collect();
    sorted.sort_by(|a, b| a.reference.cmp(&b.reference));
    for w in sorted.windows(2) {
        if w[0].reference == w[1].reference {
            return Err(EmitError::DuplicateReference(w[0].reference.clone()));
        }
    }
    let margin = 8 * GRID;
    let top = GRID * 30;
    let mut cell = (0, 0);
    let mut extents = BTreeMap::new();
    for p in &sorted {
        let e = extent(&sheet.syms[p.lib_id])?;
        extents.insert(p.reference.clone(), e);
        if !p.lib_id.starts_with("MCU_") {
            cell.0 = cell.0.max(e.2 - e.0 + margin);
            cell.1 = cell.1.max(e.3 - e.1 + margin);
        }
    }
    let mut x0 = GRID * 20;
    for p in sorted.iter().filter(|p| p.lib_id.starts_with("MCU_")) {
        let e = extents[&p.reference];
        sheet.part(p, (snap(x0 - e.0), snap(top - e.1)))?;
        x0 += e.2 - e.0 + margin;
    }
    let per_row = 6;
    for (i, p) in sorted
        .iter()
        .filter(|p| !p.lib_id.starts_with("MCU_"))
        .enumerate()
    {
        let e = extents[&p.reference];
        let (cx, cy) = (
            x0 + cell.0 * (i as i64 % per_row),
            top + cell.1 * (i as i64 / per_row),
        );
        sheet.part(p, (snap(cx - e.0), snap(cy - e.1)))?;
    }
    let mut lib = vec![Sx::atom("lib_symbols")];
    lib.extend(sheet.syms.values().cloned());
    let mut out = vec![
        Sx::atom("kicad_sch"),
        Sx::node("version", &[VERSION]),
        Sx::List(vec![Sx::atom("generator"), Sx::str("aethelgard")]),
        Sx::List(vec![
            Sx::atom("generator_version"),
            Sx::str(env!("CARGO_PKG_VERSION")),
        ]),
        Sx::List(vec![Sx::atom("uuid"), Sx::str(root)]),
        Sx::List(vec![Sx::atom("paper"), Sx::str("A0")]),
        Sx::List(vec![
            Sx::atom("title_block"),
            Sx::List(vec![Sx::atom("title"), Sx::str(project)]),
        ]),
        Sx::List(lib),
    ];
    out.extend(sheet.items);
    out.push(Sx::List(vec![
        Sx::atom("sheet_instances"),
        Sx::List(vec![
            Sx::atom("path"),
            Sx::str("/"),
            Sx::List(vec![Sx::atom("page"), Sx::str("1")]),
        ]),
    ]));
    Ok(sexpr::write(&Sx::List(out)))
}

#[cfg(test)]
mod tests {
    #[test]
    fn capacitor_values_read_as_the_emitter_writes_them() {
        use super::picofarads;
        assert_eq!(picofarads("100n"), Some(100_000));
        assert_eq!(picofarads("2u2"), Some(2_200_000));
        assert_eq!(picofarads("10p"), Some(10));
        for bad in ["", "n", "100", "1x", "1n5n", "1.5n", "1u2345"] {
            assert_eq!(picofarads(bad), None, "{bad}");
        }
    }

    use super::*;

    /// `AET-WO-4432` (4): Sentinel-03, the one committed specification with
    /// a fan-out cap (the writer reads its board back for the cap only
    /// then), named [`crate::pcb::tests::UNREADABLE`], with `fab_tolerances`
    /// (ruled: the capacitance ladder) or without, and with its fan-out cap
    /// or without (then the writer's one read-back is the stitch finder's,
    /// before the plant is put in, and `emit`'s stitch notes read it).
    fn unreadable(ruled: bool, capped: bool) -> Result<Emission, EmitError> {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../examples/sentinel-03.json"
        );
        let mut v: serde_json::Value =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        v["project_name"] = crate::pcb::tests::UNREADABLE.into();
        if !capped {
            for d in v["voltage_domains"].as_array_mut().unwrap() {
                d.as_object_mut().unwrap().remove("fanout_max_um");
            }
        }
        if !ruled {
            v["board"]["stackup"]
                .as_object_mut()
                .unwrap()
                .remove("fab_tolerances")
                .unwrap();
        }
        let spec: aethelgard_ir::Specification = serde_json::from_value(v).unwrap();
        let table = aethelgard_svd_hal::pin_table(&spec.mcu.part).unwrap();
        let solved = aethelgard_ir::solve(&spec, &table, &"0".repeat(64)).unwrap();
        emit(&spec, &solved, &table)
    }

    /// The refusal `emit` must give a board carrying the planted item: the
    /// reader's own, by its kind, naming the item.
    fn refused_by_the_plant(e: &Result<Emission, EmitError>) -> bool {
        matches!(e, Err(EmitError::ReadBack(r)) if r.message.contains(crate::pcb::tests::PLANTED))
    }

    /// `AET-WO-4432` (4): a board the fan-out's read-back refuses
    /// (`write_placed_at`'s `map_err(EmitError::ReadBack)`, the unruled
    /// path) is refused by the reader's reason.
    #[test]
    fn the_fan_out_s_read_back_refusal_refuses_the_board() {
        let e = unreadable(false, true);
        assert!(refused_by_the_plant(&e), "{:?}", e.err());
    }

    /// `AET-WO-4432` (3): a board `emit`'s stitch notes cannot read back
    /// (`emit_moved`'s `stitch_notes(..).map_err(EmitError::ReadBack)`) is
    /// refused by the reader's reason, never passed with no notes.
    #[test]
    fn the_stitch_notes_read_back_refusal_refuses_the_board() {
        let e = unreadable(false, false);
        assert!(refused_by_the_plant(&e), "{:?}", e.err());
    }

    /// `AET-WO-4432` (4): on the capacitance ladder, each rung's board the
    /// fan-out's read-back refuses refuses the ladder by that reason
    /// (`laddered`'s `rung_board(..)?`), never counted as not routed.
    #[test]
    fn a_rung_s_read_back_refusal_refuses_the_ladder() {
        let e = unreadable(true, true);
        assert!(refused_by_the_plant(&e), "{:?}", e.err());
    }

    /// `AET-WO-4430` (2): a rung whose board its own read-back refused
    /// refuses the ladder by that reason; a rung that did not route is kept
    /// aside as before, the ladder's refusal only if no rung routes.
    #[test]
    fn a_rung_whose_board_does_not_read_back_refuses_the_ladder_by_its_reason() {
        let refused = crate::extract::Refused {
            kind: "BoardMalformed",
            id: None,
            message: "planted".into(),
        };
        let mut first = None;
        assert_eq!(
            rung_board(Err(EmitError::ReadBack(refused.clone())), &mut first),
            Err(EmitError::ReadBack(refused))
        );
        assert_eq!(first, None);
        let unrouted = EmitError::Internal("planted: not routed".into());
        assert_eq!(rung_board(Err(unrouted.clone()), &mut first), Ok(None));
        assert_eq!(first, Some(unrouted));
        assert_eq!(rung_board(Ok("b".into()), &mut first), Ok(Some("b".into())));
    }

    /// `AET-WO-4300j` D7: a part drawn but not fitted is `(dnp yes)` on the
    /// sheet and noted `DNP` in the BOM; a fitted one is `(dnp no)` with its
    /// own note.
    #[test]
    fn a_dnp_part_is_dnp_on_the_sheet_and_in_the_bom() {
        let r = |reference: &str, dnp: bool| Part {
            lib_id: R,
            reference: reference.into(),
            value: "0".into(),
            footprint: "Resistor_SMD:R_0402_1005Metric".into(),
            conns: BTreeMap::from([
                ("1".into(), Conn::Net("MOTOR1".into())),
                ("2".into(), Conn::Net("MOTOR1_PD".into())),
            ]),
            note: None,
            owner: None,
            offboard: BTreeMap::new(),
            seat: None,
            dnp,
            beside: None,
        };
        let parts = [r("R1", true), r("R2", false)];
        let sheet = write_sheet("p", &parts, &BTreeSet::new(), None).unwrap();
        let tree = crate::strict::schematic(&sheet).unwrap();
        let dnp: BTreeMap<String, String> = tree
            .root()
            .all("symbol")
            .filter_map(|s| {
                let reference = s.field("Reference").ok()??.to_owned();
                let d = s.one("dnp").ok()??.arg(1)?.to_owned();
                Some((reference, d))
            })
            .collect();
        assert_eq!(
            dnp,
            BTreeMap::from([("R1".into(), "yes".into()), ("R2".into(), "no".into())])
        );
        let notes: Vec<String> = parts.iter().map(|p| BomRow::from(p).note).collect();
        assert_eq!(notes, ["DNP", ""]);
    }

    /// `AET-WO-1311` §1.5 (`4200` F12): each address takes the strap the
    /// datasheet gives it, by the parts table's order, pinned here so a
    /// reordered row fails; a count that disagrees, or an address the row
    /// does not offer, is refused.
    #[test]
    fn a_strap_follows_the_parts_tables_addresses() {
        let device = |part: &str, address: u8| aethelgard_ir::I2cDevice {
            reference: "U9".into(),
            part: part.into(),
            supply: "VDD_3V3".into(),
            bus: "B".into(),
            address,
            pin_capacitance: None,
        };
        let to = |n: &str| Conn::Net(n.into());
        let bme = [to("GND"), to("VDDIO")];
        assert_eq!(strapped(&device("BME280", 0x76), &bme).unwrap(), to("GND"));
        assert_eq!(
            strapped(&device("BME280", 0x77), &bme).unwrap(),
            to("VDDIO")
        );
        let tmp = [to("GND"), to("V+"), to("SDA"), to("SCL")];
        for (address, want) in [(0x48, "GND"), (0x49, "V+"), (0x4A, "SDA"), (0x4B, "SCL")] {
            assert_eq!(
                strapped(&device("TMP117", address), &tmp).unwrap(),
                to(want)
            );
        }
        let e = strapped(&device("TMP117", 0x48), &tmp[..3]).unwrap_err();
        assert!(
            e.to_string()
                .contains("lists 4 addresses, and the emitter draws 3"),
            "{e}"
        );
        let e = strapped(&device("BME280", 0x48), &bme).unwrap_err();
        assert_eq!(e.kind(), "UnsupportedAddress");
        assert!(e.to_string().contains("118 (0x76), 119 (0x77)"), "{e}");
    }

    /// No I2C address of any parts-table row is written in this file: the
    /// table is the one list (`AET-WO-1311` §1.5).
    #[test]
    fn the_emitter_keeps_no_copy_of_an_address() {
        let code = include_str!("schematic.rs");
        let code = &code[..code.find("#[cfg(test)]").unwrap()];
        let table = aethelgard_ir::parts::table().unwrap();
        let mut checked = 0;
        for part in table.parts() {
            if let aethelgard_ir::parts::Bus::I2c { addresses } = &part.bus {
                for a in addresses {
                    for text in [format!("{a:#04x}"), format!("{a:#04X}"), format!("{a} (")] {
                        assert!(!code.contains(&text), "{}: {text}", part.part);
                    }
                    checked += 1;
                }
            }
        }
        assert!(checked >= 6, "{checked}");
    }

    /// `AET-WO-1319`: each row's footprint is its symbol's own. For a bus
    /// row that is the footprint it was drawn on before the table, which
    /// read the symbol's; a pin row's was a literal already, and this adds
    /// the constraint that it agrees with its symbol.
    #[test]
    fn each_arms_footprint_is_its_symbols() {
        for a in arms::ARMS {
            let sym = library::symbol(a.symbol).unwrap();
            assert_eq!(sym.property("Footprint"), Some(a.footprint), "{}", a.part);
        }
    }

    #[test]
    fn resistances_read_as_schematics_write_them() {
        assert_eq!(ohms(2200), "2k2");
        assert_eq!(ohms(4700), "4k7");
        assert_eq!(ohms(10_000), "10k");
        assert_eq!(ohms(330), "330");
        assert_eq!(ohms(1_000_000), "1M");
        assert_eq!(ohms(1_500_000), "1M5");
        assert_eq!(ohms(1_050), "1k05");
    }

    #[test]
    fn uuids_are_version_8_and_a_function_of_the_key() {
        let a = uuid("p/symbol/R1");
        assert_eq!(a, uuid("p/symbol/R1"));
        assert_ne!(a, uuid("p/symbol/R2"));
        assert_eq!(a.len(), 36);
        assert_eq!(&a[14..15], "8");
        assert!(matches!(&a[19..20], "8" | "9" | "a" | "b"));
    }

    /// The MCU row's support pins (ST's pin data) and KiCad's symbol agree,
    /// pin for pin, and the row covers every supply, ground, reset, boot and
    /// regulator pin the symbol has (`AET-WO-4300g`).
    #[test]
    fn the_mcu_rows_support_pins_are_the_symbols() {
        let sym = library::symbol("MCU_ST_STM32H7:STM32H753ZITx").unwrap();
        let pins = pins(&sym).unwrap();
        assert_eq!(pins.len(), 144);
        let row = support::row("STM32H753ZITx").unwrap();
        let mut covered = BTreeSet::new();
        for (group, numbers) in &row.pins {
            let name = match group.as_str() {
                "VDD33USB" => "VDD33_USB",
                "SWDIO" => "PA13",
                "SWCLK" => "PA14",
                "OSC_IN" => "PH0",
                "OSC_OUT" => "PH1",
                g => g,
            };
            for n in numbers {
                let p = pins.iter().find(|p| &p.number == n).unwrap();
                assert_eq!(p.name, name, "pin {n} of {group}");
                covered.insert(n.clone());
            }
        }
        let special = |n: &str| {
            [
                "VDD", "VSS", "VBAT", "VREF", "VCAP", "NRST", "BOOT0", "PDR_ON",
            ]
            .iter()
            .any(|s| n.starts_with(s))
        };
        for p in pins.iter().filter(|p| special(&p.name)) {
            assert!(covered.contains(&p.number), "{} ({})", p.number, p.name);
        }
        let vcap: Vec<&str> = row
            .group("VCAP")
            .iter()
            .map(|n| pins.iter().find(|p| &p.number == n).unwrap().etype.as_str())
            .collect();
        assert_eq!(vcap, ["power_out", "power_out"]);
    }

    #[test]
    fn device_pin_numbers_match_their_symbols() {
        for (id, expect) in [
            (
                "Sensor:BME280",
                vec![
                    ("1", "GND"),
                    ("2", "CSB"),
                    ("3", "SDI"),
                    ("4", "SCK"),
                    ("5", "SDO"),
                    ("6", "VDDIO"),
                    ("7", "GND"),
                    ("8", "VDD"),
                ],
            ),
            (
                "Sensor_Temperature:TMP117xxDRV",
                vec![
                    ("1", "SCL"),
                    ("2", "GND"),
                    ("3", "ALERT"),
                    ("4", "ADD0"),
                    ("5", "V+"),
                    ("6", "SDA"),
                ],
            ),
            (
                "Memory_Flash:W25Q32JVSS",
                vec![
                    ("1", "~{CS}"),
                    ("2", "DO/IO_{1}"),
                    ("3", "~{WP}/IO_{2}"),
                    ("4", "GND"),
                    ("5", "DI/IO_{0}"),
                    ("6", "CLK"),
                    ("7", "~{HOLD}/~{RESET}/IO_{3}"),
                    ("8", "VCC"),
                ],
            ),
        ] {
            let sym = library::symbol(id).unwrap();
            let mut got: Vec<(String, String)> = pins(&sym)
                .unwrap()
                .into_iter()
                .map(|p| (p.number, p.name))
                .collect();
            got.sort();
            let want: Vec<(String, String)> = expect
                .iter()
                .map(|(n, m)| ((*n).into(), (*m).into()))
                .collect();
            assert_eq!(got, want, "{id}");
        }
    }

    #[test]
    fn the_connector_table_and_the_vendored_files_agree() {
        use aethelgard_ir::connectors::{PARTS, Series};
        for row in PARTS.iter() {
            let (sym_id, fp_id) = connector_library(row.name)
                .unwrap_or_else(|| panic!("{} has no connector_library mapping", row.name));
            let mut want: Vec<String> = (1..=row.pins).map(|i| i.to_string()).collect();
            want.push("MP".into());
            want.sort();
            let mut got: Vec<String> = pins(&library::symbol(sym_id).unwrap())
                .unwrap()
                .into_iter()
                .map(|p| p.number)
                .collect();
            got.sort();
            assert_eq!(
                got, want,
                "{}: symbol pins differ from 1..N plus MP",
                row.name
            );
            let fp = library::footprint(fp_id).unwrap();
            let mut pads: Vec<String> = fp
                .children("pad")
                .map(|p| p.arg(1).unwrap_or("").to_owned())
                .collect();
            pads.sort();
            let mut want_pads = want.clone();
            want_pads.push("MP".into());
            want_pads.sort();
            assert_eq!(
                pads, want_pads,
                "{}: footprint pads differ from 1..N plus two MP",
                row.name
            );
            let pitch = match row.series {
                Series::JstGh => "P1.25mm",
                Series::JstSh => "P1.00mm",
            };
            assert!(
                fp_id.contains(pitch),
                "{}: footprint name lacks the series pitch {pitch}",
                row.name
            );
            assert!(
                fp_id.contains(row.name),
                "{}: footprint name lacks the part name",
                row.name
            );
            assert!(
                is_connector(&Part {
                    lib_id: sym_id,
                    reference: "J1".into(),
                    value: row.name.into(),
                    footprint: fp_id.into(),
                    conns: Default::default(),
                    note: None,
                    owner: None,
                    offboard: Default::default(),
                    seat: None,
                    dnp: false,
                    beside: None,
                }),
                "{}: its symbol is not recognised as a connector",
                row.name
            );
        }
        assert!(
            connector_library("SM05B-GHS-TB").is_none(),
            "a name not in PARTS has a mapping"
        );
        assert!(
            connector_library("").is_none(),
            "the empty name has a mapping"
        );
    }
}

#[cfg(test)]
mod ladder_tests {
    use super::*;

    fn f(net: &str, c: u64, max: u64) -> Figure {
        (net.into(), c, max)
    }

    /// The fitting rung whose smallest margin is largest is chosen, with
    /// that margin's net; a tie goes to the earlier rung; a rung over any
    /// bound is never chosen, however good its other nets; an unrouted rung
    /// is skipped. Margins are fractions of each net's own bound.
    #[test]
    fn the_ladder_chooses_the_largest_smallest_margin_among_fitting_rungs() {
        // rung 0: 10 % on A; rung 1: over on B; rung 2: unrouted;
        // rung 3: 20 % on B (2 of 10), rung 4: 20 % on A (20 of 100), a tie
        let r0 = [f("A", 90, 100), f("B", 5, 10)];
        let r1 = [f("A", 10, 100), f("B", 11, 10)];
        let r3 = [f("A", 50, 100), f("B", 8, 10)];
        let r4 = [f("A", 80, 100), f("B", 1, 10)];
        let rungs = [
            Some(&r0[..]),
            Some(&r1[..]),
            None,
            Some(&r3[..]),
            Some(&r4[..]),
        ];
        assert_eq!(
            choose(&rungs),
            Choice::Fits {
                rung: 3,
                smallest: Some(f("B", 8, 10))
            }
        );
        // exactly at the bound fits
        let at = [f("A", 100, 100)];
        assert_eq!(
            choose(&[Some(&at[..])]),
            Choice::Fits {
                rung: 0,
                smallest: Some(f("A", 100, 100))
            }
        );
        // a rung with no bounded net fits, nothing nearest
        let none: [Figure; 0] = [];
        assert_eq!(
            choose(&[Some(&r1[..]), Some(&none[..])]),
            Choice::Fits {
                rung: 1,
                smallest: None
            }
        );
    }

    /// No rung fitting: every net over its bound at the rung that came
    /// nearest (its worst net least over), and only those; none routed:
    /// unrouted.
    #[test]
    fn the_ladder_refuses_with_the_nearest_rungs_overs() {
        let far = [f("A", 300, 100), f("B", 11, 10)];
        let near = [f("A", 120, 100), f("B", 11, 10), f("C", 1, 10)];
        assert_eq!(
            choose(&[Some(&far[..]), Some(&near[..])]),
            Choice::Over(vec![f("A", 120, 100), f("B", 11, 10)])
        );
        assert_eq!(choose(&[None, None]), Choice::Unrouted);
    }
}

#[cfg(test)]
mod ladder_record_4310 {
    use super::{LADDER_RECORD, parse_ladder_record};

    /// `AET-WO-4310` (4): the record names a rung and a pour step the ladder
    /// has, `none` for a board with no buck, and nothing else.
    #[test]
    fn a_ladder_record_reads_back_and_anything_else_is_refused() {
        assert_eq!(
            parse_ladder_record(&format!("{LADDER_RECORD} rung 7 pour_step 1")),
            Ok((7, Some(1)))
        );
        assert_eq!(
            parse_ladder_record(&format!("{LADDER_RECORD} rung 0 pour_step none")),
            Ok((0, None))
        );
        // the ladder's last step, which it tries and records, and the square
        // each step prices, as `emit` and `extract` report it (`AET-WO-4432`)
        let squares: Vec<_> = (0..=crate::route::POUR_STEPS.len() + 1)
            .map(crate::route::pour_square_permille)
            .collect();
        assert_eq!(
            squares,
            [
                None,
                Some(1_000),
                Some(1_250),
                Some(1_500),
                Some(1_750),
                None
            ]
        );
        assert_eq!(
            parse_ladder_record(&format!("{LADDER_RECORD} rung 7 pour_step 4")),
            Ok((7, Some(4)))
        );
        for bad in [
            "".to_owned(),
            format!("{LADDER_RECORD} rung 8 pour_step 0"),
            format!("{LADDER_RECORD} rung 7 pour_step 5"),
            format!("{LADDER_RECORD} rung 07 pour_step 1"),
            format!("{LADDER_RECORD} rung 7 pour_step 1 extra"),
            format!("{LADDER_RECORD} rung -1 pour_step 1"),
            format!("{LADDER_RECORD}  rung 7 pour_step 1"),
            "aethelgard other rung 7 pour_step 1".to_owned(),
        ] {
            assert!(parse_ladder_record(&bad).is_err(), "{bad:?}");
        }
    }
}
