//! The part's family (`AET-WO-5102`, `spike/5100/BOUNDARY.md` §2 M1): the
//! one place a part string maps to the chip family the engine holds. Every
//! part gate matches on [`of`], and the H7's arm is the gate's code as it was
//! before the dispatcher. `RUL-08` as read 2026-12-25: one part string is
//! held, and every other is refused by name at each gate, in that gate's own
//! words. A second family is a second variant and a second arm at each gate,
//! never a default.
//!
//! `AET-WO-5105`: before a gate computes anything from a part, it asks
//! [`modelled`] whether it models that part. A part it does not model is
//! refused by one kind, [`NotModelled`] (`PartNotModelled`), naming the part
//! and the gate.

/// The chip families the engine holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    /// STMicroelectronics' STM32H7, held as one part, `STM32H753ZITx`.
    H7,
}

/// The family of `part`, compared byte for byte; `None` for any part the
/// engine does not hold, which the caller refuses by its own name.
pub fn of(part: &str) -> Option<Family> {
    match part {
        "STM32H753ZITx" => Some(Family::H7),
        _ => None,
    }
}

/// Every gate that computes from a part (`AET-WO-5105` step 0's list,
/// `spike/5105/STEP0.md`), named as its refusal names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gate {
    Validate,
    Solve,
    Emit,
    Generate,
    GenerateHwdef,
    CheckPinout,
    CheckSpeeds,
    CheckSupport,
    CheckDrc,
    CheckFill,
    Extract,
    Simulate,
    Campaign,
    Prove,
    /// The board crate's generator (`svd-hal`'s `board::generate`).
    BoardCrate,
    /// The twin's platform (`twin::platform::emit`).
    Platform,
}

impl Gate {
    /// The gate's name in a refusal: its command, or its library entry.
    pub fn name(self) -> &'static str {
        match self {
            Self::Validate => "validate",
            Self::Solve => "solve",
            Self::Emit => "emit",
            Self::Generate => "generate",
            Self::GenerateHwdef => "generate hwdef",
            Self::CheckPinout => "check pinout",
            Self::CheckSpeeds => "check speeds",
            Self::CheckSupport => "check support",
            Self::CheckDrc => "check drc",
            Self::CheckFill => "check fill",
            Self::Extract => "extract",
            Self::Simulate => "simulate",
            Self::Campaign => "campaign",
            Self::Prove => "prove",
            Self::BoardCrate => "board crate",
            Self::Platform => "twin platform",
        }
    }
}

/// Whether `gate` models `family`: every row written out, with no wildcard,
/// so a second family or a new gate fails to compile here until its row is.
/// A family with a pin table but no clock, supply or package model is
/// written `false` for the gates that need those (`AET-WO-5105` item 2).
fn models(gate: Gate, family: Family) -> bool {
    use Gate as G;
    match (gate, family) {
        (
            G::Validate
            | G::Solve
            | G::Emit
            | G::Generate
            | G::GenerateHwdef
            | G::CheckPinout
            | G::CheckSpeeds
            | G::CheckSupport
            | G::CheckDrc
            | G::CheckFill
            | G::Extract
            | G::Simulate
            | G::Campaign
            | G::Prove
            | G::BoardCrate
            | G::Platform,
            Family::H7,
        ) => true,
    }
}

/// A part a gate does not model: the one refusal every gate gives it, before
/// it computes anything from the part (`AET-WO-5105`).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{part}` is not a part the {} gate models, so it computes nothing from it",
    gate.name()
)]
pub struct NotModelled {
    pub part: String,
    pub gate: Gate,
}

impl NotModelled {
    /// The kind every refusal envelope carries for it.
    pub const KIND: &'static str = "PartNotModelled";
}

/// The family of `part` if `gate` models it, else [`NotModelled`].
pub fn modelled(part: &str, gate: Gate) -> Result<Family, NotModelled> {
    match of(part) {
        Some(family) if models(gate, family) => Ok(family),
        _ => Err(NotModelled {
            part: part.to_owned(),
            gate,
        }),
    }
}
