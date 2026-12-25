//! The one composition of the generators (`AET-WO-3301` §1.5): what
//! `aethelgard generate` writes, what `aethelgard verify` regenerates and
//! gates, and what `aethelgard-svd-hal`'s regeneration test compares with
//! `boards/`. Every caller goes through [`generate::tree`], so they cannot
//! drift. The binary is `src/main.rs`.

#![forbid(unsafe_code)]

pub mod generate;
pub mod identity;
pub mod ledger;
pub mod readiness;
pub mod records;

/// `AET-WO-4425` (Q4, ruled 2026-12-25T08:05Z): the kinds `validate`'s checks
/// after the parse refuse with, in their order: the one list the checks spell
/// their own kinds from (the binary's `checks`, which `verify` shares), and
/// every one of which the enumeration test plants and holds refused alike, by
/// kind, id, path and exit code, by `validate` and `verify`. A kind a check
/// refuses with that is not listed here has no plant, and fails that test.
pub mod check_kinds {
    /// The MCU part has no pin table (`aethelgard_svd_hal::PinTableError`).
    pub const UNKNOWN_PART: &str = "UnknownPart";
    /// A part the emitter cannot draw (`Specification::drawable_parts`).
    pub const PART_NOT_DRAWABLE: &str = "PartNotDrawable";
    /// An acknowledgement no current witness ledger row matches.
    pub const UNWITNESSED_ACKNOWLEDGEMENT_STALE: &str = crate::ledger::Stale::KIND;
    /// An acknowledged condition whose text has changed.
    pub const CONDITION_ACKNOWLEDGEMENT_DRIFTED: &str = crate::readiness::DRIFTED;
    /// The declared outline cannot hold the parts (`EmitError::OutlineTooSmall`).
    pub const OUTLINE_TOO_SMALL: &str = "OutlineTooSmall";
    /// A `power.loads` entry names a part the emitter does not draw.
    pub const LOAD_NAMES_UNDRAWN_PART: &str = "LoadNamesUndrawnPart";
    /// A `power.loads` entry names a part drawn with no pin on its rail.
    pub const LOAD_PART_OFF_RAIL: &str = "LoadPartOffRail";
    /// A drop limit on a domain its load has no pin on (`extract`'s gate's kind).
    pub const SUPPLY_TERMINAL_MISSING: &str = "SupplyTerminalMissing";
    pub const ALL: [&str; 8] = [
        UNKNOWN_PART,
        PART_NOT_DRAWABLE,
        UNWITNESSED_ACKNOWLEDGEMENT_STALE,
        CONDITION_ACKNOWLEDGEMENT_DRIFTED,
        OUTLINE_TOO_SMALL,
        LOAD_NAMES_UNDRAWN_PART,
        LOAD_PART_OFF_RAIL,
        SUPPLY_TERMINAL_MISSING,
    ];
}
