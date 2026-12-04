//! `power.ground_split` (`AET-WO-4415` e; `spike/4415/DESIGN.md` §1): a
//! power ground, a second ground net joined to `GND` by one declared tie.
//!
//! The block names which net `extract`'s supply gate reads as the power
//! ground, and nothing more for the charge: the gate counts the joins on the
//! read board, never the declaration (`INV-07`). Its members and tie are the
//! schematic's to draw (stage g); here they are judged against the tree.

use std::fmt;

use serde::de::value::MapAccessDeserializer;
use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::power::{Checked, Placed, Refusal, refuse};
use crate::power_parts::{self as pp, Kind};
use crate::{IrValidationError, Specification};

const CITE: &str = "spike/4415/DESIGN.md §1";

/// The declared power ground.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, remote = "Self")]
pub struct GroundSplit {
    /// The power ground's net.
    pub net: String,
    pub members: Members,
    /// The one part declared to join it to `GND`: a held jumper row.
    pub tie: Placed,
    pub source: String,
}

/// The parts whose ground pins go to the power ground: by reference, never
/// by pad.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, remote = "Self")]
pub struct Members {
    /// `power.input`'s connector minus pin, its hot-plug bulk and the
    /// protection's ground side.
    pub input: bool,
    /// Each regulator's PGND, exposed pad and its input and output
    /// capacitors.
    pub regulators: Vec<String>,
}

crate::object_only!(GroundSplit, Members);

/// The power ground's net, when one is declared: all of the block that
/// `extract`'s supply gate reads. It counts the joins on the read board,
/// never the members or the tie (`INV-07`).
pub fn net(spec: &Specification) -> Option<&str> {
    Some(spec.power.as_ref()?.ground_split.as_ref()?.net.as_str())
}

/// What `emit` cannot draw of a declared block until stage g: the tie, then
/// each member (`power.input` by its connector). `emit` refuses a declared
/// split by name, naming them (`GroundSplitUndrawn`, ruled 2026-12-03T21:46Z
/// under `INV-06`: ports grounded on the power ground with nothing designed
/// to join it to `GND` are a board that looks finished and is not).
pub fn undrawn(spec: &Specification) -> Vec<String> {
    let Some((p, g)) = spec
        .power
        .as_ref()
        .and_then(|p| Some((p, p.ground_split.as_ref()?)))
    else {
        return Vec::new();
    };
    let input = g.members.input.then(|| p.input.reference.clone());
    std::iter::once(g.tie.reference.clone())
        .chain(input)
        .chain(g.members.regulators.iter().cloned())
        .collect()
}

/// Step 16c of `validate`: the block against the tree, each refusal by name.
/// `GroundSplitNetName` covers what the name rules do not: a net folding to
/// `gnd`. A net that shadows a domain or a declared net is step 20's
/// (`names::own_nets` holds it).
pub(crate) fn check(
    spec: &Specification,
    checked: Option<&Checked>,
) -> Result<(), IrValidationError> {
    let (Some(power), Some(_)) = (&spec.power, checked) else {
        return Ok(());
    };
    let Some(g) = &power.ground_split else {
        return Ok(());
    };
    let no = |kind, id: &str, detail: String| Err(refuse(kind, id, detail, CITE));
    crate::plain(&g.net, || "power.ground_split.net".to_owned())?;
    crate::plain(&g.tie.reference, || {
        "power.ground_split.tie.reference".to_owned()
    })?;
    crate::board::source(&g.source, "power.ground_split.source")?;
    if g.net.eq_ignore_ascii_case(crate::GND) {
        return no(
            Refusal::GroundSplitNetName,
            &g.net,
            "folds to `GND`: the power ground is a second net".into(),
        );
    }
    if spec.board.copper_layers < 4 {
        return no(
            Refusal::GroundSplitTwoLayers,
            &g.net,
            format!(
                "a {}-layer board reads no `GND` plane (`GroundReturnUnread`), so no split is charged",
                spec.board.copper_layers
            ),
        );
    }
    if let Some(l) = spec
        .board
        .layers
        .iter()
        .find(|l| l.net.as_deref() == Some(g.net.as_str()))
    {
        return no(
            Refusal::GroundSplitPlaneNet,
            &g.net,
            format!(
                "board layer `{}` carries it: the power ground is a region of a layer, not a layer",
                l.name
            ),
        );
    }
    if !g.members.input && g.members.regulators.is_empty() {
        return no(
            Refusal::GroundSplitNoMembers,
            &g.net,
            "no member is declared: nothing is on the power ground".into(),
        );
    }
    for (i, r) in g.members.regulators.iter().enumerate() {
        if g.members.regulators[..i].contains(r) {
            return no(
                Refusal::GroundSplitMemberTwice,
                r,
                "is listed twice among the members".into(),
            );
        }
        let Some(reg) = power.regulators.iter().find(|q| &q.reference == r) else {
            return no(
                Refusal::GroundSplitMemberUnknown,
                r,
                "is not a declared regulator".into(),
            );
        };
        // §1.2: a member's return pin is the gate's own (the survey's §3.2
        // conflict): refused, never moved.
        if power.drop_limits.iter().any(|l| l.domain == reg.output) {
            return no(
                Refusal::GroundSplitGateReturn,
                r,
                format!(
                    "sources `{}`, which a drop limit judges at its return pin: that pin cannot leave `GND`",
                    reg.output
                ),
            );
        }
    }
    let table = pp::table()?;
    if !matches!(
        table.get(&g.tie.part).map(|row| &row.kind),
        Some(Kind::Jumper(_))
    ) {
        return no(
            Refusal::GroundSplitTieUnheld,
            &g.tie.reference,
            format!(
                "part `{}` is not a jumper row of the power parts table",
                g.tie.part
            ),
        );
    }
    Ok(())
}
