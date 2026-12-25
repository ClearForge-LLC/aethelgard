//! The part's family (`AET-WO-5102`, `spike/5100/BOUNDARY.md` §2 M1): the
//! one place a part string maps to the chip family the engine holds. Every
//! part gate matches on [`of`], and the H7's arm is the gate's code as it was
//! before the dispatcher. `RUL-08` as read 2026-12-25: one part string is
//! held, and every other is refused by name at each gate, in that gate's own
//! words. A second family is a second variant and a second arm at each gate,
//! never a default.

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
