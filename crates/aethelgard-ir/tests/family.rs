//! `AET-WO-5102`: the part's family. One part string is held (`RUL-08`), and
//! every near miss maps to none: a case change, a trailing space, a suffix,
//! a sibling part, and nothing.

use aethelgard_ir::family::{Family, of};

#[test]
fn the_held_part_is_the_h7s() {
    assert_eq!(of("STM32H753ZITx"), Some(Family::H7));
}

#[test]
fn every_other_part_string_has_no_family() {
    for part in [
        "STM32H743ZITx",
        "STM32H753ZITX",
        "stm32h753zitx",
        "STM32H753ZITx ",
        " STM32H753ZITx",
        "STM32H753ZITxx",
        "STM32H753ZIT",
        "STM32H753",
        "STM32F405RGTx",
        "TEST_PART",
        "",
    ] {
        assert_eq!(of(part), None, "{part:?}");
    }
}
