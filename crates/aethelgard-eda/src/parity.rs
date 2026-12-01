//! What `check drc --schematic` refuses before KiCad's parity check runs
//! (`AET-WO-1301` §1.4 and its adversarial pass): the schematic copied in
//! beside the board, and whatever in the board would make KiCad 10.0.7's
//! parity check (`drc_test_provider_schematic_parity.cpp`) pass a board that
//! does not match its schematic. Each was measured passing parity in the
//! tools image:
//!
//! - a footprint with `(attr … board_only)`: parity skips it as neither
//!   extra nor duplicate, so copper the schematic does not hold passes;
//! - a pad whose `pintype` says `no_connect`: parity accepts its net if it
//!   starts with the schematic's net and `_`, so the pad can sit on another
//!   real net;
//! - a pad net starting with `unconnected-`: parity accepts it if it starts
//!   with the schematic's net, so two pins left unconnected can share one,
//!   or a pin on a rail whose name starts `unconnected-` can leave it.
//!
//! So the board may carry no `board_only`, no `no_connect` pad on a real
//! net, and no `unconnected-` net on two pads; and no label or value in the
//! schematic may start with `unconnected-`, KiCad's own prefix.
//!
//! Both gates judge a schematic by the symbols it embeds: KiCad reads each
//! pin's type from the schematic's own `lib_symbols`, and the gate's project
//! sets `lib_symbol_mismatch` to `ignore`. So every embedded symbol must be
//! the pinned library's, [`library::symbol`] of its name, or the schematic
//! is refused (`AET-WO-4418` E1: one pin retyped `passive` passed ERC).

use std::collections::BTreeMap;

use crate::library::{self, LibraryError};
use crate::sexpr::SexprError;
use crate::strict::{self, Node, Tree};

/// KiCad's prefix for the net of a pin the schematic leaves unconnected.
pub use aethelgard_ir::names::UNCONNECTED;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ParityRefusal {
    #[error("the schematic is not one KiCad S-expression: {0}")]
    Malformed(#[from] SexprError),
    #[error("the schematic's top-level list is not `kicad_sch`")]
    NotASchematic,
    #[error("{0}")]
    Strict(strict::Refusal),
    #[error(
        "the schematic has a hierarchical sheet, which names a file the gate has not copied or hashed"
    )]
    Sheet,
    #[error("the schematic names a net `{0}`, which starts with KiCad's own `unconnected-`")]
    ReservedNetName(String),
    #[error("{0} is `board_only`, which KiCad's parity check skips")]
    BoardOnly(String),
    #[error(
        "{0} is a `no_connect` pad on a net, which KiCad's parity check matches by prefix alone"
    )]
    NoConnectPad(String),
    #[error("`{0}` is on more than one pad; KiCad gives each unconnected pin its own")]
    SharedUnconnectedNet(String),
    #[error(
        "the schematic embeds `{0}` otherwise than the pinned library holds it, and KiCad judges pins by the embedded copy"
    )]
    NotLibrary(String),
    #[error("the vendored library is unusable: {0}")]
    Library(LibraryError),
}

impl From<strict::Refusal> for ParityRefusal {
    fn from(r: strict::Refusal) -> Self {
        match r {
            strict::Refusal::Unreadable(_, e) => Self::Malformed(e),
            strict::Refusal::NotThisKind(_) => Self::NotASchematic,
            r => Self::Strict(r),
        }
    }
}

impl ParityRefusal {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Malformed(_) | Self::NotASchematic => "MalformedSchematic",
            Self::Strict(r) => r.kind(),
            Self::Sheet => "HierarchicalSchematic",
            Self::ReservedNetName(_) => "ReservedNetName",
            Self::BoardOnly(_) => "BoardOnlyFootprint",
            Self::NoConnectPad(_) => "NoConnectPadOnNet",
            Self::SharedUnconnectedNet(_) => "SharedUnconnectedNet",
            Self::NotLibrary(_) => "SchematicSymbolNotLibrary",
            Self::Library(_) => "LibraryCorrupt",
        }
    }

    pub fn id(&self) -> Option<&str> {
        match self {
            Self::ReservedNetName(id)
            | Self::BoardOnly(id)
            | Self::NoConnectPad(id)
            | Self::SharedUnconnectedNet(id)
            | Self::NotLibrary(id) => Some(id),
            Self::Strict(r) => r.id(),
            _ => None,
        }
    }
}

/// Every list in `root`, `root` included, depth first, without recursion.
pub(crate) fn lists<'a>(root: Node<'a>) -> impl Iterator<Item = Node<'a>> {
    let mut stack = vec![root];
    std::iter::from_fn(move || {
        let item = stack.pop()?;
        let children: Vec<_> = item.lists().collect();
        stack.extend(children);
        Some(item)
    })
}

/// Reads a schematic strictly ([`strict::schematic`]) and refuses one with a
/// `(sheet …)` anywhere, since KiCad would read the file a sheet names, which
/// the gate has neither copied nor hashed (`AET-WO-1300` A8, `AET-WO-1601`
/// §1.5), and one embedding a symbol that is not the pinned library's
/// (the module's doc). `check erc` runs this alone; parity runs
/// [`schematic`].
pub fn flat(text: &str) -> Result<Tree, ParityRefusal> {
    let tree = strict::schematic(text)?;
    if lists(tree.root()).any(|item| item.head() == Some("sheet")) {
        return Err(ParityRefusal::Sheet);
    }
    let Some(embedded) = tree.root().one("lib_symbols")? else {
        return Ok(tree);
    };
    for item in embedded.lists() {
        let name = item.arg(1);
        // An unusable library is the build's fault, never the caller's:
        // `check erc` reads the library first here.
        let held = match name.map(library::symbol) {
            Some(Ok(held)) => Some(held),
            Some(Err(LibraryError::NoSymbol(_))) | None => None,
            Some(Err(e)) => return Err(ParityRefusal::Library(e)),
        };
        if !held.is_some_and(|held| item.same(&held)) {
            return Err(ParityRefusal::NotLibrary(name.unwrap_or("?").to_owned()));
        }
    }
    Ok(tree)
}

/// The schematic parity is judged against: one `kicad_sch` that the gate's
/// reader and KiCad's read alike, with no `(sheet …)` anywhere ([`flat`]),
/// and no label or `Value` that KiCad would name a net `unconnected-…` by.
pub fn schematic(text: &str) -> Result<Tree, ParityRefusal> {
    let tree = flat(text)?;
    for item in lists(tree.root()) {
        let named = match item.head() {
            Some("label" | "global_label" | "hierarchical_label") => item.arg(1),
            Some("property") => match item.named() {
                Some(("Value", value)) => value,
                _ => None,
            },
            _ => None,
        };
        if let Some(name) = named.filter(|n| n.starts_with(UNCONNECTED)) {
            return Err(ParityRefusal::ReservedNetName(name.to_owned()));
        }
    }
    Ok(tree)
}

/// The board under parity, as the strict reader read it: no `board_only`
/// footprint, no `no_connect` pad on a net other than an `unconnected-` one,
/// and no `unconnected-` net on two pads.
pub fn board(tree: &Tree) -> Result<(), ParityRefusal> {
    let mut unconnected: BTreeMap<&str, usize> = BTreeMap::new();
    for fp in tree
        .root()
        .lists()
        .filter(|c| matches!(c.head(), Some("footprint" | "module")))
    {
        let reference = fp.field("Reference")?.unwrap_or("?");
        if fp.all("attr").any(|a| a.texts().any(|x| x == "board_only")) {
            return Err(ParityRefusal::BoardOnly(format!("footprint {reference}")));
        }
        for pad in lists(fp.clone()).filter(|i| i.head() == Some("pad")) {
            let Some(net) = pad.one("net")?.and_then(|n| n.last()) else {
                continue;
            };
            let no_connect = pad
                .one("pintype")?
                .and_then(|p| p.arg(1))
                .is_some_and(|t| t.contains("no_connect"));
            if net.starts_with(UNCONNECTED) {
                let n = unconnected.entry(net).or_default();
                *n += 1;
                if *n > 1 {
                    return Err(ParityRefusal::SharedUnconnectedNet(net.to_owned()));
                }
            } else if no_connect && !net.is_empty() {
                return Err(ParityRefusal::NoConnectPad(format!(
                    "pad {} of footprint {reference}",
                    pad.arg(1).unwrap_or("?")
                )));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board(text: &str) -> Result<(), ParityRefusal> {
        super::board(&strict::board(text).unwrap())
    }

    #[test]
    fn every_embedded_symbol_must_be_the_pinned_librarys() {
        let held = crate::sexpr::write(&library::symbol("Device:R").unwrap());
        let sheet = |embedded: &str| format!("(kicad_sch (lib_symbols {embedded}))");
        assert!(flat(&sheet(&held)).is_ok());
        let not = |name: &str| Some(ParityRefusal::NotLibrary(name.to_owned()));
        // One pin retyped, as the audit's input did.
        let retyped = held.replacen("(pin passive", "(pin output", 1);
        assert_ne!(retyped, held);
        assert_eq!(flat(&sheet(&retyped)).err(), not("Device:R"));
        // The library's symbol under a name the library does not hold, as
        // KiCad embeds an edited copy (`lib_name`).
        let renamed = held.replacen("\"Device:R\"", "\"Device:R_1\"", 1);
        assert_eq!(flat(&sheet(&renamed)).err(), not("Device:R_1"));
        assert_eq!(flat(&sheet("(x)")).err(), not("?"));
    }

    #[test]
    fn a_flat_schematic_passes_and_a_sheet_anywhere_is_refused() {
        assert!(schematic("(kicad_sch (version 1) (label \"A\"))").is_ok());
        assert_eq!(
            schematic("(kicad_sch (x (sheet (at 0 0))))").err(),
            Some(ParityRefusal::Sheet)
        );
        assert_eq!(
            schematic("(kicad_pcb)").err(),
            Some(ParityRefusal::NotASchematic)
        );
        assert!(matches!(
            schematic("(kicad_sch"),
            Err(ParityRefusal::Malformed(_))
        ));
    }

    #[test]
    fn a_name_kicad_reserves_is_refused_in_the_schematic() {
        for text in [
            "(kicad_sch (label \"unconnected-x\"))",
            "(kicad_sch (global_label \"unconnected-(U1-PA0-Pad34)\"))",
            "(kicad_sch (symbol (property \"Value\" \"unconnected-V\")))",
        ] {
            let e = schematic(text).err().unwrap();
            assert_eq!(e.kind(), "ReservedNetName", "{text}");
        }
        assert!(
            schematic("(kicad_sch (symbol (property \"Description\" \"unconnected-x\")))").is_ok()
        );
        // KiCad reads a bare `private` as a flag before the field's name.
        let e = schematic("(kicad_sch (symbol (property private \"Value\" \"unconnected-V\")))")
            .err()
            .unwrap();
        assert_eq!(e.kind(), "ReservedNetName");
    }

    #[test]
    fn what_would_pass_parity_unmatched_is_refused_in_the_board() {
        let fp = |body: &str| {
            format!("(kicad_pcb (footprint \"R:R\" (property \"Reference\" \"R7\") {body}))")
        };
        let cases = [
            (
                "(attr smd board_only)",
                "BoardOnlyFootprint",
                "footprint R7",
            ),
            (
                "(pad \"1\" smd rect (net \"/A_X\") (pintype \"passive+no_connect\"))",
                "NoConnectPadOnNet",
                "pad 1 of footprint R7",
            ),
            (
                "(pad \"1\" smd rect (net \"unconnected-(T-A-Pad1)\")) (pad \"2\" smd rect (net \"unconnected-(T-A-Pad1)\"))",
                "SharedUnconnectedNet",
                "unconnected-(T-A-Pad1)",
            ),
        ];
        for (body, kind, id) in cases {
            let e = board(&fp(body)).unwrap_err();
            assert_eq!((e.kind(), e.id()), (kind, Some(id)), "{body}");
        }
        // KiCad 5's `module` is a footprint to KiCad 10 (`T_module`).
        let e = board("(kicad_pcb (module \"R:R\" (fp_text reference \"R8\" (at 0 0)) (attr smd board_only)))")
            .unwrap_err();
        assert_eq!(
            (e.kind(), e.id()),
            ("BoardOnlyFootprint", Some("footprint R8"))
        );
        for body in [
            "(attr smd)",
            "(pad \"1\" smd rect (net \"unconnected-(R7-Pad1)\") (pintype \"passive+no_connect\"))",
            "(pad \"1\" smd rect (pintype \"passive+no_connect\"))",
            "(pad \"1\" smd rect (net \"GND\")) (pad \"2\" smd rect (net \"GND\"))",
        ] {
            assert_eq!(board(&fp(body)), Ok(()), "{body}");
        }
    }
}
