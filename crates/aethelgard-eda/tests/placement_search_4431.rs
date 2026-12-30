//! `AET-WO-4431` (`RUL-24` (2)): when no rung of a layout routes, `emit`
//! routes further distinct layouts within `board.placement_budget`, and a
//! refusal names what it searched. The plant is the minimal reference in
//! an exact 50 x 50 mm envelope with one F.Cu keep-out (measured, step 0):
//! the placer's own layout (seed 0) does not route, and seed 1 lays out
//! the same footprints; seed 2 routes.
//!
//! Reads committed specifications at run time; excluded from the package.

use std::path::{Path, PathBuf};

use aethelgard_eda::schematic::{EmitError, End, Search, Tried};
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
const PLANT_BOARD: &str = "05ee4cbc390b5ca2e429fe67bdda41ca7d1bbdfc682a9149fbbca0eab2bff1aa";

#[test]
fn the_plant_refuses_at_budget_1_by_today_s_refusal_with_the_report() {
    let Err(e) = emission(&plant(Some(1))) else {
        panic!("the plant routed at budget 1")
    };
    assert_eq!((e.kind(), e.id()), ("Unroutable", Some("/I2C_SDA")), "{e}");
    let EmitError::Searched { search } = &e else {
        panic!("{e:?}")
    };
    let refusal = search.refusal();
    // today's refusal, whole, then what was searched
    let today =
        "the router cannot complete net `/I2C_SDA`: still blocked by [\"GND\"] after 500 rip-ups";
    assert_eq!(refusal.to_string(), today);
    assert_eq!(
        e.to_string(),
        format!(
            "{today}; the placement search tried 1 distinct layout(s), which did not route or were refused before routing, of a budget of 1, and placed seeds 0 to 0; layout 1 (seed 0): 3 net(s) left unrouted; the nearest miss is layout 1 (seed 0), with [\"/I2C_SDA\", \"/I2C_SCL\", \"VDD_3V3\"] left unrouted"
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
            "PlacementSearched: layout 2 (seed 2) routed, after 1 distinct layout(s) that did not route or were refused before routing (seeds 0), of a budget of 4"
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
    let ends = [
        None,
        Some(End::Refused {
            seed: 2,
            refusal: Box::new(EmitError::CapacitanceOverBound {
                over: vec![("I2C_SDA".into(), 9, 1)],
            }),
        }),
        Some(End::Unplaced {
            seed: 3,
            refusal: Box::new(EmitError::Internal("x".into())),
        }),
    ];
    for (bounded, end) in [true, false]
        .into_iter()
        .flat_map(|b| ends.iter().map(move |end| (b, end)))
    {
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
                end: end.clone(),
            };
            let e = EmitError::Searched { search };
            let headline = match end {
                Some(End::Refused { refusal, .. }) => refusal.as_ref(),
                _ => r,
            };
            assert_eq!((e.kind(), e.id()), (headline.kind(), headline.id()));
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
            assert!(text.contains("the placement search tried "), "{text}");
            if !bounded {
                assert!(
                    text.contains("without a declared outline bound the placer has one layout"),
                    "{text}"
                );
            }
        }
    }
}

/// The router's `left` (ruled 2026-12-29T02:45Z) on the plant's own layout
/// (seed 0, the placed board as `placement` writes it): the router gives up
/// on the net it names, `left` starts with that net and holds only the
/// board's nets, and routing again gives the same refusal, `left` included.
/// That the router never reads `left` is shown by the code, not by a test:
/// it is written at the three give-up returns of the rip-up loop and read
/// nowhere in `route.rs`; and the plant's board, pinned, is unchanged with
/// the queued nets dropped from it (mutant `Left`, FEEDBACK).
#[test]
fn the_nets_left_are_the_net_given_up_on_then_those_queued() {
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
        end: None,
    };
    assert!(
        search
            .to_string()
            .ends_with("; the nearest miss is layout 2 (seed 2), with [\"D\"] left unrouted"),
        "{search}"
    );
}

fn inputs(
    v: &Value,
) -> (
    aethelgard_ir::Specification,
    aethelgard_ir::SolvedTopology,
    aethelgard_ir::PinTable,
) {
    let bytes = serde_json::to_vec_pretty(v).unwrap();
    let spec: aethelgard_ir::Specification = serde_json::from_slice(&bytes).unwrap();
    let table = aethelgard_svd_hal::pin_table(&spec.mcu.part).unwrap();
    let solved = aethelgard_ir::solve(&spec, &table, &sha(&bytes)).unwrap();
    (spec, solved, table)
}

/// Every part of `board` (a `.kicad_pcb`) where it lies: its reference, its
/// origin in nanometres and its rotation, as `emit_moved` takes them.
fn pinned(board: &str) -> Vec<(String, (i64, i64), u16)> {
    let nm = |s: &str| -> i64 {
        let (w, f) = s.split_once('.').unwrap_or((s, ""));
        let neg = w.starts_with('-');
        let w: i64 = w.trim_start_matches('-').parse().unwrap();
        let f: i64 = format!("{f:0<6}")[..6].parse().unwrap();
        let v = w * 1_000_000 + f;
        if neg { -v } else { v }
    };
    let mut out = Vec::new();
    let mut at: Option<((i64, i64), u16)> = None;
    for line in board.lines().map(str::trim) {
        if line.starts_with("(footprint ") {
            at = None;
        } else if let Some(rest) = line.strip_prefix("(at ")
            && at.is_none()
        {
            let w: Vec<&str> = rest.trim_end_matches(')').split_whitespace().collect();
            at = Some((
                (nm(w[0]), nm(w[1])),
                w.get(2).map_or(0, |r| r.parse().unwrap()),
            ));
        } else if let Some(rest) = line.strip_prefix("(property \"Reference\" \"") {
            let (origin, rotation) = at.take().expect("an origin before the reference");
            out.push((rest.trim_end_matches('"').to_owned(), origin, rotation));
            at = Some(((i64::MIN, 0), 0));
        }
    }
    out
}

/// The plant with every part pinned where the placer's own layout lays
/// it: every seed lays out the same footprints, so after layout 1 no other
/// distinct layout is left, and the search places every seed below its
/// ceiling, `budget x 9` (ruled 2026-12-29T02:45Z; S3, 06:4xZ).
#[test]
fn with_every_part_pinned_the_search_places_every_seed_below_its_ceiling() {
    let (spec, solved, table) = inputs(&plant(None));
    let placed = aethelgard_eda::schematic::placement(&spec, &solved, &table).unwrap();
    let moves = pinned(&placed);
    assert_eq!(moves.len(), placed.matches("(footprint ").count());
    let Err(e) = aethelgard_eda::schematic::emit_moved(&spec, &solved, &table, &moves) else {
        panic!("the pinned plant routed")
    };
    assert_eq!((e.kind(), e.id()), ("Unroutable", Some("/I2C_SDA")), "{e}");
    let EmitError::Searched { search } = &e else {
        panic!("{e:?}")
    };
    assert_eq!(
        (
            search.budget,
            search.seeds,
            search.layouts.len(),
            &search.end
        ),
        (4, 36, 1, &None),
        "{e}"
    );
    assert!(
        e.to_string()
            .contains("; no other distinct layout was left below seed 36"),
        "{e}"
    );
}

/// Without a declared outline bound the placer has one layout, and the
/// search places no other seed: a board refused by the router (two parts
/// pinned on one spot) is refused at its one layout, seed 0 its only seed.
#[test]
fn an_unbounded_board_is_refused_at_its_one_layout_and_one_seed() {
    let mut v = plant(None);
    v["board"].as_object_mut().unwrap().remove("envelope");
    let (spec, solved, table) = inputs(&v);
    let placed = aethelgard_eda::schematic::placement(&spec, &solved, &table).unwrap();
    let mut moves = pinned(&placed);
    moves.truncate(2);
    moves[1].1 = moves[0].1;
    let Err(e) = aethelgard_eda::schematic::emit_moved(&spec, &solved, &table, &moves) else {
        panic!("two parts on one spot routed")
    };
    let EmitError::Searched { search } = &e else {
        panic!("{e:?}")
    };
    assert_eq!(
        (
            search.bounded,
            search.seeds,
            search.layouts.len(),
            &search.end
        ),
        (false, 1, 1, &None),
        "{e}"
    );
    assert!(
        e.to_string().ends_with(
            "; the placement search tried 1 layout, which did not route or was refused before routing: without a declared outline bound the placer has one layout"
        ),
        "{e}"
    );
}

/// The ready reference (a laddered board) in an exact 50 x 50 mm envelope
/// with one F.Cu keep-out, its `I2C_SDA` held to 1 fF (measured,
/// `4431/sweepr2` candidate 60): seed 0 does not route; seed 1 routes and
/// is judged over that bound.
fn judged_plant(budget: Option<u32>) -> Value {
    let mut v: Value = serde_json::from_slice(
        &std::fs::read(root().join("crates/aethelgard-cli/tests/fixtures/sentinel-01-ready.json"))
            .unwrap(),
    )
    .unwrap();
    for c in v["net_constraints"].as_array_mut().unwrap() {
        if c["net_name"] == "I2C_SDA" {
            c["max_capacitance_femtofarads"] = json!(1);
        }
    }
    v["board"]["envelope"] = json!({
        "outline_um": {"width": 50_000, "height": 50_000},
        "keep_outs": [
            {"x0_um": 27_000, "y0_um": 44_000, "x1_um": 28_000, "y1_um": 47_000, "layers": ["F.Cu"]}
        ]
    });
    if let Some(b) = budget {
        v["board"]["placement_budget"] = json!(b);
    }
    v
}

/// A later layout that routes and is judged is not retried: its refusal
/// ends the search, and the report says what was tried before it (ruled
/// 2026-12-29T06:4xZ, B1). At budget 1 the board is refused as no rung of
/// layout 1 routes.
#[test]
fn a_later_layout_routed_and_judged_ends_the_search_with_its_refusal() {
    let Err(e) = emission(&judged_plant(None)) else {
        panic!("the judged plant was emitted")
    };
    assert_eq!(e.kind(), "CapacitanceOverBound", "{e}");
    let EmitError::Searched { search } = &e else {
        panic!("{e:?}")
    };
    assert_eq!(search.layouts.len(), 1, "{e}");
    assert_eq!(search.layouts[0].seed, 0, "{e}");
    let Some(End::Refused { seed: 1, refusal }) = &search.end else {
        panic!("{e:?}")
    };
    assert_eq!(e.id(), refusal.id());
    assert_eq!(e.to_string(), format!("{refusal}; {}", search));
    assert!(
        e.to_string().contains(
            "; the placement search tried 1 distinct layout(s), which did not route or were refused before routing, of a budget of 4, and placed seeds 0 to 1; layout 1 (seed 0): "
        ) && e
            .to_string()
            .contains("; layout 2 (seed 1) was refused (CapacitanceOverBound), which ends the search"),
        "{e}"
    );
    assert!(
        e.to_string().contains(
            "; the nearest miss among the layouts that did not route is layout 1 (seed 0), with "
        ),
        "{e}"
    );
    let Err(one) = emission(&judged_plant(Some(1))) else {
        panic!("the judged plant was emitted at budget 1")
    };
    assert_eq!(one.kind(), "Unroutable", "{one}");
}

/// Layout 1 routed and judged is refused as today at every budget: not a
/// search's refusal, and in main's words, as main's binary (`df4ca08b`)
/// gives them for this board (ruled 2026-12-29T12:55Z). The plant is the
/// judged plant without its keep-out, so seed 0 routes.
#[test]
fn layout_1_routed_and_judged_is_refused_as_today_at_every_budget() {
    for budget in [None, Some(1), Some(4)] {
        let mut v = judged_plant(budget);
        v["board"]["envelope"]
            .as_object_mut()
            .unwrap()
            .remove("keep_outs");
        let Err(e) = emission(&v) else {
            panic!("emitted at {budget:?}")
        };
        assert!(
            !matches!(e, EmitError::Searched { .. }),
            "{budget:?}: {e:?}"
        );
        assert_eq!(
            (e.kind(), e.id(), e.to_string().as_str()),
            (
                "CapacitanceOverBound",
                Some("I2C_SDA"),
                "no rung of the capacitance ladder routes every bounded net within its bound; nearest: `I2C_SDA` 46517 fF over 1 fF"
            ),
            "{budget:?}"
        );
    }
}

/// A refusal of the board before routing, of a kind a layout decides (a
/// neck at a part off its class, `Neck`), is a layout tried, the first
/// included (ruled 2026-12-29T06:4xZ, S1): at budget 1 today's refusal is
/// the text's start, then the report; at the default every distinct layout
/// is tried (the plant has two below its ceiling, measured).
#[test]
fn a_refusal_before_routing_is_a_layout_tried_from_the_first() {
    let necked = |budget: u32| {
        let mut v = plant(Some(budget));
        v["net_classes"] = json!([{
            "name": "a", "track_width_um": 300, "via": null, "nets": ["I2C_SDA"],
            "neck": {"width_um": 200, "max_length_um": 1500, "parts": ["C1"]}
        }]);
        emission(&v).unwrap_err()
    };
    let one = necked(1);
    assert_eq!(one.kind(), "NeckPartOffClass", "{one}");
    let EmitError::Searched { search } = &one else {
        panic!("{one:?}")
    };
    assert_eq!(search.layouts.len(), 1, "{one}");
    let today = search.refusal().to_string();
    assert!(today.contains("`C1`"), "{today}");
    assert_eq!(
        one.to_string(),
        format!(
            "{today}; the placement search tried 1 distinct layout(s), which did not route or were refused before routing, of a budget of 1, and placed seeds 0 to 0; layout 1 (seed 0): NeckPartOffClass"
        )
    );
    let four = necked(4);
    let EmitError::Searched { search } = &four else {
        panic!("{four:?}")
    };
    assert_eq!(
        (search.layouts.len(), search.seeds, &search.end),
        (2, 36, &None),
        "{four}"
    );
    assert!(
        search
            .layouts
            .iter()
            .all(|l| l.refusal.kind() == "NeckPartOffClass"),
        "{four}"
    );
    assert_eq!(search.refusal().to_string(), today);
}

/// A later seed whose placement is refused (other than by missing the
/// outline) ends the search; the nearest miss stays its refusal, and the
/// seed is named (ruled 2026-12-29T06:4xZ, S2).
#[test]
fn a_later_seed_refused_while_placing_is_named_and_the_nearest_miss_stays() {
    let miss = EmitError::Unroutable {
        net: "N".into(),
        why: "w".into(),
        left: vec!["N".into()],
    };
    let search = Search {
        budget: 4,
        bounded: true,
        seeds: 8,
        layouts: vec![Tried {
            seed: 0,
            left: vec!["N".into()],
            refusal: Box::new(miss.clone()),
        }],
        end: Some(End::Unplaced {
            seed: 7,
            refusal: Box::new(EmitError::Internal("x".into())),
        }),
    };
    assert_eq!(search.refusal(), &miss);
    let e = EmitError::Searched {
        search: search.clone(),
    };
    assert_eq!((e.kind(), e.id()), (miss.kind(), miss.id()));
    let text = e.to_string();
    assert!(text.starts_with(&format!("{miss}; ")), "{text}");
    assert!(
        text.contains(&format!(
            "; seed 7 was refused while placing ({}: {}), which ends the search",
            EmitError::Internal("x".into()).kind(),
            EmitError::Internal("x".into())
        )),
        "{text}"
    );
    assert!(!text.contains("no other distinct layout"), "{text}");
}
