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
/// after the parse refuse with, in their order (the binary's `checks`, which
/// `verify` shares). The enumeration test plants every one and holds it
/// refused alike, by kind, id, path and exit code, by `validate` and `verify`.
/// A kind a check refuses with that is not listed here has no plant, and fails
/// that test. The three spelled here are the binary's own; the rest are their
/// errors' kinds.
pub mod check_kinds {
    /// A `power.loads` entry names a part the emitter does not draw.
    pub const LOAD_NAMES_UNDRAWN_PART: &str = "LoadNamesUndrawnPart";
    /// A `power.loads` entry names a part drawn with no pin on its rail.
    pub const LOAD_PART_OFF_RAIL: &str = "LoadPartOffRail";
    /// A drop limit on a domain its load has no pin on (`extract`'s gate's kind).
    pub const SUPPLY_TERMINAL_MISSING: &str = "SupplyTerminalMissing";
    pub const ALL: [&str; 8] = [
        "UnknownPart",
        "PartNotDrawable",
        crate::ledger::Stale::KIND,
        crate::readiness::DRIFTED,
        "OutlineTooSmall",
        LOAD_NAMES_UNDRAWN_PART,
        LOAD_PART_OFF_RAIL,
        SUPPLY_TERMINAL_MISSING,
    ];
}
