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
/// `verify` shares), listed by hand from reading those checks. The enumeration
/// test plants each kind listed here and holds it refused alike, by kind, id,
/// path and exit code, by `validate` and `verify`. It cannot see a kind a
/// check refuses with that is missing from this list: the list is kept by
/// reading the checks, not by a test. The three constants below are the
/// binary's own, and its checks use them. `ledger::Stale::KIND` and
/// `readiness::DRIFTED` are shared constants. `UnknownPart`, `PartNotDrawable`
/// and `OutlineTooSmall` are literals: they spell the kinds the checks pass
/// through `kind()`, from the pin-table crate's `PinTableError`, the IR's drawable
/// refusal and eda's `EmitError`.
pub mod check_kinds {
    /// A `power.loads` entry names a part the emitter does not draw.
    pub const LOAD_NAMES_UNDRAWN_PART: &str = "LoadNamesUndrawnPart";
    /// A `power.loads` entry names a part drawn with no pin on its rail.
    pub const LOAD_PART_OFF_RAIL: &str = "LoadPartOffRail";
    /// A drop limit on a domain its load has no pin on (`extract`'s gate's kind).
    pub const SUPPLY_TERMINAL_MISSING: &str = aethelgard_eda::supply::SUPPLY_TERMINAL_MISSING;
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
