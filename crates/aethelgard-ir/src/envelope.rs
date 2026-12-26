//! The board's mechanical envelope (`AET-WO-1325`, roadmap §7.1, Scotty
//! 2026-11-28): an exact rectangular outline, mounting holes, parts fixed in
//! place, and keep-out rectangles, as one optional key, `board.envelope`.
//!
//! **Optional, at the current version, with no bump** (architect,
//! 2026-12-25T06:45Z): a specification that declares no envelope is judged
//! exactly as before (`RUL-14`, 2026-11-17). Declared, it adds only what it
//! names and relaxes nothing.
//!
//! **Units and frame:** micrometres (`AET-WO-4100` D8), measured from the
//! outline's top-left corner, X right and Y down, as KiCad's board file runs.
//!
//! What needs no footprint is refused here, by name (`INV-06`). What needs
//! one (a fixed part's courtyard off the board, on a hole's keep-out or on
//! another fixed part; an outline too small for the parts) is the emitter's
//! to judge, as [`crate::board::Board::validate`] leaves `max_outline_um`'s
//! fit to it.

use std::collections::BTreeSet;
use std::fmt;

use serde::de::value::MapAccessDeserializer;
use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::board::{MAX_OUTLINE_UM, OutlineBound, copper_names, present};

/// Copper to the outline: KiCad 10.0.7's board default under the gate's
/// project (measured: "board setup constraints edge clearance 0.5000 mm"),
/// which a hole's pad keeps as every pad does (the router's `EDGE_NM`).
pub const EDGE_CLEARANCE_UM: u32 = 500;

/// The mounting holes this engine draws: KiCad 10.0.7's plated
/// `MountingHole_<drill>_<screw>_Pad` footprints, by drill, with each pad's
/// radius (measured from the footprints in the pinned image: the pad's
/// diameter is twice its drill on all three).
pub const MOUNTING_HOLES: [MountingHoleRow; 3] = [
    MountingHoleRow {
        drill_um: 2200,
        pad_radius_um: 2200,
        footprint: "MountingHole:MountingHole_2.2mm_M2_Pad",
    },
    MountingHoleRow {
        drill_um: 2700,
        pad_radius_um: 2700,
        footprint: "MountingHole:MountingHole_2.7mm_M2.5_Pad",
    },
    MountingHoleRow {
        drill_um: 3200,
        pad_radius_um: 3200,
        footprint: "MountingHole:MountingHole_3.2mm_M3_Pad",
    },
];

/// One drawable mounting hole.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MountingHoleRow {
    pub drill_um: u32,
    pub pad_radius_um: u32,
    pub footprint: &'static str,
}

/// The row of a declared drill, if this engine draws one.
pub fn mounting_hole_row(drill_um: u32) -> Option<&'static MountingHoleRow> {
    MOUNTING_HOLES.iter().find(|r| r.drill_um == drill_um)
}

/// `board.envelope`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, remote = "Self")]
pub struct Envelope {
    /// The board's outline, exactly: its width and height.
    pub outline_um: OutlineBound,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub mounting_holes: Option<Vec<MountingHole>>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub fixed_parts: Option<Vec<FixedPart>>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub keep_outs: Option<Vec<KeepOut>>,
}

/// A plated mounting hole with no net, and the disc around it that no other
/// copper and no part may enter, on every layer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, remote = "Self")]
pub struct MountingHole {
    /// `H<n>`: KiCad's prefix for a mounting hole, which no other part uses.
    pub reference: String,
    pub x_um: u32,
    pub y_um: u32,
    pub drill_um: u32,
    /// The keep-out disc's radius, at least the pad's.
    pub keep_out_um: u32,
}

/// A part the placer does not move: its footprint's origin, its turn, its
/// side.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, remote = "Self")]
pub struct FixedPart {
    pub reference: String,
    pub x_um: u32,
    pub y_um: u32,
    /// 0, 90, 180 or 270 degrees, as KiCad turns a footprint.
    pub rotation: u16,
    pub side: Side,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Front,
    /// Declarable, and refused: nothing here models a part on the back.
    Back,
}

/// A rectangle no track, via or pad may enter on any layer it names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, remote = "Self")]
pub struct KeepOut {
    pub x0_um: u32,
    pub y0_um: u32,
    pub x1_um: u32,
    pub y1_um: u32,
    /// Copper layers, by KiCad's names, each once.
    pub layers: Vec<String>,
}

impl Envelope {
    pub fn holes(&self) -> &[MountingHole] {
        self.mounting_holes.as_deref().unwrap_or_default()
    }

    pub fn fixed(&self) -> &[FixedPart] {
        self.fixed_parts.as_deref().unwrap_or_default()
    }

    pub fn keep_outs(&self) -> &[KeepOut] {
        self.keep_outs.as_deref().unwrap_or_default()
    }
}

/// Why an envelope cannot hold, each by name and path.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{path}`: {message}")]
pub struct EnvelopeRefusal {
    pub kind: EnvelopeKind,
    pub path: String,
    /// The reference it names, where it names one.
    pub id: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnvelopeKind {
    /// The outline's width or height is 0 or above [`MAX_OUTLINE_UM`].
    OutlineExactBound,
    /// The outline is larger than `board.max_outline_um` allows.
    OutlineExactOverBound,
    /// A hole's, a fixed part's or a keep-out's place is off the outline.
    EnvelopeOffBoard,
    /// A drill no row of [`MOUNTING_HOLES`] draws.
    MountingDrillUnsupported,
    /// A hole's keep-out disc smaller than its pad.
    MountingKeepOutUnderPad,
    /// Two holes' keep-out discs overlap.
    MountingKeepOutsOverlap,
    /// A hole's reference that is not `H<n>`, repeated, or another part's.
    MountingReference,
    /// A fixed part that names no declared part, or names one twice.
    FixedPartUnknown,
    /// A rotation that is not 0, 90, 180 or 270.
    FixedPartRotation,
    /// `side: "back"`.
    FixedPartSideUnsupported,
    /// A keep-out with no area, or whose layers are empty, repeated, or not
    /// the stackup's copper.
    KeepOutShape,
}

impl EnvelopeKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::OutlineExactBound => "OutlineExactBound",
            Self::OutlineExactOverBound => "OutlineExactOverBound",
            Self::EnvelopeOffBoard => "EnvelopeOffBoard",
            Self::MountingDrillUnsupported => "MountingDrillUnsupported",
            Self::MountingKeepOutUnderPad => "MountingKeepOutUnderPad",
            Self::MountingKeepOutsOverlap => "MountingKeepOutsOverlap",
            Self::MountingReference => "MountingReference",
            Self::FixedPartUnknown => "FixedPartUnknown",
            Self::FixedPartRotation => "FixedPartRotation",
            Self::FixedPartSideUnsupported => "FixedPartSideUnsupported",
            Self::KeepOutShape => "KeepOutShape",
        }
    }
}

fn refuse(kind: EnvelopeKind, path: String, id: Option<&str>, message: String) -> EnvelopeRefusal {
    EnvelopeRefusal {
        kind,
        path,
        id: id.map(str::to_owned),
        message,
    }
}

impl Envelope {
    /// The refusals that need only the board section, in document order:
    /// the outline, each hole, each fixed part's place and side, each
    /// keep-out. `max` is `board.max_outline_um`; `copper_layers` the count.
    pub fn validate(
        &self,
        max: Option<OutlineBound>,
        copper_layers: u8,
    ) -> Result<(), EnvelopeRefusal> {
        use EnvelopeKind as K;
        const AT: &str = "board.envelope";
        let o = self.outline_um;
        for (value, axis) in [(o.width, "width"), (o.height, "height")] {
            if value == 0 || value > MAX_OUTLINE_UM {
                return Err(refuse(
                    K::OutlineExactBound,
                    format!("{AT}.outline_um.{axis}"),
                    None,
                    format!("{value} um; an outline is from 1 to {MAX_OUTLINE_UM} um"),
                ));
            }
        }
        if let Some(m) = max
            && (o.width > m.width || o.height > m.height)
        {
            return Err(refuse(
                K::OutlineExactOverBound,
                format!("{AT}.outline_um"),
                None,
                format!(
                    "{} x {} um, larger than board.max_outline_um's {} x {} um",
                    o.width, o.height, m.width, m.height
                ),
            ));
        }
        let (w, h) = (u64::from(o.width), u64::from(o.height));
        let inside = |x: u32, y: u32| u64::from(x) <= w && u64::from(y) <= h;
        let holes = self.holes();
        for (i, hole) in holes.iter().enumerate() {
            let path = format!("{AT}.mounting_holes[{i}]");
            let id = Some(hole.reference.as_str());
            let Some(row) = mounting_hole_row(hole.drill_um) else {
                return Err(refuse(
                    K::MountingDrillUnsupported,
                    format!("{path}.drill_um"),
                    id,
                    format!(
                        "a drill of {} um; this engine draws mounting holes of {} um only",
                        hole.drill_um,
                        MOUNTING_HOLES.map(|r| r.drill_um.to_string()).join(", ")
                    ),
                ));
            };
            if hole.keep_out_um < row.pad_radius_um {
                return Err(refuse(
                    K::MountingKeepOutUnderPad,
                    format!("{path}.keep_out_um"),
                    id,
                    format!(
                        "{} um, inside the hole's own pad ({} um radius)",
                        hole.keep_out_um, row.pad_radius_um
                    ),
                ));
            }
            // The pad is copper, so it keeps the edge clearance too
            // (adversarial: a keep-out touching the edge left an M3 pad
            // 0.3 mm from it, and `check drc` refused the board).
            let r = u64::from(hole.keep_out_um.max(row.pad_radius_um + EDGE_CLEARANCE_UM));
            let (x, y) = (u64::from(hole.x_um), u64::from(hole.y_um));
            if x < r || y < r || x + r > w || y + r > h {
                return Err(refuse(
                    K::EnvelopeOffBoard,
                    path,
                    id,
                    format!(
                        "the keep-out disc, or the pad and its edge clearance, of {r} um round ({x}, {y}) um leaves the {w} x {h} um outline"
                    ),
                ));
            }
        }
        for (i, a) in holes.iter().enumerate() {
            for (j, b) in holes.iter().enumerate().skip(i + 1) {
                let dx = i128::from(a.x_um) - i128::from(b.x_um);
                let dy = i128::from(a.y_um) - i128::from(b.y_um);
                let reach = i128::from(a.keep_out_um) + i128::from(b.keep_out_um);
                if dx * dx + dy * dy < reach * reach {
                    return Err(refuse(
                        K::MountingKeepOutsOverlap,
                        format!("{AT}.mounting_holes[{j}]"),
                        Some(&b.reference),
                        format!(
                            "its keep-out disc overlaps `{}`'s (mounting_holes[{i}])",
                            a.reference
                        ),
                    ));
                }
            }
        }
        for (i, f) in self.fixed().iter().enumerate() {
            let path = format!("{AT}.fixed_parts[{i}]");
            let id = Some(f.reference.as_str());
            if !matches!(f.rotation, 0 | 90 | 180 | 270) {
                return Err(refuse(
                    K::FixedPartRotation,
                    format!("{path}.rotation"),
                    id,
                    format!("{} degrees; a part turns by 0, 90, 180 or 270", f.rotation),
                ));
            }
            if f.side == Side::Back {
                return Err(refuse(
                    K::FixedPartSideUnsupported,
                    format!("{path}.side"),
                    id,
                    "every part of this engine's boards is on the front; a part on the back is not modelled".into(),
                ));
            }
            if !inside(f.x_um, f.y_um) {
                return Err(refuse(
                    K::EnvelopeOffBoard,
                    path,
                    id,
                    format!(
                        "its origin ({}, {}) um is off the {w} x {h} um outline",
                        f.x_um, f.y_um
                    ),
                ));
            }
        }
        let copper = copper_names(copper_layers);
        for (i, k) in self.keep_outs().iter().enumerate() {
            let path = format!("{AT}.keep_outs[{i}]");
            if k.x0_um >= k.x1_um || k.y0_um >= k.y1_um {
                return Err(refuse(
                    K::KeepOutShape,
                    path,
                    None,
                    "a keep-out runs from (x0, y0) to (x1, y1), with x0 < x1 and y0 < y1".into(),
                ));
            }
            if !inside(k.x1_um, k.y1_um) {
                return Err(refuse(
                    K::EnvelopeOffBoard,
                    path,
                    None,
                    format!(
                        "its corner ({}, {}) um is off the {w} x {h} um outline",
                        k.x1_um, k.y1_um
                    ),
                ));
            }
            let mut seen = BTreeSet::new();
            if k.layers.is_empty() {
                return Err(refuse(
                    K::KeepOutShape,
                    format!("{path}.layers"),
                    None,
                    "a keep-out names at least one copper layer".into(),
                ));
            }
            for (l, layer) in k.layers.iter().enumerate() {
                if !copper.contains(layer) || !seen.insert(layer.as_str()) {
                    return Err(refuse(
                        K::KeepOutShape,
                        format!("{path}.layers[{l}]"),
                        None,
                        format!(
                            "`{layer}` is not one of the stackup's copper layers ({}), or is named twice",
                            copper.join(", ")
                        ),
                    ));
                }
            }
        }
        Ok(())
    }

    /// The refusals that need the whole specification (step 28): each hole's
    /// reference is `H<n>`, once, and no declared part's; each fixed part is
    /// a part the specification declares (`declared`, with the MCU's and the
    /// reset switch's references), once.
    pub fn validate_references(&self, declared: &[String]) -> Result<(), EnvelopeRefusal> {
        use EnvelopeKind as K;
        let key = crate::names::reference_key;
        let parts: BTreeSet<String> = declared.iter().map(|r| key(r)).collect();
        let mut holes = BTreeSet::new();
        for (i, hole) in self.holes().iter().enumerate() {
            let r = hole.reference.as_str();
            let numbered = r.strip_prefix('H').is_some_and(|n| {
                n.starts_with(|c: char| ('1'..='9').contains(&c))
                    && n.chars().all(|c| c.is_ascii_digit())
            });
            let why = if !numbered {
                Some("a mounting hole is `H<n>`, n from 1 with no leading zero")
            } else if parts.contains(&key(r)) {
                Some("another part of the specification has this reference")
            } else if !holes.insert(key(r)) {
                Some("two mounting holes have this reference")
            } else {
                None
            };
            if let Some(why) = why {
                return Err(refuse(
                    K::MountingReference,
                    format!("board.envelope.mounting_holes[{i}].reference"),
                    Some(r),
                    why.into(),
                ));
            }
        }
        let mut fixed = BTreeSet::new();
        for (i, f) in self.fixed().iter().enumerate() {
            let k = key(&f.reference);
            let why = if !parts.contains(&k) {
                Some("names no part the specification declares")
            } else if !fixed.insert(k) {
                Some("is fixed twice")
            } else {
                None
            };
            if let Some(why) = why {
                return Err(refuse(
                    K::FixedPartUnknown,
                    format!("board.envelope.fixed_parts[{i}].reference"),
                    Some(&f.reference),
                    format!("`{}` {why}", f.reference),
                ));
            }
        }
        Ok(())
    }
}

crate::object_only!(Envelope, MountingHole, FixedPart, KeepOut);
