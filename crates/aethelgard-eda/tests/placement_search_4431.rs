//! `AET-WO-4431` (`RUL-24` (2)): when no rung of a layout routes, `emit`
//! routes further distinct layouts within `board.placement_budget`, and a
//! refusal names what it searched. The plant is the minimal reference in
//! an exact 50 x 50 mm envelope with one F.Cu keep-out (measured, step 0):
//! the placer's own layout (seed 0) does not route, and seed 1 lays out
//! the same footprints; seed 2 routes.
//!
//! Reads committed specifications at run time; excluded from the package.

use std::path::{Path, PathBuf};

use aethelgard_eda::schematic::{EmitError, Search, Tried};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn emission(v: &Value) -> Result<aethelgard_eda::schematic::Emission, EmitError> {
    let bytes = serde_json::to_vec_pretty(v).unwrap();
    let spec: aethelgard_ir::Specification = serde_json::from_slice(&bytes).unwrap();
    let table = aethelgard_svd_hal::pin_table(&spec.mcu.part).unwrap();
    let solved = aethelgard_ir::solve(&spec, &table, &sha(&bytes)).unwrap();
    aethelgard_eda::schematic::emit(&spec, &solved, &table)
}

/// The plant, at `budget` (`None`: the default).
fn plant(budget: Option<u32>) -> Value {
    let mut v: Value = serde_json::from_slice(
        &std::fs::read(root().join("examples/sentinel-01-minimal.json")).unwrap(),
    )
    .unwrap();
    v["board"]["envelope"] = json!({
        "outline_um": {"width": 50_000, "height": 50_000},
        "keep_outs": [
            {"x0_um": 19_000, "y0_um": 2_000, "x1_um": 22_000, "y1_um": 20_000, "layers": ["F.Cu"]}
        ]
    });
    if let Some(b) = budget {
        v["board"]["placement_budget"] = json!(b);
    }
    v
}

/// The plant's board, routed at its second distinct layout (seed 2): the
/// board seed 2 alone gives (measured with the placer forced to it, step 0).
const PLANT_BOARD: &str = "db34d45dbdaf4555a8fdf3b2489503d9ce0ea4970204b5860694d1819451ed36";

#[test]
fn the_plant_refuses_at_budget_1_by_today_s_refusal_with_the_report() {
    let Err(e) = emission(&plant(Some(1))) else {
        panic!("the plant routed at budget 1")
    };
    assert_eq!((e.kind(), e.id()), ("Unroutable", Some("/I2C_SDA")), "{e}");
    let EmitError::Searched { refusal, search } = &e else {
        panic!("{e:?}")
    };
    // today's refusal, whole, then what was searched
    let today =
        "the router cannot complete net `/I2C_SDA`: still blocked by [\"GND\"] after 500 rip-ups";
    assert_eq!(refusal.to_string(), today);
    assert_eq!(
        e.to_string(),
        format!(
            "{today}; the placement search routed 1 distinct layout(s) of a budget of 1 and placed seeds 0 to 0; layout 1 (seed 0): 3 net(s) left unrouted; the nearest miss is layout 1 (seed 0), with [\"/I2C_SDA\", \"/I2C_SCL\", \"VDD_3V3\"] left unrouted"
        )
    );
    assert_eq!((search.budget, search.seeds), (1, 1));
}

#[test]
fn the_plant_routes_within_the_default_budget_and_says_so() {
    let e = emission(&plant(None)).unwrap();
    assert_eq!(sha(e.board.as_bytes()), PLANT_BOARD);
    let searched: Vec<&String> = e
        .notes
        .iter()
        .filter(|n| n.starts_with("Placement"))
        .collect();
    assert_eq!(
        searched,
        [
            "PlacementSearched: layout 2 (seed 2) routed, after 1 distinct layout(s) that did not route (seeds 0), of a budget of 4"
        ]
    );
    // a budget that reaches the layout gives the same board
    let two = emission(&plant(Some(2))).unwrap();
    assert_eq!(sha(two.board.as_bytes()), PLANT_BOARD);
}

/// The search is deterministic: the same specification, the same layouts in
/// the same order, the same bytes.
#[test]
fn the_search_gives_the_same_bytes_twice() {
    let a = emission(&plant(None)).unwrap();
    let b = emission(&plant(None)).unwrap();
    assert_eq!(a.board, b.board);
    assert_eq!(a.notes, b.notes);
}

/// The report never claims that no layout exists or that the board cannot
/// fit: for each refusal the router gives, bounded or not, with and
/// without the nets it left.
#[test]
fn a_search_s_refusal_names_what_it_searched_never_impossibility() {
    let refusals = [
        EmitError::Unroutable {
            net: "N".into(),
            why: "w".into(),
            left: vec!["N".into(), "M".into()],
        },
        EmitError::RouterWorkExceeded {
            net: "N".into(),
            why: "w".into(),
            left: vec!["N".into()],
        },
        EmitError::BoardUnroutable("w".into()),
        EmitError::PadEscapeExhausted {
            reference: "U1".into(),
            pads: vec!["1".into(), "2".into()],
        },
        EmitError::Neck {
            kind: "NeckTooLong",
            id: "C".into(),
            message: "w".into(),
        },
    ];
    for bounded in [true, false] {
        for r in &refusals {
            let left = match r {
                EmitError::Unroutable { left, .. } | EmitError::RouterWorkExceeded { left, .. } => {
                    left.clone()
                }
                _ => Vec::new(),
            };
            let search = Search {
                budget: 4,
                bounded,
                seeds: 9,
                layouts: vec![Tried {
                    seed: 0,
                    left,
                    refusal: Box::new(r.clone()),
                }],
            };
            let e = EmitError::Searched {
                refusal: Box::new(r.clone()),
                search,
            };
            assert_eq!((e.kind(), e.id()), (r.kind(), r.id()));
            let text = e.to_string().to_lowercase();
            for claim in [
                "cannot fit",
                "does not fit",
                "no layout exists",
                "impossible",
                "no layout can",
            ] {
                assert!(!text.contains(claim), "{claim}: {text}");
            }
            assert!(text.contains("the placement search routed 1"), "{text}");
            if !bounded {
                assert!(
                    text.contains("without a declared outline bound the placer has one layout"),
                    "{text}"
                );
            }
        }
    }
}

/// The router's `left` is report-only (ruled 2026-12-29T02:45Z): on the
/// plant's own layout (seed 0, the placed board as `placement` writes it),
/// the router gives up on the net it names, `left` starts with that net and
/// holds only the board's nets, and routing again gives the same refusal,
/// `left` included: nothing it records is read back.
#[test]
fn the_nets_left_are_reported_and_never_read_by_the_router() {
    let v = plant(Some(1));
    let bytes = serde_json::to_vec_pretty(&v).unwrap();
    let spec: aethelgard_ir::Specification = serde_json::from_slice(&bytes).unwrap();
    let table = aethelgard_svd_hal::pin_table(&spec.mcu.part).unwrap();
    let solved = aethelgard_ir::solve(&spec, &table, &sha(&bytes)).unwrap();
    let placed = aethelgard_eda::schematic::placement(&spec, &solved, &table).unwrap();
    let tree = aethelgard_eda::strict::board(&placed).unwrap();
    let stack = aethelgard_eda::stack::Stack::of(&spec).unwrap();
    let (board, _) = aethelgard_eda::route::read(&tree, &stack).unwrap();
    let first = aethelgard_eda::route::route(&board).unwrap_err();
    assert_eq!(first.net, "/I2C_SDA", "{first:?}");
    assert_eq!(first.left.first(), Some(&first.net), "{first:?}");
    let nets: std::collections::BTreeSet<&str> = board
        .parts
        .iter()
        .flat_map(|p| p.pads.iter().filter_map(|q| q.net.as_deref()))
        .collect();
    assert!(
        first.left.iter().all(|n| nets.contains(n.as_str())),
        "{first:?}"
    );
    assert_eq!(aethelgard_eda::route::route(&board).unwrap_err(), first);
}

/// The nearest miss is the layout that left fewest nets unrouted, the
/// earlier on a tie, and the refusal is its own.
#[test]
fn the_nearest_miss_is_the_layout_that_left_fewest_nets() {
    let tried = |seed: u64, left: &[&str]| Tried {
        seed,
        left: left.iter().map(|n| n.to_string()).collect(),
        refusal: Box::new(EmitError::Unroutable {
            net: left[0].into(),
            why: "w".into(),
            left: left.iter().map(|n| n.to_string()).collect(),
        }),
    };
    let search = Search {
        budget: 4,
        bounded: true,
        seeds: 6,
        layouts: vec![
            tried(0, &["A", "B", "C"]),
            tried(2, &["D"]),
            tried(5, &["E"]),
        ],
    };
    assert!(
        search
            .to_string()
            .ends_with("; the nearest miss is layout 2 (seed 2), with [\"D\"] left unrouted"),
        "{search}"
    );
}
