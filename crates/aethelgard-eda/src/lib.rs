//! Schematic and bill-of-materials emission, and the files the DRC and ERC
//! gates write for themselves (`docs/architecture.md` §3, `RUL-03`); never
//! firmware.
//!
//! - [`schematic::emit`]: `Specification` + `SolvedTopology` → `.kicad_sch`,
//!   a bill of materials and the placed `.kicad_pcb` ([`pcb`]),
//!   byte-identical for the same inputs (`INV-01`).
//! - [`library`]: the vendored KiCad 10.0.7 symbols and footprints, each
//!   checked against its sha256 before use.
//! - [`rules`] and [`board`]: the design rules the gate judges by, and the
//!   board under judgement stripped of every rule it carries (`INV-07`).
//! - [`fab`]: the text of a fabrication package's `FAB-NOTES.md` (`AET-WO-3300`).

#![forbid(unsafe_code)]

pub mod board;
pub mod bom;
pub mod extract;
pub mod fab;
pub mod fab_judge;
pub mod fill;
pub mod flow;
pub mod gerber;
pub mod library;
pub mod loops;
pub mod opening;
pub mod parity;
pub mod pcb;
pub mod pour;
pub mod route;
pub mod rules;
pub mod saved;
pub mod schematic;
pub mod sexpr;
pub mod stack;
pub mod strict;
pub mod supply;
pub mod support;
pub mod tap;
